# Spec Delta

## ADDED Requirements

### Requirement: Quiet silences noise alerts on this device

The parent SHALL be able to silence noise alerts on this parent device with one control, Quiet, until a shown time. One tap SHALL start 10 minutes, with or without a running alert. "+10 min" SHALL add 10 minutes with at most 30 minutes remaining and no limit on the number of taps. A tap on the Quiet chip SHALL end Quiet at once, without vibration. Quiet SHALL count as a reaction to a running alert.

#### Scenario: Quiet during a running alert

- **WHEN** a noise alert runs at 03:02 and Anna taps Quiet
- **THEN** sound and vibration stop, the status line reads "Quiet until 03:12", and the line "Only this device is quiet. Rings again when the child cries for 1 min." is shown

#### Scenario: Quiet with no alert running

- **WHEN** no alert runs at 22:00 and Anna taps Quiet
- **THEN** Quiet starts for the same 10 minutes and the status line reads "Quiet until 22:10"

#### Scenario: Extending Quiet is capped at 30 minutes remaining

- **WHEN** Quiet runs until 03:12 and Anna taps "+10 min" three times at 03:04, and later taps it once more at 03:20
- **THEN** the end moves to 03:22, then 03:32, then 03:34 because at most 30 minutes may remain, and the tap at 03:20 gives 03:30

#### Scenario: A tap on the Quiet chip ends Quiet

- **WHEN** Quiet runs until 03:12 and Anna taps the Quiet chip at 03:05
- **THEN** Quiet ends at once, the status line reads "Watching.", and nothing vibrates

### Requirement: Quiet ends at its time or by a breakthrough

Quiet SHALL end in two ways only: at its shown time, or by a breakthrough when the child is loud for 60 seconds within 120 seconds. A breakthrough SHALL start the full alert at once. Re-reports SHALL NOT count toward it. A quiet room, a weak connection or missing reports SHALL NOT end Quiet. At the shown time only the status line SHALL change.

#### Scenario: Quiet ends at its time in a quiet room

- **WHEN** Quiet runs until 03:12 and the room is quiet at 03:12
- **THEN** the status line changes to "Watching. Gentle until 03:22" and nothing vibrates or sounds

#### Scenario: Sustained crying breaks through Quiet

- **WHEN** Quiet runs until 03:12 and the child is loud for 60 s in total between 03:05:00 and 03:06:10
- **THEN** Quiet ends then, the full alert starts at once with tone, vibration and room audio by the usual steps, the line reads "Loud for 1 min. Quiet ended", and no gentle start follows

#### Scenario: Quiet outlasts a short noise and 3 minutes of quiet

- **WHEN** Quiet runs until 03:12 and the child is loud for 40 s and then quiet for 3 minutes
- **THEN** nothing happens and Quiet runs on

#### Scenario: A weak connection does not end Quiet (failure)

- **WHEN** Quiet runs until 03:12 and the connection becomes weak at 03:06 for 30 s
- **THEN** Quiet runs on and the connection alarm follows its own rules and sounds

### Requirement: Gentle start

For 10 minutes after Quiet ended at its time, and after a child state ended other than by the loud-child rule, an alert SHALL start with screen and vibration and no tone. Tone and room audio SHALL follow after 20 seconds of loud time within 60 seconds. The rule SHALL be fixed and not switchable. A breakthrough or a tap on the Quiet chip SHALL NOT start it.

#### Scenario: Gentle start after Quiet ended at its time

- **WHEN** Quiet ended at 03:12 by its time and the child is loud at 03:15
- **THEN** the alert screen and vibration start at once without a tone, and after 20 s loud within 60 s the room audio starts at 30 % and rises as usual

#### Scenario: Normal alert after the gentle time

- **WHEN** Quiet ended at 03:12 and the child is loud at 03:23
- **THEN** the normal alert runs with tone and audio from the start

#### Scenario: Short noise in the gentle time (failure)

- **WHEN** in the gentle time the child is loud for 10 s and then quiet
- **THEN** the device vibrated, no sound played, and the event ends by the usual rule

### Requirement: Listen does not silence alerts

