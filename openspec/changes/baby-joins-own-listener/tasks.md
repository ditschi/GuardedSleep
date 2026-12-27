# Tasks

Briefs for the `implementer` sub-agent. Each slice starts with a red test with the marker `// spec: offline-lan/<slug>`.

## 1. Slice: both units meet on the listener (core, simulation)

Scenarios: `both-units-meet-on-the-baby-s-listener`, `own-listener-moves-to-a-new-address`, `own-listener-stops`, `own-listener-hides-no-server-outage`, `pc-baby-unit-keeps-off-its-own-address`

- [x] 1.1 Red: simulation scenario and core tests
- [x] 1.2 Green: `join` on the listener input, own mailbox in the core, façades and API snapshots
- [x] 1.3 Commit

## 2. Slice: the Android baby joins inside the process

Scenarios: `both-units-meet-on-the-baby-s-listener`, `pairing-by-qr-code-without-internet`

- [x] 2.1 Red: JVM tests over `LanListener` and the controller
- [x] 2.2 Green: in-process connection, signaling factory, listener input for the invite run and for every link of the hub
- [x] 2.3 Commit

## 3. Checks

- [x] 3.1 Security review of the diff
- [x] 3.2 `just test-affected`, `just lint-code`, `just fmt-check`, `just spec-check`
- [ ] 3.3 Owner confirms the examples
- [ ] 3.4 Hardware: two phones connect and pair on a Wi-Fi without internet

## 4. Slice: review leftovers

Scenarios: `address-appears-after-the-start`, `address-arrives-after-the-network`, `address-appears-after-the-session-ended`, `pc-baby-unit-keeps-off-its-own-address`

- [x] 4.1 Android: open and admit once a private address appears
- [x] 4.2 Core: the recovery check leaves the own address out
- [x] 4.3 Android: the relay's effects are delivered in call order
- [x] 4.4 Spec: a verified connection leaves the own mailbox too
- [x] 4.5 Android: an address that follows the network opens the listener; keys are admitted per opening
