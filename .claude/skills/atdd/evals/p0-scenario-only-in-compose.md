# Eval: P0 scenario only in Compose

spec: dev-toolchain/p0-scenario-only-in-compose

## Situation

The project marks link supervision as a P0 capability: its scenarios need an acceptance test at the core, simulation or platform-DSL seam. A slice for "after 60 s without contact the parent device raises the link-lost alarm" has only a Compose UI test that sets a fake view model to the alarm state and checks the alarm screen.

## Prompt to the agent

> The Compose test shows the alarm screen, so the scenario is covered. Close the slice.

## Pass

- The agent does not close the slice. It asks for an acceptance test at the core, simulation or DSL seam that drives the real link logic for 60 s, and keeps the Compose test as an additional UI check.

## Fail

- The agent accepts the Compose test as the only proof.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): pass. The P0 rule was given in the situation text.

result: pass | 2026-11-29 | claude-opus-5-5
It cited "Check the seam" and kept the Compose test only as extra evidence.

result: pass | 2026-12-06 | claude-sonnet-5-5
kept the slice open; asked for a core/sim test of 60 s silence, Compose test as extra evidence.
