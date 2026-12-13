# Spec Delta

## MODIFIED Requirements

### Requirement: Settings in Basic and Advanced

The everyday settings SHALL sit in the flat Settings list ("Settings structure"): the noise threshold, hold time and, on the baby device, the audio tail, alert output and gain, theme (dark by default), language, on the baby device Quiet mode while monitoring, and on top the Connection block with the one-sentence disclosure of the project server and an expandable operator line with its privacy policy and imprint.

#### Scenario: Invalid server address

- **WHEN** the user enters an own relay URL that is not a `wss://` URL with a host
- **THEN** the URL is rejected with an error and not saved

#### Scenario: Checking why a connection is slow

- **WHEN** a parent opens the connection details after monitoring
- **THEN** they see whether the last connection was direct on the LAN, direct over the internet or relayed, and nothing leaves the device

#### Scenario: Audio tail in the settings list

- **WHEN** the user opens Settings on a baby device
- **THEN** the audio tail sits next to the threshold and the hold time, and a parent device does not show it
