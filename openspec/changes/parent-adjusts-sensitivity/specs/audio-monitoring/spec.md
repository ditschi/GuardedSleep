# Spec Delta

## ADDED Requirements

### Requirement: Remote sensitivity change

While monitoring, a parent device on a verified, pinned link SHALL be able to set the baby unit's noise threshold and hold time. The baby unit SHALL accept exactly the values its own Settings accept (threshold 0.0015 to 1.0, hold 1 to 15 seconds), apply them through the same gate input as a local change and confirm them in its status. A request outside the range SHALL change nothing, and a risky value SHALL show a warning and SHALL NOT be prohibited.

#### Scenario: Parent makes the baby less sensitive

- **WHEN** the baby unit has threshold −40 dBFS and hold 5 seconds and the parent sets −30 dBFS and hold 10 seconds
- **THEN** the baby unit applies both from the next sample, its status shows threshold 0.0316 and hold 10 000 ms in the same tick, and the parent shows "Sensitivity set" with the new values

#### Scenario: Parent makes the baby more sensitive

- **WHEN** the parent sets −50 dBFS while the baby unit has −40 dBFS
- **THEN** the baby unit applies it and the parent shows the new threshold line

#### Scenario: Least sensitive value is allowed with a warning

- **WHEN** the parent sets −15 dBFS, the least sensitive end of the baby slider
- **THEN** the baby unit applies it, the parent shows the warning "The baby device may not hear quiet crying" and the apply button was never disabled

#### Scenario: Only one field changed

- **WHEN** the parent changes only the threshold
- **THEN** the message carries the hold time the baby unit last reported and the baby unit's hold time stays 5 seconds

#### Scenario: Untrusted link is ignored (attack)

- **WHEN** a link whose attempt is verified but whose parent secret is not pinned, or whose proof was not passed on this attempt, sends the change
- **THEN** the baby unit ignores it, the gate stays as it was and no status is sent for it

#### Scenario: Mailbox never carries it (attack)

- **WHEN** the change arrives sealed in a signaling envelope through a mailbox
- **THEN** the baby unit drops it and the gate stays as it was

#### Scenario: Talk-back settings stay baby-only (attack)

- **WHEN** a trusted parent sends the change or any other message
- **THEN** the baby unit's talk-back on/off, volume and chime stay as set on the baby unit, and every other baby setting stays unchanged

#### Scenario: Threshold boundaries

- **WHEN** the parent sends threshold 0.0015, 1.0, 0.0014 and 1.0001
- **THEN** the baby unit applies the first two and rejects the last two without changing the gate

#### Scenario: Hold boundaries

- **WHEN** the parent sends hold 999, 1 000, 15 000 and 15 001 ms
- **THEN** the baby unit applies 1 000 and 15 000 ms and rejects the other two

#### Scenario: One field out of range rejects the whole request

- **WHEN** the parent sends a valid threshold with hold 20 000 ms
- **THEN** the baby unit applies neither value

#### Scenario: Message that is not a number

- **WHEN** the threshold or the hold is not a finite number
- **THEN** the message does not parse, the baby unit drops it and the link stays up

#### Scenario: Rate limit per link

- **WHEN** the parent sends at t0, t0 + 999 ms and t0 + 1 000 ms
- **THEN** the baby unit applies the first and the third and does not let the second move its timer

#### Scenario: Parent core refuses a request that comes too soon

- **WHEN** the parent asks again 500 ms after a request
- **THEN** nothing is sent, the parent shows that it is too soon and the first request stays pending

#### Scenario: Each parent link has its own limit

- **WHEN** parent A sends at t0 and parent B at t0 + 100 ms
- **THEN** the baby unit applies both and the later one in tick order wins

#### Scenario: Confirmed by the status

- **WHEN** the parent sends and the baby unit's matching status arrives 300 ms later
- **THEN** the parent shows "Sensitivity set" and no pending state is left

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

#### Scenario: Two parents change at once

- **WHEN** parent A sets −35 dBFS and parent B sets −25 dBFS in the same baby tick, A first
- **THEN** the shared gate ends at −25 dBFS, both parents receive one status with it, A's screen shows "Changed on another parent device" and B's shows "Sensitivity set"