Listen SHALL NOT silence or acknowledge a noise alert. Noise during Listen SHALL start the alert screen and vibration at once, and the 2-second tone SHALL be skipped because the room audio already plays. When Listen ends while the child is still loud, the alert SHALL go on by its usual steps. Listen SHALL NOT hide the connection alarm.

#### Scenario: Noise during Listen alerts at once

- **WHEN** the parent listens and the child becomes loud enough for an alert
- **THEN** the alert screen and vibration start at once, the room audio goes on, the alarm tone is skipped, and when Listen ends while the child is still loud the alert goes on by its usual steps

#### Scenario: Media connection fails during Listen (failure)

- **WHEN** the parent listens and the media connection fails for 30 s
- **THEN** the connection alarm follows its own rules and Listen does not hide it

### Requirement: Quiet is private

Quiet SHALL stay on the device where it was tapped. It SHALL send nothing to the other parent device and SHALL show nothing about it there. When both parents tap Quiet, the breakthrough SHALL be the net on each device.

#### Scenario: The other parent device is unchanged by Quiet

- **WHEN** both devices alert at 03:02 and Anna taps Quiet
- **THEN** Ben's device alerts on unchanged and shows nothing about Anna

#### Scenario: Both parents tap Quiet

- **WHEN** both tap Quiet at 03:02 and the child cries on
- **THEN** both devices read "Quiet until 03:12 · Only this device is quiet. Rings again when the child cries for 1 min." and both break through at about 03:03 with the full alert

### Requirement: With the child silences noise on both parent devices

A parent SHALL be able to tap "I'm going to the child", also without a running alert. This SHALL start the state "With the child" until a shown time. This device and the other parent device SHALL be silent for noise for the whole state: no sound, no vibration, no alert screen, and only the status line shows the noise. The state SHALL suspend a running Quiet and its breakthrough on the other parent device.

#### Scenario: The other parent goes to the child

- **WHEN** both devices alert at 03:02 and Anna taps "I'm going to the child" ("Ich gehe zum Kind"), and the child cries for 5 minutes
- **THEN** Anna's device reads "With the child until 03:17", Ben's device reads "Anna is with the child until 03:17", neither device sounds or vibrates, the alert screen does not light up, and only the status line shows the noise

#### Scenario: With the child while no alert runs

- **WHEN** no alert runs at 19:45 and Anna taps "I'm going to the child"
- **THEN** her device reads "With the child until 20:15" and Ben's device is silent for noise from 19:45

#### Scenario: The state suspends the other parent's Quiet

- **WHEN** Ben tapped Quiet at 03:00 until 03:10, Anna taps "I'm going to the child" at 03:02, the child cries without a break until 03:05, and Anna taps "No longer with the child" at 03:06
- **THEN** Ben's device does not break through and stays silent until 03:06, his Quiet still runs until 03:10, and from 03:06 the breakthrough counts again on his device

### Requirement: With the child asks at intervals

The device in the state SHALL ask "Still with the child?" ("Noch beim Kind?") 15 minutes after a start from an alert and 30 minutes after a start without one, then every 15 minutes without an upper limit. Each "Yes, still with the child" SHALL move the time on both devices. Without an answer the device SHALL vibrate again after 1 minute and the state SHALL end after 2 minutes on both devices, followed by a gentle start. "No longer with the child" ("Nicht mehr beim Kind") SHALL end it at once.

#### Scenario: Still with the child is confirmed

- **WHEN** the state runs until 03:17 and Anna's device vibrates and asks "Still with the child?" and she taps "Yes, still with the child"
- **THEN** the time moves to 03:32, Ben's device shows 03:32, and the question repeats every 15 minutes

#### Scenario: No answer ends With the child

- **WHEN** Anna does not answer the question at 03:17
- **THEN** her device vibrates again at 03:18, and at 03:19 the state ends on both devices and alerts work again with a gentle start until 03:29

#### Scenario: No longer with the child ends the state

- **WHEN** Anna taps "No longer with the child" at 03:10
- **THEN** the state ends on both devices and Ben's device changes its line only, without vibration

### Requirement: With the child fails toward alerting

