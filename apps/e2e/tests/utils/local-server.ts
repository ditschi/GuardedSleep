import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import { existsSync } from "node:fs";
import { createServer } from "node:net";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

/*
 * Local PC mode as a user gets it: the production build of apps/web served by
 * `guardedsleep-server --local` on http://localhost, loopback API with the per-run page token.
 * The build is a plain production build (not the E2E one): only a release-type build detects
 * the local mode, because the E2E and dev builds accept loopback mailboxes. The binary is built
 * by `just dev` (the Playwright webServer) before the first test runs.
 */

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "../../../..");
const binary = join(repoRoot, "target/debug/guardedsleep-server");
// Its own output directory, so it never overwrites the `dist` that a release or image ships.
const dist = join(repoRoot, "apps/web/dist-local");

export interface LocalServer {
  /** `http://localhost:<ui port>`: the origin the binary opens the browser on. */
  baseUrl: string;
  stop(): void;
}

async function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const probe = createServer();
    probe.once("error", reject);
    probe.listen(0, "127.0.0.1", () => {
      const address = probe.address();
      const port = typeof address === "object" && address ? address.port : 0;
      probe.close(() => resolve(port));
    });
  });
}

/** Builds apps/web in production mode and starts the local binary on free ports. */
export async function startLocalServer(): Promise<LocalServer> {
  if (!existsSync(binary)) throw new Error(`${binary} is missing: run \`just dev\` once`);
  execFileSync(
    "pnpm",
    ["--filter", "@guardedsleep/web", "build", "--outDir", "dist-local", "--emptyOutDir"],
    { cwd: repoRoot, stdio: "pipe", timeout: 240_000 },
  );
  const uiPort = await freePort();
  const signalPort = await freePort();
  const child: ChildProcess = spawn(
    binary,
    [
      "--local",
      "--serve-web",
      dist,
      "--ui-port",
      String(uiPort),
      "--port",
      String(signalPort),
      "--no-open",
    ],
    { stdio: "ignore" },
  );
  const baseUrl = `http://localhost:${uiPort}`;
  for (let i = 0; i < 100; i++) {
    try {
      if ((await fetch(`${baseUrl}/healthz`)).ok) {
        return { baseUrl, stop: () => child.kill() };
      }
    } catch {
      // not listening yet
    }
    await new Promise((r) => setTimeout(r, 100));
  }
  child.kill();
  throw new Error("guardedsleep-server --local did not start");
}
