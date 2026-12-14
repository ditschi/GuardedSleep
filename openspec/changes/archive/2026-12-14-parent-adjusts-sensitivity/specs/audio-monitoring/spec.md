# Spec Delta

## MODIFIED Requirements

### Requirement: Sensitivity settings

The baby unit SHALL let the user set the threshold with a slider and a live level preview, and the hold time to 1, 2, 3, 5, 10 or 15 seconds (default 5). The slider SHALL move in even steps of loudness (decibels) from about −55 dBFS at its sensitive end to about −15 dBFS; its default SHALL detect normal talking at about 2 metres on a reference phone without firing in a quiet room. Every threshold the slider can set SHALL be accepted by both devices in every message that carries it.

#### Scenario: Setting up a noisy room

- **WHEN** the user moves the threshold slider while the room is quiet
- **THEN** the live preview shows the current level against the new threshold

#### Scenario: Slider halfway

- **WHEN** the user sets the slider to its middle
- **THEN** the threshold is halfway between both ends in decibels, not in linear level

#### Scenario: Most sensitive setting reaches the parent (failure guard)

- **WHEN** the user sets the most sensitive threshold
- **THEN** the parent still receives and shows the baby unit's status, including battery and microphone state

#### Scenario: Short hold times are offered

- **WHEN** a fresh baby unit shows the hold choices
- **THEN** they are 1, 2, 3, 5, 10 and 15 seconds, and 5 seconds is selected

#### Scenario: Hold of 1 second catches a short cry

- **WHEN** the hold time is 1 second and a cry of 1.2 seconds stays above the threshold
- **THEN** the gate turns loud 1.0 second after the first loud sample and the parent receives one noise event

#### Scenario: Cough shorter than the hold time

- **WHEN** the hold time is 1 second and a single cough of 0.8 seconds is above the threshold
- **THEN** the gate stays quiet, the parent receives no noise event and no audio leaves the baby unit

#### Scenario: Changing the hold time fires no alert (failure guard)

- **WHEN** the user changes the hold time from 5 seconds to 1 second while the room is quiet
- **THEN** no noise event starts from the change alone

#### Scenario: Slider end converted for the wire

- **WHEN** a parent slider at −55 dBFS is converted to the linear threshold of the message
- **THEN** the value is not below 0.0015 and the baby unit accepts it

#### Scenario: Baby default reaches parents without their own setting

- **WHEN** the user moves the baby slider while parent A has set its own values and parent B has not
- **THEN** B's gate follows the new default and A's gate is unchanged

## ADDED Requirements

### Requirement: Alert settings per parent

Each parent link on the baby unit SHALL have its own noise gate (threshold and hold time), evaluated on the same microphone levels. A parent SHALL get `noise_alert` and audio only from its own gate; one parent's gate SHALL NOT open another parent's alert or audio. A newly paired parent SHALL start with the baby unit's default.

#### Scenario: Sensitive parent does not wake the calm one

- **WHEN** a sound is above parent A's threshold (−45 dBFS) and below parent B's (−30 dBFS)
- **THEN** A gets an alert and audio and B gets neither

#### Scenario: Both gates open

- **WHEN** a sound is above both thresholds
- **THEN** each parent gets its alert at the time its own gate opens and audio from its own gate

#### Scenario: Different hold times

- **WHEN** A has hold 3 s and B has 10 s and a steady sound starts
- **THEN** A's alert comes 3 s into the sound and B's 10 s into it

#### Scenario: Newly paired parent gets the default

- **WHEN** a third pairing replaces a forgotten one
- **THEN** it starts with the baby's default values

#### Scenario: Web baby has one parent

- **WHEN** the baby is the web client
- **THEN** its single parent link has its own values and the same behaviour applies

### Requirement: Audio of a link follows its own gate

The hold time SHALL set only when a link's alert comes (how long a sound must last). The audio to a link SHALL end at the last loud sample of its own gate plus the longer of the 2 second release and that link's own audio tail (cap and rules of `noise-hold-and-audio-tail`, per link: 3 minutes after the gate turned quiet, a loud gate never cut). The tail SHALL use the link's own gate loudness.

#### Scenario: Audio end does not depend on the hold time

- **WHEN** A has hold 3 s and B hold 10 s, both tails are 2 s and the sound stops
- **THEN** each parent's audio ends 2 s after the last loud sample

#### Scenario: Fading sound ends the higher gate first

- **WHEN** a sound fades from above B's higher threshold to between the two thresholds
- **THEN** B's audio ends at its last loud sample plus its tail, while A's goes on while A's gate stays loud

#### Scenario: Tails are per link

- **WHEN** A has tail 60 s and B has tail 5 s and the sound stops
- **THEN** A's audio ends 60 s and B's 5 s after the last loud sample

