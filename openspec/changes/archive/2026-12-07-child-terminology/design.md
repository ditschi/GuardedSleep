# Design

## D1 Where the check runs

Options:

- A: in `crates/i18n-gen`, next to the placeholder and critical-key checks, on the en catalogue only. Pros: runs in `just gen`, `just lint` and CI without a new job; one place. Cons: other locales are not checked (their words differ: "Babyphone", "babyfoon").
- B: a typos/CSpell rule. Pros: no code. Cons: cannot express "only in baby device".

Recommendation: A. Match whole words case-insensitively (`baby`, `babies`, `baby's`) and allow only "baby device" and "baby devices". Translations follow the English master through the usual translation step.

## D2 Detected sounds

The device detects loudness, not who made it. Copy keeps "hears a sound"; spec scenario titles may name the child's sounds, because a scenario describes the intended situation. Recorded as a proposed example for the owner.

## Discarded alternatives

- Rename the role to "child device" everywhere: unfamiliar, worse store search, large code churn (owner, 2026-12-06).
- Keep "baby" for both: does not fit toddlers (owner, 2026-12-06).
