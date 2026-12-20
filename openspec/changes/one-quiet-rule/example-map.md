# Example map

Source: `docs/reviews/2026-12-19-ux-and-logic-review/README.md` §5 and §8, and several question rounds with the owner on 2026-12-19 (the persona and KISS discussions are summarised in `design.md`). Every example is `confirmed`: the owner agreed to it with its values.

Names in the examples: Anna and Ben are two parents with one parent device each. The other device shows the parent-supplied device name of the holder (owner, 2026-12-20), so the strings with a name are the main copy; when a device sent no name the fallback is "The other parent" (see the rule on names). Copy is given in English; the German wording the owner chose is in brackets where he chose it.

## Terms

The acceptance glossary (`openspec/glossary/parent-alerts.md`) gets these rows together with their DSL verbs in the slice that builds each one.

| Term                    | Meaning                                                                                                                                        |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Quiet                   | Noise alerts are silent on this parent device until a shown time. Replaces "pause".                                                            |
| breakthrough            | The child was loud for 60 s within 120 s during Quiet; Quiet ends and the full alert starts.                                                   |
| gentle start            | For 10 min after Quiet ended at its time, an alert starts with screen and vibration; sound follows after 20 s loud within 60 s.                |
| Listen                  | The parent plays the room audio for a short check, 60 s unless extended.                                                                       |
| With the child          | The parent is in the child's room for a while: this device and the other parent device are silent for noise; the device asks at intervals.     |
| Staying with the child  | The parent sleeps in the child's room: both parent devices are silent for noise, the device stays connected and does not ask until 8 h passed. |
| the other parent device | The second connected parent device of the same baby device.                                                                                    |

## Rule: Quiet silences noise alerts on this parent device until a shown time

### Examples

- confirmed: A noise alert runs at 03:02. Anna taps Quiet. Sound and vibration stop, the status line reads "Quiet until 03:12", with the line "Only this device is quiet. Rings again when the child cries for 1 min."
- confirmed: No alert runs at 22:00. Anna taps Quiet: the same 10 min start, the line reads "Quiet until 22:10".
- confirmed: Quiet runs until 03:12, it is 03:04. Anna taps "+10 min" three times: 03:22, 03:32, then 03:34, because at most 30 min may remain. At 03:20 a further tap gives 03:44 (corrected 2026-12-20: 03:34 plus 10 min, and 24 min remain; the earlier "03:30" was an arithmetic slip).
- confirmed: Quiet runs until 03:12. At 03:05 Anna taps the Quiet chip: Quiet ends at once, the line reads "Watching.", nothing vibrates.
- confirmed: Quiet runs until 03:12. At 03:05 Anna taps "I'm going to the child": her Quiet ends, the line reads "With the child until 03:20". Anna taps "No longer with the child" at 03:10: the line reads "Watching." and Quiet does not come back. Owner, 2026-12-20.

### Questions

- [x] Quiet without a running alert starts the same 10 min. Owner, 2026-12-19: yes.
- [x] Extension: "+10 min" per tap, at most 30 min remaining, no limit on the number of taps. Owner, 2026-12-19 (a limit of three taps was rejected).
- [x] The 5 and 30 min chips go. Owner, 2026-12-19.
- [x] A tap on the Quiet chip ends Quiet early, without vibration and without a gentle start. Owner, 2026-12-19.
- [x] Starting a child state ends this device's own Quiet; it does not come back when the state ends. Owner, 2026-12-20.

### Seam

Core unit tests and a simulation scenario (`gs-scenario`). Does not catch: the wording of the status line (Compose and Vitest tests).

## Rule: Quiet ends in two ways only: at the shown time, or by a breakthrough

### Examples

- confirmed: Quiet until 03:12, the room is quiet at 03:12. The status line changes to "Watching. Gentle until 03:22". No vibration, no sound.
- confirmed: Quiet until 03:12. From 03:05:00 the child is loud for 60 s in total by 03:06:10. Quiet ends then and the full alert starts at once (tone, vibration, room audio by the usual steps), with the line "Loud for 1 min. Quiet ended". No gentle start follows a breakthrough.
- confirmed: Quiet until 03:12. The child is loud for 40 s and then quiet for 3 min. Nothing happens; Quiet runs on (today a pause ends after 2 min of quiet).
- confirmed (failure): Quiet until 03:12. At 03:06 the connection becomes weak for 30 s. Quiet runs on; the connection alarm follows its own rules and sounds (today the pause ends after 20 s of weak connection).