#### Scenario: The cap is per link

- **WHEN** A's gate has been quiet for 3 minutes while B's gate is loud
- **THEN** A's tail ends and B's audio is not cut

### Requirement: Event numbers per link, correlated by the claim

Each link's gate SHALL give that link a new event number for every loud episode. Parents SHALL be correlated only through the claim: an acknowledgement ends the other links' open alerts and is kept by the hub for 180 seconds while the claimed sound goes on, and replayed to a link whose gate opens meanwhile. It SHALL NOT apply to the claimer's own later episodes, and its result SHALL say whether another parent was alerted.

#### Scenario: Acknowledging ends the other's open alert

- **WHEN** both gates opened for the same sound and parent A acknowledges
- **THEN** B's open alert ends and A is told the other parent was alerted

#### Scenario: Event numbers are per link

- **WHEN** A's gate opens and B's opens 4 s later in the same sound
- **THEN** each alert carries its own link's event number

#### Scenario: A gate opens after the acknowledgement

- **WHEN** A acknowledged and B's gate opens for the same continuing sound within 180 seconds
- **THEN** B's alert is followed in the same step by the claim, so it arrives marked acknowledged elsewhere ("wird schon versorgt") and does not ring

#### Scenario: Claim ended before the gate opens

- **WHEN** B's gate opens more than 180 seconds after A's acknowledgement
- **THEN** B is not told and its alert rings

#### Scenario: A reopens after its own quiet

- **WHEN** A claimed, A's gate was quiet for 3 s while B stayed loud, and A's gate opens again
- **THEN** A gets a new alert that its earlier claim does not silence

#### Scenario: A new sound after silence rings

- **WHEN** every gate turned quiet after the claim and a gate opens again within 180 seconds
- **THEN** that is a new sound, the claim does not apply and the alert rings

#### Scenario: Only one parent's gate opened

- **WHEN** A acknowledges an event that only A's gate opened
- **THEN** A is told that nobody else was alerted, B sees nothing, and a gate of B that opens later in the same sound is silenced by the stored claim

#### Scenario: Missed-events log per link

- **WHEN** a released parent B returns after A's gate raised events that B's own gate never opened
- **THEN** B is told only of events its own gate raised, each with its own time and level, and its gate kept running while it was released or offline

### Requirement: Remote sensitivity change

While monitoring, a parent on a verified, pinned link SHALL be able to set its own link's threshold, hold time or both on the baby unit. The baby unit SHALL accept the values its own Settings accept (threshold 0.0015 to 1.0, hold 1 to 15 seconds) through the same gate input, and the change SHALL affect only that parent's link. A risky value SHALL warn and SHALL NOT be prohibited. Talk-back settings SHALL stay baby-only.

#### Scenario: Parent makes its own gate less sensitive

- **WHEN** the parent's gate is −40 dBFS and 5 s and it sets −30 dBFS and 10 s
- **THEN** the baby applies both to that link and its status shows 0.0316 and 10 000 ms

#### Scenario: Parent makes its own gate more sensitive

- **WHEN** the parent sets −50 dBFS while its gate has −40 dBFS
- **THEN** the baby applies it and the parent shows the new threshold line

#### Scenario: Least sensitive value is allowed with a warning

- **WHEN** the parent sets −15 dBFS
- **THEN** the baby applies it, the parent shows "The baby device may not hear quiet crying" and apply was never disabled

#### Scenario: Only the threshold is sent

- **WHEN** the parent changes only the threshold
- **THEN** its hold time stays as it was

#### Scenario: The other parent is unchanged

- **WHEN** parent A changes its values
- **THEN** parent B's gate, status and screen values do not change

#### Scenario: Empty request is rejected

- **WHEN** a request carries neither a threshold nor a hold time
- **THEN** the baby unit drops it and changes nothing

#### Scenario: Threshold boundaries

- **WHEN** the parent sends threshold 0.0015, 1.0, 0.0014 and 1.0001
- **THEN** the baby unit applies the first two and rejects the last two

#### Scenario: Hold boundaries

- **WHEN** the parent sends hold 999, 1 000, 15 000 and 15 001 ms
- **THEN** the baby unit applies 1 000 and 15 000 ms and rejects the other two

#### Scenario: One field out of range rejects the whole request

- **WHEN** the parent sends a valid threshold with hold 20 000 ms
- **THEN** the baby unit applies neither value

#### Scenario: Value that is not a finite number

- **WHEN** the threshold or the hold is NaN, infinite, a string or null
- **THEN** the message does not parse, the baby unit drops it silently and the link stays up

#### Scenario: Oversized message

- **WHEN** a frame larger than the message bound arrives
- **THEN** the baby unit drops it before parsing

