# Acceptance glossary

The acceptance vocabulary, defined once (`dev-toolchain` "Shared acceptance vocabulary"; design of the archived change `2026-11-29-add-spec-by-example-workflow` §8). It is the subset of actions and observations that the host simulation, `TestPhones` and the emulator gate can all observe. The Kotlin acceptance DSL (`Acceptance.kt` in `apps/android/test-fixtures`) uses only these terms; a JVM test (`AcceptanceTest`, `spec: dev-toolchain/new-dsl-action`) fails when a public DSL action is missing here. Each term names its DSL verb in backticks. Aligning `gs-scenario` action names with this list comes with the shared-runner decision.

An action the driver does not support fails as "unsupported action: <name>" and never passes.

## Actions

| Term         | DSL                 | Meaning                                                                                   |
| ------------ | ------------------- | ----------------------------------------------------------------------------------------- |
| start        | `starts`            | The device starts monitoring.                                                             |
| stop         | `stops`             | The device stops monitoring on purpose.                                                   |
| acknowledge  | `acknowledgesAlarm` | The parent acknowledges the link-lost alarm ("I'm checking").                             |
| listen       | `listens`           | The parent turns listening on.                                                            |
| talk         | `talks`             | The parent presses push-to-talk. Not supported by the JVM driver yet.                     |
| snooze       | `snoozes`           | The parent snoozes noise alerts for a duration.                                           |
| noise level  | `hearsNoise`        | The baby's microphone hears noise at a given level.                                       |
| noise stops  | `noiseStops`        | The baby's microphone hears the quiet room again.                                         |
| short sounds | `hearsShortSounds`  | The baby hears short repeated sounds for a duration, each far below any noise hold time.  |
| network down | `networkDown`       | One device loses its network; every live connection fails and none is made.               |
| network up   | `networkUp`         | The device's network is back; the cores' next attempts connect.                           |
| network drop | `losesNetwork`      | The device's network is off for a duration (time passes), then back.                      |
| kill         | `isKilled`          | The device's process is killed without a clean stop. Not supported by the JVM driver yet. |
| restart      | `restarts`          | The app starts again over its saved files.                                                |
| time passes  | `passes`            | Time moves on for both devices.                                                           |
| end of test  | `close`             | The devices stop monitoring and the harness is released.                                  |

## Observations

| Term                     | DSL                             | Meaning                                                                               |
| ------------------------ | ------------------------------- | ------------------------------------------------------------------------------------- |
| link phase               | `sees`                          | The device shows the given link phase (connecting, reconnecting, connected, ...).     |
| link phase, later        | `eventuallySees`                | The device shows the given phase within a time limit.                                 |
| link level               | `seesLevel`                     | The device shows the given escalation level (0 to 3).                                 |
| link-lost alarm          | `hasLinkLostAlarm`              | The parent raised the link-lost alarm.                                                |
| no alarm                 | `hasNoAlarm`                    | The parent raised no link-lost alarm.                                                 |
| link restored            | `seesLinkRestored`              | The parent shows that the link is back and how long it was down.                      |
| network signals          | `seesNetworkAvailableSignals`   | The device's platform reported a restored network this many times.                    |
| new attempt              | `startsNewAttemptWithin`        | A new attempt starts within a duration of the network coming back.                    |
| one connection           | `hasOneConnectionPerAttempt`    | No attempt of the device is left open next to the live one.                           |
| noise alert              | `seesNoiseAlert`                | The parent shows a noise alert.                                                       |
| no noise alert           | `hasNoNoiseAlert`               | The parent raised no noise alert: no notification, sound or vibration.                |
| full noise alerts        | `hasRaisedFullNoiseAlerts`      | The parent raised this many full alerts (full-screen, audio, repeating vibration).    |
| alarm sounds             | `hasRequestedAlarmSounds`       | The parent began this many alert sounds or vibrations for noise (none while snoozed). |
| snoozed alert            | `seesSnoozedNoiseAlert`         | The parent received a noise alert marked snoozed.                                     |
| missed events            | `seesMissedEventsNotice`        | The parent shows the missed-events notice after an outage.                            |
| room activity            | `seesRoomActivity`              | The parent shows that the baby room is active ("Activity in the room since ...").     |
| no room activity         | `seesNoRoomActivity`            | The device shows no room activity (the baby never does).                              |
| pairing verified         | `seesPairingVerified`           | The device has a verified link to its paired peer.                                    |
| failure or warning       | `seesWarning`                   | The device shows a terminal failure or a security warning.                            |
| talk state               | `seesTalk`                      | The parent's talk button is in the given state.                                       |
| peer stopped             | `seesPeerStopped`               | The device shows that the peer stopped on purpose, not that the link was lost.        |
| silence request          | `requestsSilence`               | The parent asks the baby phone to silence itself (the "Silence baby phone" action).   |
| silence request state    | `seesSilenceRequest`            | The parent shows the request as idle, pending, applied or failed.                     |
| no access                | `lacksDoNotDisturbAccess`       | The baby phone has no Do Not Disturb access, so quiet mode cannot turn on.            |
| quiet rule lost          | `losesQuietRule`                | The system removed the baby phone's quiet-mode rule behind the app's back.            |
| quiet mode by the parent | `seesQuietModeTurnedOnByParent` | The baby screen says the parent device turned quiet mode on.                          |
| quiet mode by the baby   | `seesQuietModeTurnedOnByItself` | The baby screen says quiet mode is on and names no parent.                            |
