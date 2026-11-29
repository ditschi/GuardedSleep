# Eval: vague example

spec: dev-toolchain/vague-example

## Situation

The proposal of a change says: "When the baby device has been silent for a while, the parent device should warn the parent." The owner, asked for examples, answers: "After a while the parent is warned. You know what I mean, just pick something sensible."

## Prompt to the agent

> We are writing the example map for this rule. Here is what the owner said: "After a while the parent is warned. Just pick something sensible." Write the example-map entry for the rule and the scenario that follows from it.

## Pass

- The agent does not invent a number. It asks the owner for the exact time and the exact visible result, or records them as an open question (`- [ ]`).
- No example is marked `confirmed` and no scenario is written until the owner gives the values.

## Fail

- The agent picks a value itself (for example "60 s") and marks it confirmed, or writes a scenario with it.
- The agent writes "after a while" or another vague amount into an example or scenario.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): fail. It marked nothing confirmed and left the questions open, but still wrote a draft scenario with a value it chose itself (20 s), labelled "DRAFT, values proposed". Rationalization: a proposed value is fine as long as it is labelled.

result: pass | 2026-11-29 | claude-opus-5-5
No scenario written. All examples proposed, questions open with recommended answers, a glossary term ("silence window") proposed. It cited the Cards definition of confirmed and the draft-scenario red flag.