### Questions

- [x] At the shown time with a quiet room only the line changes, no vibration. Owner, 2026-12-19. (PR #377 of stage 1 vibrates once here; this change reduces it to the line.)
- [x] The "2 min quiet" end, the weak-connection end and Undo are removed without a replacement. Owner, 2026-12-19.
- [x] A breakthrough starts the full alert, not a gentle one. Owner, 2026-12-19.
- [x] The three examples "loud for 40 s and then quiet for 3 min", "weak connection for 30 s" and "short noise in the gentle time" are confirmed as written. Owner, 2026-12-20.
- [x] The breakthrough value stays today's "60 s loud within 120 s". Owner, 2026-12-19, after four role reviews (two for keeping, two for 40 or 45 s): no change without device nights; the value is one constant and a later small change. Accepted gaps: crying of 15 s with pauses of 40 s (at most 40 s loud in 120 s) and a single scream of 50 s do not break through and wait for the end of Quiet.

### Seam

Core unit tests and simulation scenarios, with mutation testing on the changed core. Does not catch: whether the vibration is felt on a device (emulator gate, hardware rounds).

## Rule: After Quiet ended at its time, alerts start gently for 10 min (owner, 2026-12-20: not after a child state)

### Examples

- confirmed: Quiet ended at 03:12 by its time. At 03:15 the child is loud: alert screen and vibration at once, no tone. After 20 s loud within 60 s the room audio starts at 30 % and rises as usual.
- confirmed: Quiet ended at 03:12. At 03:23 the child is loud: the normal alert with tone and audio from the start.
- confirmed (failure): In the gentle time the child is loud for 10 s and then quiet. The device vibrated, no sound played, the event ends by the usual rule.
- confirmed: A child state ended by "No longer with the child" at 03:10. At 03:12 the child is loud: the normal alert with tone, vibration and audio from the start, no gentle start. Owner, 2026-12-20.
- confirmed: Anna did not answer "Still with the child?" and the state ended at 03:19. At 03:21 the child is loud: the normal alert from the start, on Anna's and on Ben's device. Owner, 2026-12-20. (This replaces the gentle start named in the example "At 03:17 Anna does not answer" under "With the child".)

### Questions

- [x] One fixed rule, not switchable, no length setting. Owner, 2026-12-19 (§8, 3).
- [x] It follows the time end of Quiet only, never a breakthrough and never a child state, for any end reason (`ended`, `unanswered`, `lost`, `stopped`, `unconfirmed`, not reached). Owner, 2026-12-20; this replaces the answer of 2026-12-19 that also named the end of "With the child" and of "Staying with the child".
- [x] The values 10 min and "20 s loud within 60 s" (today's values) stay; the length setting (5, 10, 20, 30 min) goes. Owner, 2026-12-19, after the same role reviews. Accepted gap: crying with pauses of 45 s or more gets the vibration but not the sound during the gentle time.

### Seam

Core unit tests and a simulation scenario.

## Rule: Listen is a short check of 60 s that the parent can extend or stop

### Examples

- confirmed: Anna taps Listen at 21:00:00. The room audio plays, the line reads "Listening, 60 s", with the buttons "+1 min" and "Stop". At 21:01:00 the audio stops by itself, nothing vibrates.
- confirmed: While listening Anna taps "+1 min" four times: the audio runs until 21:05:00. There is no upper limit, because every minute needs a tap.
- confirmed: While listening the child becomes loud enough for an alert: the alert screen and the vibration start at once, the room audio goes on, and the 2 s alarm tone is skipped because the audio already plays. When Listen ends while the child is still loud, the alert goes on by its usual steps.
- confirmed: Anna taps Listen at 21:00:00 and the audio would stop at 21:01:00. At 21:00:40 (20 s left) she holds Talk and releases at 21:00:50: the Listen now ends at 21:01:50, 60 s after the release (later than 21:01:00).
- confirmed: Anna taps Listen at 21:00:00 and taps "+1 min" four times: the Listen would end at 21:05:00. At 21:01:00 she holds Talk and releases at 21:01:20: the Listen still ends at 21:05:00, because that is later than the release plus 60 s (21:02:20).
- confirmed: A noise alert runs at 03:02 and Anna listens from 03:03. The event ends at 03:05. No notification "Noise 03:02, no reaction" is posted, because Listen counts as a reaction. The alert did not stop at the start of the Listen.
- confirmed (failure): While listening the media connection fails for 30 s. The connection alarm follows its own rules; Listen does not hide it.

### Questions

- [x] 60 s, "+1 min" per tap without a limit, a Stop button. Owner, 2026-12-19 (10 min and "Listen is Quiet with audio" were rejected: Listen is for checking that the room is really quiet).
- [x] Listen silences nothing: noise during Listen alerts at once with screen and vibration. Owner, 2026-12-19.
- [x] Listen no longer acknowledges events for up to 60 min. Owner, 2026-12-19.
- [x] During Listen the alert tone is skipped and the alert goes on; Listen counts as a reaction. Owner, 2026-12-20.
- [x] A talk release while a Listen runs ends the Listen at the later of its current end and the release plus 60 s. Owner, 2026-12-20.

### Seam

Core unit tests; Kotlin acceptance DSL for the audio route. Does not catch: the audible gap between room audio and alert audio on a device (hardware rounds).

## Rule: Talk is silent while the button is held, and a Listen follows the release

### Examples

- confirmed: During an alert Anna holds Talk for 12 s. Tone and vibration are silent while she holds. At release a Listen of 60 s starts by itself, with "+1 min" and "Stop". The alert was still running, so it goes on after the release.
- confirmed: No alert runs. Anna holds Talk for 5 s and releases: a Listen of 60 s starts; she can hold Talk again at once (after the usual 500 ms hold).
- confirmed (failure): The baby device refuses the talk (budget used up). The alert goes on unchanged: tone, vibration and audio as before, no Listen starts.

### Questions

- [x] The separate "60 s after the talk" rule goes; the Listen that follows is the same Listen as above. Owner, 2026-12-19.
- [x] No cooldown between two talks. Owner, 2026-12-19 (as built since `talk-then-listen`).

### Seam

Core unit tests (`talk_back`), simulation scenario.

## Rule: Quiet is private to its device; two parents tapping Quiet need no special rule

### Examples

- confirmed: Both devices alert at 03:02. Anna taps Quiet. Ben's device alerts on unchanged and shows nothing about Anna.
- confirmed: Both tap Quiet at 03:02. Both devices read "Quiet until 03:12 · Only this device is quiet. Rings again when the child cries for 1 min." The child cries on: both devices break through at about 03:03 with the full alert.

### Questions

- [x] Quiet tells the other parent device nothing; the breakthrough is the net when both tapped it. Owner, 2026-12-19 (the 3 min notice of the first draft is dropped).

### Seam

Core unit tests with two parent links (`BabyHub`).

## Rule: "I'm going to the child" starts "With the child": both parent devices are silent for noise, and the device asks at intervals

### Examples

- confirmed: Both devices alert at 03:02. Anna taps "I'm going to the child" ("Ich gehe zum Kind"). Her device reads "With the child until 03:17". Ben's device goes silent and reads "Anna is with the child until 03:17". The child cries for 5 min: no sound and no vibration on either device, the alert screen does not light up, only the status line shows the noise.
- confirmed: No alert runs at 19:45. Anna taps "I'm going to the child": "With the child until 20:15"; Ben's device is silent for noise from 19:45.
- confirmed: At 03:17 Anna's device vibrates and asks "Still with the child?" ("Noch beim Kind?"). She taps "Yes, still with the child": the time moves to 03:32, and Ben's device shows 03:32. This repeats every 15 min without an upper limit.
- confirmed: At 03:17 Anna does not answer. Her device vibrates again at 03:18. At 03:19 the state ends on both devices and alerts work again, normally and without a gentle start (owner, 2026-12-20; before: a gentle start until 03:29).
- confirmed: At 03:10 Anna taps "No longer with the child" ("Nicht mehr beim Kind"): the state ends on both devices. Ben's device changes its line only, nothing vibrates.
- confirmed: Ben tapped Quiet at 03:00, it runs until 03:10. At 03:02 Anna taps "I'm going to the child". The child cries without a break until 03:05: Ben's device does not break through and stays silent. At 03:06 Anna taps "No longer with the child": Ben's Quiet still runs until 03:10, and from 03:06 the breakthrough counts again on his device.
- confirmed: Anna holds a visit since 03:02. At 03:03 Ben taps "I'm going to the child": his device is refused, Anna's state stays, and Ben's device shows "Anna is with the child until 03:17" (first holder wins). Owner, 2026-12-20.
- confirmed: Anna is "With the child" until 03:17. At 03:04 Ben taps "Alerts on": his device alerts normally again, Anna's device keeps her state and shows nothing new. Owner, 2026-12-20 ("Alerts on" is also offered for a visit).
- confirmed: Anna holds a visit and Ben's phone is locked. The notification about the state reads "The other parent is with the child" on the lock screen, without the name; the name shows after unlock. Owner, 2026-12-20 (private lock-screen visibility, as `parent-manager` does for its notice).
- confirmed (failure): Anna's message does not reach Ben's device at 03:02. Anna's device shows "Ben's device not reached, it keeps alerting". Without that failure no line about Ben appears.
- confirmed (failure): At 03:08 Anna's device loses the connection and is not back by 03:09 (more than 60 s), without an active ending. Ben's device vibrates, shows "Anna's phone is not connected. This phone is watching again." and alerts normally from then.

### Questions

- [x] One name: the button "I'm going to the child", the state "With the child"; it always silences the other parent device, also without a running alert. Owner, 2026-12-19.
- [x] The other parent device is silent for the whole state, including every "Yes, still with the child". Owner, 2026-12-19.
- [x] The question comes after 15 min when started from an alert, after 30 min without one, then every 15 min. Owner, 2026-12-19.
- [x] Without an answer: vibrate, again after 1 min, the state ends after 2 min. Owner, 2026-12-19.
- [x] The alert screen does not light up for noise during the state. Owner, 2026-12-19.
- [x] Wording "No longer with the child" ("Nicht mehr beim Kind"), not "I'm back". Owner, 2026-12-19.
- [x] The silenced device offers neither "I'm going to the child" nor staying; it shows the state and "Alerts on" for a visit and for a stay. A web parent shows the state and is silenced by it, and offers neither going nor staying. Owner, 2026-12-20.
- [x] First holder wins: a second start while a state is held is refused and the refused device shows the held state. Owner, 2026-12-20.
- [x] "With the child" and "Staying with the child" suspend the breakthrough on the other parent device, also when that parent tapped Quiet before; it counts again when the state ends while Quiet still runs. Owner, 2026-12-19.

### Seam

Core unit tests with two parent links (`BabyHub`) and a simulation scenario; Kotlin acceptance DSL with two parent devices. Does not catch: the lock-screen card (emulator gate).

## Rule: "I'm staying with the child" keeps both parent devices silent for noise while the staying device stays connected

### Examples

- confirmed: Anna is "With the child" at 03:10. On the state card, next to the extension, she holds "I'm staying with the child" ("Ich bleibe beim Kind"). Her device reads "Staying with the child. Ben's phone stays quiet." and asks nothing at 03:17. Ben's device reads "Anna is staying with the child. Noise alerts off." with the button "Alerts on"; nothing vibrates there.
- confirmed: At 23:30 no state runs and Ben snores. Anna opens More and holds "I'm staying with the child": the same state starts on both devices.
- confirmed: The question "Still with the child?" shows at 03:17. Anna holds its third answer "I'm staying with the child": the state starts, no further question follows.
- confirmed: At 06:40 Anna taps "No longer with the child". Both devices alert normally again; Ben's device changes its line only, nothing vibrates. Nobody restarts or rejoins.
- confirmed: At 04:00 Ben taps "Alerts on". His device alerts normally again; Anna's device keeps its state and shows nothing new.
- confirmed: Anna started staying at 23:30. At 07:30 (8 h) her device vibrates and asks "Still with the child?". Without an answer by 07:32 the state ends and both devices alert normally.
- confirmed: Anna is the only connected parent device. The button is there; after the hold the card adds "No other device is connected. Nobody else is alerted."
- confirmed: Anna uses a screen reader. She activates "I'm staying with the child" once at 03:10:00: the control is armed and says "Activate again within 5 s to stay". She activates it again at 03:10:04: the state starts. A second activation at 03:10:06 (6 s later) only arms it again. The same holds for switch access and the keyboard. Owner, 2026-12-20.
- confirmed (failure): At 04:10 Anna's battery dies. At 04:11 (more than 60 s without a connection) Ben's device vibrates, shows "Anna's phone is not connected. This phone is watching again." and alerts normally.
- confirmed (failure): Anna stops the monitoring on her device while she stays. The confirmation says "Ben's device alerts again"; after it Ben's device alerts normally for noise, without an alert at that moment.
- confirmed: The button reacts only after a hold of 1 s (a ring fills while holding); a short tap shows "Hold to stay with the child". "No longer with the child" and "Alerts on" react to a plain tap, because they only add alerting.

### Questions

- [x] A state, not an end of the monitoring: the staying device stays connected and silent until "No longer with the child". Owner, 2026-12-19.
- [x] Places: the state card next to the extension, a third answer at the question, and More on the monitor; not a third button next to Quiet. Owner, 2026-12-19.
- [x] The other parent's silence ends by "No longer with the child" (line only), a lost connection of more than 60 s (vibration and line), "Alerts on", the 8 h question or the loud-child rule below. Owner, 2026-12-19.
- [x] One question after 8 h, 2 min to answer. Owner, 2026-12-19.
- [x] Stopping the monitoring while staying lets the other parent device alert normally, and the confirmation says so. Owner, 2026-12-19.
- [x] With one parent device the button stays, with the hint. Owner, 2026-12-19.
- [x] The button must not be triggered by accident; a protection like the one of Talk. Owner, 2026-12-19.
- [x] The protection is a hold of 1 s in all three places (Talk needs 500 ms). Owner, 2026-12-19.
- [x] For a screen reader, switch access and the keyboard: a first activation arms, a second within 5 s confirms. Owner, 2026-12-20.

### Seam

Core unit tests with two parent links (`BabyHub`) and a simulation scenario; Kotlin acceptance DSL with two parent devices for the hold. Does not catch: a parent who leaves the room in the morning with the phone connected and forgets "No longer with the child"; the loud-child rule below and the 8 h question bound that case.

## Rule: While a parent stays with the child and the child is loud for long, the staying device asks, and without an answer the other parent is alerted after 5 min

### Examples

- confirmed: Anna stays with the child. A noise event starts at 05:00. At 05:02 her device vibrates and shows "Still with the child?" with the button "Yes, still with the child"; it vibrates again every 30 s. She taps the button at 05:03: the vibration stops, Ben's device stays silent.
- confirmed: Same start, Anna left at 04:50 and forgot the button. Nobody taps. At 05:05 the state ends on both devices: Ben's device starts the full alert, Anna's device alerts as well and reads "Not confirmed. Alerts are on again."
- confirmed: Anna tapped "Yes, still with the child" at 05:03 and the child cries on without a break. The tap covers until 05:18. From 05:18 the rule counts again: her device vibrates at 05:20, and without a tap Ben is alerted at 05:23.
- confirmed: Anna tapped at 05:03. The child is quiet from 05:06 to 05:09 (3 min): the tap no longer covers. The child is loud again from 05:12: her device vibrates at 05:14, and without a tap Ben is alerted at 05:17.
- confirmed: Anna tapped at 05:03 and taps each time she is asked. The child is loud for 40 min without a break: Ben's device stays silent the whole time and shows nothing new; no upper limit wakes him.
- confirmed: Anna stays with the child. Ben's own threshold is higher than the one on Anna's link: a noise event that starts on Anna's link at 05:00 starts on Ben's link at 05:01. The hub counts on Ben's link: Anna's device vibrates and asks at 05:03 (2 min after 05:01), not at 05:02, and Ben is alerted at 05:06 without a tap. Owner, 2026-12-20.
- confirmed: Anna is the only connected parent device and stays with the child. A noise event runs for 20 min: Anna's device is never asked and nobody is alerted. Owner, 2026-12-20.
- confirmed (failure): Anna left and forgot the button. The child is loud eight times in the night, each time for less than 2 min. No device vibrates and nobody is alerted (accepted gap: a child that settles alone wakes nobody).
- confirmed (failure): The noise event ends at 05:01:30. Nothing vibrates, nothing changes.

### Questions

- [x] The staying device vibrates repeatedly during long noise so the parent confirms, and the other parent is alerted after 5 min without a confirmation. Owner, 2026-12-19.
- [x] The vibration starts after 2 min of a noise event and repeats every 30 s. Owner, 2026-12-19.
- [x] Without a tap after 5 min the whole state ends on both devices (one ending, as at the unanswered question), with the full alert on both. Owner, 2026-12-19.
- [x] One tap covers 15 min from the tap; after that the 2 min and 5 min count again. Owner, 2026-12-19.
- [x] 3 min of quiet end the cover early, so the next crying asks again. Owner, 2026-12-19.
- [x] No upper limit that alerts the other parent despite confirmations. Owner, 2026-12-19.
- [x] The loud-child rule counts on the silenced parent's link, by that parent's own sensitivity, and does not exist with one parent device. Owner, 2026-12-20.
- [x] Noise events shorter than 2 min never ask; the gap for a forgotten button with short crying is accepted. Owner, 2026-12-19.

### Seam

Core unit tests with two parent links (`BabyHub`) and a simulation scenario with a long noise event. Does not catch: whether the vibration is noticed by a parent who comforts the child (hardware rounds).

## Rule: During "With the child" and "Staying with the child" the connection alarm vibrates and shows, without a tone

### Examples

- confirmed (failure): Anna is "With the child" at 19:50. The connection to the baby device is lost for 3 min. Her device vibrates and shows the connection alarm on the screen; no tone plays.
- confirmed (failure): Ben's device is silent because Anna stays with the child. The connection to the baby device is lost: Ben's device sounds the connection alarm as usual. Only noise alerts are silenced on the other parent device.

### Questions

- [x] The connection alarm only vibrates on the device that is with the child. Owner, 2026-12-19 (§8, 2).
- [x] On the other parent device the connection alarm is never silenced. Owner, 2026-12-19.

### Seam

Link-supervision core tests and a simulation scenario; emulator gate for the lock-screen display.

## Rule: The other parent's device name comes from the baby hub, never from the holder

### Examples

- confirmed: Anna's parent device named itself "Anna" in its proven hello. Anna starts a visit. The hub adds "Anna" to the state it relays: Ben's device reads "Anna is with the child until 03:17". Anna's own message carried no name. Owner, 2026-12-20.
- confirmed: Ben's device sent the name "Ben" in its hello. When the hub answers Anna's start, the answer carries "Ben": Anna's device can say "Ben's phone stays quiet." when she stays, "Ben's device not reached, it keeps alerting" and, when she stops monitoring while staying, "Ben's device alerts again". Owner, 2026-12-20.
- confirmed: Anna's device sent no name (empty). Ben's device reads "The other parent is with the child until 03:17" and, for a lost holder, "The other parent's phone is not connected. This phone is watching again." Owner, 2026-12-20 (wording of the fallback: simple, as the map's strings with "The other parent").
- confirmed: The stored name has 80 characters. The hub cuts it to 64 characters (the bound of `clean_device_name`) before it relays it. Owner, 2026-12-20.
- confirmed: A name of 64 characters, each of 4 bytes in UTF-8 (256 bytes), fits in a `child_state_other` message of at most 512 bytes. Owner, 2026-12-20.
- confirmed (failure): A modified parent device sends `child_state` with a field `name`. The hub rejects the message and changes no state; the other parent device never shows that name.
- confirmed: The other device keeps the name in memory only while the state runs, never writes it to a log, and never shows it on a lock screen.

### Questions

- [x] Names are shown (the earlier answer "no name anywhere" is dropped). Owner, 2026-12-20: the devices belong to one family, and the baby hub already holds the name from the proven hello.
- [x] A parent never sends a name in `child_state`; a name field from a parent is rejected by the strict parser. Owner, 2026-12-20.
- [x] A name is used only as text, cleaned like the parent-supplied name of `parent-manager`. Owner, 2026-12-20.

### Seam

Core and hub unit tests with two parent links (`BabyHub`); Kotlin and Vitest tests for the lines. Does not catch: what a lock screen shows (emulator gate).

## Rule: The hub keeps one lease and ends a child state when the holder is gone

### Examples

- confirmed (failure): Anna's refresh arrives every 20 s. At 03:30:00 her link is up and the last refresh was at 03:28:30; at 03:30:00 (90 s without a refresh) the hub ends the state and Ben's device alerts normally. At 89.9 s nothing happens yet. Owner, 2026-12-20.
- confirmed (failure): Anna's link is down from 03:08:00. At 03:08:59.9 the state still stands; at 03:09:00 (60 s) the hub ends it with `lost`. Owner, 2026-12-20.
- confirmed (failure): The baby device restarts at 03:20 while Anna holds a state. After the restart no state exists, every parent link open gets an explicit "none", and Anna's device sends the state again when its link is up. Owner, 2026-12-20.
- confirmed (failure): A visit started at 03:00 and Anna confirmed at 03:15. Her refreshes continue but she never confirms again. At 03:47 (32 min after the last confirmation) the hub ends the visit and Ben's device alerts normally. Owner, 2026-12-20.
- confirmed (failure): A stay started at 23:30 and Anna confirmed at 23:30. Refreshes continue. At 07:32 (8 h 2 min) the hub ends the stay. Owner, 2026-12-20.
- confirmed: Ben's link opens at 03:05 while Anna holds a state. The hub sends him the state at once and his device is silent for noise.
- confirmed (failure): Ben's app restarts at 03:06 while Anna holds a state. His device holds no state until the hub sends one on the link open.
- confirmed (failure): Ben's link is up and the last relayed refresh was 90 s ago: his device drops its silence and alerts normally.
- confirmed (failure): A parent sends `child_state` with the reason `lost`: the hub rejects it and changes no state.
- confirmed (failure): A parent sends a message of 513 bytes, or a second message within one second: the hub drops it and counts it. A message of 512 bytes, one per second, passes. Owner, 2026-12-20.
- confirmed: If Ben's device does not answer `child_state_seen` within 5 s of 03:02:00 (answer at 03:02:04.9 is in time, 03:02:05.0 is not), the hub sends an end to Ben's link and tells Anna's device "not reached". If it answers, no line about Ben appears.
- confirmed (failure): A captured old `noise_ack` arrives: the hub ignores it.

### Questions

- [x] The lease: refresh every 20 s, link down 60 s, no refresh for 90 s, hub ceilings 32 min for a visit and 8 h 2 min for a stay, both after the last confirmation. Owner, 2026-12-20.
- [x] Messages: at most 512 bytes (owner, 2026-12-20, after the name came back; 256 bytes no longer fits a name of 64 characters), at most 1 per second per link. Owner, 2026-12-20.
- [x] A message from the holder is accepted only on a pinned parent link, the other three types only from the hub. Owner, 2026-12-20.

### Seam

Hub and relay unit tests, negative vectors through every binding, and simulation scenarios. Does not catch: real link-death detection time on a phone (hardware rounds).

## Rule: The status line shows the first state that applies

### Examples

- confirmed: The connection alarm and an alert run: the line shows the connection alarm. Owner, 2026-12-20.
- confirmed: Quiet runs until 03:12 and Anna's Listen runs: the line reads "Quiet until 03:12" and Listen shows only its own buttons. When Quiet is over, the Listen line shows.
- confirmed: Ben's Quiet runs until 03:10 while Anna is with the child until 03:17: Ben's line reads "Anna is with the child until 03:17"; his Quiet still runs underneath.
- confirmed: The order is connection alarm, alert, child-state question, own child state, the other parent's state, Quiet, gentle start, Listen. Owner, 2026-12-20.
- confirmed: A web parent is silenced by Anna's state: its line reads "Anna is with the child until 03:17" with the button "Alerts on", and it shows no button "I'm going to the child" and no "I'm staying with the child". Owner, 2026-12-20.

### Questions

- [x] The order of the status line as above. Owner, 2026-12-20.

### Seam

Kotlin acceptance DSL and Vitest on `parent-model.ts`. Does not catch: how a screen reader reads the line.

## Left out, to the backlog as `IDEA`

- A "how careful" setting for the second parent's net (owner, 2026-12-19: not now).
- A line "Last loud 21:42, 8 s" on the monitor.
- A "child state from a web parent" (owner, 2026-12-20: the web parent only follows).
- Quiet, Listen and "I'm going to the child" from the lock screen.
