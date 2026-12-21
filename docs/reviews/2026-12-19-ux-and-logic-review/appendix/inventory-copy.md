# Copy and vocabulary inventory (read-only audit)

Sources: `locales/en.json` (1019 strings, about 6480 words; flattened copy `scratchpad/en.tsv`, German `de.tsv` with 942 rows), `locales/critical.json`, `docs/concept/*`, `docs/reviews/*`, `docs/backlog.md`, archived `redesign-calm-ui`, specs `parent-alerts`, `link-supervision`. Key prefix `native.ui.` is abbreviated `u.`, `native.notif.` as `n.`. "Judgement" marks my opinion; everything else is read from the files.

## 1. Vocabulary table

### 1.1 The silence/pause family (the owner's main pain)

| Term (en / de)                                                             | Keys                                                                                                                                                                         | What it actually does                                                                                                                    | Duration / end                                                                                                                                           |
| -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| "Pause noise alerts" / "Alarme bei Geräuschen pausieren"; tile "Pausieren" | u.pause.button, u.pause.tile, u.pause.tilePaused, n.actionPause ("Pause 10 min")                                                                                             | Parent side. Stops NOISE alerts only; connection alarms keep running. Counts as a reaction.                                              | 10 min or earlier after 2 min of quiet (u.pause.bannerUntil "Paused until {time}, or after {minutes} min of quiet"). Undo 8 s (30 s with screen reader). |
| "Gentle alert after a pause" / "Sanfte Alarme"                             | u.softAlert.switch, u.softAlert.description (41 words), u.pause.bannerGentle                                                                                                 | If noise was within 13 s of the pause ending, a weaker alert starts: screen at once, tone and audio only after 20 s of loud time in 60 s | Until time shown                                                                                                                                         |
| "I'm checking" / "Ich schaue nach"                                         | u.linkAlarm.ack, n.actionChecking, u.linkAlarm.ackNote ("Sound off for {time}...")                                                                                           | Parent side. Silences CONNECTION alarm levels 2-3 for 5 min, then jumps to level 3.                                                      | 5 min                                                                                                                                                    |
| "I'm going to the child" / "Ich gehe zum Baby"; notif "I'm going"          | u.noiseAlert.claimAction, n.actionClaim, u.noiseAlert.claimDelivered                                                                                                         | Claim for NOISE alert, informs other parent device; counts as reaction                                                                   | Event end                                                                                                                                                |
| "Quiet mode" / "Ruhemodus"                                                 | u.setup.silence._, u.baby.silence._, u.silence.* (apply, applyFull, pending, failed, noAccess, manual, webUnknown)                                                           | Baby side phone Do Not Disturb so calls and messages stay silent. Parent can request it remotely. NOT a monitoring pause.                | Until monitoring stops                                                                                                                                   |
| "Do Not Disturb"                                                           | u.silence.manual, u.setup.silence.why, u.setup.deviceCheck.dndAccessMissing, u.banner.ready.dndOn.body, webScreens.baby.keepSilent                                           | Android system setting. Used on the baby side (Quiet mode) AND on the parent side (readiness banner "Alerts may be silenced").           | System                                                                                                                                                   |
| "Vibrate only" / alert preset                                              | u.alertSetting.* (6 presets), u.alertSetting.riskyTitle "No sound: you may sleep through it"                                                                                 | Parent side output preset: no sound channel                                                                                              | Until changed (no reset; backlog)                                                                                                                        |
| "Sound off", "No sound", "Silent mode", "muted"                            | u.linkAlarm.ackNote, u.link.noSound ("No sound from the baby device. Alerts still arrive."), u.banner.ready.silentMode.body, u.talk.msg.muted, u.setup.deviceCheck.micSilent | Five unrelated things: alarm acknowledged, baby mic delivers silence, parent phone ringer silent, baby cannot play talk-back sound       | varies                                                                                                                                                   |
| "Snooze"                                                                   | none in en.json (0 hits); used in `docs/concept/why-guardedsleep.md` ("snooze for 10 or 30 minutes that never silences connection warnings")                                 | Renamed to "Pause noise alerts" by redesign-calm-ui. Docs still say snooze and "10 or 30 min"; UI offers only 10 min.                    | doc drift                                                                                                                                                |
| "Mute"                                                                     | only as adjective in 3 strings (above)                                                                                                                                       | no mute action exists                                                                                                                    | -                                                                                                                                                        |

