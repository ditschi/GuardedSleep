import assert from "node:assert/strict";
import { mkdtempSync, readFileSync } from "node:fs";
import net from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import tls from "node:tls";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { startTlsFront } from "../dev-tls-front.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const listening = (server) =>
  new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server.address().port)));

test("the TLS front round-trips bytes to a plain TCP server under a certificate of the test CA", async () => {
  const dir = mkdtempSync(join(tmpdir(), "dev-tls-"));
  const made = spawnSync(join(root, "scripts/dev-tls-cert.sh"), [dir], { encoding: "utf8" });
  assert.equal(made.status, 0, made.stderr);
  const echo = net.createServer((s) => s.pipe(s));
  const echoPort = await listening(echo);
  const front = await startTlsFront({
    port: 0,
    targetPort: echoPort,
    cert: readFileSync(join(dir, "leaf.crt")),
    key: readFileSync(join(dir, "leaf.key")),
  });
  try {
    const reply = await new Promise((resolve, reject) => {
      const c = tls.connect(
        {
          port: front.address().port,
          host: "127.0.0.1",
          // Verified, not skipped: the leaf names localhost and chains to the kept test CA.
          ca: readFileSync(join(dir, "ca.crt")),
          servername: "localhost",
        },
        () => c.write("ping"),
      );
      c.once("data", (d) => {
        resolve(d.toString());
        c.end();
      });
      c.once("error", reject);
    });
    assert.equal(reply, "ping");
  } finally {
    front.close();
    echo.close();
  }
});
