import { onLoopbackOrigin } from "./lan-address";

/**
 * Whether this page is the local PC binary's UI: a release-type build served over http from
 * loopback. The Vite dev server and the E2E build are also served from loopback but are not the
 * local binary (and must keep behaving as the internet-mode client); `allowDevLoopback`
 * (`loopbackAllowed`), which is true only for those two, rules them out.
 */
export function isLocalMode(
  location: { protocol: string; hostname: string },
  allowDevLoopback: boolean,
): boolean {
  return onLoopbackOrigin(location) && !allowDevLoopback;
}

/**
 * The origin that owns the browser's microphone permission in local PC mode (`http://localhost:8787`
 * and the like), so the disclosure can name it; null outside local mode.
 */
export function localModeOrigin(
  location: { protocol: string; hostname: string; host: string },
  allowDevLoopback: boolean,
): string | null {
  return isLocalMode(location, allowDevLoopback) ? `${location.protocol}//${location.host}` : null;
}
