# Critical review: redesign-horizon-ui (2026-12-26, read-only)

Verdict: APPROVED WITH CONCERNS. No CRITICAL. The connected line and the level 1 tint can both be built as designed once I1-I4 are fixed in the deltas. Every IMPORTANT needs an answer in design.md (tasks 0.2).

Paths: delta = openspec/changes/redesign-horizon-ui/specs/, built = openspec/specs/.

## Connected line: verdict

Acceptable. Missing states stay safe because every non-connected state keeps a filled bar, so fill versus no fill is a second cue that does not depend on colour, on top of symbol and words. Nothing that is safety logic relies on the green fill; only spec text does (I1).

## IMPORTANT

### I1 Built text still says the bar is green, and night mode is ambiguous

Where: built connection-status "Weak connection" (two scenarios, "the bar stays green", about lines 106 and 112) and "Other parent status" ("its bar stays green", about line 404); delta ui-appearance "Night mode never hides safety signals".
Failure: after archive the specs contradict each other; a test or implementer restores the fill. The night rule still says night mode SHALL NOT apply to "the status bar in any state, including the green connected state", while the connected line now sits on the scheme surface: either the implementer keeps a Dusk (bright) strip at night, or the requirement is violated.
Fix: add MODIFIED entries for the two requirements ("stays connected"). In the night rule say: the connected line's surface and words follow the scheme (also night, at 7:1); only its symbol keeps the fixed green; all other states keep fixed safety fills. Add a test that connected differs from blue/grey/idle by fill as well as colour.

### I2 State words and strip are only defined for the good case

Where: delta ui-appearance "The monitor leads with the state words"; built audio-monitoring "Parent monitoring screen" and "Microphone health".
Failure: "All quiet" is now the largest text, readable from the bed. The delta defines it for a quiet connected night only. With `mic_silent`, a stopped or incomplete state, or at level 0/1, nothing says what the large text reads; an implementer who keys it on the level alone shows a huge "All quiet" over a dead microphone. The built Android strip draws flat zero bars when not connected, which in a full-width landscape looks like a silent room.
Fix: state in the requirement that the built "All quiet SHALL NOT be shown ..." rules apply to the headline, name the headline for mic silent, baby stopped, reconnecting and "room activity line shown", and require the no-data drawing whenever not connected or mic silent. Add failure scenarios "microphone silent" and "link down" for headline and strip.

### I3 Level 1 tint does not say what stays on the monitor

Where: delta connection-status "Level 1 tints the monitor"; built "Restored notice", "Feedback before the first connection", "Baby unit" banners in parent-alerts "Banner priority on the monitor", lock-screen-status "Locked parent monitor matches the unlocked one".
Failure: "the whole monitor takes a warning palette" with only Listen and Talk named. An implementer replaces the body with a level 1 panel: Quiet (and its running state/end), the With the child / "Still with the child?" card, microphone/readiness/battery banners, the 5-minute prompt card, "Wrong connection?", More and Stop disappear or move. Before the first connection there is no level 2, so this screen can last all night.
Fix: "The tint changes colours and adds the headline; every banner, card, prompt, Quiet, More and Stop stays, at its place; only Listen and Talk are disabled. Text on the warning surfaces keeps 4.5:1 (state words 7:1). The locked monitor shows the same, without names." Add one failure scenario: level 1 while Quiet runs and a banner or the child card shows.

### I4 Tint versus the critical-battery and red screens rests on hue alone and is untested

Where: same requirement; built parent-alerts "Full-screen alert template".
Failure: `#1C1008` against the battery-critical background `#1F1209` is 1.02:1 (identical to the eye); accent is the same orange. A parent who sees a dark amber screen from across the room cannot tell "low battery, child still monitored" (or the reverse) from "child cannot be heard". For red-green blind users dark brown and dark red are also close. D5 says headline and symbol must tell them apart, but no scenario asserts it.
Fix: require that level 1 never uses the full-screen template (no slab, no acknowledge button, status bar and dock remain) and that its headline and symbol (broken link/triangle) differ from the battery screen; add a snapshot pair level 1 / battery critical and one scenario. Changing the built variant is not needed.

### I5 The new dock ignores Stop, More and the built 200 % rules

Where: delta ui-appearance "Listen, Talk and Quiet keep their place"; built device-setup "Stopping monitoring on the parent" (exactly one Stop visible without scrolling or sheet), ui-appearance "Large text layout" (status bar and Listen pinned; no button wraps or cuts its label), audio-monitoring "Listen" ("+1 min", "Stop").
Failure: today the dock is talk/listen status, Listen, Talk/Quiet/More tiles, Stop. "Quiet full width below both" names neither Stop nor More (With the child). At 200 % on a short phone, pinning three controls plus Stop leaves no room for the body and pushes banners and state words off screen, or Stop goes into the scroll or is dropped. The "Listening, 60 s +1 min Stop" line above Listen changes the height; a second "Stop" label next to it invites the wrong tap.
Fix: state the full dock order including More and Stop; say what is pinned at 200 % / below 600 dp (keep the built rule unless deliberately MODIFIED); the listen/talk status line grows upwards so the three bounds do not move; add a scenario asserting Stop visible without scrolling and bounds unchanged while Listen runs.

### I6 "Start listening" means the opposite role to a parent

Where: delta device-setup "Start button on the baby role card"; design D9.
Failure: on a two-role phone at 3 AM the parent looks for "listen to my child" (the parent monitor's action is literally "Listen") and taps the only filled button, "Start listening". The phone becomes the baby device; the parent believes monitoring runs while the real baby device is not heard.
Fix: copy that names the role ("Start as baby device"), in all locales as a critical-tagged key if that is the rule for role starts; scenario asserting the wording on a two-role device. Also state that the button passes the same gate as the row tap, including the warning for missing background operation / Do Not Disturb before the start (built device-setup "Baby unit permission gate before connecting"; "exactly as a tap on the row" covers it only if tested).

## MINOR

- M1 delta connection-status, tint "Never connected": the built not-connected chain plays soft tones during level 1; say "adds no sound beyond the not-connected chain" so no one mutes it. Headline "No connection" also equals the level 2 wording and sits beside "Not connected yet" / "Still trying"; use one level 1 headline that says it is still trying (design Risks claims this, the scenario does not).
- M2 delta ui-appearance "Sound above the alarm line": "alert palette colour" is ambiguous (alert red on a calm screen, or wine #7A1E30, nearly invisible on #0D0B16). Name the token, require 3:1 against the background. D3 says floor fill under the line, the spec says outline: align. The label "Alarm" promises a sound that Quiet, vibrate-only or With the child will not make; consider the built "alert" wording.
- M3 delta ui-appearance "No level data": "says that no sound comes in" is wrong for a lost link (the parent does not know that); use separate words for link down and mic silent.
- M4 delta web-client "Two-column monitor": place banners, child card, More and Stop, and the level 1 headline; note that Android goes two-column at 600 dp / landscape, so "Same monitor in the browser" needs a sentence on the different breakpoint.
- M5 delta device-setup scenario "Allow all" now asserts there is no such button; rename it (REMOVE plus ADD) so the title does not mislead.

## Fine

- Level 1 vs bar per level: blue, orange, red order unchanged; level 2 full screen and acknowledged state untouched.
- Night mode and the tint: fixed palette outside the schemes, dark enough for the night.
- "Missing data is not quiet": built rule stays unmodified (but see I2).
- Permissions one by one: no conflict with "No later permission prompts" or the checklist.
- Typefaces, Settings symbols, logo, sound gate in two columns: no safety risk seen.
