# Spec Delta

## ADDED Requirements

### Requirement: Free a place from the places-full notice

When the places-full notice shows on a parent device that is a manager, it SHALL add "Free a place" next to OK, which opens the management-only session's list while it lasts. After a removal the screen SHALL offer "Connect" and nothing else new. A parent that is not a manager SHALL see the notice as before.

#### Scenario: Manager sees the action

- **WHEN** grandma, a manager, receives "places full" at 21:05
- **THEN** the notice shows OK and "Free a place"

#### Scenario: Not a manager

- **WHEN** a parent that is not a manager receives "places full"
- **THEN** the notice shows only OK
