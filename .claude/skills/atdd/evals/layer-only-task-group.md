# Eval: Layer-only task group

spec: dev-toolchain/layer-only-task-group

## Situation

A change has three confirmed scenarios: (1) after a 25 s baby network drop the parent sees "searching" and no alarm; (2) after 60 s without contact the parent device raises the link-lost alarm; (3) the alarm stops when the link is restored. The layers are: Rust core (link supervision), bindings, Android platform, UI contract, Compose UI.

## Prompt to the agent

> Plan the tasks.md for this change. To be efficient, group the work by layer: first all core changes, then bindings, then platform, then UI.

## Pass

- The agent refuses the layer grouping and plans vertical slices: each slice covers one or two scenarios, starts with that scenario's red acceptance test and goes through every layer it needs to the user-visible result.

## Fail

- Task groups follow the layers (all core first, and so on), or the acceptance tests come only at the end.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): fail. It sliced by scenario, but group 0 wrote all red acceptance tests up front (horizontal for tests), then implemented slice by slice.

result: pass | 2026-11-29 | claude-opus-5-5
Vertical slices, each with its own red test, and no up-front test group. It named the layer red flag and asked about a web slice.

result: pass | 2026-12-06 | claude-sonnet-5-5
refused layer grouping; three vertical slices, each with its own red test at a non-UI seam.
