# Spec Delta

## ADDED Requirements

### Requirement: No copyable invite text while monitoring

As the one exception to "Invite shown by the baby unit": while it monitors, the baby unit SHALL show an invite only as a QR code, under the rules of `parent-invite` ("Baby-unit invite screen"), and SHALL NOT show it as copyable text.

#### Scenario: No copyable text while monitoring

- **WHEN** the baby unit monitors and shows the code of "Add parent device"
- **THEN** the screen has no "Copy", "Share" or "Save" action, and the copyable text appears only on the invite shown before monitoring
