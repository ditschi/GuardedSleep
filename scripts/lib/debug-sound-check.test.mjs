import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const script = join(root, "scripts", "poc", "debug-sound-check.sh");

const GOOD = [
  "classes.dex",
  "lib/arm64-v8a/libguardedsleep_sound.so",
  "assets/sound/model.onnx",
  "assets/sound/labels.csv",
  "assets/sound/NOTICE.txt",
];

// Builds a fake APK (a zip) of empty files with the given entries.
function check(entries) {
  const dir = mkdtempSync(join(tmpdir(), "debug-sound-check-"));
  const stage = join(dir, "stage");
  for (const e of entries) {
    mkdirSync(dirname(join(stage, e)), { recursive: true });
    writeFileSync(join(stage, e), "x");
  }
  const apk = join(dir, "fake.apk");
  const zipped = spawnSync("python3", [
    "-c",
    "import sys,zipfile,os\nz=zipfile.ZipFile(sys.argv[1],'w')\nfor d,_,fs in os.walk(sys.argv[2]):\n for f in fs:\n  p=os.path.join(d,f); z.write(p,os.path.relpath(p,sys.argv[2]))\nz.close()",
    apk,
    stage,
  ]);
  assert.equal(zipped.status, 0, String(zipped.stderr));
  return spawnSync("bash", [script], { encoding: "utf8", env: { ...process.env, DEBUG_APK: apk } });
}

// spec: sound-classification/one-model-ships
test("a debug APK with the library, one model and labels passes", () => {
  const r = check(GOOD);
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

// spec: sound-classification/one-model-ships
test("a missing model fails", () => {
  const r = check(GOOD.filter((e) => !e.endsWith(".onnx")));
  assert.equal(r.status, 1);
  assert.match(r.stdout, /model\.onnx/);
});

// spec: sound-classification/one-model-ships
test("a missing library fails", () => {
  const r = check(GOOD.filter((e) => !e.endsWith(".so")));
  assert.equal(r.status, 1);
  assert.match(r.stdout, /libguardedsleep_sound\.so/);
});

// spec: sound-classification/one-model-ships
test("a second model fails", () => {
  const r = check([...GOOD, "assets/sound/other.onnx"]);
  assert.equal(r.status, 1);
  assert.match(r.stdout, /exactly one/);
});

// spec: sound-classification/one-model-ships
test("a head file fails", () => {
  const r = check([...GOOD, "assets/sound/head.json"]);
  assert.equal(r.status, 1);
  assert.match(r.stdout, /head\.json/);
});
