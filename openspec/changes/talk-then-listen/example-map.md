# Example map

Session with the owner on 2026-12-10 (chat). Rules 1 to 5 and the two pause rules were presented with their examples and confirmed in one answer. Persona interviews (first-time parent, safety-minded parent with a second parent device, grandparent babysitter) fed the proposals.

## Rule: A talk can start again at once after the previous one ended; only the budget limits chained talks.

### Examples

- confirmed: The parent releases the talk button at 00:05 by accident and holds it again at 00:06; after the 500 ms ring the request is sent and granted, the parent speaks again. No "wait" message, no denial.
- confirmed: Talks have paused noise detection for 90 s within the last 10 minutes; the next press is denied, the parent unit says when talk-back is available again and offers Listen; noise detection keeps running.
- confirmed (failure, derived from this rule and the unchanged budget): One or two parents press and release as often as they can for 10 minutes and the baby starts crying at minute 3; a noise alert reaches the parents no later than 92 s (budget 90 s plus the 2 s tail) after the cry started.
- confirmed: A press shorter than 500 ms still sends nothing and shows "Hold the button to talk".

### Questions

- [x] Does the per-link request rate (1 request per second) stay? Yes, it is a wire guard, not a wait the parent notices after the 500 ms hold.
- [x] Is a "+60 s" extend control wanted? No (owner, 2026-12-10); a longer listen uses Listen.

### Seam

Core: Rust unit tests on the talk arbitration plus a host simulation scenario for the chained-press failure.

## Rule: After a talk, a parent who was not listening listens for 60 s with a visible countdown and a Stop control.

### Examples

- confirmed: The parent holds from 0 s and releases at 5.0 s; the tile reads "Listening · 60 s" counting down with a Stop control; at 65.0 s it reads "Hold to talk".
- confirmed: 20 s into the listen the parent holds the talk button again; the countdown goes, the talk starts after the hold, and after the release the countdown starts again from 60 s.
- confirmed: The parent taps Stop 10 s into the listen; the audio stops at once and the tile reads "Hold to talk".
- confirmed: The parent listened on purpose before the talk; after the release no countdown shows and listening simply continues.
- confirmed: The parent locks the phone 30 s into the listen; listening goes on until 60 s.

### Questions

- [x] End the listen when the phone is locked? No (owner, 2026-12-10): monitoring keeps running underneath, so a locked listen is safe.

### Seam

Core: Rust unit tests on the after-talk listen (length, restart, keep an existing listen); Kotlin acceptance DSL for the tile and Stop.

## Rule: The end of the after-talk listen is felt, and a cry that is still going then raises the normal alert.

### Examples

- confirmed: The after-talk listen ends at 65.0 s with no noise event; the parent phone vibrates once briefly and the monitor is in its normal state.
- confirmed (failure): A noise event starts at 2 s, the parent holds the talk button from 3 s to 8 s (the alert stops while talking) and does not touch the phone again; the child is still crying at 68 s when the listen ends; that parent's normal alert chain starts at 68 s.
- confirmed: The child stops crying at 30 s and the event ends before the listen ends; no alert starts at the end.
- confirmed: The parent taps Stop during the listen while the event still runs; the normal alert chain starts at once, as at the end.

### Questions

- [x] Does the talk press still acknowledge the event? Yes, while the parent talks; only the after-talk listen no longer counts as acknowledgment.

### Seam

Core: Rust unit tests and a host simulation scenario (talk during a noise event, then silence on the parent).

## Rule: Talking and after-talk listening never silence another parent device or any connection alarm.

### Examples

- confirmed: Parent A talks and then listens; parent B, who does not listen, gets a noise alert for a cry that starts 5 s after A's release (after the 2 s tail).
- confirmed (failure): The link of parent A drops during A's after-talk listen; the connection status and alarm apply at once as without a listen.
- confirmed: A baby battery warning with sound is due during the after-talk listen; it plays as without a listen.

### Seam

Core: host simulation with two parent links.

## Rule: A pause closes the gentle-alert window.

### Examples

- confirmed: A pause ended through quiet at 03:40 and the window runs until 03:50; at 03:45 the parent taps Pause; the monitor shows only "Paused until 03:55, or after 2 min of quiet", never "Gentle alerts until 03:50".
- confirmed: That pause ends through quiet at 04:00; the window opens again until 04:10 and the monitor shows "Gentle alerts until 04:10".
- confirmed: That pause is ended with End at 03:47; no window is open and the next noise alert is a full alert.
- confirmed: The app restarts at 03:46 during that pause; no gentle window is restored.

### Seam

Core: Rust unit tests on pause and soft window; Kotlin acceptance DSL for the banner.

## Rule: A running soft alert can be paused like any noise alert.

### Examples

- confirmed: A soft alert runs (screen and vibration, no tone yet); the parent taps Pause on the alert screen; vibration stops, the tone never starts, and the pause runs for 10 minutes.
- confirmed: The same from the alert notification on a locked phone; the alert stops without unlocking.

### Seam

Kotlin acceptance DSL over the two-device harness (guard test for built behaviour; a red result is a bug to fix in this change).