Judgement: the owner's phrase "Stummschalten" maps onto at least four separate mechanisms (Pause, I'm checking, Quiet mode, Vibrate only) with four different scopes and end rules. No single string says which alerts are affected.

### 1.2 Alert family

| Term                                                | Keys / examples                                                                                                                        | Refers to                                                                 | Note                                                                                 |
| --------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| "alert" (220 hits)                                  | u.noiseAlert._, u.alert._, u.alertSetting._, n.noise_, "Alerts: screen, vibration", "Alert level", "Extra loud alerts"                 | Mostly noise-triggered full-screen/notification/sound chain               | Also used for connection stages ("Can't reach ... alert" in u.connAlert.*)           |
| "alarm" (48 hits)                                   | u.linkAlarm._, u.connAlert._, n.publicTitle "GuardedSleep alarm", "Connection alarm tone", u.pause.* ("Alarm paused" label)            | Connection loss stages 2-3 loud sound; but also the noise alert in German | German "Alarm" translates BOTH alert and alarm (u.settings.group.alerts = "Alarme")  |
| "notification" (79 hits as `notif` incl. key names) | u.readiness.notificationsOff "Alerts are turned off for GuardedSleep"; u.readiness.fix.notifications "Turn on alerts"                  | Android notification permission                                           | UI words it "alerts", so permission and feature share a word                         |
| "warning" / "Warnings" channel                      | n.channel*, u.link.weak, "Security warning"                                                                                            | Android channel names and banners                                         |                                                                                      |
| "Notices" / "notes"                                 | n.channelInfoDesc "Quiet notes", banner list "Notices"                                                                                 | Low-priority information                                                  | three words for low priority: notice, note, info                                     |
| "Test alert" / "Testalarm"                          | u.probe.*, u.coach.test; de button "Testen" (en "Test alert")                                                                          | Sends a real test alert to this parent device                             | de button name differs from en                                                       |
| "Sound detected" / "Geräusch erkannt"               | n.noiseTitle                                                                                                                           | Noise notification title                                                  |                                                                                      |
| "level"                                             | u.parent.level.quiet/some/loud, u.baby.micLevel "Sound level here", "Alert level" (threshold line), "Loudest: {level}" (u.missed.some) | Loudness, also threshold                                                  | internal "level 0-3" is hidden in UI (good) but "level" means loudness AND threshold |
| "step"                                              | connAlert "first step", u.connAlert.cause.*.step                                                                                       | Troubleshooting action                                                    | internal volume "step 0-4" is not shown                                              |

### 1.3 Listening, audio, detection

| Term                                                              | Keys                                                                                                                     | Refers to                                                                                                                       |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| "Listen" / "Zuhören"                                              | u.listen.idle ("Tap to hear the room"), n.actionListen, u.talk.afterListen "Listening for {s} s · tap to keep listening" | Tap toggle for live room audio; counts as reaction; 60 min limit (docs)                                                         |
| "Room sound", "the child's own sound", "audio", "sound", "noise"  | u.listen._, u.alert._, u.settings.tail*                                                                                  | all used for the same microphone stream; "noise" = trigger, "sound" = playback, "audio" = stream                                |
| "Hold to talk"                                                    | u.talk.* , webScreens.talk.* (44 strings, most keys of any web group)                                                    | Push-to-talk to baby                                                                                                            |
| "Sensitivity" / "Empfindlichkeit"                                 | u.settings.sensitivity, u.monitor.alertLine "A sound above this line sends an alert"                                     | Detection threshold (inverted: More sensitive = lower threshold)                                                                |
| "Noise must last at least"                                        | u.settings.holdLabel, holdHintMoreAlerts "More alerts: even short sounds can raise an alert."                            | Hold time 1-15 s, default 5                                                                                                     |
| "Audio keeps running after the last sound"                        | u.settings.tailLabel, tailShort "Short, {seconds} s"                                                                     | Audio tail after trigger                                                                                                        |
| "Extra loud alerts: {percent}%"                                   | u.settings.gain                                                                                                          | Alert volume gain                                                                                                               |
| "Adapt alert volume to the room"                                  | u.adaptVolume.* (11 strings, 8 over 22 words)                                                                            | Auto alert volume by ambient level; needs microphone permission on the parent                                                   |
| "Night mode" / "Screen at night" / "Black screen" / "Lock screen" | u.settings.night._, u.kiosk._, webScreens.baby/guard                                                                     | Night mode = dim red UI theme (Ember); Black screen (web) and kiosk lock = baby device display. Three different night concepts. |

