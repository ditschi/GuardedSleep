# Signaling server (Docker / Compose)

The signaling server is the Rust `guardedsleep-server` ([ADR-020](../../openspec/changes/archive/2026-10-20-adr-020-toolchain-and-development-setup/design.md) §6; `crates/guardedsleep-server` on the sans-IO `crates/guardedsleep-relay`). It replaced the Node `ws` server with the same environment variables, the same WebSocket protocol and the same `/healthz`. It can be run as a container built from this repository or from a **pre-built image on GitHub Container Registry (GHCR)**.

## Requirements

- Docker with BuildKit (default in current Docker Desktop / Engine)
- Docker Compose v2 (`docker compose`)

## Image layout

- **Dockerfile:** `docker/signaling-server/Dockerfile` (build context = **repository root**)
- **Build:** cargo-chef caches the dependency layer; the Rust channel comes from `rust-toolchain.toml`. Each platform (amd64, arm64) compiles natively.
- **Runtime:** `gcr.io/distroless/cc-debian13:nonroot` (about 30 MB, no shell), user `nonroot` (65532). It writes nothing, so the Compose files run it with `read_only: true`, `cap_drop: [ALL]` and `no-new-privileges`.
- **Ports:** `8787/tcp` (WebSocket signaling and `/healthz`) and `3478/udp` (STUN).
- **Health check:** the image has no `curl`, so `HEALTHCHECK` runs `guardedsleep-server --healthcheck`, which probes `GET /healthz` on loopback.

## Security (signaling)

The server applies baseline HTTP headers on the health endpoint (`nosniff`, `DENY` framing, `no-store`). WebSockets use a **64 KiB max message size**, **no per-message compression** (reduces compression-based abuse), a **`SIGNALING_ALLOWED_ORIGINS`** allowlist for browser `Origin` headers (connections **without** `Origin` stay allowed for native clients and tooling), and a **`SIGNALING_HELLO_TIMEOUT_MS`** window so connections cannot stay open indefinitely without completing `hello`. A second `hello` on the same socket is rejected. Liveness and abuse limits: the server pings every WebSocket every `SIGNALING_PING_INTERVAL_MS` (default `10000`, min `2000`) and terminates sockets that missed the previous ping, so ghost baby/parent sockets disappear within about two intervals. Per client IP, `SIGNALING_HELLO_RATE_PER_MIN` (default `20`) and `SIGNALING_NEW_ROOM_RATE_PER_MIN` (default `10`) cap hello attempts and room creation (`RATE_LIMITED`; `0` disables), and `SIGNALING_MAX_CONNECTIONS_PER_IP` (default `16`; `0` disables) caps open sockets so one address cannot take every slot (the extra socket is closed with `server full`). Per socket, `SIGNALING_FRAME_RATE_UNJOINED_PER_MIN` (default `120`) and `SIGNALING_FRAME_RATE_PER_MIN` (default `600`) cap frames before and after joining (`RATE_LIMITED`, then the socket is closed). Many families behind one carrier-grade NAT address share the connection cap; raise it if you serve such networks. Behind a reverse proxy these limits only work per client when `SIGNALING_TRUST_PROXY=1` is set (see [the public-server README](../../docker/public-server/README.md)); `SIGNALING_TRUST_PROXY=1` takes the client IP from the **rightmost** `X-Forwarded-For` hop (the one your proxy appended; set `SIGNALING_TRUSTED_PROXY_HOPS=n` for n proxies, taking the n-th from the right; default 1). Leading hops are client-controlled and ignored. IPs and room ids are never logged.

**Built-in STUN** (UDP, default `3478`): the server answers STUN Binding requests only (RFC 5389) with the sender's address and ignores everything else. It is on by default. A response is at most 44 bytes and at most 2.2 times its request (a bare 20-byte request, which browsers and libwebrtc send, gets 32 bytes for IPv4 or 44 for IPv6), so the server is useless as a traffic amplifier. Each source address gets `STUN_RATE_PER_MIN` answers per minute (default `60`), and the table of tracked addresses is bounded. `STUN_PORT` moves the port, `STUN_DISABLED=1` turns the responder off. Senders are never logged.

