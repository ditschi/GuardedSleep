import assert from "node:assert/strict";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const script = join(root, "scripts", "poc", "release-gate-sign.sh");

// Stub keytool, zipalign and apksigner: they log their arguments, keytool creates the keystore file and
// apksigner sign writes the --out file, so the script's key handling can be checked without the Android SDK.
function stubTools(dir) {
  const bin = join(dir, "bin");
  mkdirSync(bin);
  const log = join(dir, "calls.log");
  const stub = (name, body) => {
    const p = join(bin, name);
    writeFileSync(p, `#!/usr/bin/env bash\necho "${name} $*" >>"${log}"\n${body}\n`);
    chmodSync(p, 0o755);
  };
  stub("keytool", 'while [ $# -gt 0 ]; do [ "$1" = -keystore ] && : >"$2"; shift; done');
  stub("zipalign", 'eval "last=\\${$#}"; : >"$last"');
  stub(
    "apksigner",
    'if [ "$1" = sign ]; then while [ $# -gt 0 ]; do [ "$1" = --out ] && : >"$2"; shift; done; fi',
  );
  return { bin, log };
}

function run(inputName, outputName) {
  const dir = mkdtempSync(join(tmpdir(), "release-gate-sign-"));
  const { bin, log } = stubTools(dir);
  const input = join(dir, inputName);
  writeFileSync(input, "apk");
  const output = join(dir, "out", outputName);
  const r = spawnSync("bash", [script, input, output], {
    encoding: "utf8",
    env: { ...process.env, RELEASE_GATE_TOOLS: bin },
  });
  return { r, output, calls: existsSync(log) ? readFileSync(log, "utf8") : "" };
}

test("the debug APK and other files are refused before any key is made", () => {
  for (const name of [
    "guardedsleep-debug.apk",
    "app-release.apk",
    "guardedsleep-release-gate.apk",
  ]) {
    const { r, calls } = run(name, "guardedsleep-release-gate.apk");
    assert.equal(r.status, 2, name + r.stderr);
    assert.match(r.stderr, /release-unsigned\.apk/);
    assert.equal(calls, "", `${name} must not reach keytool`);
  }
});

test("the output must carry the release-gate name", () => {
  const { r, calls } = run(
    "guardedsleep-release-unsigned.apk",
    "guardedsleep-release-unsigned.apk",
  );
  assert.equal(r.status, 2, r.stderr);
  assert.match(r.stderr, /release-gate\.apk/);
  assert.equal(calls, "");
});

test("the unsigned release APK is signed with a throwaway key that is removed afterwards", () => {
  const { r, output, calls } = run(
    "guardedsleep-release-unsigned.apk",
    "guardedsleep-release-gate.apk",
  );
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.ok(existsSync(output), "signed APK written");
  const keystore = /keytool .*-keystore (\S+)/.exec(calls)?.[1];
  assert.ok(keystore, "keytool generated a keystore");
  assert.ok(!keystore.startsWith(root + "/"), "the key lives outside the repository");
  assert.ok(!existsSync(keystore), "the keystore is removed on exit");
  assert.match(
    calls,
    /apksigner sign .*--ks-pass file:/,
    "the password comes from a file, not an argument",
  );
  assert.match(calls, /apksigner verify /);
  assert.ok(calls.indexOf("zipalign") < calls.indexOf("apksigner sign"), "align first, then sign");
  assert.doesNotMatch(r.stdout + r.stderr, /pass(word)?[=:]\s*\S{8,}/i);
});
