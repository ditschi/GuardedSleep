# Acceptance glossary: lock-screen-status

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in `AcceptanceLockScreen.kt` in `apps/android/test-fixtures`.

## Actions

| Term          | DSL                        | Meaning                                                                                                           |
| ------------- | -------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| lock phone    | `locksThePhone`            | The system keyguard is up on the phone.                                                                           |
| monitor shown | `showsMonitorOverKeyguard` | The monitoring screen is shown over the keyguard (or is no longer).                                               |
| unlock        | `unlocks`                  | The phone is unlocked; what waited for the unlock runs (the verb is defined with `parent-alerts`, used here too). |
| cancel unlock | `cancelsTheUnlock`         | The system unlock request is cancelled: the phone stays locked and what waited does not run.                      |
