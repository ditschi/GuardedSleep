# Spec Delta

## MODIFIED Requirements

### Requirement: Local noise detection

While monitoring, the baby unit SHALL capture audio continuously and analyse it on the device. Each level sample SHALL count for the time since the previous sample, at most 1 second. For the loud-time rule only, a loud sample that follows a quiet one SHALL count at most 100 ms, so a lone loud sample after a gap in the samples never counts as a second of loud time.

#### Scenario: Door slams

- **WHEN** a single loud sound lasts shorter than the hold time
- **THEN** no noise event is sent

#### Scenario: Lone knock after a gap in the samples

- **WHEN** samples stop for 1.8 seconds and then one loud sample arrives
- **THEN** the loud time grows by at most 100 ms

#### Scenario: Throttled tab, alternating loud samples

- **WHEN** samples arrive twice per second and every second one is loud
- **THEN** the gate turns loud no later than 5 seconds after the first loud sample

#### Scenario: Baby cries

- **WHEN** the level stays above the threshold for the hold time
- **THEN** the baby unit sends a noise event with its level to the parent

#### Scenario: Talking with natural pauses

- **WHEN** people talk near the baby unit with pauses of up to half a second between words, the level is above the threshold for 5.2 seconds within 6 seconds, and the hold time is 5 seconds
- **THEN** the gate turns loud when the loud time reaches 5 seconds and the baby unit sends a noise event

#### Scenario: Crying after a long noisy background (failure guard)

- **WHEN** a TV kept the level above the threshold for 2 seconds in every 30 seconds during the last minute and then the child cries continuously
- **THEN** the gate turns loud no later than one hold time plus one sample after the crying started

#### Scenario: Sparse samples

- **WHEN** level samples arrive only once per second (a throttled browser tab) and the child cries continuously
- **THEN** the gate still turns loud after the hold time

#### Scenario: Continuous sound shorter than the hold time

- **WHEN** a continuous sound lasts 4 seconds and the hold time is 5 seconds
- **THEN** no noise event is sent

#### Scenario: Occasional knocks

- **WHEN** short knocks above the threshold add up to less than the hold time in every window of the window setting
- **THEN** no noise event is sent
- **WHEN** a sample at or above the threshold arrives while no noisy stretch runs
- **THEN** a noisy stretch starts at that sample

### Requirement: Noise gate turns loud

The noise gate SHALL turn loud on a sample at or above the threshold when the noisy stretch has lasted the hold time and the samples cover at least half of the last hold time, or when the loud time within the last W seconds is at least the hold time. Loud time from before the last quiet or talk-back restart SHALL NOT count.

#### Scenario: Gate turns loud after hold time and coverage

- **WHEN** the noisy stretch has lasted the hold time and samples at or above the threshold cover at least half of the last hold time
- **THEN** the gate turns loud on the next sample at or above the threshold

#### Scenario: Coverage counts only the last hold time

- **WHEN** a long earlier stretch had sparse samples above the threshold and the last hold time is fully covered
- **THEN** the gate turns loud, because only the last hold time counts

#### Scenario: Old loud time leaves the window

- **WHEN** the hold time is 5 seconds, the window is 30 seconds, and a cry of 3 seconds at 0 s is followed by another cry of 3 seconds at 31 s
- **THEN** the gate stays quiet, because the first cry has left the window
- **WHEN** the second cry comes at 25 s instead
- **THEN** the gate turns loud at 26.9 s

## ADDED Requirements

### Requirement: Intermittent sound adds up

The loud time SHALL add up over pauses: pauses of any length inside the window SHALL NOT reset the count. The existing rule SHALL keep counting coverage over the last hold time only, never over the window. Changing the window, the hold time or the threshold SHALL NOT fire an alert by itself.

#### Scenario: Short cries with pauses add up

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 3 seconds off from 0 s (cries at 0 to 2, 5 to 7 and 10 to 12 seconds)
- **THEN** the gate turns loud at 10.9 s and the parent receives one noise event

#### Scenario: Window of twice the hold time keeps the old coverage

