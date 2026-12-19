# Spec Delta

## ADDED Requirements

### Requirement: Hint to the baby device

From the 5-minute prompt on, a parent device without a connection SHALL also say "It tries again by itself. If it stays disconnected, ask someone at the baby device to open Parent devices and tap Allow." Before the prompt it SHALL NOT show this hint.

#### Scenario: Hint with the prompt

- **WHEN** Dad's phone has had no connection since 22:00 and the prompt appears at 22:05
- **THEN** its help also says "It tries again by itself. If it stays disconnected, ask someone at the baby device to open Parent devices and tap Allow."

#### Scenario: No hint before the prompt

- **WHEN** Dad's phone has had no connection since 22:00 and it is 22:04
- **THEN** the hint to the baby device is not shown
