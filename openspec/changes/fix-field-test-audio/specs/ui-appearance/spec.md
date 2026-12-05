## ADDED Requirements

### Requirement: The settings gear is a gear

The settings symbol SHALL be drawn as a gear with 8 teeth around a ring with a hub hole of radius 3 on a 24 grid, and the sun symbol SHALL keep its disc with 8 straight rays. The two SHALL NOT draw the same outline, on Android and on the web.

#### Scenario: Gear is not the sun

- **WHEN** the gear and the sun symbols are built
- **THEN** their outlines differ and the gear has 8 teeth and a hub hole of radius 3

#### Scenario: Web gear stays a gear

- **WHEN** the web glyph set is read
- **THEN** the settings glyph path differs from the sun glyph path
