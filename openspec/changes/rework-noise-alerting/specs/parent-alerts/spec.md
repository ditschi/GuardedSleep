# Spec Delta

## MODIFIED Requirements

### Requirement: Noise alert chain

When the baby unit reports a noise event and noise alerts are not paused, the parent unit SHALL run the active alert profile: the display channel shows the alert (over the lock screen if allowed), the vibration channel vibrates, and the sound channel plays the warning tone, then the child's audio on the alarm stream. The child's audio SHALL be the alarm; there SHALL be no separate alarm ringtone.

#### Scenario: Phone locked in a pocket

- **WHEN** a noise event arrives while the parent phone is locked and the active profile is the default profile
- **THEN** the phone vibrates, the full-screen alert appears over the lock screen, the warning tone plays and the child's audio follows

### Requirement: Noise event lifecycle

While a noise event runs, the vibration channel SHALL repeat the noise vibration every 4 seconds once it has started, and the display channel SHALL keep the screen on and the alert visible. An event SHALL end when the level has been quiet for 2 minutes. New noise within 2 minutes after the last loud report SHALL continue that event (audio resumes at the volume step reached, one short vibration, no new full-screen alert); later noise SHALL start a new alert.

#### Scenario: Baby fusses again after a minute

- **WHEN** the noise stops at 70 s, the audio had reached volume step 2, and noise returns at 130 s
- **THEN** the same event continues, the audio resumes at step 2 with one short vibration, and no new full-screen alert appears

### Requirement: Alert output and gain

The parent SHALL choose the alert output: "System default" (follows system routing, e.g. headphones) or "Speaker only". The alert playback gain SHALL set the loudness of the highest volume step after decoding; the lower steps are fixed fractions of it, and the system alarm volume stays the ceiling.

#### Scenario: Headphones connected with "Speaker only"

- **WHEN** headphones are connected and the output is "Speaker only"
- **THEN** alert audio plays on the phone speaker

### Requirement: Test alert

The parent SHALL be able to run a test alert. The baby unit SHALL inject a digital test event into its alert pipeline without playing anything on the baby phone, and the parent SHALL run the noise alert of the active alert profile labelled as a test and name that profile, then ask whether the user heard and felt it. The time of the last test SHALL be stored.

#### Scenario: Test before going to bed

- **WHEN** the parent runs a test alert while connected
- **THEN** the parent phone runs the full alert marked as a test and the baby phone stays silent

#### Scenario: Test in discreet style

- **WHEN** the parent runs a test alert while the active profile is "Party" with the sound channel off (the discreet case)
- **THEN** the test sheet names the profile "Party", the phone vibrates and shows the test alert, and no tone and no audio play

### Requirement: Pause noise alerts

The parent SHALL pause noise alerts with one control, "Pause", on the alert screen and in the alert notification; one tap SHALL pause for 10 minutes. A pause SHALL turn the alert and the automatic listening off and SHALL count as a reaction to the running event. A pause started on the monitor while no event runs SHALL offer Undo for 8 seconds.

#### Scenario: One tap pauses for 10 minutes

- **WHEN** a noise alert runs and the parent taps Pause at 00:00
- **THEN** audio and vibration stop, the alert screen gives way to the monitor, and the pause runs until 10:00

#### Scenario: Pause from the notification

- **WHEN** a noise alert runs on a locked phone and the parent taps Pause in the notification
- **THEN** the alert stops without unlocking the phone and the pause runs for 10 minutes

#### Scenario: Pause counts as a reaction

- **WHEN** the profile starts sound after 60 s and the parent taps Pause at 20 s
- **THEN** the sound channel never starts for that event

#### Scenario: Pause from a running alert

- **WHEN** the parent pauses noise alerts from a running alert
- **THEN** no Undo is offered, because the pause has acknowledged that event

#### Scenario: Paused by mistake

- **WHEN** no noise event runs, the parent taps Pause on the monitor and then Undo 8 s after the pause started
- **THEN** the pause ends and noise alerts are active again, and at 9 s no Undo is offered

### Requirement: Pause end time and expiry

A pause SHALL be stored as an end time that survives reconnects and app restarts. A pause SHALL end at the first of 2 minutes of quiet after the last loud report or the end of its duration. When the duration ends while a loud report is at most 13 s old, a full alert SHALL start at once.

#### Scenario: Pause survives a restart

- **WHEN** the parent restarts the app during a pause
- **THEN** the pause still ends at its stored end time

