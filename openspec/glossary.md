# Acceptance glossary

The acceptance vocabulary, defined once (`dev-toolchain` "Shared acceptance vocabulary"; design of the archived change `2026-11-29-add-spec-by-example-workflow` §8). It is the subset of actions and observations that the host simulation, `TestPhones` and the emulator gate can all observe. The Kotlin acceptance DSL (`Acceptance.kt` in `apps/android/test-fixtures`) uses only these terms; a JVM test (`AcceptanceTest`, `spec: dev-toolchain/new-dsl-action`) fails when a public DSL action is missing here. Each term names its DSL verb in backticks. Aligning `gs-scenario` action names with this list comes with the shared-runner decision.

An action the driver does not support fails as "unsupported action: <name>" and never passes.

## Actions

| Term                 | DSL                          | Meaning                                                                                   |
| -------------------- | ---------------------------- | ----------------------------------------------------------------------------------------- |
| start                | `starts`                     | The device starts monitoring.                                                             |
| stop                 | `stops`                      | The device stops monitoring on purpose.                                                   |
| acknowledge          | `acknowledgesAlarm`          | The parent acknowledges the link-lost alarm ("I'm checking").                             |
| listen               | `listens`                    | The parent turns listening on.                                                            |
| talk                 | `talks`                      | The parent presses push-to-talk. Not supported by the JVM driver yet.                     |
| pause                | `pauses`                     | The parent pauses noise alerts for a duration.                                            |
| noise level          | `hearsNoise`                 | The baby's microphone hears noise at a given level.                                       |
| noise stops          | `noiseStops`                 | The baby's microphone hears the quiet room again.                                         |
| short sounds         | `hearsShortSounds`           | The baby hears short repeated sounds for a duration, each far below any noise hold time.  |
| tile tap             | `tapsQuickSettingsTile`      | The parent taps the Quick Settings tile (a screen reader may be active).                  |
| lock screen          | `locksScreen`                | The device is locked; a tile tap waits for the unlock.                                    |
| unlock               | `unlocks`                    | The device is unlocked; what waited for it runs.                                          |
| network down         | `networkDown`                | One device loses its network; every live connection fails and none is made.               |
| network up           | `networkUp`                  | The device's network is back; the cores' next attempts connect.                           |
| network drop         | `losesNetwork`               | The device's network is off for a duration (time passes), then back.                      |
| kill                 | `isKilled`                   | The device's process is killed without a clean stop. Not supported by the JVM driver yet. |
| restart              | `restarts`                   | The app starts again over its saved files.                                                |
| default alert        | `choosesDefaultAlertSetting` | The parent stores a preset as the default alert setting for every start.                  |
| switch alert         | `switchesAlertSetting`       | The parent switches the running session to a preset; it is not stored.                    |
| dismiss chip         | `dismissesRiskyChip`         | The parent taps dismiss on the risky chip; it hides for the running session only.         |
| time passes          | `passes`                     | Time moves on for both devices.                                                           |
| sealed write fails   | `sealedWriteFails`           | The device's sealed pairing record cannot be written from now on.                         |
| keep trying          | `keepsTrying`                | The parent taps Keep trying on the prompt; the tone chain counts from now on.             |
| stop from the prompt | `tapsStopOnThePrompt`        | The parent taps Stop monitoring on the prompt; it stops at once, with no confirmation.    |
| ambient level        | `measuresAmbientLevel`       | The parent device answers a measurement of its surroundings with this level (0.0 to 1.0). |
| adapt setting        | `adaptsStartVolume`          | The setting "start the alert to fit the room" is switched on (default) or off.            |
| test alert           | `runsTestAlert`              | The parent runs the test alert from its own sheet.                                        |
| close sheet          | `closesTestSheet`            | The test alert sheet is closed; the start volume it showed is gone.                       |
| end of test          | `close`                      | The devices stop monitoring and the harness is released.                                  |

## Observations

