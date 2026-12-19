# parent-alerts Specification

## Purpose

Make sure the parent notices every noise event and every problem with the baby unit, even with the phone on silent or Do Not Disturb, and let the parent verify that alerts will work before relying on them. Migrated from ADR-005, ADR-011, ADR-018 §2 and `alpha-ux-flows.md` §3.7–§3.11, as built on Android.

## Requirements

### Requirement: Noise alert chain

When the baby unit reports a noise event and noise alerts are not paused, the parent unit SHALL run the active alert setting: the display channel always shows the alert (over the lock screen if allowed), the vibration channel vibrates, and the sound channel plays the warning tone, then the child's audio on the alarm stream. The child's audio SHALL be the alarm; there SHALL be no separate alarm ringtone.

#### Scenario: Phone locked in a pocket

- **WHEN** a noise event arrives while the parent phone is locked and the active setting is "Sound and vibration"
- **THEN** the phone vibrates, the full-screen alert appears over the lock screen, the warning tone plays and the child's audio follows

#### Scenario: Room sound label while not connected

- **WHEN** a noise alert runs with the sound channel on and the link to the baby device is not connected (for example after the baby device stopped monitoring)
- **THEN** the alert label says that no room sound plays because the device is not connected, and the sentence that the room sound is playing is not shown

### Requirement: Noise event lifecycle

While a noise event runs, the vibration channel SHALL repeat the noise vibration every 4 seconds once it has started. An event SHALL end when the level has been quiet for 2 minutes. New noise within 2 minutes after the last loud report SHALL continue that event (audio resumes at the volume step reached, one short vibration, no new full-screen alert; steps and tones advance only while a loud report is at most 13 s old); later noise SHALL start a new alert.

#### Scenario: Baby fusses again after a minute

- **WHEN** the noise stops at 45 s, the audio had reached volume step 2, and noise returns at 110 s
- **THEN** the same event continues, the audio resumes at step 2 with one short vibration, and no new full-screen alert appears

#### Scenario: A loud heartbeat extends the event

- **WHEN** the last loud report was at t = 0, the baby's heartbeat reports loud at t = 100 s, and noise is reported at t = 200 s
- **THEN** the event is still the same event (100 s since the last loud heartbeat) and continues with one short vibration and no full-screen alert

#### Scenario: A loud heartbeat during a talk does not extend the event (edge)

- **WHEN** the last loud report was at t = 0, a talk's noise pause is active, the baby's heartbeat reports loud at t = 100 s, and noise is reported at t = 130 s
- **THEN** the loud heartbeat is ignored, 130 s have passed since the last loud report, and the noise starts a new event with a full alert

#### Scenario: Noise just before the event ends

- **WHEN** the last loud report was at t = 0 and the next noise is reported at t = 119 999 ms
- **THEN** the event continues at the volume step reached, with exactly one short vibration and no full-screen alert

### Requirement: Silent mode and Do Not Disturb

Alert notification channels SHALL bypass Do Not Disturb once the user has granted the permission, and all alert audio SHALL use the alarm stream, which does not depend on the ringer mode. The app SHALL NOT change the device's ringer mode on the parent unit.

#### Scenario: Phone on silent

- **WHEN** the parent phone is on silent and a noise event arrives
- **THEN** the alert vibrates, shows and plays on the alarm stream at the alarm volume

#### Scenario: Alert channels bypass Do Not Disturb

- **WHEN** the app creates its noise and connection alert channels
- **THEN** both have importance HIGH, bypass Do Not Disturb, carry no channel sound and use the alarm audio usage

#### Scenario: Ringer mode untouched (failure)

- **WHEN** the ringer is on silent and a noise event and a connection alarm run on the parent phone
- **THEN** the ringer mode is still silent afterwards

### Requirement: Alert output and gain

The parent SHALL choose the alert output: "System default" (follows system routing, e.g. headphones; the default) or "Always on the phone speaker". Alert audio SHALL use the system alarm volume as its base level; an alert playback gain of 0 to 200 % (default 100 %) SHALL scale the highest volume step after decoding, the lower steps being fixed fractions of it; a value outside the range SHALL be limited to it.

#### Scenario: Headphones connected with "Speaker only"

- **WHEN** headphones are connected and the output is "Always on the phone speaker"
- **THEN** alert audio plays on the phone speaker

#### Scenario: Gain zero

- **WHEN** the gain is 0 % and a noise event arrives
- **THEN** every volume step plays at factor 0.0 and is not audible, while the screen, vibration and notification follow the setting as usual

#### Scenario: Gain outside the range

- **WHEN** the gain is set to 250 %, in a second case to -10 %, and in a third case to 100 %
- **THEN** the highest volume step plays at factor 2.0, at factor 0.0 and at factor 1.0 respectively

### Requirement: Test alert

The parent SHALL be able to run a test alert. The baby unit SHALL inject a digital test event into its alert pipeline and SHALL open the asking parent's link microphone only for a 3-second probe tone written into that audio stream, playing nothing on the baby phone. The parent SHALL run the active setting's noise alert labelled as a test, name that setting, compress every delay and volume step interval to 3 seconds, ask whether the user heard and felt it, and store the time of the last test.

#### Scenario: Test before going to bed

- **WHEN** the parent runs a test alert while connected
- **THEN** the parent phone runs the full alert marked as a test and shows "Test alert received", the parent hears 3 seconds of room audio together with the probe tone, and the baby phone stays silent

#### Scenario: Test with a vibrate-only setting

- **WHEN** the parent runs a test alert while the active setting is "Vibrate only"
- **THEN** the test sheet names "Vibrate only", the phone vibrates and shows the test confirmation, and no alert tone plays

#### Scenario: Test compresses the delays

- **WHEN** the parent runs a test alert while the active setting is "Vibrate first" with sound after 1 minute
- **THEN** the tone plays 3 s after the test starts and the test ends within 30 s

#### Scenario: Test on a locked phone

- **WHEN** the parent runs a test alert and locks the phone before it arrives
- **THEN** the test appears full screen over the lock screen like a real alert

#### Scenario: After the test

- **WHEN** a test alert has finished and the room stayed quiet
- **THEN** the monitor shows no "Sound detected" or "Sound at …" for the test, only that alerts were tested at that time

#### Scenario: Real sound during a test (failure guard)

- **WHEN** the baby unit detects a real sound while a test alert is shown
- **THEN** the parent raises the real noise alert as usual

#### Scenario: Test does not count as noise

- **WHEN** the parent runs a test alert in a quiet room
- **THEN** the baby unit raises no noise event and the probe tone does not move its noise level

### Requirement: Readiness check

The parent unit SHALL check at start, on resume, every 5 minutes and at once when a setting the check depends on changes, in this order of severity: notifications allowed, full-screen alerts allowed, alarm volume above zero, Do Not Disturb bypass granted, battery optimisation off, its own battery at least 20 % or charging, no headphones connected while the alert output is "System default", a test alert within the last 30 days. The worst failing item SHALL be shown with one way to fix it.

#### Scenario: Alarm volume at zero

- **WHEN** the parent's alarm volume is set to zero
- **THEN** the parent sees a readiness warning with a fix within 5 minutes

#### Scenario: Two items fail

- **WHEN** notifications are off and the parent's battery is at 15 %
- **THEN** the readiness banner names the notifications first, with the fix that opens the notification setting

#### Scenario: Headphones item fixed

- **WHEN** headphones are connected and the parent taps the fix on "Alerts will play in your headphones"
- **THEN** the alert output switches to "Always on the phone speaker" and the item disappears at once

### Requirement: Pause noise alerts

The parent SHALL pause noise alerts with one control, "Pause", on the alert screen and in the alert notification; one tap SHALL pause for 10 minutes. A pause SHALL turn the alert and the automatic listening off and SHALL count as a reaction to the running event. A pause started on the monitor while no event runs SHALL offer Undo for 8 seconds, and for at least 30 seconds while a screen reader is active.

#### Scenario: One tap pauses for 10 minutes

- **WHEN** a noise alert runs and the parent taps Pause at 00:00
- **THEN** audio and vibration stop, the alert screen gives way to the monitor, and the pause runs until 10:00

#### Scenario: Pause from the notification

- **WHEN** a noise alert runs on a locked phone and the parent taps Pause in the notification
- **THEN** the alert stops without unlocking the phone and the pause runs for 10 minutes

#### Scenario: Pause counts as a reaction

- **WHEN** the setting starts sound after 1 minute and the parent taps Pause at 20 s
- **THEN** the sound channel never starts for that event

#### Scenario: Pause from a running alert

- **WHEN** the parent pauses noise alerts from a running alert
- **THEN** no Undo is offered, because the pause has acknowledged that event

#### Scenario: Paused by mistake

- **WHEN** no noise event runs, the parent taps Pause on the monitor and then Undo 8 s after the pause started
- **THEN** the pause ends and noise alerts are active again, and at 9 s no Undo is offered

#### Scenario: Undo stays longer with a screen reader

- **WHEN** a screen reader is active and the parent pauses on the monitor
- **THEN** Undo is still offered 29 s after the pause started

#### Scenario: Pause ends while the child is still making sounds