#### Scenario: Pause ends while noise continues

- **WHEN** a 10-minute pause reaches its end and the last loud report was 13 s earlier
- **THEN** the full noise alert starts at once

#### Scenario: Noise stopped 14 s before the pause ends

- **WHEN** a 10-minute pause reaches its end and the last loud report was 14 s earlier
- **THEN** the pause ends without an alert

#### Scenario: Pause ends after 2 minutes of quiet

- **WHEN** the parent paused during an event at 00:00 and the last loud report was at 01:00
- **THEN** the pause ends at 03:00 through quiet and noise alerts are active

#### Scenario: Duration ends in quiet

- **WHEN** a 10-minute pause runs with no noise
- **THEN** it ends at 10:00 without an alert

### Requirement: Banner priority on the monitor

The parent monitor SHALL order its banners as: security warning, microphone silent, readiness, baby battery low, baby device may ring (silence status), weak connection, noise alerts paused, risky alert profile. It SHALL show at most two banners and fold the rest into one "+N more" row that lists them. Each new banner of warning level or higher SHALL be announced once.

#### Scenario: Four notices at once

- **WHEN** the microphone is silent, the alarm volume is zero, the baby battery is low and a risky profile is active
- **THEN** the monitor shows the microphone and readiness banners and a "+2 more" row for the others

## ADDED Requirements

### Requirement: Alert sequence

At the start of a noise alert the sound channel SHALL play one warning tone of 2000 ms, and the child's audio SHALL start right after the tone. The alert SHALL describe the sound as noise and SHALL NOT name a cause.

#### Scenario: Tone, then the nursery

- **WHEN** the threshold is crossed at 0 s with the default profile and no pause
- **THEN** the screen shows the alert at 0 s, the warning tone plays until 2 s, and the child's audio starts at 2 s

#### Scenario: Screen stays on for the whole alert

- **WHEN** noise continues for 5 minutes
- **THEN** the alert screen stays on and visible the whole time

### Requirement: Alert volume steps

The child's audio in an alert SHALL start at volume step 0, which is greater than zero and audible in a quiet bedroom, and SHALL rise by one step every 30 s up to step 4, the maximum. The core SHALL decide the step; the platform SHALL map the step to a gain.

#### Scenario: Volume rises every 30 s

- **WHEN** the audio starts at 2 s with the default profile
- **THEN** the steps are 0 at 2 s, 1 at 32 s, 2 at 62 s, 3 at 92 s and 4 at 122 s, and it stays at 4

#### Scenario: Never silent at the start (failure)

- **WHEN** an alert starts the audio
- **THEN** the gain of step 0 is greater than zero and lower than that of step 1

### Requirement: Alert channels and delays

The parent SHALL set for each of the channels display, vibration and sound whether it is on and a start delay after the alert begins, chosen from 0, 15, 30, 60, 120 and 300 s. By default all three SHALL be on with delay 0. A channel SHALL start only while a loud report is at most 13 s old.

#### Scenario: Default profile starts everything at once

- **WHEN** a noise alert starts with the default profile
- **THEN** at 0 s the screen shows the alert, the phone vibrates and the tone plays, and the audio starts at 2 s

#### Scenario: Vibration only

- **WHEN** a noise alert starts with the sound channel off
- **THEN** the screen shows the alert and the phone vibrates at 0 s, and no tone and no audio play at any time

#### Scenario: Display only

- **WHEN** a noise alert starts with vibration and sound off
- **THEN** the screen shows the alert at 0 s and nothing vibrates or plays

#### Scenario: Vibration now, sound after 60 s

- **WHEN** a noise alert starts with display and vibration at 0 s and sound at 60 s
- **THEN** screen and vibration start at 0 s, the tone plays at 60 s and the audio starts at 62 s at step 0

#### Scenario: Delayed channel skipped after the noise stopped (failure)

- **WHEN** the sound channel is set to 60 s and the noise stops at 20 s
- **THEN** at 60 s no tone plays and no audio starts

#### Scenario: Display channel off keeps the notification

- **WHEN** a noise alert starts with the display channel off
- **THEN** the alert notification with the Pause action is posted and the screen does not turn on

### Requirement: Risky profile warning

When the parent configures a profile that may not wake the parent, the editor SHALL show a warning that the parent is assumed to be awake. A profile is risky when vibration and sound are both off, when every enabled channel has a delay, or when sound is off. The warning SHALL NOT prevent saving.

