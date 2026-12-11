## RENAMED Requirements

- FROM: `### Requirement: Talk cooldown and budget`
- TO: `### Requirement: Talk budget`

## MODIFIED Requirements

### Requirement: Talk budget

A new talk request SHALL be granted as soon as the previous talk has ended, within the budget: across all parent links, talks SHALL pause noise detection for at most 90 seconds within any 10 minutes, and a request beyond it SHALL be denied. A talk released before its grant SHALL count toward the budget. On a budget denial the parent unit SHALL say when talk-back is available again and offer Listen.

#### Scenario: Talk again right after a slip

- **WHEN** the parent releases the talk button at 00:05 by accident and holds it again at 00:06
- **THEN** after the 500 ms hold the request is sent and granted and the parent speaks again, with no wait message and no denial

#### Scenario: Chained presses while the baby cries (failure)

- **WHEN** one or two parents press and release the talk button as often as they can for 10 minutes and the baby starts crying at minute 3
- **THEN** a noise alert reaches the parents no later than 92 seconds (the 90-second budget plus the 2-second tail) after the cry started

#### Scenario: Budget used up

- **WHEN** talks have paused noise detection for 90 seconds within the last 10 minutes
- **THEN** the next talk request is denied, the parent sees when talk-back is available again and is offered Listen, and noise detection keeps running

### Requirement: Half duplex

While the parent holds the talk button, the parent unit SHALL NOT play the baby's audio and SHALL keep showing the live level meter. After release it SHALL resume the previous listening state; if the parent was not listening, it SHALL listen for 60 seconds so the parent hears the child's reaction (requirement "After-talk listening is shown apart from sending").

#### Scenario: Parent was listening

- **WHEN** the parent listens with the lock on, holds the talk button and releases it
- **THEN** the baby's audio is silent on the parent unit while the button is held and plays again after release

#### Scenario: Reaction after the talk

- **WHEN** the parent was not listening and releases the talk button
- **THEN** the parent unit listens for 60 seconds and then stops, unless the parent keeps listening or stops earlier

### Requirement: Alerts take precedence over talk

A talk press SHALL count as acknowledgment of the running noise event for that parent. Any alert sound or vibration on the parent unit SHALL end a running talk first and then play at its normal level. A test alert SHALL be unavailable while a talk runs. After a talk, the parent unit's alert audio SHALL play on the same output at the same level as before.

#### Scenario: Battery warning during a talk

- **WHEN** a baby battery warning with sound is due on the parent unit while the parent holds the talk button
- **THEN** the talk ends, the microphone closes, and then the warning plays

#### Scenario: Alert audio after a talk (failure)

- **WHEN** a noise alert plays on the parent unit after a talk ended
- **THEN** it plays on the same output and at the same level as before the talk

### Requirement: After-talk listening is shown apart from sending

Releasing the talk control SHALL end sending at once, whatever the hold length, and the tile SHALL leave the speaking look in the same step. When the parent was not already listening, the tile SHALL read "Listening · {seconds} s" with the listening look and a Stop control for the 60 s listen, then return to "Hold to talk"; Stop ends it at once. Pressing it during the listen starts a new request; the countdown restarts at that release. The browser parent SHALL behave the same.

#### Scenario: Hold 5 s

- **WHEN** the parent holds the talk control from 0 s and releases at 5.0 s
- **THEN** the talk ends with reason `released` at 5.0 s, the tile reads "Listening · 60 s" counting down with a Stop control, and at 65.0 s it reads "Hold to talk"

#### Scenario: Hold 12 s

- **WHEN** the grant allows 30 s and the parent releases at 12.0 s
- **THEN** the talk ends at 12.0 s and the 60 s listen starts at 12.0 s

#### Scenario: Talk again while listening

- **WHEN** the parent holds the talk control 20 s into the listen and releases it later
- **THEN** the countdown goes, the talk starts after the hold, and after the release the countdown starts again from 60 s

#### Scenario: Stop the after-talk listen

- **WHEN** the parent taps Stop 10 s into the listen
- **THEN** the audio stops at once and the tile reads "Hold to talk"

#### Scenario: Parent was already listening

- **WHEN** the parent listened on purpose before the talk, talks and releases
- **THEN** no countdown shows and listening simply continues

#### Scenario: Keep listening

- **WHEN** the parent taps the keep-listening line during the countdown
- **THEN** the countdown disappears and the listen control reads on

#### Scenario: Web shows after-talk listening

- **WHEN** the browser parent releases the talk control
- **THEN** its tile shows the same listening look, 60 s countdown and Stop control

## ADDED Requirements

### Requirement: After-talk listening does not acknowledge

The acknowledgment by a talk press SHALL last only while the talk runs. The after-talk listen SHALL NOT acknowledge the running noise event: when it ends or the parent stops it while the event still runs, that parent's normal alert chain SHALL start.

#### Scenario: Parent fell asleep after talking (failure)

- **WHEN** a noise event starts at 2 s, the parent holds the talk button from 3 s to 8 s, does not touch the phone again, and the child is still crying at 68 s
- **THEN** the alert stops while the parent talks, and that parent's normal alert chain starts at 68 s when the after-talk listen ends

#### Scenario: Cry ends during the after-talk listen

- **WHEN** the parent talked during a noise event and the child stops crying 30 s into the after-talk listen and stays quiet
- **THEN** no alert sound or vibration starts when the listen ends, because the child has not been loud for more than 13 s

#### Scenario: Stop while the cry goes on

- **WHEN** the parent taps Stop during the after-talk listen while the noise event still runs
- **THEN** that parent's normal alert chain starts at once

### Requirement: Talk never silences other parents or fault alarms

Neither a talk nor an after-talk listen SHALL silence noise alerts on another parent device beyond the noise pause of the talk itself, and neither SHALL delay or silence a connection alarm or a battery warning.

#### Scenario: Other parent keeps alerts

- **WHEN** parent A talks and then listens after the talk, and a cry starts 5 s after A's release
- **THEN** parent B, who does not listen, gets a noise alert for that cry

#### Scenario: Link loss during the after-talk listen (failure)

- **WHEN** the link of parent A drops during A's after-talk listen
- **THEN** the connection status and alarm apply at once, as without a listen

#### Scenario: Battery warning during the after-talk listen

- **WHEN** a baby battery warning with sound is due during the after-talk listen
- **THEN** it plays as without a listen

### Requirement: After-talk listen is felt at its end and survives the lock

When the listen ends on its own, the parent unit SHALL vibrate once briefly; the browser parent only where it can vibrate. Locking the phone SHALL NOT end the listen.

#### Scenario: End of the listen is felt

- **WHEN** the after-talk listen ends at 65.0 s and no noise event runs
- **THEN** the parent phone vibrates once briefly and the monitor is in its normal state

#### Scenario: Locked phone keeps listening

- **WHEN** the parent locks the phone 30 s into the listen
- **THEN** the listen goes on until 60 s