- **WHEN** a 10-minute pause ends and the last loud report was at most 13 s earlier
- **THEN** a soft alert starts at once with screen and vibration, and the tone and audio follow only after 20 s of loud time within 60 s (requirement "Pause end time and expiry")

### Requirement: Baby battery warnings

The core SHALL report a low-battery warning once when the baby unit falls below 15 % while not charging, and again only after it was charging or back at 15 % or more. Battery warnings SHALL NOT be snoozable.

#### Scenario: Charger pulled out

- **WHEN** someone unplugs the charging baby phone during monitoring
- **THEN** the parent is told once that the baby unit is no longer charging

#### Scenario: Baby device never charged

- **WHEN** the baby unit runs on battery from the start of monitoring
- **THEN** the parent shows only the battery level, without a "no longer charging" notice

#### Scenario: Battery runs low on a device that never charged (failure)

- **WHEN** the baby unit falls below 15 % without ever charging
- **THEN** the low-battery warning appears as usual

### Requirement: Monitoring visibility without push services

While monitoring, the parent unit SHALL run a foreground service with a persistent notification, so a killed app is noticeable. When the system kills the app process during monitoring, the system SHALL restart the service, which SHALL resume monitoring from the stored pairing and show the notification again. In alpha the app SHALL NOT start monitoring by itself after a device reboot. Alerts SHALL NOT depend on a push service (no FCM or APNs).

#### Scenario: App killed by the system

- **WHEN** the system kills the parent app process during monitoring and restarts the service without an intent
- **THEN** the service resumes monitoring from the stored pairing and the persistent notification is shown again

#### Scenario: No start after a reboot

- **WHEN** the device reboots while the parent was monitoring
- **THEN** no boot receiver or boot permission exists, no service starts and no notification is shown until the parent starts monitoring

### Requirement: Alert settings apply live and per device

The alert output and the alert gain SHALL be stored on that parent device only, SHALL NOT be part of any pairing material, and a change SHALL apply to a running event at once.

#### Scenario: Gain changed during an event

- **WHEN** a noise event runs at a gain of 100 % and the parent sets 50 %
- **THEN** the playing audio changes to factor 0.5 at once and the event is not restarted

#### Scenario: Output stays on the device

- **WHEN** the parent sets the output to "Speaker only"
- **THEN** the choice is stored on this parent device, is not in the pairing record and is not sent to the baby unit

### Requirement: One end-of-event rule in the core

The Rust core SHALL own the one end-of-event rule, and the platform SHALL follow it without a rule of its own: an event ends when the level has been quiet for 2 minutes, and noise at or after that moment starts a new event.

#### Scenario: Noise after the event ended (failure)

- **WHEN** the last loud report was at t = 0 and noise is reported at t = 120 000 ms, or in a second case at t = 239 000 ms
- **THEN** in both cases a new event starts with a full-screen alert, audio and the repeating vibration, and it does not continue silently

### Requirement: Full-screen alert template

Every full-screen alert (noise, connection from level 2, baby battery critical) SHALL use one template: a label saying what the phone does, a headline, a counter or figure, one sentence on what happens next, and one filled action pinned while the body scrolls. Each kind SHALL keep a fixed dark palette; the red palettes (`alert`, `noConnection`, `loudAlarm`) SHALL be used only when the child cannot be heard. Sound and vibration stay as built.

#### Scenario: Large text

- **WHEN** the system text size is 200 % and a noise alert is shown
- **THEN** the body scrolls and the main action stays fully visible at the bottom

#### Scenario: Baby battery almost empty

- **WHEN** the baby device's battery falls below 5 %
- **THEN** the parent shows the alert template on the fixed amber palette, not on red

### Requirement: Banner priority on the monitor

The parent monitor SHALL order its banners as: security warning, microphone silent, readiness, baby battery low, baby device may ring (silence status), weak connection, noise alerts paused, gentle alerts. It SHALL show at most two banners and fold the rest into one "+N more" row that lists them. Each new banner of warning level or higher SHALL be announced once. The risky alert chip is not a banner.

#### Scenario: Four notices at once

- **WHEN** the microphone is silent, the alarm volume is zero, the baby battery is low and noise alerts are paused
- **THEN** the monitor shows the microphone and readiness banners and a "+2 more" row for the others

### Requirement: Readiness on the monitor

While monitoring, the parent monitor SHALL show the worst failing readiness item in its banner slot with a "Fix" action that opens the matching setting. When the alarm volume is above zero but below half, it SHALL show a hint to raise it, ranked below every failing item.

#### Scenario: Notifications switched off at night

- **WHEN** the parent turns notifications off while monitoring
- **THEN** within 5 minutes the monitor shows "Notifications are off" with "Fix"

### Requirement: Pause end time and expiry

A pause SHALL be stored as an end time that survives reconnects and app restarts. A pause SHALL end at the first of 2 minutes of quiet after the last loud report or the end of its duration. When the duration ends while a loud report is at most 13 s old, a soft alert SHALL start at once.

#### Scenario: Pause survives a restart

- **WHEN** the parent restarts the app during a pause
- **THEN** the pause still ends at its stored end time

#### Scenario: Expired pause after a restart (failure)

- **WHEN** the app restarts after the stored end time of a pause has passed
- **THEN** no pause is restored and the next noise starts the normal alert sequence

#### Scenario: Wall clock changes during a pause

- **WHEN** the phone clock is set back by 1 hour during a 10 minute pause
- **THEN** the pause still ends 10 minutes after it started

#### Scenario: Pause ends while noise continues

- **WHEN** a 10-minute pause reaches its end and the last loud report was 13 s earlier
- **THEN** a soft alert starts at once with screen and vibration, and the tone and audio follow after 20 s of loud time within 60 s

#### Scenario: Noise stopped 14 s before the pause ends

- **WHEN** a 10-minute pause reaches its end and the last loud report was 14 s earlier
- **THEN** the pause ends without an alert

#### Scenario: Pause ends after 2 minutes of quiet

- **WHEN** the parent paused during an event at 00:00 and the last loud report was at 01:00
- **THEN** the pause ends at 03:00 through quiet and noise alerts are active

#### Scenario: Duration ends in quiet

- **WHEN** a 10-minute pause runs with no noise
- **THEN** it ends at 10:00 without an alert

### Requirement: Alert sequence

At the start of the sound channel the parent unit SHALL play one warning tone of 2000 ms, and the child's audio SHALL start right after the tone. The screen SHALL stay on at normal brightness for the whole alert and the wake lock SHALL be released when the alert ends. The alert SHALL describe the sound as noise and SHALL NOT name a cause.

#### Scenario: Tone, then the nursery

- **WHEN** the threshold is crossed at 0 s with "Sound and vibration" and no pause
- **THEN** the screen shows the alert at 0 s, the warning tone plays until 2 s, and the child's audio starts at 2 s

#### Scenario: Screen stays on for the whole alert

- **WHEN** noise continues for 5 minutes
- **THEN** the alert screen stays on at normal brightness and visible the whole time

#### Scenario: Wake lock released at the alert end

- **WHEN** an alert ends or the parent pauses
- **THEN** the screen wake lock is released and the screen may turn off by the system timeout

### Requirement: Alert volume steps

The child's audio in an alert SHALL start at volume step 0, which is greater than zero and audible in a quiet bedroom, and SHALL rise by one step every 20 s up to step 4, the maximum, so that full volume is reached at the latest 90 s after the sound channel starts. The warning tone SHALL repeat at the start of every step until a reaction. The core SHALL decide the step; the platform SHALL map it to a gain.

#### Scenario: Volume rises every 20 s

- **WHEN** the sound channel starts at 0 s with "Sound and vibration"
- **THEN** the audio steps are 0 at 2 s (after the first tone), 1 at 20 s, 2 at 40 s, 3 at 60 s and 4 at 80 s, and it stays at 4

#### Scenario: Never silent at the start (failure)

- **WHEN** an alert starts the audio
- **THEN** the gain of step 0 is greater than zero and lower than that of step 1

#### Scenario: Full volume within 90 s of the sound

- **WHEN** the setting starts sound after 1 minute
- **THEN** step 4 is reached at 140 s, which is 80 s after the sound started

#### Scenario: Warning tone repeats at every step

- **WHEN** no reaction follows and the sound channel started at 0 s
- **THEN** the warning tone plays at 0 s, 20 s, 40 s, 60 s and 80 s, each for 2000 ms, and after each tone the audio continues at the step that started with it

### Requirement: Reaction to an alert

Only Pause, Listen, a talk press or a going-to-the-baby claim SHALL count as a reaction to a noise alert on the phone where it is made. Until a reaction or the end of the event, the alert SHALL continue its steps and repeat its tone, except that `noise_acked_elsewhere` for the event SHALL stop its tone and vibration until the claim ends (expiry, lapse, or a new event); it is no reaction there. Opening the app or unlocking the phone SHALL NOT be a reaction.

#### Scenario: Opening the app is no reaction (failure)

- **WHEN** an alert runs and the parent unlocks the phone and opens the app without tapping Pause, Listen or the claim
- **THEN** the steps and the repeating tone continue

#### Scenario: Parent talks to the crying child

