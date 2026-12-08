import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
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
  return { port, secret, name, stop, logs: () => docker("logs", name) };
}

/** The coturn the global setup started (its env vars reach the workers), or undefined. */
export function sharedCoturn(): Pick<Coturn, "port" | "secret" | "logs"> | undefined {
  const { E2E_COTURN_PORT, E2E_COTURN_SECRET, E2E_COTURN_NAME } = process.env;
  if (!E2E_COTURN_PORT || !E2E_COTURN_SECRET || !E2E_COTURN_NAME) return undefined;
  return {
    port: Number(E2E_COTURN_PORT),
    secret: E2E_COTURN_SECRET,
    logs: () => execFileSync("docker", ["logs", E2E_COTURN_NAME], { encoding: "utf8" }).trim(),
  };
}
