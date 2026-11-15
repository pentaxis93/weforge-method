---
schema: gc.build.requirements.v1
workflow:
  id: liaison-agent-2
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

# weforge-method requirements: the liaison (liaison-agent, part 2)

## Problem Statement

The Mayor runs the city and is also the one session the operator talks with, and the two jobs cost each other: conversation fills the Mayor's context, the thread of a conversation does not survive the Mayor's handoffs, and the context around a change is carried into its brainstorm by hand. The change `liaison-agent` gives every WeForge city a standing session, the liaison, that the operator talks with; it carries their word to the Mayor by mail, takes the Mayor's proposals first and settles or carries them, and writes a change's handover. This part gives the WeForge pack the liaison's agent, prompt and channel, its two commands and the handover skill, the Mayor's section on it, first refusal in the channel and the watchdog, the checks, the documents and the record. It lands on the pack and the city as they are today, ahead of `factory-definition` and `personal-pack`; the city declares the liaison's session in the change's part 6. The spec is `docs/superpowers/specs/2026-11-15-liaison-agent-design.md`; the plan is `docs/superpowers/plans/2026-11-15-liaison-agent.md`, Part 2, whose task briefs, with the plan's Global Constraints and Decisions, are carried whole into their beads.

## W6H

Who: the city's Superpowers implementer per task. What: `agents/liaison/`, three skills under `skills/`, the Mayor's fragment, `src/channel/`, `src/watchdog.rs`, the orders' comments, the tests, the README, the roadmap, `docs/delivery.md` and ADR 0029 with the two records it amends. Why: so that the Mayor runs the city without conversation, the operator talks at their own pace across the Mayor's handoffs, and a city with the liaison off alerts its operator exactly as today. Where: the WeForge pack. When: after part 1's merge. How: as the eight briefs say, in one chain.

## User Stories

As the operator, I talk with the liaison from my phone, my word reaches the Mayor as its mail with the word on its bead, and a proposal a standing word of mine already answers never rings my phone.

As the Mayor, the liaison's mail is my positive pole's word, I answer by mail where it names a path, and a proposal I send reaches the liaison first where one runs and the operator at once where none does.

## Technical Stories

As the channel, I read from Gas City whether a liaison runs, treat a failed reading as none, and deliver a proposal once, whoever delivers it.

As the watchdog, I deliver a proposal a running liaison has not answered or delivered within the bound.

## Behavior Requirements

- R1: The pack declares the agent `liaison` for the city, in its own directory, with its channel, and its prompt opens with the `liaison-charter` slot, declares the liaison's duties and limits, and renders the strategy tool's passage only where a pack defines `strategy-tool`.
- R2: The pack holds the skills `leave-note`, `fresh-start` and `handover`, as the spec's "The handoff" and "The handover" give them.
- R3: The Mayor's fragment holds the section on the liaison, its four changed sentences and its one added sentence, and nothing else of it changes.
- R4: `escalate`, where a liaison runs, writes the bead, mails the liaison with `--notify` and alerts no one; where none runs it delivers at once.
- R5: The liaison's tool `alert` delivers through the carrier once, records the delivery on a proposal's bead, records a proposal put to the operator in conversation, and is offered to the liaison's session alone.
- R6: The watchdog delivers a proposal that is unanswered and undelivered past the bound, once, and applies no bound where no liaison runs.
- R7: The capacity card counts the liaison as no hand and the standing bead as no line.
- R8: The README, `docs/roadmap.md` and `docs/delivery.md` describe the liaison and its setting, and the record states the decisions as built.

## Example Mapping

Given a session list with a row of alias `liaison` in state `active`, then `escalate` mails `liaison` with `--notify`, records `weforge.escalation.liaison_mailed_at` and runs no `curl`. Given no such row, or a session list that fails, then `escalate` pings the carrier and records `pinged_at` and `delivered_by = escalate`. Given an open proposal with `sent_at` sixteen minutes ago, no operator's comment, no `pinged_at` and a liaison running, then the watchdog delivers it once and records `delivered_by = watchdog`; at ten minutes it holds it; with a comment authored `liaison` it never delivers it, liaison or none. Given `alert` called for a bead already holding `pinged_at`, then it sends nothing and answers `already delivered`. Given the template `weforge-method.hand`, then `tools/list` offers neither `escalate` nor `alert`.

## Acceptance Criteria

R1 to R8 hold under the tests the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The wake (part 1); the city's files, its named session, its Remote Control, its patch and its pin (part 6); weforge-commons (part 3); the private pack (part 4); `factory-definition`'s defaults, template and settings file and `personal-pack`'s doctor check and example pack, which take their seams with this part at their slings; any upstream change.

## Open Questions

None.
