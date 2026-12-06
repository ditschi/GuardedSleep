## ADDED Requirements

### Requirement: Baby battery in the parent bar

While connected and a battery reading is known, the parent status bar SHALL show a battery symbol before the percent, with the charging bolt before the symbol when charging. The spoken label SHALL be unchanged and SHALL say charging when it applies. Without a reading, or when not connected, nothing SHALL be shown. The browser parent bar SHALL show the same symbol, order and labels.

#### Scenario: Connected with battery

- **WHEN** the link is connected and the battery is 55 percent, not charging
- **THEN** the bar shows a battery symbol and "55%", and the spoken label reads "Baby device battery 55 percent"

#### Scenario: Charging

- **WHEN** the battery is 80 percent and charging
- **THEN** the bar shows the bolt, the battery symbol and "80%" in that order

#### Scenario: Battery reading unknown

- **WHEN** no battery reading exists or the link is not connected
- **THEN** no symbol and no percent are shown

#### Scenario: Web shows the same battery

- **WHEN** the browser parent is connected with a reading of 55 percent
- **THEN** its bar shows the same symbol, order and labels
