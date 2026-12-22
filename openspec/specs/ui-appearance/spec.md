# ui-appearance Specification

## Purpose

Keep every screen calm, readable and usable at night and for people with low vision or motor limits: colour schemes and night mode on the parent device, safety colours that no theme or night mode can change, a bundled typeface, large-text layouts, touch targets with gesture alternatives and a predictable Back while monitoring. Created by archiving `redesign-calm-ui`.

## Requirements

### Requirement: Colour schemes

Android and web SHALL offer the colour schemes Dusk (dark, default) and Day (light) from one shared token set, and night mode on top of either. Body text SHALL reach at least 4.5:1 against its surface in every scheme, and text in the main monitoring states at least 7:1.

#### Scenario: First start

- **WHEN** the app starts for the first time
- **THEN** it uses the Dusk scheme and night mode is off

### Requirement: Fixed safety colours

The safety colours (info blue, warning orange, alert red, caution yellow, ok green), the full-screen alert palettes and the dim kiosk greens and oranges SHALL be defined outside the colour schemes and SHALL NOT change with Dusk, Day or night mode. Each dim kiosk colour SHALL be at most as luminous as `#5A1414`. In Dusk and Day, no non-alert element other than the logo SHALL use a hue within 20° of a safety hue; night mode is covered by "Night mode never hides safety signals".

#### Scenario: Day scheme at the orange stage

- **WHEN** the Day scheme is active and the link reaches level 1
- **THEN** the status bar uses the same orange safety colour, outline, symbol and words as in Dusk

#### Scenario: Token check

- **WHEN** the token test runs over the Dusk and Day schemes
- **THEN** no scheme colour except the logo lies within 20° of the hue of info, warning, alert, caution or ok

#### Scenario: Kiosk tokens

- **WHEN** the token test runs over the dim kiosk green and orange
- **THEN** both are safety tokens outside the schemes, each with a relative luminance at most that of `#5A1414`

### Requirement: Night mode

The parent device SHALL offer night mode with the choices Off (default), On and Automatic, from Settings › Display only (one entry point, not the monitor tool row or the More sheet). Night mode SHALL dim the interface with red-shifted colours on black while keeping text at least 4.5:1, and the dimness SHALL come from the screen brightness, not from lower contrast.

#### Scenario: Switching on at the bedside

- **WHEN** the parent chooses On in Settings › Display
- **THEN** the monitor switches to night colours at once and the choice is still active after the app restarts

#### Scenario: Monitor without the choice

- **WHEN** the parent opens the monitor and its More sheet
- **THEN** neither the tool row nor the More sheet holds a night-mode control, and Settings › Display offers it

### Requirement: No night mode on the baby device

The baby device SHALL have no night mode setting and no Display page. Its kiosk SHALL stay near-black with its own dim marks (`connection-status` "Baby unit edge indicator"), whatever the parent device chose.

#### Scenario: Baby device

- **WHEN** a device runs in the baby role, whether or not night mode is on or its window is active
- **THEN** it offers no night mode choice and its kiosk looks the same

### Requirement: Automatic night mode by time

With Automatic, night mode SHALL be on inside a user-set daily time window and off outside it, using the device clock only; no light sensor or other sensor SHALL be used. There SHALL be no manual override of the window: to change it the parent picks another choice or window in Settings › Display.

#### Scenario: Window ends in the morning

- **WHEN** the choice is Automatic, the window is 21:00–07:00, and the clock passes 07:00 and then 21:00
- **THEN** night mode turns off at 07:00 and on again at 21:00

### Requirement: Favourite star colours

The favourite star on the Home role cards SHALL take its colours from the colour scheme only and SHALL NOT use the safety colours.

#### Scenario: The favourite star uses theme tokens only

- **WHEN** Home shows the favourite star of a role card in Dusk, Day or night mode
- **THEN** its fill and outline come from the colour scheme (primary, primary container, on-surface variant), never from the safety colours

### Requirement: Night mode never hides safety signals

Night mode SHALL NOT apply to full-screen alerts, to the status bar in any state, including the green connected state, to warning banners or to safety chips, including the baby parent-monitoring chip; they SHALL take their colours from the fixed safety colours, never from the night-mode scheme. The baby kiosk chip and bars SHALL use the dim kiosk safety tokens at kiosk brightness (`KioskMinBrightness`).

#### Scenario: Orange stage at night (failure)

- **WHEN** night mode is on and the link reaches level 1
- **THEN** the status bar shows the fixed orange safety colour with outline, symbol and words, while the rest of the screen stays in night colours

#### Scenario: Green bar at night

- **WHEN** night mode is on and the link is connected
- **THEN** the status bar shows the same fixed green frame and background as in Dusk, while the rest of the screen stays in night colours

### Requirement: Bundled typeface

Both clients SHALL use the bundled Plus Jakarta Sans typeface with tabular numerals for counters and times, shipped inside the app and served from the web client's own origin, and SHALL NOT load fonts from a third-party server. Scripts the typeface does not cover SHALL fall back to the system font. Running text SHALL be at least 14 sp and caps labels at least 12 sp.

#### Scenario: Web client offline

- **WHEN** the web client runs in local PC mode without internet
- **THEN** the typeface loads from the own origin and no font request leaves the device's network

### Requirement: Touch targets and gesture alternatives

Every interactive control SHALL be at least 48 dp in both dimensions, and every gesture SHALL have an alternative: Listen is a toggle, Talk has the screen-reader actions "Start talking" and "Stop talking" and a visible Stop button while talking (`talk-back`), kiosk unlocking has an accessibility action with confirmation, and every sheet has a visible Close button.

#### Scenario: Switch access user

- **WHEN** a parent using switch access opens the More sheet
- **THEN** a Close button of at least 48 dp closes it without a drag gesture

#### Scenario: Stop button size

- **WHEN** a talk runs for a screen-reader user
- **THEN** the Stop button is at least 48 dp in both dimensions

### Requirement: Large text layout

At 200 % text size no action SHALL leave the screen: alert bodies scroll with the main action pinned, the monitor's status bar and Listen stay pinned, and buttons never wrap or cut their label. Snapshot tests at font scale 2.0 SHALL cover the monitor and the full-screen alerts.

#### Scenario: Loud alarm at 200 %

- **WHEN** the font scale is 2.0 and the loud alarm screen shows
- **THEN** "I'm checking" is fully visible without scrolling and the rest of the body scrolls

### Requirement: Back behaviour while monitoring

While monitoring, back on the monitor SHALL move the app to the background without stopping, back on a full-screen alert SHALL do nothing, back on a sheet SHALL close it, and back in Settings SHALL return to the monitor.

#### Scenario: Back pressed on the monitor

- **WHEN** the parent presses back on the monitor screen
- **THEN** the app goes to the background and monitoring continues

### Requirement: The settings gear is a gear

The settings symbol SHALL be drawn as a gear with 8 teeth around a ring with a hub hole of radius 3 on a 24 grid, and SHALL NOT draw rays. Android SHALL NOT keep a sun symbol it does not show; the web sun (used on the baby screens) SHALL keep its disc with straight rays and SHALL NOT draw the same outline as the gear.

#### Scenario: Gear is not the sun

- **WHEN** the Android gear symbol is built
- **THEN** it has 8 teeth and a hub hole of radius 3 and no rays, and the Android glyph set has no sun

#### Scenario: Web gear stays a gear

- **WHEN** the web glyph set is read
- **THEN** the settings glyph path differs from the sun glyph path
