---
name: atdd
description: Acceptance Test-Driven Development for an OpenSpec change: plan its tasks as vertical tracer-bullet slices and drive each slice red → green with an acceptance test at the agreed seam, then close with mutation testing and an alignment check. Use when writing or revising a change's tasks.md, when applying a change, when checking a red test, or when a mutation run reports survivors.
---

# ATDD

Each confirmed scenario of the change's specs becomes an **acceptance test** at the **seam** its example map names. Work moves in **tracer bullets**: one thin slice through every layer at a time, each proven by its own test going **red**, then **green**. Mutation testing then shows the tests catch defects.

Project specifics (layers, seams and drivers, P0 capabilities, the marker format, the commands for spec check, mutation testing, lint and test, who implements) come from the project's OpenSpec config (`openspec/config.yaml`: `context`, `rules.tasks`) and the change's `example-map.md`. Read them first; this skill names none of them.

## Plan the slices

Write `tasks.md` as a list of slices. A **slice**:

- covers one or a few scenarios and reaches their user-visible result through every layer they need;
- starts with **its own** red acceptance test and ends with that test green and a commit; the next slice's test is written only when the previous slice is green, because each test answers what the last slice taught;
- is verifiable on its own and small enough for one fresh context window;
- names the slices that block it.
- lists its scenarios in `tasks.md` as `Scenarios: \`<capability>/<slug>\`, …`(on the task line or under the slice heading), so`just spec-check` asks for markers only for the slices you have ticked. Tick a slice only when its tests are green.

A part of the behaviour on a second client or surface is **its own slice right after**, in the same change. Moving it to a later change narrows a confirmed scenario: that is the owner's decision, so ask.

The one exception is a **wide refactor** (one mechanical change across the codebase, such as a rename): run it as expand → migrate in batches → contract, green after each batch.

Done when every confirmed scenario belongs to exactly one slice and every slice starts with a red acceptance test of its own.

## Drive a slice

1. **Red.** The implementer writes the acceptance test at the agreed seam, with the scenario's marker. It calls the real interface. Where the interface does not exist yet, it gets its real signature, and the missing behaviour stays missing (an absent case, a driver capability not yet there), so the test fails on an assertion or on that real gap.
2. **Check red** (planner). Read the test and its failure output before any implementation. Accept it only when the failure names the missing behaviour. A `fail()`, a `todo!()` or `TODO` in the test, a skipped or ignored test, or a stub that throws "not implemented" is a **placeholder**, not red: send it back. Done when you have seen the right failure.
3. **Green.** The implementer changes every layer the slice needs, adds unit tests where they give faster feedback, and commits with the test green.
   **Guard tests.** A test that backfills a scenario for behaviour that is already built (an audit of existing specs) usually passes at once. It needs no red check: the implementer commits it and moves on, and the mutation run at close shows whether it can fail. Only a guard test that fails, because the built code does not do what the scenario says, goes back through steps 2 and 3.

**Do not wait.** Nobody blocks on a check that only confirms green. Run lint, full tests and the mutation run once per change, in the background, while the next slice goes on; push and let CI judge.

4. **Check the seam.** For a P0 capability the acceptance test sits at a seam the project config allows for P0 (never only a UI test with a faked model). A UI test may stay as additional evidence.

## Close the change

1. Run the project's mutation command on the diff. For each survivor in gated code: write a test that kills it (boundary values first: −1, =, +1), or prove that no input can tell the mutant from the original and record that proof as the equivalent entry's reason. "Surely", "never happens in practice" or timing jitter is not a proof.
2. Run the spec check: every scenario has a marked test.
3. Run the alignment review (call the Skill tool with "059-design-atdd") and resolve its findings with the owner.
4. Run the project's full lint and test commands.

Done when all four are clean.

## Red flags

Each of these means: stop and apply the rule above.

- "Write all acceptance tests first, then implement slice by slice."
- "Group the work by layer; it is more efficient."
- "The web/second-client part can come in a later change."
- "The test fails, so it is red." (Failing for the wrong reason is not red.)
- "A stub that throws is fine for now."
- "The UI test shows the screen, so the scenario is covered."
- "This mutant is surely equivalent."
- "The test passed on the first run, it must be right." (For new behaviour it is not red; for a guard test the mutation run at close decides.)
- "Wait for the mutation run before the next slice."