- **WHEN** the hold time is 5 seconds, the window is 10 seconds and the child cries 2 seconds on and 3 seconds off for 60 seconds
- **THEN** the gate stays quiet, because a window of 10 seconds never holds more than 4 seconds of loud time and the pauses of 3 seconds end every stretch

#### Scenario: Sparse cries never add up (failure guard)

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds every 20 seconds for 5 minutes
- **THEN** the gate stays quiet and no noise event is sent

#### Scenario: Continuous cry opens at the hold time

- **WHEN** the hold time is 5 seconds and a continuous cry starts at 0 s
- **THEN** the gate turns loud at 4.9 s, when the loud time reaches 5.0 seconds (100 ms earlier than the former rule, which opened at 5.0 s)

#### Scenario: Background loud for a quarter of the time alerts

- **WHEN** the hold time is 5 seconds, the window is 20 seconds (the default) and a fan keeps the level above the threshold for 1 second in every 4 seconds from 0 s
- **THEN** the gate turns loud at 16.9 s, when the loud time reaches 5 seconds, and setting the window to 10 seconds stops these alerts

#### Scenario: Dense sound opens as today (union)

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 1.5 seconds off from 0 s
- **THEN** the gate turns loud at 5.0 s, because the existing rule opens first and the window rule alone would open at 7.9 s

#### Scenario: Old rule coverage stays within the last hold time

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the level is above the threshold for 0.5 seconds in every 2.0 seconds from 0 s (a pause of 1.6 s never expires the stretch)
- **THEN** the gate turns loud at 18.4 s, when the loud time reaches 5.0 seconds, and not at 8.4 s, where the whole window holds 2.5 seconds but the last hold time holds only 1.5 seconds

#### Scenario: Changing the window fires no alert (failure guard)

- **WHEN** the window changes from 30 seconds to 10 seconds, or the hold time from 5 seconds to 1 second, while the room is quiet
- **THEN** no noise event starts from the change alone

### Requirement: The count restarts only when the gate turns quiet

The gate SHALL turn quiet as before, 2 seconds after the last sample at or above the threshold, and the audio tail, the loud flag in the heartbeat and the claim span SHALL end at the same moments as before. The count SHALL restart when the gate turns quiet and after a talk-back restart, and SHALL NOT restart when the noisy stretch expires without the gate being loud.

#### Scenario: Loud time is not counted again after the gate turns quiet

- **WHEN** a cry from 0 to 6 s opened the gate (last loud sample at 5.9 s, event window until 125.9 s), the gate turned quiet at 7.9 s, and a cry of 2 seconds follows at 130 s
- **THEN** the gate stays quiet, because the loud time of the first cry was dropped when the gate turned quiet and the sound is after the event window

#### Scenario: Stretch expiry keeps the loud time

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 3 seconds off from 0 s, so that the noisy stretch expires in every pause
- **THEN** the loud time is not cleared by the expiry and the gate turns loud at 10.9 s

#### Scenario: Gate still turns quiet after 2 seconds

- **WHEN** the gate is loud and no sample reaches the threshold for 2 seconds
- **THEN** the gate turns quiet at that sample, whatever the window

### Requirement: Window setting

The window W SHALL be a gate value next to the threshold and the hold time, per link like the hold time, from 2 seconds to 60 seconds, default 20 seconds, and SHALL be at least twice the hold time. An invalid pair SHALL be rejected as a whole. A stored setting from before this change without a window SHALL use 20 seconds.

#### Scenario: Fresh baby unit

- **WHEN** a baby unit is paired and nobody changed the setting
- **THEN** the window is 20 seconds

#### Scenario: Window of twice the hold time is accepted

- **WHEN** a window of 10 000 ms is set with a hold time of 5 000 ms, or a window of 30 000 ms with a hold time of 15 000 ms
- **THEN** both are accepted

#### Scenario: Window below twice the hold time is rejected

- **WHEN** a window of 9 000 ms is set with a hold time of 5 000 ms, or a window of 29 000 ms with a hold time of 15 000 ms
- **THEN** the whole message is rejected and nothing changes

#### Scenario: Window range

- **WHEN** a window of 60 000 ms is set
- **THEN** it is accepted
- **WHEN** a window of 60 001 ms is set
- **THEN** it is rejected

