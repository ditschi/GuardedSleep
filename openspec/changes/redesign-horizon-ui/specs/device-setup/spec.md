# Spec Delta

## MODIFIED Requirements

### Requirement: Permissions on first start

On Android, the first start SHALL show one permission screen before the role choice that lists every permission either role can need: the microphone (noise detection on the baby device, talking to the child on the parent device), the camera (scanning the pairing code), notifications, full-screen alerts, Do Not Disturb access and background operation. Each row SHALL show its state and one plain sentence on why it is needed.

#### Scenario: Fresh install

- **WHEN** a user opens the Android app for the first time
- **THEN** the permission screen appears before the role choice and lists the microphone, camera, notifications, full-screen alerts, Do Not Disturb access and background operation, each with a reason

#### Scenario: Web client

- **WHEN** the web client starts for the first time
- **THEN** it shows no first-start permission screen and asks for each permission at first use, because browsers grant per use

#### Scenario: Allow all

- **WHEN** a fresh install shows the permission screen after the microphone and the camera were allowed
- **THEN** each open row has its own "Allow", there is no "Allow all" button, and a line reads "2 of 6 allowed"

#### Scenario: Everything allowed up front

- **WHEN** the user allowed every permission on the first-start screen and later pairs as parent and presses the talk button
- **THEN** no further permission request appears, neither for the camera on the scan screen nor for the microphone on the first talk

## ADDED Requirements

### Requirement: Start button on the baby role card

With at least one paired parent device, the baby role card on Home SHALL show a filled button "Start as baby device" under its header; while the microphone permission is missing it SHALL read "Allow microphone". A tap SHALL start the baby role exactly as a tap on the row of the last used parent device does. The rest of Home (role cards, favourite star, rows, automatic start of the parent role) SHALL stay unchanged, and the baby role SHALL have no automatic start.

#### Scenario: Baby-only device

- **WHEN** a device paired only as a baby device, with the parent devices "Anna's phone" (last used yesterday) and "Ben's phone", opens Home
- **THEN** the baby card shows the filled button "Start as baby device" under its header, and a tap starts the baby role exactly as a tap on the row "Anna's phone" does

#### Scenario: Both roles with the parent card first

- **WHEN** a device paired in both roles has the parent card as favourite
- **THEN** the parent card is first and unchanged, and the baby card below it carries the same button

#### Scenario: Microphone missing on the baby card (failure)

- **WHEN** the microphone permission is missing on a device with a paired parent device
- **THEN** the button reads "Allow microphone" and nothing starts until it is granted

#### Scenario: No parent device paired (failure)

- **WHEN** no parent device is paired
- **THEN** the baby card shows no start button, only "Add parent device"

### Requirement: Permissions are allowed one by one

On the first-start permission screen each open row SHALL have its own "Allow" that requests only that permission or opens only that system setting. There SHALL be no control that requests several at once. A line SHALL count the allowed rows, and "Continue" SHALL work with rows left open.

#### Scenario: One row at a time

- **WHEN** the user taps "Allow" on the row "Do Not Disturb access"
- **THEN** only that system setting opens, and on return the row reads "Allowed" and the count is one higher

#### Scenario: Continue with rows open (failure)

- **WHEN** four rows are still open and the user taps "Continue"
- **THEN** the role choice opens, and the open rows show later in the checklist with the same reasons
