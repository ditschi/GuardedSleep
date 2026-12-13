# Spec Delta

## MODIFIED Requirements

### Requirement: Sensitivity settings

The baby unit SHALL let the user set the threshold with a slider and live level preview, and the hold time to 3, 5, 10 or 15 seconds (default 5), the default for parents without their own. The slider SHALL move in even steps of loudness (decibels) from about −55 to −15 dBFS; its default SHALL detect normal talking at about 2 metres on a reference phone without firing in a quiet room. Every slider threshold SHALL be accepted by both devices.

#### Scenario: Setting up a noisy room

- **WHEN** the user moves the threshold slider while the room is quiet
- **THEN** the live preview shows the current level against the new threshold

#### Scenario: Slider halfway

- **WHEN** the user sets the slider to its middle
- **THEN** the threshold is halfway between both ends in decibels, not in linear level

#### Scenario: Most sensitive setting reaches the parent (failure guard)

- **WHEN** the user sets the most sensitive threshold
- **THEN** the parent still receives and shows the baby unit's status, including battery and microphone state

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
- **THEN** each parent gets its alert at the time its own gate opens and audio for its own hold and tail

#### Scenario: Different hold times

- **WHEN** A has hold 3 s and B has 10 s and the sound stops
- **THEN** A's audio ends after its hold and B's after its own

#### Scenario: Newly paired parent gets the default

- **WHEN** a third pairing replaces a forgotten one
- **THEN** it starts with the baby's default values

#### Scenario: Web baby has one parent

- **WHEN** the baby is the web client
- **THEN** its single parent link has its own values and the same behaviour applies

### Requirement: Shared event across gates

One sound SHALL be one event for all parents: the hub SHALL allocate one event number when the first gate opens and reuse it while any gate is loud, so every parent's `noise_alert` for it carries that number. When one parent acknowledges it, the other parents' open alerts for the same event SHALL end as today (`NoiseAckedElsewhere`). The missed-events log SHALL record the event once.

#### Scenario: Acknowledging ends the other's open alert

- **WHEN** both gates opened for the same sound and parent A acknowledges
- **THEN** B's open alert for that event ends

#### Scenario: A later gate joins the event

- **WHEN** A's gate opens and B's opens 4 s later while the sound continues
- **THEN** both alerts carry the same event number

#### Scenario: A gate opens after the acknowledgement

- **WHEN** A acknowledged and B's gate opens for the same continuing sound
- **THEN** B's alert arrives already marked acknowledged elsewhere and does not ring

#### Scenario: A new sound after silence is a new event

- **WHEN** every gate has been quiet and a sound opens one gate again
- **THEN** a new event number is allocated

#### Scenario: Only one parent's gate opened

- **WHEN** A acknowledges an event that only A's gate opened
- **THEN** B sees nothing and the event ends for A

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

The baby unit SHALL keep each pairing's last values across restarts and SHALL offer "Reset all parents", which clears every parent's own values so all links follow the baby's default. The baby SHALL show, per parent, one line "Changed from the parent device: {old} → {new}" without sound or dialog, and a risky value its chip, until the user touches the baby's controls.

#### Scenario: Line after a parent's change

- **WHEN** parent 1 sets −30 dBFS and 10 s over −40 dBFS and 5 s
- **THEN** the baby shows the line for parent 1 and its own slider is unchanged

#### Scenario: Values survive a restart

- **WHEN** the Android baby app restarts after parent 1 changed its values
- **THEN** parent 1's link starts with those values and the line is still shown

#### Scenario: Touching the controls ends the lines

- **WHEN** the user moves the threshold slider on the baby unit
- **THEN** the lines and their chips are gone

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

The parent monitoring screen SHALL offer a "Sensitivity" button next to the level meter, labelled as for this device. It SHALL open a control for the threshold (the baby slider's range) and the hold time (the baby's choices) and send once on release. A threshold above −25 dBFS or a hold above 10 seconds SHALL show a warning chip in safety colours (`SafetyColors`, `--safety-*`). If the baby has not pinned this parent, the button SHALL say why it is unavailable.

#### Scenario: Hold warning

- **WHEN** the parent chooses a hold above 10 seconds
- **THEN** the chip "Alerts will come late" shows in safety colours and apply stays enabled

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
