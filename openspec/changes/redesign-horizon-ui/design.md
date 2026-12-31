# Design

## Context

See `proposal.md` for the motivation. Built today: scheme Dusk (`#141218`, primary `#C9BCEB`) and Day from one token set, night mode on top; Plus Jakarta Sans bundled in both clients; fixed safety colours and alert palettes outside the schemes (`Theme.kt`, `theme.css` `--safety-*`); a token test that keeps scheme colours 20° away from safety hues. The parent monitor, dock, status bar and sound strip exist as components in both clients (`StatusBar`, `SoundStrip`, `DockWidgets`/dock in the parent screen). Quiet, the child states and gentle start are built (`parent-alerts`); this design does not touch them.

Everything here lives in the **UI layer**. State, Platform, Bindings and Core are unchanged; the UI keeps rendering contract models only. **Privacy guardrails:** no effect, with one point to hold: fonts stay bundled and same-origin (§7.1, no third-party request).

## Goals / Non-Goals

**Goals:**

- One token set that both clients read, so Android and web cannot drift again.
- Noise, level 1 and connected are told apart by shape and words, not by colour alone.
- Controls keep their place across monitor states.

**Non-Goals:**

- No new contract model fields, core events or settings.
- No change to what a control does, when an alert starts or what it says.
- No redesign of the baby kiosk or of night mode colours.

## Decisions

### D1 Scheme tokens "Horizont" for Dusk

| Token     | Value     | Use                       | Contrast of ink / muted                            |
| --------- | --------- | ------------------------- | -------------------------------------------------- |
| sky       | `#0D0B16` | background                | 16.4 / 8.2                                         |
| ground    | `#17132A` | strip floor, sheets       | 15.2 / 7.6                                         |
| raised    | `#231D3D` | tiles, rows               | 13.5 / 6.7                                         |
| tonal     | `#2F2757` | Quiet bar, symbol tiles   | 11.4 / 5.7                                         |
| ink       | `#EDEAF6` | text                      |                                                    |
| muted     | `#ABA4C4` | secondary text            |                                                    |
| accent    | `#B7A6F5` | lilac: line, symbols, CTA | on-accent `#1B1440` 8.0                            |
| threshold | `#6E668F` | reserved; not used        | the built dashed alarm line takes the muted colour |

All scheme hues lie at 250–255°; the nearest safety hue is info blue at 213° (37° away), so the 20° rule holds. Ratios are computed (WCAG); the token test asserts them.

- **Option A (recommended): map the tokens onto the existing Material slots and CSS variables.** Pros: no component API change, Day and night keep working. Cons: `tertiary` (teal `#6FD8C8`) has no place in the new look and must be retired or remapped.
- Option B: a second, parallel token layer next to Material. Cons: two sources again.

Day is derived by the same roles on light surfaces; its values are not drawn in the mockup and are fixed in slice 1 against the contrast floors of `ui-appearance` ("Colour schemes").

### D2 Typefaces

Bricolage Grotesque (headlines, counters) and Atkinson Hyperlegible Next (running text), both SIL OFL, bundled as files.

- Pros: a recognisable headline face; a body face designed for low vision, which fits the 3 AM reader. Cons: about four more font files; both cover Latin only, as Plus Jakarta Sans does, so the system fallback for other scripts stays.
- **To verify in slice 1, before any screen work:** that the counter face offers tabular numerals (`ui-appearance` requires them). If it does not, counters and times use the body face with tabular numerals, and the headline face is used for words only.

### D3 Monitor: words first, sound strip as a landscape

The existing strip component is restyled: full width, a floor fill under the line, a dashed threshold labelled with the alarm word, and segments above the threshold filled in the alert palette colour. Data, time span (one minute) and "no data" drawing stay as built (`audio-monitoring` "The parent shows an unknown level apart from silence").

### D4 Dock with fixed places

Listen (left) and Talk (right) in one row, Quiet as a full-width bar below, the outlined "Stop monitoring" under it (`device-setup` "Stopping monitoring on the parent" stays), and More as a button at the end of the status bar on the monitor. State changes restyle a control (filled, dimmed, other label); they never move or remove it. Child-state controls keep the places `parent-alerts` gives them (state card, question, More).

### D5 Level 1 tints the monitor

At level 1 the monitor background and surfaces take the fixed warning palette (`#1C1008` / `#2B190C` / `#3E2719`, accent = warning orange `#F0A774`), with a framed headline and the outage time. These are safety tokens outside the schemes, so night mode and Day cannot change them. No sound, no vibration and no full-screen template: those stay at level 2.

