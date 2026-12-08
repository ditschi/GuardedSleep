# Spec Delta

## ADDED Requirements

### Requirement: Web parent measures the surroundings briefly

The web parent with the setting "Adapt start volume to surroundings" on SHALL open a microphone stream with echo cancellation, noise suppression and gain control off only for the measurement of a new alert, read about 1 000 ms of frame levels, stop every track at once and hand only the frame values to the core. It SHALL use no MediaRecorder or ScriptProcessor, retain no buffer and store no level anywhere.

#### Scenario: Web parent measures

- **WHEN** a noise alert starts on the web parent with the setting on and the permission granted
- **THEN** a stream with processing off is opened, about 1 000 ms of frame levels go to the core, and every track is stopped

#### Scenario: Web keeps nothing

- **WHEN** a web measurement has finished
- **THEN** no recorder or script processor was used, no buffer is retained and no level is in any storage

#### Scenario: Web permission refused (failure)

- **WHEN** the browser refuses the microphone or provides no stream
- **THEN** the alert audio starts at the fixed start level

### Requirement: Web microphone permission is asked once, at the switch

The web parent SHALL ask for the browser permission only when the setting is turned on, never during an alert, and never again after a refusal. The disclosure SHALL say that the browser remembers the grant and where to revoke it. In local PC mode the disclosure SHALL name the page origin that holds the grant. The page SHALL run under a strict content security policy with no third-party scripts, `frame-ancestors 'none'` and `Permissions-Policy: microphone=(self)`.

#### Scenario: Permission asked at the switch

- **WHEN** the parent turns the setting on in the browser
- **THEN** the browser permission prompt appears then, and no prompt ever appears when an alert arrives

#### Scenario: Refusal is final

- **WHEN** the browser permission was refused and the parent opens the page again
- **THEN** no prompt appears and the setting shows how to allow it in the browser

#### Scenario: Grant is disclosed

- **WHEN** the parent turns the setting on
- **THEN** the disclosure says the browser remembers the grant and where to revoke it

#### Scenario: Local mode microphone origin

- **WHEN** the web parent runs in local PC mode from `http://localhost:<port>` and shows the disclosure
- **THEN** the disclosure names that origin as the holder of the microphone permission, and in the hosted web client it names none
