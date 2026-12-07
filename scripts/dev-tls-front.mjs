// A TLS-terminating TCP forward for the dev, e2e and gate signaling servers (openspec add-offline-lan,
// design "TLS for the test servers"). The Rust server links no TLS library and the production binary
// stays that way; this front gives tests the `wss://` address a release client uses, so their mailboxes
// are `r:` entries (hello + room id) like in production. WebSocket upgrades and /health pass through
// byte for byte. Node built-ins only, no npm dependency. Dev and test use only.
//
//   node scripts/dev-tls-front.mjs --listen 8788 --target 8787 --cert leaf.crt --key leaf.key
//
// Listens on loopback (127.0.0.1 and ::1) only. DEV_TLS_LAN=1 listens on every interface, for a
// physical phone on the Wi-Fi. Never put it in front of `--local` (the local PC server): that
// server has its own loopback and Origin/Host guards (AGENTS.md section 7.8) which a forwarding
// front would defeat, since every request would arrive from the front.
//
// https://nodejs.org/api/tls.html#tlscreateserveroptions-secureconnectionlistener
import net from "node:net";
import tls from "node:tls";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

/**
 * Listens on `port` (0 = any) with TLS and forwards each connection to 127.0.0.1:`targetPort`.
 * Loopback only (127.0.0.1 and ::1) unless `lan` is true, which listens on every interface so a
 * physical phone can reach it. `server.boundAddresses()` lists what is bound; `server.close()`
 * closes every listener.
 */
export function startTlsFront({ port, targetPort, cert, key, lan = false }) {
  const handler = (client) => {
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
  };
  const create = () => tls.createServer({ cert, key }, handler);
  const listen = (server, host, p) =>
    new Promise((resolve, reject) => {
      server.once("error", reject);
      server.listen({ port: p, host }, () => resolve(server));
    });
  const noIpv6 = (e) => ["EAFNOSUPPORT", "EADDRNOTAVAIL"].includes(e.code);

  return (async () => {
    // LAN mode: `::` is dual-stack; without IPv6 on the machine `0.0.0.0` serves IPv4 only.
    const servers = [];
    if (lan) {
      try {
        servers.push(await listen(create(), "::", port));
      } catch (e) {
        if (!noIpv6(e)) throw e;
        servers.push(await listen(create(), "0.0.0.0", port));
      }
    } else {
      const v4 = await listen(create(), "127.0.0.1", port);
      servers.push(v4);
      try {
        // The same port as the IPv4 listener, so `localhost` works for either resolution.
        servers.push(await listen(create(), "::1", v4.address().port));
      } catch (e) {
        if (!noIpv6(e)) throw e;
      }
    }
    const primary = servers[0];
    primary.boundAddresses = () => servers.map((s) => s.address());
    const closePrimary = primary.close.bind(primary);
    primary.close = (cb) => {
      for (const s of servers.slice(1)) s.close();
      return closePrimary(cb);
    };
    return primary;
  })();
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
    lan: process.env.DEV_TLS_LAN === "1",
  });
  const where = server
    .boundAddresses()
    .map((a) => a.address)
    .join(", ");
  console.log(
    `dev TLS front: wss://localhost:${server.address().port} (${where}) -> 127.0.0.1:${targetPort}`,
  );
  for (const sig of ["SIGINT", "SIGTERM"]) process.on(sig, () => process.exit(0));
}
