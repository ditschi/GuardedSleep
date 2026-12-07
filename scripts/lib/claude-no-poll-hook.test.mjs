import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { findPolling } from "./claude-no-poll-hook.mjs";

const script = join(dirname(fileURLToPath(import.meta.url)), "claude-no-poll-hook.mjs");

const run = (input) => spawnSync(process.execPath, [script], { input, encoding: "utf8" });

test("blocks the wait patterns seen in the session analysis", () => {
  for (const command of [
    "tail -n0 -f /tmp/x.log",
    "tail -F build.log | grep done",
    "tail --pid=$(pgrep -x just) -f /dev/null",
    "until grep -q ready log; do sleep 5; done",
    "bash -c 'while ! test -s out; do sleep 2; done'",
    "P=$(pgrep -f checks.sh)",
    "pgrep -a -f gradle",
  ]) {
    assert.notDeepEqual(findPolling(command), [], command);
  }
});

test("lets ordinary commands through", () => {
  for (const command of [
    "tail -n 50 build.log",
    "git log -1 --format=%H",
    'while read -r f; do wc -l "$f"; done < files.txt',
    "pgrep -x just",
    "just test-affected",
    "grep -rn sleep crates/",
  ]) {
    assert.deepEqual(findPolling(command), [], command);
  }
});

test("exits 2 with the reason on stderr for a blocked Bash call", () => {
  const result = run(JSON.stringify({ tool_input: { command: "tail -f x.log" } }));
  assert.equal(result.status, 2);
  assert.match(result.stderr, /run_in_background/);
});

test("exits 0 for an allowed call and for unreadable input", () => {
  assert.equal(run(JSON.stringify({ tool_input: { command: "ls" } })).status, 0);
  assert.equal(run("not json").status, 0);
});
