// A TLS-terminating TCP forward for the dev, e2e and gate signaling servers (openspec add-offline-lan,
// design "TLS for the test servers"). The Rust server links no TLS library and the production binary
// stays that way; this front gives tests the `wss://` address a release client uses, so their mailboxes
// are `r:` entries (hello + room id) like in production. WebSocket upgrades and /health pass through
// byte for byte. Node built-ins only, no npm dependency. Dev and test use only.
//
//   node scripts/dev-tls-front.mjs --listen 8788 --target 8787 --cert leaf.crt --key leaf.key
//
// https://nodejs.org/api/tls.html#tlscreateserveroptions-secureconnectionlistener
import net from "node:net";
import tls from "node:tls";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

/** Listens on `port` (0 = any) with TLS and forwards each connection to 127.0.0.1:`targetPort`. */
export function startTlsFront({ port, targetPort, cert, key, host = "::" }) {
  const server = tls.createServer({ cert, key }, (client) => {
    const upstream = net.connect(targetPort, "127.0.0.1");
    client.pipe(upstream);
    upstream.pipe(client);
    const close = () => {
      client.destroy();
      upstream.destroy();
    };
    client.on("error", close);
    upstream.on("error", close);
    client.on("close", close);
    upstream.on("close", close);
  });
  return new Promise((resolve, reject) => {
    const listen = (bindHost) => {
      server.once("error", (e) => {
        // No IPv6 on this machine: serve IPv4 only.
        if (bindHost === "::" && ["EAFNOSUPPORT", "EADDRNOTAVAIL"].includes(e.code)) {
          listen("0.0.0.0");
        } else reject(e);
      });
      // `::` is dual-stack, so `localhost` works whether the browser resolves it to ::1 or 127.0.0.1.
      server.listen({ port, host: bindHost }, () => resolve(server));
    };
    listen(host);
  });
}

function arg(name) {
  const i = process.argv.indexOf(`--${name}`);
  return i > 0 ? process.argv[i + 1] : undefined;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const listenPort = Number(arg("listen"));
  const targetPort = Number(arg("target"));
  const certPath = arg("cert");
  const keyPath = arg("key");
  if (!listenPort || !targetPort || !certPath || !keyPath) {
    console.error(
      "usage: dev-tls-front.mjs --listen <port> --target <port> --cert <file> --key <file>",
    );
    process.exit(2);
  }
  const server = await startTlsFront({
    port: listenPort,
    targetPort,
    cert: readFileSync(certPath),
    key: readFileSync(keyPath),
  });
  console.log(`dev TLS front: wss://localhost:${server.address().port} -> 127.0.0.1:${targetPort}`);
  for (const sig of ["SIGINT", "SIGTERM"]) process.on(sig, () => process.exit(0));
}
