# Spike results (2026-12-08)

## What could be measured

Nothing on a watch. Pairing a Wear OS emulator with a phone emulator needs the Wear OS companion app from the Play Store on a Google Play system image, signed in to a Google account. An agent run cannot sign in to an account, and the owner has no watch, bed shaker or light alarm (2026-12-05). The spike therefore records the documented Android behaviour per hypothesis and keeps each one **unmeasured**. CI pins only our side of each post (alerting, local-only, category, importance, public version, listener delivery).

| #   | Hypothesis                                                      | Answer                                                                                                                                     | Effect on the slices                                                                       |
| --- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| H1  | A bridged notification from a silent channel vibrates the watch | Unmeasured. Wear OS documents that bridged notifications follow the watch's own vibration settings, not the phone channel's sound settings | No vibrating channel (D1 C dropped); the help text says the watch follows its own settings |
| H2  | Only-alert-once stops re-alerts; a post without it re-alerts    | Unmeasured. Documented for Android notifications; bridges mirror the update                                                                | D1 A: re-post the same id without only-alert-once at each step                             |
| H3  | The watch stays silent while the phone screen is on             | Unmeasured. Wear OS and most companion apps hold notifications back while the phone is in use                                              | Limit goes into the help text                                                              |
| H4  | Pause and Listen appear on the watch and run on the phone       | Unmeasured. Plain notification actions are bridged by Wear OS                                                                              | D3 plain actions, no `WearableExtender`                                                    |
| H5  | Local-only keeps the post off the watch, listeners still see it | Unmeasured on a watch. Local-only is documented as bridge-only; the listener delivery on the phone is pinned by a Robolectric test         | D2 as designed                                                                             |
| H6  | Android flash notifications flash at each re-alert              | Unmeasured; needs the owner's phone (owner device check)                                                                                   | One line in the help text                                                                  |

Spacing: the 3 s test-alert spacing and the 20 s spacing are both unmeasured; the help text says that a test alert only shows whether the watch reacts at all.

## Untested devices

Galaxy Watch, Garmin, Gadgetbridge-supported bands, Wear OS watches, bed shakers, light alarms, Bluetooth hearing aids. The help text names none of them as tested.

## Owner device checks (open)

- H6 on the owner's phone: turn on flash notifications, run a test alert and a real alert, count the flashes.
- Anyone with a watch: confirm H1–H4 with a real alert and report in an issue; the help text changes only from such a report.
