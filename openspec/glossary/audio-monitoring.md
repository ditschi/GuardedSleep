# Acceptance glossary: audio-monitoring

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term       | DSL                                    | Meaning                                                                                                                           |
| ---------- | -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| listen     | `listens`                              | The parent turns listening on.                                                                                                    |
| +1 min     | `extendsListen`                        | The parent adds a minute to the running Listen.                                                                                   |
| stop       | `stopsListening`                       | The parent ends the Listen with "Stop".                                                                                           |
| talk       | `talks`                                | The parent presses push-to-talk. Not supported by the JVM driver yet.                                                             |
| hold       | `choosesHold`                          | The user picks a hold time in Settings.                                                                                           |
| audio tail | `choosesTail`                          | The baby user picks an audio tail in Settings.                                                                                    |
| own gate   | `changesItsOwnGate`                    | The parent sets its own link's threshold and hold on the baby (`parent-adjusts-sensitivity`).                                     |
| window     | `choosesWindow`, `changesItsOwnWindow` | The baby picks a window in Advanced settings; the parent sets its own link's window on the baby (`alarm-on-intermittent-crying`). |
| slider     | `movesTheThresholdSlider`              | The baby user touches the threshold slider.                                                                                       |
| reset      | `resetsAllParents`                     | The baby user taps "Reset all parents".                                                                                           |
| undo       | `undoesTheSensitivityChange`           | The parent taps "Undo" after its change was applied.                                                                              |

## Observations

| Term                 | DSL                                                                                                   | Meaning                                                                                                                   |
| -------------------- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| room activity        | `seesRoomActivity`                                                                                    | The parent shows that the baby room is active ("Activity in the room since ...").                                         |
| no room activity     | `seesNoRoomActivity`                                                                                  | The device shows no room activity (the baby never does).                                                                  |
| talk state           | `seesTalk`                                                                                            | The parent's talk button is in the given state.                                                                           |
| hold choices         | `seesHoldChoices`                                                                                     | Settings offers the given hold times with one selected.                                                                   |
| exact hold           | `seesTheExactHold`                                                                                    | The baby keeps the exact stored hold although no choice equals it.                                                        |
| tail choices         | `seesTailChoices`, `seesNoTailSetting`                                                                | The baby offers the given tails with one selected; the parent shows none.                                                 |
| window choices       | `seesWindowChoices`, `seesNoWindowSetting`, `seesSensitivityWindow`                                   | The baby offers the given windows with one selected; the parent shows the window of its link's status, or none.           |
| more alerts hint     | `seesMoreAlertsHint`                                                                                  | The hold setting shows (or hides) the hint "more alerts".                                                                 |
| gate line            | `seesGateLine`, `seesNoGateLines`                                                                     | The baby shows (or hides) the line "Changed from the parent device" per parent.                                           |
| gate values          | `seesGateValues`                                                                                      | The baby holds this parent's own threshold and hold.                                                                      |
| own setting chip     | `seesOwnSettingChip`, `seesNoOwnSettingChip`                                                          | The baby shows (or hides) the "Own setting" chip, with the risky chip on request.                                         |
| default slider       | `seesTheSliderAsTheDefault`, `seesTheSliderAt`                                                        | The baby slider is labelled as the default; it stands at a value.                                                         |
| sensitivity button   | `seesTheSensitivityButton`, `seesNoSensitivityButton`, `seesTheSensitivityButtonDisabledForReconnect` | The parent monitor offers the "Sensitivity" button, none while disconnected, or a disabled one with the reconnect reason. |
| sensitivity warning  | `seesWarningForChoice`, `seesSensitivityWarning`                                                      | The warning chip for a chosen value, and the persistent chip of this link's status.                                       |
| sensitivity request  | `seesSensitivityRequest`, `seesSensitivityValues`                                                     | The parent shows its request as pending, applied or failed, and the values of its link's status.                          |
| sensitivity relation | `seesSensitivityRelation`, `seesTheOwnSettingStatement`                                               | The other parent's relation line (none with one parent) and the own-setting statement.                                    |
| sensitivity undo     | `seesSensitivityUndo`                                                                                 | "Undo" is offered, or gone.                                                                                               |

## Terms

Words the scenarios of the audio tail use. They have no DSL verb of their own.

| Term         | Meaning                                                                                                                                                                                              |
| ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| loud sample  | A level sample at or above the noise threshold. Each one behind a loud gate or inside a running tail restarts the audio tail.                                                                        |
| audio tail   | The time the microphone path stays open after the last loud sample of a noise event that passed the hold. Never shorter than the gate's release (2 s).                                               |
| tail cap     | The backstop of 3 minutes: a tail ends at the latest that long after the gate turned quiet, whatever the setting. A loud gate is never cut.                                                          |
| window       | The time over which the gate adds up loud time (default 20 s, at least the hold, at most 60 s). The user sees it as "within how many seconds"; Advanced settings and the parent's "More" row set it. |
| loud time    | The sum of the loud samples inside the window. The gate turns loud when it reaches the hold; pauses inside the window do not reset it.                                                               |
| event window | The 120 s after a noise alert in which the parent treats a further alert as part of the same event (`NOISE_EVENT_QUIET_MS`).                                                                         |
| re-report    | A noise alert inside a running event that carries the marker; the parent shows one short vibration, or a cue on the web, instead of a full alarm.                                                    |
| full alarm   | The normal noise alarm: sound, vibration and the alert chain. An old parent device that does not know the marker shows every re-report as one.                                                       |
