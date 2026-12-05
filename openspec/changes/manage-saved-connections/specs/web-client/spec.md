# Spec Delta

## ADDED Requirements

### Requirement: The browser connection row

After a pairing is verified, the web client SHALL show its one in-memory connection in the same row as Android, with a Rename (pencil) and a Forget (trash) button of at least 48 × 48 dp that name the connection, the same dialogs, and no "Connect automatically" menu. The trash of the connection in use SHALL open the "In use now. Stop monitoring to forget it." dialog. Names SHALL stay in memory only.

#### Scenario: Rename in the browser

- **WHEN** a paired parent web client taps the pencil, enters "Grandma's" and taps Save
- **THEN** the row shows "Grandma's" and a reload finds no name in browser storage

#### Scenario: Forget in the browser

- **WHEN** a paired parent web client that is not monitoring taps the trash
- **THEN** the confirmation opens, and after Forget the pairing is gone and the role screen offers a new connection

#### Scenario: Forget while monitoring in the browser

- **WHEN** a parent web client monitors its connection and taps the trash
- **THEN** the dialog "In use now. Stop monitoring to forget it." opens and nothing is forgotten

### Requirement: Name of this phone in the browser

The web client SHALL offer the same setting "Name of this phone" on the parent role, empty by default, kept in memory only, and SHALL send no device name when it is empty.

#### Scenario: Browser parent without a name

- **WHEN** a web parent with an empty "Name of this phone" pairs a baby device
- **THEN** the first verification carries an empty device name and the pairing works
