import type { UnitWarning } from "@guardedsleep/core-wasm";
import { readable, writable, type Readable, type Writable } from "svelte/store";
import type { AwayReport, PageGuardState } from "../contract";
import type { Cancel, Clock, Timers } from "./clock";
import { durationOf } from "../time";
import {
  AWAY_REPORT_MIN_MS,
  BACKGROUND_GAP_MS,
  GAP_CHECK_MS,
  RESUMED_WARNING_MS,
  SLEEP_GAP_MS,
} from "./policy";

/** The slice of the Screen Wake Lock API the page uses (a fake in tests). */
export interface WakeLockSentinelLike {
  addEventListener(type: "release", listener: () => void): void;
  release(): Promise<void>;
}

export interface WakeLockApi {
  request(type: "screen"): Promise<WakeLockSentinelLike>;
}

export interface PageWatchDeps {
  doc: Pick<Document, "visibilityState" | "addEventListener" | "removeEventListener">;
  win: Pick<Window, "addEventListener" | "removeEventListener">;
  /** `navigator.wakeLock`; absent in Firefox before 126, Safari before 16.4 and on plain http. */
  wakeLock: WakeLockApi | undefined;
  /** The same clock the core runs on: it keeps counting while the device sleeps. */
  clock: Clock;
  timers: Timers;
}

/**
 * Why a page that is monitoring may stop doing so, reported to the user and (baby) to the parent.
 * Pure browser glue: it feeds the core nothing but "the network may have changed" after a gap, and
 * decides no alarm. The core sees a sleep as elapsed time through the clock and escalates itself.
 */
export interface PageWatch {
  readonly state: Readable<PageGuardState>;
  /** Monitoring started or stopped: takes or gives up the wake lock and the leave-page prompt. */
  setMonitoring(on: boolean): void;
  /** Tries to take the wake lock again (after a release or a refusal). */
  retryKeepAwake(): void;
  dismissAway(): void;
  /** The baby device's reliability warnings for the parent, in the core's wire names. */
  unitWarnings(): UnitWarning[];
  /** Called after a gap in the page's own timers or a return from the background. */
  onResumed(fn: () => void): () => void;
  stop(): void;
}

/** A watch for pages without a browser (tests, the fake controller): nothing is ever wrong. */
export function idleWatch(): PageWatch {
  const state = readable<PageGuardState>({ wakeLock: "off", hidden: false, away: null });
  return {
    state,
    setMonitoring: () => undefined,
    retryKeepAwake: () => undefined,
    dismissAway: () => undefined,
    unitWarnings: () => [],
    onResumed: () => () => undefined,
    stop: () => undefined,
  };
}

type WakeLockState = PageGuardState["wakeLock"];

/** What the wake lock keeper asks of the page watch that owns it. */
interface WakeLockHost {
  readonly api: WakeLockApi | undefined;
  isMonitoring(): boolean;
  isHidden(): boolean;
  report(state: WakeLockState): void;
}

/** Takes, holds and gives up the screen wake lock while the page monitors. */
class WakeLockKeeper {
  private sentinel: WakeLockSentinelLike | null = null;
  private requesting = false;

  constructor(private readonly host: WakeLockHost) {}

  acquire(): void {
    const api = this.host.api;
    if (!this.host.isMonitoring()) return;
    if (!api) {
      this.host.report("unsupported");
      return;
    }
    if (!this.canRequest()) return;
    this.requesting = true;
    api.request("screen").then(
      (taken) => this.onTaken(taken),
      () => this.onRefused(),
    );
  }

  /** Browsers refuse the lock to a hidden page; the visible return tries again. */
  private canRequest(): boolean {
    if (this.host.isHidden()) return false;
    return this.sentinel === null && !this.requesting;
  }

  release(): void {
    const old = this.sentinel;
    this.sentinel = null;
    if (old) void old.release().catch(() => undefined);
  }

  private onTaken(taken: WakeLockSentinelLike): void {
    this.requesting = false;
    if (!this.host.isMonitoring()) {
      void taken.release().catch(() => undefined);
      return;
    }
    this.sentinel = taken;
    taken.addEventListener("release", () => this.onReleased(taken));
    this.host.report("held");
  }

  private onReleased(taken: WakeLockSentinelLike): void {
    if (this.sentinel !== taken) return;
    this.sentinel = null;
    // A hidden page loses the lock by design (the hidden warning covers it); a release while the
    // page is in front means the system took the lock away.
    if (this.host.isMonitoring() && !this.host.isHidden()) this.host.report("lost");
  }

  private onRefused(): void {
    this.requesting = false;
    if (this.host.isMonitoring()) this.host.report("lost");
  }
}

class BrowserPageWatch implements PageWatch {
  private readonly store: Writable<PageGuardState>;
  private guard: PageGuardState = { wakeLock: "off", hidden: false, away: null };
  private monitoring = false;
  private hiddenSinceWall: number | null = null;
  private resumedAtWall: number | null = null;
  private lastLook: number;
  private stopLooking: Cancel | null = null;
  private readonly resumed = new Set<() => void>();
  private readonly wakeLock: WakeLockKeeper;
  private readonly doc: PageWatchDeps["doc"];
  private readonly win: PageWatchDeps["win"];
  private readonly clock: Clock;
  private readonly timers: Timers;

