import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const script = join(root, "scripts", "release", "tag-check.sh");
const SHA = "0123456789abcdef0123456789abcdef01234567";

// The script reads versionName from a properties file and the gate runs from a recorded response of
// GET /repos/{repo}/actions/workflows/android-native.yml/runs?head_sha=<sha> (GS_GATE_RUNS_JSON).
const run = (over = {}) => ({
  head_sha: SHA,
  event: "workflow_dispatch",
  conclusion: "success",
  display_title: "android-native [ui_journey]: main",
  ...over,
});

function check(tag, { versionName = "0.1.0-alpha.2", runs = [run()] } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "tag-check-"));
  const props = join(dir, "version.properties");
  writeFileSync(props, `# comment\nversionName=${versionName}\n`);
  const json = join(dir, "runs.json");
  writeFileSync(json, JSON.stringify({ total_count: runs.length, workflow_runs: runs }));
  return spawnSync("bash", [script, tag, SHA], {
    encoding: "utf8",
    env: { ...process.env, VERSION_PROPERTIES: props, GS_GATE_RUNS_JSON: json },
  });
}

// spec: distribution/alpha-release
test("a matching tag with a green UI-journey gate run passes", () => {
  const r = check("android-v0.1.0-alpha.2");
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

// spec: distribution/tag-does-not-match-the-version-name
test("a tag that differs from versionName fails and names both versions", () => {
  const r = check("android-v0.1.0-alpha.3");
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /0\.1\.0-alpha\.3/);
  assert.match(r.stderr, /0\.1\.0-alpha\.2/);
});

// spec: distribution/tag-is-not-an-android-version-tag
test("a tag that is not android-v<semver> fails", () => {
  for (const tag of [
    "v0.1.0-alpha.2",
    "android-v0.1",
    "android-v0.1.0-alpha.2-",
    "android-0.1.0",
  ]) {
    const r = check(tag);
    assert.notEqual(r.status, 0, tag);
    assert.match(r.stderr, /android-v/, tag);
  }
});

// spec: distribution/no-green-gate-run-on-the-tagged-commit
test("without a successful UI-journey gate run on the commit it fails with the dispatch command", () => {
  const cases = {
    "no runs at all": [],
    "run failed": [run({ conclusion: "failure" })],
    "other commit": [run({ head_sha: "f".repeat(40) })],
    "no journey marker": [run({ display_title: "android-native: main" })],
    "marker in a push title": [run({ event: "push", display_title: "fix [ui_journey]" })],
    "marker in a PR title": [run({ event: "pull_request", display_title: "x [ui_journey]" })],
  };
  for (const [name, runs] of Object.entries(cases)) {
    const r = check("android-v0.1.0-alpha.2", { runs });
    assert.notEqual(r.status, 0, name);
    assert.match(r.stderr, /gh workflow run android-native\.yml/, name);
    assert.match(r.stderr, /ui_journey=true/, name);
  }
});
