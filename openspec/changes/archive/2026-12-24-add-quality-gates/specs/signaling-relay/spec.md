# Spec Delta

## ADDED Requirements

### Requirement: Source offer

The signaling server SHALL answer `GET /source`, under any path prefix, with a redirect to the source repository of the running version, and the web client and the Android app SHALL show a "Source code" link to it in Settings under About (AGPL-3.0 §13). The request SHALL NOT be logged with the client address.

#### Scenario: A user asks the server for its source

- **WHEN** a browser requests `/source` on the signaling server
- **THEN** the server answers 303 with the repository URL in `Location`

#### Scenario: Source link in Settings

- **WHEN** a user opens Settings and About in the web client or the Android app
- **THEN** a link with the id `settings_source_link` leads to the source repository