- **Option A (recommended): tint the monitor.** Pros: visible from across the room; the steps calm → orange → red read as one scale. Cons: orange is closer to the amber battery alert palette; the headline and symbol must tell them apart.
- Option B: keep only the orange bar. Cons: the owner found it too easy to miss (2026-12-26).

### D6 Connected status bar becomes a line

Connected shows the green symbol and the word on the scheme surface, without frame and fill; every other state keeps its filled safety colour. Pros: the filled bar is reserved for attention. Cons: it removes a requirement the last redesign added on purpose ("Green in every scheme"); the Critical Reviewer checks this point.

### D7 Logo variant A

Crescent r 29 at (54, 54) with a bite r 22.5 at (65.5, 43), a longer wave with rounded ends and a clear gap where it crosses the crescent, on the night tile; colours sage and cream as today (the logo is exempt from the hue rule). Sources in `docs/brand/src`; launcher, monochrome, notification, PWA and favicon assets are regenerated from them, never hand-edited.

### D8 Web wide layout

From 960 px window width the parent monitor uses two columns (state and strip left, controls right, fixed 320 px); below that it is the phone layout. Banner order, status bar and gates are the same components.

### D9 Home keeps the role cards; the baby card gets "Start as baby device"

Three independent reviews (2026-12-26; baby-device, night-safety and simplicity lenses) compared the built Home with the mockup's Home for parent-only, baby-only, two-role, unpaired and web devices. All three rejected the mockup's Home and found one gap in the built one: a baby device has no control that says "start"; it starts by a tap on a row named after a parent device.

- **Option A (recommended): built Home restyled, plus a filled "Start as baby device" button under the baby card's header** (web: on the saved baby row). It does what a row tap does today, with the last used parent pairing. Pros: one labelled tap on a nursery device; no rule of `device-setup` is removed; no special case per device type. Cons: on a two-role device with the parent card first, the button can lie below the fold.
- Option B: one pinned button for the default role only ("Monitor {name}" or "Start listening here") plus a line "This device is not monitoring". Pros: thumb reach; says plainly that nothing runs. Cons: takes height at 200 % text; after a confirmed Stop the button lies under the finger; on a two-role device habit starts the wrong role.
- No automatic start for the baby role in any option: the microphone would open when an adult only wanted to pair or manage.

To verify in the slice, before the button is built: that starting the baby role with one pairing serves every saved parent device the same way (`multi-parent-pairings`).

## Discarded alternatives

- **"Nachthorizont" in sage and night blue (round 1):** sage and cream lie within 20° of the ok and caution hues; rejected by all three reviewers.
- **A new logo (door left ajar, moth, ear spiral, tin-can phone):** the owner prefers the existing idea in variant A (2026-12-26).
- **Logo crescent in lilac:** kept as an option on the brand sheet only; sage stays, because the mark is the one place where the brand colour may differ from the scheme.
- **"With the child" as a button on the alert screen or in the dock:** behaviour, not appearance; three decision reviews advised against the alert screen. Not in this change.
- **The mockup's Home, "Who are you listening to tonight?" (one list of baby devices, one Start button, the baby role as one line):** on a baby-only device its headline is wrong and its main action leads into the parent role; on a two-role device the thumb button always starts the parent role; a parent with a second connection needs two taps instead of one; a selected row can be mistaken for a started monitor; its green "Alert tested" line reads as "all is well" while nothing runs. Rejected by all three reviews; the owner had asked to keep the built version unless something is clearly better (2026-12-26).
- **Role choice before permissions at first start (mockup):** rejected by the owner (2026-12-26). All permissions are asked once at the first start, for both roles, so that a later role change needs no new prompt (`device-setup` "Permissions on first start", unchanged).
- **Loading fonts from Google Fonts:** breaks §7.1.

## Risks / Trade-offs

- [Every screenshot baseline changes] → record once per slice in the pinned build image; review the diff by screen, not by file.
- [The connected state gets quieter and a parent could miss that the bar is gone] → the bar keeps its place, symbol and words; all non-connected states stay filled; a token and a snapshot test pin it.
- [Level 1 tint mistaken for an alert] → no sound or vibration is added; the headline says the app is still trying; level 2 stays red and full-screen.
- [Fonts lack tabular numerals or grow the APK] → D2 check first; size delta reported in the PR.
- [Web and Android drift again] → one token source generates `theme.css` variables and the Kotlin colours, or a test compares both (decided in slice 1 by which is smaller).

## Open Questions

None that can wait; the open points are in `example-map.md` and need the owner.
