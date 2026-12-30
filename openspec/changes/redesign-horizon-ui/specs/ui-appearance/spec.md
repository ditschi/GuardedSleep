# Spec Delta

## MODIFIED Requirements

### Requirement: Bundled typeface

Both clients SHALL use two bundled typefaces, Bricolage Grotesque for headlines and counters and Atkinson Hyperlegible Next for running text, with tabular numerals for counters and times, shipped inside the app and served from the web client's own origin, and SHALL NOT load fonts from a third-party server. Scripts the typefaces do not cover SHALL fall back to the system font. Running text SHALL be at least 14 sp and caps labels at least 12 sp.

#### Scenario: Web client offline

- **WHEN** the web client runs in local PC mode without internet
- **THEN** both typefaces load from the own origin and no font request goes outside its own origin

#### Scenario: Headline and running text

- **WHEN** the parent monitor shows a headline, the outage counter and a sentence of running text
- **THEN** the headline and the counter use Bricolage Grotesque, the sentence uses Atkinson Hyperlegible Next, and the counter and clock times use tabular numerals

#### Scenario: Script the typefaces do not cover (failure)

- **WHEN** the language is Japanese
- **THEN** the text falls back to the system font and stays readable

### Requirement: Night mode never hides safety signals

Night mode SHALL NOT apply to full-screen alerts, to the status bar in any state, including the green connected state, to warning banners or to safety chips, including the baby parent-monitoring chip; they SHALL take their colours from the fixed safety colours, never from the night-mode scheme. The baby kiosk chip and bars SHALL use the dim kiosk safety tokens at kiosk brightness (`KioskMinBrightness`).

#### Scenario: Orange stage at night (failure)

- **WHEN** night mode is on and the link reaches level 1
- **THEN** the status bar shows the fixed orange safety colour with outline, symbol and words, and the rest of the monitor takes the level 1 warning palette of `connection-status`, not night colours

#### Scenario: Green bar at night

- **WHEN** night mode is on and the link is connected
- **THEN** the status bar's symbol shows the same fixed green as in Dusk, while the rest of the screen stays in night colours

## ADDED Requirements

### Requirement: Horizont tokens for Dusk

The Dusk scheme SHALL use the Horizont tokens: background `#0D0B16`, text `#EDEAF6`, accent `#B7A6F5`. Body text SHALL reach at least 4.5:1 and the monitor's state words at least 7:1 on every surface they stand on. Day SHALL be derived from the same token roles, and night mode SHALL stay as it is.

#### Scenario: Dusk tokens

- **WHEN** the token test reads the Dusk scheme
- **THEN** the background is `#0D0B16`, the text `#EDEAF6` and the accent `#B7A6F5`, body text reaches at least 4.5:1 and the monitor's state words at least 7:1 on every surface they stand on

#### Scenario: Horizont hues keep away from safety hues

- **WHEN** the token check runs over Dusk and Day
- **THEN** every scheme colour except the logo lies at least 20° from the hues of info (213°), warning (25°), alert (5°), caution (45°) and ok (146°)

#### Scenario: A scheme colour near info blue (failure)

- **WHEN** a scheme colour of hue 200° is added, 13° from info
- **THEN** the token check fails

### Requirement: The monitor leads with the state words

While connected, the parent monitor SHALL show its state as the largest text on the screen, with the time below it, and the last minute of sound as a full-width strip with a dashed line labelled "Alarm". Sound above that line SHALL be drawn as a filled shape in the accent colour of the noise alert and sound below it as an outline, so that noise is told by shape and not by colour alone.

#### Scenario: Quiet night

- **WHEN** the link is connected and the room has been quiet since 02:00
- **THEN** the largest text reads "All quiet", "since 02:00" stands below it, and the strip shows one minute with a dashed line labelled "Alarm"

#### Scenario: Sound above the alarm line

- **WHEN** the sound rises above the alarm line
- **THEN** the part above the line is a filled shape in the alert palette colour and the part below the line stays an outline

#### Scenario: Microphone hears nothing under the new headline (failure)

- **WHEN** the core reports `mic_silent` while the link is connected
- **THEN** the largest text says that the device can't hear the room, not "All quiet"

#### Scenario: No level data (failure)

- **WHEN** the level is unknown
- **THEN** the strip draws no alarm line and no level fill and shows the no-data state as built, and the largest text is not "All quiet"

### Requirement: Listen, Talk and Quiet keep their place

In the single-column layout of the parent monitor Listen SHALL sit at the bottom left, Talk at the bottom right and Quiet as a full-width bar below both, with the outlined "Stop monitoring" under Quiet and More as a button at the end of the status bar. The three controls SHALL keep the same bounds when calm, during a noise alert and while Quiet runs. A wide layout (Android landscape or 600 dp, web 960 px) SHALL keep this order in its right column.

#### Scenario: Calm monitor dock

- **WHEN** the calm monitor is shown in the single-column layout
- **THEN** Listen is bottom left, Talk bottom right and Quiet a full-width bar below both

#### Scenario: Stop and More keep their own places

- **WHEN** the calm monitor is shown in the single-column layout at normal text size
- **THEN** "Stop monitoring" is visible below Quiet without scrolling, More opens from the button at the end of the status bar, and the line with "+1 min" and "Stop" of a running Listen shows above the dock without moving the three controls

#### Scenario: Dock during a noise alert

- **WHEN** a noise alert runs
- **THEN** Listen, Talk and Quiet have the same bounds as on the calm monitor and Quiet is filled

#### Scenario: Dock while Quiet runs

- **WHEN** Quiet runs until 03:12
- **THEN** Listen, Talk and Quiet have the same bounds as on the calm monitor and the Quiet bar shows its running state

#### Scenario: Dock at 200 % text (failure)

- **WHEN** the text size is 200 %
- **THEN** the three controls keep their order and stay fully on screen, and the body above them scrolls

### Requirement: Settings rows carry a leading symbol

Every row of the Settings list SHALL start with a symbol of at least 20 dp in a round tile. The order of the rows and what each row opens SHALL NOT change.

#### Scenario: Parent settings list

- **WHEN** a parent device opens Settings
- **THEN** the rows Alerts, Display, Open at start, Name of this device, Check setup, Language, About and Advanced each start with a symbol of at least 20 dp in a round tile, in the same order and with the same targets as before

### Requirement: Brand mark

The mark SHALL be logo variant A in sage and cream on the night tile, on the launcher icon, the PWA icon and the website. In the app, Home and the role screen SHALL show the mark at 28 dp next to the name "GuardedSleep"; the monitor SHALL show no mark.

#### Scenario: Mark outside the app

- **WHEN** the launcher icon, the PWA icon and the website are built
- **THEN** each shows variant A in sage and cream on the night tile

#### Scenario: Mark in the app

- **WHEN** Home, the role screen and the monitor are shown
- **THEN** Home and the role screen show the mark at 28 dp next to the name "GuardedSleep" and the monitor shows no mark
