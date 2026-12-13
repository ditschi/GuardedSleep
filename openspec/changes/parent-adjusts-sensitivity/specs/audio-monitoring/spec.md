# Spec Delta

## MODIFIED Requirements

### Requirement: Sensitivity settings

The baby unit SHALL let the user set the threshold with a slider and live level preview, and the hold time to 3, 5, 10 or 15 seconds (default 5). A parent MAY set both remotely. The slider SHALL move in even steps of loudness (decibels) from about −55 dBFS (sensitive end) to about −15 dBFS; its default SHALL detect normal talking at about 2 metres on a reference phone without firing in a quiet room. Every slider threshold SHALL be accepted by both devices in every message carrying it.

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

## ADDED Requirements

### Requirement: Remote sensitivity change

While monitoring, a parent device on a verified, pinned link SHALL be able to set the baby unit's noise threshold, hold time or both. The baby unit SHALL accept the values its own Settings accept (threshold 0.0015 to 1.0, hold 1 to 15 seconds) and apply them through the same gate input as a local change. A request outside the range SHALL change nothing. A risky value SHALL show a warning and SHALL NOT be prohibited. Talk-back settings SHALL stay changeable only on the baby unit.

#### Scenario: Parent makes the baby less sensitive

- **WHEN** the baby unit has threshold −40 dBFS and hold 5 seconds and the parent sets −30 dBFS and hold 10 seconds
- **THEN** the baby unit applies both from the next sample and its status shows threshold 0.0316 and hold 10 000 ms in the same tick

#### Scenario: Parent makes the baby more sensitive

- **WHEN** the parent sets −50 dBFS while the baby unit has −40 dBFS
- **THEN** the baby unit applies it and the parent shows the new threshold line

#### Scenario: Least sensitive value is allowed with a warning

- **WHEN** the parent sets −15 dBFS, the least sensitive end of the baby slider
- **THEN** the baby unit applies it, the parent shows "The baby device may not hear quiet crying" and the apply button was never disabled

#### Scenario: Only the threshold is sent

- **WHEN** the parent changes only the threshold while the other parent has just changed the hold time to 10 seconds
- **THEN** the baby unit keeps the hold time of 10 seconds

#### Scenario: Empty request is rejected

- **WHEN** a request carries neither a threshold nor a hold time
- **THEN** the baby unit drops it and changes nothing

#### Scenario: Threshold boundaries

- **WHEN** the parent sends threshold 0.0015, 1.0, 0.0014 and 1.0001
- **THEN** the baby unit applies the first two and rejects the last two without changing the gate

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

- **WHEN** a parent changes the threshold of a web baby
- **THEN** the web baby applies it to its running gate and its status shows it

#### Scenario: Talk-back settings stay baby-only (attack)

- **WHEN** a trusted parent sends the change or any other message
- **THEN** the baby unit's talk-back on/off, volume, chime, budget and lease stay as set on the baby unit, a talk in progress is neither extended nor shortened, and every other baby setting is unchanged

### Requirement: Remote change confirmation

The baby unit SHALL answer every accepted request with its status, also for unchanged values. The parent SHALL show a request as pending until a status with every requested value (compared as sent) arrives, and as failed after the core's 11 second window; it SHALL never resend or queue it. A status without a hold time is unknown. A newer request replaces a pending one.

#### Scenario: Confirmed by the status

- **WHEN** the parent sends and the baby unit's matching status arrives 300 ms later
- **THEN** the parent shows "Sensitivity set" and no pending state is left

#### Scenario: Same values are confirmed

- **WHEN** the parent sends the values the baby unit already has
- **THEN** the baby unit answers with its status and the parent shows "Sensitivity set"

#### Scenario: Not confirmed (failure)

- **WHEN** no matching status arrives within 11 000 ms
- **THEN** the parent shows "Could not change the sensitivity. Try again." with the values the baby unit last reported and does not resend the request

#### Scenario: Link drops during a change (failure)

