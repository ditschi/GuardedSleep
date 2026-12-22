# Spec Delta

## MODIFIED Requirements

### Requirement: Invite shown by the baby unit

The baby unit SHALL show the invite as a QR code (inverted), and outside monitoring also as copyable text. While it monitors, the baby unit SHALL show an invite only as a QR code, under the rules of `parent-invite` ("Invite opened at the baby unit"). The invite SHALL be valid for 5 minutes with a visible countdown and a "Show new code" action, and each new code SHALL carry a fresh PSK.

#### Scenario: Code expires

- **WHEN** the parent scans a code whose expiry has passed
- **THEN** pairing is rejected as expired and the parent is told to show a new code on the baby unit and to check the date and time of both devices

#### Scenario: Parent clock ahead at the first pairing

- **WHEN** the parent's wall clock is 10 minutes ahead of the baby's and it scans a fresh invite with a 5-minute expiry
- **THEN** the parent refuses the code as expired, stores nothing, and suggests checking the date and time

#### Scenario: Pairing in a dark room

- **WHEN** the baby unit's screen is at 10 % auto brightness and the code is shown
- **THEN** the screen stays at 10 % until the user taps "Make code brighter"

#### Scenario: Camera allowed on first start

- **WHEN** the parent allowed the camera on the first-start screen and opens the scan screen
- **THEN** the camera starts without a permission dialog

#### Scenario: No copyable text while monitoring

- **WHEN** the baby unit monitors and shows the code of "Add parent device"
- **THEN** the screen has no "Copy", "Share" or "Save" action, and the copyable text appears only on the invite shown before monitoring
