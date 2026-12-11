// Gate-only TLS front for a signaling server that can record the baby's signal frames and serve them to
// a parent later (alpha-connection-model task 5.4, "a stored stop replayed after a parent restart").
// Node built-ins only, the same rule as scripts/dev-tls-front.mjs. It forwards every byte unchanged and only
// reads copies of the WebSocket frames; it holds no key and sees sealed envelopes only (a signal payload is
// ciphertext), so what it records is what any relay operator could store.
//
//   node relay-tap.mjs --listen 18809 --target 18797 --cert leaf.crt --key leaf.key --control 18810
//
// The control port listens on 127.0.0.1 and takes plain GET requests (the gate runs next to it):
//   /record/start   keep the baby's signal frames from now on
//   /record/stop    stop keeping them
//   /status         JSON {recorded, parent: bool, baby: bool}
//   /inject         write each kept frame to the newest parent connection as the relay would have
//                   served it (`{"type":"signal","from":<the baby's client id>,"payload":...}`); prints the count
// Nothing is written to disk; the log holds the listening line, connection counts and, per recording, frame counts by role and type (no content).
import net from "node:net";
import tls from "node:tls";
import http from "node:http";
import fs from "node:fs";

const args = Object.fromEntries(
  process.argv
    .slice(2)
    .reduce(
      (acc, v, i, all) => (v.startsWith("--") ? [...acc, [v.slice(2), all[i + 1]]] : acc),
      [],
    ),
);
for (const k of ["listen", "target", "cert", "key", "control"]) {
  if (!args[k]) {
    console.error(`relay-tap: --${k} is required`);
    process.exit(2);
  }
}

/** Incremental reader of unfragmented text frames after the HTTP upgrade; gives up on anything else. */
function frameReader(onText) {
  let buf = Buffer.alloc(0);
  let upgraded = false;
  let dead = false;
  return (chunk) => {
    if (dead) return;
    buf = Buffer.concat([buf, chunk]);
    if (!upgraded) {
      const end = buf.indexOf("\r\n\r\n");
      if (end < 0) return;
      buf = buf.subarray(end + 4);
      upgraded = true;
    }
    for (;;) {
      if (buf.length < 2) return;
      const fin = (buf[0] & 0x80) !== 0;
      const op = buf[0] & 0x0f;
      const masked = (buf[1] & 0x80) !== 0;
      let len = buf[1] & 0x7f;
      let off = 2;
      if (len === 126) {
        if (buf.length < 4) return;
        len = buf.readUInt16BE(2);
        off = 4;
      } else if (len === 127) {
        if (buf.length < 10) return;
        len = Number(buf.readBigUInt64BE(2));
        off = 10;
      }
      if (len > 1 << 20) {
        dead = true;
        return;
      }
      const need = off + (masked ? 4 : 0) + len;
      if (buf.length < need) return;
      let payload = buf.subarray(off + (masked ? 4 : 0), need);
      if (masked) {
        const key = buf.subarray(off, off + 4);
        payload = Buffer.from(payload.map((b, i) => b ^ key[i % 4]));
      }
      buf = buf.subarray(need);
      if (fin && op === 1) {
        try {
          onText(JSON.parse(payload.toString("utf8")));
        } catch {
          // not JSON: not ours
        }
      }
    }
  };
}

function serverFrame(text) {
  const body = Buffer.from(text, "utf8");
  let head;
  if (body.length < 126) head = Buffer.from([0x81, body.length]);
  else if (body.length < 65536) {
    head = Buffer.alloc(4);
    head[0] = 0x81;
    head[1] = 126;
    head.writeUInt16BE(body.length, 2);
  } else {
    head = Buffer.alloc(10);
    head[0] = 0x81;
    head[1] = 127;
    head.writeBigUInt64BE(BigInt(body.length), 2);
  }
  return Buffer.concat([head, body]);
}

const conns = new Set();
let recording = false;
const kept = [];
// Frame counts by role and type while recording (no content): tells a missing stop from a tap that misreads frames.
const seen = {};

const server = tls.createServer(
  { cert: fs.readFileSync(args.cert), key: fs.readFileSync(args.key) },
  (client) => {
    const state = { role: null, clientId: null, socket: client };
    console.log("relay-tap: client connected");
    conns.add(state);
    const upstream = net.connect(Number(args.target), "127.0.0.1");
    const fromClient = frameReader((m) => {
      if (typeof m.role === "string" && state.role === null) state.role = m.role;
      if (recording) {
        const k = `${state.role}:${m.type}`;
        seen[k] = (seen[k] ?? 0) + 1;
      }
      if (recording && state.role === "baby" && m.type === "signal" && "payload" in m) {
        kept.push({ from: state.clientId, payload: m.payload });
      }
    });
    const fromServer = frameReader((m) => {
      if (m.type === "welcome" && typeof m.clientId === "string") state.clientId = m.clientId;
    });
    client.on("data", (d) => {
      fromClient(d);
      upstream.write(d);
    });
    upstream.on("data", (d) => {
      fromServer(d);
      client.write(d);
    });
    const done = () => {
      conns.delete(state);
      client.destroy();
      upstream.destroy();
    };
    client.on("error", done).on("close", done);
    upstream.on("error", done).on("close", done);
  },
);
server.on("tlsClientError", (e) =>
  console.log(`relay-tap: tls client error ${e.code ?? e.message}`),
);
server.listen(Number(args.listen), "0.0.0.0", () =>
  console.log(`relay-tap: listening on ${args.listen}`),
);

const open = (role) => [...conns].filter((c) => c.role === role && !c.socket.destroyed);
http
  .createServer((req, res) => {
    const reply = (s) => res.end(`${s}\n`);
    if (req.url === "/record/start") {
      recording = true;
      kept.length = 0;
      for (const k of Object.keys(seen)) delete seen[k];
      return reply("recording");
    }
    if (req.url === "/record/stop") {
      recording = false;
      console.log(
        `relay-tap: recorded ${kept.length}; frames seen while recording ${JSON.stringify(seen)}`,
      );
      return reply(String(kept.length));
    }
    if (req.url === "/status") {
      return reply(
        JSON.stringify({
          recorded: kept.length,
          parent: open("parent").length > 0,
          baby: open("baby").length > 0,
        }),
      );
    }
    if (req.url === "/inject") {
      const parents = open("parent");
      const target = parents[parents.length - 1];
      console.log(
        `relay-tap: inject: ${parents.length} parent connection(s), ${kept.length} kept, ${kept.filter((k) => k.from).length} with a sender id`,
      );
      if (!target) return reply("0");
      let n = 0;
      for (const k of kept) {
        if (!k.from) continue;
        target.socket.write(
          serverFrame(JSON.stringify({ type: "signal", from: k.from, payload: k.payload })),
        );
        n += 1;
      }
      return reply(String(n));
    }
    res.statusCode = 404;
    reply("unknown");
  })
  .listen(Number(args.control), "127.0.0.1");
