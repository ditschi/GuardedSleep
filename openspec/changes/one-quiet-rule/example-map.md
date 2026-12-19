# Example map

Source: `docs/reviews/2026-12-19-ux-and-logic-review/README.md` §5 and §8. Owner decisions of 2026-12-19 (§8, 1 to 3) are recorded as answered questions; the examples stay `proposed` until the owner agreed to each with its values.

## Rule: Quiet silences noise alerts on this parent device until a shown time

### Examples

- proposed: A noise alert runs at 03:02. The parent taps Quiet. Sound and vibration stop, the status line reads "Quiet until 03:12".
- proposed: Quiet runs until 03:12. The parent taps "+10 min" twice: the line reads 03:22, then 03:32. A third tap changes nothing, because 30 min from the first tap is the limit.
- proposed: Quiet runs until 03:12. At 03:05 the parent taps the Quiet chip: Quiet ends at once, the line reads "Watching.", nothing vibrates.

### Questions

- [ ] Length 10 min, one step "+10 min", limit 30 min from the first tap; the 5 and 30 min chips go?
- [ ] Tapping Quiet while no alert runs starts the same 10 min?

### Seam

Core unit tests and a simulation scenario (`gs-scenario`). Does not catch: the wording of the status line (Compose and Vitest tests).

## Rule: Quiet ends in two ways only: at the shown time, or when the child is loud for 60 s within 120 s

### Examples

- proposed: Quiet until 03:12, the room is quiet at 03:12. The status line changes to "Watching. Gentle until 03:22". No vibration, no sound.
- proposed: Quiet until 03:12. From 03:05:00 the child is loud for 60 s in total by 03:06:10. Quiet ends then: the device vibrates and shows "Loud for 1 min. Quiet ended". If the child is still loud 20 s later, the room audio starts at 30 %.
- proposed: Quiet until 03:12. The child is loud for 40 s and then quiet for 3 min. Nothing happens; Quiet runs on (today a pause would end after 2 min of quiet).
- proposed (failure): Quiet until 03:12. At 03:06 the connection becomes weak for 30 s. Quiet runs on; the connection alarm follows its own rules and sounds (today the pause ends after 20 s of weak connection).

### Questions

- [ ] At the shown time with a quiet room: no vibration, only the line changes? (PR #377 of stage 1 vibrates once here; with "yes" it is reduced to the line.)
- [ ] The "2 min quiet" end, the weak-connection end and Undo are removed without a replacement?

### Seam

Core unit tests and simulation scenarios, with mutation testing on the changed core. Does not catch: whether the vibration is felt on a device (emulator gate, hardware rounds).

## Rule: For 10 min after every Quiet and every "With the child", an alert starts with screen and vibration, and sound follows after 20 s loud within 60 s

### Examples

- proposed: Quiet ended at 03:12. At 03:15 the child is loud: alert screen and vibration at once, no tone. After 20 s loud within 60 s the room audio starts at 30 % and rises as usual.
- proposed: Quiet ended at 03:12. At 03:23 the child is loud: the normal alert with tone and audio from the start.
- proposed (failure): In the gentle time the child is loud for 10 s and then quiet. The device vibrated, no sound played, the event ends by the usual rule.

### Questions

- [x] One fixed rule, not switchable, no length setting. Owner, 2026-12-19 (§8, 3).
- [ ] Values 10 min and "20 s loud within 60 s" (today's values) stay?

### Seam

Core unit tests and a simulation scenario.

## Rule: Listen is Quiet with the room audio on

### Examples

- proposed: The parent taps Listen at 21:00. The room audio plays, the status line reads "Listening until 21:10". Noise plays as room audio, no alarm tone, no vibration.
- proposed: At 21:10 nobody extended: the audio stops, the device vibrates once and shows "Listening ended. Alerts are on again".
- proposed (failure): While listening the media connection fails for 30 s. The connection alarm follows its own rules; Listen does not hide it.

### Questions

- [ ] Listen runs 10 min with "+10 min" up to 30 min, like Quiet (today: up to 60 min)? Or a longer time for Listen alone?
- [ ] While listening, 60 s loud within 120 s does not end Listen (the parent hears the child)?
- [ ] The end of Listen vibrates once (the parent may have put the device down with the audio on)?

### Seam

Core unit tests; Kotlin acceptance DSL for the audio route.

## Rule: Quiet tapped during an alert quiets the other parent device for 3 min

### Examples

- proposed: Two parent devices alert at 03:02. Anna taps Quiet. Ben's device goes silent and shows "Anna is on it. Back at 03:05". At 03:05 the child is still loud: Ben's device alerts again from the first step.
- proposed: Same start; at 03:05 the room is quiet: Ben's device shows "Watching.", no vibration.
- proposed: Anna taps Quiet at 22:00 while no alert runs. Ben's device shows nothing and alerts normally.
- proposed (failure): Ben's device is not connected at 03:02. It gets no notice and alerts by its own rules once it is connected.

### Questions

- [ ] 3 min (today's claim: 180 s), and the separate "I'm going to the child" button goes?
- [ ] Ben's device keeps the alert screen with the line, without sound and vibration?

### Seam

Core unit tests with two parent links (`BabyHub`); Kotlin acceptance DSL with two parent devices.

## Rule: "With the child" silences noise alerts with no breakthrough until a shown time, then asks, and alerts again without an answer

### Examples

- proposed: At 19:45 the parent taps "With the child". The line reads "With the child until 20:15". The child cries for 5 min: no sound, no vibration; the screen shows the alert.
- proposed: At 20:00 the parent taps "I've left": the state ends, the gentle start runs until 20:10.
- proposed: At 20:15 the device vibrates and asks "Still with the child?" with "+15 min" and "I've left". Without an answer by 20:17 the state ends and alerts work again (gentle start until 20:27).
- proposed (failure): At 19:50 the connection is lost for 3 min. The device vibrates and shows the connection alarm; no tone plays.

### Questions

- [x] A second state, 30 min, no breakthrough, asks at the end. Owner, 2026-12-19 (§8, 1).
- [x] The connection alarm vibrates only in this state. Owner, 2026-12-19 (§8, 2).
- [ ] Time without an answer before alerts return: 2 min, with a second vibration after 1 min?
- [ ] "+15 min" has no upper limit, because every step needs a tap?
- [ ] During the state the alert screen still shows on noise (no sound, no vibration), or nothing but the status line?

### Seam

Core unit tests and a simulation scenario; link-supervision core tests for the connection alarm; emulator gate for the lock-screen "I've left".

## Rule: A running talk is Quiet while it runs and for 60 s after; a refused talk changes nothing

### Examples

- proposed: During an alert the parent holds Talk for 12 s. Tone and vibration stop while talking and for 60 s after; then one short vibration, and if the child is still loud the alert starts from the first step.
- proposed (failure): The baby device refuses the talk (budget used up). The alert goes on unchanged: tone, vibration and audio as before.

### Questions

- [ ] 60 s after the talk and one short vibration at its end (today's values) stay?

### Seam

Core unit tests (`talk_back`), simulation scenario.
