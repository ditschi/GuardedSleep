import { readable, type Readable } from "svelte/store";
import { nightActive, windowOf, type NightSettings } from "../night-mode";
import { localMoment, nextBoundaryWallMs, type LocalMoment } from "../night-window";

/** The longest wait before the clock is read again, so a changed clock or zone is picked up. */
export const NIGHT_RECHECK_MS = 60_000;

/**
 * Resolves the night settings against the device clock (`ui-appearance` "Automatic night mode by
 * time"). It emits again at each window boundary and, under Automatic, re-reads the clock at least
 * once a minute. Presentation only: no core input and no sensor. `now` is the seam for tests: the
 * device clock, with the zone offset.
 */
export function createNightClock(
  settings: Readable<NightSettings>,
  now: () => LocalMoment = () => localMoment(Date.now()),
): Readable<boolean> {
  return readable(false, (set) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const unsubscribe = settings.subscribe((s) => {
      if (timer !== undefined) clearTimeout(timer);
      const tick = (): void => {
        const at = now();
        const wall = at.wallMs;
        set(nightActive(s, at));
        if (s.nightMode !== "auto") return;
        const boundary = nextBoundaryWallMs(windowOf(s), at);
        const until = s.nightOverride?.untilWallMs ?? null;
        const held = until !== null && until > wall ? until : null;
        const wake = Math.min(boundary ?? Infinity, held ?? Infinity);
        timer = setTimeout(tick, Math.min(Math.max(wake - wall, 1), NIGHT_RECHECK_MS));
      };
      tick();
    });
    return () => {
      unsubscribe();
      if (timer !== undefined) clearTimeout(timer);
    };
  });
}
