/*
 * A manual clock and timers for the platform tests. Test-only; production code never imports it
 * (the bundle only contains what `main.ts` reaches).
 */
import type { Cancel, Clock, Timers } from "../lib/platform/clock";
import { elapsedAt, type ElapsedMs } from "../lib/time";

/** Manual time: `advance` runs due timers in order. The clock reads the same time. */
export class FakeTime implements Clock, Timers {
  now = 0;
  wall = 1_700_000_000_000;
  private seq = 0;
  private readonly tasks = new Map<number, { at: number; every: number | null; fn: () => void }>();

  elapsedMs(): ElapsedMs {
    return elapsedAt(this.now);
  }

  wallMs(): number {
    return this.wall + this.now;
  }

  every(fn: () => void, ms: number): Cancel {
    const id = ++this.seq;
    this.tasks.set(id, { at: this.now + ms, every: ms, fn });
    return () => this.tasks.delete(id);
  }

  after(fn: () => void, ms: number): Cancel {
    const id = ++this.seq;
    this.tasks.set(id, { at: this.now + ms, every: null, fn });
    return () => this.tasks.delete(id);
  }

  pending(): number {
    return this.tasks.size;
  }

  advance(ms: number): void {
    const target = this.now + ms;
    for (;;) {
      let nextId: number | null = null;
      let nextAt = Infinity;
      for (const [id, t] of this.tasks) {
        if (t.at <= target && t.at < nextAt) {
          nextAt = t.at;
          nextId = id;
        }
      }
      if (nextId === null) break;
      const task = this.tasks.get(nextId);
      if (!task) break;
      this.now = Math.max(this.now, task.at);
      if (task.every === null) this.tasks.delete(nextId);
      else task.at += task.every;
      task.fn();
    }
    this.now = target;
  }
}
