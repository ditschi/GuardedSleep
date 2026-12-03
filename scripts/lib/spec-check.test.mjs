import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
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

test("a marker of a REMOVED scenario is stale", () => {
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
