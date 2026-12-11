# Design

## Context

Beta entry condition 1 (owner, 2026-12-11) asks for a security review, a threat model and `SECURITY.md`. The scope is in the proposal. The question is how the review is done and how its findings are judged.

## Options: how the review is done

### Option A: three independent agent reviewers, consolidation, adversarial verification (chosen)

Three agent reviewers (separate context, same scope list and brief) each write findings to their own file. None reads another's file before all three are done. The coordinator consolidates; a finding reported by several reviewers weighs more. Every `CRITICAL`/`IMPORTANT` finding is then checked by a further agent whose job is to refute it against the code.

- **Pros:** independence lowers the shared blind spot of one context; the overlap between reviewers is a cheap signal of weight; adversarial verification removes false positives before anyone fixes them; it needs no new tool, CI job or skill (tooling pause).
- **Cons:** the three reviewers are the same model family, so they share some blind spots; agent reviews can miss design-level flaws that need a human adversary; the output volume needs the coordinator's time.
- **Recommendation:** adopt. Vary the three briefs by angle (network attacker and relay; nearby device and local network; the device itself, the APK and the server stack) to widen coverage while all three still cover the full scope list.

### Discarded alternatives

- **Single agent review.** Pros: cheapest; one report. Cons: one context means one blind spot and no signal of weight; findings reach fixes unverified. Discarded because independence is the point of the owner decision.
- **Wait for a human audit before beta.** Pros: a different kind of attacker; the strongest claim for users. Cons: cost and lead time with no owner budget today; it would hold the beta for something that is not yet available. Discarded as an entry condition (owner, 2026-12-11); kept as an `IDEA` in the backlog (`distribution`) for later. The 2026-11 full review (D5) named it for beta; that no longer applies.

## Decisions

- **Briefs, not skills.** The reviewer briefs live in the report's appendix; no skill is added (tooling pause until 2027-01-04).
- **Severity words** follow the role definitions in `docs/roles/`: `CRITICAL` (breaks a guardrail of AGENTS.md §7 or the alert chain), `IMPORTANT`, `MINOR`.
- **Answer per finding:** fixed (PR link), accepted risk (reason and who accepted), or not a finding (the refuting evidence).
- **Gate:** the change is archived when no `CRITICAL` or `IMPORTANT` finding is unanswered and every "fixed" answer has a merged PR. Accepted risks go into the threat model as residual risks.
- **Fix routing:** light track for bug fixes with a test; its own OpenSpec change with the Critical Reviewer for anything that touches §5.1 safety logic, the security model or the architecture.
- **Threat model** (`docs/concept/threat-model.md`) consolidates what is now spread over AGENTS.md §7, `failure-model.md` and the ADRs: assets, attackers, trust boundaries, mitigations (pointing at the specs) and residual risks. The specs stay the source of truth; the threat model links to them and does not restate requirements.
- **`SECURITY.md`:** private reporting channel (GitHub private vulnerability reporting), supported versions (latest alpha), scope, and a response expectation the owner can keep.

## Risks

- Reviewers may report issues the specs deliberately accept (for example the public STUN IP exposure). The brief names the documented accepted trade-offs so that they are not re-reported as new findings.
- A reviewer that reads another's file breaks independence. The coordinator starts all three at once and collects files only after all have returned.
