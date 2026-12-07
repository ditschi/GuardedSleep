import type { SilenceRequest } from "../contract";
import type { ElapsedMs } from "../time";

const APPLIED_VISIBLE_MS = 6_000;

/**
 * The parent's "quiet the baby device" request: pending until the baby's status says its quiet
 * mode is active (applied), failed after a timeout, and the result fades after a short while.
 */
export class SilenceRequestTracker {
  state: SilenceRequest = "idle";
  private requestedAt = 0;
  private doneAt = 0;

  /** `windowMs` is the core's silence request window; the number lives only there. */
  constructor(private readonly windowMs: number) {}

  request(now: ElapsedMs): void {
    this.state = "pending";
    this.requestedAt = now;
  }

  /** The baby's status arrived; `quietActive` says whether its quiet mode is on. */
  onPeerStatus(quietActive: boolean, now: ElapsedMs): void {
    if (this.state !== "pending" || !quietActive) return;
    this.state = "applied";
    this.doneAt = now;
  }

  tick(now: ElapsedMs): void {
    if (this.state === "pending" && now - this.requestedAt >= this.windowMs) {
      this.state = "failed";
      this.doneAt = now;
    } else if (this.state === "applied" && now - this.doneAt >= APPLIED_VISIBLE_MS) {
      this.state = "idle";
    }
  }

  reset(): void {
    this.state = "idle";
  }
}
