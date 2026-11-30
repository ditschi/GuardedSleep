import { elapsedAt, type ElapsedMs } from "../time";
/** The active snooze: a monotonic end for the core and a wall-clock end for the screen. */
export class SnoozeState {
  untilWall: number | null = null;
  untilElapsed: ElapsedMs | null = null;

  start(minutes: number, nowElapsed: ElapsedMs, nowWall: number): void {
    this.untilElapsed = elapsedAt(nowElapsed + minutes * 60_000);
    this.untilWall = nowWall + minutes * 60_000;
  }

  cancel(): void {
    this.untilElapsed = null;
    this.untilWall = null;
  }

  /** True once, when the snooze just ran out. */
  endedAt(now: ElapsedMs): boolean {
    if (this.untilElapsed === null || now < this.untilElapsed) return false;
    this.cancel();
    return true;
  }
}