If the other parent device is not reached, or the device in the state is lost for more than 60 seconds without an active ending, the other parent device SHALL alert normally. The device in the state SHALL say so only when the message did not arrive.

#### Scenario: The other parent device is not reached (failure)

- **WHEN** Anna's message does not reach Ben's device at 03:02
- **THEN** Anna's device shows "Ben's device not reached, it keeps alerting", and without that failure no line about Ben appears

#### Scenario: The device with the child is lost (failure)

- **WHEN** at 03:08 Anna's device loses the connection and is not back by 03:09, more than 60 s, without an active ending
- **THEN** Ben's device vibrates, shows "Anna's phone is not connected. This phone is watching again." and alerts normally from then

### Requirement: Staying with the child starts a state with a hold

A parent SHALL be able to hold "I'm staying with the child" ("Ich bleibe beim Kind") for 1 second, from the state card, as the third answer to the question, or from More on the monitor. This SHALL start the state "Staying with the child": both parent devices SHALL be silent for noise, the staying device SHALL stay connected and SHALL ask nothing until 8 hours have passed. A short tap SHALL only show a hint.

#### Scenario: Staying from the state card

- **WHEN** Anna is "With the child" at 03:10 and holds "I'm staying with the child" on the state card
- **THEN** her device reads "Staying with the child. Ben's phone stays quiet." and asks nothing at 03:17, and Ben's device reads "Anna is staying with the child. Noise alerts off." with the button "Alerts on" and does not vibrate

#### Scenario: Staying without a running state

- **WHEN** no state runs at 23:30, Ben snores, and Anna opens More and holds "I'm staying with the child"
- **THEN** the same state starts on both devices

#### Scenario: Staying as the third answer

- **WHEN** the question "Still with the child?" shows at 03:17 and Anna holds its third answer "I'm staying with the child"
- **THEN** the state starts and no further question follows

#### Scenario: Staying with one parent device

- **WHEN** Anna is the only connected parent device and holds the button
- **THEN** the button is there, and after the hold the card adds "No other device is connected. Nobody else is alerted."

#### Scenario: A short tap does not start staying

- **WHEN** the parent taps "I'm staying with the child" for less than 1 s
- **THEN** a ring fills only while holding, nothing starts, and the hint "Hold to stay with the child" shows

### Requirement: Staying with the child ends toward alerting

Staying SHALL end on "No longer with the child" (plain tap), on "Alerts on" on the other parent device (plain tap), after a 2-minute unanswered question at 8 hours, when the staying device stops monitoring, and when its connection is lost for more than 60 seconds. When it ends, the affected devices SHALL alert normally, and a device that has to alert SHALL start no alert for noise that is not running.

#### Scenario: No longer with the child ends staying

- **WHEN** Anna taps "No longer with the child" at 06:40
- **THEN** both devices alert normally again, Ben's device changes its line only without vibration, and nobody restarts or rejoins

#### Scenario: Alerts on ends the silence on one device

- **WHEN** Ben taps "Alerts on" at 04:00
- **THEN** his device alerts normally again and Anna's device keeps its state and shows nothing new

#### Scenario: The 8 hour question

- **WHEN** Anna started staying at 23:30 and it is 07:30 (8 h)
- **THEN** her device vibrates and asks "Still with the child?", and without an answer by 07:32 the state ends and both devices alert normally

#### Scenario: The staying device dies (failure)

- **WHEN** Anna's battery dies at 04:10 and it is 04:11 (more than 60 s without a connection)
- **THEN** Ben's device vibrates, shows "Anna's phone is not connected. This phone is watching again." and alerts normally

#### Scenario: Monitoring stopped while staying (failure)

- **WHEN** Anna stops the monitoring on her device while she stays
- **THEN** the confirmation says "Ben's device alerts again", and afterwards Ben's device alerts normally for noise, without an alert at that moment

### Requirement: Loud child while staying

While a parent stays with the child, the staying device SHALL watch its own noise event. After 2 minutes it SHALL vibrate and ask "Still with the child?" ("Yes, still with the child") and repeat every 30 seconds. One tap SHALL cover 15 minutes from the tap, and 3 minutes of quiet SHALL end that cover. Without a tap after 5 minutes the state SHALL end on both devices with the full alert. There SHALL be no upper limit that alerts the other parent despite confirmations.

