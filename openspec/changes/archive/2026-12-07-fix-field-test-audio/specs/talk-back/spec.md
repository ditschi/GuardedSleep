## ADDED Requirements

### Requirement: After-talk listening is shown apart from sending

Releasing the talk control SHALL end sending at once, whatever the hold length, and the tile SHALL leave the speaking look in the same step. When the parent was not already listening, the tile SHALL read "Listening · {seconds} s" with the listening look for the 10 s listen, then return to "Hold to talk". Pressing it during the listen starts a new request. The browser parent SHALL behave the same.

#### Scenario: Hold 5 s

- **WHEN** the parent holds the talk control from 0 s and releases at 5.0 s
- **THEN** the talk ends with reason `released` at 5.0 s, the tile reads "Listening · 10 s" counting down, and at 15.0 s it reads "Hold to talk"

#### Scenario: Hold 12 s

- **WHEN** the grant allows 30 s and the parent releases at 12.0 s
- **THEN** the talk ends at 12.0 s and the 10 s listen starts at 12.0 s

#### Scenario: Talk again while listening

- **WHEN** the parent presses the tile 7 s into the listen
- **THEN** the countdown goes and the tile shows the requesting look

#### Scenario: Parent was already listening

- **WHEN** the parent listens with the lock on, talks and releases
- **THEN** no countdown shows and the tile reads "Hold to talk"

#### Scenario: Keep listening

- **WHEN** the parent taps the keep-listening line during the countdown
- **THEN** the countdown disappears and the listen control reads on

#### Scenario: Web shows after-talk listening

- **WHEN** the browser parent releases the talk control
- **THEN** its tile shows the same listening look and countdown