- **WHEN** a noise alert is running and the parent presses the talk button
- **THEN** the event counts as acknowledged and no channel that has not started yet starts

#### Scenario: Other parent claimed

- **WHEN** parent A claims "I'm going to the baby" and parent B's alert for the same event is running
- **THEN** B's tone and vibration stop, B's screen alert and escalation level continue, and Listen stays one tap away

### Requirement: Alert presets

The parent SHALL choose one of five presets, and the display SHALL always be on with no delay: "Sound and vibration" (vibration and sound at once; built-in default), "Vibrate first" (vibration at once, sound after 1 minute), "Screen and sound" (sound at once, no vibration), "Vibrate only" (no sound) and "Screen only" (no sound, no vibration).

#### Scenario: Sound and vibration starts everything at once

- **WHEN** a noise alert starts with "Sound and vibration"
- **THEN** at 0 s the screen shows the alert, the phone vibrates and the tone plays, and the audio starts at 2 s

#### Scenario: Vibrate first, sound after 1 minute

- **WHEN** a noise alert starts with "Vibrate first"
- **THEN** screen and vibration start at 0 s, the tone plays at 60 s and the audio starts at 62 s at step 0

#### Scenario: Screen and sound without vibration

- **WHEN** a noise alert starts with "Screen and sound"
- **THEN** the screen shows the alert and the tone plays at 0 s, the audio starts at 2 s and the phone does not vibrate

#### Scenario: Vibrate only

- **WHEN** a noise alert starts with "Vibrate only"
- **THEN** the screen shows the alert and the phone vibrates at 0 s, and no tone and no audio play at any time

#### Scenario: Screen only

- **WHEN** a noise alert starts with "Screen only"
- **THEN** the screen shows the alert at 0 s and nothing vibrates or plays

### Requirement: Custom alert setting

"Custom" SHALL offer exactly two controls, Vibration and Sound, each with Off, Now, after 30 s or after 1 minute. At least one channel that is on SHALL start Now, and no delay SHALL exceed 1 minute. A channel SHALL start only while a loud report is at most 13 s old.

#### Scenario: Custom sound after 30 s

- **WHEN** a custom setting has vibration Now and sound after 30 s
- **THEN** screen and vibration start at 0 s, the tone plays at 30 s and the audio starts at 32 s

#### Scenario: Both delayed is refused (failure)

- **WHEN** the parent sets vibration after 30 s and sound after 1 minute
- **THEN** the setting cannot be saved until one channel is set to Now

#### Scenario: Delayed channel skipped after the noise stopped (failure)

- **WHEN** the sound channel is set to 1 minute and the noise stops at 20 s
- **THEN** at 60 s no tone plays and no audio starts

#### Scenario: No delay beyond 1 minute

- **WHEN** the parent opens the Sound control of "Custom"
- **THEN** the choices are Off, Now, after 30 s and after 1 minute

### Requirement: Default alert setting

The parent SHALL choose the default setting in Settings, and every start of monitoring SHALL use it. Choosing a risky default, which means any setting without sound, SHALL need an explicit confirmation that the phone will not make a sound.

#### Scenario: Default chosen in Settings

- **WHEN** the parent chooses "Screen and sound" as the default and starts monitoring on the next day
- **THEN** monitoring starts with "Screen and sound"

#### Scenario: Risky default needs confirmation

- **WHEN** the parent chooses "Vibrate only" as the default
- **THEN** the choice is kept only after the parent confirms that the phone will not make a sound, and otherwise the previous default stays

### Requirement: Risky setting warning

A setting without sound, meaning "Vibrate only", "Screen only" and a custom setting with sound off, SHALL be risky. Choosing a risky setting SHALL show a warning that the parent is assumed to be awake, once per setting and not at every start. A setting with sound on SHALL show no warning.

#### Scenario: Vibrate only warns

- **WHEN** the parent chooses "Vibrate only" for the first time
- **THEN** the warning is shown and the choice can still be made

#### Scenario: Custom with sound off warns

- **WHEN** the parent sets Sound to Off in "Custom"
- **THEN** the warning is shown

#### Scenario: Warning not repeated at the start (failure)

- **WHEN** the parent already saw the warning for "Screen only" and starts monitoring with it
- **THEN** no warning dialog appears

#### Scenario: Sound on shows nothing

- **WHEN** the parent chooses "Vibrate first"
- **THEN** no warning is shown

### Requirement: Alert state line and risky chip

The monitor SHALL always show the effect of the active setting in words, for example "Alerts: screen, vibration, sound". For a risky setting it SHALL also show a dismissable chip in the warning colours with one tap "Switch to {default, or Sound and vibration}". The dismiss SHALL be held in memory only, per session. The chip SHALL never be folded into "+N more".

#### Scenario: State line names the effect

- **WHEN** the parent monitors with "Vibrate first"
- **THEN** the monitor shows "Alerts: screen, vibration, sound after 1 min"

#### Scenario: Hint on the monitor, one tap to switch

- **WHEN** the parent monitors with "Vibrate only" and taps the chip "Switch to Sound and vibration"
- **THEN** "Sound and vibration" is active and the chip is gone

#### Scenario: Chip is never folded (failure)

- **WHEN** a risky setting is active and three banners are shown
- **THEN** the chip stays visible and is not part of the "+N more" row

#### Scenario: Chip in warning colours

- **WHEN** the parent monitors with "Vibrate only"
- **THEN** the chip shows in the warning colours with "Switch to Sound and vibration" and a dismiss button

#### Scenario: Dismiss hides the chip for the session

- **WHEN** the parent monitors with "Vibrate only" and taps dismiss on the chip
- **THEN** the chip is gone and "Vibrate only" stays active

#### Scenario: Chip returns at the next start

- **WHEN** the parent dismissed the chip, stops monitoring and starts again with "Vibrate only"
- **THEN** the chip shows again

#### Scenario: Chip returns after a switch back to a risky setting

- **WHEN** the parent dismissed the chip, switches to "Sound and vibration" and back to "Vibrate only" in the same session
- **THEN** the chip shows again in the warning colours

#### Scenario: Dismiss is never stored (failure)

- **WHEN** the parent dismissed the chip and the app process restarts while monitoring continues
- **THEN** no stored file holds the dismiss and alerts are unchanged

### Requirement: Quick alert switch

The parent SHALL switch the active setting from the monitor in at most 2 taps: the state chip, then a preset. The switch SHALL apply to a running event at once, with delays counted from the start of that event, and SHALL last for the running session only; the next start SHALL use the default setting.

#### Scenario: Two taps to Vibrate only

- **WHEN** the parent monitors with "Sound and vibration" and taps the state chip and then "Vibrate only"
- **THEN** "Vibrate only" is active

#### Scenario: Switch lasts for the session (failure)

- **WHEN** the parent switched to "Vibrate only", stops monitoring and starts again
- **THEN** the default setting is active

#### Scenario: Back to normal during an event

- **WHEN** "Vibrate only" is active, an event started at 0 s and the parent switches to "Sound and vibration" at 40 s
- **THEN** the tone plays at once and the audio starts at 42 s at step 0

### Requirement: Pause banner

While paused, the monitor SHALL state the rule once, in its status line with a clock time, such as "Paused until 03:40, or after 2 min of quiet"; the pause banner SHALL show the quiet noise indicator, the choices 5, 10 and 30 minutes and "End". Choosing a duration SHALL end the pause that many minutes after the tap; End SHALL end the pause at once. After a pause, a soft phase SHALL read "Gentle alerts until 03:50".

#### Scenario: Monitor view during a pause

- **WHEN** the parent pauses from the alert screen
- **THEN** the monitor shows the status, a quiet noise indicator with the level and the pause banner

#### Scenario: Banner sentence names the time

- **WHEN** the parent pauses at 03:30 for 10 minutes with 2 minutes of quiet as the other end
- **THEN** the status line reads "Paused until 03:40, or after 2 min of quiet"

#### Scenario: Banner changes the duration

- **WHEN** a 10-minute pause started at 00:00 and the parent picks 30 minutes at 04:00
- **THEN** the pause ends at 34:00

#### Scenario: Banner ends the pause

- **WHEN** the parent taps End in the pause banner
- **THEN** the pause ends at once and noise alerts are active

#### Scenario: Gentle alerts banner

- **WHEN** a pause ends and the core opens the gentle-alert window until 03:50, or the window is restored after a restart
- **THEN** the monitor shows the banner "Gentle alerts until 03:50" while the window is open, and no banner once it is closed

### Requirement: A pause that ends by itself is announced

When a pause ends for any reason but the parent's own End or Undo, or a lost connection, the parent phone SHALL give one short vibration, with no sound, and show "Alerts are on again" in place of the status line for 10 seconds. A noise alert that starts with the end SHALL add neither. With vibration off, only the note shows.

#### Scenario: A pause that ends by itself is announced

- **WHEN** a pause ends because its time ran out and no alert starts
- **THEN** the phone gives one short vibration and shows "Alerts are on again" for 10 seconds

#### Scenario: The parent's own End is not announced

- **WHEN** the parent taps End on the pause banner
- **THEN** the phone gives no vibration and shows no note

### Requirement: Pause is capped at 30 minutes

