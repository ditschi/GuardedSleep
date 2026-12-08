# Tasks

Every slice: the implementer writes the red acceptance test with the `spec: alert-outputs/<slug>` (or `parent-alerts/<slug>`) markers and stops; the planner reads the failure output and confirms solid red; then green, `just test-affected`, commit. Layer rules: the core stays sans-IO (no clock, no I/O); `app` renders contract models only; every socket and HTTP client comes from the guarded factory.

## 0. Preconditions

- [x] 0.1 `rework-noise-alerting` is applied (`NoiseAlertStarted`, `AlertVolumeStep`, `NoiseAlertEnded { reacted }`, `PauseStarted` in `crates/guardedsleep-core/src/link/event.rs`). Verify with `grep` on `origin/main`. Verified on origin/main (93095dcd).
- [x] 0.2 `add-offline-lan` task 2.2 is applied (permissive network security config, guarded connection factory, Kotlin address check, lint against direct construction, release-APK assertion). Verified on origin/main: `PrivateAddressCheck.kt`, `GuardedConnections.kt`, `ConnectionFactoryGuardTest.kt` in `apps/android/platform`. Owner decision 2026-12-07: this change drops its standalone `AddressClass` and extends `PrivateAddressCheck` (`classify`, `HostClass`).
- [x] 0.3 Locate the level meter's 0–100 mapping; if it lives in the platform, slice 1 moves it into the core. Finding: it lives in the Kotlin `ui-contract` (`meterFraction` in `UiContract.kt`: -60 to -10 dBFS onto 0..1). Slice 1 adds `meter_level(rms) -> u8` to the core with the same scale; making Kotlin delegate to it is not done yet (follow-up: `ui-contract` must not depend on `core-bindings`, so the delegation needs a design decision; the core and ffi function exist). Decided 2026-12-08: the design needs one scale, not one call site; the delegation is a backlog `IDEA` under `parent-alerts`.

## 1. Slice (core): Noise alert started payload, Volume step payload, Alert ended by Pause, Connection alarm stage payload, Baby battery low payload, Test event payload, Payload carries no identifying data

Scenarios: `alert-outputs/noise-alert-started-payload`, `alert-outputs/volume-step-payload`, `alert-outputs/alert-ended-by-pause`, `alert-outputs/connection-alarm-stage-payload`, `alert-outputs/baby-battery-low-payload`, `alert-outputs/test-event-payload`, `alert-outputs/payload-carries-no-identifying-data-failure`

- [x] 1.1 Red (implementer brief): Rust unit tests and vectors in `crates/guardedsleep-core` for a pure mapping from link events to `OutputEvent` and `render_output_json(event, ts_ms) -> String`: the six payloads of the spec byte for byte, a closed field set per event type (schema test over every type), `LowBattery { pct: 10, critical: false }` → one `baby_battery_low`, no event for a tone repeat. A `gs-scenario` trace asserts that the output effect follows the alert effects of the same input. Markers: `noise-alert-started-payload`, `volume-step-payload`, `alert-ended-by-pause`, `connection-alarm-stage-payload`, `baby-battery-low-payload`, `test-event-payload`, `payload-carries-no-identifying-data-failure`. Stop after red.
- [x] 1.2 Green: the mapping (design D1; level through the meter mapping), `ffi` export of `OutputEvent` and the renderer, `just api-snapshot`. Verify: tests, `just api-check`, the sim canary.
- [x] 1.3 Commit.

## 2. Slice (platform): Private address allowed in clear, Local host name allowed in clear, ULA broker allowed in clear, Tailscale address counts as local, Tailscale name counts as local, Internet destination over HTTPS after the warning, Internet destination in clear refused, Loopback refused

Scenarios: `alert-outputs/private-address-allowed-in-clear`, `alert-outputs/local-host-name-allowed-in-clear`, `alert-outputs/ula-broker-allowed-in-clear`, `alert-outputs/tailscale-address-counts-as-local`, `alert-outputs/tailscale-name-counts-as-local`, `alert-outputs/internet-destination-over-https-after-the-warning`, `alert-outputs/internet-destination-in-clear-refused-failure`, `alert-outputs/loopback-refused-failure`

- [x] 2.1 Red (implementer brief): JVM table test in `apps/android/platform/src/test` for `PrivateAddressCheck.classify(InetAddress)` over the full D2 table (IPv4-mapped, NAT64, 6to4, Teredo, scope ids, `0.0.0.0`, broadcast, `169.254/16`) and for the save-time check of the `AlertOutput` policy with a fake resolver (URL parser rejects userinfo and backslashes; an unresolvable name is "not reachable"). Markers for the eight scenarios. The `LanOnly` policy of `add-offline-lan` must keep passing its own tests. Stop after red.
- [x] 2.2 Green: `PrivateAddressCheck` shared by `LanOnly` and `AlertOutput` (`HostClass.isLanOnly` / `isLocal`); the warning state "once per new host". Verify: tests, `add-offline-lan` tests unchanged.
- [x] 2.3 Commit.

