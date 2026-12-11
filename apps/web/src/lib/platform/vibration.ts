/**
 * Whether this browser can really vibrate: the function exists (Firefox removed it in 129, Safari
 * never had it) and the device is a touch device (desktop Chrome has the function but no motor).
 * https://developer.mozilla.org/docs/Web/API/Navigator/vibrate
 */
export function canVibrate(
  nav: { vibrate?: unknown },
  matchMedia: ((query: string) => { matches: boolean }) | undefined,
): boolean {
  return typeof nav.vibrate === "function" && (matchMedia?.("(pointer: coarse)").matches ?? false);
}
