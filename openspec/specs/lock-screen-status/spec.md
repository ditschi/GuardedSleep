# lock-screen-status Specification

## Purpose

Lets a parent check a running monitoring session on a locked Android phone, parent or baby side, by showing the normal monitor screen over the lock screen without names, with only Quiet and push-to-talk usable before an unlock.

## Requirements

### Requirement: Monitor shows over the lock screen while a session runs

While a monitoring session runs on Android, the app SHALL show its monitor screen (parent) or kiosk (baby) over the lock screen when the phone wakes, if it was in front at lock time or was opened from the ongoing notification. It SHALL NOT turn the screen on or keep it on by itself. Without a running session the phone SHALL show the system lock screen.

#### Scenario: Wake shows the monitor without unlock

- **WHEN** the parent locks the phone at 23:00 with the monitor screen in front and taps the power key at 03:00
- **THEN** the GuardedSleep monitor shows over the lock screen without an unlock

#### Scenario: Another app was in front at lock time

- **WHEN** the phone was locked with another app in front and the parent wakes it and taps the ongoing GuardedSleep notification
- **THEN** the monitor opens over the lock screen without an unlock

#### Scenario: Leaving the monitor over the lock screen

- **WHEN** the parent swipes up or presses Back on the monitor over the lock screen
- **THEN** the system lock screen shows, and after an unlock the app opens on the monitor screen

#### Scenario: Session stopped

- **WHEN** monitoring was stopped at 07:00 and the phone wakes at 07:05
- **THEN** the system lock screen shows, not the monitor

#### Scenario: Alert covers the monitor

- **WHEN** a noise alert starts while the monitor shows over the lock screen
- **THEN** the alert screen covers the monitor, as it does today

#### Scenario: Screen timeout applies

- **WHEN** the monitor shows over the lock screen and nobody touches the phone
- **THEN** the screen turns off after the system screen timeout

### Requirement: Locked parent monitor matches the unlocked one without names

Over the lock screen the parent monitor SHALL show the same status as unlocked: connection state, live noise level, Quiet or gentle start banner and baby battery. The only difference SHALL be that the monitored-device line reads "Baby device" instead of the connection name.

#### Scenario: Same status lines as unlocked

- **WHEN** the connection "Nursery" is connected, no Quiet runs and the baby battery is at 64 %, and the monitor shows over the lock screen
- **THEN** it shows the same connection state, noise meter and "Baby battery 64 %" as unlocked, and the monitored-device line reads "Baby device" instead of "Nursery"

### Requirement: Pause and talk work without an unlock

On the parent monitor over the lock screen, Quiet, "+10 min", ending Quiet from its chip and push-to-talk SHALL work without an unlock, with the same limits and end rules as on the unlocked monitor. A Quiet started there SHALL never silence the connection alarm or a fault alarm.

#### Scenario: Pause on the locked phone

- **WHEN** someone taps Quiet on the monitor over the lock screen at 03:10
- **THEN** Quiet runs until 03:20 without an unlock, and a tap on the Quiet chip ends it without an unlock

#### Scenario: Talk on the locked phone

- **WHEN** someone holds the talk button on the monitor over the lock screen for 500 ms on a trusted link
- **THEN** a talk starts as on the unlocked monitor, with the 30 s limit and the talk budget unchanged

#### Scenario: Locked pause does not hide link loss (failure)

- **WHEN** a Quiet started on the locked phone runs and the baby device goes offline
- **THEN** the connection alarm rings as it would without Quiet

### Requirement: Every other action asks for an unlock

On the parent monitor and the baby kiosk over the lock screen, every action not named in "Pause and talk work without an unlock" SHALL first ask the system to unlock and SHALL take effect only after a successful unlock. This covers Listen, Stop, the overflow menu, Settings and banner actions. "Manage places" SHALL follow its own unlock rule (`parent-manager`). A cancelled unlock SHALL change nothing. The Quick Settings tile SHALL keep asking for the unlock as today.

#### Scenario: Stop on the locked parent phone (failure)

- **WHEN** someone taps Stop on the monitor over the lock screen and cancels the unlock prompt
- **THEN** monitoring keeps running and nothing changed

#### Scenario: Settings on the locked parent phone (failure)

- **WHEN** someone taps Settings or Listen on the monitor over the lock screen
- **THEN** Android asks for the unlock, and the settings open or the baby room audio plays only after a correct unlock

#### Scenario: Stop on the locked baby phone (failure)

- **WHEN** someone uses hold-and-slide on the kiosk over the lock screen and then taps Stop without unlocking
- **THEN** Android asks for the unlock and the baby keeps listening

#### Scenario: Tile still asks for the unlock

- **WHEN** someone taps the Quick Settings tile on the locked phone
- **THEN** no Quiet starts before the device is unlocked, as today

### Requirement: No names over the lock screen

Nothing the app shows over the lock screen, including the alert screen and any dialog or sheet, SHALL contain a connection name, a device name, a room name, an address or a fingerprint. A sheet or dialog open when the phone locks SHALL close. After an unlock the screens SHALL show the names as before.

#### Scenario: Named pairings stay hidden while locked (failure)

- **WHEN** the parent's connection is named "Nursery", the parent device is named "Mom's Pixel", and both phones monitor locked
- **THEN** neither screen over the lock screen contains "Nursery" or "Mom's Pixel", an address or a fingerprint

#### Scenario: Names return after an unlock

- **WHEN** the parent unlocks the phone with the monitor in front
- **THEN** the monitored-device line shows "Nursery" as today
