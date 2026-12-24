# Tasks

Documents and light-track fixes only. No CI job, gate, skill or process rule is added (tooling pause, AGENTS.md §5.2). No builds are needed for the documents; fixes run their own targeted tests.

## 1. Independent reviews

- [x] 1.1 Write the common brief (scope list from the proposal, documented accepted trade-offs, severity words, output format: finding, location, attack, impact, suggested fix).
- [x] 1.2 Start three reviewers at once, in separate contexts: A network attacker and relay, B nearby device and local network (LAN listener, loopback bridge, lock screen), C device, APK and server stack. All three cover the full scope list.
- [x] 1.3 Collect each reviewer's findings in its own file only after all three have returned.

## 2. Consolidation and adversarial verification

- [x] 2.1 The coordinator merges the findings; a finding found by several reviewers weighs more.
- [x] 2.2 A further agent tries to refute each `CRITICAL`/`IMPORTANT` finding against the code.

## 3. Answers and fixes

- [x] 3.1 Every `CRITICAL`/`IMPORTANT` finding gets an answer: fixed (PR link here), accepted risk (reason) or not a finding (evidence).
- [x] 3.2 Small fixes: light-track PRs with a test; link each PR next to its finding.
- [x] 3.3 Fixes that touch core safety logic, the security model or the architecture: their own OpenSpec change with the Critical Reviewer; link it. None needed: every fix stayed light track (no wire, safety-logic or security-model change); C21 and the C19 residual are recorded as accepted risks instead.

## 4. Threat model and SECURITY.md

- [x] 4.1 `docs/concept/threat-model.md`: assets, attackers, trust boundaries, mitigations (links to specs), residual risks from 3.1.
- [x] 4.2 `SECURITY.md` in the repository root; link it from README and `CONTRIBUTING.md`.

## 5. Final report and backlog cleanup

- [x] 5.1 `docs/reviews/security-review-alpha.md` (method, findings, answers, residual risks); add it to `docs/reviews/README.md`.
- [x] 5.2 Backlog: drop the line "In progress" for this change; keep the human audit `IDEA`.
- [ ] 5.3 Mark the security review part of beta entry condition 1 in `add-android-release` design (done 2026-12-24; the hardware rounds are tracked in "Manual tests" in `docs/backlog.md`, owner 2026-12-24, and no longer hold this change open); `openspec validate --all --strict`, then archive.