#### Scenario: Display only warns when saved

- **WHEN** the parent turns vibration and sound off in a profile
- **THEN** the editor shows the warning and the profile can still be saved

#### Scenario: Everything delayed warns

- **WHEN** the parent sets display, vibration and sound to 60 s
- **THEN** the editor shows the warning and the profile can still be saved

#### Scenario: Sound off warns

- **WHEN** the parent turns the sound channel off while vibration starts at 0 s
- **THEN** the editor shows the warning

#### Scenario: Safe profile shows nothing

- **WHEN** the parent opens the default profile with all channels at 0 s
- **THEN** no warning is shown

### Requirement: Risky profile hint while monitoring

While a risky profile is active, the monitor SHALL show a hint with one tap that makes a normal profile with sound or vibration active; the normal profile is the default profile if it is not risky, else the built-in "Default".

#### Scenario: Hint on the monitor, one tap to switch

- **WHEN** the parent monitors with the risky profile "Party" and taps "Switch to Default" in the hint
- **THEN** "Default" is active and the hint is gone

### Requirement: Named alert profiles

Each parent device SHALL save alert profiles with a name, up to 5 profiles with names of up to 20 characters, with the built-in "Default" that cannot be deleted. One profile SHALL be the default and active at the start of monitoring. Profiles SHALL be stored on the parent device only and SHALL NOT be part of any invite or pairing material.

#### Scenario: Profile saved, default chosen

- **WHEN** the parent saves "Party" with vibration only and "Home" with default settings, marks "Home" as default and restarts the app
- **THEN** a new monitoring start uses "Home"

#### Scenario: Profiles never leave the device (failure)

- **WHEN** the parent saves, switches or deletes profiles and then creates an invite or forgets a pairing
- **THEN** the invite and the stored pairing carry no profile field and the profiles are unchanged

### Requirement: Quick profile switch

The parent SHALL switch the active profile from the monitor in at most 2 taps: the alert chip, then a profile. The switch SHALL apply to a running event at once, with channel delays counted from the start of that event, and SHALL last until monitoring stops.

#### Scenario: Two taps to Party

- **WHEN** the parent monitors with "Home" and taps the alert chip and then "Party"
- **THEN** "Party" is active

#### Scenario: Back to normal during an event

- **WHEN** "Party" with vibration only is active, an event started at 0 s and the parent switches to "Home" at 40 s
- **THEN** the tone plays at once and the audio starts at 42 s at step 0

### Requirement: Pause banner

While paused, the monitor SHALL show a pause banner with the choices 5, 10 and 30 minutes and "End". Choosing a duration SHALL end the pause that many minutes after the tap; End SHALL end the pause at once. The monitor SHALL show the status, a quiet noise indicator with the level, and the banners.

#### Scenario: Monitor view during a pause

- **WHEN** the parent pauses from the alert screen
- **THEN** the monitor shows the status, a quiet noise indicator with the level and the pause banner

#### Scenario: Banner changes the duration

- **WHEN** a 10-minute pause started at 00:00 and the parent picks 30 minutes at 04:00
- **THEN** the pause ends at 34:00

#### Scenario: Banner ends the pause

- **WHEN** the parent taps End in the pause banner
- **THEN** the pause ends at once and noise alerts are active

### Requirement: Quiet rule after noise during a pause

For a pause started with no running event, the 2-minute quiet rule SHALL apply only after noise occurred during the pause.

#### Scenario: Quiet rule waits for noise

- **WHEN** a pause starts on the monitor at 00:00 with no event, stays silent until 02:00, noise lasts from 02:00 to 03:00 and then it is quiet
- **THEN** the pause is not ended by quiet before 02:00 and ends through quiet at 05:00

### Requirement: Listen during a pause

Manual Listen SHALL stay available with one tap during a pause, SHALL NOT end the pause and SHALL NOT count as noise for the quiet rule.

#### Scenario: Listening while paused

- **WHEN** a pause runs from 00:00 and the parent taps Listen at 02:00
- **THEN** the audio plays at the listen level, the pause banner stays and the pause still ends at 10:00 or through quiet

### Requirement: Listen acknowledges a noise event

Listen SHALL acknowledge a running noise event: no channel that has not started yet starts, and the audio plays at the listen level instead of the alert steps.

#### Scenario: Listen before the delayed sound