### 1.4 Roles, connection, places

| Term                                                                                 | Keys                                                                                                                                                             | Note                                                                                                                                                                                                     |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| "Baby device" / "Babygerät", "Parent device" / "Elterngerät"                         | 141 and 61 hits                                                                                                                                                  | Consistent in UI. Docs say "baby unit" (6 hits in en.json too). Also "this device", "this phone", "this computer" for the local one.                                                                     |
| "the child" (neutral) vs "baby"                                                      | u.noiseAlert.claimAction "I'm going to the child"; de "zum Baby"                                                                                                 | Redesign rule says "the child" (de unit uses "Baby"): not applied everywhere                                                                                                                             |
| "Monitoring" / "Überwachung läuft"; "Stop monitoring"                                | u.monitor.*, u.link.idle "Not monitoring"                                                                                                                        | Session state; also "Listen" is monitoring's sub-feature; "monitor" 92 hits                                                                                                                              |
| Status words                                                                         | u.status.*: Connected, Connecting, Reconnecting, Not connected yet, Can't reach, Couldn't connect, No connection, Still no connection, Stopped                   | 9 states; "Can't reach" vs "No connection" vs "Couldn't connect" nearly synonyms. Sub-lines: "Short drops are normal." / "Still trying. If it isn't back soon, this device vibrates and shows an alert." |
| "Connection" / "link"                                                                | u.connections.* (saved list), u.link.* (states), u.settings.connection*, "Connection check every {seconds} s" (heartbeat), 26 hits of `link` mostly in key names | "Connection" means saved pairing, live state and network path. UI strings avoid "link" except in `u.link.*` keys.                                                                                        |
| "Saved", "Forget", "Remove", "Pair again", "Stop"                                    | u.forget._, u.forgetAll._, u.link.pairAgain                                                                                                                      | Forget (pairing), Remove (parent from baby, `manage.*`), Stop (monitoring): three removal verbs                                                                                                          |
| "Manage places", "places full", "Manager"                                            | u.manage.* (about 20 strings, none in de.tsv), u.connections.manager*, u.parent.placesFull "Two other parent devices are using the baby device."                 | "Place" is a new word with no definition; "Manager" is a hidden role switch. Not translated to de yet (see 2.4).                                                                                         |
| "Invite a parent device"                                                             | u.invite.* (about 20 strings, none in de.tsv)                                                                                                                    |                                                                                                                                                                                                          |
| "Project server", "Connection server", "Relay server (TURN)", "mailbox", "signaling" | u.settings.signaling._, u.settings.turn._, webScreens.projectServer.*, u.connection.projectDisclosure                                                            | Four names for the same server family in Settings/Advanced. "Only same Wi-Fi or my own server" is the off switch.                                                                                        |
| "Readiness" / "Can alerts reach you?"                                                | u.readiness._, u.banner.ready._                                                                                                                                  | Checklist of parent phone state (volume, DND, notification permission, battery)                                                                                                                          |
| "Smart home", "Webhook", "MQTT"                                                      | u.settings.smartHome.*                                                                                                                                           | Advanced; 38 and 38 word strings                                                                                                                                                                         |

