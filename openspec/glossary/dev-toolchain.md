# Acceptance glossary: dev-toolchain

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term        | DSL        | Meaning                                                                                   |
| ----------- | ---------- | ----------------------------------------------------------------------------------------- |
| start       | `starts`   | The device starts monitoring.                                                             |
| stop        | `stops`    | The device stops monitoring on purpose.                                                   |
| kill        | `isKilled` | The device's process is killed without a clean stop. Not supported by the JVM driver yet. |
| restart     | `restarts` | The app starts again over its saved files.                                                |
| time passes | `passes`   | Time moves on for both devices.                                                           |
| end of test | `close`    | The devices stop monitoring and the harness is released.                                  |
