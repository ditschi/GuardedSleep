# Alpha hardware test plan

`STATUS: UNDER DISCUSSION` — companion to [ADR-018](../../openspec/changes/archive/2026-10-20-adr-018-alpha-milestone-scope-and-trust-features/design.md) §4/§5 and [ADR-016](../../openspec/changes/archive/2026-10-21-adr-016-test-strategy-local-virtual-physical/design.md) Stage 3. Results are recorded per device as a local `gs-device-report/1` ([test-schemas.md](../technical/test-schemas.md) §3); nothing is uploaded.

## Tester briefing (read first — conditions from the Critical Review 2026-10-20)

- **This is an alpha. With a real child, keep an independent baby monitor running** (or an adult nearby) until the 8 h soak (Round 3) has passed on exactly this device pair.
- **Connection-loss alarms come after 60 s.** Between 20 s and 60 s the parent unit only shows orange/red; sound starts at 60 s (soft tone every 10 s), continuous from 3 min.
- **The parent unit is a single point of failure.** If it dies or the app is killed, nobody is alerted; the baby unit only shows a dim pulse.
- **A browser parent works only while its page is open and the screen is on.** Never use a browser as the only parent unit overnight.
- **Round 1 runs on home Wi-Fi.** With `alpha-connection-model` the default setup signals through the project server (`gs.mydata.rocks`); an own relay remains possible in addition. Mobile-data rounds run through the project server and its TURN: a pair with no direct path must connect through the relay, and when the server is unreachable it must fail visibly with the `server_unreachable` or `media_blocked` troubleshooter, never silently.
- **Record every run:** device, Android version, OEM skin, network type. Nothing counts as "protected" on a device until the soak passed on it; otherwise label results "not soak-tested".

## 0. Before any hardware round

- [ ] Host simulation green: `cargo test -p guardedsleep-sim -p guardedsleep-core` (AC-9, AC-10 on the host).
- [ ] Emulator gate green: `scripts/poc/local-gate.sh` (AC-1 … AC-4, AC-10; 30 min Doze).
- [ ] Debug APK installed on both units (`adb install -r -g guardedsleep-debug.apk`; app id `org.guardedsleep.app.dev`).
- [ ] Signaling: a LAN or self-hosted server as **primary** (`just stack-lan` on a PC/NAS, or the Traefik setup) and a public server as **fallback** in Advanced → signaling URLs; TURN configured for mobile-data runs. Offline use on one Wi-Fi or hotspot (UC-4) has its own round (Round 6).
- [ ] Note per device: manufacturer, model, Android version, OEM skin, battery health, whether it is rooted.

## 1. Devices

| Role                     | Minimum                               | Why                                         |
| ------------------------ | ------------------------------------- | ------------------------------------------- |
| Reference                | one recent Pixel or stock-like device | baseline behaviour                          |
| Aggressive OEM           | one Samsung **or** Xiaomi/OPPO        | battery manager, DND and full-screen quirks |
| Old phone as baby (C)    | Android 8–10 phone                    | Persona C, process killing, weak Wi-Fi      |
| Laptop / desktop browser | Chrome and Edge                       | web baby and web parent roles               |
| Optional                 | tablet as baby                        | screen size, charging habits                |

## 2. Round 1 — native ↔ native at home (Wi-Fi, LAN server)

