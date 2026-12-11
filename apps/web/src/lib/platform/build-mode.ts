import { PROJECT_SERVER } from "../public-lists/generated/public-lists";

/**
 * Whether this build lets the core accept loopback mailboxes (`l:127.0.0.1:...`, `localhost`).
 * Only the Vite dev server (`just dev`) and the browser E2E build (`vite build --mode e2e`, see
 * `apps/e2e/tests/utils/prod-server.ts`) do. The release build, including the web image
 * (`docker/web/Dockerfile` builds with `--mode production` by default), never does: a release client
 * must refuse an invite that points at loopback. The `staging` mode (test deployment) does not either.
 * Vite modes: https://vite.dev/guide/env-and-mode#modes
 */
export function loopbackAllowed(env: { DEV: boolean; MODE: string }): boolean {
  return devOrE2e(env);
}

/**
 * The signaling address a dev build offers by default: the TLS front of `just dev`
 * (`scripts/dev.sh`, port of the server + 1), `VITE_GS_DEV_SIGNALING_URL` when set. `null` outside
 * the Vite dev server. A host name, not an IP, because an own relay is `r:` (wss, hello).
 * https://vite.dev/guide/env-and-mode#env-files
 */
export function devSignalingUrl(env: {
  DEV: boolean;
  VITE_GS_DEV_SIGNALING_URL?: string;
}): string | null {
  if (!env.DEV) return null;
  return env.VITE_GS_DEV_SIGNALING_URL || "wss://localhost:8788";
}

/** The Vite dev server and the `e2e` mode: the builds that are never a release. */
function devOrE2e(env: { DEV: boolean; MODE: string }): boolean {
  return env.DEV || env.MODE === "e2e";
}

/**
 * The `staging` mode: a non-release build of the official origin for the owner's test deployment
 * (`guardedsleep-web-staging`, design section 8). It is the web analogue of an Android debug build:
 * the project server is on, loopback stays off.
 */
function isStaging(env: { MODE: string }): boolean {
  return env.MODE === "staging";
}

/**
 * Whether this web build is the project's official deployment (`VITE_GS_OFFICIAL_DEPLOYMENT=true`
 * at build time). Only such a build lists the project server in its CSP and can use it
 * (alpha-connection-model design section 6).
 */
export function officialDeployment(env: { VITE_GS_OFFICIAL_DEPLOYMENT?: string }): boolean {
  return env.VITE_GS_OFFICIAL_DEPLOYMENT === "true";
}

/**
 * Whether new invites of this build may carry the project server (design section 8). Always only
 * together with the official-deployment flag; a build without it never reaches the public server.
 * Production builds also need `data/project-server.json` to be live (release gate of task 6.2,
 * flipped by the owner on 2026-12-11). Dev, E2E and staging builds (a test deployment of the
 * official origin) are on regardless. The user's off switch still removes it at run time.
 */
export function projectServerEnabled(env: {
  DEV: boolean;
  MODE: string;
  VITE_GS_OFFICIAL_DEPLOYMENT?: string;
}): boolean {
  const release = !env.DEV && env.MODE === "production" && PROJECT_SERVER.live;
  return officialDeployment(env) && (devOrE2e(env) || isStaging(env) || release);
}

/** The project server's origin, as it goes into a CSP `connect-src`. */
export function projectServerOrigin(): string {
  return `wss://${PROJECT_SERVER.host}`;
}

/** The project server's relay address, as a mailbox URL. */
export function projectServerMailboxUrl(): string {
  return `${projectServerOrigin()}${PROJECT_SERVER.path}`;
}
