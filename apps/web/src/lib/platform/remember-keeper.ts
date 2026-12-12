import type { AppState, RememberBrowser } from "../contract";
import type { Timers } from "./clock";
import type { RememberedRecord, RememberStore } from "./remember-store";
import type { StoredPairing } from "./run-state";

/** A restore that has not settled by then is given up, so the page mounts anyway. */
export const RESTORE_BOUND_MS = 3000;

/** What the keeper needs from the controller that owns it. */
export interface RememberHost {
  readonly switchState: () => RememberBrowser;
  readonly setSwitchState: (state: RememberBrowser) => void;
  /** The pairing as it stands now (its own role, name and last use), or null while there is none. */
  readonly currentRecord: () => RememberedRecord | null;
  /** Shows a remembered pairing as the one connection row; nothing starts (design D12). */
  readonly showRestored: (record: RememberedRecord) => void;
}

/** The part of a remembered record that lives on in the pairing keeper. */
export function storedFromRecord(record: RememberedRecord): StoredPairing {
  return {
    pskB64Url: record.pskB64Url,
    urls: record.urls,
    pairedBefore: record.pairedBefore,
    parentSecret: record.parentSecret,
    pinUntilS: record.pinUntilS,
  };
}

/** What the page knows about the pairing beside the kept secrets. */
export interface PairingFacts {
  role: RememberedRecord["role"];
  name: string | null;
  lastUsedDay: number | null;
}

export function recordFromStored(stored: StoredPairing, facts: PairingFacts): RememberedRecord {
  return { ...stored, ...facts };
}

/** A change of the pairing, its peer's name or the start of monitoring is worth writing through. */
export function changesRemembered(patch: Partial<AppState>, becamePaired: boolean): boolean {
  const namesPeer = "peerName" in patch;
  const startsMonitoring = patch.monitoring === true;
  return becamePaired || namesPeer || startsMonitoring;
}

/**
 * "Remember this browser": restores the pairing at start, writes it through while the switch is on
 * and deletes it on every way out. The switch is on exactly when the store exists (design D13);
 * only the page that holds the Web Lock restores and writes (D14); a transient failure keeps the
 * data and makes the switch unavailable for this page (D29); one delete path (D30).
 */
export class RememberKeeper {
  /** This page holds the Web Lock, so it alone may restore and write the remembered pairing. */
  private lock = false;
  private restoring = false;
  /** The restore brought the remembered pairing back, so there is nothing new to catch up. */
  private restored = false;
  /** The bound passed: a late result of the restore changes nothing any more. */
  private gaveUp = false;
  /** The start-up restore; a switch change waits for it, so its late verdict cannot undo the change. */
  private settled: Promise<void> = Promise.resolve();

  constructor(
    private readonly store: RememberStore | undefined,
    private readonly host: RememberHost,
    private readonly timers: Timers,
  ) {}

  /**
   * Reads the store once at start; settles when the remembered pairing, if any, is back, or after
   * `RESTORE_BOUND_MS` with the switch unavailable and the data kept (a blocked database or a
   * lock that never answers must not keep the page from mounting).
   */
  restore(): Promise<void> {
    this.settled = this.runRestore();
    return this.settled;
  }

  private runRestore(): Promise<void> {
    return new Promise((resolve) => {
      const cancel = this.timers.after(() => {
        this.gaveUp = true;
        this.failed();
        resolve();
      }, RESTORE_BOUND_MS);
      void this.readStore().then(() => {
        cancel();
        resolve();
      });
    });
  }

  private async readStore(): Promise<void> {
    const store = this.store;
    if (!store) return;
    try {
      const closed = await this.closedReason(store);
      const state = closed ?? (await this.openAndRead(store));
      this.settle(state);
      if (this.needsCatchUp(state)) this.persist();
    } catch {
      this.settle("unavailable");
    }
  }

  /**
   * A pairing made while the restore was still pending was skipped by `persist` (the switch was not
   * on yet, or the lock not held); it needs one write once the switch is on and the lock is ours.
   */
  private needsCatchUp(state: RememberBrowser): boolean {
    if (state !== "on" || this.gaveUp) return false;
    return !this.restored;
  }