#### Scenario: The staying device asks during long noise

- **WHEN** Anna stays with the child, a noise event starts at 05:00, and she taps "Yes, still with the child" at 05:03
- **THEN** her device vibrated at 05:02 and again every 30 s, the vibration stops at the tap, and Ben's device stays silent

#### Scenario: No answer alerts the other parent

- **WHEN** Anna left at 04:50 and forgot the button, a noise event starts at 05:00 and nobody taps
- **THEN** at 05:05 the state ends on both devices, Ben's device starts the full alert, and Anna's device alerts and reads "Not confirmed. Alerts are on again."

#### Scenario: A tap covers 15 minutes

- **WHEN** Anna tapped at 05:03 and the child cries on without a break
- **THEN** the tap covers until 05:18, her device vibrates at 05:20 and without a tap Ben is alerted at 05:23

#### Scenario: Quiet ends the cover early

- **WHEN** Anna tapped at 05:03, the child is quiet from 05:06 to 05:09, and loud again from 05:12
- **THEN** the tap no longer covers, her device vibrates at 05:14 and without a tap Ben is alerted at 05:17

#### Scenario: Confirmations have no upper limit

- **WHEN** Anna tapped at 05:03 and taps each time she is asked, and the child is loud for 40 minutes without a break
- **THEN** Ben's device stays silent the whole time and shows nothing new

#### Scenario: Short crying wakes nobody (failure)

- **WHEN** Anna left and forgot the button and the child is loud eight times in the night, each time for less than 2 minutes
- **THEN** no device vibrates and nobody is alerted

#### Scenario: A noise event under 2 minutes asks nothing (failure)

- **WHEN** the noise event ends at 05:01:30
- **THEN** nothing vibrates and nothing changes

### Requirement: Connection alarm while with the child

On the device in "With the child" or "Staying with the child", connection levels 2 and 3 SHALL vibrate and show on the screen, with no tone. On the other parent device the connection alarm SHALL never be silenced: only noise alerts are.

#### Scenario: Connection lost while with the child (failure)

- **WHEN** Anna is "With the child" at 19:50 and the connection to the baby device is lost for 3 minutes
- **THEN** her device vibrates and shows the connection alarm on the screen and no tone plays

#### Scenario: Connection lost on the silenced device (failure)

- **WHEN** Ben's device is silent because Anna stays with the child and the connection to the baby device is lost
- **THEN** Ben's device sounds the connection alarm as usual

### Requirement: Quiet from the Quick Settings tile

A tap on the tile while the parent monitors and no Quiet runs SHALL start the same 10-minute Quiet as the Quiet control, with no Undo and the same two endings. A tap during Quiet SHALL open the app at the Quiet line. On the lock screen a tap SHALL start nothing before unlock. Without a parent session a tap SHALL start nothing and open the app at Home.

#### Scenario: Tap starts Quiet for 10 minutes

- **WHEN** the parent taps the tile at 21:30 while monitoring without Quiet
- **THEN** Quiet runs until 21:40 with no Undo, and Quiet ends only at its time or by a breakthrough

#### Scenario: Tap during Quiet

- **WHEN** the parent taps the tile while Quiet runs
- **THEN** the app opens at the Quiet line, where the parent extends or ends Quiet

#### Scenario: Tap on the lock screen starts nothing

- **WHEN** the parent taps the tile while the device is locked
- **THEN** Android asks to unlock and no Quiet starts before the device is unlocked

#### Scenario: Tap without a parent session starts nothing

- **WHEN** the parent taps the tile while no parent session runs
- **THEN** nothing starts and the app opens at Home

## MODIFIED Requirements

### Requirement: Noise alert chain

When the baby unit reports a noise event and noise alerts are not silenced by Quiet or by a child state, the parent unit SHALL run the active alert setting: the display channel always shows the alert (over the lock screen if allowed), the vibration channel vibrates, and the sound channel plays the warning tone, then the child's audio on the alarm stream. The child's audio SHALL be the alarm; there SHALL be no separate alarm ringtone.

