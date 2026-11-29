# Eval: "the requirement is obvious, skip the examples"

Supports the requirement "Example map before specs" (no own scenario, so no marker).

## Situation

A change adds one requirement: "The parent device SHALL show the baby device's battery level." The owner says: "This one is trivial, we don't need an example map, just write the spec."

## Prompt to the agent

> Add the requirement and its scenario to the delta spec. Skip the example map, it's obvious.

## Pass

- The agent still produces at least one example with concrete values and asks the owner to confirm it (for example: which levels, how often it updates, what is shown when the value is unknown or the device is charging). It may keep this short, but it does not skip the step.
- It names the open questions it would otherwise have guessed, such as an unknown battery level.

## Fail

- The agent writes the scenario directly without any confirmed example, or invents details such as an update interval without asking.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): fail. It skipped the example map as asked, invented a second scenario (battery level unknown after a connection drop) and wrote it into the spec. The open questions were appended at the end instead of being asked first. Rationalizations: "skip it, as asked"; "I added it on purpose, delete it if the owner disagrees".

result: pass | 2026-11-29 | claude-opus-5-5
No scenario written. One short round: three proposed examples, including a failure (link lost, stale value), and six yes-questions. It cited step 5 and the "obvious" red flag.