- **WHEN** the profile starts sound after 60 s and the parent taps Listen at 30 s
- **THEN** no tone plays at 60 s and the audio plays at the listen level

### Requirement: Soft re-arm after a quiet pause

For 5 minutes after a pause ended through quiet, a new noise alert SHALL start with display and vibration only; the warning tone and the audio SHALL start only when the noise has lasted 20 s with a loud report at most 13 s old, and never earlier than the profile's own sound delay. A pause ended by End, Undo or the end of its duration SHALL NOT start the window.

#### Scenario: Leaving the room after a nap

- **WHEN** a pause ended through quiet at 00:00 and noise starts at 02:00 and continues
- **THEN** screen and vibration start at 02:00, the tone plays at 02:20 and the audio starts at 02:22 at step 0

#### Scenario: Short noise stays gentle

- **WHEN** a pause ended through quiet and the next noise lasts 15 s
- **THEN** screen and vibration run and no tone and no audio play at any time

#### Scenario: Window over

- **WHEN** a pause ended through quiet at 00:00 and noise starts at 05:01
- **THEN** the normal alert sequence runs and the tone plays at once

#### Scenario: Only a quiet end arms it

- **WHEN** a pause ended through the end of its duration and noise starts 1 minute later
- **THEN** the normal alert sequence runs and the tone plays at once

### Requirement: Soft re-arm setting

The parent SHALL be able to switch soft re-arm off and set the noise duration after which tone and audio start to 10, 20 (default), 30 or 60 s. The setting SHALL explain what soft re-arm does.

#### Scenario: Switched off

- **WHEN** soft re-arm is off and a pause ended through quiet and noise starts 1 minute later
- **THEN** the normal alert sequence runs and the tone plays at once

#### Scenario: Soft delay set to 30 s

- **WHEN** the setting is 30 s, a pause ended through quiet and noise starts and continues
- **THEN** the tone plays 30 s after the noise starts and the audio 2 s later

### Requirement: Fault alerts stay on

Connection levels 1 to 3, a stopped baby unit and baby battery warnings SHALL behave the same whatever the alert profile, a pause or soft re-arm; readiness warnings SHALL be unaffected.

#### Scenario: Connection lost during a pause (failure)

- **WHEN** noise alerts are paused and the connection to the baby unit reaches level 3
- **THEN** the connection alarm sounds as without a pause

#### Scenario: Connection lost with a display-only profile (failure)

- **WHEN** the active profile is display only and the connection reaches level 3
- **THEN** the audible alarm with Do Not Disturb bypass starts

#### Scenario: Baby battery critical during a pause (failure)

- **WHEN** noise alerts are paused and the baby unit's battery falls below 5 %
- **THEN** the battery alert is shown and sounds

## REMOVED Requirements

### Requirement: Alert style

**Reason**: The alert style "Sound" / "Vibrate only" is replaced by alert profiles with per-channel on/off and delay.
**Migration**: Stored "Sound" becomes the default profile "Default"; stored "Vibrate only" becomes "Default" as default plus a saved profile "Vibrate only".

### Requirement: Vibrate-only noise alert

**Reason**: Replaced by "Alert channels and delays" (vibration only is a profile with the sound channel off).
**Migration**: Listen stays; the profile "Vibrate only" reproduces the behaviour.

### Requirement: Vibrate-only escalation to sound

**Reason**: Replaced by the sound channel's start delay; the audio itself escalates in volume steps.
**Migration**: A profile with the sound delay of the user's choice replaces the 1, 2 or 5 minute escalation.

### Requirement: Escalation off warning

**Reason**: There is no escalation to turn off; risky profiles warn through "Risky profile warning".
**Migration**: None; the stored escalation setting is dropped.

### Requirement: Escalation acknowledgment

**Reason**: Replaced by "Pause noise alerts" and "Listen acknowledges a noise event"; "Stop sound" and "Stop vibration" and the per-event stop are removed.
**Migration**: Pause (10 minutes by default) replaces the stop actions.

### Requirement: Alert style affects noise alerts only

**Reason**: Replaced by "Fault alerts stay on", which covers profiles, pause and soft re-arm.
**Migration**: None.

### Requirement: Vibrate-only reminder at start

**Reason**: Replaced by "Risky profile hint while monitoring" and the Home line for a risky default profile.
**Migration**: None.

### Requirement: Vibrate-only indicator

**Reason**: Replaced by "Risky profile hint while monitoring" and the alert chip that names the active profile.
**Migration**: None.
