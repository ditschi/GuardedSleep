# Spec Delta

## MODIFIED Requirements

### Requirement: Push-to-talk

The parent unit SHALL offer a talk button on the monitoring screen while the link is connected and the device is unlocked or the monitoring screen shows over the lock screen (`lock-screen-status`), and talk SHALL run only while the button is held, except for the screen-reader path of "Screen-reader talk". Pressing SHALL ask the baby unit for a talk; the microphone SHALL be sent only after the grant and only until release; releasing SHALL end the talk at once, also after the finger slid off.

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

### Requirement: Talk ends when the hold is interrupted

The parent unit SHALL end a talk and close its microphone at once when the touch is cancelled, the app leaves the foreground, the screen turns off, a phone call starts, the microphone fails or its permission is revoked.

#### Scenario: Incoming call mid-hold

- **WHEN** a call arrives on the parent phone while the parent holds the talk button
- **THEN** the talk ends, the microphone closes and the baby unit stops playing

#### Scenario: Locked parent device (failure)

- **WHEN** someone touches the screen of the parent device over the system lock screen, with no monitoring screen shown over it
- **THEN** no talk request is sent and the baby unit plays nothing

### Requirement: Talk only while unlocked and in front

The parent unit SHALL send a talk request only while the screen is on, the app is in front and the device is unlocked or the monitoring screen shows over the lock screen (`lock-screen-status`), on every path including the screen-reader path. Over the lock screen a talk that first needs the microphone permission SHALL ask for an unlock before the permission request.

#### Scenario: Locked device with a screen reader (failure)

- **WHEN** the "Start talking" action is invoked while the device is locked and no monitoring screen shows over the lock screen
- **THEN** no talk request is sent

#### Scenario: Screen reader on the monitor over the lock screen

- **WHEN** the "Start talking" action is invoked on the monitoring screen shown over the lock screen
- **THEN** the talk starts as on the unlocked monitor
