/**
 * The two kinds of millisecond counts the web client tells apart, so a reading of the core clock,
 * a length of time and a wall clock time cannot be swapped by accident. Sums and differences of
 * them are plain numbers again; `elapsedAt` and `durationOf` mark one.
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
