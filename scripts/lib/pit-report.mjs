#!/usr/bin/env node
// Kotlin mutation report for `just mutants` (design: openspec/changes/archive/2026-11-29-add-spec-by-example-workflow, section 9).
//
//   node scripts/lib/pit-report.mjs --report apps/android/platform/build/reports/pitest/debug/mutations.xml
//   node scripts/lib/pit-report.mjs --reason "<why PIT did not run>"
//
// Lists the PIT mutations that survived (SURVIVED) or that no test reached (NO_COVERAGE). It reports only:
// the exit code is always 0, the Rust gate decides `just mutants`. A missing report or --reason prints
// `SKIPPED: kotlin mutants needs <reason>`.
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const decode = (s) =>
  s
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&amp;/g, "&");
const tag = (xml, name) => decode(xml.match(new RegExp(`<${name}>([^<]*)</${name}>`))?.[1] ?? "");

/** Mutations of a PIT `mutations.xml` as {status, cls, method, line, mutator, description}. */
export function parseMutations(xml) {
  return [...xml.matchAll(/<mutation\b([^>]*)>([\s\S]*?)<\/mutation>/g)].map(([, attrs, body]) => ({
    status: attrs.match(/status='(\w+)'/)?.[1] ?? "UNKNOWN",
    cls: tag(body, "mutatedClass"),
    method: tag(body, "mutatedMethod"),
    line: tag(body, "lineNumber"),
    mutator: tag(body, "mutator").split(".").pop(),
    description: tag(body, "description"),
  }));
}

export function report(xml) {
  const all = parseMutations(xml);
  const open = all.filter((m) => m.status === "SURVIVED" || m.status === "NO_COVERAGE");
  const lines = [];
  for (const m of open) {
    const kind = m.status === "SURVIVED" ? "survived" : "no coverage";
    lines.push(
      `kotlin mutant ${kind} (report only): ${m.cls}.${m.method} line ${m.line}: ${m.description} [${m.mutator}]`,
    );
  }
  const killed = all.filter((m) => m.status === "KILLED" || m.status === "TIMED_OUT").length;
  lines.push(
    open.length === 0
      ? `kotlin mutants: no survivors (${killed} of ${all.length} mutations killed)`
      : `kotlin mutants: ${open.length} of ${all.length} mutations not killed (report only)`,
  );
  return lines;
}

function main() {
  let values;
  try {
    ({ values } = parseArgs({
      options: { report: { type: "string" }, reason: { type: "string" } },
      strict: true,
    }));
  } catch (e) {
    console.error(
      `${e.message}\nusage: pit-report.mjs (--report <mutations.xml> | --reason <text>)`,
    );
    process.exit(2);
  }
  const { reason, report: file } = values;
  if (reason) {
    console.log(`SKIPPED: kotlin mutants needs ${reason}`);
  } else if (!file || !existsSync(file)) {
    console.log(`SKIPPED: kotlin mutants needs a PIT report (${file ?? "none given"} is missing)`);
  } else {
    report(readFileSync(file, "utf8")).forEach((l) => console.log(l));
  }
}

// fileURLToPath, not URL.pathname: the pathname keeps %20 for a path with spaces.
if (process.argv[1] === fileURLToPath(import.meta.url)) main();
