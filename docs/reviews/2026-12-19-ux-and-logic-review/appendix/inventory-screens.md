# GuardedSleep screen and click-path inventory (Android first, web deltas noted)

Source: code read 2026-12-19, no builds run. Paths relative to
`apps/android/app/src/main/kotlin/org/guardedsleep/app/ui/` (= `ui/`) unless stated. English copy from
`locales/en.json` (key `native.ui.x.y` = `R.string.native_ui_x_y`). Lines marked **[J]** are my judgement; the rest is fact from code.
Docs vs code: `docs/technical/alpha-ux-flows.md:182-183,503-510,610` still promise a "Stop sound" button and "Snooze 10/30 min" on the
noise alert. The code has neither (see 2.9). Treat that doc as stale.

## 1. Navigation graph

Screen choice is a pure function of state in `ui/Entry.kt` `AppNavigator` (l.176). Only local state: overlay {NONE, SETTINGS, SETUP}.
First match wins, top to bottom:

```
1 showsOverKeyguard          -> OverKeyguardMonitor (parent: monitor, baby: kiosk)           [phone locked + monitoring]
2 pairing done, name pending -> NameStepScreen  (forced "Done", no Back/skip)
3 gate PERMISSIONS           -> PermissionsScreen   (once, !permissionsIntroDone)           exit: "Continue"
  gate ROLE                  -> RoleScreen          (no role, no connection)                 gear -> Settings
  gate KIOSK                 -> BabyKioskScreen     (baby, monitoring, kioskLocked)          exit: hold 500 ms + slide up 140 dp
4 parent.stopped             -> PlacesFullScreen / RemovedScreen (OK)
5 overlay SETTINGS / SETUP   -> SettingsScreen (list -> 1 page) ; SetupScreen ("Check this device's setup"), Back -> Settings
6 app.monitoring             -> parent: ParentMonitorScreen | baby: BabyMonitorScreen
7 pairing != null            -> PairBabyScreen (QR shown) | PairParentScreen (camera scans)
8 else                       -> HomeScreen (one card per role)
```

Separate activity (`AlertActivity`, forced dark, red palette, Back = no-op `BackHandler {}`, Entry.kt:411): NoiseAlertContent (also TEST variant),
LinkAlarmContent (stopped / needs pairing / no background / restored), BatteryAlert.

Reach / leave:

- Role -> pick card -> chooseRole -> baby: auto `startPairing()` once (BabyInviteEffect l.280) ; parent: Home auto-opens scan once (`rememberAutoScanned`).
- Home -> connection row tap -> `startConnection` -> Monitor. Home -> "Add ... device" -> Pairing (or CapSheet at cap). Gear -> Settings.
- Pairing -> Back/Cancel = `cancelPairing()` (nothing paired: back to Role; else Home). Success -> NameStep -> Home (baby: monitoring auto?) **[verify on device]**.
- Settings: Back on page -> list; Back on list -> where opened. Closes itself when monitoring ends (`CloseSettingsWhenMonitoringEnds` l.244).
- Monitor Back = move task to background, monitoring continues (`MonitorBackHandler` l.357). Never leaves the monitor. Only Stop leaves it.
- Gear is on: Role, Home, Baby monitor (unlocked only), Parent tool row. NOT on: pairing, name step, kiosk, alert screens, PlacesFull/Removed.

Parent monitor overlays (`ParentSheet` enum in `screens/ParentMonitorScreen.kt:~60`): ALERT_SETTING, SILENCE, MORE, PROBE (test alert), READINESS,
HELP, STOP (confirm), CHOOSE_OTHER (confirm), BANNERS (+N more), RENAME, MANAGE (places). Plus `InviteOverlay` when an invite is active.
Home dialogs: Rename, Forget one, Forget all, CapSheet. Baby dialogs: StopBabyDialog, Not-my-device forget confirm, UnlockBabyDialog (TalkBack only).

## 2. Screens

### 2.1 PermissionsScreen (`screens/PermissionsScreen.kt`, once before role)