Synonym clusters to flag: (a) alert / alarm / warning / notification / notice; (b) pause / snooze / quiet / mute / silence / Do Not Disturb / sound off; (c) acknowledge: "I'm checking" / "I'm going" / "OK, I'll plug it in" (battery) / "OK" (restored notice); (d) noise / sound / audio / level; (e) device / phone / computer / unit; (f) server / mailbox / relay / project server.
Homonyms: "alert" (event vs feature vs chain), "level" (loudness vs threshold), "Quiet" (Quiet mode vs "quiet" meter label vs "min of quiet" in pause banner), "Test" (alert test vs microphone check vs connection test).

## 2. Explanatory copy audit

### 2.1 Totals

- 1019 strings, 6478 words; 85 strings with 15 or more words; 25 with 22 or more.
- By area: native.ui 804, native.notif 68, webScreens.talk 44, core 16.
- Word count by moment group (see section 3): setup baby 246 (41 keys), setup parent 380 (52), night start/monitor 436 (75), alert 154 (39), connection stages 729 (90), Settings 604 (126).

### 2.2 The 25 longest strings (en, word count)

41 u.softAlert.description · 38 u.wearables.help · 38 u.settings.smartHome.intro · 38 u.settings.smartHome.help · 34 webScreens.projectServer.disclosure · 34 u.connection.projectDisclosure · 31 u.adaptVolume.description · 29 u.setup.deviceCheck.roomNearThreshold · 29 u.adaptVolume.deniedHelp · 28 u.adaptVolume.androidDisclosure · 27 u.pair.error.expired · 27 u.adaptVolume.disclosure · 26 webScreens.projectServer.babyOnlyLocalHint · 26 u.setup.limits.body · 25 u.setup.safety.body · 25 u.forget.bodyBabySide · 25 u.connAlert.cause.lanUnreachable.more · 24 u.troubleshoot.askToJoin · 24 u.forget.bodyParentSide · 24 u.adaptVolume.notAllowed · 23 webScreens.settings.rememberBrowser.disclosure · 23 u.probe.body · 23 u.adaptVolume.revokeHelp · 22 u.projectServer.peerHint · 22 webScreens.laptop.reachHint.
Pattern: almost all are Settings, permission disclosures or advanced features. On the 3 am path the longest string is about 20 words (see 3.3). Exceptions on a setup path: u.setup.limits.body (26) and u.setup.safety.body (25), both shown to every baby device and both in critical.json.

### 2.3 Concepts with NO explanation anywhere in en.json (judgement from searching the key list)

- What Pause does NOT pause (connection alarms). Only `docs/concept/why-guardedsleep.md` says so; u.pause.* strings give duration only.
- Difference between Pause (parent, noise) and Quiet mode (baby, phone DND).
- What "I'm checking" does and that it ends after 5 min (only the ackNote after pressing; nothing before).
- What counts as a reaction / why an alert keeps repeating after you looked at it (only Pause, Listen, talk, claim).
- The volume ramp: the alert starts at audio step 0 and rises over about 90 s; no string tells the parent why sound is silent at first (adaptVolume.description touches a related feature).
- Vibration 4 s repeat versus sound stage; "Vibrate first, sound after 1 minute" is a preset name only.
- Event end rule (2 min quiet) is in the pause banner only.
- What "Place" / "Manager" mean (manage.* strings assume it).
- Sensitivity: only "More/Less sensitive" and the alert line caption; no sentence on how to pick a value; the calibration/sleep log is DEFERRED.
- Why the baby phone is silent (no siren by design) and that a switched-off parent phone cannot be alarmed. Review `ux-review-setup-and-error-states.md` F-1 and failure-model require this in onboarding; u.setup.limits.body covers part ("only alert you while this device is on and charged").
- Coach marks: u.coach.bar ("Green means you're monitoring. If it turns red or disappears, you are not."), coach.listen, coach.test, coach.runTest exist but `coachPending` is never set and `dismissCoach` is a no-op (backlog device-setup). So the only first-run explanation of the status bar is dead code.
- What the Test alert answer ("Yes"/"No") does: nothing (backlog parent-alerts, `LinkController.reportTestResult`).

