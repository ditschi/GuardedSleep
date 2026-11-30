/**
 * The two kinds of millisecond counts the web client tells apart: a reading of the core clock
 * (`ElapsedMs`) and a length of time (`DurationMs`), so an elapsed reading cannot be passed where
 * a length is expected or the other way round. Sums and differences of them are plain numbers
 * again; `elapsedAt`, `durationOf` and `durationBetween` mark one. Wall clock times (`*WallMs`)
 * are NOT branded: they stay plain numbers, so the compiler does not stop an elapsed reading from
 * being shown as a clock time. `elapsedToWall` is the one conversion.
 */

declare const elapsedBrand: unique symbol;
declare const durationBrand: unique symbol;

/**
 * A reading of the core's clock in ms (`Clock.elapsedMs`): never goes backwards, and is not a
 * wall clock time.
 */
export type ElapsedMs = number & { readonly [elapsedBrand]: true };

/** How long something lasted or will last, in ms. */
export type DurationMs = number & { readonly [durationBrand]: true };

/** A reading of the core's clock at `ms`. */
export function elapsedAt(ms: number): ElapsedMs {
  return ms as ElapsedMs;
}

/** A length of `ms` milliseconds. */
export function durationOf(ms: number): DurationMs {
  return ms as DurationMs;
}

/** `elapsedAt` for a value that may be absent. */
export function elapsedAtOrNull(ms: number | null): ElapsedMs | null {
  return ms === null ? null : elapsedAt(ms);
}

/** The time from `from` to `to` on the core clock; 0 when `to` is not later. */
export function durationBetween(from: ElapsedMs, to: ElapsedMs): DurationMs {
  return durationOf(Math.max(0, to - from));
}
