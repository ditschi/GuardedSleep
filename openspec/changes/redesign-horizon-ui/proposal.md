# Proposal

## Why

The owner finds the app tidy but plain and uninteresting, and the web client looks like a different product (other colours, other symbols, a phone column in an empty desktop window). A design review with three independent reviewers (2026-12-26) and a final mockup the owner accepted ("Horizont") give one look for both clients. The review also found presentation faults that matter at 3 AM: the calm and the noise monitor differed almost only by colour, and the "can't reach" stage at level 1 was easy to overlook.

This change touches presentation and the layout of Home. It changes no core concept, no alert or link logic and nothing in the security model. Two requirements of `connection-status` change how a safety state looks (the connected bar and the level 1 stage), so the Critical Reviewer reviews this change (AGENTS.md §6).

Tier: **T0** (alpha).

Mockup: the private design canvas "GuardedSleep – Design-Auffrischung", page "Finales Mockup" (13 phone frames, one desktop frame). The canvas is a reference, not a spec; the example map decides.

## What Changes

- **Colour scheme:** Dusk is retoned to the Horizont tokens (near-black violet surfaces, one lilac accent). Day and night mode stay and are derived from the same token set. Safety colours and alert palettes stay as they are.
- **Typeface:** a display face for headlines and counters and a legibility face for running text replace Plus Jakarta Sans; both bundled, none loaded from a third party.
- **Parent monitor:** the state leads as words in large type, the last minute of sound becomes a full-width strip with a labelled alarm line, and sound above the line is drawn as a filled shape, so noise is told by shape as well as colour.
- **Fixed dock:** Listen and Talk sit side by side, Quiet sits below them over the full width; none of the three moves between the calm, alert and Quiet states.
- **Level 1 is hard to miss:** when the baby device cannot be reached, the whole monitor takes the warning palette with a framed headline and the outage time, in addition to the status bar. It stays a monitor (no sound, no full-screen alert; those start at level 2 as today).
- **Status bar:** the connected state becomes a quiet line (green symbol and word), so the filled bar is kept for the states that need attention.
- **Home:** keeps its two role cards, the favourite star, the row tap that starts and the automatic start, in the new look. One addition: the baby card gets a filled button "Start as baby device", because today a baby device starts only by a tap on a row that is named after a parent device.
- **First start:** the permission screen stays before the role choice and keeps all six rows for both roles; the "Allow all" button goes, each row is allowed on its own and a line counts the progress.
- **Settings:** each row gets a leading symbol.
- **Logo:** the refined mark "variant A" (same crescent and wave idea, cleaner geometry) replaces the mark in `docs/brand`, the launcher, the PWA and the website; the mark appears on Home and on the role screen.
- **Web client:** same tokens, symbols and typefaces as Android; from a wide window on, the monitor uses two columns instead of a phone column.

Out of scope:

- Any change to alerts, Quiet, the child states, gentle start, link supervision or their copy. The mockup frames "Telefon beim Kind" and its placement differ from what is built; they are not part of this change.
- Navigation and screen structure: the first-start flow, the Settings structure and the More sheet stay as specified. The mockup's Home (one list of baby devices with one Start button) is rejected after three independent reviews (2026-12-26), see `design.md`.
- The baby kiosk (stays near-black with its dim marks), night mode colours, new locales, light-sensor night mode.
- A new alert sound, haptics or animation beyond the existing pulse.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui-appearance`: Dusk tokens, bundled typefaces, the status bar's green at night, the monitor's state words and sound strip, fixed places of Listen, Talk and Quiet, leading symbols in Settings rows, the brand mark.
- `connection-status`: look of the connected status bar; level 1 tints the monitor.
- `device-setup`: a labelled start button on the baby role card; the first-start permission screen without "Allow all".
- `web-client`: the two-column monitor in a wide window.

## Impact

- **Personas** (`docs/concept/personas.md`): serves all three equally (one unified app). Persona B (daily home) gains most from the clearer monitor; Persona C (old phones and tablets) is the trade-off: two more font files and filled shapes on small, slow screens, checked at 320 dp width and at 200 % text.
- **Android:** `app/ui/theme/Theme.kt`, `ui/common` (StatusBar, SoundStrip, DockWidgets, MonitorWidgets), `ui/screens` (ParentMonitor*, SettingsOverview, RoleHomeScreens), `res/font`, launcher resources; every Roborazzi baseline is re-recorded in the build image.
- **Web:** `lib/ui/theme.css`, `components.css`, `screens.css`, `StatusBar`, `SoundStrip`, `Glyph`/`glyphs.ts`, `assets/fonts`, the parent screen; `apps/e2e/tests/33-web-font.spec.ts`.
- **Brand and site:** `docs/brand/*` (sources and generated assets), `apps/site` logo and colours, `docs/technical/ui-design.md`.
- **Dependencies:** no code dependency. Two font families under the SIL Open Font License are added as files and one is removed; the licence check and the APK size are part of the tasks.
- **Core, bindings, protocol, i18n keys for alerts:** unchanged. New copy keys only for the level 1 headline and the strip's alarm label, if the example map confirms them.