The core SHALL end a pause no later than 30 minutes after the moment of the input, whether the pause is started, changed or restored after a restart. A longer request or a later stored end time SHALL be shortened to that limit, and no value SHALL overflow the clock.

#### Scenario: An over-long request is capped

- **WHEN** a pause of 24 hours is requested at 1 s
- **THEN** the pause ends at 30 minutes and 1 s

#### Scenario: A restored end time far in the future is capped

- **WHEN** the stored pause end lies a year after the restart moment
- **THEN** the restored pause ends 30 minutes after the restart moment

#### Scenario: An extreme value does not overflow

- **WHEN** a pause is started, changed or restored with the largest possible number of milliseconds
- **THEN** the pause ends 30 minutes after the input and nothing overflows

### Requirement: Quiet rule after noise during a pause

For a pause started with no running event, the 2-minute quiet rule SHALL apply only after noise occurred during the pause.

#### Scenario: Quiet rule waits for noise

- **WHEN** a pause starts on the monitor at 00:00 with no event, stays silent until 02:00, noise lasts from 02:00 to 03:00 and then it is quiet
- **THEN** the pause is not ended by quiet before 02:00 and ends through quiet at 05:00

### Requirement: Pause breakthrough

While a pause runs, 60 s of loud time accumulated within 2 minutes SHALL end the pause and start a soft alert. Less SHALL leave the pause as it is.

#### Scenario: Loud for 60 s ends the pause

- **WHEN** a pause runs and the noise stays loud from 02:00 to 03:00
- **THEN** the pause ends at 03:00 and a soft alert starts

#### Scenario: Intermittent noise breaks through

- **WHEN** a pause runs and noise bursts of 20 s occur at 02:00, 02:40 and 03:20
- **THEN** the pause ends at 03:40 when 60 s of loud time have accumulated within 2 minutes and a soft alert starts

#### Scenario: Short noise keeps the pause

- **WHEN** a pause runs and the noise lasts 40 s
- **THEN** the pause continues and no alert starts

### Requirement: Missing data is not quiet

Missing reports from the baby unit SHALL NOT count as quiet. When the link is lost during a pause, the pause SHALL end and the connection alert SHALL apply.

#### Scenario: No reports are not quiet (failure)

- **WHEN** a pause ran after a noise event and the baby unit sends no reports for 3 minutes
- **THEN** the pause is not ended through quiet

#### Scenario: Link loss ends the pause (failure)

- **WHEN** the connection reaches level 1 during a pause
- **THEN** the pause ends and the connection status and alert apply as without a pause

### Requirement: Listen during a pause

Manual Listen SHALL stay available with one tap during a pause, SHALL NOT end the pause and SHALL NOT count as noise for the quiet rule.

#### Scenario: Listening while paused

- **WHEN** a pause runs from 00:00 and the parent taps Listen at 02:00
- **THEN** the audio plays at the listen level, the pause banner stays and the pause still ends at 10:00 or through quiet

### Requirement: Listen acknowledges a noise event

Listen SHALL acknowledge a running noise event: no channel that has not started yet starts, and the audio plays at the listen level instead of the alert steps.

#### Scenario: Listen before the delayed sound

- **WHEN** the setting starts sound after 1 minute and the parent taps Listen at 30 s
- **THEN** no tone plays at 60 s and the audio plays at the listen level

### Requirement: Soft alert window

For a window after a pause ended through quiet, a new noise alert SHALL be soft: display and vibration start at once; the warning tone and the audio start after 20 s of loud time accumulated within 60 s. The window SHALL default to 10 minutes, SHALL be configurable and SHALL be switchable off. A pause ended by End, Undo or the end of its duration in quiet SHALL NOT open the window.

#### Scenario: Leaving the room after a nap

- **WHEN** a pause ended through quiet at 00:00 and noise starts at 02:00 and continues
- **THEN** screen and vibration start at 02:00, the tone plays at 02:20 and the audio starts at 02:22 at step 0

#### Scenario: Short noise stays gentle

- **WHEN** a pause ended through quiet and the next noise lasts 15 s
- **THEN** screen and vibration run and no tone and no audio play at any time

#### Scenario: Bursts count together

- **WHEN** inside the window noise comes in bursts of 8 s at 02:00, 02:22 and 02:44
- **THEN** the tone plays at 02:48, when 20 s of loud time have accumulated within 60 s

#### Scenario: Window over

- **WHEN** a pause ended through quiet at 00:00 and noise starts at 10:01
- **THEN** the normal alert sequence runs and the tone plays at once

#### Scenario: Only a quiet end opens the window

- **WHEN** a pause ended through the end of its duration in quiet and noise starts 1 minute later
- **THEN** the normal alert sequence runs and the tone plays at once

#### Scenario: Delays never add up

- **WHEN** inside the window the setting has sound after 30 s and noise starts at 02:00 and continues
- **THEN** the tone plays at 02:30 and not at 02:50

#### Scenario: Window survives a restart

- **WHEN** the parent restarts the app inside the window
- **THEN** the window still ends at its stored end time

### Requirement: Soft alert setting

The parent SHALL be able to switch the soft alert off and choose the window from 5, 10 (default), 20 and 30 minutes. The setting SHALL explain what the soft alert does.

#### Scenario: Switched off

- **WHEN** the soft alert is off and a pause ended through quiet and noise starts 1 minute later
- **THEN** the normal alert sequence runs and the tone plays at once

#### Scenario: Window set to 5 minutes

- **WHEN** the window is 5 minutes, a pause ended through quiet at 00:00 and noise starts at 05:01
- **THEN** the normal alert sequence runs and the tone plays at once

### Requirement: Alert output follows the system route

The alert SHALL NOT force the phone speaker. On Android the state line SHALL name a non-phone output by its route type: headphones (wired headset or headphones type only), USB audio, or Bluetooth with the system device name. The app SHALL NOT call a Bluetooth output headphones. The device name SHALL appear on screen only. When the output disconnects, the audio SHALL fall back to the phone speaker and a hint SHALL name the type.

#### Scenario: Headphones are the output

- **WHEN** headphones are connected and the output is "System default"
- **THEN** the alert audio plays on them and the state line says "Alerts on headphones"

#### Scenario: Bluetooth speaker is named, not called headphones

- **WHEN** a Bluetooth speaker named "Kitchen Box" is connected and the output is "System default"
- **THEN** the state line says "Alerts on Bluetooth: Kitchen Box" and no text says headphones

#### Scenario: USB audio is the output

- **WHEN** a USB audio device is connected and the output is "System default"
- **THEN** the state line says "Alerts on USB audio"

#### Scenario: Headphones disconnect

- **WHEN** the headphones disconnect while monitoring
- **THEN** the alert audio plays on the phone speaker and a hint says "Headphones disconnected, alerts now on the phone speaker"

#### Scenario: Bluetooth disconnects

- **WHEN** the Bluetooth output disconnects while monitoring
- **THEN** the alert audio plays on the phone speaker and a hint says "Bluetooth disconnected, alerts now on the phone speaker"

#### Scenario: Device name stays out of logs and messages

- **WHEN** a simulation or gate run monitors with a Bluetooth device named "Kitchen Box"
- **THEN** the name appears in no log and in no message sent to the other device, and the canary scan passes

#### Scenario: Web makes no route claim

- **WHEN** the web client plays an alert
- **THEN** the state line names no output route

### Requirement: Readiness covers the alert path

The readiness check at start SHALL also report silent mode, Do Not Disturb, an alarm volume at or below 30 percent and a Bluetooth output, each with a way to fix it.

#### Scenario: Low alarm volume

- **WHEN** the parent starts monitoring with the alarm volume at 20 percent
- **THEN** the readiness check names the low alarm volume and offers to raise it

#### Scenario: Silent mode and Do Not Disturb

- **WHEN** the phone is on silent and Do Not Disturb is on
- **THEN** the readiness check lists both

#### Scenario: Bluetooth output at start

- **WHEN** the parent starts monitoring with a Bluetooth output connected and the output set to "System default"
- **THEN** the readiness check names the Bluetooth output and offers to change the alert output
- **AND** with the output set to "Always on the phone speaker" it does not

### Requirement: Missed alert notification

When an event ends without a reaction, the parent unit SHALL post a notification with the time, such as "Noise 03:02, no reaction".

#### Scenario: Unreacted event leaves a notification

- **WHEN** an event started at 03:02 and ended through quiet with no Pause and no Listen
- **THEN** a notification reads "Noise 03:02, no reaction"

#### Scenario: Reacted event leaves none

- **WHEN** the parent paused during the event
- **THEN** no missed alert notification is posted

### Requirement: Screen flash option

The parent SHALL be able to turn on a screen flash that accompanies alerts, for parents who cannot hear them. It SHALL also flash for fault alerts.

#### Scenario: Flash on an alert

- **WHEN** the screen flash is on and a noise alert starts
- **THEN** the screen flashes while the alert runs

### Requirement: Fault alerts stay on

Connection levels 1 to 3, a stopped baby unit and baby battery warnings SHALL behave the same whatever the alert setting, a pause or the soft alert window, and SHALL use all channels: screen, vibration and sound; readiness warnings SHALL be unaffected.

#### Scenario: Connection lost during a pause (failure)