Cards: Microphone, Camera, Notifications (SDK>=33), Full screen alert (>=34), Do-not-disturb access, Battery/background; each "Allow" + quiet "Later".
Device-name field. "Allow all" (primary, only while something is open) ; "Continue" (primary when all done, else secondary) always enabled.
**[J]** 6 rows + name + 2 global buttons = about 15 controls on the very first screen, before the user knows their role.

### 2.2 RoleScreen (`screens/RoleHomeScreens.kt`)

Title "Which device is this?", gear. Two 120 dp cards: "Baby device - Stays with the child and listens." / "Parent device - Stays with you and alerts you."
Hint "Set up the baby device first." + privacy line. State variants: none (shown only when no role and no connection).

### 2.3 HomeScreen (`RoleHomeScreens.kt`, `screens/HomeRoleCard.kt`, `ConnectionRow.kt`, `CapSheet.kt`)

Header app name + gear. One card per role ("As parent device", "As baby device"), paired role first, then default role.
Card: star "Favourite" (only if both roles paired; "Opens first" / "Open {role} first"; tapping the active star does nothing), role hint,
baby permission cards (mic missing hides start rows), list of saved connections, risky-default line (parent), cap line, add button
("Add baby device"/"Add another baby device"/"Add parent device"/"Add another parent device"; at cap opens CapSheet).
Row (>=64 dp, whole row = start): name, last used, "Manager" label, "connected, locked" note; pencil (rename), trash (forget confirm; hidden while that parent is connected),
parent row: kebab with "Connect automatically" checkbox; baby row: switch "May manage this baby device" + hint.
Bottom: "Forget all connections" (quiet, only if any paired) + privacy line.
**[J]** One tap on a row starts monitoring. No "Start" label anywhere; the row is the start button and also carries three edit buttons.

### 2.4 PairBabyScreen (QR, `screens/PairBabyScreen.kt`)

Status bar (connecting / parent found / connected / failed). QR 280 dp (dim by default), instruction, countdown "valid for mm:ss", Copy, Show text, Brighter,
privacy line, battery-safety text + charging tip, quiet Cancel. Expired/failed: QR dims, "New code" primary. Mic missing: no code, permission card.

### 2.5 PairParentScreen (scan, `screens/PairParentScreen.kt`)

Camera "why" text, scanner, connecting row. Camera denied: "Allow camera" + "Paste instead" (text field + submit). Errors: CAMERA_DENIED, NOT_OUR_CODE, EXPIRED,
KEY_MISMATCH, ALREADY_PAIRED, UNREACHABLE, INCOMPLETE_PASTE, NOT_ACCEPTED, each with text; "Try again", "OK". 4-digit check code card. Quiet Cancel.

### 2.6 NameStepScreen (`screens/NameStepScreen.kt`)

One name field, "Done". Shown after every pairing. No Back, no skip **[J]** (dead end by design, but a name is optional in effect).

### 2.7 BabyMonitorScreen, unlocked (`screens/BabyMonitorScreen.kt`)

Scrolling column, about 15 elements: header (link glyph, status text, gear); "Connected to {name}" + quiet "Not my device"; security banner; background-protection warning + "Fix";
"Pair again" (FAILED_NEEDS_USER); removal notice; **primary "Lock screen"** + "auto-lock in {n}s" (30 s idle); facts (Monitoring, parent listening, Parent, Last talk, battery);
Quiet-mode notes (+OK on restored); mic-silent card; mic level bar; secondary "Let another join"; destructive secondary "Stop monitoring" (-> confirm); hint
"To use this device as the parent device, stop monitoring and choose it on the start screen."
Variants: PEER_STOPPED ("parent stopped, waiting"), CONNECTING, FAILED, talk active (talk indicator).

### 2.8 BabyKioskScreen, locked (`screens/BabyKioskScreen.kt`)

Black. Always: top-edge mark (bar / dashed / pulsing), chip "Parent is monitoring" / "Waiting" / "Not monitoring", status line, battery attention, hint "Hold and slide up to unlock".
Short touch: dim panel for 6 s (connection, parent, last talk, battery, listening, quiet explainer). Unlock: hold 500 ms, slide up 140 dp, system unlock if over keyguard.
During talk: only talk indicator, no sound/haptics. Parent name hidden over keyguard.