#### Scenario: Two parents with different windows

- **WHEN** parent A has a window of 30 seconds, parent B 10 seconds, both have the hold time of 5 seconds, and the child cries 2 seconds on and 3 seconds off
- **THEN** A's gate turns loud at 10.9 s and B's gate never turns loud

#### Scenario: Setting stored before this change

- **WHEN** a baby unit starts with a stored setting that has no window
- **THEN** the window is 20 seconds and it is written with the next change

#### Scenario: Window beyond the sample buffer

- **WHEN** the window is 60 seconds and samples arrive every 100 ms, or every 50 ms
- **THEN** the loud time of the whole 60 seconds is counted

### Requirement: Window checks and hold changes

The core SHALL check the range (and the pair rule when a message carries both values) in the one function that checks the other gate values, and the rule against the stored hold time in one resolver, both shared by the local and the remote change. A hold-only change SHALL raise a too small stored window to twice the hold time; the core SHALL NOT lower it.

#### Scenario: Hold time raised above half the window

- **WHEN** the stored window is 20 seconds and the hold time alone is changed to 15 seconds
- **THEN** the stored window becomes 30 seconds and the status shows 30 seconds

#### Scenario: Window below twice the stored hold time is rejected

- **WHEN** the stored hold time is 5 000 ms and a request carries only a window of 9 000 ms
- **THEN** the whole message is rejected and nothing changes

### Requirement: Re-report after an alert

While a link's event window is open, its gate SHALL turn loud again when the loud time since the gate turned quiet reaches 1 second instead of the hold time, at most once per 30 seconds per link (reported at exactly 30.0 seconds). The event window SHALL run 120 seconds from the last loud sample of a full alarm; a re-report SHALL NOT extend it. Only the baby SHALL decide what is a re-report.

#### Scenario: Short sound after an alert is re-reported

- **WHEN** a cry from 0 to 8 s opened the gate at 4.9 s with event E1, the gate turned quiet at 9.9 s, and a sound of 1.2 seconds starts at 50 s
- **THEN** the gate turns loud at 50.9 s and the parent receives a `noise_alert` for event E1 with the re-report marker

#### Scenario: First re-report after the alert is not delayed

- **WHEN** a cry from 0 to 8 s opened the gate at 4.9 s, the gate turned quiet at 9.9 s, and a sound of 1.2 seconds starts at 12 s
- **THEN** the gate turns loud at 12.9 s with the re-report marker, because no earlier re-report limits it

#### Scenario: Event window boundary

- **WHEN** the last loud sample of the full alarm was at 7.9 s and a sound whose loud time reaches 1 second at 127.8 s
- **THEN** it is a re-report of the same event
- **WHEN** the loud time of a sound reaches 1 second only at 127.9 s or later
- **THEN** it is not a re-report and reports nothing unless it lasts the hold time, when it opens a new event with a new event number

#### Scenario: Re-report does not extend the event window

- **WHEN** the event window of a full alarm with its last loud sample at 7.9 s is open, a re-report happens at 120.0 s, and its sound lasts until 121.1 s
- **THEN** the event window still ends at 127.9 s, and a sound whose loud time reaches 1 second at 130 s is not a re-report

#### Scenario: Cough inside the event window (failure guard)

- **WHEN** a single sound of 0.8 seconds comes inside the event window
- **THEN** the gate stays quiet and nothing is sent

#### Scenario: No alert before (failure guard)

- **WHEN** no alert happened and a sound of 1 second comes
- **THEN** the gate stays quiet, because the hold time applies

#### Scenario: Loud time of the first cry does not count

- **WHEN** an alert happened and 0.9 seconds of loud time follow after the gate turned quiet
- **THEN** nothing is reported
- **WHEN** the loud time reaches 1.0 second
- **THEN** the sound is re-reported

#### Scenario: Re-report at most once per 30 seconds

