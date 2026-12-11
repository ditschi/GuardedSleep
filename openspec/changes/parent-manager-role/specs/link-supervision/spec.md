# Spec Delta

## ADDED Requirements

### Requirement: Management-only session

When 2 places are held and a parent link whose pairing proof verified and whose manager permission is on connects, the hub SHALL answer "places full" and keep that link open for 2 minutes as a management-only session instead of closing it. The session SHALL open no microphone path, send no alert, status or event, and take no place. It SHALL accept only the management messages of `parent-manager`. A manager link that is not refused for places SHALL not get this session.

#### Scenario: Silent session

- **WHEN** grandma, a manager, is in the management-only session and the baby makes noise
- **THEN** grandma receives nothing and mum and dad get their alerts as before

#### Scenario: Session ends

- **WHEN** 2 minutes pass without a removal
- **THEN** the hub closes grandma's link as for any other "places full"

### Requirement: Removal frees the place at once

When a manager removes a parent, the hub SHALL close that parent's link, drop its place and grace timer, end any noise claim it held so the silenced alert may continue, and let the next verified parent link take the place. It SHALL stay within the 5 saved places count.

#### Scenario: Claim of the removed parent

- **WHEN** dad holds the claim of a noise event and mum removes his phone
- **THEN** the claim ends and the alert continues for the remaining parents

#### Scenario: Place free at once

- **WHEN** mum removes dad's phone while mum and dad hold both places
- **THEN** the next verified parent link, even in a closed join window, takes the free place at its next attempt