### 2.9 ParentMonitorScreen (`screens/ParentMonitorScreen.kt`, `ParentMonitorParts.kt`, `ParentMonitorSheets.kt`, `DockWidgets.kt`, `common/MonitorWidgets.kt`)

Top to bottom (wide layout puts middle and dock side by side):

1. StatusBar (pinned): link state word, baby name, baby battery.
2. ToolRow: **alert chip** (text = current state sentence, e.g. "Alerts: screen, vibration, sound"; tap = ALERT_SETTING sheet), **moon** (cycles Off/On/Auto), **gear**.
3. Middle (scroll): "Monitoring {name}" ; cards in this order: restored, background-protection missing, 5-minute connection question ("Keep trying"/"Stop monitoring"), stale pairing hint,
   coach card (-> test), missed alert, removal notice, up to 2 banners (+N more -> BANNERS sheet), link lines, risky-setting card; hero headline (No contact / Sound since / Calm variants)
   - "monitoring for ..."; output lines; sound strip (60 bars); meta line (tap -> SILENCE sheet; "Quiet mode" / "Alerts tested {time}"); quiet explainer; other-parent line;
     connection actions ("This is the wrong connection", "Pair again", "Help reconnect", "Try now", alarm "I'm checking"); Manage places entry; Invite entry.
4. Dock (pinned): talk status line, pause snackbar with Undo, **Listen** (toggle, tap, 80 dp bar "Listen / Tap to hear the room", on: "Listening - tap to stop"),
   tiles: **Talk** (press and hold), **Pause noise alerts** (one tap = 10 min; label becomes "Paused"; tap while paused does nothing), **More**.
5. MORE sheet: path diagnostic, "Test alert", "Rename this", "Let another join" (connected), "Choose another" (only if auto-started), "Stop monitoring" (-> confirm).
6. Banner kinds, ranked (`ui-contract/.../Banners.kt`): Security, Mic silent, Readiness (worst item only), Baby battery low, Quiet-mode may disturb, Unit warning, Weak connection, Paused, Gentle alerts. Limit 2 shown.
7. PauseBanner: "Paused until {time}, or after {n} min of quiet", noise/quiet indicator, chips 5/10/30, "End pause".
8. SILENCE sheet: explains baby Quiet mode; button "Turn on Quiet mode" / "...fully" (asks baby to set DND); pending/failed notes.
9. PROBE sheet (test alert): INTRO -> RUNNING (~5 s) -> "heard and felt it?" Yes/No -> watch question (Yes/No/none). No -> READINESS sheet (cards with fix buttons).
10. HELP sheet: 3 steps. MANAGE: remove other parent devices (manager parents, max 3 changes a night).

### 2.10 Alert screens (`screens/AlertScreens.kt`, `LinkAlarmScreens.kt`, separate activity, Back disabled)

Noise alert: caps label by state ("Playing the room sound" / "This device is vibrating" / "No room sound: not connected" / "Alert stopped"),
headline "The child is making sound", clock counter "since hh:mm", sentence, live meter, then quiet controls: [claim "I'm going to the child" if offered], **Listen**,
**"Pause noise alerts"** (= pause 10 min and close), "Open GuardedSleep". Only after the sound stopped: **OK** (`alert_close`).
There is NO "Stop sound" and NO 30 min button in code (`AlertScreens.kt:213-224`, action slot only when `ended`). `parent-alerts` spec l.354: only Pause, Listen, a talk press or a claim count as reaction; otherwise alert keeps repeating.
Opening the app or unlocking is explicitly not a reaction.
Test alert: badge TEST, "Test alert received", "The baby device stayed silent.", OK -> opens app (then the Yes/No question waits in the PROBE sheet).
Link alarm: "{name} stopped monitoring" (OK / "OK, stop here too"), "Devices no longer paired" ("Pair again"), no-background ("Fix"), "Connected again" (OK / Stop), battery alert (OK).
Connection-loss escalation (not connected, level>=2): "I'm checking" -> "Sound off for {time}. We'll alert you again if it's still not connected."

### 2.11 Others