  constructor(deps: PageWatchDeps) {
    this.doc = deps.doc;
    this.win = deps.win;
    this.clock = deps.clock;
    this.timers = deps.timers;
    this.store = writable<PageGuardState>(this.guard);
    this.lastLook = deps.clock.elapsedMs();
    this.wakeLock = new WakeLockKeeper({
      api: deps.wakeLock,
      isMonitoring: () => this.monitoring,
      isHidden: () => this.hidden(),
      report: (wakeLock) => this.set({ wakeLock }),
    });
    this.doc.addEventListener("visibilitychange", this.onVisibility);
    this.win.addEventListener("beforeunload", this.onBeforeUnload as EventListener);
    // The page can be restored from the back/forward cache or regain focus after a sleep.
    this.win.addEventListener("pageshow", this.onTimer);
    this.win.addEventListener("focus", this.onTimer);
    this.hiddenSinceWall = this.hidden() ? this.clock.wallMs() : null;
    this.set({ hidden: this.hidden() });
  }

  get state(): Readable<PageGuardState> {
    return { subscribe: this.store.subscribe };
  }

  setMonitoring(on: boolean): void {
    if (on === this.monitoring) return;
    this.monitoring = on;
    if (on) {
      this.lastLook = this.clock.elapsedMs();
      this.stopLooking = this.timers.every(this.onTimer, GAP_CHECK_MS);
      this.wakeLock.acquire();
      return;
    }
    this.cancelLooking();
    this.wakeLock.release();
    this.resumedAtWall = null;
    this.set({ wakeLock: "off", away: null });
  }

  retryKeepAwake(): void {
    if (this.guard.wakeLock !== "lost") return;
    this.set({ wakeLock: "off" });
    this.wakeLock.acquire();
  }

  dismissAway(): void {
    this.set({ away: null });
  }

  unitWarnings(): UnitWarning[] {
    if (!this.monitoring) return [];
    const warnings: UnitWarning[] = [];
    if (this.guard.hidden) warnings.push("page_hidden");
    if (this.guard.wakeLock === "lost" || this.guard.wakeLock === "unsupported") {
      warnings.push("wake_lock_off");
    }
    if (this.recentlyResumed()) warnings.push("resumed_from_sleep");
    return warnings;
  }

  onResumed(fn: () => void): () => void {
    this.resumed.add(fn);
    return () => this.resumed.delete(fn);
  }

  stop(): void {
    this.cancelLooking();
    this.doc.removeEventListener("visibilitychange", this.onVisibility);
    this.win.removeEventListener("beforeunload", this.onBeforeUnload as EventListener);
    this.win.removeEventListener("pageshow", this.onTimer);
    this.win.removeEventListener("focus", this.onTimer);
    this.wakeLock.release();
  }

  private set(patch: Partial<PageGuardState>): void {
    this.guard = { ...this.guard, ...patch };
    this.store.set(this.guard);
  }

  private hidden(): boolean {
    return this.doc.visibilityState !== "visible";
  }

  private cancelLooking(): void {
    this.stopLooking?.();
    this.stopLooking = null;
  }

  private recentlyResumed(): boolean {
    const at = this.resumedAtWall;
    return at !== null && this.clock.wallMs() - at < RESUMED_WARNING_MS;
  }

  private noteResumed(): void {
    for (const fn of [...this.resumed]) fn();
  }

  /**
   * Looks at how long it was since the last look. A hidden page's timers run once a minute at
   * most, so only a much longer silence counts there; a visible page that was silent for 10 s
   * slept (or was suspended). Returns the silent time when it counts as a gap, else 0.
   */
  private look(wasHidden: boolean): number {
    const now = this.clock.elapsedMs();
    const silent = now - this.lastLook;
    this.lastLook = now;
    return silent >= (wasHidden ? BACKGROUND_GAP_MS : SLEEP_GAP_MS) ? silent : 0;
  }

  private onGap(silentMs: number, wasHidden: boolean): void {
    if (!this.monitoring) return;
    // The sockets did not survive the gap: let the core retry at once.
    this.noteResumed();
    if (wasHidden) return; // the return from the background reports it
    this.resumedAtWall = this.clock.wallMs();
    this.set({
      away: { kind: "sleep", awayMs: durationOf(silentMs), endWallMs: this.clock.wallMs() },
    });
  }

  private readonly onTimer = (): void => {
    const wasHidden = this.hidden();
    const gap = this.look(wasHidden);
    if (gap > 0) this.onGap(gap, wasHidden);
  };

  private readonly onVisibility = (): void => {
    const nowHidden = this.hidden();
    // The look belongs to the state the page was in until now.
    const gap = this.look(!nowHidden);
    if (nowHidden) this.onHidden(gap);
    else this.onShown();
  };

  private onHidden(gap: number): void {
    this.hiddenSinceWall = this.clock.wallMs();
    this.set({ hidden: true });
    if (gap > 0) this.onGap(gap, false);
  }

  private onShown(): void {
    const since = this.hiddenSinceWall;
    this.hiddenSinceWall = null;
    if (this.monitoring && since !== null) this.reportReturn(since);
    else this.set({ hidden: false });
    this.wakeLock.acquire();
  }

  /** The page is back in front after `since`: a long enough stay away is reported. */
  private reportReturn(since: number): void {
    const nowWall = this.clock.wallMs();
    const awayMs = durationOf(nowWall - since);
    const away: AwayReport | null =
      awayMs >= AWAY_REPORT_MIN_MS ? { kind: "background", awayMs, endWallMs: nowWall } : null;
    this.set({ hidden: false, ...(away ? { away } : {}) });
    this.noteResumed();
  }

  private readonly onBeforeUnload = (event: BeforeUnloadEvent): void => {
    if (!this.monitoring) return;
    // The browser shows its own confirmation; the text of the page cannot be customised.
    event.preventDefault();
    event.returnValue = "";
  };
}

export function createPageWatch(deps: PageWatchDeps): PageWatch {
  return new BrowserPageWatch(deps);
}
