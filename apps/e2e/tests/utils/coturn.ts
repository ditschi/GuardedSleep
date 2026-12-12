import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { createSocket } from "node:dgram";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { freePort } from "./prod-server";

/*
 * The E2E coturn: the gate's image (tools/poc-images.env) with the flags of the project profile
 * (REST secret, `--use-auth-secret`), one secret per run. Rootless Docker's host network is not
 * the real host network (scripts/poc/turn-lifetime.sh), so the listening port and a small relay
 * range are published on loopback, and coturn advertises 127.0.0.1 as its relay address while it
 * binds the container address (`--external-ip` with one address maps it), which is what the browsers can reach.
 *
 * It starts once in `coturn-global-setup.ts`, before any browser launches: a new container adds a
 * host network interface on rootful Docker (CI), and Chromium then aborts its in-flight loads with
 * `net::ERR_NETWORK_CHANGED`. Specs read the shared instance through `sharedCoturn()`.
 */

const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "../../../..");

export interface Coturn {
  port: number;
  secret: string;
  name: string;
  stop(): void;
  logs(): string;
}

/** Whether a Docker daemon answers; the TURN test skips (or fails under GS_STRICT) without one. */
export function dockerAvailable(): boolean {
  try {
    execFileSync("docker", ["info"], { stdio: "ignore", timeout: 15_000 });
    return true;
  } catch {
    return false;
  }
}

function coturnImage(): string {
  const env = readFileSync(join(repoRoot, "tools/poc-images.env"), "utf8");
  const image = /^COTURN_IMAGE=(\S+)$/m.exec(env)?.[1];
  if (!image) throw new Error("COTURN_IMAGE is missing in tools/poc-images.env");
  return image;
}

/** Starts coturn on a free loopback port; `stop()` removes the container. */
export async function startCoturn(): Promise<Coturn> {
  const secret = randomBytes(24).toString("hex");
  const port = await freePort();
  const minPort = await freePort();
  const maxPort = minPort + 20;
  const name = `gs-e2e-coturn-${process.pid}-${port}`;
  const docker = (...args: string[]) => execFileSync("docker", args, { encoding: "utf8" }).trim();
  const stop = () => {
    try {
      execFileSync("docker", ["rm", "-f", name], { stdio: "ignore" });
    } catch {
      // already gone
    }
  };
  try {
    // The image entrypoint evals its arguments: no shell characters in the values.
    docker(
      "run",
      "-d",
      "--name",
      name,
      "-p",
      `127.0.0.1:${port}:3478/udp`,
      "-p",
      `127.0.0.1:${minPort}-${maxPort}:${minPort}-${maxPort}/udp`,
      coturnImage(),
      "--log-file=stdout",
      "--simple-log",
      "--verbose",
      "--fingerprint",
      "--use-auth-secret",
      `--static-auth-secret=${secret}`,
      "--realm=localhost",
      "--listening-port=3478",
      `--min-port=${minPort}`,
      `--max-port=${maxPort}`,
      "--no-tcp-relay",
      "--no-tls",
      "--external-ip=127.0.0.1",
      "--allow-loopback-peers",
    );
  } catch (error) {
    stop();
    throw error;
  }
  try {
    await waitForStun(port);
  } catch (error) {
    stop();
    throw error;
  }
  return { port, secret, name, stop, logs: () => docker("logs", name) };
}

/**
 * Resolves once coturn answers a STUN Binding Request on 127.0.0.1:port/udp. `docker run -d`
 * returns before the container's network is set up; a browser launched in that window sees
 * `net::ERR_NETWORK_CHANGED` on its first loads. RFC 5389 section 6: 20-byte header, type 0x0001,
 * length 0, magic cookie 0x2112A442, 96-bit transaction id.
 */
async function waitForStun(port: number, timeoutMs = 30_000): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  const request = Buffer.alloc(20);
  request.writeUInt16BE(0x0001, 0);
  request.writeUInt32BE(0x2112a442, 4);
  randomBytes(12).copy(request, 8);
  while (Date.now() < deadline) {
    const answered = await new Promise<boolean>((resolve) => {
      const socket = createSocket("udp4");
      const done = (ok: boolean) => {
        clearTimeout(timer);
        socket.close();
        resolve(ok);
      };
      const timer = setTimeout(() => done(false), 1_000);
      socket.on("message", (msg) => done(msg.length >= 20 && msg.readUInt16BE(0) === 0x0101));
      socket.on("error", () => done(false));
      socket.send(request, port, "127.0.0.1", (err) => err && done(false));
    });
    if (answered) return;
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error(
    `coturn did not answer a STUN Binding Request on 127.0.0.1:${port} within ${timeoutMs / 1000} s`,
  );
}

/** The coturn the global setup started (`E2E_COTURN` reaches the workers), or undefined. */
export function sharedCoturn(): Pick<Coturn, "port" | "secret" | "logs"> | undefined {
  const raw = process.env.E2E_COTURN;
  if (!raw) return undefined;
  const { port, secret, name } = JSON.parse(raw) as Pick<Coturn, "port" | "secret" | "name">;
  return {
    port,
    secret,
    logs: () => execFileSync("docker", ["logs", name], { encoding: "utf8" }).trim(),
  };
}
