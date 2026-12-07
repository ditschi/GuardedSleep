// Claude Code PreToolUse hook for Bash (.claude/settings.json): blocks the wait patterns of AGENTS.md
// section 10.2. As a text rule they cost about 60 h of agent time in Oct–Dec 2026 (session analysis of
// 2026-12-07), so a machine check enforces them now. Long runs go to the background instead; the harness
// completion notice is the signal.
// Hook protocol (exit 2 blocks the call, stderr goes to the agent):
// https://docs.anthropic.com/en/docs/claude-code/hooks#exit-code-2-behavior
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const RULES = [
  {
    pattern: /\btail\b[^|;&\n]*\s(-[a-zA-Z]*[fF][a-zA-Z]*|--follow\b|--pid\b)/,
    reason: "`tail -f`/`--follow`/`--pid` waits on a file or process",
  },
  {
    pattern: /\b(until|while)\b[\s\S]*?\bdo\b[\s\S]*?\bsleep\b/,
    reason: "an `until`/`while` loop with `sleep` polls",
  },
  { pattern: /\bpgrep\s+(-\w+\s+)*-\w*f/, reason: "`pgrep -f` matches the polling shell itself" },
];

export function findPolling(command) {
  return RULES.filter(({ pattern }) => pattern.test(command)).map(({ reason }) => reason);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  let command = "";
  try {
    command = JSON.parse(readFileSync(0, "utf8")).tool_input?.command ?? "";
  } catch {
    process.exit(0); // unreadable input: never block on a hook fault
  }
  const reasons = findPolling(command);
  if (reasons.length > 0) {
    process.stderr.write(
      `Blocked (AGENTS.md 10.2): ${reasons.join("; ")}. Run the long command with ` +
        "run_in_background and wait for the completion notice; never wait in a loop.\n",
    );
    process.exit(2);
  }
}