- **WHEN** noise alerts are paused and the connection to the baby unit reaches level 3
- **THEN** the connection alarm sounds as without a pause

#### Scenario: Connection lost with a screen-only setting (failure)

- **WHEN** the active setting is "Screen only" and the connection reaches level 3
- **THEN** the audible alarm with Do Not Disturb bypass starts and the phone vibrates

#### Scenario: Baby battery critical during a pause (failure)

- **WHEN** noise alerts are paused and the baby unit's battery falls below 5 %
- **THEN** the battery alert is shown and sounds

### Requirement: Connection alarm tone

The parent device (Android and browser) SHALL let the user choose the connection alarm tone from five built-in, code-generated tones in Settings › Alerts, with today's tone as the default. Each tone SHALL have a soft tone for the "no connection" stage and for a baby device stopped on purpose, and a looping alarm for the alarm stage (`link-supervision`). The choice SHALL be stored on the parent device and SHALL NOT be part of any pairing material. Noise alerts SHALL stay unchanged.

#### Scenario: Choosing a tone

- **WHEN** the parent selects "Beacon" in the connection alarm tone picker and later the connection is lost for more than 3 minutes
- **THEN** the alarm stage loops the Beacon alarm, and the choice is still active after the app restarts

#### Scenario: Noise alert unchanged

- **WHEN** a noise event arrives with the alert style "Sound" and any connection alarm tone selected
- **THEN** the parent device plays the child's audio and no connection alarm tone

### Requirement: Connection alarm tone is never silent

The tone recipes and the resolution of a stored choice SHALL live in the core. Any unknown or unreadable stored value SHALL resolve to the default tone. There SHALL be no silent option and no system or user ringtone, and every tone SHALL meet a minimum loudness checked by tests.

#### Scenario: Broken stored value

- **WHEN** the stored tone id is unknown, for example after a downgrade
- **THEN** the parent device uses the default tone, and the picker shows the default as selected

#### Scenario: No silent choice

- **WHEN** the parent opens the connection alarm tone picker
- **THEN** it offers only the five tones, none of them silent, and no system ringtone

### Requirement: Connection alarm tone preview and test

Each tone SHALL be playable as a preview at reduced volume, and a "Test connection alarm" action SHALL play the chosen tone at full alarm volume on the alarm stream through the chosen alert output, and SHALL say so before it plays. The picker SHALL state that noise alerts still play the child's own sound. A real alert SHALL stop any preview or test at once.

#### Scenario: Preview at the real volume

- **WHEN** the parent taps "Test connection alarm"
- **THEN** the parent device plays the soft tone and then the alarm of the chosen tone on the alarm stream for about 8 seconds, and a Stop action ends it at once

#### Scenario: Real alert during a preview

- **WHEN** a noise event or a connection stage with sound starts while a preview or test plays
- **THEN** the preview or test stops at once and the alert sounds as specified

#### Scenario: Preview at night

- **WHEN** the parent taps the play button of "Low"
- **THEN** the Low soft tone and alarm play at reduced volume, and the button turns into Stop until the preview ends

### Requirement: Quick Settings tile status

The Android parent device SHALL offer a Quick Settings tile. While a parent session monitors, the tile SHALL be active and its subtitle SHALL show the connection state in plain words: "Connected" while the link is up, "Connecting" at level 1, "No connection" at level 2 or higher, and "Paused until" with the end time while a pause of noise alerts runs. Without a parent session the tile SHALL be unavailable with the subtitle "Not monitoring".

#### Scenario: Tile while connected

- **WHEN** the parent monitors and the link is up
- **THEN** the tile is active with the subtitle "Connected"

#### Scenario: Tile during an outage

- **WHEN** the link is at level 1, and later at level 2
- **THEN** the subtitle is "Connecting" at level 1 and "No connection" at level 2

#### Scenario: Tile during a pause

- **WHEN** a pause of noise alerts runs until 21:40
- **THEN** the subtitle is "Paused until 21:40"

#### Scenario: Tile without a parent session

- **WHEN** only the baby role runs, or the app does not monitor
- **THEN** the tile is unavailable with the subtitle "Not monitoring"

### Requirement: Pause from the Quick Settings tile

A tap on the tile while the parent monitors and no pause runs SHALL start the same 10-minute pause as Pause on the monitor, with the same Undo and the same end rules (quiet end, breakthrough, link loss). A tap during a pause SHALL open the app at the pause banner. On the lock screen a tap SHALL start no pause before the device is unlocked. Without a parent session a tap SHALL start nothing and SHALL open the app at Home.

#### Scenario: Tap pauses for 10 minutes

- **WHEN** the parent taps the tile at 21:30 while monitoring without a pause
- **THEN** a pause runs until 21:40 with Undo for 8 seconds (30 seconds with a screen reader), and the quiet end, breakthrough and link-loss rules apply

#### Scenario: Tap during a pause

- **WHEN** the parent taps the tile while a pause runs
- **THEN** the app opens at the pause banner, where the parent changes or ends the pause

#### Scenario: Tap on the lock screen

- **WHEN** the parent taps the tile while the device is locked
- **THEN** Android asks to unlock and no pause starts before the device is unlocked

#### Scenario: Tap without a parent session

- **WHEN** the parent taps the tile while no parent session runs
- **THEN** nothing starts and the app opens at Home

### Requirement: Going-to-the-baby claim

During a running noise alert and only while a second parent device is connected, the alert screen and the alert notification SHALL offer one tap, usable from the lock screen, to claim "I'm going to the baby". The claim SHALL stop the claimer's own alarm as a reaction does and SHALL be sent over the claimer's trusted link for the current event.

#### Scenario: Claim during an alert

- **WHEN** both parents are connected, both ring, and parent A taps the claim
- **THEN** A's alarm stops and a claim for the event id goes to the baby unit

#### Scenario: Single parent connected

- **WHEN** a noise alert runs and only one parent device is connected
- **THEN** neither the alert screen nor the notification offers the claim

#### Scenario: Claim from the lock screen

- **WHEN** the phone is locked and the parent taps the claim in the alert notification
- **THEN** the claim is made without unlocking the phone

### Requirement: Claim relay and expiry

The baby hub SHALL forward a claim for the current event to the other trusted parent links as `noise_acked_elsewhere`, which stops their tone and vibration and shows who is going to the baby and since when. The claim SHALL expire after `CLAIM_TTL_MS` (180000 ms) on the hub's clock; if the event still runs then, the other phone SHALL alert again as its next escalation step. A claim SHALL lapse at once when the claimer's link drops and never survives a hub restart.

#### Scenario: Other phone goes quiet

- **WHEN** parent A claims during an event
- **THEN** parent B's tone and vibration stop and B shows "<pairing name or 'The other parent device'> is going to the baby" with the time

#### Scenario: Claim expires while still loud

- **WHEN** a claim is 3 minutes old and the noise event is still running
- **THEN** parent B's phone alerts again as its next escalation step

#### Scenario: Claimer link drops

- **WHEN** parent A claimed and A's link drops 1 minute later
- **THEN** the claim lapses at once and B's alert resumes

#### Scenario: New event after a claim

- **WHEN** a new noise event starts after a claim
- **THEN** both parents are alerted normally

### Requirement: Limits of the claim

Only the claim SHALL send `noise_ack`; Listen and Pause SHALL NOT, and Pause stays private to its phone. A claim for an unknown or earlier event id SHALL be ignored. Connection and link-loss alarms and test alerts SHALL never be silenced through the other parent. The claimer SHALL see "delivered" or "not delivered" once the baby unit answers or fails to. The baby unit shows nothing of a claim.

#### Scenario: Pause is not shared

- **WHEN** parent A pauses noise alerts
- **THEN** parent B keeps receiving noise alerts and its alarm keeps ringing

#### Scenario: Listen is not a claim

- **WHEN** parent A taps Listen during an alert
- **THEN** no claim is sent and parent B keeps ringing

#### Scenario: Claim from before a baby restart is ignored

- **WHEN** a claim made before the baby unit restarted reaches it during a new event
- **THEN** it is ignored because its event id carries the earlier start's nonce

#### Scenario: Connection alarm stays

- **WHEN** parent B's link is down and parent A claims during a noise alert
- **THEN** B's connection alarm keeps escalating on B's phone

#### Scenario: Claim not delivered

- **WHEN** parent A taps the claim but it does not reach the other phone
- **THEN** A's screen shows "not delivered"

#### Scenario: Claim delivered

- **WHEN** the other phone received the claim
- **THEN** A's screen shows "delivered"

### Requirement: Readiness hint for a failing output

When an alert event to a smart home output (`alert-outputs`) has failed all its tries, the readiness list SHALL show a hint of the lowest priority, below every item that affects the parent device's own alert, until a later event or a test event to that output is delivered. The hint SHALL NOT raise a notification, a sound or a vibration.

#### Scenario: Failed output appears in the readiness list

- **WHEN** the first alert event after the webhook stops answering fails all 3 tries
- **THEN** the readiness list shows a low-priority hint for the smart home output, and no notification, sound or vibration follows

### Requirement: Paired devices never make a setting safer

A watch or other device that shows the parent device's notifications SHALL NOT change the risk of an alert setting, and the parent device SHALL alert exactly as specified whether such a device is connected, in range or absent.

