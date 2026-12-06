// "What's new" text of a dev build in the dev F-Droid repository (add-dev-fdroid-repo, design §10).
// Pure text logic plus a small git CLI; scripts/dev-fdroid-repo.sh calls the CLI. No dependencies.
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";

const REPO = "https://github.com/ditschi/GuardedSleep";
// F-Droid shows at most 500 characters of a changelog.
const LIMIT = 500;
const USER_FACING = /^(feat|fix|perf|security)(\([^)]*\))?!?: /;

const fallback = (to) => `Changes: ${REPO}/commits/${to}`;

// subjects: commit subjects of from..to, newest first; null when the range is unknown.
export function whatsNew({ subjects, from, to }) {
  if (!from || subjects === null) return fallback(to);
  const link = `All changes: ${REPO}/compare/${from}...${to}`;
  const lines = subjects.filter((s) => USER_FACING.test(s)).map((s) => `- ${s}`);
  if (lines.length === 0) return `No user-facing changes (build, tests, docs).\n${link}`;
  const render = (kept) => {
    const more = lines.length - kept.length;
    return [...kept, ...(more > 0 ? [`- and ${more} more`] : []), link].join("\n");
  };
  let kept = lines;
  while (render(kept).length > LIMIT && kept.length > 0) kept = kept.slice(0, -1);
  return render(kept);
}

const git = (dir, args) => spawnSync("git", ["-C", dir, ...args], { encoding: "utf8" });

// Any git failure (shallow clone, unknown commit, no ancestry) gives the fallback text.
export function whatsNewFromGit({ from, to, gitDir = "." }) {
  if (!from) return fallback(to);
  if (git(gitDir, ["merge-base", "--is-ancestor", from, to]).status !== 0) return fallback(to);
  const log = git(gitDir, ["log", "--no-merges", "--format=%s", `${from}..${to}`]);
  if (log.status !== 0) return fallback(to);
  return whatsNew({ subjects: log.stdout.split("\n").filter(Boolean), from, to });
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const args = process.argv.slice(2);
  const opt = (name) => {
    const i = args.indexOf(name);
    return i >= 0 ? (args[i + 1] ?? "") : undefined;
  };
  const to = opt("--to");
  if (!to) {
    console.error("usage: dev-whats-new.mjs --from <old8 or empty> --to <new8> [--git-dir <dir>]");
    process.exit(2);
  }
  console.log(whatsNewFromGit({ from: opt("--from") ?? "", to, gitDir: opt("--git-dir") ?? "." }));
}
