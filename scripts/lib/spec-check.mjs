#!/usr/bin/env node
// Spec check: every scenario of an enforced OpenSpec change needs a marked test, and every marker
// must name a known scenario. Design: openspec/changes/archive/2026-11-29-add-spec-by-example-workflow/design.md section 7.
//
//   node scripts/lib/spec-check.mjs [--root <dir>] [--all]
//
// `--all` requires every scenario of every enforced change (use it for a change being archived).
// Tasks may name the scenarios they deliver, see parseTasks and requiredKeys.
// A marker of a scenario that an active change REMOVES fails only once that change is fully
// implemented (every task outside section 0 ticked) or with `--all`; before that it is one report line per change.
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

/** Every task outside section 0 is ticked (and there is one): the change is built. */
function isImplemented(tasks) {
  const own = tasks.filter((t) => !/^0[.\s]/.test(t.id));
  return own.length > 0 && own.every((t) => t.done);
}

function loadChanges(root, all = false) {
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
    const tasksText = existsSync(tasksFile) ? read(tasksFile) : "";
    // Section 0 (coordination, `0.x`) is done while proposing, so only a checked task outside it starts the change.
    const started = /^\s*-\s*\[[xX]\]\s+(?!0\.)/m.test(tasksText);
    changes.push({
      name: d.name,
      enforced,
      tasks: parseTasks(tasksText),
      implemented: isImplemented(parseTasks(tasksText)),
      required: requiredKeys(parseTasks(tasksText), started, all),
      specs,
      exampleMap: existsSync(mapFile) ? read(mapFile) : null,
    });
  }
  return changes;
}

const TASK_LINE = /^\s*-\s*\[( |x|X)\]\s+(\S+)/;
const SCENARIOS_LINE = /\bScenarios?:(.*)$/;
const SCENARIO_KEY = /`([a-z0-9][a-z0-9-]*\/[a-z0-9][a-z0-9-]*)`/g;

/**
 * Tasks of a tasks.md: `{id, done, keys}`. A task is a checkbox line plus the lines below it up to
 * the next checkbox or heading. It names the scenarios it delivers with `Scenarios:` followed by
 * `<capability>/<slug>` keys in backticks, on its own line or any continuation line (design:
 * openspec/changes/slice-aware-spec-check/design.md).
 */
