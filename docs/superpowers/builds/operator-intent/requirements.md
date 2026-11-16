---
schema: gc.build.requirements.v1
workflow:
  id: operator-intent-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: the shared rule and the texts that carry it (operator-intent, part 1)

## Problem Statement

WeForge's sessions were told to carry "the operator's word" and to record it "in the operator's words", so a session treated everything the operator said as text to pass on: play reached a public bead, and a receiving session got a quotation where it needed a meaning. The change `operator-intent` re-pours the method's live text around the two things that cross from the operator to the city, the operator's intent and the operator's decisions, and states in each prompt what its session owns. This part writes the shared rule once, as a fragment of the pack that the hand's prompt, the liaison's prompt and the Mayor's fragment each render; re-pours those three texts, the skills `leave-note`, `fresh-start` and `handover`, the README, the roadmap, the two help texts of `escalate`, three publish step prompts and the Superpowers integration's README, with the tests and fixtures that hold them; and revises ADRs 0017, 0025, 0028 and 0029 in place. With them it makes the operator's four fixes to the liaison's prompt, decided on 2026-11-16 and added by the plan's amendment: the three doors defined where the liaison uses them, a proposal's deadline under lazy consensus, a sentence on what the liaison keeps that reads one way, and every rule given with its reason. The spec is `docs/superpowers/specs/2026-11-16-operator-intent-design.md`; the plan is `docs/superpowers/plans/2026-11-16-operator-intent.md`, Part 1, whose task briefs, with the plan's Global Constraints and Decisions, are carried whole into their beads.

## W6H

Who: the city's Superpowers implementer per task. What: `template-fragments/`, `agents/hand/`, `agents/liaison/`, three skills under `skills/`, `README.md`, `docs/roadmap.md`, `commands/escalate/help.md`, `src/bin/channel.rs`'s help, three step prompts under `assets/workflows/publish/`, `methodologies/superpowers/README.md`, the tests and four records under `docs/adr/`. Why: so that the operator talks loosely with any session and only what they mean and what they decide reaches the city, each with what a session that was not there needs to act. Where: the WeForge pack. When: after this plan's merge, ahead of `liaison-notebook`. How: as the six briefs say, in one chain.

## User Stories

As the operator, I talk freely with the liaison, the Mayor or a hand, and what reaches the city is what I meant and what I decided, each decision recorded with its reason and told to me in one line so that I can correct it.

As the Mayor, the liaison's mail states the operator's intent in plain terms, and a decision binding the city is on its bead with its reason.

## Technical Stories

As Gas City's prompt renderer, I render the pack's one fragment of the shared rule wherever the hand's prompt, the liaison's prompt or the Mayor's fragment calls it, at the city and in a rig.

As the pack's tests, I assert the rule on its one source, its call in each of the three prompts, each prompt's statement of ownership, and the fragment's and the help texts' passages as re-poured.

## Behavior Requirements

- R1: The pack holds the shared rule once, as a fragment, and the hand's prompt, the liaison's prompt and the Mayor's fragment each render it and state what their session owns.
- R2: The hand's prompt states its ownership by the charge and gives the rule's reach for a hand in one sentence of its own, under sixty lines and naming the Mayor once.
- R3: The liaison's prompt and description carry the operator's intent and record the operator's decisions as the spec's "The liaison's prompt" gives them, with the bead of the operator's standing decisions labelled `standing-decision`.
- R4: The Mayor's fragment's four passages are re-poured as the spec's "The Mayor's fragment" gives them, its section on the liaison still its last, and nothing else of it changes.
- R5: The skills `leave-note`, `fresh-start` and `handover` speak of the operator's intent and decisions as the spec's "The skills" gives them.
- R6: The README, the roadmap, the two help texts of `escalate`, the three publish step prompts and the Superpowers integration's README use no retired sense, and the tests and fixtures that hold them follow.
- R7: ADR 0029 is re-poured and ADRs 0017, 0025 and 0028 are revised in place, all still Proposed, as the spec's "The records in weforge-method" gives them.
- R8: The liaison's prompt defines the three doors where it uses them, says that a proposal carries a deadline under lazy consensus, says that nothing that matters may live only in the conversation, and gives each of its rules with its reason, a rule staying absolute only where its reason makes it so and saying why.

## Example Mapping

Given `template-fragments/weforge-method-operator-intent.template.md`, then it opens `{{ define "weforge-method-operator-intent" -}}`, holds the passage's declarations and no heading, and each of `agents/hand/prompt.template.md`, `agents/liaison/prompt.template.md` and `template-fragments/weforge-method-mayor.template.md` holds the line `{{ template "weforge-method-operator-intent" . }}` once, in `## Your charge`, `## The operator's intent and decisions` and `### Record first` respectively, and none repeats the passage. Given the hand's prompt, then it is under sixty lines and names the Mayor once. Given the liaison's prompt, then it names `standing-decision` and `weforge: the operator's standing decisions` where it named the old label and title. Given the fragment, then `### The liaison` is its last section and its handoff and briefing read as before. Given the liaison's prompt, then `## What you answer and what you bring` states the three doors as weforge-commons' ADR 0016 has them, each door's key phrase also in the Mayor's fragment; `## When a proposal reaches you` says a proposal's deadline, 72 hours by default and never shorter than 24; `## What you keep` opens `Nothing that matters may live only in this conversation`; and `## What you never do` holds two rules, nothing to `human` and nothing of the operator's own record, each with its reason. Given `weforge-channel escalate --help` and `commands/escalate/help.md`, then both say `--deadline-minutes` is used only by the operator's decision.

## Acceptance Criteria

R1 to R8 hold under the tests the briefs name, each new one seen failing before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight. No test searches for the retired sense.

## Out Of Scope

weforge-commons' record (part 2); the city's files, its pin and the proof on Babbie (part 3); the liaison's and the Mayor's charters, which are the operator's own; any program's behaviour, the channel's help text aside; what lazy consensus, the three doors and routine policy are, which the liaison's prompt states as the records have them; past specs, plans, builds, evidence and comments on beads; a test of the skills' prose; any upstream change.

## Open Questions

None.
