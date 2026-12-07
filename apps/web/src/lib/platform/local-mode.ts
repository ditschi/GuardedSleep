import { onLoopbackOrigin } from "./lan-address";

/**
 * Whether this page is the local PC binary's UI: a release-type build served over http from
 * loopback. The Vite dev server and the E2E build are also served from loopback but are not the
 * local binary (and must keep behaving as the internet-mode client); `allowDevLoopback`
 * (`loopbackAllowed`), which is true only for those two, rules them out. Task 3.2 replaces this
 * with the server's own signal.
 */
export function isLocalMode(
  location: { protocol: string; hostname: string },
  allowDevLoopback: boolean,
): boolean {
  return onLoopbackOrigin(location) && !allowDevLoopback;
}
