import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { createServer } from "node:net";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

/*
 * The production build of apps/web served by `guardedsleep-server --serve-web`, the way the
 * offline PC mode serves it: with the CSP header, no Vite dev client. The binary is built by
 * `just dev` (the Playwright webServer) before the first test runs.
 *
 * The page is opened over https://localhost through the TLS front of the test servers
 * (scripts/dev-tls-front.mjs): the same-origin default mailbox is then `wss://localhost:<port>/signaling`,
 * an `r:` entry that hello-joins like in production (a plain ws://127.0.0.1 one would be a LAN entry).
 * The browsers of these tests must therefore ignore the test CA's certificate error and resolve
 * `localhost` (see TEST_HOST_RESOLVER_RULES).
 */

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "../../../..");
const binary = join(repoRoot, "target/debug/guardedsleep-server");
// Its own output directory: the E2E build accepts loopback mailboxes and must never overwrite the
// `dist` that a release or an image build ships.
const dist = join(repoRoot, "apps/web/dist-e2e");

/** Chromium rule for tests that block every name but the local server (`localhost` is the page). */
export const TEST_HOST_RESOLVER_RULES = "MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE 127.0.0.1";

interface TlsFront {
  close(callback?: () => void): void;
  address(): { port: number } | string | null;
}
interface TlsFrontModule {
  startTlsFront(options: {
    port: number;
    targetPort: number;
    cert: Buffer;
    key: Buffer;
  }): Promise<TlsFront>;
}

export interface ProdServer {
  baseUrl: string;
  stop(): void;
}

export async function freePort(): Promise<number> {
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

/** Builds apps/web (once per call) and starts the server on a free loopback port. */
export async function startProdServer(
  options: { connectOrigins?: readonly string[] } = {},
): Promise<ProdServer> {
  if (!existsSync(binary)) throw new Error(`${binary} is missing: run \`just dev\` once`);
  // `--mode e2e`: the only production-style build that accepts loopback mailboxes (the server
  // runs on 127.0.0.1); the release and the image build in production mode. `--outDir dist-e2e`
  // keeps it apart from `apps/web/dist`.
  execFileSync(
    "pnpm",
    ["--filter", "@guardedsleep/web", "build", "--mode", "e2e", "--outDir", "dist-e2e"],
    {
      cwd: repoRoot,
      stdio: "pipe",
      timeout: 240_000,
      // The origins a deployment adds to `connect-src` (apps/web/csp/csp.ts).
      env: {
        ...process.env,
        GS_CSP_CONNECT_ORIGINS: (options.connectOrigins ?? []).join(","),
      },
    },
  );
  const port = await freePort();
  const child: ChildProcess = spawn(
    binary,
    ["--serve-web", dist, "--bind", "127.0.0.1", "--port", String(port), "--no-stun"],
    {
      stdio: "ignore",
      env: {
        ...process.env,
        // Many pairings per minute from one IP, as in playwright.config.ts.
        SIGNALING_HELLO_RATE_PER_MIN: "0",
        SIGNALING_NEW_ROOM_RATE_PER_MIN: "0",
      },
    },
  );
  const plain = `http://127.0.0.1:${port}`;
  for (let i = 0; i < 100; i++) {
    try {
      if ((await fetch(`${plain}/healthz`)).ok) return await withTlsFront(child, port);
    } catch {
      // not listening yet
    }
    await new Promise((r) => setTimeout(r, 100));
  }
  child.kill();
  throw new Error("guardedsleep-server did not start");
}

/** Puts the TLS front (loopback only, a fresh leaf of the test CA) in front of the started server. */
export async function withTlsFront(child: ChildProcess, targetPort: number): Promise<ProdServer> {
  try {
    const certDir = execFileSync(join(repoRoot, "scripts/dev-tls-cert.sh"), [], {
      encoding: "utf8",
    }).trim();
    // A computed specifier: the front is plain JavaScript without declarations.
    const front = (await import(
      pathToFileURL(join(repoRoot, "scripts/dev-tls-front.mjs")).href
    )) as TlsFrontModule;
    const listener = await front.startTlsFront({
      port: 0,
      targetPort,
      cert: readFileSync(join(certDir, "leaf.crt")),
      key: readFileSync(join(certDir, "leaf.key")),
    });
    const address = listener.address();
    const frontPort = typeof address === "object" && address ? address.port : 0;
    return {
      baseUrl: `https://localhost:${frontPort}`,
      stop: () => {
        listener.close();
        child.kill();
      },
    };
  } catch (error) {
    child.kill();
    throw error;
  }
}