| Term                          | DSL                              | Meaning                                                                                            |
| ----------------------------- | -------------------------------- | -------------------------------------------------------------------------------------------------- |
| link phase                    | `sees`                           | The device shows the given link phase (connecting, reconnecting, connected, ...).                  |
| link phase, later             | `eventuallySees`                 | The device shows the given phase within a time limit.                                              |
| link level                    | `seesLevel`                      | The device shows the given escalation level (0 to 3).                                              |
| link-lost alarm               | `hasLinkLostAlarm`               | The parent raised the link-lost alarm.                                                             |
| no alarm                      | `hasNoAlarm`                     | The parent raised no link-lost alarm.                                                              |
| link restored                 | `seesLinkRestored`               | The parent shows that the link is back and how long it was down.                                   |
| network signals               | `seesNetworkAvailableSignals`    | The device's platform reported a restored network this many times.                                 |
| new attempt                   | `startsNewAttemptWithin`         | A new attempt starts within a duration of the network coming back.                                 |
| one connection                | `hasOneConnectionPerAttempt`     | No attempt of the device is left open next to the live one.                                        |
| noise alert                   | `seesNoiseAlert`                 | The parent shows a noise alert.                                                                    |
| no noise alert                | `hasNoNoiseAlert`                | The parent raised no noise alert: no notification, sound or vibration.                             |
| full noise alerts             | `hasRaisedFullNoiseAlerts`       | The parent raised this many full alerts (full-screen, audio, repeating vibration).                 |
| alert started once            | `hasStartedItsAlertOnce`         | The parent started one display alert, one vibration and the warning tone for noise.                |
| no alert channel              | `hasStartedNoAlertChannel`       | The parent started no display alert, vibration or warning tone.                                    |
| missed events                 | `seesMissedEventsNotice`         | The parent shows the missed-events notice after an outage.                                         |
| room activity                 | `seesRoomActivity`               | The parent shows that the baby room is active ("Activity in the room since ...").                  |
| no room activity              | `seesNoRoomActivity`             | The device shows no room activity (the baby never does).                                           |
| pairing verified              | `seesPairingVerified`            | The device has a verified link to its paired peer.                                                 |
| failure or warning            | `seesWarning`                    | The device shows a terminal failure or a security warning.                                         |
| talk state                    | `seesTalk`                       | The parent's talk button is in the given state.                                                    |
| peer stopped                  | `seesPeerStopped`                | The device shows that the peer stopped on purpose, not that the link was lost.                     |
| silence request               | `requestsSilence`                | The parent asks the baby phone to silence itself (the "Silence baby phone" action).                |
| silence request state         | `seesSilenceRequest`             | The parent shows the request as idle, pending, applied or failed.                                  |
| no access                     | `lacksDoNotDisturbAccess`        | The baby phone has no Do Not Disturb access, so quiet mode cannot turn on.                         |
| quiet rule lost               | `losesQuietRule`                 | The system removed the baby phone's quiet-mode rule behind the app's back.                         |
| quiet mode by the parent      | `seesQuietModeTurnedOnByParent`  | The baby screen says the parent device turned quiet mode on.                                       |
| quiet mode by the baby        | `seesQuietModeTurnedOnByItself`  | The baby screen says quiet mode is on and names no parent.                                         |
| alert setting                 | `hasAlertSetting`                | The running alert setting is the given preset.                                                     |
| risky chip                    | `seesRiskyChip`                  | The monitor shows the risky chip (a setting without sound runs, not dismissed).                    |
| no risky chip                 | `seesNoRiskyChip`                | The monitor shows no risky chip.                                                                   |
| pause runs                    | `seesPauseFor`                   | A pause of noise alerts runs, with this much time left.                                            |
| pause undo                    | `seesUndoFor`                    | The pause offers Undo for this much longer.                                                        |
| no pause                      | `seesNoPause`                    | No pause of noise alerts runs.                                                                     |
| app opened                    | `seesAppOpened`                  | The app was opened by a tile tap (monitor with the pause banner, or Home).                         |
| sealed write tries            | `hasTriedTheSealedWrite`         | The device tried the failing sealed write this often, all within a time span.                      |
| soft chain tones              | `hasHeardSoftTonesAt`            | The soft tones since the last start or Keep trying came at exactly the given offsets.              |
| urgent chain tones            | `hasHeardUrgentTonesAt`          | The urgent tones since the last start or Keep trying came at exactly the given offsets.            |
| chain tones heard             | `chainTonesHeard`                | How many chain tones the device played so far (soft and urgent together).                          |
| urgent vibration only         | `hasVibratedWithUrgentTonesOnly` | Urgent tones came with a short vibration, soft tones with none.                                    |
| heard nothing                 | `hasHeardNothing`                | The device sounded no chain tone and no connection tone (the baby device never does).              |
| connected chime               | `hasHeardTheConnectedChime`      | The positive connection tone played this often since the last start.                               |
| prompt raised                 | `hasRaisedThePrompt`             | The 5-minute prompt was raised as a heads-up this often since the last start.                      |
| prompt card                   | `seesPrompt`                     | The monitor screen shows the prompt card with Keep trying and Stop monitoring.                     |
| no prompt card                | `seesNoPrompt`                   | The monitor screen shows no prompt card.                                                           |
| not-connected notification    | `seesNotConnectedNotification`   | The persistent not-monitoring notification is up.                                                  |
| no not-connected notification | `seesNoNotConnectedNotification` | The persistent not-monitoring notification is not up.                                              |
| cause hint                    | `seesCause`                      | The troubleshooter opens with the given cause.                                                     |
| outage since start            | `seesOutageSinceStart`           | The outage clock still counts from the last start; Keep trying does not reset it.                  |
| Term                          | DSL                              | Meaning                                                                                            |
| ----------------------------- | -------------------------------- | -------------------------------------------------------------------------------------------------- |
| start volume                  | `seesStartVolume`                | The test alert sheet names this start volume (quiet, normal, loud, very loud, not working, fixed). |
| no start volume               | `seesNoStartVolume`              | The test alert sheet shows no start volume.                                                        |
| start step                    | `seesStartStep`                  | The audio of the alert starts at this volume step (0 is the minimum).                              |
