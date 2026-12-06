import assert from "node:assert/strict";
import { test } from "node:test";
import { whatsNew } from "./dev-whats-new.mjs";

const REPO = "https://github.com/ditschi/GuardedSleep";
const feat = "feat(parent-alerts): rework noise alerting (presets, pause, alert sequence) (#152)";

test("user-facing and internal commits: only user-facing lines, newest first, then the range link", () => {
  const text = whatsNew({
    subjects: ["ci: bump actions/checkout", feat, "fix: older fix"],
    from: "bf2d24d0",
    to: "93095dcd",
  });
  assert.equal(
    text,
    `- ${feat}\n- fix: older fix\nAll changes: ${REPO}/compare/bf2d24d0...93095dcd`,
  );
});

test("type filter accepts scope and breaking marker, rejects similar prefixes", () => {
  const text = whatsNew({
    subjects: ["feat!: a", "perf(core): b", "security(x)!: c", "feature: d", "fix:e", "docs: f"],
    from: "aaaaaaaa",
    to: "bbbbbbbb",
  });
  assert.equal(
    text.split("\n").slice(0, -1).join("|"),
    "- feat!: a|- perf(core): b|- security(x)!: c",
  );
});

test("only internal commits", () => {
  const text = whatsNew({
    subjects: ["ci: x", "test: y", "docs: z", "build: b", "chore: c", "refactor: r", "style: s"],
    from: "aaaaaaaa",
    to: "bbbbbbbb",
  });
  assert.equal(
    text,
    `No user-facing changes (build, tests, docs).\nAll changes: ${REPO}/compare/aaaaaaaa...bbbbbbbb`,
  );
});

test("too many changes: whole lines dropped from the end, '- and <n> more' and the link kept", () => {
  const subjects = Array.from(
    { length: 30 },
    (_, i) => `feat: change number ${i} ${"x".repeat(20)}`,
  );
  const text = whatsNew({ subjects, from: "aaaaaaaa", to: "bbbbbbbb" });
  assert.ok(text.length <= 500, `length ${text.length}`);
  const lines = text.split("\n");
  assert.equal(lines.at(-1), `All changes: ${REPO}/compare/aaaaaaaa...bbbbbbbb`);
  const kept = lines.filter((l) => l.startsWith("- feat:"));
  assert.equal(kept[0], subjects[0].replace(/^/, "- "));
  assert.equal(lines.at(-2), `- and ${30 - kept.length} more`);
  assert.ok(kept.length > 0 && kept.length < 30);
  // Dropping one more line would not have been needed: the next subject would not have fit.
  const next = `- ${subjects[kept.length]}`;
  const without = lines.slice(0, -2).join("\n");
  const moreLine = `- and ${30 - kept.length - 1} more`;
  assert.ok(
    `${without}\n${next}\n${moreLine}\nAll changes: ${REPO}/compare/aaaaaaaa...bbbbbbbb`.length >
      500,
  );
});

test("no verified previous build: fallback link for the new commit", () => {
  assert.equal(
    whatsNew({ subjects: [], from: "", to: "93095dcd" }),
    `Changes: ${REPO}/commits/93095dcd`,
  );
  assert.equal(
    whatsNew({ subjects: null, from: "aaaaaaaa", to: "93095dcd" }),
    `Changes: ${REPO}/commits/93095dcd`,
  );
});
