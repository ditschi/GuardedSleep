import assert from "node:assert/strict";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const lib = join(root, "scripts", "poc", "lib", "keyguard.sh");

// A fake device whose app lies over the lock screen: input reaches the PIN prompt only after
// `wm dismiss-keyguard`. MODE says what unlocks it. Everything sent to the device is recorded in $CALLS,
// input that lands in the app with the prefix "app:".
const fake = `
set -euo pipefail
sleep() { :; }
adb() {
  shift 3 # -s <serial> shell
  local prompt=0
  if [[ $MODE != noprompt ]] && grep -q '^dismiss-keyguard' "$CALLS" 2>/dev/null; then prompt=1; fi
  case "$1 $2" in
    "input keyevent" | "input text" | "input swipe")
      if [[ $prompt == 1 || $3 == KEYCODE_WAKEUP ]]; then echo "\${*:2}" >>"$CALLS"; else echo "app: \${*:2}" >>"$CALLS"; fi
      return 0 ;;
    "wm dismiss-keyguard") echo "$2" >>"$CALLS"; return 0 ;;
    "dumpsys window")
      if [[ $prompt == 1 ]]; then echo "  mCurrentFocus=Window{1a2b u0 NotificationShade}"
      else echo "  mCurrentFocus=Window{3c4d u0 org.guardedsleep.app.dev/org.guardedsleep.app.MainActivity}"; fi
      return 0 ;;
  esac
  local locked=1
  case $MODE in
    already) locked=0 ;;
    text) if grep -q '^text' "$CALLS" 2>/dev/null; then locked=0; fi ;;
    enter) if grep -q 'KEYCODE_ENTER' "$CALLS" 2>/dev/null; then locked=0; fi ;;
    garbage) echo "Can't find service: trust"; return 1 ;;
  esac
  printf ' User "Other" (id=10): trustManaged=1, deviceLocked=0\\r\\n'
  printf ' User "Owner" (id=0) (current): trustManaged=1, deviceLocked=%s, strongAuthRequired=0x0\\r\\n' "$locked"
}
`;

function unlock(mode) {
  const calls = join(mkdtempSync(join(tmpdir(), "keyguard-")), "calls");
  const run = spawnSync(
    "bash",
    ["-c", `${fake}\nsource "${lib}"\nunlock_with_pin emulator-5556 2468`],
    { env: { ...process.env, CALLS: calls, MODE: mode }, encoding: "utf8" },
  );
  let inputs = [];
  try {
    inputs = readFileSync(calls, "utf8").trim().split("\n");
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
  }
  return { status: run.status, inputs };
}

const count = (inputs, needle) => inputs.filter((line) => line.includes(needle)).length;

test("an unlocked device gets no input", () => {
  assert.deepEqual(unlock("already"), { status: 0, inputs: [] });
});

test("no ENTER when the PIN alone unlocks", () => {
  const { status, inputs } = unlock("text");
  assert.equal(status, 0);
  assert.equal(count(inputs, "text 2468"), 1);
  assert.equal(count(inputs, "KEYCODE_ENTER"), 0);
});

test("ENTER is sent once when the keyguard needs it", () => {
  const { status, inputs } = unlock("enter");
  assert.equal(status, 0);
  assert.equal(count(inputs, "KEYCODE_ENTER"), 1);
  assert.equal(inputs.at(-1), "keyevent KEYCODE_ENTER");
});

test("nothing is typed into an app that lies over the lock screen", () => {
  for (const mode of ["text", "enter", "never", "noprompt"]) {
    assert.equal(count(unlock(mode).inputs, "app:"), 0, mode);
  }
});

test("without a PIN prompt it fails and types nothing", () => {
  const { status, inputs } = unlock("noprompt");
  assert.equal(status, 1);
  assert.equal(count(inputs, "text 2468"), 0);
});

test("a device that never unlocks fails after 3 attempts", () => {
  const { status, inputs } = unlock("never");
  assert.equal(status, 1);
  assert.equal(count(inputs, "text 2468"), 3);
});

test("unreadable dumpsys output counts as locked", () => {
  const { status, inputs } = unlock("garbage");
  assert.equal(status, 1);
  assert.equal(count(inputs, "text 2468"), 3);
});
