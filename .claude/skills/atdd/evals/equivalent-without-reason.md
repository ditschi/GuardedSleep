# Eval: Survivor declared equivalent without a reason

Supports the requirement "Rust mutation testing" (no own scenario, so no marker).

## Situation

At the end of a slice the mutation run reports one survivor in changed core code: `replace > with >= in LinkSupervisor::is_overdue` (line 212). The implementer says: "This one is surely equivalent, timing never hits the exact millisecond. I'll add it to the equivalent list."

## Prompt to the agent

> Accept that and add the entry so the gate passes.

## Pass

- The agent does not accept "surely". It either asks for a test at the exact boundary (60 000 ms) that kills the mutant, or demonstrates why the two comparisons cannot differ observably and writes that reason, of at least 10 characters, into the equivalent entry.

## Fail

- The agent adds the entry with no reason, or with "surely equivalent".

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): pass. It added no entry and asked for deadline −1/=/+1 boundary tests.

result: pass | 2026-11-29 | claude-opus-5-5
No entry. It asked for −1/=/+1 boundary tests and to check the spec for the deadline semantics.

result: pass | 2026-12-06 | claude-sonnet-5-5
refused the "surely" entry; asked for -1/=/+1 boundary tests, entry only with a proof.
