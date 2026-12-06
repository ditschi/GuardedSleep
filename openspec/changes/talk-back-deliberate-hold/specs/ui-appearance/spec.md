# Spec Delta

## MODIFIED Requirements

### Requirement: Touch targets and gesture alternatives

Every interactive control SHALL be at least 48 dp in both dimensions, and every gesture SHALL have an alternative: Listen is a toggle, Talk has the screen-reader actions "Start talking" and "Stop talking" and a visible Stop button while talking (`talk-back`), kiosk unlocking has an accessibility action with confirmation, and every sheet has a visible Close button.

#### Scenario: Switch access user

- **WHEN** a parent using switch access opens the More sheet
- **THEN** a Close button of at least 48 dp closes it without a drag gesture

#### Scenario: Stop button size

- **WHEN** a talk runs for a screen-reader user
- **THEN** the Stop button is at least 48 dp in both dimensions
