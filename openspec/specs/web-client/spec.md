# web-client Specification

## Purpose

Offer the full GuardedSleep client in a browser, as baby unit or parent unit, on the same Rust core as Android, and be honest about what a browser cannot guarantee. Decided in ADR-019, ADR-020 §5 and ADR-018 §2/§6; built by `rebuild-web-client` (archived 2026-11-02).

## Requirements

### Requirement: Full client in both roles

The web client SHALL run as baby unit and as parent unit on the WASM build of the core `Link`, with the same pairing, link supervision, alert and status behaviour as the capability specs describe for Android, except where a browser cannot provide it. It SHALL render only contract models that mirror `UiContract.kt` and SHALL NOT import WASM types in UI code.

#### Scenario: Laptop as baby unit

- **WHEN** a parent pairs a laptop browser as baby unit with an Android parent unit
- **THEN** noise alerts and connection-loss escalation work as with an Android baby unit

### Requirement: Keep this unit awake

A browser baby unit SHALL guide the user through a "keep this unit awake" setup (plugged in, lid open, no OS sleep or night-time restarts, tab visible) and SHALL hold a Screen Wake Lock while monitoring. It SHALL warn when the page was in the background or the system slept.

#### Scenario: Laptop went to sleep

- **WHEN** the browser baby unit resumes after the system slept
- **THEN** it warns that sounds may have been missed

### Requirement: Browser parent alerts

A browser parent unit SHALL alert while the tab is open, SHALL ask the user to tap once to turn on alert sound where the browser requires a gesture, and SHALL show a "keep this page open and the screen on" banner with a wake lock. It SHALL warn that alerts may have been missed after the page was in the background.

#### Scenario: Sound not yet unlocked

- **WHEN** a browser parent unit starts monitoring without a user gesture
- **THEN** it shows "Tap to turn on alert sound" until the user taps

### Requirement: Black screen

While monitoring, both roles SHALL offer "Black screen": a pure-black full-screen cover that keeps the page visible and the wake lock held, shows only a slowly drifting dim dot, shows the monitoring status for a few seconds on the first tap and closes on the second. On the parent unit an alert SHALL replace the black screen at once. It SHALL be separate from night mode (`ui-appearance`).

#### Scenario: Noise during night screen

- **WHEN** the parent unit shows the black screen and the core raises a noise alert
- **THEN** the black screen closes and the in-page alert appears with sound

### Requirement: Background loss is reported

While monitoring, the web client SHALL show a system notification when the page becomes hidden (if notifications are allowed), SHALL ask for confirmation before the page is closed or left, and SHALL warn when the wake lock is released. After the page was hidden it SHALL show the background warning with the missed-events summary of the core.

#### Scenario: Parent switches to another app

- **WHEN** the parent unit page becomes hidden while monitoring and notifications are allowed
- **THEN** a notification says that GuardedSleep cannot alert while the page is in the background

### Requirement: Browser silence status

A browser baby unit SHALL report its silence status as unknown, and the parent SHALL show it in grey with the manual instruction to silence the device.

#### Scenario: Web baby unit

- **WHEN** the baby unit is a browser
- **THEN** the parent shows the silence status as unknown in grey, not as a warning

### Requirement: Copy code without sharing

The browser baby unit SHALL offer the invite as a QR code without a logo and as a "Copy code" action with a hint to paste it on the parent device within the validity and not to send it in a chat. It SHALL NOT offer a share action for the invite.

#### Scenario: Copy the code

- **WHEN** the user taps "Copy code" on the baby unit
- **THEN** the invite text is on the clipboard and no share sheet opens

### Requirement: Pairing material in memory only

The web client SHALL keep the PSK and pairing material only in memory, never in `localStorage`, `sessionStorage`, IndexedDB or the Cache API, and a test SHALL enforce it.

#### Scenario: Page reload

- **WHEN** the user reloads a paired web client
- **THEN** no pairing material is found in browser storage

### Requirement: Browser security

The web client SHALL use a strict Content Security Policy with Trusted Types, without inline scripts. It SHALL load scripts, styles, fonts and images only from its own origin, and SHALL connect only to its own origin, the signaling origins configured for the deployment and, only in a build of the official deployment, the project signaling server's origin; a blanket `wss:` SHALL NOT be allowed.

#### Scenario: Injected script

- **WHEN** a script from another origin is injected into the page
- **THEN** the browser blocks it

### Requirement: Accessible navigation

On a route change the web client SHALL move focus to the screen heading and update the document title, and the chosen colour scheme (Dusk, Day or night mode) SHALL apply before the first paint.

#### Scenario: Screen reader user changes screen

- **WHEN** a screen reader user opens the settings
- **THEN** focus lands on the settings heading

#### Scenario: Night mode on reload

- **WHEN** night mode is on and the parent reloads the page
- **THEN** the first painted frame already uses the night colours, without a bright flash

### Requirement: Browser parent keeps the sound alert style

