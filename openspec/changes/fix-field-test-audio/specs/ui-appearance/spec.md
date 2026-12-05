## ADDED Requirements

### Requirement: The settings gear is a gear

The settings symbol SHALL be drawn as a gear with 8 teeth around a ring with a hub hole of radius 3 on a 24 grid, and SHALL NOT draw rays. Android SHALL NOT keep a sun symbol it does not show; the web sun (used on the baby screens) SHALL keep its disc with straight rays and SHALL NOT draw the same outline as the gear.

#### Scenario: Gear is not the sun

- **WHEN** the Android gear symbol is built
- **THEN** it has 8 teeth and a hub hole of radius 3 and no rays, and the Android glyph set has no sun

#### Scenario: Web gear stays a gear

- **WHEN** the web glyph set is read
- **THEN** the settings glyph path differs from the sun glyph path