### 2.4 Explanations that use technical terms

- Settings/Advanced: "Relay server (TURN)", "Connection check every {seconds} s" (heartbeat), "wss://", "Certificate fingerprint (SHA-256)", "100.64.0.0/10 (Tailscale)", "DHCP reservation" (u.connAlert.cause.lanUnreachable.step), "MQTT", "Home Assistant discovery", "Topic prefix", "mailbox".
- Troubleshooting on the alert path: u.connAlert.cause.lanUnreachable.* uses "DHCP reservation", "router", "flight mode"; the review jargon ban list (5.4) covers WebRTC/ICE/DTLS/IP/ports and these are not in it.
- Setup: "Device check" strings mention "No server could be reached", "mailbox" in deviceCheck.noMailboxReachable and "{host}: reachable".
- u.wearables.* (38 words) mentions "phone apps", "flash" and test steps.
- The UI-literal lint checks literals in code but does not check the jargon list; no lint for word budget except critical.json budgets (noiseTitle 50, noiseText 80, pause.button 60 characters).

### 2.5 Translation drift that affects meaning

- de.tsv lacks about 120 keys present in en (invite._, manage._, forget.bodyBabySide/ParentSide, pair.parent.checkCode*, connections.manager*, flash._, dev._, webScreens.role.*): newest multi-parent features have no German yet (critical keys excepted by generator rule).
- de address: formal "Sie" in about 163 strings, but informal "du/dein" in 5 (u.noiseAlert.claimDelivered "dass du gehst" on the alert path, smartHome.intro/warning.body, certificateChanged, outputFailed.body). Redesign rule: formal address.
- de `u.probe.button` "Testen" vs en "Test alert"; de `u.pause.tile` "Pausieren" vs en tile "Pause noise alerts"; de "Alarm" = alert + alarm. de `holdLabel` "Das Geräusch muss mindestens dauern:" has a trailing colon pattern the en lacks.
- pt mixes pt-PT and pt-BR (backlog i18n).

## 3. Reading load per moment (words, decisions)

Estimates from en.json strings that are visible on the path. A "decision" is a choice or permission the user must take before continuing.

### 3.1 First setup (both devices)

- Baby device: role choice, microphone permission, notifications, background monitoring/battery, Quiet mode access (DND), device check, safety and limits sheet, QR display. About 246 words in the setup groups (41 keys), plus permission explanations. Decisions: 5 to 6 permission/setup choices plus role. Longest: u.setup.limits.body 26 words, u.setup.safety.body 25, u.setup.silence.why (explains DND).
- Parent device: role, notifications permission, DND/lock-screen bypass, camera for QR, alert preset (alertSetting.* with 6 options), test alert (probe.body 23 words), limits. About 380 words in 52 keys. Decisions: 6 to 8 (permissions, preset, test, name/save).
- Pairing check: u.pair.parent.checkCode and checkCodeHint (19 words) require comparing a code: UX review 3.1 asked for no manual compare; spec still has it for the parent (judgement: check the pairing spec if this code step is mandatory).
- Settings Advanced are NOT part of setup (good), but the project server disclosure (34 words) shows during pairing/settings.

### 3.2 Start of a night

- Baby: Home with role tile, saved connection, start (one tap with default connection, UC-1). Banners: "Vibrate only" reminder line; kiosk status line; set-up confirmation 60 s. About 40 to 70 words visible.
- Parent: monitor screen: status bar, Listen tile, Pause tile, test, readiness banners (max 2 plus "+N more"). Banners by priority: security > mic silent > readiness > battery > weak connection > Pause > Vibrate only. A readiness banner text is 6 to 12 words each. Decisions: 0 if all green; 1 to 2 if banners appear.
- Group `home/monitor/coach/readiness/kiosk`: 436 words total, only about 60 on screen at once.

