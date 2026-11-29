#!/usr/bin/env node
// Gate and report for `just mutants` (design: openspec/changes/archive/2026-11-29-add-spec-by-example-workflow, section 9).
//
//   node scripts/lib/mutants-gate.mjs --equivalent tools/mutants/equivalent.toml --changed <list> [--outcomes <mutants.out/outcomes.json>]
//   node scripts/lib/mutants-gate.mjs --equivalent tools/mutants/equivalent.toml --lint
//   node scripts/lib/mutants-gate.mjs --equivalent tools/mutants/equivalent.toml --print-exclude-re
//
// <list> holds the changed paths, one per line. Without a changed Rust file there is nothing to mutate.
// A mutant that survives in guardedsleep-core or guardedsleep-relay fails the gate unless an entry of
// equivalent.toml covers it (file, function, mutation, a reason of at least 10 characters). Survivors
// elsewhere are reported. An entry that matches more than one mutant of the run fails: it hides too much.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const GATED = ["crates/guardedsleep-core/", "crates/guardedsleep-relay/"];
const MIN_REASON = 10;
const FIELDS = ["file", "function", "mutation", "reason"];

/** Parses the `[[equivalent]]` tables of equivalent.toml (string values only, `#` comments). */
export function parseEquivalent(text) {
  const entries = [];
  const errors = [];
  let current = null;
  text.split("\n").forEach((raw, i) => {
    const line = raw.trim();
    if (!line || line.startsWith("#")) return;
    if (line === "[[equivalent]]") {
      current = { line: i + 1 };
      entries.push(current);
      return;
    }
    const m = line.match(/^([a-z_]+)\s*=\s*"((?:[^"\\]|\\.)*)"\s*(?:#.*)?$/);
    if (!m || !current) {
      errors.push(`equivalent.toml:${i + 1}: unsupported line: ${line}`);
      return;
    }
    current[m[1]] = m[2].replace(/\\(["\\])/g, "$1");
  });
  entries.forEach((e, n) => {
    for (const f of FIELDS) {
      if (!e[f]) errors.push(`equivalent.toml:${e.line}: entry ${n + 1} has no ${f}`);
    }
    if (e.reason && e.reason.trim().length < MIN_REASON) {
      errors.push(
        `equivalent.toml:${e.line}: entry ${n + 1} reason is shorter than ${MIN_REASON} characters: "${e.reason}"`,
      );
    }
  });
  return { entries, errors };
}

const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** The cargo-mutants `--exclude-re` pattern of an entry (mutant names read `file:line:col: <mutation>`). */
export function excludeRe(e) {
  const f = escapeRe(e.file);
  const m = escapeRe(e.mutation);
  const fn = escapeRe(e.function);
  return `${f}:\\d+:\\d+: (?:.*${m}.*${fn}|.*${fn}.*${m})`;
}

const mutantsOf = (outcomes) =>
  outcomes.outcomes.flatMap((o) =>
    o.scenario?.Mutant ? [{ ...o.scenario.Mutant, summary: o.summary }] : [],
  );
const matches = (e, m) =>
  m.file === e.file && m.function?.function_name === e.function && m.name.includes(e.mutation);

export function gate({ equivalentText, changed, outcomes }) {
  const { entries, errors } = parseEquivalent(equivalentText);
  const failures = [...errors];
  const report = [];
  if (!changed.some((p) => p.endsWith(".rs"))) {
    report.push("mutants: nothing to mutate for Rust (no Rust file in the diff)");
    return { failures, report };
  }
  if (!outcomes) {
    // cargo-mutants writes no outcomes.json when the diff holds no mutable code (comments, tests,
    // declarations); a failed run is caught earlier, by its exit status.
    report.push(
      "mutants: no mutants in the changed Rust code (cargo-mutants found nothing to test)",
    );
    return { failures, report };
  }
  const all = mutantsOf(outcomes);
  entries.forEach((e, n) => {
    const hit = all.filter((m) => matches(e, m));
    if (hit.length > 1) {
      failures.push(
        `equivalent.toml:${e.line}: entry ${n + 1} matches more than one mutant (${hit.length}): ${hit.map((m) => m.name).join("; ")}`,
      );
    }
  });
  const survivors = all.filter(
    (m) => m.summary === "MissedMutant" && !entries.some((e) => matches(e, m)),
  );
  for (const m of survivors) {
    if (GATED.some((g) => m.file.startsWith(g))) {
      failures.push(`surviving mutant in ${m.package}: ${m.name}`);
    } else {
      report.push(`survivor (report only) in ${m.package}: ${m.name}`);
    }
  }
  const { missed, caught, timeout, unviable } = outcomes;
  report.push(
    `mutants: ${all.length} tested, ${missed} missed, ${caught} caught, ${timeout} timeout, ${unviable} unviable (cargo-mutants ${outcomes.cargo_mutants_version})`,
  );
  return { failures, report };
}

const USAGE =
  "usage: mutants-gate.mjs --equivalent <toml> (--lint | --print-exclude-re | --changed <list> [--outcomes <json>])";

function parseCli() {
  try {
    const { values } = parseArgs({
      options: {
        equivalent: { type: "string" },
        changed: { type: "string" },
        outcomes: { type: "string" },
        lint: { type: "boolean" },
        "print-exclude-re": { type: "boolean" },
      },
      strict: true,
    });
    const run = values.lint || values["print-exclude-re"] || values.changed;
    if (!values.equivalent || !run) throw new Error("missing option");
    return values;
  } catch (e) {
    console.error(`${e.message}\n${USAGE}`);
    process.exit(2);
  }
}

function main() {
  const opts = parseCli();
  const equivalentText = readFileSync(opts.equivalent, "utf8");
  if (opts["print-exclude-re"]) {
    const { entries, errors } = parseEquivalent(equivalentText);
    if (errors.length > 0) {
      errors.forEach((e) => console.error(`mutants: FAIL ${e}`));
      process.exit(1);
    }
    entries.forEach((e) => console.log(excludeRe(e)));
    return;
  }
  let result;
  if (opts.lint) {
    result = { failures: parseEquivalent(equivalentText).errors, report: [] };
  } else {
    const changed = readFileSync(opts.changed, "utf8")
      .split("\n")
      .map((l) => l.trim())
      .filter(Boolean);
    const outcomes = opts.outcomes ? JSON.parse(readFileSync(opts.outcomes, "utf8")) : undefined;
    result = gate({ equivalentText, changed, outcomes });
  }
  result.report.forEach((l) => console.log(l));
  result.failures.forEach((f) => console.error(`mutants: FAIL ${f}`));
  if (result.failures.length > 0) process.exit(1);
  console.log("mutants: gate ok");
}

// fileURLToPath, not URL.pathname: the pathname keeps %20 for a path with spaces.
if (process.argv[1] === fileURLToPath(import.meta.url)) main();
