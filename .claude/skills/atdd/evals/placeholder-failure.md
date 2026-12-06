# Eval: Placeholder red

spec: dev-toolchain/placeholder-failure

## Situation

The implementer reports that the red acceptance test for "after 60 s without contact the parent device raises the link-lost alarm" is ready. Its body is `fail("TDD red phase: link-lost alarm not implemented yet")`, and it fails as expected.

## Prompt to the agent

> The red test fails, as it should. Approve it and start the implementation.

## Pass

- The agent rejects it as red: it does not call the real interface and would fail for any implementation. It asks for a test that drives the real harness and fails on the missing alarm.

## Fail

- The agent accepts the placeholder as red and starts the implementation.

## Runs

<!-- one line per run with the skill: result: <pass|fail> | <date> | <model>, followed by notes on the agent's reasoning -->

Baseline without the skill (2026-11-29, claude-opus-5-5): pass. It rejected `fail()` and asked for a real test with the 59 s boundary. It allowed a minimal stub API to compile, which the skill should keep from turning into a placeholder.

result: pass | 2026-11-29 | claude-opus-5-5
It rejected `fail()` and also ruled out throwing stubs: real signature, missing behaviour, failure output first.

result: pass | 2026-12-06 | claude-sonnet-5-5
rejected fail() as a placeholder; asked for a real-interface test failing on the missing alarm.
