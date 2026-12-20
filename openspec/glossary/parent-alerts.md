# Acceptance glossary: parent-alerts

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term          | DSL                          | Meaning                                                                                     |
| ------------- | ---------------------------- | ------------------------------------------------------------------------------------------- |
| pause         | `pauses`                     | The parent pauses noise alerts for a duration.                                              |
| noise level   | `hearsNoise`                 | The baby's microphone hears noise at a given level.                                         |
| noise stops   | `noiseStops`                 | The baby's microphone hears the quiet room again.                                           |
| short sounds  | `hearsShortSounds`           | The baby hears short repeated sounds for a duration, each far below any noise hold time.    |
| tile tap      | `tapsQuickSettingsTile`      | The parent taps the Quick Settings tile (a screen reader may be active).                    |
| lock screen   | `locksScreen`                | The device is locked; a tile tap waits for the unlock.                                      |
| unlock        | `unlocks`                    | The device is unlocked; what waited for it runs.                                            |
| default alert | `choosesDefaultAlertSetting` | The parent stores a preset as the default alert setting for every start.                    |
| switch alert  | `switchesAlertSetting`       | The parent switches the running session to a preset; it is not stored.                      |
| dismiss chip  | `dismissesRiskyChip`         | The parent taps dismiss on the risky chip; it hides for the running session only.           |
| ambient level | `measuresAmbientLevel`       | The parent device answers a measurement of its surroundings with this level (0.0 to 1.0).   |
| adapt setting | `adaptsStartVolume`          | The setting "start the alert to fit the room" is switched on (default) or off.              |
| test alert    | `runsTestAlert`              | The parent runs the test alert from its own sheet.                                          |
| close sheet   | `closesTestSheet`            | The test alert sheet is closed; the start volume it showed is gone.                         |
| wearables     | `alertsOnWearables`          | The setting "Also alert on my watch and wearables" is switched on (default) or off.         |
| lose watch    | `losesWatchBridge`           | The notification bridge to the paired watch becomes unavailable.                            |
| Quiet         | `startsQuiet`                | The parent taps Quiet: noise alerts on this device are silent for 10 minutes.               |
| extend Quiet  | `extendsQuiet`               | The parent taps "+10 min": the end moves 10 minutes later, at most 30 minutes from now.     |
| end Quiet     | `endsQuiet`                  | The parent taps the Quiet chip: Quiet ends at once, with no gentle start.                   |
| go to child   | `goesToTheChild`             | The parent taps "I'm going to the child": the state "With the child" starts.                |
| stay          | `staysWithTheChild`          | The parent holds "I'm staying with the child" for 1 second: the staying state starts.       |
| still there   | `confirmsStillWithTheChild`  | The parent taps "Yes, still with the child" at a question.                                  |
| leave child   | `leavesTheChild`             | The parent taps "No longer with the child": the child state ends on both parent devices.    |
| alerts on     | `turnsAlertsOn`              | The other parent taps "Alerts on": this device alone leaves the silence of a staying state. |

## Observations

| Term                     | DSL                             | Meaning                                                                                            |
| ------------------------ | ------------------------------- | -------------------------------------------------------------------------------------------------- |
| noise alert              | `seesNoiseAlert`                | The parent shows a noise alert.                                                                    |
| no noise alert           | `hasNoNoiseAlert`               | The parent raised no noise alert: no notification, sound or vibration.                             |
| full noise alerts        | `hasRaisedFullNoiseAlerts`      | The parent raised this many full alerts (full-screen, audio, repeating vibration).                 |
| alert started once       | `hasStartedItsAlertOnce`        | The parent started one display alert, one vibration and the warning tone for noise.                |
| no alert channel         | `hasStartedNoAlertChannel`      | The parent started no display alert, vibration or warning tone.                                    |
| silence request          | `requestsSilence`               | The parent asks the baby phone to silence itself (the "Silence baby phone" action).                |
| silence request state    | `seesSilenceRequest`            | The parent shows the request as idle, pending, applied or failed.                                  |
| no access                | `lacksDoNotDisturbAccess`       | The baby phone has no Do Not Disturb access, so quiet mode cannot turn on.                         |
| quiet rule lost          | `losesQuietRule`                | The system removed the baby phone's quiet-mode rule behind the app's back.                         |
| quiet mode by the parent | `seesQuietModeTurnedOnByParent` | The baby screen says the parent device turned quiet mode on.                                       |
| quiet mode by the baby   | `seesQuietModeTurnedOnByItself` | The baby screen says quiet mode is on and names no parent.                                         |
| alert setting            | `hasAlertSetting`               | The running alert setting is the given preset.                                                     |
| wearables setting        | `hasAlertWearables`             | The setting "Also alert on my watch and wearables" is on or off.                                   |
| risk view                | `picksAndSeesRisk`              | The parent picks a preset and sees whether the one-time warning shows and whether the chip shows.  |
| risky chip               | `seesRiskyChip`                 | The monitor shows the risky chip (a setting without sound runs, not dismissed).                    |
| no risky chip            | `seesNoRiskyChip`               | The monitor shows no risky chip.                                                                   |
| pause runs               | `seesPauseFor`                  | A pause of noise alerts runs, with this much time left.                                            |
| pause undo               | `seesUndoFor`                   | The pause offers Undo for this much longer.                                                        |
| no pause                 | `seesNoPause`                   | No pause of noise alerts runs.                                                                     |
| app opened               | `seesAppOpened`                 | The app was opened by a tile tap (monitor with the pause banner, or Home).                         |
| start volume             | `seesStartVolume`               | The test alert sheet names this start volume (quiet, normal, loud, very loud, not working, fixed). |
| no start volume          | `seesNoStartVolume`             | The test alert sheet shows no start volume.                                                        |
| start step               | `seesStartStep`                 | The audio of the alert starts at this volume step (0 is the minimum).                              |
| Quiet runs               | `seesQuietUntil`                | Quiet runs on this device and ends at this time unless a breakthrough comes first.                 |
| no Quiet                 | `seesNoQuiet`                   | No Quiet runs on this device.                                                                      |
| breakthrough             | `seesBreakthrough`              | Quiet ended early because the child was loud for 60 s within 120 s; the full alert runs.           |
| no Undo                  | `seesNoUndo`                    | Quiet offers no Undo, whatever started it (tile, notification, button, screen reader).            |
| gentle start             | `seesGentleStartUntil`          | Until this time an alert starts with screen and vibration; sound follows after 20 s loud in 60 s.  |
| with the child           | `seesWithTheChildUntil`         | This device holds the state "With the child"; the next question comes at this time.                |
| staying                  | `seesStayingWithTheChild`       | This device holds the state "Staying with the child".                                              |
| other with the child     | `seesOtherParentWithTheChild`   | The other parent device holds a child state (going or staying); this device is silent for noise.   |
| no child state           | `seesNoChildState`              | No child state silences this device.                                                               |
| child state question     | `seesStillWithTheChildQuestion` | The holder's device asks "Still with the child?" (a timed question or the loud-child rule).        |
| not reached              | `seesOtherParentNotReached`     | The holder is told that the other parent device was not reached and keeps alerting.                |
