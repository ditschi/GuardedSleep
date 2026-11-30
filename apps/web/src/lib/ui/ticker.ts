import { readable, type Readable } from "svelte/store";
import { elapsedAt, type ElapsedMs } from "../time";

/** Both clocks the screens read for what they show: core clock for durations, wall clock for times. */
export interface Instant {
  elapsedMs: ElapsedMs;
  wallMs: number;
}

let elapsedSource: () => ElapsedMs = () => elapsedAt(Date.now());

/**
 * Where the "elapsed" reading comes from. `main.ts` hands over the platform clock (`Date.now()`
 * clamped never to go backwards, the clock the core runs on), so the screens and the controller
 * agree on "now".
 */
export function setElapsedSource(source: () => ElapsedMs): void {
  elapsedSource = source;
}

export function instantNow(): Instant {
  return { elapsedMs: elapsedSource(), wallMs: Date.now() };
}

/**
 * A store that re-reads the clock every `intervalMs` while somebody subscribes. Countdowns and
 * "for 2 min" texts use it; no timer here decides anything about the link.
 */
export function createTicker(intervalMs: number): Readable<Instant> {
  return readable(instantNow(), (set) => {
    set(instantNow());
    const id = setInterval(() => set(instantNow()), intervalMs);
    return () => clearInterval(id);
  });
}

/** One second: enough for a countdown and a duration text. */
export const everySecond = createTicker(1000);
