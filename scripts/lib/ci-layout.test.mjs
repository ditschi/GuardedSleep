import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const dir = join(dirname(fileURLToPath(import.meta.url)), "..", "..", ".github", "workflows");
const files = readdirSync(dir).filter((f) => f.endsWith(".yml"));
const read = (f) => readFileSync(join(dir, f), "utf8");

// Splits the text under `jobs:` into blocks keyed by their 2-space job key.
function jobs(text) {
  const out = {};
  let cur = null;
  let inJobs = false;
  for (const line of text.split("\n")) {
    if (/^jobs:\s*$/.test(line)) inJobs = true;
    else if (/^\S/.test(line)) inJobs = false;
    if (!inJobs) continue;
    const m = /^ {2}([A-Za-z0-9_-]+):\s*$/.exec(line);
    if (m) {
      cur = m[1];
      out[cur] = "";
    } else if (cur) out[cur] += line + "\n";
  }
  return out;
}

const ciJobs = jobs(read("ci.yml"));
const runs = (job, recipe) => new RegExp(`run:\\s*just ${recipe}\\b`).test(ciJobs[job] ?? "");

// spec: dev-toolchain/a-workflow-sets-gs-test-ca
test("no workflow sets GS_TEST_CA", () => {
  for (const f of files) {
    assert.ok(!/^\s*GS_TEST_CA\s*:/m.test(read(f)), `${f} sets GS_TEST_CA`);
  }
});

// spec: dev-toolchain/android-pr-runs-build-and-tests-in-parallel
test("android-build builds and android-test tests, and nothing else in ci.yml does", () => {
  assert.ok(runs("android-build", "build-android"), "android-build must run just build-android");
  assert.ok(runs("android-test", "check-android"), "android-test must run just check-android");
  for (const [name, body] of Object.entries(ciJobs)) {
    for (const recipe of ["build-android", "check-android", "verify-android"]) {
      const owner =
        recipe === "build-android"
          ? "android-build"
          : recipe === "check-android"
            ? "android-test"
            : null;
      if (name !== owner) {
        assert.doesNotMatch(body, new RegExp(`just ${recipe}\\b`), `${name} runs just ${recipe}`);
      }
    }
  }
});

// spec: dev-toolchain/android-pr-runs-build-and-tests-in-parallel
test("ci-ok needs android-build and android-test, not android", () => {
  const body = ciJobs["ci-ok"] ?? "";
  const needs = /needs:\s*(\[[^\]]*\]|(?:\n\s+-\s*\S+)+)/.exec(body)?.[1] ?? "";
  const names = needs.match(/[A-Za-z0-9_-]+/g) ?? [];
  assert.ok(names.includes("android-build"), "ci-ok must need android-build");
  assert.ok(names.includes("android-test"), "ci-ok must need android-test");
  assert.ok(!names.includes("android"), "ci-ok must not need android");
});
