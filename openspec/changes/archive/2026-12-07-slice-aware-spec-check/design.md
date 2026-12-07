## Context

The old rule is all-or-nothing per change: after the first ticked task outside section 0, every added or modified scenario needs a marked test. Slices deliver scenarios one by one, so the rule fires too early.

## Options

### A. Tasks name their scenarios (chosen)

Pros: reuses the slice list in `tasks.md`; the check follows progress; old changes keep working; the whole set is still required at the end.
Cons: one more convention in task lines; a typo in a slug is caught only because the check validates names.

### B. Required set derived from git history or test files

Pros: no task annotation.
Cons: guesses intent, depends on repository state, hard to explain when it fails.

### C. A separate slice map file per change

Pros: keeps `tasks.md` plain.
Cons: a second file to keep in step with the tasks.

## Recommendation

A. Format: `Scenarios: `<capability>/<slug>`, `...`` on the task line or an indented continuation line. A ticked task requires its scenarios; when every task is ticked, or with `--all`, all scenarios are required; tasks without a Scenarios list keep the old started rule.

## Discarded alternatives

- Leave built tasks unticked until the last slice: hides real progress and breaks the "tick as you finish" convention.
- Add placeholder markers for scenarios not yet built: a marker without a test proves nothing.
- Drop enforcement until archive: loses the early signal that a finished slice lacks its test.
