import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { assemble, pickArtifact } from "./pages-assemble.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const REPOSITORY = "ditschi/GuardedSleep";

function tree(files) {
  const dir = mkdtempSync(join(tmpdir(), "pages-assemble-"));
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), content);
  }
  return dir;
}

const sha = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");

const SITE = {
  "index.html": "<html>site</html>",
  "faq/index.html": "<html>faq</html>",
  "_astro/app.js": "console.log(1)",
};
const REPO = {
  "dev/repo/index-v1.jar": Buffer.from([0x50, 0x4b, 0x03, 0x04, 0xff, 0x00]),
  "dev/repo/guardedsleep-dev_100.apk": Buffer.from([0xde, 0xad, 0xbe, 0xef]),
};
const NO_LAN_CHANGE = join(tmpdir(), "pages-assemble-no-such-change");

function run(overrides = {}) {
  const siteDir = overrides.siteDir ?? tree(SITE);
  const repoDir = overrides.repoDir ?? tree(REPO);
  const outDir = join(mkdtempSync(join(tmpdir(), "pages-out-")), "out");
  const result = assemble({
    siteDir,
    repoDir,
    outDir,
    mode: "deploy",
    offlineLanChange: NO_LAN_CHANGE,
    ...overrides,
  });
  return { siteDir, repoDir, outDir, result };
}

function artifact(overrides = {}) {
  return {
    id: 1,
    name: "dev-fdroid-repo",
    expired: false,
    created_at: "2026-12-01T10:00:00Z",
    run: { head_branch: "main", event: "push", head_repository: REPOSITORY },
    ...overrides,
  };
}

test("site deploy keeps the dev repository", () => {
  // spec: project-website/site-deploy-keeps-the-dev-repository
  const { repoDir, outDir } = run();
  for (const file of ["dev/repo/index-v1.jar", "dev/repo/guardedsleep-dev_100.apk"]) {
    assert.equal(sha(join(outDir, "fdroid", file)), sha(join(repoDir, file)), file);
  }
  assert.equal(readFileSync(join(outDir, "index.html"), "utf8"), SITE["index.html"]);
});

test("new dev build deploys with the current site", () => {
  // spec: project-website/new-dev-build-deploys-with-the-current-site
  const newer = tree({
    ...REPO,
    "dev/repo/index-v1.jar": Buffer.from([1, 2, 3]),
    "dev/repo/guardedsleep-dev_101.apk": Buffer.from([9, 9]),
  });
  const { outDir } = run({ repoDir: newer });
  assert.deepEqual([...readFileSync(join(outDir, "fdroid/dev/repo/index-v1.jar"))], [1, 2, 3]);
  assert.ok(existsSync(join(outDir, "fdroid/dev/repo/guardedsleep-dev_101.apk")));
  for (const file of Object.keys(SITE)) {
    assert.equal(readFileSync(join(outDir, file), "utf8"), SITE[file], file);
  }
});

test("no dev repository artifact available", () => {
  // spec: project-website/no-dev-repository-artifact-available
  for (const list of [[], [artifact({ expired: true })]]) {
    assert.throws(() => pickArtifact(list, { repository: REPOSITORY }), /dev-fdroid-repo/);
  }
  const emptyRepo = tree({ "readme.txt": "no index here" });
  const outDir = join(mkdtempSync(join(tmpdir(), "pages-out-")), "out");
  assert.throws(
    () =>
      assemble({
        siteDir: tree(SITE),
        repoDir: emptyRepo,
        outDir,
        mode: "deploy",
        offlineLanChange: NO_LAN_CHANGE,
      }),
    /dev-fdroid-repo/,
  );
  assert.equal(existsSync(outDir), false, "no output tree is written");
});