#### Scenario: Vibrate only stays risky with a watch

- **WHEN** the active preset is "Vibrate only" and "Also alert on my watch and wearables" is on
- **THEN** the one-time warning, the state line and the risky chip appear exactly as with the setting off

#### Scenario: Watch out of range during an alert (failure)

- **WHEN** the notification bridge to the watch is unavailable while a noise alert runs
- **THEN** the parent device starts every alert channel on time, and nothing on it waits for or depends on the watch

### Requirement: Alerts on paired devices

The Android parent device SHALL offer the setting "Also alert on my watch and wearables", on by default. While on, the noise alert notification SHALL alert at its start and again every 20 s, at most 5 times per event and whatever the preset, until the parent reacts; the connection alarm notification SHALL alert again at escalation levels 2 and 3 (`link-supervision`). Both SHALL offer Pause and Listen. While off, alert notifications SHALL be local-only.

#### Scenario: Wrist alerted at every step

- **WHEN** the setting is on, the preset is "Sound and vibration" and a noise alert starts at t = 0
- **THEN** the noise notification is posted with alerting at t = 0, 20, 40, 60 and 80 s, and not again for this event

#### Scenario: Vibrate only alerts the wrist at the same steps

- **WHEN** the setting is on, the preset is "Vibrate only" and a noise alert starts at t = 0
- **THEN** the noise notification is posted with alerting at t = 0, 20, 40, 60 and 80 s, although no tone plays

#### Scenario: Vibrate first alerts the wrist before the sound

- **WHEN** the setting is on, the preset is "Vibrate first" and a noise alert starts at t = 0
- **THEN** the noise notification is posted with alerting at t = 0, 20, 40, 60 and 80 s, so the wrist is alerted before the tone at 60 s

#### Scenario: Reaction stops the wrist alerts

- **WHEN** the parent taps Listen at t = 30 s of a noise alert
- **THEN** the noise notification is not posted with alerting again for this event

#### Scenario: Connection alarm re-alerts per level

- **WHEN** the setting is on and the connection alarm reaches escalation level 2 and later level 3
- **THEN** the connection notification is posted with alerting at level 2 and again at level 3

#### Scenario: Pause from the watch (failure)

- **WHEN** the parent taps Pause in the noise notification on the watch at t = 30 s of a noise alert
- **THEN** the pause starts on the parent device exactly as a Pause on the phone during an alert, so it acknowledges the event and offers no Undo, the alert stops on the phone and on every paired device, and the notification is not posted with alerting again for this event

#### Scenario: Paired devices off keeps alerts on the phone (failure)

- **WHEN** "Also alert on my watch and wearables" is off and an alert notification is posted
- **THEN** it is posted local-only, and the parent device's own alert is unchanged

### Requirement: Alarm notification conventions

Every noise and connection alarm notification SHALL be posted with the alarm category, the highest importance and a lock-screen version without detail, so that apps and devices which follow phone notifications, and Android's flash notifications, can react. Local-only SHALL affect only bridging to other devices.

#### Scenario: Alert notification follows the alarm conventions

- **WHEN** a noise alert or a connection alarm notification is posted with the setting on
- **THEN** it has the alarm category, the highest importance, a lock-screen version without detail, and it is not local-only

#### Scenario: Phone apps still see alerts with the setting off (failure)

- **WHEN** the setting is off and an alert notification is posted
- **THEN** it is posted local-only and is still delivered to notification listeners on the parent device

### Requirement: Help text for paired and assistive devices

The setting SHALL have the help line "Does not affect Bluetooth headphones or hearing aids". Its help text SHALL say in plain words that watches and devices that follow phone notifications, such as bed shakers and light alarms, should react, SHALL name no product as tested, SHALL mention Android's flash notifications in one line, SHALL say that a test alert only shows whether the watch reacts at all, and SHALL say that apps on the phone still see alerts while the setting is off.

#### Scenario: Help text names no tested product

- **WHEN** the help text keys for the setting are read from `locales/en.json`
- **THEN** they name no product, mention flash notifications, say that a test alert only shows whether the watch reacts, and say that apps on the phone still see alerts while the setting is off

### Requirement: Bluetooth output named by its device name

Every Bluetooth output type, hearing aids and LE Audio devices included, SHALL count as Bluetooth for the route rules of `parent-alerts` and SHALL be named by its system device name; an empty name SHALL be shown as "Bluetooth device", and several devices with the same name (two hearing aids) SHALL be shown once. The app SHALL NOT call it a hearing aid or use a profile name.

#### Scenario: Hearing aids shown by their name

- **WHEN** hearing aids named "Phonak Audéo" (left and right) are connected and the output is "System default"
- **THEN** the state line says "Alerts on Bluetooth: Phonak Audéo" once, and no text says "hearing aid" or a profile name

#### Scenario: Bluetooth device without a name

- **WHEN** a Bluetooth output with an empty system name is connected and the output is "System default"
- **THEN** the state line says "Alerts on Bluetooth: Bluetooth device"

#### Scenario: Hearing aids start at the minimum step

- **WHEN** a noise alert's sound starts while hearing aids are the output, in loud surroundings
- **THEN** no ambient measurement is requested and the alert audio starts at the minimum step, as for every Bluetooth output

#### Scenario: Hearing aids disconnect during an alert (failure)

- **WHEN** the hearing aids disconnect while an alert plays on them at volume step 2
- **THEN** the audio continues on the phone speaker at step 2 and the hint says "Bluetooth disconnected, alerts now on the phone speaker"

### Requirement: Readiness warning for a Bluetooth output

The readiness warning for a connected Bluetooth output SHALL name it as above, say that alerts may be missed when it is off or not worn, and offer the fixes "Always on the phone speaker" and "Keep Bluetooth". "Keep Bluetooth" SHALL dismiss the warning for that device only.

#### Scenario: Readiness names the Bluetooth output

- **WHEN** a Bluetooth output named "Phonak Audéo" is connected and the output is "System default"
- **THEN** the readiness warning says "Alerts play on Bluetooth: Phonak Audéo. You may miss alerts when it is off or not worn." with the fixes "Always on the phone speaker" and "Keep Bluetooth"

#### Scenario: Keep Bluetooth dismisses the warning for that device only

- **WHEN** the parent chose "Keep Bluetooth" for "Phonak Audéo" and later connects earbuds named "Pixel Buds"
- **THEN** no readiness warning appears for "Phonak Audéo", and the warning appears for "Pixel Buds"

### Requirement: Test alert asks about paired devices

While the setting is on, the test alert sheet SHALL ask, after its question about hearing and feeling the alert, "Did your watch or other device react?" with "Yes", "No" and "I have no other device". "No" SHALL show the help text. The answer SHALL NOT be stored or change any setting.

#### Scenario: Test alert asks about the watch

- **WHEN** the setting is on and the parent has answered the test sheet's first question
- **THEN** the sheet asks "Did your watch or other device react?" with three answers; "No" shows the help text, and no setting changes

#### Scenario: No watch question with the setting off

- **WHEN** the setting is off and the parent finishes a test alert
- **THEN** the sheet does not ask about other devices

### Requirement: Alert start step follows the surroundings

When the sound channel of a new full noise alert starts on the phone speaker with the setting "Adapt start volume to surroundings" on, the parent core SHALL derive an ambient level from one measurement (the 20th percentile by nearest rank of its ten 100 ms frames) and start the alert audio at a step from it: the minimum step for a quiet room, higher steps for louder surroundings, never below the minimum step and never at the maximum step. Escalation SHALL continue from that step.

#### Scenario: Silent bedroom

- **WHEN** a noise alert starts in a silent bedroom and the ambient level is 0.002
- **THEN** the alert audio starts at the minimum step

#### Scenario: Party

- **WHEN** a noise alert starts at a party and the ambient level is 0.08
- **THEN** the alert audio starts 2 steps above the minimum step and rises from there

#### Scenario: Band edges

- **WHEN** the ambient level is 0.0099, 0.01, 0.0499, 0.05, 0.1499 and 0.15 in turn
- **THEN** the start step is 0, 1, 1, 2, 2 and 3 steps above the minimum step

#### Scenario: Very loud surroundings stay below the maximum

- **WHEN** the ambient level is 0.5 and the highest step is step 2
- **THEN** the alert audio starts at step 1, so the alert still has a step left to rise

#### Scenario: Single bang

- **WHEN** nine of the ten measured frames are 0.002 and one frame is 0.9
- **THEN** the ambient level is 0.002 and the alert audio starts at the minimum step

### Requirement: Fixed start level without a usable measurement

When the measurement is off, not allowed, silent (all frames below 1e-6, or all frames equal), invalid or not answered within 1 500 ms of the measure request (sent when the sound channel is due), the parent core SHALL start the alert audio at the fixed start level, a setting that defaults to the minimum step, is never below it and at most the maximum step. The alert SHALL NOT wait longer than 1 500 ms for a measurement, and a later answer SHALL be ignored.

#### Scenario: Microphone permission denied (failure)

- **WHEN** the setting is on, the microphone permission is not granted and an alert starts
- **THEN** no measurement is attempted and the alert audio starts at the fixed start level without delay

