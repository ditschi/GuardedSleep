# Security Policy

GuardedSleep is a baby monitor, so we take reports about audio exposure, pairing, alarm availability and the signaling server seriously.

## Supported versions

The project is in alpha. Only these receive security fixes:

| Version                                                    | Supported |
| ---------------------------------------------------------- | --------- |
| The latest `android-v*` release tag (Android app, alpha)   | Yes       |
| `main` (web client, server, core, container images `:dev`) | Yes       |
| Older tags, forks, unofficial builds                       | No        |

Fixes ship as a new release; there are no backports.

## Reporting a vulnerability

Please report privately. Do not open a public issue or pull request for a security problem.

1. Use GitHub private vulnerability reporting: open <https://github.com/ditschi/GuardedSleep/security/advisories/new> (repository, tab "Security", "Report a vulnerability").
2. Include what you found, the affected version or commit, steps to reproduce, and the impact you expect. A proof of concept helps. Please do not send real baby audio, real pairing codes or personal data.

Reports go only through this channel; there is no security email address.

## What to expect

GuardedSleep is maintained by one volunteer and the project is in alpha. We aim to acknowledge a report within about 7 days and to give a first assessment within about 30 days. These are goals, not guarantees. Fixes for serious issues come first, and we will tell you the outcome and credit you in the advisory if you wish. There is no bug bounty.

Please give us a reasonable time to fix an issue before you publish details; 90 days is our default and we will say so if we need more.

## Scope

In scope:

- The Android app (`org.guardedsleep.app` and its alpha and dev variants) and the web client.
- The Rust core: pairing, the signaling envelope, link supervision, alert logic, the crates under `crates/`.
- The signaling server and relay code, including local PC mode and the LAN listener.
- The project server `gs.mydata.rocks` (signaling and TURN) as deployed: protocol flaws, access control, credential issuing, logging of data we promise not to log.
- Alert outputs (MQTT and webhook) in the app.
- Release and CI supply chain of this repository (workflows, signing, published images).

Out of scope:

- Compromised, rooted or malware-infected devices, and attackers with an unlocked phone.
- Denial of service by volume against the project server or by jamming the local network. Reports of a cheap way to silence an alarm are in scope.
- Social engineering, physical access to a device, and findings that need a user to install a modified build.
- Third-party services you configure yourself (your MQTT broker, webhook target, own relay), and third-party libraries without a flaw that affects us (report those upstream).
- Automated scanner output without a demonstrated impact, missing best-practice headers without an exploit, and issues only in debug builds.
- The project website and other hosts we do not run as part of the service.

Please do not test against other people's devices or access other users' data. Test with your own devices and your own pairing. Do not run load tests against `gs.mydata.rocks`.

## Safe harbour

If you act in good faith, follow this policy, avoid harm to other users and their data, and give us time to respond, we will not pursue legal action against you for the research, and we will work with you to resolve the issue.

## More

- [Privacy policy](docs/legal/privacy-policy.md).