#### Scenario: Web baby takes the same change

- **WHEN** a parent changes the values of a web baby
- **THEN** the web baby applies them to that link's running gate

#### Scenario: Talk-back settings stay baby-only (attack)

- **WHEN** a trusted parent sends the change or any other message
- **THEN** talk-back on/off, volume, chime, budget and lease stay as set on the baby, a talk in progress is not extended or shortened, and no other baby setting changes

### Requirement: Remote change confirmation

The baby unit SHALL answer every accepted request with that link's status, also for unchanged values. The parent SHALL show a request as pending until a status with every requested value (compared as sent) arrives, and as failed after the core's 11 second window; it SHALL never resend or queue it. A status without a hold time is unknown. A newer request replaces a pending one.

#### Scenario: Confirmed by the status

- **WHEN** the parent sends and the baby's matching status arrives 300 ms later
- **THEN** the parent shows "Sensitivity set" and no pending state is left

#### Scenario: Same values are confirmed

- **WHEN** the parent sends the values its link already has
- **THEN** the baby answers with its status and the parent shows "Sensitivity set"

#### Scenario: Not confirmed (failure)

- **WHEN** no matching status arrives within 11 000 ms
- **THEN** the parent shows "Could not change the sensitivity. Try again." with the last reported values and does not resend

#### Scenario: Link drops during a change (failure)

- **WHEN** the link drops 2 seconds after the request
- **THEN** the parent shows the connection alerts as for any outage, shows the change as failed after 11 seconds, never resends it and shows the real values from the next status

#### Scenario: Status lost after a successful change

- **WHEN** the baby applied the request, its status was lost, and the next status carries the values
- **THEN** the parent shows the change as applied

#### Scenario: A newer request replaces a pending one

- **WHEN** the parent sends a second request while the first is pending
- **THEN** only the second is pending

#### Scenario: Older baby unit without a hold time

- **WHEN** the baby's status has no hold time and the request carries one
- **THEN** the parent shows the change as failed after 11 seconds and offers no retry loop

#### Scenario: Slider value round trip

- **WHEN** the parent sends the threshold of a slider position and the baby reports it
- **THEN** the compared values are equal and the parent shows "Sensitivity set"

### Requirement: Parents see each other's setting

Each parent's status SHALL show the other connected parent's gate read-only, as a core-derived relation to its own (`more sensitive`, `same`, `less sensitive`, no values), next to that parent's existing label. The parent screen SHALL state that this device alerts by its own setting and other parents by theirs, so quiet crying may reach only one of them.

#### Scenario: Other parent is less sensitive

- **WHEN** Dad's gate is calmer than Mum's
- **THEN** Mum's screen shows "Dad: less sensitive" and Dad's shows "Mum: more sensitive"

#### Scenario: Own-setting statement

- **WHEN** a parent opens the Sensitivity control with two parents connected
- **THEN** it states that this device alerts at its own setting and the other parent may not hear the same sounds

#### Scenario: Single parent shows no relation

- **WHEN** only one parent is connected
- **THEN** no relation line shows

#### Scenario: Older parent app

- **WHEN** a parent app does not know the new status fields
- **THEN** it ignores them and shows no error

### Requirement: Baby default and reset

The baby unit SHALL keep each pairing's last values across restarts, delete them when the parent is forgotten, and offer "Reset all parents", which clears every parent's own values so all links follow the baby's default. The baby SHALL show, per parent, one line "Changed from the parent device: {old} → {new}" without sound or dialog, until the user touches the baby's controls.

#### Scenario: Line after a parent's change

- **WHEN** parent 1 sets −30 dBFS and 10 s over −40 dBFS and 5 s
- **THEN** the baby shows the line for parent 1 and its own slider is unchanged

#### Scenario: Values survive a restart

- **WHEN** the Android baby app restarts after parent 1 changed its values
- **THEN** parent 1's link starts with those values and its "Own setting" chip is shown, without a "Changed from" line

#### Scenario: Touching the controls ends the lines

- **WHEN** the user moves the threshold slider on the baby unit
- **THEN** the "Changed from" lines are gone, and the "Own setting" chips stay

#### Scenario: Reset all parents

- **WHEN** the user taps "Reset all parents"
- **THEN** every link follows the baby default and each parent's status shows it

#### Scenario: Store write lost

- **WHEN** the app dies between the core's apply and the store write
- **THEN** the next start reads the stored values and the status shows the values in use

#### Scenario: Web baby keeps nothing after closing

- **WHEN** a web baby took a remote change and the page is closed
- **THEN** nothing of it is stored, also not in the remembered browser record

#### Scenario: A hold value without a choice

