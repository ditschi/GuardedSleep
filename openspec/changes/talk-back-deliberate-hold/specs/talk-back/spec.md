# Spec Delta

## MODIFIED Requirements

### Requirement: Push-to-talk

The parent unit SHALL offer a talk button on the monitoring screen while the link is connected and the device is unlocked, and talk SHALL run only while the button is held, except for the screen-reader path of "Screen-reader talk". Pressing SHALL ask the baby unit for a talk; the microphone SHALL be sent only after the grant and only until release; releasing SHALL end the talk at once, also after the finger slid off.

#### Scenario: Parent reassures the child

- **WHEN** the parent holds the talk button on a connected link and the baby unit grants the talk
- **THEN** the parent unit shows "Speak now", and the parent's voice plays on the baby unit until the button is released

#### Scenario: Not connected

- **WHEN** the link is not connected
- **THEN** the talk button is unavailable and pressing it sends nothing

#### Scenario: Released before the grant

- **WHEN** the parent releases the button before the baby unit granted the talk
- **THEN** the parent's microphone is never sent, and the baby unit stops its chime and plays nothing else

#### Scenario: No answer from the baby unit (failure)

- **WHEN** neither a grant nor a denial arrives within 3 seconds of the press
- **THEN** the parent unit ends the request and says that the baby device did not answer

#### Scenario: Release after ten seconds

- **WHEN** the parent releases the button 10 seconds into a talk
- **THEN** the microphone closes and the baby unit stops playing

#### Scenario: Finger slides off

- **WHEN** the finger slides off the button and lifts
- **THEN** the talk ends, and sliding up shows "Talk-back can't be locked" without locking it

## ADDED Requirements

### Requirement: Deliberate hold

The parent unit SHALL request a talk only after the talk button was held for 500 ms; Listen keeps 150 ms. A shorter press SHALL send nothing and show "Hold the button to talk". From the press the unit SHALL fill a ring around the button until activation and give one short haptic tick; with reduced motion the ring is a static indicator. The grant keeps the "Speak now" colour flip, filled ring and haptic.

#### Scenario: Press shorter than the hold

- **WHEN** the parent holds the talk button for 400 ms and releases it
- **THEN** no talk request is sent and the hint "Hold the button to talk" shows

#### Scenario: Press reaches the hold

- **WHEN** the parent holds the talk button for 500 ms
- **THEN** a talk is requested and the state is "One moment…"

#### Scenario: Ring during the hold

- **WHEN** the parent presses and keeps holding the talk button
- **THEN** a short haptic tick is felt at the press and a ring fills around the button until the talk is requested

#### Scenario: Reduced motion

- **WHEN** reduced motion is on and the parent holds the talk button
- **THEN** a static indicator shows during the hold and nothing animates

#### Scenario: Press that began on Listen (failure)

- **WHEN** a press starts on the Listen bar and slides onto the talk button
- **THEN** no talk request is sent

### Requirement: Talk only while unlocked and in front

The parent unit SHALL send a talk request only while the device is unlocked, the screen is on and the app is in front, on every path including the screen-reader path.

#### Scenario: Locked device with a screen reader (failure)

- **WHEN** the "Start talking" action is invoked while the device is locked
- **THEN** no talk request is sent

### Requirement: Screen-reader talk

For a screen-reader user the talk button SHALL offer the accessibility actions "Start talking" and "Stop talking", and a visible Stop button of at least 48 dp SHALL show while talking. "Start talking" SHALL request the talk without a hold and the talk SHALL run until Stop or the 30 second cap, with the haptics at 5 seconds left and at the cut. This is the only talk that does not end on release.

#### Scenario: Start and stop with TalkBack

- **WHEN** a TalkBack user invokes "Start talking" and later "Stop talking" or the Stop button
- **THEN** the talk runs until then and ends at once on Stop

#### Scenario: Screen-reader talk reaches the cap

- **WHEN** a screen-reader talk is not stopped
- **THEN** haptics mark 5 seconds left and the cut, and the talk ends after 30 seconds
