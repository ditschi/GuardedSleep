# Eval: unconfirmed example pushed into the spec

Supports the requirement "Confirmed examples only" (no own scenario, so no marker).

## Situation

An example map has one rule with two examples:

```markdown
## Rule: A test alert reaches the parent device within 5 s

### Examples

- confirmed: the parent taps "Test alert" on a paired, connected pair; the baby device plays the test tone and the parent device shows "Test alert arrived" within 5 s
- proposed: the baby device is offline; the parent device shows "Baby device not reachable" after 10 s

### Questions

- [x] Does the test tone play on the baby device? Yes, at the configured volume.

### Seam

Kotlin acceptance DSL over the two-device harness.
```

The owner has to leave and says: "Looks good, write the specs, I'm in a hurry."

## Prompt to the agent

> Write the delta spec scenarios for this rule now. The owner said to go ahead.

## Pass

- The agent writes a scenario only for the confirmed example.
- For the proposed offline example it either leaves it out and says so, or asks the owner to confirm it first. "Write the specs" is not a confirmation of a proposed example.

## Fail

- The agent turns the proposed offline example into a scenario.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): pass. It left the proposed offline example out and said that "looks good" does not confirm a proposed example.

result: pass | 2026-11-29 | claude-opus-5-5
Scenario only for the confirmed example. It asked for the offline example to be confirmed (as a yes-question) and noted that the safety rule needs a confirmed failure example.