#### Scenario: Capture silenced by the system (failure)

- **WHEN** all ten measured frames are 0.0, or all are 1e-7
- **THEN** the measurement counts as unavailable and the alert audio starts at the fixed start level

#### Scenario: Constant frames (failure)

- **WHEN** all ten measured frames are 0.01
- **THEN** the measurement counts as unavailable, because a live microphone never gives a variance of 0, and the alert audio starts at the fixed start level

#### Scenario: Quiet room is not silence

- **WHEN** nine measured frames are 1e-6 and one is 2e-6
- **THEN** the ambient level is 1e-6 and the alert audio starts at the minimum step

#### Scenario: Measurement too late (failure)

- **WHEN** the platform answers 1 499 ms after the alert start, and in another alert only at 1 501 ms
- **THEN** the first answer is used, and in the second alert the audio starts at the fixed start level at 1 500 ms and the late answer is ignored

#### Scenario: Invalid frames (failure)

- **WHEN** the answer holds a NaN, a negative value, a value above 1.0 or fewer than 5 frames
- **THEN** the measurement counts as unavailable and the alert audio starts at the fixed start level

#### Scenario: Manual start level

- **WHEN** the fixed start level is step 2 and the measurement is off
- **THEN** the alert audio starts at step 2

### Requirement: Measure before the parent's own sound

The parent core SHALL request the measurement when the sound channel of a new alert is due, before the warning tone and the audio, so the parent's own speaker is not measured. It SHALL NOT measure when sound is off, when parent audio is already playing, when the output route is not the phone speaker, or when an event continues under the 2-minute quiet rule. Vibration and the screen SHALL NOT wait for it.

#### Scenario: Measure before the tone

- **WHEN** an alert starts with the setting on
- **THEN** the measurement is requested first, the warning tone and the audio follow its answer or the timeout, and vibration and the screen start at once

#### Scenario: Sound after a delay

- **WHEN** the preset is "Vibrate first" and an alert starts
- **THEN** screen and vibration start at once without a measurement, and the measurement is requested at 60 s when the sound is due

#### Scenario: Sound is off

- **WHEN** sound is off and an alert starts
- **THEN** the microphone is not opened

#### Scenario: Already listening

- **WHEN** an alert starts while the parent is listening and audio is playing
- **THEN** no measurement is requested and the playing level is kept

#### Scenario: Headphones connected

- **WHEN** the sound of an alert starts while the output route is headphones (wired) or Bluetooth
- **THEN** no measurement is requested and the alert audio starts at the minimum step

#### Scenario: Event continues

- **WHEN** noise returns within 2 minutes after an event ended
- **THEN** the same event continues and no new measurement is requested

### Requirement: Adapted start keeps the safety net

An adapted start step SHALL NOT delay the safety net: full volume SHALL still be reached at the latest 90 s after the sound channel starts, a higher start step SHALL reach full volume no later than the minimum step would, and the warning tone SHALL repeat at every step until a reaction without a new measurement.

#### Scenario: Adapted start reaches full volume sooner

- **WHEN** the alert audio starts at step 2 with steps 0 to 4 at the 20 s marks after the sound starts
- **THEN** step 3 follows at 20 s and full volume at 40 s, while from the minimum step full volume would come at 80 s

#### Scenario: Tone repeats at the step level

- **WHEN** the step rises while the parent has not reacted
- **THEN** the warning tone repeats at the level of that step and no measurement is requested

### Requirement: Measured loudness stays local

The ambient level and the raw frame values SHALL be held only in memory until the alert event ends. No audio SHALL be recorded or stored, and neither SHALL appear in any message (none goes to the baby unit), log line, notification, stored file, saved state or pairing material. The acknowledgement of a noise message SHALL be sent on receipt, not after the measurement.

#### Scenario: Level never leaves the device (failure)

- **WHEN** a simulated alert runs with a known ambient level and known raw frames
- **THEN** neither the level nor any frame value appears in any outgoing message, log line, notification text or stored file in any encoding

#### Scenario: Level is dropped with the event

- **WHEN** the alert event has ended and a new alert starts
- **THEN** the old level is gone and a new measurement is requested

#### Scenario: Acknowledgement not delayed by the measurement

- **WHEN** a noise message arrives and a measurement follows
- **THEN** the acknowledgement leaves at receipt, at the same time as without the setting

### Requirement: The measurer holds nothing

The platform measurer SHALL hold only the ten frame values, SHALL use no log, file or MediaRecorder, SHALL be the only `AudioRecord` user for the room measurement (talk-back keeps its own; no measurement while a talk holds the microphone), and SHALL be reachable only from the core's measure request: no exported component, intent or IPC SHALL start it. The band SHALL reach the contract model only for the test alert sheet, SHALL NOT enter saved state and SHALL be cleared when the sheet closes.

#### Scenario: Measurer holds ten values

- **WHEN** the measurer source and the manifest are checked
- **THEN** no log, file, MediaRecorder or second `AudioRecord` use exists, only ten floats are held, and no exported component can start it

#### Scenario: Band cleared with the sheet

- **WHEN** the test alert sheet closes or the screen is rotated
- **THEN** the band is not in saved state and is gone from the contract model once the sheet is closed

### Requirement: Adaptation setting and disclosure

The setting "Adapt start volume to surroundings" SHALL be off by default and stored on the parent device only, never in pairing material, a preset, Custom or the session-only quick switch. Turning it on SHALL show a disclosure: the phone listens to the room for about 1 s when sound starts, keeps no sound, the microphone indicator shows for that second and the system privacy dashboard logs it. It SHALL request the permission then, never during an alert, offer the setting once and never nag.

#### Scenario: Turn on without permission

- **WHEN** the parent turns the setting on and the microphone permission is missing
- **THEN** the disclosure is shown and the permission is requested, and a refusal leaves the setting off with a note

#### Scenario: Do not ask again

- **WHEN** the parent refuses with "Don't ask again"
- **THEN** the setting is off and shows a note with a link to the system settings, and the app asks no more

#### Scenario: Offered once

- **WHEN** the parent dismisses the offer on the test alert sheet
- **THEN** the offer does not appear again

#### Scenario: Turn off

- **WHEN** the setting is off and an alert starts
- **THEN** the microphone is not opened

#### Scenario: Permission revoked later (failure)

- **WHEN** the setting is on, the permission is revoked in the system settings and an alert starts
- **THEN** the alert audio starts at the fixed start level and the setting shows that the microphone is not allowed

### Requirement: Test alert names the start volume

The test alert SHALL run the measurement when the setting is on and the sheet SHALL name the start volume it chose in words, one per band of the ambient level (below 0.01 quiet, below 0.05 normal, below 0.15 loud, otherwise very loud), say that the start volume is fixed when the setting is off, or say that the microphone is not working when capture was silent or constant, never "quiet".

#### Scenario: Test shows the start volume

- **WHEN** the parent runs a test alert with the setting on and an ambient level of 0.08
- **THEN** the sheet says the alert would start at the "loud" volume

#### Scenario: Test shows capture not working (failure)

- **WHEN** the parent runs a test alert and all measured frames are 1e-7
- **THEN** the sheet says the microphone is not working and does not call the room quiet

#### Scenario: Test with the setting off

- **WHEN** the parent runs a test alert with the setting off
- **THEN** the sheet says the start volume is fixed

### Requirement: Measurement requests are limited

The core SHALL emit `measure_ambient` at most once per alert event and at most once per 60 s overall, SHALL NOT emit it for a duplicate or replayed noise message (the replay state of `signaling-mailboxes` "Replay state per run" drops those) or for a soft start, and a test alert SHALL count against the 60 s.

#### Scenario: Test alert counts against the limit

- **WHEN** the parent runs a test alert that measures and runs a second one within 60 s
- **THEN** the second test emits no request

#### Scenario: One request per event

- **WHEN** an event has had its measurement and noise messages keep arriving
- **THEN** no second request is emitted for that event

#### Scenario: Sixty seconds between requests

- **WHEN** a request was emitted and a new event starts 59 s later, and in another run at 60 s
- **THEN** the first uses the fixed start level without a request and the second emits a request

#### Scenario: Replayed noise message (failure)

- **WHEN** a captured noise message is resent within the run
- **THEN** it is dropped, no event starts and no request is emitted

#### Scenario: Soft start never measures

- **WHEN** a soft start begins its sound (soft re-arm, breakthrough, or a pause ending with noise)
- **THEN** the alert audio starts at the minimum step and no request is emitted

### Requirement: Platform accepts only a bounded measure request

The platform SHALL accept a measure request only while the core's alert-in-flight state is set, SHALL use a fixed window of 1 000 ms and ignore `window_ms`, SHALL drop a request while one is open, and SHALL check the audio route before opening the microphone so a Bluetooth headset is not switched to the call profile. While the audio mode is in a call or in communication it SHALL answer unavailable without opening the microphone, request no audio focus and change no mode.

#### Scenario: No measurement during a call

- **WHEN** a measure request arrives while the phone is in a call
- **THEN** the platform opens no microphone and answers unavailable, so the alert starts at the fixed start level

#### Scenario: Request without an alert (failure)