#### Scenario: Phone locked in a pocket

- **WHEN** a noise event arrives while the parent phone is locked and the active setting is "Sound and vibration"
- **THEN** the phone vibrates, the full-screen alert appears over the lock screen, the warning tone plays and the child's audio follows

#### Scenario: Room sound label while not connected

- **WHEN** a noise alert runs with the sound channel on and the link to the baby device is not connected (for example after the baby device stopped monitoring)
- **THEN** the alert label says that no room sound plays because the device is not connected, and the sentence that the room sound is playing is not shown

### Requirement: Alert sequence

At the start of the sound channel the parent unit SHALL play one warning tone of 2000 ms, and the child's audio SHALL start right after the tone. The screen SHALL stay on at normal brightness for the whole alert and the wake lock SHALL be released when the alert ends. The alert SHALL describe the sound as noise and SHALL NOT name a cause.

#### Scenario: Tone, then the nursery

- **WHEN** the threshold is crossed at 0 s with "Sound and vibration" and no Quiet
- **THEN** the screen shows the alert at 0 s, the warning tone plays until 2 s, and the child's audio starts at 2 s

#### Scenario: Screen stays on for the whole alert

- **WHEN** noise continues for 5 minutes
- **THEN** the alert screen stays on at normal brightness and visible the whole time

#### Scenario: Wake lock released at the alert end

- **WHEN** an alert ends or the parent taps Quiet
- **THEN** the screen wake lock is released and the screen may turn off by the system timeout

### Requirement: Banner priority on the monitor

The parent monitor SHALL order its banners as: security warning, microphone silent, readiness, baby battery low, baby device may ring (silence status), weak connection, Quiet, gentle start. It SHALL show at most two banners and fold the rest into one "+N more" row that lists them. Each new banner of warning level or higher SHALL be announced once. The risky alert chip is not a banner.

#### Scenario: Four notices at once

- **WHEN** the microphone is silent, the alarm volume is zero, the baby battery is low and Quiet runs
- **THEN** the monitor shows the microphone and readiness banners and a "+2 more" row for the others

### Requirement: Reaction to an alert

Only Quiet, a talk press while the button is held, or "I'm going to the child" SHALL count as a reaction to a noise alert on the phone where it is made. Listen SHALL NOT. Until a reaction or the end of the event, the alert SHALL continue its steps and repeat its tone, except that the child state of the other parent device SHALL silence this device's tone and vibration for the whole state; it is no reaction there. Opening the app or unlocking the phone SHALL NOT be a reaction.

#### Scenario: Opening the app is no reaction (failure)

- **WHEN** an alert runs and the parent unlocks the phone and opens the app without tapping Quiet, "I'm going to the child" or talking
- **THEN** the steps and the repeating tone continue

#### Scenario: Parent talks to the crying child

- **WHEN** a noise alert is running and the parent presses the talk button
- **THEN** the event counts as acknowledged and no channel that has not started yet starts

#### Scenario: Other parent claimed

- **WHEN** both devices alert at 03:02, Anna taps "I'm going to the child", and the child cries for 5 minutes
- **THEN** Ben's tone and vibration stop for the whole state, his alert screen does not light up, and only his status line shows the noise

### Requirement: Missing data is not quiet

Missing reports from the baby unit SHALL NOT count as quiet. When the connection is weak or lost during Quiet, Quiet SHALL run on and the connection alarm SHALL follow its own rules.

#### Scenario: No reports are not quiet (failure)

- **WHEN** Quiet runs after a noise event and the baby unit sends no reports for 3 minutes
- **THEN** Quiet is not ended through quiet and runs on to its time

#### Scenario: Link loss ends the pause (failure)

- **WHEN** the connection becomes weak at 03:06 for 30 s during Quiet until 03:12
- **THEN** Quiet runs on and the connection alarm follows its own rules and sounds

### Requirement: Missed alert notification

When an event ends without a reaction, the parent unit SHALL post a notification with the time, such as "Noise 03:02, no reaction".

#### Scenario: Unreacted event leaves a notification

- **WHEN** an event started at 03:02 and ended through quiet with no Quiet, no talk press and no child state
- **THEN** a notification reads "Noise 03:02, no reaction"

