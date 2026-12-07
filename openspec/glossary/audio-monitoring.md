# Acceptance glossary: audio-monitoring

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term   | DSL       | Meaning                                                               |
| ------ | --------- | --------------------------------------------------------------------- |
| listen | `listens` | The parent turns listening on.                                        |
| talk   | `talks`   | The parent presses push-to-talk. Not supported by the JVM driver yet. |

## Observations

| Term             | DSL                  | Meaning                                                                           |
| ---------------- | -------------------- | --------------------------------------------------------------------------------- |
| room activity    | `seesRoomActivity`   | The parent shows that the baby room is active ("Activity in the room since ..."). |
| no room activity | `seesNoRoomActivity` | The device shows no room activity (the baby never does).                          |
| talk state       | `seesTalk`           | The parent's talk button is in the given state.                                   |