- **WHEN** the link drops 2 seconds after the request
- **THEN** the parent shows the connection alerts as for any outage, shows the change as failed after 11 seconds, never resends it after recovery and shows the baby unit's real values from its next status

#### Scenario: Status lost after a successful change

- **WHEN** the baby unit applied the request and its status was lost, and the next status arrives with the requested values
- **THEN** the parent shows the change as applied

#### Scenario: A newer request replaces a pending one

- **WHEN** the parent sends a second request while the first is pending
- **THEN** only the second is pending

#### Scenario: Older baby unit without a hold time

- **WHEN** the baby unit's status has no hold time and the request carries one
- **THEN** the parent shows the change as failed after 11 seconds and offers no retry loop

#### Scenario: Slider value round trip

- **WHEN** the parent sends the threshold of a slider position and the baby unit reports it
- **THEN** the compared values are equal and the parent shows "Sensitivity set"

### Requirement: Two parents change the sensitivity

Both connected parents MAY change the sensitivity. The receiving link SHALL hand the change to the baby hub, which SHALL set the shared gate with the parameters of the writing link and give them to every link; the last write in tick order wins. Every connected parent SHALL receive the result in its next status.

#### Scenario: Two parents change at once

- **WHEN** parent A sets −35 dBFS and parent B sets −25 dBFS in the same baby tick, A first
- **THEN** the shared gate ends at −25 dBFS and both parents receive one status with it

#### Scenario: Writing link's values win

- **WHEN** the second link of a hub receives a change while the first link is also active
- **THEN** the shared gate takes the values of the second link, not of the first

#### Scenario: Local and remote change meet

- **WHEN** the user changes the threshold on the baby unit in the same tick as a parent
- **THEN** the later one in tick order wins and both parents see it in the status

### Requirement: Other parents see a remote change

The status SHALL carry a change counter and who last changed the gate (`parent` or `local`, no names). A parent that sees the counter move without its own request being confirmed by that status SHALL show a silent, persistent banner until dismissed. A risky result SHALL raise one ordinary notification there. While the values are risky, every connected parent SHALL show the risky chip from the status.

#### Scenario: The other parent sees the change without acting

- **WHEN** parent A changes the threshold while parent B has the app in the background
- **THEN** B's monitoring screen shows the banner at its next status and its ongoing notification text names the change, with no sound

#### Scenario: Risky result notifies the other parent

- **WHEN** parent A makes the baby unit less sensitive than −25 dBFS
- **THEN** parent B gets one ordinary notification and the risky chip

#### Scenario: Parent that caused the change sees no banner

- **WHEN** the status that moves the counter matches this parent's pending request
- **THEN** this parent shows "Sensitivity set" and no banner

#### Scenario: Overwritten by the other parent

- **WHEN** parent B overwrites parent A's change before A's confirmation arrives
- **THEN** A shows the banner and B's values

#### Scenario: Joining later

- **WHEN** a parent connects while the baby unit's values are risky
- **THEN** it shows the risky chip from the first status and no banner

#### Scenario: Older parent app

- **WHEN** a parent app does not know the new status fields
- **THEN** it ignores them, shows no banner and no error

### Requirement: A remote change is not an alert

A remote change SHALL NOT fire an alert, acknowledge one or clear the counted history.

#### Scenario: Change in a quiet room fires no alert (failure guard)

- **WHEN** the room is quiet and the parent lowers the threshold from −40 to −55 dBFS
- **THEN** no alert fires from the change alone

#### Scenario: Change during an active alert

- **WHEN** a noisy stretch is running with an alert on the parent and the parent raises the threshold above the current level
- **THEN** the gate turns quiet by its normal release, the alert follows its normal lifecycle and the change acknowledges nothing and fires no extra alert

#### Scenario: Longer hold during a loud gate

- **WHEN** the hold time changes from 5 to 15 seconds while the gate is loud
- **THEN** the gate stays loud until its normal release and the counted history is not cleared

#### Scenario: Change during Listen

