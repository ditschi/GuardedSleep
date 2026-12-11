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
// spec: dev-toolchain/embedded-ca-reaches-the-publish-job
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

// The local phone opt-in (`GS_TEST_CA=1 just build-android`, for real phones and manual emulator runs only;
// no CI job or gate run sets it): the debug APK must then carry the CA, and the build step says so.
// spec: dev-toolchain/phone-test-build-against-just-dev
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

// --- Manifest and tracker rules (add-android-release 1.1) ---------------------------------------
// The script reads the merged manifest as the text of `aapt2 dump xmltree`; RELEASE_CHECK_MANIFEST_TEXT
// names a file with that text so the tests need no real APK and no Android SDK.
const RELEASE_ID = "org.guardedsleep.app";
const ANDROID_NS = "http://schemas.android.com/apk/res/android";
function xmltree({ permissions = [], protection = [], application = [], pkg = RELEASE_ID } = {}) {
  const a = (name, id, value) => `      A: ${ANDROID_NS}:${name}(${id})=${value}`;
  const lines = [
    `N: android=${ANDROID_NS} (line=2)`,
    "  E: manifest (line=2)",
    `    A: package="${pkg}" (Raw: "${pkg}")`,
  ];
  for (const p of permissions) {
    lines.push("    E: uses-permission (line=7)", a("name", "0x01010003", `"${p}" (Raw: "${p}")`));
  }
  lines.push("    E: application (line=10)", ...application.map((x) => `      A: ${x}`));
  for (const p of protection) {
    lines.push(
      "      E: receiver (line=20)",
      a("name", "0x01010003", '"androidx.profileinstaller.ProfileInstallReceiver"'),
      a("permission", "0x01010006", `"${p}" (Raw: "${p}")`),
    );
  }
  return lines.join("\n") + "\n";
}
const appAttr = (name, id, value) => `${ANDROID_NS}:${name}(${id})=${value}`;
const cleanApplication = [appAttr("allowBackup", "0x01010280", "false")];

// A full run (dex scan) with a manifest text and the given class descriptors in the dex.
function fullCheck({ classes = [], manifest = xmltree({ application: cleanApplication }) } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "release-manifest-"));
  const text = join(dir, "manifest.txt");
  writeFileSync(text, manifest);
  const dexText = `dex\n035\0${classes.map((c) => `L${c};`).join("\0")}\0`;
  const apk = fakeApk(["classes.dex", "AndroidManifest.xml"], {
    "classes.dex": dexText,
    "AndroidManifest.xml": "binary",
  });
  return spawnSync("bash", [script], {
    encoding: "utf8",
    env: {
      ...process.env,
      RELEASE_APK: apk,
      RELEASE_CHECK_LISTING_ONLY: "",
      RELEASE_CHECK_MANIFEST_TEXT: text,
    },
  });
}

test("a clean manifest and dex pass the full run", () => {
  const r = fullCheck({
    classes: ["org/guardedsleep/app/MainActivity"],
    manifest: xmltree({
      permissions: ["android.permission.INTERNET"],
      protection: ["android.permission.DUMP"],
      application: cleanApplication,
    }),
  });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

// spec: distribution/dependency-brings-a-tracker
test("a class of a listed tracker package fails the check and names the package", () => {
  const r = fullCheck({ classes: ["com/flurry/sdk/FlurryAgent"] });
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /com\.flurry/);
});

// spec: distribution/debuggable-release
test("android:debuggable=true fails the check", () => {
  const r = fullCheck({
    manifest: xmltree({
      application: [...cleanApplication, appAttr("debuggable", "0x0101000f", "true")],
    }),
  });
  assert.notEqual(r.status, 0);
  assert.match(r.stdout, /debuggable/);
});

// spec: distribution/backup-not-excluded
test("backup allowed without exclusion rules fails the check", () => {
  const allowed = fullCheck({
    manifest: xmltree({ application: [appAttr("allowBackup", "0x01010280", "true")] }),
  });
  assert.notEqual(allowed.status, 0);
  assert.match(allowed.stdout, /backup/i);
  const unset = fullCheck({ manifest: xmltree({ application: [] }) });
  assert.notEqual(unset.status, 0);
});

test("backup allowed with both exclusion rule files passes", () => {
  const r = fullCheck({
    manifest: xmltree({
      application: [
        appAttr("allowBackup", "0x01010280", "true"),
        appAttr("dataExtractionRules", "0x0101063c", "@0x7f0f0000"),
        appAttr("fullBackupContent", "0x01010427", "@0x7f0f0001"),
      ],
    }),
  });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

// spec: distribution/protection-attribute-is-not-a-requested-permission
test("a permission used only as android:permission protection is not a requested permission", () => {
  // BIND_FOO is in no allow-list: as a protection attribute it is fine, as a request it fails.
  const guarded = fullCheck({
    manifest: xmltree({
      protection: ["android.permission.BIND_FOO"],
      application: cleanApplication,
    }),
  });
  assert.equal(guarded.status, 0, guarded.stdout + guarded.stderr);
  const requested = fullCheck({
    manifest: xmltree({
      permissions: ["android.permission.BIND_FOO"],
      application: cleanApplication,
    }),
  });
  assert.notEqual(requested.status, 0);
  assert.match(requested.stdout, /BIND_FOO/);
});

// spec: distribution/alpha-build-installed-next-to-a-later-release
test("a release APK with any application id other than org.guardedsleep.app fails the check", () => {
  for (const pkg of ["org.guardedsleep.app.alpha", "org.guardedsleep.app.dev"]) {
    const r = fullCheck({ manifest: xmltree({ pkg, application: cleanApplication }) });
    assert.notEqual(r.status, 0, pkg);
    assert.match(r.stdout, /application id/);
  }
});

for (const cls of ["DevSound", "NativeSoundEngine", "DevSoundStore"]) {
  test(`the ${cls} class in the dex fails the check`, () => {
    const r = fullCheck({ classes: [`org/guardedsleep/app/devsound/${cls}`] });
    assert.notEqual(r.status, 0);
    assert.match(r.stdout, new RegExp(`Lorg/guardedsleep/app/devsound/${cls};`));
  });
}

test("the shared DevSoundHook interface in the dex is allowed", () => {
  const r = fullCheck({ classes: ["org/guardedsleep/app/devsound/DevSoundHook"] });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});
