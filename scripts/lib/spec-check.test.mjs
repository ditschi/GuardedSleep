import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { parseTasks, requiredKeys } from "./spec-check.mjs";
import { runCli } from "./test-cli.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "spec-check.mjs");
const fixtures = join(here, "fixtures", "spec-check");

// Runs the real CLI against a fixture tree: `node spec-check.mjs --root <fixture>`.
const run = (fixture) => runCli(script, ["--root", join(fixtures, fixture)]);

test("marked Kotlin test", () => {
  // spec: dev-toolchain/marked-kotlin-test
  const { status, out } = run("marked-kotlin-test");
  assert.equal(status, 0, out);
});

test("title with punctuation", () => {
  // spec: dev-toolchain/title-with-punctuation
  // Both titles only match their markers when the slug rule is exact.
  const { status, out } = run("title-with-punctuation");
  assert.equal(status, 0, out);
});

test("scenario without a test", () => {
  // spec: dev-toolchain/scenario-without-a-test
  const { status, out } = run("scenario-without-a-test");
  assert.equal(status, 1, out);
  assert.match(out, /add-untested/);
  assert.match(out, /dev-toolchain/);
  assert.match(out, /Nobody tests this/);
});

test("proposed change not started", () => {
  // spec: dev-toolchain/proposed-change-not-started
  // No checked task, or no tasks.md at all: the unmarked scenario is reported, not failed.
  for (const fixture of [
    "proposed-change-not-started",
    "change-without-tasks",
    "proposal-with-coordination-done",
  ]) {
    const { status, out } = run(fixture);
    assert.equal(status, 0, `${fixture}: ${out}`);
    assert.match(out, /add-untested: 1 of 1 scenarios/, `${fixture}: the report still counts it`);
  }
});

test("legacy change is not enforced", () => {
  // spec: dev-toolchain/legacy-change-is-not-enforced
  const { status, out } = run("legacy-change-is-not-enforced");
  assert.equal(status, 0, out);
  assert.match(out, /legacy-one/);
  assert.match(out, /\b2\b/, "the report counts the two unmarked scenarios");
});

test("duplicate slug added", () => {
  // spec: dev-toolchain/duplicate-slug-added
  const { status, out } = run("duplicate-slug-added");
  assert.equal(status, 1, out);
  assert.match(out, /add-dup/);
  assert.match(out, /Same name/);
  assert.match(out, /openspec\/specs\/dev-toolchain/, "names the existing main scenario too");
  // The fixture's change has no tasks.md: the duplicate fails even before the change has started.
});

test("stale marker", () => {
  // spec: dev-toolchain/stale-marker
  const { status, out } = run("stale-marker");
  assert.equal(status, 1, out);
  assert.match(out, /StaleTest\.kt/);
  assert.match(out, /dev-toolchain\/old-name/);
});

test("open question left", () => {
  // spec: dev-toolchain/open-question-left
  const { status, out } = run("open-question-left");
  assert.equal(status, 1, out);
  assert.match(out, /add-open/);
  assert.match(out, /What happens when the parent never answers\?/);
  assert.doesNotMatch(out, /Answered one/, "a `- [x]` question is answered");
});

test("an open question in an archived example map is ignored", () => {
  const { status, out } = run("archived-open-question-ignored");
  assert.equal(status, 0, out);
});

test("eval without a recorded pass", () => {
  // spec: dev-toolchain/eval-without-a-recorded-pass
  for (const fixture of ["eval-missing", "eval-fail"]) {
    const { status, out } = run(fixture);
    assert.equal(status, 1, `${fixture}: ${out}`);
    assert.match(out, /Vague example/, fixture);
  }
  // The last result line counts: an earlier fail followed by a pass is tested, the reverse is not.
  const pass = run("eval-pass");
  assert.equal(pass.status, 0, pass.out);
  const lastFail = run("eval-last-fail");
  assert.equal(lastFail.status, 1, lastFail.out);
  assert.match(lastFail.out, /Vague example/);
});

test("a MODIFIED scenario overrides the main-spec scenario of its requirement", () => {
  const { status, out } = run("modified-overrides-main");
  assert.equal(status, 0, out);
});

test("a marker of a scenario removed by an unfinished change is only reported", () => {
  // spec: dev-toolchain/marker-of-a-removed-scenario
  const { status, out } = run("removed-marker-unticked");
  assert.equal(status, 0, out);
  assert.match(out, /change drop-it: 1 markers point at scenarios it removes/);
  const all = runCli(script, ["--root", join(fixtures, "removed-marker-unticked"), "--all"]);
  assert.equal(all.status, 1, all.out);
  assert.match(all.out, /dev-toolchain\/gone-soon/);
});

test("a marker of a REMOVED scenario is stale once the change is fully implemented", () => {
  // spec: dev-toolchain/marker-of-a-removed-scenario
  const { status, out } = run("removed-marker-stale");
  assert.equal(status, 1, out);
  assert.match(out, /gone\.test\.ts/);
  assert.match(out, /dev-toolchain\/gone-soon/);
});

