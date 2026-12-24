# Spec Delta

## ADDED Requirements

### Requirement: Kiosk during a baby-unit invite

As the one exception to the 30 s lock of "Baby kiosk": while the code or the confirmation of a baby-unit invite (`parent-invite`) is in front, the kiosk SHALL NOT lock by itself and SHALL show at low brightness (about 10 %), raised only by the user's tap on "Make code brighter". When the invite ends in any way, the kiosk brightness SHALL be restored and the 30 s lock SHALL run again. The invite SHALL make no sound and no vibration.

#### Scenario: Code on screen for a minute

- **WHEN** the baby unit shows an invite code at 19:30:00 and nobody touches it until 19:31:00
- **THEN** the kiosk has not locked and the code is still shown at about 10 % brightness

#### Scenario: Brightness restored after the invite

- **WHEN** the user tapped "Make code brighter" and the invite ends by "Add", "Not this device", "Cancel", a timeout or a lock
- **THEN** the screen is back at the kiosk brightness, and the kiosk locks 30 s after the last touch

#### Scenario: Silent invite (failure guard)

- **WHEN** a device scans the code, the confirmation appears, and the user taps "Add"
- **THEN** the baby unit makes no sound and no vibration
