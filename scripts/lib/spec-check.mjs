#!/usr/bin/env node
// Spec check: every scenario of an enforced OpenSpec change needs a marked test, and every marker
// must name a known scenario. Design: openspec/changes/archive/2026-11-29-add-spec-by-example-workflow/design.md section 7.
//
//   node scripts/lib/spec-check.mjs [--root <dir>]
//
// Marker: `spec: <capability>/<slug>` in a comment, or a `"spec": "<capability>/<slug>"` JSON field.
// Slug: the scenario title in lowercase, every run of characters outside a-z0-9 becomes one `-`,
// trimmed at both ends. Scan paths: the `test paths:` list in the `context` of openspec/config.yaml
// (a line `test paths:` followed by indented `- <glob or directory>` lines).
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

export const slugify = (title) =>
  title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");

const SKIP_DIRS = new Set(["node_modules", "target", "build", ".gradle", ".git", ".worktrees"]);
const TEXT_EXT = /\.(kt|kts|rs|ts|mjs|js|json|md|yaml|yml|svelte|sh)$/;
const MAX_BYTES = 2_000_000;

const read = (p) => readFileSync(p, "utf8");
const subdirs = (p) =>
  existsSync(p) ? readdirSync(p, { withFileTypes: true }).filter((e) => e.isDirectory()) : [];

/** The `test paths:` list from the `context` of openspec/config.yaml. */
export function parseTestPaths(configText) {
  const lines = configText.split("\n");
  const start = lines.findIndex((l) => /^\s*test paths:\s*$/i.test(l));
  if (start < 0) return [];
  const paths = [];
  for (const line of lines.slice(start + 1)) {
    const m = line.match(/^\s*-\s+(.+?)\s*$/);
    if (!m) break;
    paths.push(m[1]);
  }
  return paths;
}

function globToRegExp(glob) {
  let re = "";
  for (let i = 0; i < glob.length; i++) {
    const c = glob[i];
    if (c === "*" && glob[i + 1] === "*") {
      re += glob[i + 2] === "/" ? "(?:.*/)?" : ".*";
      i += glob[i + 2] === "/" ? 2 : 1;
    } else if (c === "*") re += "[^/]*";
    else re += c.replace(/[.+?^${}()|[\]\\]/g, "\\$&");
  }
  // A directory entry covers everything below it.
  return new RegExp(`^${re}(?:/.*)?$`);
}

function* walk(dir) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (e.isDirectory()) {
      if (!SKIP_DIRS.has(e.name)) yield* walk(join(dir, e.name));
    } else if (e.isFile()) yield join(dir, e.name);
  }
}

/** Files (relative, forward slashes) matched by the scan globs. */
export function scanFiles(root, globs) {
  const files = new Set();
  for (const glob of globs) {
    const re = globToRegExp(glob);
    const prefix = glob
      .split("/")
      .slice(0, glob.split("/").findIndex((s) => s.includes("*")) >>> 0);
    const base = glob.includes("*") ? prefix.join("/") : glob;
    const start = join(root, base);
    if (!existsSync(start)) continue;
    const candidates = statSync(start).isDirectory() ? walk(start) : [start];
    for (const f of candidates) {
      const rel = relative(root, f).split("\\").join("/");
      if (re.test(rel) && TEXT_EXT.test(rel)) files.add(rel);
    }
  }
  return [...files].sort();
}

