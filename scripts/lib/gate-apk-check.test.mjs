import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const script = join(root, "scripts", "poc", "gate-apk-check.sh");

// Builds a fake APK (a zip) with empty entries; the check only looks at the listing.
function fakeApk(entries) {
  const dir = mkdtempSync(join(tmpdir(), "gate-apk-check-"));
  const stage = join(dir, "stage");
  mkdirSync(stage, { recursive: true });
  for (const e of entries) {
    mkdirSync(dirname(join(stage, e)), { recursive: true });
    writeFileSync(join(stage, e), "x");
  }
  const apk = join(dir, "fake.apk");
  const zipped = spawnSync("zip", ["-qr", apk, "."], { cwd: stage });
  assert.equal(zipped.status, 0, String(zipped.stderr));
  return apk;
}

function check(entries, strict) {
  const env = { ...process.env };
  delete env.GS_STRICT;
  if (strict) env.GS_STRICT = "1";
  return spawnSync("bash", [script, fakeApk(entries)], { encoding: "utf8", env });
}

// spec: dev-toolchain/embedded-ca-in-ci
test("GS_STRICT fails on an APK that embeds the test CA", () => {
  const r = check(["classes.dex", "res/raw/gs_test_ca"], true);
  assert.notEqual(r.status, 0, r.stdout + r.stderr);
  assert.match(r.stderr, /res\/raw\/gs_test_ca/);
});

// spec: dev-toolchain/embedded-ca-in-a-local-gate
test("without GS_STRICT an embedded test CA passes with a NOTE", () => {
  const r = check(["classes.dex", "res/raw/gs_test_ca"], false);
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.match(r.stdout + r.stderr, /^NOTE:.*system-CA/m);
});

// spec: dev-toolchain/embedded-ca-in-ci
test("a clean APK passes in both modes", () => {
  for (const strict of [true, false]) {
    const r = check(["classes.dex", "res/raw/other"], strict);
    assert.equal(r.status, 0, r.stdout + r.stderr);
  }
});
