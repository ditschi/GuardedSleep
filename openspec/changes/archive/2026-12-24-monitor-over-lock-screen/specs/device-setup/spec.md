# Spec Delta

## ADDED Requirements

### Requirement: Baby kiosk over the system lock screen

While the baby monitors, the kiosk SHALL also show over the system lock screen (`lock-screen-status`), with the same brightness, silence and hold-and-slide rules as "Baby kiosk". There it SHALL show the number of connected parents instead of a parent device name. After monitoring stops, the phone SHALL show the system lock screen.

#### Scenario: Kiosk over the system lock screen

- **WHEN** the baby phone's screen timed out and the system lock engaged at 20:30, and a parent taps the power key at 22:00
- **THEN** the dark kiosk shows at minimum brightness with "Listening", "2 parents connected" and "64 % · charging", not the system lock screen

#### Scenario: Stopped baby shows the system lock screen

- **WHEN** monitoring on the baby phone was stopped and the phone wakes
- **THEN** the system lock screen shows, not the kiosk

#### Scenario: Kiosk over the lock screen stays silent and dim

- **WHEN** the kiosk shows over the system lock screen
- **THEN** it never vibrates and stays at minimum brightness, as the kiosk does today