export function parseTasks(text) {
  const tasks = [];
  // A `Scenarios:` line under a heading, before the first task of that section, names the scenarios
  // of the whole slice: they count as delivered when every task of the section is ticked.
  let section = null;
  const closeSection = () => {
    if (section?.keys.length) {
      const done = section.members.length > 0 && section.members.every((t) => t.done);
      tasks.push({ id: section.title, done, keys: section.keys });
    }
  };
  for (const line of text.split("\n")) {
    const t = line.match(TASK_LINE);
    if (/^#{1,6}\s/.test(line)) {
      closeSection();
      section = { title: line.replace(/^#+\s*/, ""), members: [], keys: [] };
      continue;
    }
    if (t) {
      const task = { id: t[2], done: t[1] !== " ", keys: [] };
      tasks.push(task);
      section?.members.push(task);
    }
    const named = line.match(SCENARIOS_LINE);
    if (!named) continue;
    const keys = [...named[1].matchAll(SCENARIO_KEY)].map((m) => m[1]);
    const owner = section && section.members.length === 0 ? section : tasks.at(-1);
    owner?.keys.push(...keys);
  }
  closeSection();
  return tasks;
}

/**
 * Which scenario keys of a change need a marker, as a predicate; null while none does.
 *  - all tasks ticked (or `all`): every scenario;
 *  - some task names scenarios: those of the ticked tasks (slice-aware);
 *  - otherwise (no task names any): every scenario once a task outside section 0 is ticked.
 */
export function requiredKeys(tasks, startedByOldRule, all = false) {
  if (all || (tasks.length > 0 && tasks.every((t) => t.done))) return () => true;
  if (tasks.some((t) => t.keys.length > 0)) {
    const keys = new Set(tasks.filter((t) => t.done).flatMap((t) => t.keys));
    return keys.size > 0 ? (key) => keys.has(key) : null;
  }
  return startedByOldRule ? () => true : null;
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
  const removed = new Map(); // key -> names of the changes that remove it
  for (const ch of changes) {
    for (const [cap, spec] of ch.specs) {
      for (const r of spec.requirements.filter((x) => x.section === "REMOVED")) {
        const gone = main.get(cap)?.requirements.find((x) => x.name === r.name);
        for (const s of gone?.scenarios ?? []) {
          const key = `${cap}/${s.slug}`;
          removed.set(key, [...(removed.get(key) ?? []), ch.name]);
        }
      }
    }
  }
  const added = deltaKeys(changes, isDelta);
  for (const k of removed.keys()) if (!added.has(k)) known.delete(k);
  for (const k of added) known.add(k);
  return { known, removed };
}

/** Markers of removed scenarios fail once a removing change is built (or with `all`); until then they are only reported. */
function markerFindings(markers, { known, removed }, changes, all) {
  const done = new Set(changes.filter((c) => c.implemented).map((c) => c.name));
  const failures = [];
  const pending = new Map();
  for (const m of markers.filter((x) => !known.has(x.key))) {
    const by = removed.get(m.key);
    if (!by) {
      failures.push(`stale marker: ${m.file}: spec: ${m.key} (no such scenario)`);
    } else if (all || by.some((n) => done.has(n))) {
      failures.push(`stale marker: ${m.file}: spec: ${m.key} (removed by an active change)`);
    } else {
      for (const n of by) pending.set(n, (pending.get(n) ?? 0) + 1);
    }
  }
  const report = [...pending].map(
    ([n, c]) =>
      `change ${n}: ${c} markers point at scenarios it removes (report only until its tasks are done)`,
  );
  return { failures, report };
}

function openQuestionFailures(changes) {
  return changes.flatMap((ch) =>
    (ch.exampleMap ? openQuestions(ch.exampleMap) : []).map(
      (q) => `open question: change ${ch.name}: example-map.md: ${q}`,
    ),
  );
}

/** Enforced changes fail on a task that names an unknown scenario. */
function taskKeyFailures(ch) {
  if (!ch.enforced) return [];
  const own = new Set(
    [...ch.specs].flatMap(([cap, spec]) =>
      spec.requirements.filter(isDelta).flatMap((r) => r.scenarios.map((s) => `${cap}/${s.slug}`)),
    ),
  );
  return ch.tasks.flatMap((t) =>
    t.keys
      .filter((k) => !own.has(k))
      .map(
        (k) =>
          `unknown scenario: change ${ch.name}, task ${t.id} names ${k}, which no delta spec of the change defines`,
      ),
  );
}

/** Enforced changes fail on duplicate scenarios, and on untested ones the tasks have reached; every change gets a report line. */
function changeFindings(main, changes, tested) {
  const failures = [];
  const report = [];
  for (const ch of changes) {
    failures.push(...taskKeyFailures(ch));
    let total = 0;
    let unmarked = 0;
    let required = 0;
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
            if (ch.required?.(key)) required++;
            if (ch.enforced && ch.required?.(key)) {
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
        `${ch.enforced ? "enforced" : "legacy"} change ${ch.name}: ${unmarked} of ${total} scenarios without a marked test${ch.enforced ? ` (${required} of them required by the ticked tasks)` : " (report only)"}`,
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

export function check(root, { all = false } = {}) {
  const configFile = join(root, "openspec", "config.yaml");
  const globs = existsSync(configFile) ? parseTestPaths(read(configFile)) : [];
  if (globs.length === 0) {
    return { failures: [`no "test paths:" list in the context of ${configFile}`], report: [] };
  }

  const main = loadMain(root);
  const changes = loadChanges(root, all);
  const markers = collectMarkers(root, scanFiles(root, globs));
  const tested = new Set(markers.filter((m) => m.counts).map((m) => m.key));

  const perChange = changeFindings(main, changes, tested);
  const markerResult = markerFindings(markers, knownScenarios(main, changes), changes, all);
  const failures = [
    ...markerResult.failures,
    ...openQuestionFailures(changes),
    ...perChange.failures,
  ];
  const report = [
    ...perChange.report,
    ...markerResult.report,
    ...mainSpecReport(main, tested),
    `${markers.length} markers found, ${tested.size} scenarios with a counting marker`,
  ];
  return { failures, report };
}

function main() {
  const i = process.argv.indexOf("--root");
  const root =
    i > 0 ? process.argv[i + 1] : join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const { failures, report } = check(root, { all: process.argv.includes("--all") });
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