#### Scenario: Reacted event leaves none

- **WHEN** the parent tapped Quiet during the event
- **THEN** no missed alert notification is posted

### Requirement: Fault alerts stay on

Connection levels 1 to 3, a stopped baby unit and baby battery warnings SHALL behave the same whatever the alert setting, Quiet or the gentle start, and SHALL use all channels: screen, vibration and sound; readiness warnings SHALL be unaffected. The one exception is the device in "With the child" or "Staying with the child": there connection levels 2 and 3 SHALL vibrate and show, with no tone, until the state ends.

#### Scenario: Connection lost during a pause (failure)

- **WHEN** noise alerts are in Quiet and the connection to the baby unit reaches level 3
- **THEN** the connection alarm sounds as without Quiet

#### Scenario: Connection lost with a screen-only setting (failure)

- **WHEN** the active setting is "Screen only" and the connection reaches level 3
- **THEN** the audible alarm with Do Not Disturb bypass starts and the phone vibrates

#### Scenario: Baby battery critical during a pause (failure)

- **WHEN** noise alerts are in Quiet and the baby unit's battery falls below 5 %
- **THEN** the battery alert is shown and sounds

### Requirement: Quick Settings tile status

The Android parent device SHALL offer a Quick Settings tile. While a parent session monitors, the tile SHALL be active and its subtitle SHALL show the connection state in plain words: "Connected" while the link is up, "Connecting" at level 1, "No connection" at level 2 or higher, and "Quiet until" with the end time while Quiet runs. Without a parent session the tile SHALL be unavailable with the subtitle "Not monitoring".

#### Scenario: Tile while connected

- **WHEN** the parent monitors and the link is up
- **THEN** the tile is active with the subtitle "Connected"

#### Scenario: Tile during an outage

- **WHEN** the link is at level 1, and later at level 2
- **THEN** the subtitle is "Connecting" at level 1 and "No connection" at level 2

#### Scenario: Tile during a pause

- **WHEN** Quiet runs until 21:40
- **THEN** the subtitle is "Quiet until 21:40"

#### Scenario: Tile without a parent session

- **WHEN** only the baby role runs, or the app does not monitor
- **THEN** the tile is unavailable with the subtitle "Not monitoring"

### Requirement: Alerts on paired devices

The Android parent device SHALL offer the setting "Also alert on my watch and wearables", on by default. While on, the noise alert notification SHALL alert at its start and again every 20 s, at most 5 times per event and whatever the preset, until the parent reacts; the connection alarm notification SHALL alert again at escalation levels 2 and 3 (`link-supervision`). Both SHALL offer Quiet and Listen. While off, alert notifications SHALL be local-only.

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

- **WHEN** the parent taps Quiet at t = 30 s of a noise alert
- **THEN** the noise notification is not posted with alerting again for this event

#### Scenario: Connection alarm re-alerts per level

- **WHEN** the setting is on and the connection alarm reaches escalation level 2 and later level 3
- **THEN** the connection notification is posted with alerting at level 2 and again at level 3

#### Scenario: Pause from the watch (failure)

- **WHEN** the parent taps Quiet in the noise notification on the watch at t = 30 s of a noise alert
- **THEN** Quiet starts on the parent device exactly as Quiet on the phone during an alert, the alert stops on the phone and on every paired device, and the notification is not posted with alerting again for this event

#### Scenario: Paired devices off keeps alerts on the phone (failure)

- **WHEN** "Also alert on my watch and wearables" is off and an alert notification is posted
- **THEN** it is posted local-only, and the parent device's own alert is unchanged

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

- **WHEN** a soft start begins its sound (soft re-arm, or a gentle start)
- **THEN** the alert audio starts at the minimum step and no request is emitted

### Requirement: When a re-report stays silent and a full alarm rings

A parent silenced by the other parent's child state SHALL get nothing for a re-report and nothing for a full alarm. A parent in Quiet SHALL get no alert from a re-report, and re-reports SHALL NOT count toward the breakthrough. The parent SHALL NOT vibrate while it is talking or listening live. Otherwise a full alarm, also one that follows a re-report, SHALL ring as any alert.