### 3.3 Alert at 3 am (noise)

- Full-screen template: label ("Your phone is vibrating" style), headline, counter, one sentence with next stage and clock time, "I'm going to the child" (filled), Pause, Listen. About 25 to 40 words.
- Notification: noise title/text up to 50 and 80 characters (critical budgets), actions "Listen", "Pause 10 min", "I'm going" (3 verbs).
- Decisions: 3 (go / listen / pause) on first sight; no explanation which one stops the escalation (only Pause, Listen, talk, claim do).
- The alert group (`noiseAlert/alert/pause/notif.noise|action`): 154 words total.

### 3.4 After pressing Pause or "I'm checking"

- Pause: banner "Paused until {time}, or after {minutes} min of quiet" (12 words), Undo 8 s, later optional "Gentle alerts until {time}" (7 words). Reading: about 20 words; decisions: 1 (Undo). Missing: what happens when the pause ends (only in Settings > softAlert.description, 41 words).
- I'm checking: "Alarm paused" label, "Sound off for {time}. We'll alert you again if it's still not connected." (15 words). Missing: the 5 min limit is a time but it is not called a limit; then loud level 3 returns with no pre-warning (backlog "Pre-warning before a pause ends" and "Turn sound back on now").
- Two different "sound off" screens with different semantics and clocks, so the user must remember which button they pressed.

### 3.5 Connection problem

- Stage strings (`connAlert.*`, `status.*`, `link.*`, `core.*`): 90 keys, 729 words in the group; per stage the visible set is about 25 to 45 words: label, headline, counter, next-stage sentence, cause line, first step, "more" step, "I'm checking", "Try now", "Stop monitoring".
- Cause cards: peerAbsent (line 5, step 10, more 11 words, forgottenStep 19), serverUnreachable (more 19), lanUnreachable (step 19, more 25). Each cause has 3 tiers (line / step / more) which is good structure; the long tier is the third.
- Decisions: acknowledge, try now, check baby device, stop monitoring, forget/pair again (4 to 5 choices).
- Timeline user must hold in mind: blue 0-20 s, orange 20 s, red full screen 1 min, loud 3 min (specs). The strings say the next stage by clock time, which helps.

## 4. What the project says about users

### 4.1 Personas and constraints

- `docs/concept/personas.md`: B "Alltags-Eltern" is default ("Most screens, defaults, and copy should assume B"); A "Festtags-Eltern" (events, hostile Wi-Fi: "Do not ask me to configure an 'advanced' tab. Do not show me technical mode names"); C "Hardware-Recycler" (old phones; wants honesty about suitability). B tolerates one glitch; a second in the same week leads to abandonment. B anti-expectations: no notification flood, stable config, role not changed behind their back. "Unified app: personas do not fork the UI."
- 3 am: "single-handed and not require eyes adapting to bright light" (personas.md). Vision: "Daily operation must be simple enough for a sleep-deprived parent at 3 AM" (`docs/concept/vision.md`).
- Use cases (`docs/concept/use-cases.md`, status PROPOSED/historic): UC-1 daily home: one-tap reconnect, "Default settings must 'just work' without entering Advanced"; UC-3 events: pre-departure test alarm, captive portal; UC-4 holiday hotspot.
- Core safety principle (`docs/concept/failure-model.md`, historical): "the parent is the one who must notice"; no siren on the baby unit; F-1 requires onboarding to say a switched-off parent phone cannot be alarmed.
- Product promise (`docs/concept/why-guardedsleep.md`): alerts pass silent/DND, escalation chain, missed-noise report, test alert, pause that never silences connection warnings, baby phone never makes sound, alert stays until room is quiet 2 min.

### 4.2 Stated UX principles

