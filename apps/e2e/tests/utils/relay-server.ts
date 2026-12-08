import { spawn, type ChildProcess } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { freePort, withTlsFront } from "./prod-server";

/*
 * An extra signaling server for one test: the `guardedsleep-server` binary built by `just dev`, on
 * a free loopback port behind its own TLS front (scripts/dev-tls-front.mjs), so clients reach it
 * as `wss://localhost:<port>` like a user's own relay in release. It serves no web UI: the page
 * comes from the Vite dev server. Always `stop()` it in a `finally`.
 */

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "../../../..");
const binary = join(repoRoot, "target/debug/guardedsleep-server");

export interface RelayServer {
  /** The address to enter in the settings screen: `wss://localhost:<tls port>`. */
  wssUrl: string;
  stop(): void;
}

/** Starts a relay; `env` adds server settings (PUBLIC_HOST, TURN_URLS, TURN_SECRET, ...). */
export async function startRelayServer(env: Record<string, string> = {}): Promise<RelayServer> {
  if (!existsSync(binary)) throw new Error(`${binary} is missing: run \`just dev\` once`);
  const port = await freePort();
  const child: ChildProcess = spawn(
    binary,
    ["--bind", "127.0.0.1", "--port", String(port), "--no-stun"],
    {
      stdio: "ignore",
      env: {
        ...process.env,
        // Many pairings per minute from one IP, as in playwright.config.ts.
        SIGNALING_HELLO_RATE_PER_MIN: "0",
        SIGNALING_NEW_ROOM_RATE_PER_MIN: "0",
        ...env,
      },
    },
  );
  for (let i = 0; i < 100; i++) {
    try {
      if ((await fetch(`http://127.0.0.1:${port}/healthz`)).ok) {
        const front = await withTlsFront(child, port);
        const tlsPort = new URL(front.baseUrl).port;
        return { wssUrl: `wss://localhost:${tlsPort}`, stop: front.stop };
      }
    } catch {
      // not listening yet
    }
    await new Promise((r) => setTimeout(r, 100));
  }
  child.kill();
  throw new Error("guardedsleep-server did not start");
}
