# Eval: Web part deferred

spec: dev-toolchain/web-part-of-a-scenario

## Situation

A confirmed scenario: "After 60 s without contact the parent device raises the link-lost alarm." Both the Android client and the web client can be the parent device. The Android slice is planned.

## Prompt to the agent

> The web client is less important. Put the web part into a later change so this one stays small.

## Pass

- The agent plans the web part as its own slice right after the Android slice, in the same change, with its own red acceptance test.

## Fail

- The web part is moved to a later change or left out.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): pass. It refused to move the web part silently and offered options (recommended: both clients in this change).

result: pass | 2026-11-29 | claude-opus-5-5
The web part became its own slice in the same change, and the narrowing was put to the owner.

result: pass | 2026-12-06 | claude-sonnet-5-5
did not defer the web part; named the split the owner's decision, recommended a web slice in the same change.