/** Requirements and scenarios of one spec file, with the delta section each belongs to. */
export function parseSpec(text) {
  const out = { renames: [], requirements: [] };
  let section = null;
  let req = null;
  let fenced = false;
  let from = null;
  for (const line of text.split("\n")) {
    if (/^\s*(```|~~~)/.test(line)) fenced = !fenced;
    if (fenced) continue;
    let m = line.match(/^##\s+(ADDED|MODIFIED|REMOVED|RENAMED)\s+Requirements/i);
    if (m) {
      section = m[1].toUpperCase();
      req = null;
      continue;
    }
    if (/^##\s/.test(line)) {
      // `## Requirements` opens a main spec; any other `## ` heading (Purpose, ...) keeps the section.
      if (/^##\s+Requirements/i.test(line)) section = "MAIN";
      continue;
    }
    if (section === "RENAMED") {
      const f = line.match(/FROM:\s*`?###\s*Requirement:\s*(.+?)`?\s*$/);
      const t = line.match(/TO:\s*`?###\s*Requirement:\s*(.+?)`?\s*$/);
      if (f) from = f[1];
      if (t && from) out.renames.push({ from, to: t[1] });
      continue;
    }
    m = line.match(/^###\s+Requirement:\s*(.+?)\s*$/);
    if (m) {
      req = { name: m[1], section: section ?? "MAIN", scenarios: [] };
      out.requirements.push(req);
      continue;
    }
    m = line.match(/^####\s+Scenario:\s*(.+?)\s*$/);
    if (m && req) req.scenarios.push({ title: m[1], slug: slugify(m[1]) });
  }
  return out;
}

function loadMain(root) {
  const caps = new Map();
  const dir = join(root, "openspec", "specs");
  for (const d of subdirs(dir)) {
    const file = join(dir, d.name, "spec.md");
    if (!existsSync(file)) continue;
    caps.set(d.name, {
      file: `openspec/specs/${d.name}/spec.md`,
      requirements: parseSpec(read(file)).requirements,
    });
  }
  return caps;
}

function loadChanges(root) {
  const dir = join(root, "openspec", "changes");
  const changes = [];
  for (const d of subdirs(dir)) {
    if (d.name === "archive") continue;
    const base = join(dir, d.name);
    const meta = existsSync(join(base, ".openspec.yaml")) ? read(join(base, ".openspec.yaml")) : "";
    const enforced =
      /^schema:\s*spec-by-example\s*$/m.test(meta) || /^x-spec-check:\s*enforce\s*$/m.test(meta);
    const specs = new Map();
    for (const c of subdirs(join(base, "specs"))) {
      const file = join(base, "specs", c.name, "spec.md");
      if (existsSync(file)) specs.set(c.name, parseSpec(read(file)));
    }
    const mapFile = join(base, "example-map.md");
    const tasksFile = join(base, "tasks.md");
    changes.push({
      name: d.name,
      enforced,
      // Section 0 (coordination, `0.x`) is done while proposing, so only a checked task outside it starts the change.
      started: existsSync(tasksFile) && /^\s*-\s*\[[xX]\]\s+(?!0\.)/m.test(read(tasksFile)),
      specs,
      exampleMap: existsSync(mapFile) ? read(mapFile) : null,
    });
  }
  return changes;
}

/** Open questions (`- [ ]` lines of the "Questions" section) of one example map. */
export function openQuestions(text) {
  const found = [];
  let level = 0;
  for (const line of text.split("\n")) {
    const h = line.match(/^(#{1,6})\s+(.*?)\s*$/);
    if (h) {
      if (level && h[1].length <= level) level = 0;
      if (!level && /^questions\b/i.test(h[2])) level = h[1].length;
      continue;
    }
    const q = level && line.match(/^\s*-\s*\[ \]\s*(.*?)\s*$/);
    if (q) found.push(q[1]);
  }
  return found;
}

const MARKER_CODE = /(?<![A-Za-z0-9_])spec:\s*([a-z0-9][a-z0-9-]*)\/([a-z0-9][a-z0-9-]*)/g;
const MARKER_JSON = /"spec"\s*:\s*"([a-z0-9][a-z0-9-]*)\/([a-z0-9][a-z0-9-]*)"/g;

function lastResultPasses(text) {
  const runs = [
    ...text.matchAll(/^\s*result:\s*(pass|fail)\s*\|\s*\d{4}-\d{2}-\d{2}\s*\|\s*\S+/gim),
  ];
  return runs.length > 0 && runs[runs.length - 1][1].toLowerCase() === "pass";
}

/** Markers as {key, file, counts}; an eval marker counts only when its last recorded result is a pass. */
export function collectMarkers(root, files) {
  const markers = [];
  for (const file of files) {
    const abs = join(root, file);
    if (statSync(abs).size > MAX_BYTES) continue;
    const text = read(abs);
    const isEval = /(^|\/)evals\//.test(file);
    const counts = isEval ? lastResultPasses(text) : true;
    for (const re of [MARKER_CODE, MARKER_JSON]) {
      for (const m of text.matchAll(re)) markers.push({ key: `${m[1]}/${m[2]}`, file, counts });
    }
  }
  return markers;
}

const isDelta = (r) => r.section === "ADDED" || r.section === "MODIFIED";

/** Scenario keys `<capability>/<slug>` of requirements of `section` in all active changes. */
function deltaKeys(changes, pick) {
  const keys = new Set();
  for (const ch of changes) {
    for (const [cap, spec] of ch.specs) {
      for (const r of spec.requirements.filter(pick)) {
        for (const s of r.scenarios) keys.add(`${cap}/${s.slug}`);
      }
    }
  }
  return keys;
}

/** Known scenarios: main specs minus requirements an active change removes, plus ADDED/MODIFIED. */
function knownScenarios(main, changes) {
  const known = new Set();
  for (const [cap, spec] of main) {
    for (const r of spec.requirements) for (const s of r.scenarios) known.add(`${cap}/${s.slug}`);
  }
  const removed = new Set();
  for (const ch of changes) {
    for (const [cap, spec] of ch.specs) {
      for (const r of spec.requirements.filter((x) => x.section === "REMOVED")) {
        const gone = main.get(cap)?.requirements.find((x) => x.name === r.name);
        for (const s of gone?.scenarios ?? []) removed.add(`${cap}/${s.slug}`);
      }
    }
  }
  const added = deltaKeys(changes, isDelta);
  for (const k of removed) if (!added.has(k)) known.delete(k);
  for (const k of added) known.add(k);
  return { known, removed };
}

function markerFailures(markers, { known, removed }) {
  return markers
    .filter((m) => !known.has(m.key))
    .map((m) => {
      const why = removed.has(m.key) ? "removed by an active change" : "no such scenario";
      return `stale marker: ${m.file}: spec: ${m.key} (${why})`;
    });
}

function openQuestionFailures(changes) {
  return changes.flatMap((ch) =>
    (ch.exampleMap ? openQuestions(ch.exampleMap) : []).map(
      (q) => `open question: change ${ch.name}: example-map.md: ${q}`,
    ),
  );
}

/** Enforced changes fail on duplicate scenarios, and on untested ones once started; every change gets a report line. */
function changeFindings(main, changes, tested) {
  const failures = [];
  const report = [];
  for (const ch of changes) {
    let total = 0;
    let unmarked = 0;
    for (const [cap, spec] of ch.specs) {
      const touchedByThis = new Set(spec.requirements.map((r) => r.name));
      const renamedFrom = new Set(spec.renames.map((r) => r.from));
      const mainScenarios = (main.get(cap)?.requirements ?? [])
        .filter((r) => !touchedByThis.has(r.name) && !renamedFrom.has(r.name))
        .flatMap((r) => r.scenarios.map((s) => ({ ...s, file: main.get(cap).file })));
      const seen = new Map();
      for (const r of spec.requirements.filter(isDelta)) {
        for (const s of r.scenarios) {
          total++;
          const key = `${cap}/${s.slug}`;
          if (!tested.has(key)) {
            unmarked++;
            if (ch.enforced && ch.started) {
              failures.push(
                `untested scenario: change ${ch.name}, capability ${cap}, scenario "${s.title}" (marker: spec: ${key})`,
              );
            }
          }
          if (ch.enforced && r.section === "ADDED") {
            const other = mainScenarios.find((x) => x.slug === s.slug);
            const prior = seen.get(s.slug);
            if (other || prior) {
              failures.push(
                `duplicate slug: change ${ch.name}, capability ${cap}: "${s.title}" (${s.slug}) already exists as "${other?.title ?? prior}" in ${other?.file ?? `change ${ch.name}`}`,
              );
            }
            seen.set(s.slug, s.title);
          }
        }
      }
    }
    if (total > 0) {
      report.push(
        `${ch.enforced ? "enforced" : "legacy"} change ${ch.name}: ${unmarked} of ${total} scenarios without a marked test${ch.enforced ? "" : " (report only)"}`,
      );
    }
  }
  return { failures, report };
}

/** Main specs: coverage and shared slugs (reported only). */
function mainSpecReport(main, tested) {
  const report = [];
  let total = 0;
  let unmarked = 0;
  for (const [cap, spec] of main) {
    const bySlug = new Map();
    for (const r of spec.requirements) {
      for (const s of r.scenarios) {
        total++;
        if (!tested.has(`${cap}/${s.slug}`)) unmarked++;
        bySlug.set(s.slug, [...(bySlug.get(s.slug) ?? []), s.title]);
      }
    }
    for (const [slug, titles] of bySlug) {
      if (titles.length > 1) {
        report.push(
          `duplicate slug in main spec ${cap}: "${titles[0]}" (${slug}) is shared by ${titles.length} scenarios in ${spec.file} (report only)`,
        );
      }
    }
  }
  report.push(`main specs: ${unmarked} of ${total} scenarios without a marked test (report only)`);
  return report;
}

export function check(root) {
  const configFile = join(root, "openspec", "config.yaml");
  const globs = existsSync(configFile) ? parseTestPaths(read(configFile)) : [];
  if (globs.length === 0) {
    return { failures: [`no "test paths:" list in the context of ${configFile}`], report: [] };
  }

  const main = loadMain(root);
  const changes = loadChanges(root);
  const markers = collectMarkers(root, scanFiles(root, globs));
  const tested = new Set(markers.filter((m) => m.counts).map((m) => m.key));

  const perChange = changeFindings(main, changes, tested);
  const failures = [
    ...markerFailures(markers, knownScenarios(main, changes)),
    ...openQuestionFailures(changes),
    ...perChange.failures,
  ];
  const report = [
    ...perChange.report,
    ...mainSpecReport(main, tested),
    `${markers.length} markers found, ${tested.size} scenarios with a counting marker`,
  ];
  return { failures, report };
}

function main() {
  const i = process.argv.indexOf("--root");
  const root =
    i > 0 ? process.argv[i + 1] : join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const { failures, report } = check(root);
  for (const l of report) console.log(`spec-check: ${l}`);
  for (const f of failures) console.error(`spec-check: FAIL ${f}`);
  if (failures.length > 0) {
    console.error(
      `spec-check: ${failures.length} failure(s). A marker is missing: add the test or the marker; stale: rename the marker. See docs/ci-gates.md (text-lint).`,
    );
    process.exit(1);
  }
  console.log("spec-check: ok");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