**Daily pairing count** (off by default): `--count-pairings` (or `GS_COUNT_PAIRINGS=1`) makes the server log one line per UTC day with the date and the number of different pairings that had both a baby and a parent device connected, for example `2027-01-10 active_pairings=37`; `incomplete` marks a day that was not counted in full. For this the server keeps the room ids of the day in memory until 00:00 UTC (at most 100,000); it never logs or stores them. Without the setting nothing is kept or logged. Operating it: [docker/public-server/README.md](../../docker/public-server/README.md#daily-pairing-count).

**Static web UI (experimental; specified in `add-offline-lan`, task 1.3):** `--serve-web <dir>` (or `GS_SERVE_WEB`) serves a built web UI from the same port, with `/index.html` as the fallback for client routes. `/healthz` and WebSocket upgrades keep working.

**Local mode (experimental; specified in `add-offline-lan`, task 1.3; `--local`, [ADR-021](../../openspec/changes/archive/2026-10-20-adr-021-offline-lan-topologies-locales-and-distribution/design.md) §1):** for a PC that hosts the relay on a LAN without internet. The UI and the registration endpoint bind to `127.0.0.1` and `::1` only (`--ui-port`, default `8080`); every request there must carry a loopback `Host` with that port, and a present `Origin` must be a loopback page. With `--serve-web`, the binary also opens the default browser on `http://localhost:<ui port>/` at start (`xdg-open`, `open` or `start`, fixed per OS, no shell) and prints the URL; `--no-open` or `GS_NO_OPEN=1` turns that off. Only the signaling port (`PORT`, bound to `GS_BIND`, default `0.0.0.0`) is on the LAN, and it serves nothing but signaling and `/healthz`. The relay requires admission: each joiner receives a nonce in a `challenge` message and answers with `admit` (`{"type":"admit","role","protocolVersion","mac"}`), whose `mac` is the lowercase hex of `HMAC-SHA256(admission key, "gs-relay-admit/2|" + nonce + "|" + role)` (`role` is the joining role, `baby` or `parent`). The joiner names no room and no frame on the LAN carries a room id: the relay checks the answer against every registered key (constant time, no early exit) and the matching key decides the pairing's room. A role slot is taken only after a valid answer, a newly admitted parent replaces the previous parent socket of its pairing (closed as going away, `replaced`), and sockets that do not authenticate within 5 seconds are closed. The local UI registers the pairing's admission key (`HKDF(PSK, "guardedsleep relay admission v1")`, 43 base64url characters) over loopback: `PUT /admission/<handle>` with the key as the body, where the handle is a 22-character base64url label that only names the registration and never crosses the LAN (`204`; the same key again is accepted, a different key under a known handle gets `409` until `DELETE /admission/<handle>`). At most four pairings are held; a fifth `PUT` gets `507` (the key table is full, not a malformed request) until a `DELETE` frees a slot. The relay never sees the PSK. The public server runs without admission (`hello`): it cannot know any PSK, and the end-to-end pairing proof plus DTLS protect the call as before.

When **`NODE_ENV=production`**, **`SIGNALING_ALLOWED_ORIGINS` must be non-empty** or the process exits at startup. The Docker image and Compose files set a localhost-only default so local runs work; **you must override this** with your real app origins (e.g. `https://app.example`) for any internet-facing deployment.

**ICE servers (protocol v3, additive; `alpha-connection-model` task 9.2):** with `STUN_URLS` set, `welcome` gains an optional `iceServers` field, an array of STUN URL strings without credentials (`{"type":"welcome","clientId":"…","roomId":"…","iceServers":["stun:gs.example.org:3478"]}`), so a lone member can gather server-reflexive candidates. With `TURN_URLS` and `TURN_SECRET` set the server also sends each member of a v3 room that holds at least one baby and one parent a message `{"type":"ice_servers","urls":["turn:gs.example.org:3478?transport=udp"],"username":"<expiry unix s>:<16 random bytes base64url>","credential":"<base64>","ttl":600}` with a credential of its own, **before** the `members`/`peer` update that completes the room, and a fresh one at half the lifetime while both roles stay joined (a renewal supersedes the previous credential). It is never sent into a room with one role, and clients cannot request it. The credential follows coturn's REST scheme (`--use-auth-secret`, [the TURN REST API section of the coturn README](https://github.com/coturn/coturn/blob/master/README.turnserver)): the password is `base64(HMAC-SHA1(TURN_SECRET, username))`. Settings: `PUBLIC_HOST` (the signaling host; the server refuses to start when a URL in `STUN_URLS` or `TURN_URLS` names another host, because clients drop such a set whole), `STUN_URLS` and `TURN_URLS` (comma separated; `stun:` and `turn:`/`turns:` URLs), `TURN_SECRET` (shared with coturn through the deployment environment, never logged), `TURN_TTL_S` (default and maximum `600`), `TURN_MAX_LIVE_PER_ADDR` (default `16`, enough for one household behind one NAT with up to 5 parent rooms on a baby device; live credentials per client address, an IPv4 address or an IPv6 /64, beyond which the room works without TURN). Without `TURN_SECRET` and `TURN_URLS` no `ice_servers` message is sent. Neither the user names nor the passwords are logged.

**Room model (signaling protocol v2):** at most **one baby** and up to **`SIGNALING_MAX_PARENTS`** parent units per room (default `1` for the MVP 1:1 pairing, cap `256`). The **product** roadmap caps paired parents at **4** per baby in-app (Phase 2); raise `SIGNALING_MAX_PARENTS` in deployment when multi-parent lands. The server broadcasts a **`members`** roster after each join/leave. With **more than two peers**, each **`signal`** must include **`to`** (target `clientId`) so WebRTC payloads reach the correct parent/baby pair. The `signal` payload is opaque to the server: since the alpha connection model clients send a sealed envelope, `{"env": "<base64url>"}` (up to about 11 KB for the largest class, under the 64 KiB frame cap), and the server forwards it unread.

Use **TLS** (reverse proxy or `wss://`) in production; the container alone speaks plain HTTP/WebSocket.

**Reverse proxy (Traefik, Caddy, nginx):** see **[docker/public-server/README.md](../../docker/public-server/README.md)** (the maintained Traefik example, Caddy and nginx variants). Only port 443 on the proxy, no published host port. Health endpoint: `GET /healthz`.

**Static PWA + signaling (full stack):** see **[web-docker.md](web-docker.md)** for the `docker/web` image and Compose examples under [docker/stack/](../../docker/stack/).

## Option A — build and run locally

From the **repository root**:

```bash
docker compose -f docker/signaling-server/compose.build.yaml build
docker compose -f docker/signaling-server/compose.build.yaml up
```

Foreground with rebuild after source changes:

```bash
docker compose -f docker/signaling-server/compose.build.yaml up --build
```

- Default URL: `http://127.0.0.1:8787/` (plain-text health response)
- WebSocket: same host and port as configured for the app (`PORT`, default `8787`)

### Ports and environment

Optional file `docker/signaling-server/.env` (see `docker/signaling-server/.env.example`):

- `SIGNALING_PORT` — port on your machine (default `8787`)
- `SIGNALING_INTERNAL_PORT` — port inside the container (default `8787`; must stay in sync with the port mapping)
- `STUN_PORT` — host UDP port published for STUN (default `3478`); `STUN_DISABLED=1` turns the responder off

## Option B — run a pre-built image from GHCR

Use this when CI (or you) has already pushed an image to GHCR.

1. Create `docker/signaling-server/.env` and set at least:

   ```bash
   SIGNALING_IMAGE=ghcr.io/<github-user-or-org>/guardedsleep-signaling:<tag>
   ```

   For private images, log in first:

   ```bash
   echo <GITHUB_TOKEN> | docker login ghcr.io -u <github-username> --password-stdin
   ```

2. From the **repository root**:

   ```bash
   docker compose -f docker/signaling-server/compose.ghcr.yaml pull
   docker compose -f docker/signaling-server/compose.ghcr.yaml up -d
   ```

`compose.ghcr.yaml` requires `SIGNALING_IMAGE` to be set (Compose will error if it is missing).

## Manual `docker build` (without Compose)

From the **repository root**:

```bash
docker build -f docker/signaling-server/Dockerfile -t guardedsleep-signaling:local .
docker run --rm --read-only --cap-drop ALL -p 8787:8787 -p 3478:3478/udp guardedsleep-signaling:local
```

For a development binary without Docker: `just dev` (server and Vite) or `scripts/cargo.sh run -p guardedsleep-server` on a host with cargo. `just smoke` runs the end-to-end smoke test against the built binary.

## CI: publish to GHCR

The workflow [`.github/workflows/docker-signaling.yml`](../../.github/workflows/docker-signaling.yml) (triggers; the build is the reusable [`docker-image.yml`](../../.github/workflows/docker-image.yml)) publishes `ghcr.io/<owner-lowercase>/guardedsleep-signaling` for the **`linux/amd64`** and **`linux/arm64`** platforms.

### Tag strategy ([ADR-008](../../openspec/changes/archive/2026-05-13-adr-008-container-image-build-and-distribution/design.md))

| Tag                    | When                                                                                                                | Intended consumer                                          |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `:latest`              | A `signaling-server-v*` git tag is pushed (a manual tag during the alpha, see [releases](release-and-changelog.md)) | Production self-hosters wanting "stable, current"          |
| `:vX.Y.Z`              | Same as `:latest`                                                                                                   | Reproducible deploys                                       |
| `:vX.Y`                | Same as `:latest`                                                                                                   | Auto-patch within a minor                                  |
| `:vX` (post-1.0 only)  | Same as `:latest`                                                                                                   | Auto-minor within a major                                  |
| `:dev` (alias `:edge`) | Every push to `main`                                                                                                | Testers / bleeding edge — **use this until first release** |
| `:sha-<short>`         | Every push (including PRs — PR builds are **not** pushed; the tag is for cache attribution only)                    | Exact-commit debugging                                     |

Until GuardedSleep cuts its first release, `:latest` does **not** exist; use `:dev` in the meantime.

Forks should adjust image names or secrets as needed.

## End-user deployment from GHCR

Drop-in self-hosting without cloning this repo — see [docker/stack/README.md](../../docker/stack/README.md) Mode B. The [`docker/stack/compose.ghcr.yaml`](../../docker/stack/compose.ghcr.yaml) file pulls both the signaling and the web image; for **signaling only** use [`docker/signaling-server/compose.ghcr.yaml`](../../docker/signaling-server/compose.ghcr.yaml).