- **WHEN** a link holds a value that none of the baby's choices equals
- **THEN** the baby shows the nearest choice and keeps the exact value

#### Scenario: Forgetting a parent deletes its values

- **WHEN** the user forgets a parent on the Android baby
- **THEN** that pairing's stored values are deleted and a later pairing in the slot starts with the default

### Requirement: Baby shows which parents deviate

Until "Reset all parents" or the parent returning to the default, the baby unit SHALL show for each parent with its own values a persistent chip "Own setting" (and the risky chip when the values are risky), and SHALL label its slider "Default for new and unchanged parents". The chips SHALL NOT end when the user touches the baby's controls. Their copy SHALL be tagged `critical`.

#### Scenario: Own setting chip stays after a touch

- **WHEN** parent 1 set −20 dBFS and the user then moves the baby slider
- **THEN** parent 1's "Own setting" and risky chips are still shown and the slider shows it is the default

#### Scenario: Chip ends with the reset

- **WHEN** the user taps "Reset all parents"
- **THEN** no "Own setting" chip is shown

### Requirement: A remote change is not an alert

A remote change SHALL NOT fire an alert, acknowledge one or clear the counted history.

#### Scenario: Change in a quiet room fires no alert (failure guard)

- **WHEN** the room is quiet and the parent lowers its threshold from −40 to −55 dBFS
- **THEN** no alert fires from the change alone

#### Scenario: Change during an active alert

- **WHEN** an alert is open for this parent and it raises its threshold above the current level
- **THEN** its gate turns quiet by its normal release, the alert follows its normal lifecycle and nothing is acknowledged

#### Scenario: Longer hold during a loud gate

- **WHEN** the hold changes from 5 to 15 seconds while this parent's gate is loud
- **THEN** it stays loud until its normal release and the history is not cleared

#### Scenario: Change during Listen

- **WHEN** the parent changes the sensitivity while listening
- **THEN** the audio keeps flowing

#### Scenario: Change during a talk

- **WHEN** the parent changes the sensitivity while a talk pauses noise detection
- **THEN** the pause is unchanged and the new values apply when detection resumes

### Requirement: Sensitivity control on the parent

The parent monitoring screen SHALL offer a "Sensitivity" button next to the level meter, labelled as for this device, opening a control for the threshold and hold time that sends once on release. A threshold above −30 dBFS or a hold above 10 seconds SHALL show a warning chip, as long as this link's status is risky, in safety colours (`SafetyColors`, `--safety-*`). If the baby has not pinned this parent, the button SHALL say why it is unavailable.

#### Scenario: Hold warning

- **WHEN** the parent chooses a hold above 10 seconds
- **THEN** the chip "Alerts will come late" shows in safety colours and apply stays enabled

#### Scenario: The chip stays while the value is risky

- **WHEN** this parent's status is risky, also after the parent app restarted
- **THEN** the warning chip is shown on the monitoring screen whenever the Sensitivity control is closed

#### Scenario: No warning at the sensitive end

- **WHEN** the parent chooses −55 dBFS
- **THEN** no warning shows

#### Scenario: Warning colours do not follow night mode

- **WHEN** night mode is on and a risky value is chosen
- **THEN** the chip keeps its safety colours

#### Scenario: Legacy unpinned parent

- **WHEN** the baby has not pinned this parent device
- **THEN** the button is disabled with "Reconnect once with this baby device to change its sensitivity" and no request is sent

#### Scenario: Web parent on an Android baby

- **WHEN** a web parent paired in its pin window connects to an Android baby
- **THEN** the same control works and the baby applies the change to that link

### Requirement: One-step undo of a remote change

After its change is applied, the parent core SHALL keep this parent's previous values and offer "Undo" while its status equals the values it set, for at most 10 minutes. Undo SHALL be an ordinary request whose precondition the core checks. It SHALL NOT be stored, and it SHALL end with the link, the screen, "Reset all parents" or any differing status.

#### Scenario: Undo after a change

- **WHEN** the parent changes −40 dBFS / 5 s to −30 dBFS / 10 s and taps "Undo"
- **THEN** the parent sends −40 dBFS / 5 s, the baby applies it and "Undo" disappears

#### Scenario: Undo after the baby was reset

- **WHEN** the baby user taps "Reset all parents" after the change
- **THEN** the parent's "Undo" disappears

#### Scenario: Undo is one step

- **WHEN** the parent changes from A to B and then to C
- **THEN** "Undo" returns to B, not to A

#### Scenario: Undo expires

- **WHEN** 10 minutes pass after the change
- **THEN** "Undo" is gone

#### Scenario: Undo does not survive leaving

- **WHEN** the parent leaves the monitoring screen or the link drops
- **THEN** "Undo" is gone