A browser parent unit SHALL NOT offer the "Vibrate only" alert style until the browser can vibrate: it SHALL always play the child's audio with a noise alert, as the "Sound" style does. It SHALL ignore the core's noise escalation event.

#### Scenario: Settings in the browser

- **WHEN** a user opens the settings of a browser parent unit
- **THEN** there is no alert style choice and no "Vibrate only" indicator

### Requirement: Same monitor in the browser

A browser parent unit SHALL show the same status bar, monitor layout, dock and banner order as the Android parent, without the alert style chip, and add its browser banners (alert sound gate, keep this page open, back from the background) to the banner order below readiness. The alert sound gate SHALL cover the monitor but leave the status bar visible.

#### Scenario: Sound not unlocked yet

- **WHEN** a browser parent starts monitoring without a user gesture
- **THEN** the sound gate covers the monitor, the status bar still shows the connection state, and the first tap on any control unlocks sound

### Requirement: Browser talk-back

A browser parent unit SHALL offer talk-back like the Android parent unit, ask for microphone permission in a separate step before the first talk, and hold the microphone only while the talk button is held. A browser baby unit SHALL play talk-back like the Android baby unit, with the chime, fade-in and volume levels of `talk-back`, and SHALL rely on the playback check to tell the parent when its sound was probably not audible, because a browser cannot read or set the system volume.

#### Scenario: Laptop parent talks to an Android baby unit

- **WHEN** a browser parent unit holds the talk button on a connected link to an Android baby unit that grants the talk
- **THEN** the parent's voice plays on the baby unit, and the browser's microphone is released when the button is released

#### Scenario: Microphone permission refused

- **WHEN** the user refuses microphone access in the permission step
- **THEN** the browser parent unit sends no talk request and says that talk-back needs the microphone

#### Scenario: Tab hidden mid-hold (failure)

- **WHEN** the tab is hidden or loses focus while the talk button is held
- **THEN** the talk ends and the microphone is released

#### Scenario: Talking to a laptop baby unit

- **WHEN** a parent talks to a browser baby unit whose loudspeaker is on
- **THEN** the chime and the voice play on the laptop and the talk is reported as heard

#### Scenario: Audio blocked in the browser baby unit (failure)

- **WHEN** the browser baby unit's audio output is suspended or blocked
- **THEN** it reports talk-back as muted, or the talk as unconfirmed, and the parent sees that the voice may not be audible

### Requirement: Browser parent talk-back limits

Where alert audio is not proven to keep its output and level after a talk (iOS Safari), a browser parent unit SHALL report talk-back as not supported.

#### Scenario: iPhone browser as parent unit

- **WHEN** the web client runs as parent unit in iOS Safari
- **THEN** the talk button says that talk-back is not supported in this browser

### Requirement: Browser baby playback bounds

A browser baby unit SHALL produce talk sound only through its own audio graph, with a limiter at a fixed ceiling relative to the system volume; any media element attached to a talk stream SHALL stay muted. It SHALL schedule the end of playback on the audio clock when it opens playback, so a throttled background tab cannot extend a talk. Its setup SHALL tell the user to set the computer's volume before monitoring, because talk-back plays at a share of it.

#### Scenario: Hidden tab at the deadline (failure)

- **WHEN** the browser baby unit's tab is in the background when a talk's deadline passes
- **THEN** the sound stops at the deadline

#### Scenario: Talk stream outside a talk (failure)

- **WHEN** talk audio arrives at the browser baby unit while no talk is granted
- **THEN** nothing is audible, neither from the audio graph nor from a media element

### Requirement: Suspended browser audio is reported

When its audio output is suspended (for example after a device change or a closed lid), a browser baby unit SHALL report talk-back as muted and show on its screen how to turn sound back on; the parent SHALL show that the baby device cannot play sound right now.

#### Scenario: Headphones unplugged at night

- **WHEN** the browser suspends the baby unit's audio after an output device change
- **THEN** the parent sees that the baby device cannot play sound right now, and the baby unit's screen shows a "tap to turn sound back on" line

### Requirement: Browser deliberate hold and screen-reader talk

The browser parent unit SHALL use the same 500 ms hold, filling ring (static with `prefers-reduced-motion`) and hint as the Android parent unit, with Space or Enter held as the keyboard hold. A screen-reader activation of the talk button (a click without a hold) SHALL request a talk that runs until the Stop button of at least 48 px, the "Stop talking" action or the 30 second cap.

#### Scenario: Browser press shorter than the hold

- **WHEN** the talk button is held for 400 ms and released in the browser
- **THEN** no talk request is sent and the hint "Hold the button to talk" shows

#### Scenario: Browser hold reaches 500 ms

- **WHEN** the talk button or Space is held for 500 ms
- **THEN** a talk is requested and a ring fills during the hold

#### Scenario: Screen reader in the browser

- **WHEN** a screen reader activates the talk button and later the Stop button
- **THEN** the talk runs until Stop and the microphone is released at once

### Requirement: The browser connection row