  /** Why the store cannot be read at all (no support, none stored, another tab), or null. */
  private async closedReason(store: RememberStore): Promise<RememberBrowser | null> {
    if ((await store.probe()) === "unavailable") return "unavailable";
    if (!(await store.exists())) return "off";
    return (await store.acquire()) === "other_tab" ? "other_tab" : null;
  }

  private async openAndRead(store: RememberStore): Promise<RememberBrowser> {
    if (this.gaveUp) return "unavailable";
    this.lock = true;
    const record = await store.load();
    if (this.gaveUp) return "unavailable";
    // A pairing made meanwhile wins: the remembered one is stale and the catch-up write replaces it.
    if (record && !this.host.currentRecord()) this.show(record);
    // On exactly while the store exists (D13); a record that could not be opened deleted it.
    return (await store.exists()) ? "on" : "off";
  }

  /** The restore's own verdict on the switch, unless the bound already gave the page up. */
  private settle(state: RememberBrowser): void {
    if (!this.gaveUp) this.host.setSwitchState(state);
  }

  setSwitch(on: boolean): void {
    void (on ? this.turnOn() : this.turnOff());
  }

  /** A reload frees the lock now, so the next page does not see "another tab" (D14). */
  watchPage(win: Pick<Window, "addEventListener">): void {
    win.addEventListener("pagehide", () => this.pageHidden());
    win.addEventListener("pageshow", (event) => {
      if ((event as PageTransitionEvent).persisted) this.pageShown();
    });
  }

  /** The page is going away or into the back/forward cache: let go of the lock at once. */
  pageHidden(): void {
    this.store?.release();
    this.lock = false;
  }

  /** The page came back from the back/forward cache: take the lock again, or give way. */
  pageShown(): void {
    const store = this.store;
    if (!store || !this.wantsLock()) return;
    store
      .acquire()
      .then((outcome) => {
        if (outcome === "held") this.lock = true;
        else this.host.setSwitchState("other_tab");
      })
      .catch(() => this.failed());
  }

  /** The switch is on and this page lost the lock (it was released on `pagehide`). */
  private wantsLock(): boolean {
    return !this.lock && this.host.switchState() === "on";
  }

  /** Writes the pairing when the switch is on and this page holds the lock. */
  persist(): void {
    const record = this.host.currentRecord();
    if (record) this.write(record);
  }

  private write(record: RememberedRecord): void {
    if (this.store && this.mayWrite()) this.store.save(record).catch(() => this.failed());
  }

  /** The pairing was forgotten; the switch stays on and the next pairing re-creates the store. */
  forgotten(): void {
    if (this.host.switchState() !== "on") return;
    this.remove().catch(() => this.failed());
  }

  private show(record: RememberedRecord): void {
    this.restoring = true;
    this.restored = true;
    this.host.showRestored(record);
    this.restoring = false;
  }

  private mayWrite(): boolean {
    return !this.restoring && this.host.switchState() === "on" && this.lock;
  }

  private async turnOn(): Promise<void> {
    const store = this.store;
    await this.settled;
    if (!store || this.host.switchState() !== "off") return;
    try {
      if (!this.lock) {
        if ((await store.acquire()) === "other_tab") return this.host.setSwitchState("other_tab");
        this.lock = true;
      }
      await store.create();
      this.host.setSwitchState("on");
      this.persist();
      // Ask once; a refusal changes nothing (D6).
      void store.requestPersistence();
    } catch {
      this.failed();
    }
  }

  private async turnOff(): Promise<void> {
    await this.settled;
    if (!this.store || this.host.switchState() !== "on") return;
    try {
      await this.remove();
      this.host.setSwitchState("off");
    } catch {
      this.failed();
    }
  }

  private remove(): Promise<void> {
    return this.store?.remove() ?? Promise.resolve();
  }

  private failed(): void {
    this.host.setSwitchState("unavailable");
  }
}
