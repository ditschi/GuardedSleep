import { MISSED_EVENTS_GRACE_MS } from "./policy";
import type { ElapsedMs } from "./clock";

/**
 * "All quiet since": the wall time shown to the parent. After an outage quiet must be earned: only
 * a complete missed-events summary (or the grace timeout) restores it.
 */
export class QuietSince {
  wall: number | null = null;
  private beforeOutage: number | null = null;
  private reconnect: number | null = null;
  private awaitingUntil: number | null = null;

  get awaitingSummary(): boolean {
    return this.awaitingUntil !== null;
  }

  /** The link became connected; `afterOutage` when it was reconnecting before. */
  connected(afterOutage: boolean, wall: number, now: ElapsedMs): void {
    this.reconnect = wall;
    if (afterOutage) {
      this.wall = null;
      this.awaitingUntil = now + MISSED_EVENTS_GRACE_MS;
      return;
    }
    this.wall = wall;
    this.beforeOutage = null;
    this.awaitingUntil = null;
  }

  /** The link left `connected`. */
  lost(): void {
    this.beforeOutage = this.wall;
    this.wall = null;
    this.awaitingUntil = null;
  }

  /** Not connected: there is no quiet period to show. */
  clear(): void {
    this.wall = null;
  }

  restart(wall: number): void {
    this.wall = wall;
  }

  /** Quiet since the end of the last loud moment (or nothing while not connected). */
  endedNoise(connected: boolean, wall: number, sinceLoudMs: number): void {
    this.wall = connected ? wall - sinceLoudMs : null;
  }

  /** No summary arrived (baby restarted, or older peer): the reconnect time is the honest fallback. */
  expireGrace(now: ElapsedMs): void {
    if (this.awaitingUntil === null || now < this.awaitingUntil) return;
    this.awaitingUntil = null;
    this.wall = this.reconnect;
  }

  /** The missed-events summary arrived; a complete empty one covers the outage. */
  summary(covered: boolean): void {
    if (this.awaitingUntil === null) return;
    this.awaitingUntil = null;
    this.wall = covered ? (this.beforeOutage ?? this.reconnect) : this.reconnect;
  }

  reset(): void {
    this.wall = null;
    this.beforeOutage = null;
    this.reconnect = null;
    this.awaitingUntil = null;
  }
}