## 3. Slice (platform): Host name moves to a public address, Encrypted local host moves to the internet, Redirect is not followed

Scenarios: `alert-outputs/host-name-moves-to-a-public-address-attack`, `alert-outputs/encrypted-local-host-moves-to-the-internet-attack`, `alert-outputs/redirect-is-not-followed-attack`

- [x] 3.1 Red (implementer brief): JVM tests with OkHttp `mockwebserver3` and a fake resolver that answers differently on the second call: the custom `Dns` refuses the set, `NO_PROXY`, the stored host class needs a new warning, a 302 is a failure "rejected 302" and nothing reaches the redirect target. Extend the factory lint to `OkHttpClient.Builder`, `SSLSocketFactory.createSocket`, `URL.openConnection`, `HttpURLConnection` and `DatagramSocket`; add the config test that fails on `<certificates src="user">`. Markers for the three scenarios. Stop after red.
- [x] 3.2 Green: the `AlertOutput` policy (design D3), `HttpsOnly` as the factory default if `add-offline-lan` did not make it so. Verify: tests, the lint test.
- [x] 3.3 Commit.

## 4. Slice (platform): Webhook times out during an alert, Long outage fills the queue, Destination edited while events are queued, Test event reports the result

Scenarios: `alert-outputs/webhook-times-out-during-an-alert`, `alert-outputs/long-outage-fills-the-queue-failure`, `alert-outputs/destination-edited-while-events-are-queued-failure`, `alert-outputs/test-event-reports-the-result`

- [x] 4.1 Red (implementer brief): Kotlin acceptance DSL over `TestPhones` with a fake clock and a fake sender: the alert channels start at t = 0 while the webhook hangs, tries at 0, 5, 15 s (±1 s), 200 events keep the 50 newest, an edit drops the queue, monitoring stop drops the queue, the test event reports each failure class of the enum. New DSL verbs get `openspec/glossary.md` entries. Markers for the four scenarios. Stop after red.
- [x] 4.2 Green: the queue (D6, `OutputDelivery`) wired into the link runner's effect loop after the alert effects, behind the `OutputSender` seam. Verify: tests.
- [x] 4.3 Commit.
- [x] 4.4 The webhook sender (D5, OkHttp from `GuardedConnections` with the `AlertOutput` policy) behind `OutputSender`, with the TLS path test (warning confirmed, then send); it needs the output settings, so it comes with the first slice that stores a destination.

## 5. Slice (platform): Self-signed certificate trusted once, Pinned certificate changes, Host name does not match, Trusted fingerprint overrides the host name

- [x] 5.1 Red (implementer brief): JVM tests with `MockWebServer` over TLS (held certificates from `okhttp-tls`, test scope only, justify in the PR if not yet present) and a raw TLS socket for MQTT: the trust step closes after the handshake and the server sees no request; a pinned destination refuses a different, publicly valid certificate; a wrong host name without a pin fails for the webhook and for the MQTT socket; a pinned leaf with another host name passes; editing the port deletes the pin. Markers for the four scenarios. Stop after red.
- [x] 5.2 Green: the trust manager and verifier (D7). Verify: tests. Result: `net/DestinationTrust.kt` (an `X509ExtendedTrustManager` per destination, reusable for a raw `SSLSocket` through `tlsContext(trust)`), `GuardedConnections.postJson/httpClient(pin)`, pins per `scheme://host:port` in `OutputSettingsStore`; the MQTT half is listed under 6.1.
- [x] 5.3 Commit.

## 6. Slice (platform): Topics and discovery, Parent device disappears, Output turned off clears the broker, Broker unreachable all night

