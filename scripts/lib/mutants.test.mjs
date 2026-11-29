import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "mutants-gate.mjs");
const fx = (name) => join(here, "fixtures", "mutants", name);

// Runs the real gate on recorded cargo-mutants output (`mutants.out/outcomes.json`); cargo-mutants
// itself never runs in these tests. A missing script fails explicitly instead of passing as "exit 1".
function gate({ outcomes, equivalent = "equivalent-empty.toml", changed }) {
  assert.ok(existsSync(script), "scripts/lib/mutants-gate.mjs does not exist");
  const args = ["--equivalent", fx(equivalent), "--changed", fx(changed)];
  if (outcomes) args.push("--outcomes", fx(outcomes));
  const r = spawnSync(process.execPath, [script, ...args], { encoding: "utf8", timeout: 30_000 });
  return { status: r.status, out: `${r.stdout}${r.stderr}` };
}

test("a surviving mutant in the core fails the gate", () => {
  // spec: dev-toolchain/surviving-mutant-in-the-core
  const { status, out } = gate({
    outcomes: "outcomes-core-survivor.json",
    changed: "changed-core.txt",
  });
  assert.equal(status, 1, out);
  assert.match(out, /crates\/guardedsleep-core\/src\/limiter\.rs/);
  assert.match(out, /61/, "names the line");
  assert.match(out, /replace && with \|\| in RateLimiter<K>::take/, "names the mutant");
});

test("an empty Rust diff has nothing to mutate", () => {
  // spec: dev-toolchain/no-rust-change
  const { status, out } = gate({ changed: "changed-none.txt" });
  assert.equal(status, 0, out);
  assert.match(out, /nothing to mutate for Rust/);
});

test("a survivor listed as equivalent with a reason passes", () => {
  const { status, out } = gate({
    outcomes: "outcomes-core-survivor.json",
    equivalent: "equivalent-core.toml",
    changed: "changed-core.txt",
  });
  assert.equal(status, 0, out);
});

test("an equivalent entry with a reason under 10 characters fails", () => {
  const { status, out } = gate({
    outcomes: "outcomes-core-survivor.json",
    equivalent: "equivalent-short-reason.toml",
    changed: "changed-core.txt",
  });
  assert.equal(status, 1, out);
  assert.match(out, /reason/);
});

test("an equivalent entry that hides more than one mutant fails", () => {
  const { status, out } = gate({
    outcomes: "outcomes-core-two-survivors.json",
    equivalent: "equivalent-too-broad.toml",
    changed: "changed-core.txt",
  });
  assert.equal(status, 1, out);
  assert.match(out, /more than one/);
});

test("a survivor outside core and relay is reported, not failed", () => {
  const { status, out } = gate({
    outcomes: "outcomes-other-survivor.json",
    changed: "changed-other.txt",
  });
  assert.equal(status, 0, out);
  assert.match(out, /guardedsleep-sim/);
  assert.match(out, /survivor/i);
});

test("a survivor in the relay fails the gate too", () => {
  const { status, out } = gate({
    outcomes: "outcomes-relay-survivor.json",
    changed: "changed-relay.txt",
  });
  assert.equal(status, 1, out);
  assert.match(out, /crates\/guardedsleep-relay\/src\/limiter\.rs/);
});

test("a run without survivors passes", () => {
  const { status, out } = gate({ outcomes: "outcomes-clean.json", changed: "changed-core.txt" });
  assert.equal(status, 0, out);
});

test("changed Rust code without any mutant reports it and passes", () => {
  const { status, out } = gate({ changed: "changed-core.txt" });
  assert.equal(status, 0, out);
  assert.match(out, /no mutants in the changed Rust code/);
});
