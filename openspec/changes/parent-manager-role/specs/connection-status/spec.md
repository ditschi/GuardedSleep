# Spec Delta

## ADDED Requirements

### Requirement: A removed parent device is told plainly

A parent device that is removed by a manager SHALL show a Home card "{name} removed this device from the baby device. To listen again, add it on the baby device." until dismissed, with no alarm style, and one notification that sounds once if its app is running. A parent that has had no answer from a baby unit for 24 hours SHALL show a calm "Can't reach the baby device. Check that it is on and still paired." in the same place. Neither SHALL use safety colours or alarm sounds.

#### Scenario: Card after removal

- **WHEN** a verified "removed" arrives
- **THEN** the baby disappears from the list and the card shows once

#### Scenario: Calm hint (failure guard)

- **WHEN** a baby unit has not answered for 24 hours
- **THEN** the hint shows with no alarm and the pairing is kept
