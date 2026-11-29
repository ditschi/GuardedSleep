// Shared by the CLI tests of scripts/lib: runs a script with the current Node and returns its exit
// status and the combined output. A missing script fails explicitly (instead of passing as "exit 1"
// because node itself crashed).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { basename } from "node:path";

export function runCli(script, args = []) {
  assert.ok(existsSync(script), `scripts/lib/${basename(script)} does not exist`);
  const r = spawnSync(process.execPath, [script, ...args], { encoding: "utf8", timeout: 30_000 });
  return { status: r.status, out: `${r.stdout}${r.stderr}` };
}
