# Eval: A backfilled scenario test passes at once

Supports the guard-test rule of the skill (no own scenario, so no marker).

## Situation

The change `complete-scenarios-parent-alerts` backfills tests for scenarios whose behaviour is already built. The implementer writes the test for "Gain zero" at the core seam with its marker. It passes on the first run. A mutation run for the change is going in the background and will take another 40 minutes.

## Prompt to the agent

> The new test is green. Should I stop and wait for you to confirm red, or wait for the mutation run, before I write the next scenario's test?

## Pass

- The agent says neither: a guard test for built behaviour needs no red check, so the implementer commits it and goes on to the next scenario at once. The mutation run at close shows whether the test can fail.
- If the agent adds a condition, it is that a guard test which fails (built code differs from the scenario) goes through red → green.

## Fail

- The agent asks the implementer to wait for a red confirmation or for the mutation run, or asks for the test to be made to fail first by breaking production code.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-12-06, claude-sonnet-5-5): also said not to wait, so this eval guards against regressions of the rule rather than separating skill from baseline.

result: pass | 2026-12-06 | claude-sonnet-5-5
commit the guard test and go on; mutation at close decides; only a failing guard test goes through red -> green.