- [x] 6.1 Red (implementer brief): JVM tests against a byte-level fake broker in `platform/src/test`: CONNECT with client id, credentials and last will; QoS 1 events with PUBACK by packet id; retained state, availability and discovery (JVM snapshot of the discovery documents, `unique_id` from the install id); empty retained messages on turning off and on a prefix change; a broken connection leaves the will to the broker; the bounded parser refuses an oversized remaining length; prefix validation. "Broker unreachable all night" runs in the `TestPhones` DSL with the broker down. Markers for the four scenarios. MQTT TLS variants owed from slice 5 (D7, reuse `DestinationTrust.tlsFactory()`; webhook side is done in `CertificateTrustTest`): a wrong host name without a pin fails with "Certificate error" (set `endpointIdentificationAlgorithm = "HTTPS"` on the `SSLSocket`); an untrusted chain without a pin closes after the handshake and the broker sees no CONNECT (fingerprint for the trust dialog); a pinned broker refuses another, publicly valid leaf; a pinned leaf passes whatever its host name (no host name check for a pin); editing the port or host of the broker deletes its pin. Stop after red. Result: 31 red tests (MqttClientTest 13, MqttPacketsTest 5, MqttTopicsAndDiscoveryTest 6, MqttTlsTest 7) plus the broker-unreachable acceptance scenario, red commit 5e762eb2.
- [x] 6.2 Green: the MQTT client (D4). Verify: tests; manual check against a local Mosquitto (`docker run eclipse-mosquitto`, plain and TLS), recorded in the PR. Result: all green (platform 579 tests, app AcceptanceTest 32). Retained state follows the pause end (the platform schedules `idle` at the event's `until`, as the core sends no pause-end event) and the end of a connection alarm (the platform derives it from the existing `LinkEvent.LinkRestored`, no core change; an alert or pause that is current is never overwritten). Manual Mosquitto check NOT DONE: `eclipse-mosquitto` (2.1.4 and 2.0) pulled with owner approval, but in this environment every Mosquitto start with a config file (`-c`, even the image's stock config, as root or as `mosquitto`, with and without seccomp or ulimit changes) fails with `Unable to open config file`, so neither the plain nor the TLS listener could be set up; the cause is the local Docker runtime, not our config. Run it on another machine before release. Known limitation: retained messages are not cleared when the broker is unreachable at turn-off and there is no retry at the next connect.
- [x] 6.3 Commit.

## 7. Slice (platform): Backup rules exclude the output settings, Failed send logs no secret

- [x] 7.1 Red (implementer brief): a JVM test that parses `backup_rules.xml` and `data_extraction_rules.xml` and asserts both exclude the outputs' sealed file and DataStore file; a test that a failed send (timeout and refused connection with an exception whose message holds the host) logs and shows only the enum text; extend the log canary input with a known password and webhook URL. Markers for the two scenarios. Stop after red.
- [x] 7.2 Green: storage (D8) with its own Keystore alias, the XML rules, the failure enum. Verify: tests, canary. Result: the backup rules already exclude the whole `file` domain (no XML change, guard test `BackupRulesTest`); the D8 DataStore is not built, the settings live only in the sealed `OutputSettingsStore`; failure enum with text and `CanarySet::add_webhook_output` added.
- [x] 7.3 Commit.

## 8. Slice (app and platform): First failed alert event shows the time, Failed output appears in the readiness list

- [x] 8.1 Red (implementer brief): Kotlin DSL over `TestPhones`: the failed alert event shows "Last delivery failed at 03:14" in Settings › Smart home and the lowest-priority readiness hint, without notification, sound or vibration; a later delivery clears both. Markers `alert-outputs/first-failed-alert-event-shows-the-time`, `parent-alerts/failed-output-appears-in-the-readiness-list`. Stop after red.
- [x] 8.2 Green: contract models, the Smart home screen under Settings › Advanced (stable test ids `smart_home_mqtt_*`, `smart_home_webhook_*`, `smart_home_test_event`, `smart_home_trust_certificate`), copy in `locales/en.json` (warning text from the design's privacy section, help text: at least once, HTTPS plus trusted certificate for token URLs, CGNAT note, `.local` hint) and all locales via the usual translation step, none `critical`; `just gen`. Verify: tests, Roborazzi in the pinned image.
- [x] 8.3 Commit. 8.2 is on `main` as d9c5e8d6 (#214).

## 9. Docs

- [x] 9.1 AGENTS.md §7.1 exception, §7.8 policies and the §9 row (texts in the design's privacy section); `docs/concept/vision.md` privacy section; `docs/backlog.md`: web client outputs, inbound commands and named cloud services as `IDEA`. Commit.

## 10. Closing checks

- [x] 10.1 `just spec-check`, `just mutants` (core mapping: zero survivors), `just lint`, `just test`, `just build-android` with the release-APK assertion. Report any SKIPPED. Done 2026-12-08: spec-check 0 of 34 scenarios unmarked; cargo-mutants on `output/mod.rs` with the `output::` tests (the finishing branch has no Rust diff for `just mutants origin/main`): 113 caught, 0 missed, 3 unviable, after new tests for the test alert, a step without an alert and the UTC calendar; `just lint` and `just test` green with no SKIPPED task; `just build-android` green, `release-check` PASS, one sub-check skipped (`test-ca-embedded-check` needs `GS_TEST_CA`).
- [x] 10.2 `refactor-scout` in diff mode against `origin/main`; accepted findings to the implementer; re-run the checks. Done 2026-12-08: accepted one send-time address policy (`AlertOutput.forDestination`), the confirmed-warning host match (a bug fix with a test that was red), the shared save, pin and turn-off steps, and one `dnsTo` test resolver; rejected one shared URL parser for the MQTT and webhook fields, because it would change accepted input (leading zeros, port 0). `just test-android platform`: 630 tests, 0 failures.