SetupScreen "Check this device's setup" (`screens/SetupScreen.kt`): rows MIC, BACKGROUND, SILENCE, NOTIFICATIONS, LOCK_SCREEN, DND_BYPASS + device-name + baby talk-back checklist + battery safety card + device check ("check again") + Continue.
PlacesFullScreen / RemovedScreen: one text, OK. InviteScreen: QR, countdown, Cancel, "{device} wants to join" with check code, Add / Decline.
ManagePlacesScreen: list of parent devices with Remove.

## 3. Click paths (taps counted from cold start of the app; system dialogs counted separately as "+N sys")

| Journey                          | Path                                                                                                                                                                                    | Taps                             |
| -------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------- |
| First start, baby                | Permissions: "Allow all" (+5-6 sys dialogs/settings pages) -> Continue -> Role "Baby device" -> QR shows automatically (waits for parent) -> after scan: Name step "Done" -> monitoring | 4 + sys; parent must also finish |
| First start, parent              | Permissions "Allow all" -> Continue -> Role "Parent device" -> scanner opens automatically -> scan -> (check code) -> Name "Done" -> Home -> tap baby row                               | 5-6 + sys                        |
| Night with saved pairing, parent | Open app -> Home -> tap baby row (or auto: "Connect automatically" starts without a tap, once per app start)                                                                            | 1 (0)                            |
| Night with saved pairing, baby   | Open app -> Home -> tap parent row (baby card) -> unlocked monitor -> "Lock screen" (or wait 30 s)                                                                                      | 2-3                              |
| Stop, parent                     | More -> Stop monitoring -> confirm                                                                                                                                                      | 3                                |
| Stop, baby                       | scroll down -> "Stop monitoring" -> confirm (kiosk first: slide-unlock, +1 gesture)                                                                                                     | 2 + unlock                       |
| React to noise alert             | Pause noise alerts (1; = pause 10 min, closes) or Listen (1; keeps alert screen) or claim; no stop button                                                                               | 1                                |
| Pause                            | dock tile 1 tap = 10 min; change length via banner chip (1 more); Undo (snackbar) ; End pause (banner)                                                                                  | 1 / 2                            |
| Resume                           | banner "End pause" (tap on dock tile does nothing)                                                                                                                                      | 1                                |
| Quiet baby phone (calls)         | meta line -> "Turn on Quiet mode" (or baby Settings -> Quiet mode switch)                                                                                                               | 2 / 4                            |
| Change sensitivity               | Baby only: gear (unlocked baby) -> Sound detection -> slider. Parent has no threshold control                                                                                           | 3                                |
| Alert style for tonight          | alert chip -> pick preset (sheet closes)                                                                                                                                                | 2                                |
| Alert style default              | gear -> Alerts -> "Default for each start" radio (risky: + confirm)                                                                                                                     | 3-4                              |
| Alert tone / volume              | gear -> Alerts -> radio / "Play" ; volume = slider "gain" on same page (plus system alarm volume, which this app cannot set)                                                            | 3                                |
| Vibration                        | no switch; it is a channel inside the preset or the Custom editor (alert chip -> Custom -> two selectors -> Apply)                                                                      | 4                                |
| Talk-back                        | hold Talk tile (disabled/explained if off on baby); enable on baby: gear -> Talk-back                                                                                                   | 0 (hold)                         |
| Talk-back settings (baby)        | gear -> Talk-back -> switch / volume / chime                                                                                                                                            | 3                                |
| Add second parent                | baby: "Let another join" (monitor) or Home "Add another parent device"; parent: More -> "Let another join"; QR invite from manager parent ("Invite a parent device" entry)              | 2-3                              |
| Forget one device                | Home -> trash on row -> confirm (not possible while it is connected; baby side: "Not my device" -> confirm)                                                                             | 2                                |
| Forget all                       | Home bottom "Forget all connections" -> confirm                                                                                                                                         | 2                                |
| Rename                           | Home pencil, or monitor More -> "Rename this"                                                                                                                                           | 2-3                              |
| Run test alert                   | More -> Test alert -> Run -> alert screen -> OK -> answer Yes/No -> watch Yes/No                                                                                                        | about 6                          |

Settings pages: Home/monitor gear (1) then the row (2): Alerts (parent), Display (parent), Sound detection / Quiet mode / Talk-back (baby),
Open at start, Check this device's setup (opens SetupScreen), Language, About, Advanced (+ warning dialog, 3), Developer (dev builds).

