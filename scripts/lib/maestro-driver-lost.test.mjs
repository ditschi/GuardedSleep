import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const lib = join(root, "scripts", "poc", "lib", "maestro-driver-lost.sh");

// Exit status 0 means "the driver was lost, run the flow once more".
function lost(failureText) {
  const file = join(mkdtempSync(join(tmpdir(), "maestro-report-")), "report.xml");
  writeFileSync(
    file,
    `<testsuites><testcase><failure>${failureText}</failure></testcase></testsuites>`,
  );
  return (
    spawnSync("bash", ["-c", `source "${lib}"; maestro_report_lost_driver "${file}"`]).status === 0
  );
}

test("a device server that died before the first step is a lost driver", () => {
  assert.ok(
    lost(
      "maestro.android.DeviceServerDiedException: Device server died during 'deviceInfo' on emulator-5554: StatusRuntimeException: UNAVAILABLE",
    ),
  );
});

test("a bare gRPC UNAVAILABLE and the old Unknown error are lost drivers", () => {
  assert.ok(lost("io.grpc.StatusRuntimeException: UNAVAILABLE: io exception"));
  assert.ok(lost("Unknown error"));
});

test("a failed assertion is never a lost driver", () => {
  assert.equal(lost("Assertion is false: id: stop_monitoring is visible"), false);
  assert.equal(lost("Element not found: Id matching regex: baby_home"), false);
});
