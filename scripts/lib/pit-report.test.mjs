import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "pit-report.mjs");
const gateScript = join(here, "mutants-gate.mjs");
const fx = (name) => join(here, "fixtures", "pit", name);

// Runs the real Kotlin report logic on a recorded PIT `mutations.xml`; Gradle never runs in these tests.
// A missing script fails explicitly instead of passing as an empty report.
function report(args) {
  assert.ok(existsSync(script), "scripts/lib/pit-report.mjs does not exist");
  const r = spawnSync(process.execPath, [script, ...args], { encoding: "utf8", timeout: 30_000 });
  return { status: r.status, out: `${r.stdout}${r.stderr}` };
}

test("a surviving mutation in platform code is listed and the exit code stays 0", () => {
  // spec: dev-toolchain/survivor-in-platform-code
  const { status, out } = report(["--report", fx("mutations-survivor.xml")]);
  assert.equal(status, 0, out);
  assert.match(out, /survived/i);
  assert.match(out, /org\.guardedsleep\.app\.media\.TalkPlayout/, "names the class");
  assert.match(out, /line 103/, "names the line");
  assert.ok(out.includes("removed call to org/guardedsleep/app/media/TalkSpeaker::stopChime"), out);
});

test("a report without survivors says so", () => {
  const { status, out } = report(["--report", fx("mutations-clean.xml")]);
  assert.equal(status, 0, out);
  assert.match(out, /no survivors/i);
});

test("a missing PIT report prints the SKIPPED line", () => {
  // spec: dev-toolchain/kotlin-mutation-tool-unavailable
  const { status, out } = report(["--report", fx("does-not-exist.xml")]);
  assert.equal(status, 0, out);
  assert.match(out, /^SKIPPED: kotlin mutants needs .+/m);
});

test("a failed PIT run names its reason in the SKIPPED line", () => {
  // spec: dev-toolchain/kotlin-mutation-tool-unavailable
  const { status, out } = report(["--reason", "the pitest plugin failed to run"]);
  assert.equal(status, 0, out);
  assert.match(out, /^SKIPPED: kotlin mutants needs the pitest plugin failed to run$/m);
});

test("the Rust result decides the exit code when Kotlin is skipped", () => {
  // spec: dev-toolchain/kotlin-mutation-tool-unavailable
  // A core survivor still fails the gate while the Kotlin step only reports its SKIPPED line.
  const kotlin = report(["--reason", "no Android build image"]);
  assert.equal(kotlin.status, 0, kotlin.out);
  const mutantsFx = join(here, "fixtures", "mutants");
  const rust = spawnSync(
    process.execPath,
    [
      gateScript,
      "--equivalent",
      join(mutantsFx, "equivalent-empty.toml"),
      "--changed",
      join(mutantsFx, "changed-core.txt"),
      "--outcomes",
      join(mutantsFx, "outcomes-core-survivor.json"),
    ],
    { encoding: "utf8", timeout: 30_000 },
  );
  assert.equal(rust.status, 1, `${rust.stdout}${rust.stderr}`);
});