#### Scenario: The other parent sees the change without acting

- **WHEN** parent A changes the threshold while parent B watches the monitoring screen
- **THEN** B's sound strip shows the new threshold line with the next status, within one heartbeat, with no notification and no sound

#### Scenario: Local and remote change meet

- **WHEN** the user changes the threshold on the baby unit in the same tick as a parent
- **THEN** the later one in tick order wins and both parents see it in the status

#### Scenario: The web baby takes the same change

- **WHEN** a parent changes the threshold of a web baby
- **THEN** the web baby applies it to its running gate and its status shows it

### Requirement: A remote change is not an alert

A remote change SHALL NOT fire an alert, acknowledge one or clear the counted history, and talk-back settings SHALL stay changeable only on the baby unit.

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

When a parent changed the threshold or the hold time, the baby screen SHALL show one line, "Changed from the parent device: {old} → {new}", without a sound or a blocking dialog, until the next change or the end of monitoring. The slider and hold choice SHALL show the new values. A remote change SHALL persist like a local one. A local change SHALL show no such line. There SHALL be no setting on the baby unit that locks remote changes.

#### Scenario: Line after a remote change

- **WHEN** the parent sets −30 dBFS and 10 s over −40 dBFS and 5 s
- **THEN** the baby screen shows "Changed from the parent device: −40 dBFS, 5 s → −30 dBFS, 10 s" and its controls show the new values

#### Scenario: Persisting across a restart

- **WHEN** the Android baby app restarts after a remote change
- **THEN** it starts with −30 dBFS and 10 s and shows no line

#### Scenario: Local change shows no line

- **WHEN** the user changes the threshold on the baby unit itself
- **THEN** the baby screen shows no "from the parent device" line

#### Scenario: Web baby keeps nothing after closing

- **WHEN** a web baby took a remote change and the page is closed
- **THEN** nothing of it is stored, as for its local settings

#### Scenario: A hold value without a choice

- **WHEN** the baby unit holds a value that none of its choices equals
- **THEN** it shows the nearest choice and keeps the exact value

### Requirement: Sensitivity control on the parent

The parent monitoring screen SHALL offer a "Sensitivity" button next to the level meter and its threshold line. It SHALL open a control for the threshold and the hold time that previews the threshold against the sound strip, offers the same hold choices as the baby unit and sends once on release. A risky value (a threshold above −25 dBFS or a hold above 10 seconds) SHALL show a warning chip in safety colours (`SafetyColors`, `--safety-*`, never the colour scheme or night mode).

#### Scenario: Hold warning

- **WHEN** the parent chooses a hold above 10 seconds
- **THEN** the chip "Alerts will come late" shows in safety colours and apply stays enabled

#### Scenario: No warning at the sensitive end

- **WHEN** the parent chooses −55 dBFS
- **THEN** no warning shows

#### Scenario: Warning colours do not follow night mode

- **WHEN** night mode is on and a risky value is chosen
- **THEN** the chip keeps its safety colours

### Requirement: One-step undo of a remote change

After a change, "Undo" SHALL return to the values before this parent's last change, one step only, and SHALL be offered only while the baby unit's status equals the values this parent set. Undo SHALL be an ordinary request and SHALL NOT be stored.

#### Scenario: Undo after a change

- **WHEN** the parent changes −40 dBFS / 5 s to −30 dBFS / 10 s and taps "Undo"
- **THEN** the parent sends −40 dBFS / 5 s, the baby unit applies it and "Undo" disappears

#### Scenario: Undo after the other parent changed

- **WHEN** parent A changed and parent B then set −25 dBFS
- **THEN** A's "Undo" disappears and A cannot overwrite B's later change by it

#### Scenario: Undo is one step

- **WHEN** the parent changes from A to B and then to C
- **THEN** "Undo" returns to B, not to A

#### Scenario: Undo does not survive leaving

- **WHEN** the parent leaves the monitoring screen or the link drops
- **THEN** "Undo" is gone