test("site-only change deploys without the android pipeline", () => {
  // spec: project-website/site-only-change-deploys-without-the-android-pipeline
  const text = readFileSync(join(ROOT, ".github/workflows/pages.yml"), "utf8");
  const workflow = text;
  const on = workflow.slice(workflow.indexOf("\non:"), workflow.indexOf("\npermissions:"));
  assert.match(on, /push:\s*\n\s+branches: \[main\]\s*\n\s+paths:[\s\S]*"apps\/site\/\*\*"/);
  assert.match(on, /workflow_run:[^\n]*\n\s+workflows: \[android-native\]/);
  assert.match(on, /workflow_dispatch:/);
  const deploy = workflow.slice(workflow.indexOf("\n  deploy:"));
  const header = deploy.slice(0, deploy.indexOf("steps:"));
  assert.doesNotMatch(header, /needs:[^\n]*(gate|dev-apk|dev-repo|run)/);
  assert.match(deploy, /dev-fdroid-repo/);
  assert.match(deploy, /head_branch == ['"]main['"]/);
  assert.doesNotMatch(deploy, /gradle|emulator|android-build/i);
});

test("deploy before offline lan is built", () => {
  // spec: project-website/deploy-before-offline-lan-is-built
  const lan = tree({ "proposal.md": "active change" });
  const lanSite = tree({ ...SITE, "index.html": '<p data-lan-copy="">Works on Wi-Fi</p>' });
  // The deploy ships the dev F-Droid repository alone: no site file, a warning, no throw.
  const deployed = run({ siteDir: lanSite, offlineLanChange: lan, mode: "deploy" });
  assert.ok(!existsSync(join(deployed.outDir, "index.html")));
  assert.ok(existsSync(join(deployed.outDir, "fdroid/dev/repo/index-v1.jar")));
  assert.match(
    deployed.result.warnings.join("\n"),
    /warning: local Wi-Fi copy needs add-offline-lan archived; deploying the dev F-Droid repository without the site/,
  );
  const { result, outDir } = run({ siteDir: lanSite, offlineLanChange: lan, mode: "pr" });
  assert.match(result.warnings.join("\n"), /local Wi-Fi copy needs add-offline-lan archived/);
  assert.ok(existsSync(join(outDir, "index.html")));
  // Once the change is archived the copy is true and the deploy goes ahead.
  assert.doesNotThrow(() => run({ siteDir: lanSite, mode: "deploy" }));
});

test("a site file under fdroid is refused", () => {
  for (const path of ["fdroid/index.html", "fdroid/dev/repo/index-v1.jar"]) {
    assert.throws(() => run({ siteDir: tree({ ...SITE, [path]: "x" }) }), /fdroid/);
  }
});

test("an artifact from another branch, repository or event is refused", () => {
  const good = artifact({ id: 7 });
  const bad = [
    artifact({
      id: 8,
      run: { head_branch: "feature", event: "push", head_repository: REPOSITORY },
    }),
    artifact({
      id: 9,
      run: { head_branch: "main", event: "pull_request", head_repository: REPOSITORY },
    }),
    artifact({ id: 10, run: { head_branch: "main", event: "push", head_repository: "evil/fork" } }),
  ].map((a) => ({ ...a, created_at: "2026-12-05T10:00:00Z" }));
  assert.equal(pickArtifact([...bad, good], { repository: REPOSITORY }).id, 7);
  assert.throws(() => pickArtifact(bad, { repository: REPOSITORY }), /dev-fdroid-repo/);
  const dispatch = artifact({
    id: 11,
    created_at: "2026-12-06T10:00:00Z",
    run: { head_branch: "main", event: "workflow_dispatch", head_repository: REPOSITORY },
  });
  assert.equal(pickArtifact([good, dispatch], { repository: REPOSITORY }).id, 11);
});

test("a missing or unknown option fails with the usage", () => {
  const script = join(ROOT, "scripts/lib/pages-assemble.mjs");
  for (const args of [
    ["assemble", "--site"],
    ["assemble", "--site", "a", "--repo", "b"],
    ["assemble", "--site", "a", "--repo", "b", "--out", "c", "--bogus", "d"],
    ["select"],
  ]) {
    const result = spawnSync(process.execPath, [script, ...args], { encoding: "utf8" });
    assert.equal(result.status, 1, args.join(" "));
    assert.match(result.stderr, /usage: pages-assemble\.mjs/);
  }
});