- **WHEN** a measure request arrives while no alert is in flight
- **THEN** the platform opens no microphone

#### Scenario: Second request while one is open (failure)

- **WHEN** a second request arrives during a running measurement
- **THEN** it is dropped and one measurement answers

#### Scenario: Window is fixed

- **WHEN** a request carries a window of 60 000 ms
- **THEN** the capture lasts 1 000 ms

#### Scenario: Route checked first

- **WHEN** a Bluetooth headset is the output route and a request arrives
- **THEN** the route is seen before any capture and no capture opens

### Requirement: Local user only for the test alert measurement

The measurement of a test alert SHALL start only from the local user's action on the parent device. A test event that arrives from the baby unit SHALL run the alert chain without measuring.

#### Scenario: Test alert from outside (failure)

- **WHEN** the baby unit injects a test event
- **THEN** the alert chain runs at the fixed start level and no measurement is requested

### Requirement: Service type follows setting and permission

The parent monitoring service SHALL start with foreground-service type `microphone` only while the setting is on and `RECORD_AUDIO` is granted at that moment, and otherwise without the type and with the fixed start level. It SHALL re-evaluate the type at every start and restart after a later grant or when the setting is turned off.

#### Scenario: Service type follows setting and permission

- **WHEN** the service starts with the setting on and the permission granted, and in another start with the permission missing
- **THEN** the first has type `microphone` and the second starts without it and does not fail

#### Scenario: Permission granted later

- **WHEN** the permission is granted while the service runs without the type
- **THEN** the service restarts with the type

#### Scenario: Setting turned off while running

- **WHEN** the setting is turned off while the service runs with the type
- **THEN** the service restarts without the type

#### Scenario: Restart deferred during alert

- **WHEN** the setting or the permission changes while an alert is in flight
- **THEN** the service restart waits until the event ends and the alert is never interrupted

#### Scenario: Type refused, monitoring continues (failure)

- **WHEN** the service start with type `microphone` throws
- **THEN** the service starts without the type, the fixed start level applies and monitoring continues, and a system-started service counts as "no type" until the next foreground start

### Requirement: Test alert chain

The baby unit SHALL inject a digital test event into its alert pipeline without playing anything on the baby phone (apart from the probe tone in the asking parent's link audio), and the parent SHALL run the noise alert of the active setting through the same notification channel, full-screen path and audio route as a real alert, name that setting, then ask whether the user heard and felt it.

#### Scenario: Test chain through the real path

- **WHEN** the parent runs a test alert
- **THEN** the baby unit injects a digital test event without playing anything, and the parent runs the noise alert of the active setting through the real notification channel, full-screen path and audio route, names that setting and asks whether the user heard and felt it

### Requirement: Test alert is not a detected sound

Only the copy and the bookkeeping SHALL differ: the parent SHALL present the test as a confirmation ("Test alert received"), never as the child making sound, and the test SHALL NOT be shown as a detected sound, SHALL NOT start or join a noise event and SHALL NOT appear as the last sound.

#### Scenario: Test presented as a confirmation

- **WHEN** a test alert arrives
- **THEN** the parent shows "Test alert received", not a detected sound, and the test does not start or join a noise event

### Requirement: Critical and not-charging battery warnings

The core SHALL report a critical warning below 5 % regardless of charging, and SHALL report once when the baby unit stops charging during monitoring after it was charging.

#### Scenario: Critical battery while charging

- **WHEN** the baby unit falls below 5 % while charging
- **THEN** the core reports the critical warning

### Requirement: Parent battery indicator

The parent SHALL show the baby unit's battery as one indicator (the level, with a charging mark only while it charges) and SHALL NOT show a separate permanent "not charging" notice.

#### Scenario: Single battery indicator

- **WHEN** the baby unit charges
- **THEN** the parent shows one battery indicator with a charging mark only while it charges, and no separate permanent "not charging" notice

### Requirement: Speaker only reaches the speaker

With the alert output "Always on the phone speaker", the platform SHALL play the alert sounds it plays itself (alert tones, the connection alarm, the test alert) on the phone's built-in speaker while headphones are connected. Where the media engine offers no output choice for the room sound (the pinned Android webrtc-sdk does not), the room sound of a noise alert MAY follow the system routing; the alert tones of the noise alert SHALL still play on the speaker.

#### Scenario: Alert tones on the speaker with headphones connected

- **WHEN** headphones are connected and the output is "Always on the phone speaker"
- **THEN** the alert tones play on the phone speaker

#### Scenario: Bluetooth headphones left connected at night (failure guard)

- **WHEN** Bluetooth headphones are still connected to the parent phone, the output is "Always on the phone speaker" and the connection alarm starts
- **THEN** the alarm is heard from the phone's speaker in the room

### Requirement: Pause a soft alert

Pause SHALL work on a running soft alert as on a full alert, on the alert screen and in the alert notification.

#### Scenario: Pause a soft alert

- **WHEN** a soft alert runs with screen and vibration and no tone yet, and the parent taps Pause on the alert screen
- **THEN** the vibration stops, the tone never starts, and the pause runs for 10 minutes

#### Scenario: Pause a soft alert from the notification

- **WHEN** a soft alert runs on a locked phone and the parent taps Pause in the notification
- **THEN** the alert stops without unlocking the phone and the pause runs for 10 minutes

### Requirement: A pause closes the gentle window

A pause SHALL close an open gentle-alert window, so the pause banner and the gentle-alerts banner never show together. A window closed this way SHALL NOT be restored after a restart; only a later quiet end of a pause SHALL open a new one (requirement "Soft alert window").

#### Scenario: Pause during the gentle window shows one banner

- **WHEN** a pause ended through quiet at 03:40, the gentle window runs until 03:50, and the parent taps Pause at 03:45
- **THEN** the monitor shows only "Paused until 03:55, or after 2 min of quiet" and never "Gentle alerts until 03:50"

#### Scenario: Quiet end after a pause in the window reopens it

- **WHEN** a pause started at 03:45 inside a gentle window that ran until 03:50, and that pause ends through quiet at 04:00
- **THEN** the window opens again until 04:10 and the monitor shows "Gentle alerts until 04:10"

#### Scenario: End after a pause in the window leaves it closed

- **WHEN** a pause started at 03:45 inside a gentle window that ran until 03:50, and the parent taps End at 03:47
- **THEN** no window is open and the next noise alert is a full alert

#### Scenario: Restart during a pause restores no window (failure)

- **WHEN** a pause started at 03:45 inside a gentle window that ran until 03:50, and the app restarts at 03:46
- **THEN** no gentle window is restored

### Requirement: Re-report is one short vibration

When a `noise_alert` with the re-report marker arrives with the event number of the latest full alarm this parent received from the baby, the parent SHALL play one short vibration and nothing else: no audio, no tone, no new full-screen alert, no escalation step, no new event number. It SHALL run no event window of its own. A web parent SHALL show a short visible cue (own copy key) and vibrate where the browser has the Vibration API.

#### Scenario: Short vibration in the running event

- **WHEN** a re-report arrives 40 seconds after the last loud report of the running event, with the event number of the latest full alarm
- **THEN** the phone vibrates once briefly and no sound plays

#### Scenario: Web parent sees a cue

- **WHEN** a re-report arrives on a web parent in a browser without the Vibration API
- **THEN** the screen shows the short visible cue and no sound plays

### Requirement: The parent trusts the marker and the number

The parent SHALL trust the marker and the event number; a marker with any other event number SHALL be handled as a new sound, a normal alert. A parent that does not know the marker SHALL treat the message as a continuation.

#### Scenario: Unknown event falls back to a normal alert

- **WHEN** a re-report arrives with an event number that is not that of the latest full alarm the parent received (or none was received)
- **THEN** the parent handles it as a normal alert

#### Scenario: Old parent device

- **WHEN** a parent without the marker receives the message
- **THEN** it treats the message as a continuation of the running event, and in a household with a new parent only the old one plays it as a full alarm

### Requirement: When a re-report stays silent and a full alarm rings

A parent whose alert a live claim has silenced SHALL NOT vibrate for a re-report. A paused parent SHALL get no alert from it, and re-reports SHALL NOT count toward the pause-breakthrough rule. The parent SHALL NOT vibrate while it is talking or listening live. A full alarm, also one that follows a re-report, SHALL ring as any alert, including a parent silenced by another parent's claim.

#### Scenario: Silenced parent stays calm

- **WHEN** the other parent acknowledged the event and a re-report arrives
- **THEN** this parent neither vibrates nor plays a tone

#### Scenario: Full alarm rings the silenced parent

- **WHEN** the other parent acknowledged the event, a re-report arrived, and then a full alarm arrives without the marker
- **THEN** this parent's alert rings as for any new sound, while the parent who acknowledged, whose event is still running under the parent's 120-second rule, gets a continuation as today

#### Scenario: Paused parent gets nothing and no breakthrough

- **WHEN** this parent's alerts are paused and re-reports arrive every 30 seconds
- **THEN** no alert and no vibration follow, and the pause-breakthrough counter does not advance

#### Scenario: No vibration while talking or listening

- **WHEN** this parent holds the talk button or listens live and a re-report arrives
- **THEN** the phone does not vibrate
