---
name: example-mapping
description: Example Mapping session that turns a change's rules into owner-confirmed examples before any spec scenario is written (Specification by Example). Use when drafting or revising delta specs or an example-map.md, when a requirement has no concrete examples yet, or when the owner says a rule is obvious or asks you to pick values.
---

# Example Mapping

Specification by Example: the owner and the agent agree on **concrete examples** first; only **confirmed** examples become scenarios. The output is the change's `example-map.md` (template from the project's OpenSpec schema). The specs step is blocked until the map has no open question.

Project specifics (capabilities, test seams, safety rules, glossary path) come from the project's OpenSpec config (`openspec/config.yaml`: `context`, `rules.example-map`, `rules.specs`) and its glossary. Read them first; this skill names none of them.

## Cards

Each rule is one section of the map, with Wynne's four cards:

- **Rule:** one sentence that can become a SHALL requirement.
- **Examples:** each a concrete case with exact values (times, counts, states) and the visible result. Marked `- proposed:` until the owner agrees, then `- confirmed:`. Safety rules carry at least one failure example.
- **Questions:** `- [ ]` while open, `- [x]` with the answer once the owner decided. Any guess you would otherwise make is a question.
- **Seam:** where the acceptance test runs, chosen from the seams in the project context, and what that seam does not catch.

**Confirmed** means the owner said yes to that example with those values. "Looks good", "go ahead", "I'm in a hurry" or "pick something sensible" confirm nothing; they are a cue to ask a sharper question.

## Steps

1. **Gather facts.** Read the proposal, the affected main specs, the glossary and the code paths the proposal names. Facts are your job: look them up instead of asking the owner. Done when you can state each rule in one sentence.
2. **Map one rule per round.** For the rule, propose 2–4 examples (happy path, edge, failure) with exact values and the seam, and list the questions that decide the values. Ask the owner in a `grilling` round (call the Skill tool with "grilling"): number the questions, give your recommended answer, word them so "yes" accepts it. Done when the owner answered this round.
3. **Write the map.** Record the owner's answers: answered questions `- [x]` with the answer, agreed examples `- confirmed:`, the rest `- proposed:`. Done when every example of the rule is confirmed or explicitly dropped, every question is ticked, and the seam is named.
4. **Sharpen terms.** When a word is vague or overloaded ("a while", "offline", "silent"), propose one precise term with its meaning and add it to the glossary in the same round. Done when every term the examples use is defined there.
5. **Repeat** steps 2–4 for the next rule. A "trivial" rule still gets at least one confirmed example; keep that round short.
6. **Hand over to specs.** Only now write `#### Scenario` blocks, one per confirmed example, with its exact values. Then dispatch a fresh-context subagent with only the map and the drafted delta specs: it lists any scenario without a confirmed example and any value that differs from the map. Done when that review finds nothing.

## Red flags

Each of these means: stop, turn it into a question for the owner.

- "The owner said go ahead, so the proposed example is fine."
- "I'll write the scenario as a draft with a proposed value."
- "The requirement is obvious, an example map is overhead."
- "I added this scenario on purpose; the owner can delete it."
- "A sensible default is 20 s / 60 s / 5 %."
- "I'll list the open questions at the end of the spec."