| ID                 | Scenario                                             | Pass when                                                                          |
| ------------------ | ---------------------------------------------------- | ---------------------------------------------------------------------------------- |
| S-pair-qr          | Baby shows code, parent scans it                     | connected ≤ 15 s; code closes after pairing; expired code shows "Show new code"    |
| S-pair-paste       | Paste the code instead of scanning                   | same as above                                                                      |
| S-one-tap          | Stop both, start parent from home                    | connected ≤ 15 s without touching the baby unit                                    |
| S-noise-locked     | Parent locked, cry/noise near baby unit              | full-screen alert + vibration + child audio ≤ 2 s                                  |
| S-noise-silent-dnd | Parent on silent **and** in DND                      | alert still audible (alarm stream, DND bypass)                                     |
| S-probe            | Test alert from parent                               | full chain on parent; **nothing audible or visible changes on the baby unit**      |
| S-listen           | Push-to-listen, then slide-to-lock                   | audio within 2 s; lock persists; auto-stop after 60 min                            |
| S-wifi-baby-short  | Baby Wi-Fi off 20 s, on again                        | no level 2; reconnects by itself; listen resumes if it was on                      |
| S-wifi-baby-long   | Baby Wi-Fi off 90 s                                  | level 2 alarm ≤ 62 s after last contact; restored banner afterwards; no QR re-scan |
| S-wifi-parent      | Same two cases on the parent unit                    | same expectations, parent side shows them                                          |
| S-kill-baby        | Swipe away / force-stop the baby app                 | parent level 2 ≤ 62 s; "Tap to resume" notification on the baby                    |
| S-kill-parent      | Force-stop the parent app, reopen                    | parent resumes monitoring by itself (sticky service) or with one tap               |
| S-stop-baby        | Stop monitoring on the baby unit                     | parent shows one "Baby unit stopped monitoring" alert, no escalation               |
| S-reboot-baby      | Reboot the baby unit overnight-style                 | parent reaches level 2 (auto-start after reboot is deferred)                       |
| S-router-reboot    | Reboot the router                                    | recovers without user action; level depends on outage length                       |
| S-server-restart   | Restart the signaling server while connected         | no visible change; later outages still recover                                     |
| S-battery          | Run the baby to < 15 % unplugged; unplug the charger | low-battery and "no longer charging" notices on the parent                         |

## 3. Round 2 — child-side silence (baby unit)

| ID                | Scenario                                                    | Pass when                                                                                     |
| ----------------- | ----------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| S-silence-call    | Call the baby unit                                          | no ring, no vibration, **screen stays dark**                                                  |
| S-silence-sms     | SMS and a messenger message                                 | same                                                                                          |
| S-silence-charge  | Plug/unplug the charger                                     | no sound; screen stays dark (also check "wake screen when plugged in" OEM setting)            |
| S-silence-lowbat  | System low-battery warning                                  | no sound                                                                                      |
| S-silence-alarm   | Alarm clock set on the baby unit                            | **rings** (allowed by design); parent showed "Alarms can still sound" and the next alarm time |
| S-silence-status  | Turn ringer to vibrate / normal manually during monitoring  | parent chip changes to "may buzz" / "may ring" within one heartbeat interval                  |
| S-silence-remote  | Revoke the app's DND rule manually, then "Silence remotely" | rule re-applied; result shown on both units                                                   |
| S-silence-restore | Stop monitoring                                             | previous ringer/DND mode is back                                                              |
| S-silence-crash   | Force-stop the baby during monitoring, reopen the app       | leftover rule removed and the user told so                                                    |
| S-app-silent      | Whole round                                                 | GuardedSleep itself never makes a sound, vibration or haptic on the baby unit                 |

## 4. Round 3 — overnight soak (≥ 8 h, ADR-016 §5)

Both phones in Doze, baby on charger (Persona B) and once on battery; repeat on the old phone. Record the soak metrics of `gs-device-report/1`: heartbeats expected/received, max gap, gaps over the alarm threshold, false alarms, battery start/end, foreground-service alive samples. Pass: no false level-2 alarm, no unnoticed monitoring loss, battery drain documented.

## 5. Round 4 — browser roles

Chromium-based browsers only for the alpha (Chrome, Edge): Firefox does not expose the DTLS certificate in its stats, so the mandatory fingerprint check fails and the page shows "This browser can't verify the secure connection".

| ID            | Scenario                                        | Pass / record                                                                                |
| ------------- | ----------------------------------------------- | -------------------------------------------------------------------------------------------- |
| S-web-baby    | Laptop Chrome/Edge as baby ↔ native parent      | pairing, noise alert, probe, outage recovery; parent shows silence status "unknown"          |
| S-web-parent  | Android Chrome as parent ↔ native baby          | alerts with the tab open; document what happens with the tab backgrounded and the screen off |
| S-web-reload  | Reload the web page                             | re-pairing required (PSK is memory-only) — shown honestly                                    |
| S-mobile-data | Both phones on mobile data, public server, TURN | pairing and recovery work (Persona A smoke)                                                  |

## 5a. Round 5 — connection model (after `alpha-connection-model` and `add-offline-lan`)