test("a slug shared by two scenarios of one main spec is reported, not failed", () => {
  // spec: dev-toolchain/duplicate-slug-in-a-main-spec
  const { status, out } = run("duplicate-in-main");
  assert.equal(status, 0, out);
  assert.match(out, /link-supervision/);
  assert.match(out, /Twice/i);
});

test("a spec field in a gs-scenario JSON file counts as a marker", () => {
  const { status, out } = run("json-marker");
  assert.equal(status, 0, out);
});

test("a ticked task that names its scenarios requires only those", () => {
  // spec: dev-toolchain/ticked-task-names-its-scenarios
  // 1.1 (ticked) names the first scenario, which has its marker. 1.2 (open) names the second, which
  // has none. 1.3 (ticked) names nothing and adds no requirement.
  const { status, out } = run("slice-ticked-task-marked");
  assert.equal(status, 0, out);
  assert.match(out, /1 of 2 scenarios without a marked test \(0 of them required/);
});

test("a ticked task whose named scenario has no test fails and names only that scenario", () => {
  // spec: dev-toolchain/ticked-task-names-its-scenarios
  const { status, out } = run("slice-ticked-task-unmarked");
  assert.equal(status, 1, out);
  assert.match(out, /First slice scenario/);
  assert.doesNotMatch(out, /FAIL.*Second slice scenario/);
});

test("scenarios of tasks that are still open are only counted", () => {
  // spec: dev-toolchain/scenario-of-an-open-task
  const { status, out } = run("slice-unticked-names");
  assert.equal(status, 0, out);
  assert.match(out, /2 of 2 scenarios without a marked test \(0 of them required/);
});

test("every scenario is required once all tasks are ticked", () => {
  // spec: dev-toolchain/all-tasks-ticked
  const { status, out } = run("slice-all-ticked");
  assert.equal(status, 1, out);
  assert.match(out, /Second slice scenario/);
  assert.doesNotMatch(out, /FAIL.*First slice scenario/);
});

test("--all requires every scenario of an enforced change, as when it is archived", () => {
  // spec: dev-toolchain/archiving-requires-every-scenario
  const args = ["--root", join(fixtures, "slice-unticked-names"), "--all"];
  const { status, out } = runCli(script, args);
  assert.equal(status, 1, out);
  assert.match(out, /First slice scenario/);
  assert.match(out, /Second slice scenario/);
});

test("a task that names a scenario no delta spec defines fails", () => {
  // spec: dev-toolchain/task-names-an-unknown-scenario
  const { status, out } = run("slice-unknown-scenario");
  assert.equal(status, 1, out);
  assert.match(out, /task 1\.1/);
  assert.match(out, /dev-toolchain\/no-such-scenario/);
});

test("parseTasks reads the scenarios on the task line and on its continuation lines", () => {
  const tasks = parseTasks(
    [
      "## 1. Slice",
      "- [x] 1.1 On the line. Scenarios: `a/one`, `a/two`",
      "- [ ] 1.2 Below",
      "  Scenarios: `b/three`",
      "  - Scenarios: `b/four`",
      "",
      "- [x] 1.3a No names, prose mentions `not/a-scenario-list`",
    ].join("\n"),
  );
  assert.deepEqual(
    tasks.map((t) => [t.id, t.done, t.keys]),
    [
      ["1.1", true, ["a/one", "a/two"]],
      ["1.2", false, ["b/three", "b/four"]],
      ["1.3a", true, []],
    ],
  );
});

test("parseTasks: a Scenarios line under a heading belongs to the slice and counts when it is done", () => {
  const text = [
    "## 1. Slice one",
    "",
    "Scenarios: `a/one`.",
    "",
    "- [x] 1.1 Red",
    "- [x] 1.2 Green",
    "## 2. Slice two",
    "Scenarios: `a/two`",
    "- [x] 2.1 Red",
    "- [ ] 2.2 Green",
  ].join("\n");
  const tasks = parseTasks(text);
  const slices = tasks.filter((t) => t.keys.length > 0).map((t) => [t.done, t.keys]);
  assert.deepEqual(slices, [
    [true, ["a/one"]],
    [false, ["a/two"]],
  ]);
});

test("requiredKeys: all ticked, named, or the old started rule", () => {
  const t = (id, done, ...keys) => ({ id, done, keys });
  assert.equal(requiredKeys([], true)?.("x/y"), true, "old rule once started, with no tasks named");
  assert.equal(requiredKeys([t("1.1", false)], false), null, "nothing ticked");
  assert.equal(
    requiredKeys([t("1.1", true)], true)("x/y"),
    true,
    "ticked task without names: old rule",
  );
  const sliced = [t("1.1", true, "a/one"), t("1.2", false, "a/two")];
  assert.equal(requiredKeys(sliced, true)("a/one"), true);
  assert.equal(requiredKeys(sliced, true)("a/two"), false);
  assert.equal(requiredKeys(sliced, true)("a/other"), false, "unnamed scenario waits for the end");
  assert.equal(requiredKeys([t("1.1", true), t("1.2", true, "a/one")], true)("a/other"), true);
  assert.equal(requiredKeys(sliced, false, true)("a/two"), true, "--all");
});