## 4. Settings tree (`screens/Settings*.kt`, `NightSettings.kt`, `AlarmToneScreen.kt`; state `SettingsState` in UiContract.kt)

Overview (`SettingsOverview.kt`): [project-server block] then "This device": role rows, common rows, device-name field (30 chars).

| Page                                                                                                                                               | Setting                                                                                                                         | Options / default                                                                                                                            | Role                                  |
| -------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| Alerts                                                                                                                                             | Default for each start                                                                                                          | Sound and vibration (default), Vibrate first/sound after 1 min, Screen and sound, Vibrate only, Screen only, Custom; risky ones need confirm | parent                                |
| Alerts                                                                                                                                             | Alarm tone                                                                                                                      | classic (default), low, beacon, rising, chime + Play                                                                                         | parent (this tone = connection alarm) |
| Alerts                                                                                                                                             | Alert output                                                                                                                    | System default (default) / Always on the speaker                                                                                             | parent                                |
| Alerts                                                                                                                                             | Gain                                                                                                                            | 25-150 % (default 100)                                                                                                                       | parent                                |
| Alerts                                                                                                                                             | Flash                                                                                                                           | off                                                                                                                                          | parent                                |
| Alerts                                                                                                                                             | Wearables                                                                                                                       | on                                                                                                                                           | parent                                |
| Alerts                                                                                                                                             | Gentle alerts after a pause                                                                                                     | switch on; window 5/10/20/30 min (10)                                                                                                        | parent                                |
| Alerts                                                                                                                                             | Adapt start volume                                                                                                              | off; needs special permission                                                                                                                | parent                                |
| Alerts                                                                                                                                             | Test alert button + last-test line                                                                                              |                                                                                                                                              | parent                                |
| Display                                                                                                                                            | Theme                                                                                                                           | Dark (default) / Light / System                                                                                                              | parent                                |
| Display                                                                                                                                            | Night mode                                                                                                                      | Off / On / Auto + from/to times                                                                                                              | parent                                |
| Sound detection                                                                                                                                    | Sensitivity slider (live mic bar)                                                                                               | threshold dB                                                                                                                                 | baby                                  |
| Sound detection                                                                                                                                    | Hold                                                                                                                            | choices in seconds (5) ; Audio tail (shown only if offered)                                                                                  | baby                                  |
| Quiet mode                                                                                                                                         | "Turn on Quiet mode while monitoring"                                                                                           | on                                                                                                                                           | baby                                  |
| Talk-back                                                                                                                                          | Switch (on), volume 10-70 %, "Play chime", chime switch (on)                                                                    | baby                                                                                                                                         |
| Open at start                                                                                                                                      | Start mode (Baby/Parent, only paired roles); "Connect automatically" (parent, per connection); Default connection (baby)        | both                                                                                                                                         |
| Check this device's setup                                                                                                                          | opens SetupScreen                                                                                                               | both                                                                                                                                         |
| Language                                                                                                                                           | system + ~20 endonyms                                                                                                           | both                                                                                                                                         |
| About                                                                                                                                              | version, font credit                                                                                                            | both                                                                                                                                         |
| Advanced (after warning)                                                                                                                           | signaling URLs list + add, only-same-Wi-Fi switch, TURN fields, heartbeat slider (10 s), Smart home (MQTT/webhook, own warning) | both (smart home parent)                                                                                                                     |
| Developer                                                                                                                                          | dev builds only                                                                                                                 |                                                                                                                                              |
| Not in Settings (on other screens): saved connections (Home), favourite role star (Home) AND "Open at start" mode (Settings): same decision twice; |
| alert setting for tonight (chip); pause length (banner); night toggle (moon on monitor) AND Display page.                                          |

## 5. Observations (my judgement)

**A. Muting / pausing: four concepts, no shared vocabulary.**

