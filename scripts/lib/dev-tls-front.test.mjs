import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, statSync, writeFileSync } from "node:fs";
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

const certScript = join(root, "scripts/dev-tls-cert.sh");
const openssl = (args) => spawnSync("openssl", args, { encoding: "utf8" });
const makeCa = (dir) => spawnSync(certScript, [dir], { encoding: "utf8" });

/** Issues a leaf for one subjectAltName entry from the CA in `dir`, then verifies it against it. */
function verifyLeafFor(dir, san) {
  const work = mkdtempSync(join(tmpdir(), "dev-tls-leaf-"));
  const ext = join(work, "ext");
  writeFileSync(
    ext,
    `subjectAltName=${san}\nbasicConstraints=critical,CA:FALSE\nextendedKeyUsage=serverAuth\n`,
  );
  openssl(["ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", join(work, "k.pem")]);
  openssl([
    "req",
    "-new",
    "-key",
    join(work, "k.pem"),
    "-subj",
    "/CN=x",
    "-out",
    join(work, "c.csr"),
  ]);
  const signed = openssl([
    ...["x509", "-req", "-in", join(work, "c.csr"), "-CA", join(dir, "ca.crt")],
    ...["-CAkey", join(dir, "ca.key"), "-CAcreateserial", "-days", "1", "-sha256"],
    ...["-extfile", ext, "-out", join(work, "leaf.pem")],
  ]);
  assert.equal(signed.status, 0, signed.stderr);
  return openssl(["verify", "-CAfile", join(dir, "ca.crt"), join(work, "leaf.pem")]);
}

test("the test CA is name-constrained: localhost verifies, a public name or address does not", () => {
  const dir = mkdtempSync(join(tmpdir(), "dev-tls-ca-"));
  assert.equal(makeCa(dir).status, 0);
  const text = openssl(["x509", "-in", join(dir, "ca.crt"), "-noout", "-text"]).stdout;
  assert.match(text, /X509v3 Name Constraints: critical/);
  assert.equal(verifyLeafFor(dir, "DNS:localhost,IP:127.0.0.1,IP:10.0.2.2").status, 0);
  const bad = verifyLeafFor(dir, "DNS:gs.mydata.rocks");
  assert.notEqual(bad.status, 0);
  assert.match(bad.stdout + bad.stderr, /permitted subtree violation/);
  assert.notEqual(verifyLeafFor(dir, "IP:8.8.8.8").status, 0);
});

test("the test CA lives at most 90 days; the directory and the keys are private", () => {
  const dir = mkdtempSync(join(tmpdir(), "dev-tls-ca-"));
  assert.equal(makeCa(dir).status, 0);
  const ca = join(dir, "ca.crt");
  assert.notEqual(
    openssl(["x509", "-in", ca, "-noout", "-checkend", String(91 * 86400)]).status,
    0,
  );
  assert.equal(statSync(dir).mode & 0o777, 0o700);
  for (const k of ["ca.key", "leaf.key"]) assert.equal(statSync(join(dir, k)).mode & 0o777, 0o600);
});

test("the TLS front binds loopback only by default and every interface with lan", async () => {
  const dir = mkdtempSync(join(tmpdir(), "dev-tls-"));
  assert.equal(makeCa(dir).status, 0);
  const opts = {
    port: 0,
    targetPort: 1,
    cert: readFileSync(join(dir, "leaf.crt")),
    key: readFileSync(join(dir, "leaf.key")),
  };
  const loopback = await startTlsFront(opts);
  const lan = await startTlsFront({ ...opts, lan: true });
  try {
    const hosts = loopback.boundAddresses().map((a) => a.address);
    assert.ok(hosts.length > 0);
    for (const h of hosts) assert.ok(["127.0.0.1", "::1"].includes(h), `bound ${h}`);
    assert.ok(["::", "0.0.0.0"].includes(lan.address().address));
  } finally {
    loopback.close();
    lan.close();
  }
});

test("an old CA without name constraints is replaced; a constrained one is kept", () => {
  const dir = mkdtempSync(join(tmpdir(), "dev-tls-ca-"));
  openssl(["ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", join(dir, "ca.key")]);
  openssl([
    ...["req", "-x509", "-new", "-key", join(dir, "ca.key"), "-sha256", "-days", "3650"],
    ...["-subj", "/CN=old", "-addext", "basicConstraints=critical,CA:TRUE"],
    ...["-out", join(dir, "ca.crt")],
  ]);
  const old = readFileSync(join(dir, "ca.crt"), "utf8");
  assert.equal(makeCa(dir).status, 0);
  const fresh = readFileSync(join(dir, "ca.crt"), "utf8");
  assert.notEqual(fresh, old);
  assert.equal(makeCa(dir).status, 0);
  assert.equal(readFileSync(join(dir, "ca.crt"), "utf8"), fresh);
});
