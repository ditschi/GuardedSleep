# Spec Delta

## ADDED Requirements

### Requirement: Hint to the baby device

From the 5-minute prompt on, a parent device without a connection SHALL also say "It keeps trying by itself. If it stays disconnected: on the baby device, open Parent devices; if this device shows Allow there, tap it." Before the prompt it SHALL NOT show this hint.

#### Scenario: Hint with the prompt

- **WHEN** Dad's phone has had no connection since 22:00 and the prompt appears at 22:05
- **THEN** its help also says "It keeps trying by itself. If it stays disconnected: on the baby device, open Parent devices; if this device shows Allow there, tap it."

#### Scenario: No hint before the prompt

- **WHEN** Dad's phone has had no connection since 22:00 and it is 22:04
- **THEN** the hint to the baby device is not shown