- UX review 2026-04-15 (`docs/reviews/ux-review-setup-and-error-states.md`, verdict NEEDS REWORK): technology stays invisible; 3 deliberate setup steps; error states are first-class; calming, actionable copy. Findings 1.1 and 1.2 role choice big buttons plain language; 3.1 no manual fingerprint compare; 4.1 user never picks network modes; 5.1 errors answer "what happened (one sentence), is my child safe, what should I do"; 5.2 escalating alarm; 5.3 dominant connection state colour; 5.4 jargon ban list (WebRTC, ICE, DTLS, IP, ports); 5.5 guided troubleshooting. Open next steps listed there: error-state catalogue, jargon ban list in doc conventions, clickable prototype (no evidence they were done).
- `redesign-calm-ui` (archived 2026-12-05, `openspec/changes/archive/2026-12-05-redesign-calm-ui/proposal.md`, design.md): calm status bar (green dot, coloured bar always means a change); plain-language stages; one full-screen alert template ("Pause"/"Listen" rule: "I'm checking" the only filled action on connection alerts); banner priority max 2; "the child" wording; durations in words ("1 min") in prose; formal German; "no level, link, peer or L0-L3 in the UI"; shapes plus words not hue only; 200 percent text must fit; targets at least 48 dp; reviewed by six roles in three rounds (parent at 3 AM, grandparent, colour-vision, accessibility, visual design, critical).
- Owner memory: "no L0-L3/tech terms in UI; neutral 'connecting', warn only after about 20 s".
- Persona doc says copy assumes B; web client label "while this page is open" for web parent (full-review-2026-11.md line 209).

### 4.3 Open UX findings and ideas (backlog `docs/backlog.md`, with lines)

- L55-59 Connection-status UI review (ADR-013 remainder): onboarding for indicator loss, network-mode banner ("Now on mobile data", "Local, no data leaves your network"), 30-day reminder of indicator-loss training, quality indicator good/medium/poor, user-facing diagnostics view.
- L43-47 Alert audio routing UX re-evaluation with real users (ADR-011).
- L150-175 parent-alerts section: name the claiming parent; configurable cool-down; opt-out of DND override; re-prompt the test alert after an update; louder reminders at vibrate stage; "Turn sound back on now" to end "I'm checking" early; 1 h pause option and reset "Vibrate only" next morning; pre-warning before a pause ends; named alert profiles; touching the alert screen ducks live audio; Test alert answer is a no-op; Settings > Test alert while not monitoring does nothing (should say "Connect to the baby device first").
- L175-189 device-setup: tell parent when the baby kiosk is unlocked; About/FAQ on hardware vs software monitors and range; tablet layouts; coach marks designed and never wired (owner must decide build or remove).
- L211-222 web-client: settings parity Android/web ("same sections, order and wording"); remember-browser hints.
- i18n: pt variant cleanup, translation feedback link. ui-appearance: auto night mode from light sensor.
- No user research and no usability test with real sleep-deprived users is mentioned anywhere I read; role "reviewers" in redesign-calm-ui were simulated perspectives, not users (judgement from the text: "six reviewer roles").

## 5. Competitors (per `docs/concept/competitive-analysis.md` only; status UNDER DISCUSSION)

- Commercial apps (Bibino, Baby Monitor 3G, Dormi, Cloud Baby Monitor, Annie, Luna): cloud-based, video, noise alerts, lullabies, multi-user.
- Dormi: "Intelligent Audio" auto-sensitivity, E2E encryption, WiFi Direct, multi-parent.
- Child Monitor (F-Droid): local only, no alerts, no reconnect.
- Lesson recorded: "All successful apps have very simple setup (3-4 steps maximum)"; avoid over-engineering.
- Hardware monitors (referred in why-guardedsleep, not in the analysis): a missing-signal light/beep when out of range; the classic contract the app copies.
- The file says nothing about how competitors word or handle pause/snooze, alert escalation, reconnect messaging or audio playback timing; no per-moment comparison exists in the repo. A competitor UX moment comparison needs outside research (not done here).

## 6. Observations (judgement, not fact)

