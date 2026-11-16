---
schema: gc.build.requirements.v1
workflow:
  id: liaison-notebook-1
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

# weforge-method requirements: the notebook's skill and the texts that start it (liaison-notebook, part 1)

## Problem Statement

A liaison that starts afresh knows the city from the stores and nothing of the person it works with or of what earlier liaisons learned about the job, and the notes it keeps sit in a harness memory folder it shares with the Mayor, with nothing to tell it when to read or write them. The change `liaison-notebook` gives the liaison a private notebook of its own, as its one memory, and a skill that says exactly how and when it reads and writes it and how what it learns climbs into its instructions. This part adds the skill `weforge-method.notebook`, whose shell blocks are what the liaison runs and what the tests run; re-pours five places of the liaison's prompt and turns the harness's memory off in the liaison's declaration; gives `leave-note` its pass and `fresh-start` the notebook; describes the notebook in the README, the skills' README and the roadmap; and adds one decision record. The spec is `docs/superpowers/specs/2026-11-16-liaison-notebook-design.md`; the plan is `docs/superpowers/plans/2026-11-16-liaison-notebook.md`, Part 1, whose task briefs, with the plan's Global Constraints and Decisions, are carried whole into their beads. It is built on the texts `operator-intent`'s part 1 leaves on `main`, its Task 1.2 as amended by the operator's four fixes to the liaison's prompt, and every rule it writes is given with its reason.

## W6H

Who: the city's Superpowers implementer per task. What: `skills/notebook/`, `agents/liaison/`, `skills/leave-note/`, `skills/fresh-start/`, `README.md`, `skills/README.md`, `docs/roadmap.md`, one record under `docs/adr/`, and the tests `tests/notebook.rs`, `tests/liaison.rs`, `tests/skills.rs` and `tests/pack.rs`. Why: so that each liaison begins from what earlier liaisons learned, and a call the operator and the liaison make together is remembered and carried through consistently. Where: the WeForge pack. When: after this plan's merge and `operator-intent`'s part 1's. How: as the five briefs say, in one chain.

## User Stories

As the operator, a liaison that has just started knows how we work together and applies a principle we made before without being told again, keeps contradicting me where I am wrong, and corrects or forgets anything in its notebook when I ask.

As the liaison, I have one place to write what I learn, and I know at each moment whether to write and where.

## Technical Stories

As the pack's tests, I run the skill's shell blocks as written: the notebook's place, a start's reading, the making and the forgetting, on scratch repositories.

As Gas City, I give the liaison's session the environment its declaration carries, with the harness's memory off.

## Behavior Requirements

- R1: The pack holds the skill `weforge-method.notebook`, the liaison's alone, which holds the reading and writing triggers, the two rules on content, the three marks, the four rungs, the rules that keep a notebook true, the notebook's place, a start's reading, the making and the steps of forgetting, and whose shell blocks do what the spec says when run.
- R2: The liaison's prompt changes in its five places, names the skill, holds its three standing duties and its start's order, and still names no path, host or tool; the liaison's declaration turns the harness's memory off.
- R3: `leave-note` holds the pass after its first step and before the leave-note is written, and `fresh-start` says that a fresh start with no leave-note begins from the stores, the operator's own record and the notebook.
- R4: The README, the skills' README and the roadmap describe the notebook, its skill and its setting where they describe the liaison.
- R5: The record decides the notebook, its place among the liaison's records, the ladder and the operator's consent, beside ADR 0029, and amends nothing.

## Example Mapping

Given `skills/notebook/SKILL.md`, then its front matter names `notebook` and it reads `$GC_ALIAS` before its first shell block. Given `WEFORGE_LIAISON_NOTEBOOK` unset, `XDG_STATE_HOME` unset and `GC_CITY_PATH` ending in `/weforge`, then the place's block yields `$HOME/.local/state/weforge-method/weforge/liaison-notebook`. Given nothing at the place and no `$GC_DIR/.liaison-notebook`, then the start's block prints `first`; given a notebook whose index names another city, `other`. Given a notebook with several commits and a phrase removed from its notes, then the forgetting's block leaves one commit, no object beyond it, the phrase in no file and no object, and `triggers.log` with the earlier commits' dates and triggers in UTC; given the phrase still in a note, then the block exits non-zero and the notebook's history is intact. Given `agents/liaison/agent.toml`, then its `env` holds `CLAUDE_CODE_DISABLE_AUTO_MEMORY = "1"` alone. Given the liaison's prompt, then `## What you keep` names the notebook's index before the mail from itself, and the prompt names `weforge-method.notebook` and no path.

## Acceptance Criteria

R1 to R5 hold under the tests the briefs name, each new one seen failing before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The city's reading, its pin, the liaison's start on Babbie and the drill (part 2); the notebook's content; a memory system for WeForge as a whole; a remote for the notebook; recovering unwritten notes from the harness's transcript; the charter's text; the operator's own record and its connector; the Mayor's fragment; any program's behaviour; any record in weforge-commons.

## Open Questions

None.