1. "Pause noise alerts" (parent, 10 min, ends early on quiet, "or after n min of quiet" copy), 2. "Quiet mode" (baby phone silences calls; asked from parent via meta line),
2. Listen on/off (room sound on the speaker), 4. night mode (screen look). Plus "Sound off for {time}" after "I'm checking" on a connection alarm (a fifth, timed mute).
   The word "pause" is also the muting action. After a pause ends because of quiet there is a "soft alert" window (gentle alerts), explained only in a banner and a Settings paragraph. This is the exact place where the owner's feeling originates: what happens after muting is not visible at the moment of tapping (snackbar "Noise alerts paused for 10 min" does not say what ends it early or what happens next).
   **B. Noise alert has no obvious off switch.** The doc promises "Stop sound"; code offers Pause (which silently becomes a 10 min mute) or Listen. Opening the app is not a reaction (spec l.354) so the tone repeats. The "OK" appears only when the noise already ended. **[J]** A tired parent expects "Stop" and gets "Pause noise alerts" (a different intent: "I'm handling it" vs "stop alerting for 10 min").
   **C. When audio plays is not stated at the control.** Room sound starts automatically after a 2 s tone in the sound channel (spec l.311) and ALSO via the manual Listen toggle; the alert screen label changes ("Playing the room sound" vs "This device is vibrating" vs "No room sound: not connected"). The preset choice (vibrate first / vibrate only) decides whether audio plays, but is set on a separate sheet/page (chip, Settings > Alerts) with the word "Alerts: screen, vibration, sound", not "room sound".
   **D. Same thing in two places.** Default role: Home star + Settings > Open at start. Auto-start connection: Home row kebab + Settings > Open at start. Night mode: moon + Display. Test alert: More sheet, Settings, coach card, readiness. Rename: Home pencil + More sheet. Device name: Settings + Setup + Permissions. "Let another join": baby screen, parent More, Home "Add another parent". Permissions: PermissionsScreen and SetupScreen cover almost the same list.
   **E. Controls without visible effect.** "May manage this baby device" switch (explains in hint, effect on a different device); star tap on active role does nothing; tapping Pause tile while paused does nothing (resume is in a banner); "Connect automatically" fires once per app start with no on-screen confirmation; hold time/tail settings with no preview of effect; Listen button disabled with sub-line only.
   **F. States with weak indication.** Baby unlocked/locked auto-lock after 30 s (hint shown, but easy to miss); Quiet mode status lives in the meta line (small text); Paused status only in banner (can be pushed out by 2-banner limit: PAUSED ranks below 7 others, so an active pause can fold into "+N more"); sensitivity has no live explanation of what a threshold means on the parent (parent cannot change it).
   **G. Dead ends / forced steps.** NameStep has no cancel; alert screens ignore Back; Settings is closed by the app when monitoring ends; pairing screens have no gear (cannot reach Settings/permissions mid-pairing); kiosk needs gesture only (no visible button).
   **H. Back behaviour is inconsistent.** Monitor: background. Pairing: cancel (and it discards). Alert: nothing. Settings page: list; list: origin. Name step: nothing.
   **I. High element counts.** Permissions (about 15), baby unlocked monitor (about 15, primary action "Lock screen", Stop at the bottom), parent monitor middle (up to 13 card kinds, 2 banners, 4 action buttons), Alerts settings page (about 12 controls in one scroll: the default picker + tones + output + gain + flash + wearables + gentle + adapt volume + test).
   **J. Stop is deep.** Parent: More -> Stop -> confirm (3 taps); baby: scroll to the bottom. Two different words "Not my device" / "wrong connection" / "Choose another" / "Forget" / "Stop" for related exits.
   **K. Docs mismatch.** `alpha-ux-flows.md` (Stop sound, Snooze 10/30) vs code (Pause only). `device-setup` spec mentions noise threshold in the flat Settings list for both roles; code puts Sound detection on the baby only.
   **L. Android vs web.** Web has 6 routes (`/`, `/baby/pair`, `/baby`, `/parent/pair`, `/parent`, `/settings`, `apps/web/src/lib/router.ts:22`), no Home screen (role screen = start; saved pairing only via "Remember this browser"), no saved-connection list, no star/auto-connect, Settings is one scroll with sections (theme, night, language, sound sensitivity on the parent too `SettingsScreen.svelte:379-391`, talk-back, alerts, about) instead of a list + pages. Web has 3 extra banner kinds (browser). The browser baby cannot be kiosk-locked by gesture the same way (`black-screen.test.ts`). **[J]** The two clients teach different mental models.