After a pairing is verified, the web client SHALL show its one in-memory connection in the same row as Android, with a Rename (pencil) and a Forget (trash) button of at least 48 × 48 dp that name the connection, the same dialogs, and no "Connect automatically" menu. The role screen with the row is shown only while not monitoring. While monitoring, the monitor's More entry "Rename this connection" SHALL rename it. Names SHALL stay in memory only.

#### Scenario: Rename in the browser

- **WHEN** a paired parent web client taps the pencil, enters "Grandma's" and taps Save
- **THEN** the row shows "Grandma's" and a reload finds no name in browser storage

#### Scenario: Rename while monitoring in the browser

- **WHEN** a parent web client monitors its connection, opens the More entry "Rename this connection" and saves "Leo's room"
- **THEN** the monitor shows "Leo's room", monitoring continues and no name is in browser storage

#### Scenario: Forget in the browser

- **WHEN** a paired parent web client that is not monitoring taps the trash
- **THEN** the confirmation opens, and after Forget the pairing is gone and the role screen offers a new connection

### Requirement: Name of this device in the browser

The web client SHALL offer the same setting "Name of this device" on both roles, empty by default, kept in memory only, and SHALL send no device name when it is empty.

#### Scenario: Browser parent without a name

- **WHEN** a web parent with an empty "Name of this device" pairs a baby device
- **THEN** the first verification carries an empty device name and the pairing works

### Requirement: Web parent measures the surroundings briefly

The web parent with the setting "Adapt start volume to surroundings" on SHALL open a microphone stream with echo cancellation, noise suppression and gain control off only for the measurement of a new alert, read about 1 000 ms of frame levels, stop every track at once and hand only the frame values to the core. It SHALL use no MediaRecorder or ScriptProcessor, retain no buffer and store no level anywhere.

#### Scenario: Web parent measures

- **WHEN** a noise alert starts on the web parent with the setting on and the permission granted
- **THEN** a stream with processing off is opened, about 1 000 ms of frame levels go to the core, and every track is stopped

#### Scenario: Web keeps nothing

- **WHEN** a web measurement has finished
- **THEN** no recorder or script processor was used, no buffer is retained and no level is in any storage

#### Scenario: Web permission refused (failure)

- **WHEN** the browser refuses the microphone or provides no stream
- **THEN** the alert audio starts at the fixed start level

### Requirement: Web microphone permission is asked once, at the switch

The web parent SHALL ask for the browser permission only when the setting is turned on, never during an alert, and never again after a refusal. The disclosure SHALL say that the browser remembers the grant and where to revoke it. In local PC mode the disclosure SHALL name the page origin that holds the grant. The page SHALL run under a strict content security policy with no third-party scripts, `frame-ancestors 'none'` and `Permissions-Policy: microphone=(self)`.

#### Scenario: Permission asked at the switch

- **WHEN** the parent turns the setting on in the browser
- **THEN** the browser permission prompt appears then, and no prompt ever appears when an alert arrives

#### Scenario: Refusal is final

- **WHEN** the browser permission was refused and the parent opens the page again
- **THEN** no prompt appears and the setting shows how to allow it in the browser

#### Scenario: Grant is disclosed

- **WHEN** the parent turns the setting on
- **THEN** the disclosure says the browser remembers the grant and where to revoke it

#### Scenario: Local mode microphone origin

- **WHEN** the web parent runs in local PC mode from `http://localhost:<port>` and shows the disclosure
- **THEN** the disclosure names that origin as the holder of the microphone permission, and in the hosted web client it names none

### Requirement: Navigation parity with the app

The web client SHALL follow the app's navigation rules: the gear is the only route into Settings; the one in-memory connection row follows the Android row rules (no Start pill, a row tap outside its buttons starts); parent bar and kiosk use the `connection-status` styles; Advanced lists signaling servers as rows, and the "Only same Wi-Fi or my own server" switch stays. The role screen at `/` stays the entry. The web SHALL persist no pairing and no default role.

#### Scenario: Gear is the only route

- **WHEN** a browser parent monitors and looks for ways into Settings
- **THEN** the gear is the only control that opens it

#### Scenario: Row tap starts in the browser

- **WHEN** a paired browser parent that is not monitoring taps its connection row outside the pencil and the trash
- **THEN** monitoring starts with that connection

#### Scenario: Web baby chip

- **WHEN** a browser baby unit has a verified parent device connected
- **THEN** the kiosk shows "Parent is monitoring" with the same ids and colours as the app

#### Scenario: No pairing storage added

- **WHEN** the web client shows the role screen after a reload
- **THEN** no role, default or pairing is found in browser storage

### Requirement: Quiet mode explanation in the browser

The browser parent's silence block SHALL show the Quiet mode explanation line (`device-setup` "Quiet mode explanation") when the baby device reports Quiet mode. A browser baby reports its silence status as unknown and SHALL show no such line.

#### Scenario: Quiet mode explained in the browser

- **WHEN** an Android baby device is in Quiet mode and a browser parent monitors it
- **THEN** the silence block says the baby device is in Quiet mode and shows "Calls and messages won't ring or buzz this device."
