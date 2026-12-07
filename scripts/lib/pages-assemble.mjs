#!/usr/bin/env node
// Assembles the GitHub Pages site: the built project website plus the dev F-Droid repository, so
// that every deploy carries both (add-project-website, design D2 and D7). While the local Wi-Fi
// copy is unbuilt, a deploy carries the repository alone.
//
//   node scripts/lib/pages-assemble.mjs select  --repository owner/name        # prints id= and run_id=
//   node scripts/lib/pages-assemble.mjs assemble --site <dir> --repo <dir> --out <dir> --mode deploy|pr
//
// `select` needs the `gh` CLI and GH_TOKEN with `actions: read`. `assemble` validates everything
// before it writes the output tree, so a refused deploy leaves nothing behind.
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

const ARTIFACT = "dev-fdroid-repo";
const INDEX = "dev/repo/index-v1.jar";
const ACCEPTED_EVENTS = new Set(["push", "workflow_dispatch"]);
const LAN_MESSAGE = "local Wi-Fi copy needs add-offline-lan archived";
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

/**
 * Newest unexpired `dev-fdroid-repo` artifact whose run was on `main` of this repository and was
 * started by a push or a manual dispatch. Anything else could carry a tampered repository.
 * Each candidate is a REST artifact joined with its run: `{ id, name, expired, created_at, run }`.
 */
export function pickArtifact(candidates, { repository }) {
  const usable = candidates
    .filter(
      (a) =>
        a.name === ARTIFACT &&
        !a.expired &&
        a.run?.head_branch === "main" &&
        a.run?.head_repository === repository &&
        ACCEPTED_EVENTS.has(a.run?.event),
    )
    .sort((a, b) => Date.parse(b.created_at) - Date.parse(a.created_at));
  if (usable.length === 0) {
    throw new Error(
      `no unexpired ${ARTIFACT} artifact from main of ${repository} (push or workflow_dispatch). ` +
        "Dispatch the android-native workflow on main to build one.",
    );
  }
  return usable[0];
}

function* walk(dir, prefix = "") {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) yield* walk(join(dir, entry.name), rel);
    else yield rel;
  }
}

function lanCopyPages(siteDir, files) {
  return files
    .filter((f) => f.endsWith(".html"))
    .filter((f) => readFileSync(join(siteDir, f), "utf8").includes("data-lan-copy"));
}

/** Merges the site and the repository tree into `outDir`; returns `{ warnings }`. */
export function assemble({ siteDir, repoDir, outDir, mode, offlineLanChange }) {
  const lanChange = offlineLanChange ?? join(ROOT, "openspec/changes/add-offline-lan");
  const warnings = [];

  if (!existsSync(join(repoDir, INDEX))) {
    throw new Error(
      `the ${ARTIFACT} artifact has no fdroid/${INDEX}, refusing to deploy without it`,
    );
  }
  const files = [...walk(siteDir)];
  const intruders = files.filter((f) => f === "fdroid" || f.startsWith("fdroid/"));
  if (intruders.length > 0) {
    throw new Error(
      `the site must not ship files under fdroid/: ${intruders.slice(0, 3).join(", ")}`,
    );
  }
  let withSite = true;
  if (existsSync(lanChange) && lanCopyPages(siteDir, files).length > 0) {
    // A deploy ships the repository alone, so testers keep getting dev builds (owner, 2026-12-07).
    withSite = mode !== "deploy";
    warnings.push(
      withSite
        ? `warning: ${LAN_MESSAGE}`
        : `warning: ${LAN_MESSAGE}; deploying the dev F-Droid repository without the site`,
    );
  }

  mkdirSync(outDir, { recursive: true });
  if (withSite) cpSync(siteDir, outDir, { recursive: true });
  cpSync(repoDir, join(outDir, "fdroid"), { recursive: true });
  return { warnings };
}

function gh(path) {
  return JSON.parse(execFileSync("gh", ["api", path], { encoding: "utf8" }));
}

function selectFromGitHub(repository) {
  const list = gh(`repos/${repository}/actions/artifacts?name=${ARTIFACT}&per_page=30`);
  const candidates = list.artifacts.map((a) => {
    const run = gh(`repos/${repository}/actions/runs/${a.workflow_run.id}`);
    return {
      ...a,
      run: {
        head_branch: run.head_branch,
        event: run.event,
        head_repository: run.head_repository?.full_name,
      },
    };
  });
  return pickArtifact(candidates, { repository });
}

const USAGE =
  "usage: pages-assemble.mjs select --repository owner/name | " +
  "assemble --site <dir> --repo <dir> --out <dir> [--mode deploy|pr]";

/** Parses the options of a command; a missing value, a missing option or an unknown one throws the usage. */
function options(rest, names, required) {
  let values;
  try {
    ({ values } = parseArgs({
      args: rest,
      options: Object.fromEntries(names.map((name) => [name, { type: "string" }])),
      strict: true,
    }));
  } catch (error) {
    throw new Error(`${error.message}. ${USAGE}`);
  }
  const missing = required.filter((name) => !values[name]);
  if (missing.length > 0) throw new Error(`missing --${missing.join(", --")}. ${USAGE}`);
  return values;
}

function main(argv) {
  const [command, ...rest] = argv;
  try {
    if (command === "select") {
      const opts = options(rest, ["repository"], ["repository"]);
      const picked = selectFromGitHub(opts.repository);
      // key=value lines, appended to $GITHUB_OUTPUT by the workflow.
      process.stdout.write(`id=${picked.id}\nrun_id=${picked.workflow_run.id}\n`);
    } else if (command === "assemble") {
      const opts = options(rest, ["site", "repo", "out", "mode"], ["site", "repo", "out"]);
      const { warnings } = assemble({
        siteDir: opts.site,
        repoDir: opts.repo,
        outDir: opts.out,
        mode: opts.mode ?? "deploy",
      });
      for (const w of warnings) console.warn(w);
    } else {
      throw new Error(USAGE);
    }
  } catch (error) {
    console.error(`::error::${error.message}`);
    process.exit(1);
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  main(process.argv.slice(2));
}
