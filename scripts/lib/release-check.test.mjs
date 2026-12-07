import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const script = join(root, "scripts", "poc", "release-check.sh");

// spec: sound-classification/alpha-apk-has-no-model-and-no-sound-library
// Builds a fake APK (a zip) with the given entries; the check only looks at the listing here
// (RELEASE_CHECK_LISTING_ONLY), so the entries are empty files.
function fakeApk(entries, contents = {}) {
  const dir = mkdtempSync(join(tmpdir(), "release-check-"));
  const stage = join(dir, "stage");
  for (const e of entries) {
    mkdirSync(dirname(join(stage, e)), { recursive: true });
    writeFileSync(join(stage, e), contents[e] ?? "x");
  }
  const apk = join(dir, "fake.apk");
  const zipped = spawnSync("python3", [
    "-c",
    "import sys,zipfile,os\nz=zipfile.ZipFile(sys.argv[1],'w')\nfor d,_,fs in os.walk(sys.argv[2]):\n for f in fs:\n  p=os.path.join(d,f); z.write(p,os.path.relpath(p,sys.argv[2]))\nz.close()",
    apk,
    stage,
  ]);
  assert.equal(zipped.status, 0, String(zipped.stderr));
  return apk;
}

function check(entries, contents = {}, listingOnly = "1") {
  return spawnSync("bash", [script], {
    encoding: "utf8",
    env: {
      ...process.env,
      RELEASE_APK: fakeApk(entries, contents),
      RELEASE_CHECK_LISTING_ONLY: listingOnly,
    },
  });
}

test("a clean listing passes", () => {
  const r = check(["classes.dex", "lib/arm64-v8a/libjnidispatch.so", "assets/fonts/a.ttf"]);
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

test("the sound library fails the check", () => {
  const r = check(["classes.dex", "lib/arm64-v8a/libguardedsleep_sound.so"]);
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /libguardedsleep_sound\.so/);
});

test("a model file fails the check", () => {
  const r = check(["classes.dex", "assets/x.onnx"]);
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /x\.onnx/);
});

test("the sound assets folder fails the check", () => {
  const r = check(["classes.dex", "assets/sound/head.json"]);
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /assets\/sound\//);
});

test("the embedded test CA fails the release check", () => {
  const r = check(["classes.dex", "res/raw/gs_test_ca"]);
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /res\/raw\/gs_test_ca/);
});

// The published dev APK is checked by a separate script: it must not embed the test CA either.
const noCa = join(root, "scripts", "poc", "no-test-ca-check.sh");
test("the dev APK check rejects an embedded test CA and accepts a clean APK", () => {
  const bad = spawnSync("bash", [noCa, fakeApk(["classes.dex", "res/raw/gs_test_ca"])], {
    encoding: "utf8",
  });
  assert.notEqual(bad.status, 0);
  assert.match(bad.stderr, /gs_test_ca/);
  const ok = spawnSync("bash", [noCa, fakeApk(["classes.dex", "res/raw/other"])], {
    encoding: "utf8",
  });
  assert.equal(ok.status, 0, ok.stdout + ok.stderr);
});

// The gate's debug APK is the opposite case: built with GS_TEST_CA it must carry the CA, and the
// build step says so before the gate does.
const hasCa = join(root, "scripts", "poc", "test-ca-embedded-check.sh");
const runHasCa = (entries, env) =>
  spawnSync("bash", [hasCa, fakeApk(entries)], {
    encoding: "utf8",
    env: { ...process.env, GS_TEST_CA: "", ...env },
  });
test("the debug APK check demands the test CA only when GS_TEST_CA is set", () => {
  const missing = runHasCa(["classes.dex"], { GS_TEST_CA: "1" });
  assert.notEqual(missing.status, 0);
  assert.match(missing.stderr, /gs_test_ca/);
  assert.equal(runHasCa(["classes.dex", "res/raw/gs_test_ca"], { GS_TEST_CA: "1" }).status, 0);
  assert.equal(runHasCa(["classes.dex"], {}).status, 0);
});

test("any file under assets/sound fails the check, whatever the extension", () => {
  const r = check(["classes.dex", "assets/sound/head.bin"]);
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /assets\/sound\/head\.bin/);
});

// Full run (dex scan): the listing-only switch is off.
const dex = (cls) => `dex\n035\0L${cls};\0`;
// The script reads permissions as UTF-16LE strings from the binary manifest; one allowed name keeps the scan non-empty.
const manifest = Buffer.from("android.permission.ACCESS_NETWORK_STATE\0", "utf16le");

for (const cls of ["DevSound", "NativeSoundEngine", "DevSoundStore"]) {
  test(`the ${cls} class in the dex fails the check`, () => {
    const r = check(
      ["classes.dex", "AndroidManifest.xml"],
      {
        "classes.dex": dex(`org/guardedsleep/app/devsound/${cls}`),
        "AndroidManifest.xml": manifest,
      },
      "",
    );
    assert.notEqual(r.status, 0);
    assert.match(r.stdout, new RegExp(`Lorg/guardedsleep/app/devsound/${cls};`));
  });
}

test("the shared DevSoundHook interface in the dex is allowed", () => {
  const r = check(
    ["classes.dex", "AndroidManifest.xml"],
    {
      "classes.dex": dex("org/guardedsleep/app/devsound/DevSoundHook"),
      "AndroidManifest.xml": manifest,
    },
    "",
  );
  assert.equal(r.status, 0, r.stdout + r.stderr);
});