- **WHEN** the window is 30 seconds, a re-report happened at 50.9 s, the gate turned quiet at 53.1 s, and a sound of 2 seconds comes at 60.0 s
- **THEN** it is not reported and the gate stays quiet, and its loud time stays in the window
- **WHEN** a knock of 0.1 seconds comes at 80.8 s (29.9 seconds after the re-report)
- **THEN** nothing is reported
- **WHEN** the knock comes at 80.9 s instead (30.0 seconds after the re-report)
- **THEN** it opens the gate and sends a second re-report for the same event

#### Scenario: Crying all night gives at most four re-reports per event window (failure guard)

- **WHEN** a sound of 1.2 seconds comes every 20 seconds for 2 minutes inside an event window of 120 seconds
- **THEN** the parent receives at most one re-report per 30 seconds, so at most 4 in the event window

### Requirement: A re-report continues the event

A re-report SHALL carry the event number of the link's latest full alarm, start no new missed-events entry on a trusted link and send a `noise_alert` with the re-report marker. A re-report on a link that is not trusted SHALL count as a missed sound in the missed-events report (count, maximum level, offset).

#### Scenario: Re-report keeps the claim calm

- **WHEN** parent A acknowledged an event at 8 s, parent B was silenced by A's claim, and a short sound returns at 50.9 s so that both gates re-report
- **THEN** A receives its re-report with its own event number and B receives no tone and no vibration

#### Scenario: Re-report during an outage is a missed sound

- **WHEN** the link to the parent is down at 50.9 s and the gate re-reports there
- **THEN** the missed-events report counts the sound (count, maximum level, offset) and the parent sees it after the recovery
- **WHEN** the link comes up while the gate is loud from that re-report
- **THEN** the baby sends a normal noise event, and a missed-events report first

### Requirement: A sustained sound after an alert is a full alarm

The loud time and the noisy stretch SHALL keep counting through the re-report. The baby SHALL send a normal `noise_alert` without the marker, a full alarm that rings every parent (also one silenced by another parent's claim), when either the old rule holds (stretch lasted the hold, loud samples cover half of the last hold) or the loud time since the gate turned quiet reaches the hold, whichever comes first. The 30-second limit SHALL NOT hold it back.

#### Scenario: Sustained cry after an alert gives a re-report and then a full alarm

- **WHEN** the hold time is 5 seconds, a cry from 0 to 8 s opened the gate at 4.9 s, the gate turned quiet at 9.9 s, and a cry of 6 seconds starts at 50 s
- **THEN** the parent receives a `noise_alert` with the re-report marker at 50.9 s, and a normal `noise_alert` without the marker at 54.9 s, when the loud time since the gate turned quiet reaches 5.0 seconds
- **WHEN** the cry lasts only 4.5 seconds
- **THEN** only the re-report at 50.9 s is sent

#### Scenario: Dense sound after an alert upgrades as today

- **WHEN** the hold time is 5 seconds, the window is 30 seconds, an alert happened, the gate has turned quiet, and a sound of 2 seconds on and 1.5 seconds off starts at t0 (loud samples t0+0.0 to t0+1.9, t0+3.5 to t0+5.4)
- **THEN** the parent receives the re-report at t0+0.9 s, and a normal `noise_alert` without the marker at t0+5.0 s, where the old rule holds (the stretch lasted the hold and loud samples cover at least half of the last hold), the same offset as in "Dense sound opens as today (union)"
- **THEN** the loud time alone would reach the hold only at t0+7.9 s, so the upgrade does not wait for it

#### Scenario: Sustained cry after an alert rings the silenced parent

- **WHEN** parent A acknowledged the first event at 8 s, parent B was silenced by A's claim, and a cry of 6 seconds starts at 50 s
- **THEN** the re-report at 50.9 s gives B no tone and no vibration, and the full alarm at 54.9 s rings B, while A, whose event is still running under the parent's 120-second rule, gets a continuation as today

#### Scenario: A cry of minutes inside the event window always reaches a full alarm (failure guard)

- **WHEN** an alert with its last loud sample at 7.9 s was followed by a re-report at 50.9 s, the gate turned quiet at 53.1 s, and a continuous cry of 3 minutes starts at 60 s, where the 30-second limit still holds back a re-report
- **THEN** the limit does not hold it back and a full alarm is sent at 64.9 s, when the loud time since the gate turned quiet reaches 5.0 seconds