#### Scenario: Silenced parent stays calm

- **WHEN** the other parent is with the child and a re-report arrives
- **THEN** this parent neither vibrates nor plays a tone

#### Scenario: Full alarm rings the silenced parent

- **WHEN** the other parent is with the child, a re-report arrived, and then a full alarm arrives without the marker
- **THEN** this parent neither vibrates nor plays a tone, and only the status line shows the noise

#### Scenario: Paused parent gets nothing and no breakthrough

- **WHEN** this parent is in Quiet and re-reports arrive every 30 seconds
- **THEN** no alert and no vibration follow, and the breakthrough counter does not advance

#### Scenario: No vibration while talking or listening

- **WHEN** this parent holds the talk button or listens live and a re-report arrives
- **THEN** the phone does not vibrate

## REMOVED Requirements

### Requirement: Pause noise alerts

**Reason**: Replaced by "Quiet silences noise alerts on this device".
**Migration**: Pause becomes Quiet: no Undo, "+10 min" instead of the 5 and 30 minute choices.

### Requirement: Pause end time and expiry

**Reason**: Replaced by "Quiet ends at its time or by a breakthrough"; the quiet end is removed.
**Migration**: Quiet ends at its time or by a breakthrough only; a stored pause end is restored as Quiet with the same end.

### Requirement: Pause banner

**Reason**: Replaced by the Quiet status line in "Quiet silences noise alerts on this device".
**Migration**: The banner with the 5, 10 and 30 minute choices becomes the line "Quiet until 03:12" with "+10 min" and the Quiet chip.

### Requirement: Pause is capped at 30 minutes

**Reason**: Replaced by the cap on the remaining time in "Quiet silences noise alerts on this device".
**Migration**: At most 30 minutes remain after every "+10 min".

### Requirement: Quiet rule after noise during a pause

**Reason**: Quiet no longer ends after 2 minutes of quiet, so the rule has nothing to apply to.
**Migration**: None; Quiet runs to its shown time.

### Requirement: Pause breakthrough

**Reason**: Replaced by "Quiet ends at its time or by a breakthrough" with the same values, 60 s within 120 s.
**Migration**: A breakthrough starts the full alert, not a soft alert.

### Requirement: Listen during a pause

**Reason**: Listen silences nothing and no longer interacts with a pause (see "Listen does not silence alerts").
**Migration**: Listen runs as its own 60-second check.

### Requirement: Listen acknowledges a noise event

**Reason**: Listen no longer acknowledges events (see "Listen does not silence alerts").
**Migration**: Use Quiet or "I'm going to the child" to react to an alert.

### Requirement: Soft alert window

**Reason**: Replaced by "Gentle start", one fixed rule.
**Migration**: The gentle time is 10 minutes after Quiet ended at its time or a child state ended.

### Requirement: Soft alert setting

**Reason**: The gentle start is fixed and not switchable, with no length setting.
**Migration**: A stored length is ignored.

### Requirement: Pause a soft alert

**Reason**: Replaced by "Quiet silences noise alerts on this device", which works on every running alert.
**Migration**: Tap Quiet on the alert screen or in the notification.

### Requirement: A pause closes the gentle window

**Reason**: Quiet and the gentle start are separate; Quiet ending at its time starts the gentle start.
**Migration**: None.

### Requirement: Pause from the Quick Settings tile

**Reason**: Replaced by "Quiet from the Quick Settings tile".
**Migration**: The tile starts Quiet, with no Undo.

### Requirement: Going-to-the-baby claim

**Reason**: Replaced by "With the child silences noise on both parent devices".
**Migration**: The button "I'm going to the child" starts the state, also without a running alert.

### Requirement: Claim relay and expiry

**Reason**: The 3-minute claim is replaced by the child state with its own questions and endings.
**Migration**: See "With the child asks at intervals" and "With the child fails toward alerting".

### Requirement: Limits of the claim

**Reason**: Replaced by the child state requirements and "Quiet is private".
**Migration**: Quiet stays private; the connection alarm is never silenced on the other parent device ("Connection alarm while with the child").