| ID                  | Setup                                                                         | Pass criterion                                                                                                               |
| ------------------- | ----------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| S-server-cross      | Baby on home Wi-Fi, parent on mobile data, default settings (project server)  | pairs from the QR code without input; note the connection type (direct or relayed) in Settings → Connection → Details        |
| S-turn (Persona A)  | Both devices on mobile data or behind a venue NAT with no direct path         | pairs and monitors through the project TURN; the relay shows in the connection type; recovery after a 2 minute outage works  |
| S-net-switch        | Parent walks out of Wi-Fi coverage onto mobile data during monitoring         | recovers before escalation level 2 where a direct path exists; otherwise the troubleshooter appears and the alarm still runs |
| S-offline-lan       | Router without uplink, Android ↔ Android and Android ↔ PC local mode          | pairs and monitors without internet; uplink loss during monitoring raises no alarm                                           |
| S-venue (Persona A) | Both devices on a venue or hotel Wi-Fi, then one on mobile data               | record success, connection type and any captive-portal or isolation effect                                                   |
| S-not-my-device     | Pair, then check the baby shows the parent device's name; tap "Not my device" | the pairing is forgotten on the baby and a new code can be shown                                                             |

## 5b. Round 6 — offline LAN

Setup and background: [offline LAN and hotspot guide](offline-lan-guide.md). A router whose WAN cable is unplugged (or a hotspot device with mobile data off) stands in for "no internet". Keep an independent monitor running.

| ID                   | Setup                                                                               | Pass / record                                                                                                                                           |
| -------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S-lan-pair-offline   | Android ↔ Android, router without uplink, pair from the QR code                     | pairs and monitors; noise alert and probe arrive                                                                                                        |
| S-lan-uplink-lost    | Pair and monitor with internet, then unplug the WAN cable for 10 min                | no connection alarm; Details show a direct LAN connection                                                                                               |
| S-lan-readdress      | Offline, monitoring; give the baby a new address (router DHCP change or restart)    | parent reconnects through discovery before escalation level 2, or shows the plain "pair again / DHCP reservation" copy if mDNS is blocked; record which |
| S-lan-isolation      | Guest network with client isolation                                                 | pairing fails visibly with the client-isolation copy; never a silent "connected"                                                                        |
| S-lan-hotspot        | A third device provides a hotspot without data; both units join it                  | as S-lan-pair-offline                                                                                                                                   |
| S-lan-hotspot-host   | The baby phone itself provides the hotspot, the parent joins it                     | record only: pairs or not, which address the invite shows (Advanced diagnostics)                                                                        |
| S-lan-pc-baby        | PC local mode as baby ↔ Android parent, offline                                     | pairs and monitors; closing the tab closes the LAN port within 30 s                                                                                     |
| S-lan-pc-baby-hidden | S-lan-pc-baby, baby tab hidden behind another tab (screen on) for 30 min            | record only: no lease loss on the parent; Chrome exempts pages with an open WebRTC connection from intensive throttling                                 |
| S-lan-pc-parent      | Android baby ↔ PC local mode as parent (Chrome, Edge), offline                      | pairs through the bridge; test tone confirmed; reach check passes before "monitoring started"                                                           |
| S-lan-laptop-hidden  | S-lan-pc-parent, tab hidden behind another tab for 10 min, then switch the baby off | record the time from baby off to the parent's sound; compare with a visible tab (60 s expected)                                                         |
| S-lan-laptop-audio   | As S-lan-laptop-hidden, with the parent playing the baby's audio audibly            | record whether the delay disappears (Chrome exempts pages audible in the last 30 s and pages with an open WebRTC data channel)                          |
| S-lan-laptop-sleep   | S-lan-pc-parent, close the lid or let the laptop sleep for 5 min, then wake it      | record what the page shows after wake and how long recovery takes; the sleep itself must never count as "protected"                                     |

## 5c. Round 7 — calibration and field checks of archived changes

Open device checks of changes that are archived; each row has a matching entry in the backlog's "Manual tests (owner, on device)". Record the result in the named design section (archived changes keep their design), then delete the backlog entry.

