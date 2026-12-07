import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const schemaDir = join(root, "openspec", "schemas", "spec-by-example");
const SCHEMA_MISSING = "openspec/schemas/spec-by-example does not exist";

// The pinned openspec (mise.toml); `openspec` on PATH may be another version.
const which = spawnSync("mise", ["which", "openspec"], { cwd: root, encoding: "utf8" });
const openspec = which.status === 0 ? which.stdout.trim() : "openspec";
const env = { ...process.env, OPENSPEC_TELEMETRY: "0", DO_NOT_TRACK: "1", NO_COLOR: "1" };
const cli = (args, cwd) =>
  spawnSync(openspec, args, { cwd, env, encoding: "utf8", timeout: 60_000 });

const temps = [];
after(() => temps.forEach((d) => rmSync(d, { recursive: true, force: true })));

const requireSchema = () => assert.ok(existsSync(join(schemaDir, "schema.yaml")), SCHEMA_MISSING);

test("specs are blocked by the example map", () => {
  // spec: dev-toolchain/specs-without-an-example-map
  requireSchema();
  const project = mkdtempSync(join(tmpdir(), "spec-by-example-"));
  temps.push(project);
  mkdirSync(join(project, "openspec", "schemas"), { recursive: true });
  writeFileSync(join(project, "openspec", "config.yaml"), "schema: spec-by-example\n");
  cpSync(schemaDir, join(project, "openspec", "schemas", "spec-by-example"), { recursive: true });

  const created = cli(["new", "change", "x"], project);
  assert.equal(created.status, 0, created.stdout + created.stderr);
  const status = cli(["status", "--change", "x", "--json"], project);
  assert.equal(status.status, 0, status.stdout + status.stderr);
  const json = JSON.parse(status.stdout);
  assert.equal(json.schemaName, "spec-by-example");
  const specs = json.artifacts.find((a) => a.id === "specs");
  assert.ok(specs, "specs artifact is listed");
  assert.equal(specs.status, "blocked");
  assert.ok(specs.missingDeps.includes("example-map"), JSON.stringify(specs));
});

test("an existing change keeps its schema", () => {
  // spec: dev-toolchain/existing-change-keeps-its-schema
  requireSchema(); // both schemas must coexist in the repo
  // Any active spec-driven change will do; a fixed name breaks when that change is archived.
  const changesDir = join(root, "openspec", "changes");
  const metaOf = (name) => join(changesDir, name, ".openspec.yaml");
  const change = readdirSync(changesDir).find(
    (name) =>
      existsSync(metaOf(name)) &&
      /^schema:\s*spec-driven\s*$/m.test(readFileSync(metaOf(name), "utf8")),
  );
  assert.ok(change, "an active spec-driven change exists");
  const meta = readFileSync(metaOf(change), "utf8");
  assert.match(meta, /^schema:\s*spec-driven\s*$/m);
  const status = cli(["status", "--change", change, "--json"], root);
  assert.equal(status.status, 0, status.stdout + status.stderr);
  assert.equal(JSON.parse(status.stdout).schemaName, "spec-driven");
  const valid = cli(["validate", change, "--strict", "--no-interactive"], root);
  assert.equal(valid.status, 0, valid.stdout + valid.stderr);
});

// Words that would tie the generic workflow to this project.
const PROJECT_WORDS = [
  /guardedsleep/i,
  /`just\s+[a-z]/, // a recipe call; the plain English word \"just\" is fine
  /\bjust (setup|fmt|lint|test|gen|build|e2e|gate|ci|spec-check|mutants)\b/,
  /crates\//,
  /apps\//,
  /link-supervision/,
  /\bpairing\b/i,
  /TestPhones/,
  /gs-scenario/,
  /cargo-mutants/,
  /\bPIT\b/,
];

function* files(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) yield* files(p);
    else yield p;
  }
}

test("the schema and skills name nothing of this project", () => {
  // spec: dev-toolchain/schema-copied-to-another-project
  requireSchema();
  const dirs = [
    schemaDir,
    join(root, ".claude", "skills", "example-mapping"),
    join(root, ".claude", "skills", "atdd"),
  ].filter(existsSync);
  const hits = [];
  for (const dir of dirs) {
    for (const file of files(dir)) {
      const text = readFileSync(file, "utf8");
      for (const word of PROJECT_WORDS) if (word.test(text)) hits.push(`${file}: ${word}`);
    }
  }
  assert.deepEqual(hits, []);
});