- **WHEN** the parent changes the sensitivity while listening
- **THEN** the audio keeps flowing

#### Scenario: Change during a talk

- **WHEN** the parent changes the sensitivity while a talk pauses noise detection
- **THEN** the pause is unchanged and the new values apply when detection resumes

### Requirement: Remote change notice on the baby

When a parent changed the threshold or the hold time, the baby screen SHALL show one line, "Changed from the parent device: {old} → {new}", without a sound or a blocking dialog. The baby unit SHALL persist the values with their source and the previous values, and SHALL keep the line, and the risky chip for a risky value, also after a restart, until the user touches the controls on the baby unit. A local change SHALL show no such line. There SHALL be no setting that locks remote changes.

#### Scenario: Line after a remote change

- **WHEN** the parent sets −30 dBFS and 10 s over −40 dBFS and 5 s
- **THEN** the baby screen shows "Changed from the parent device: −40 dBFS, 5 s → −30 dBFS, 10 s" and its controls show the new values

#### Scenario: Line survives a restart

- **WHEN** the Android baby app restarts after a remote change and nobody touched its controls
- **THEN** it starts with −30 dBFS and 10 s and still shows the line

#### Scenario: Touching the controls ends the line

- **WHEN** the user moves the threshold slider on the baby unit
- **THEN** the line and its risky chip are gone and the source is local

#### Scenario: Local change shows no line

- **WHEN** the user changes the threshold on the baby unit itself
- **THEN** the baby screen shows no "from the parent device" line

#### Scenario: Store write lost

- **WHEN** the baby app dies between the core's apply and the store write
- **THEN** the next start reads the stored values, the next change writes again and the status shows the values in use

#### Scenario: Web baby keeps nothing after closing

- **WHEN** a web baby took a remote change and the page is closed
- **THEN** nothing of it is stored, also not in the remembered browser record

#### Scenario: A hold value without a choice

- **WHEN** the baby unit holds a value that none of its choices equals
- **THEN** it shows the nearest choice and keeps the exact value

### Requirement: Sensitivity control on the parent

The parent monitoring screen SHALL offer a "Sensitivity" button next to the level meter. It SHALL open a control for the threshold (the baby slider's range) and the hold time (the baby's choices) and send once on release. A threshold above −25 dBFS or a hold above 10 seconds SHALL show a warning chip in safety colours (`SafetyColors`, `--safety-*`). If the baby unit has not pinned this parent, the button SHALL say why it is unavailable.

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

- **WHEN** the baby unit has not pinned this parent device
- **THEN** the button is disabled with "Reconnect once with this baby device to change its sensitivity" and no request is sent, so no failure shows

#### Scenario: Web parent on an Android baby

- **WHEN** a web parent paired in its pin window connects to an Android baby
- **THEN** the same control works and the baby unit applies the change

### Requirement: One-step undo of a remote change

After its change is applied, the parent core SHALL keep the values before it and SHALL offer "Undo" only while the baby unit's status equals the values this parent set, for at most 10 minutes. Undo SHALL be an ordinary request whose precondition the core checks, so every client shows the same state. It SHALL NOT be stored, and it SHALL end with the link, the screen or any status that differs.

#### Scenario: Undo after a change

- **WHEN** the parent changes −40 dBFS / 5 s to −30 dBFS / 10 s and taps "Undo"
- **THEN** the parent sends −40 dBFS / 5 s, the baby unit applies it and "Undo" disappears

#### Scenario: Undo after the other parent changed

- **WHEN** parent A changed and parent B then set −25 dBFS
- **THEN** A's "Undo" disappears and A cannot overwrite B's later change by it

#### Scenario: Undo is one step

- **WHEN** the parent changes from A to B and then to C
- **THEN** "Undo" returns to B, not to A

#### Scenario: Undo expires

- **WHEN** 10 minutes pass after the change
- **THEN** "Undo" is gone

#### Scenario: Undo does not survive leaving

- **WHEN** the parent leaves the monitoring screen or the link drops
- **THEN** "Undo" is gone
