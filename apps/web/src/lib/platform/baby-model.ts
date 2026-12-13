import type { LinkEvent, LinkStatus } from "@guardedsleep/core-wasm";
import {
  defaultBabyMonitor,
  defaultLinkUi,
  type BabyMonitorState,
  type LinkHint,
  type ParentChipUi,
  type SettingsState,
} from "../contract";
import type { Clock } from "./clock";
import type { ElapsedMs } from "../time";
import { linkUiOf, NO_RATING, withHint } from "./status-mapping";

/** The noise gate the baby device runs with: a level and how long a noise must hold. */
export type NoiseGate = Pick<SettingsState, "threshold" | "holdSeconds">;

/** Same window as the core's `mic_silent` (30 s of digital silence). */
const MIC_SILENT_MS = 30_000;

/**
 * Maps the core's status onto `BabyMonitorState`. The baby never alerts, so there is no sink.
 * Every change is pushed to `onChange`.
 */
export class BabyModel {
  private last: LinkStatus | null = null;
  private micLevel = 0;
  private zeroSince: number | null = null;
  private hints: LinkHint[] = [];
  private parentName = "";
  private security = false;
  /** The parent was connected at least once in this run (the chip stays grey until then). */
  private contacted = false;
  private state: BabyMonitorState = defaultBabyMonitor();

  constructor(
    private readonly clock: Clock,
    private readonly onChange: (state: BabyMonitorState) => void,
  ) {}

  /** The name the pinned parent device sent ("" when none), for the "last talk" line. */
  get parentDisplayName(): string {
    return this.parentName;
  }

  /** Forget the run; only the gate settings survive a restart of the link. */
  reset(): void {
    this.last = null;
    this.micLevel = 0;
    this.zeroSince = null;
    this.hints = [];
    this.parentName = "";
    this.security = false;
    this.contacted = false;
    this.state = {
      ...defaultBabyMonitor(),
      threshold: this.state.threshold,
      holdSeconds: this.state.holdSeconds,
    };
    this.onChange(this.state);
  }

  onStatus(status: LinkStatus): void {
    this.last = status;
    this.publish(this.clock.elapsedMs());
  }

  onEvent(event: LinkEvent): void {
    switch (event.type) {
      // A parent's own-link request (`source` "parent") leaves the baby's own settings alone.
      case "noise_gate_changed":
        if (event.source === "local") {
          this.setGate({
            threshold: event.threshold,
            holdSeconds: Math.floor(event.hold_ms / 1000),
          });
        }
        break;
      // The parent's listen request reaches the baby as this echo.
      case "listen_changed":
        this.update({ parentListening: event.enabled });
        break;
      case "parent_connected":
        this.parentName = event.name;
        this.publish(this.clock.elapsedMs());
        break;
      case "security_warning":
        this.security = true;
        this.publish(this.clock.elapsedMs());
        break;
      case "quiet_send_leak":
        this.update({ quietSendMegabytes: event.mb_per_night });
        break;
      case "hint":
        this.hints = withHint(this.hints, event.key, event.active);
        this.publish(this.clock.elapsedMs());
        break;
      default:
        break;
    }
  }

  onMicLevel(rms: number, now: ElapsedMs): void {
    this.micLevel = Math.min(1, Math.max(0, rms));
    this.zeroSince = rms === 0 ? (this.zeroSince ?? now) : null;
    this.publish(now);
  }

  setGate(gate: NoiseGate): void {
    this.update({ threshold: gate.threshold, holdSeconds: gate.holdSeconds });
  }

  /**
   * The charger was seen plugged in during this run, so a later reading that is not plugged in
   * means it was pulled (`kioskAttention`). Sticky until the run ends; `reset` clears it.
   */
  noteCharging(charging: boolean | null): void {
    if (charging === true && !this.state.chargerSeen) this.update({ chargerSeen: true });
  }

  setKioskLocked(locked: boolean): void {
    this.update({ kioskLocked: locked });
  }

  /** The quiet-send notice is shown once; the core raises it again only after a restart. */
  dismissQuietSend(): void {
    this.update({ quietSendMegabytes: null });
  }

  setSilenceRestoredNotice(show: boolean): void {
    this.update({ silenceRestoredNotice: show });
  }

  /** The run could not start at all (microphone refused): a terminal failure with a key. */
  fail(failureKey: string): void {
    this.update({
      link: { ...defaultLinkUi(), phase: "failed_needs_user", failureKey },
    });
  }

  private update(patch: Partial<BabyMonitorState>): void {
    this.state = { ...this.state, ...patch };
    this.onChange(this.state);
  }

  private publish(now: ElapsedMs): void {
    const s = this.last;
    if (s?.state === "connected") this.contacted = true;
    const silent = this.zeroSince !== null && now - this.zeroSince >= MIC_SILENT_MS;
    this.update({
      link: s ? linkUiOf(s, NO_RATING, this.hints) : { ...defaultLinkUi(), hints: this.hints },
      parentChip: this.parentChip(s),
      micLevel: this.micLevel,
      micSilent: silent,
      // The name belongs to the attempt that is connected right now.
      parentName: s?.state === "connected" ? this.parentName : null,
      securityWarning: this.security,
    });
  }

  /**
   * The chip from the core's link states alone (`connection-status` "Baby status line"): green
   * while connected, orange after a deliberate stop or a lost link (level 2 up) once the parent was
   * there, grey otherwise. No timer of its own.
   */
  private parentChip(s: LinkStatus | null): ParentChipUi {
    if (s?.state === "connected") return "monitoring";
    if (s?.state === "peer_stopped") return "not_monitoring";
    return this.contacted && (s?.level ?? 0) >= 2 ? "not_monitoring" : "waiting";
  }
}
