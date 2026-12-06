# Example map

<!-- Owner decision of 2026-12-06 on the chip mockup: "B with dismiss button to hide card for the current session; when monitoring is stopped and restarted we show it again". -->

## Rule: The risky chip uses the warning colours.

### Examples

- confirmed: "Vibrate only" active while monitoring → the chip "No sound: you may sleep through it" shows in the warning colours with "Switch to Sound and vibration" and a dismiss button.

### Seam

Compose test on the chip colours (`SafetyColors.warn`), Vitest on `data-level="warn"`; the chip's presence at the DSL seam.

## Rule: Dismissing hides the chip until the session ends or the active setting changes.

### Examples

- confirmed: "Vibrate only" active, the parent taps dismiss → the chip is gone and the setting stays "Vibrate only".
- confirmed: after a dismiss the parent stops monitoring and starts again with "Vibrate only" → the chip shows again.
- confirmed (failure): after a dismiss the app process is restarted by the system while monitoring continues → nothing about the dismiss is stored; the chip may show again, never an alert less.
- confirmed: after a dismiss the parent switches to "Sound and vibration" and back to "Vibrate only" in the same session → the chip shows again (owner, 2026-12-06: show it again at every switch back to a risky setting).

### Questions

### Seam

Kotlin DSL over `TestPhones` (dismiss input, stop and start), Vitest for the web store.