1. One word, many scopes. The owner's "Stummschalten" has no single meaning in the app. Pause (noise only, 10 min or 2 min quiet, parent), I'm checking (connection only, 5 min, parent), Quiet mode (phone DND, baby), Vibrate only (preset, no end), "Sound off" (acknowledge note). Users build the model "I silenced the app" and then the other channel sounds, or they stay silent when they expected sound. The UI never states what is NOT covered.
2. Different acknowledge verbs per alert type. "I'm going to the child" (noise) and "I'm checking" (connection) are two answers to the same question, "I saw it". A tired user needs one verb with one effect; the effect difference (claim vs 5 min silence) is invisible.
3. The end of silence is a surprise. After Pause ends a "gentle" alert may begin; after "I'm checking" level 3 begins after 5 min. Neither has a pre-warning (backlog admits both). The explanation sits in Settings (softAlert.description, 41 words), where nobody reads it at 3 am.
4. Audio timing is unexplained. The noise alert ramps child audio from step 0 to 4 over about 90 s while vibration repeats every 4 s; Listen is a separate toggle. The parent sees none of the ramp. "When does the audio play" has no copy at all (only Listen tile and preset names). Likely cause of the "it's unclear when audio plays" feeling.
5. Explanation is placed where it is least needed. The longest strings (disclosures, Settings, Advanced) sit in calm moments; the high-stress paths hold short strings but no "why" or "what next after this". Two classes are missing: one-line "what this does and does not do" at the control, and a pre-sleep "how alerts work" card (three lines).
6. The first-run explanation is dead code. coach.bar and the other coach strings exist but are never shown (backlog). The status bar semantics ("Green means you're monitoring") are therefore taught nowhere except by experience.
7. Quiet mode is the baby's DND but sounds like an app silence. "Quiet mode" appears in Settings, the parent can turn it on remotely, and the readiness banner on the parent talks about "Do Not Disturb". Parent users may think "Quiet mode" silences alerts. Consider a name that says the target: "Baby phone silent" (judgement).
8. Overloaded base nouns. "alert" = event, chain, feature and permission ("Alerts are turned off for GuardedSleep"); "connection" = pairing, state, network path; "sound" = trigger, playback, and "No sound". German collapses alert and alarm into "Alarm".
9. Status vocabulary has nine labels. "Can't reach", "No connection", "Couldn't connect", "Still no connection" differ by tiny nuances that the colour/stage already carries; fewer words with one colour each would help.
10. Setting names that ask the user to think in system terms. "Noise must last at least", "Audio keeps running after the last sound", "Extra loud alerts: 120%", "Connection check every s" are implementation parameters. A presets approach (for example Sensitive / Normal / Calm) with the raw sliders under Advanced follows persona A ("do not ask me to configure an advanced tab").
11. Mixed registers. de has du next to Sie (alert path claimDelivered), en alternates "baby unit", "baby", "the child". Redesign rules exist; a lint for them does not (the literal lint covers code, not wording).
12. New multi-parent features (manage, invite, places, manager) introduced about 60 new strings with new nouns ("place", "manager", "places full") and no German yet; likely to need the same naming pass before they are translated.
13. Where the copy is already good (keep): stage sentences with clock time ("next stage at 03:12"), three-tier cause cards (line / step / more), banner cap of 2 plus "+N more", "the child" neutral wording, no L0-L3 in UI, durations in words, status dots plus shapes.
14. Docs drift to fix when the UX is redone: why-guardedsleep still says "snooze 10 or 30 min" and "baby unit"; ui-design.md rewrite from redesign-calm-ui is claimed; failure-model.md and use-cases.md are marked stale in full-review-2026-11.md (line 202).

## Appendix: handy counts

Hits in en.json: alert 220, connect 173, monitor 92, baby device 141, parent device 61, sound 70, noise 36, quiet 34, Quiet mode 20, Do Not Disturb 12, pause 25, listen 29, alarm 48, test 25, forget 22, notif 79 (incl. key names), snooze 0, mute 3. Word-length distribution inside u.settings.*: 126 keys, 604 words; two strings at 38 words, two at 19, one at 15.