| ID                    | Setup                                                                                                                                                                                                                                                                                                                                                                                     | Pass / record                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S-ambient-calibration | Two Android parent phones (debug or alpha build), each paired with a baby unit; "Adapt alert volume to the room" on, microphone allowed; phone on a table speaker up, nothing playing. Rooms: quiet bedroom at night with the door closed; kitchen with the tap fully on, phone 1 m away; loud room with TV or music at party level. Open the test alert three times per room, 60 s apart | The test sheet line per room: quiet → "would start quietly", kitchen → "normally", loud room → "loud". A room one band off on **both** phones: move the edge in `BAND_EDGES` (`crates/guardedsleep-core/src/link/ambient.rs`) and the "Band edges" vectors in a light-track PR; one phone off alone stays. "Microphone not working" in the quiet bedroom: note the phone. Record in the table of design "Calibration"                                           |
| S-noise-threshold     | Owner's baby phone (raw capture) with the default threshold; a parent phone paired. Record the level in the device check for: a quiet room; talking at the table at about 2 m; a crying recording played at 1 m; a TV at normal volume                                                                                                                                                    | Talking at 2 m and crying each fire a noise alert; the quiet room never does in 10 min. Record the four levels and the chosen default in `alpha-field-test-feedback` design §3; change the provisional −36 dBFS in a light-track PR                                                                                                                                                                                                                             |
| S-talk-audible        | Two Android phones (`just install-android`), baby without headset, talk-back volume 50 %; parent holds talk for 10 s. Repeat with the baby's ringer off, then with the app's DND rule active                                                                                                                                                                                              | The voice is audible across the room each time; logs show `talk_route` = speaker, the target alarm index and an unreduced gain. Record in `alpha-field-test-feedback` design §4 and `add-talk-back` design §7                                                                                                                                                                                                                                                   |
| S-headphones-route    | Parent phone with Bluetooth headphones, then wired headphones. Per output setting ("System default", "Always on the phone speaker"): run the test alert, then switch the baby off until the connection alarm starts                                                                                                                                                                       | Per case: alert tones, room sound and connection alarm from speaker, headphones or both; whether "Alerts will play in your headphones" shows. Pass: with "Always on the phone speaker" tones and alarm come from the speaker. Record in `alpha-field-test-feedback` design §7                                                                                                                                                                                   |
| S-field-rerun         | Owner, two Android phones, fresh install, one evening setup                                                                                                                                                                                                                                                                                                                               | First-start permissions asked once; device check shows the plain internet line (hosts only in Details); test alert reads "Test alert received", no "Sound detected"; one battery indicator; "OK, stop here too" after a baby stop returns to Home; QR stays dim until "Make code brighter"; baby blocks code and start without the microphone; stop confirmation has two equal buttons; after a parent stop the baby says it waits and reconnects without input |
| S-capture-detached    | One real Android baby phone, debug build, quiet room; start the baby and leave it quiet for 60 s (`scripts/poc/capture-detached.sh` or the `mic_buffers` log lines)                                                                                                                                                                                                                       | `mic_buffers` keeps growing for the whole 60 s, no RTP packets leave the baby, and injected noise afterwards still fires the alert. Record in `quiet-link-no-rtp` design §0                                                                                                                                                                                                                                                                                     |
| S-opus-listening      | Baby phone sending recordings (crying, babbling, coughing, rustling, white noise) to a parent phone at 16, 24 and 32 kbit/s                                                                                                                                                                                                                                                               | Owner confirms 24 kbit/s is good enough for every sound, or names the rate; decide the audio quality setting (backlog `IDEA`)                                                                                                                                                                                                                                                                                                                                   |
| S-noise-quiet-hour    | Two Android baby phones with raw capture and the default threshold; quiet for 1 h, then talking at 2 m and a crying recording at 1 m                                                                                                                                                                                                                                                      | Both phones alert on talking and crying after the quiet hour; the quiet room never alerts. Record in `alpha-field-test-feedback` design §3                                                                                                                                                                                                                                                                                                                      |
| S-mobile-data         | Baby on Wi-Fi, parent on mobile data; then both on a congested cell; 2 h                                                                                                                                                                                                                                                                                                                  | NAT binding kept by ICE consent only, no extra reconnects at 15 s liveness, slow chip shows with its cause and clears on recovery. Record in `quiet-link-no-rtp` design §3                                                                                                                                                                                                                                                                                      |

## 6. Reporting

For each device: one report file, failures with steps, timestamps (date only in shareable copies) and screenshots; no IP addresses, SSIDs or pairing codes in anything shared.
