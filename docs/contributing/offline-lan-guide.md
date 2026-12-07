# Offline LAN and hotspot guide

`STATUS: ALPHA` — how to use GuardedSleep on one Wi-Fi or hotspot **without internet** ([`add-offline-lan`](../../openspec/specs/offline-lan/spec.md), ADR-021 §1). For testers; the hardware round is [Round 6 in the alpha hardware test plan](alpha-hardware-test.md#5b-round-6--offline-lan).

## What works

| Topology                        | How it connects                                                                                                              |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| Android baby ↔ Android parent   | the baby phone runs a small listener while its code is shown or while it monitors; the parent reaches it on the same network |
| Android ↔ PC (local PC mode)    | the PC runs `guardedsleep-server --local --serve-web <web dir>`, which opens Chrome or Edge on `http://localhost`            |
| PC ↔ PC without internet        | not supported (second-PC forwarding is an `IDEA` in the backlog)                                                             |
| HTTPS web page ↔ phone, offline | not supported (it would need a certificate warning; rejected)                                                                |

Internet and LAN are used together: the units always try every mailbox of the pairing in parallel, so there is no "offline mode" to switch on. A router that loses its uplink during monitoring raises no alarm as long as the Wi-Fi itself keeps running.

## Before you rely on it

1. **Pair on the network you will use.** The code the baby shows carries its LAN address next to the internet mailboxes. Pairing without internet works; pairing with internet and going offline later works too, because a verified baby keeps telling the parent its current LAN address.
2. **Use a network without client isolation.** Guest networks, hotel and venue Wi-Fi often stop devices from reaching each other. Then no LAN connection is possible, and the app says so; use mobile data or an own network instead.
3. **Give the baby unit a fixed address if you can** (a DHCP reservation in the router). Without internet, the parent finds a baby whose address changed only through network discovery (mDNS). Some routers block mDNS; then an address change while both units are offline cannot be recovered, and you must pair again.
4. **Keep both units on power and the screens as the setup checklist says.** A browser parent works only while its tab is open and the laptop is awake (see "Laptop as parent unit").

## Phone hotspot

- **Preferred:** a third device (a spare phone, a travel router or a mobile Wi-Fi box) provides the hotspot; both units join it as normal clients.
- **A unit that is itself the hotspot** is not verified yet: a phone that provides the hotspot may announce its mobile-data address instead of its hotspot address. Try it only with an independent monitor running, and record the result (Round 6, `S-lan-hotspot-host`).
- Hotspots hand out new addresses on every start. Pair after the hotspot is up, or rely on discovery (point 3 above); turning the hotspot off and on again counts as an address change.
- Mobile data on the hotspot device does not matter for the LAN path; with data the units also use the project server in parallel.

## Local PC mode

1. Build the web client once (`just build-web`) and start the binary: `guardedsleep-server --local --serve-web apps/web/dist` (from a source checkout: `scripts/cargo.sh run -p guardedsleep-server -- --local --serve-web apps/web/dist`). It opens the default browser on `http://localhost:8080`; use Chrome or Edge.
2. The UI and its API listen on loopback only; only the signaling port (8787) listens on the LAN, and it opens only while a pairing is registered. Keys stay in memory: restarting the binary or closing the tab means pairing again.
3. **PC as baby:** the code on screen carries the PC's LAN address. **PC as parent:** the page reaches the phone's listener through the binary (`/lan-bridge`) and finds a moved baby through mDNS.
4. Firewall: allow incoming TCP 8787 on private networks only; the binary also uses mDNS (UDP 5353).

## Laptop as parent unit

- Confirm the test tone and keep the tab **visible**, the laptop **on power** and the **lid open**; sleep stops every alarm.
- Chrome slows timers in hidden tabs. While the connection is up (an open WebRTC data channel) Chrome exempts the tab from its strongest throttling; when the connection is lost and the page has been silent for 30 s, a tab hidden for 5 minutes may check its timers only once a minute ([Chrome 88 timer throttling](https://developer.chrome.com/blog/timer-throttling-in-chrome-88)). The connection-loss alarm can then come late. Round 6 measures it (`S-lan-laptop-hidden`).
- Never use a browser as the only parent unit overnight.

## When it does not connect

| Symptom                                    | Likely cause                         | What to do                                                      |
| ------------------------------------------ | ------------------------------------ | --------------------------------------------------------------- |
| Pairing never completes, no internet       | client isolation, or another network | join the same non-guest network; check both show the same Wi-Fi |
| Worked yesterday, not after router restart | address changed and mDNS is blocked  | DHCP reservation for the baby, or pair again                    |
| PC parent cannot reach the phone           | PC firewall or VPN                   | allow private-network traffic, pause the VPN                    |
| Browser parent alarm late                  | tab hidden, laptop asleep            | keep the tab visible and the laptop awake on power              |
