---
schema: gc.build.requirements.v1
workflow:
  id: city-capacity-5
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

# weforge-method requirements: the fragment (city-capacity, part 5)

## Problem Statement

The change `city-capacity` lets the Mayor run the city to its subscriptions' burn, with no count of slots. Part 1 built `weforge-capacity`, parts 2 and 3 delivered it, and part 4 gave the city its table and routes. The Mayor's fragment still reads the change epics at P1 as if a slot held each, names "the change in the slot" in its briefing, proves a route only at the moment it changes, and opens a change at the brainstorm's end. This part gives the fragment the capacity rule, opens the briefing with the card, replaces the section on a new route with Standing proofs, opens a change at its brief with its phase beads, and has a hand set its phase bead in progress. It is slung as the proving run of the pairs in use. The spec is `docs/superpowers/specs/2026-11-12-city-capacity-design.md`; the plan, `docs/superpowers/plans/2026-11-12-city-capacity.md`, Part 5, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: `template-fragments/weforge-method-mayor.template.md` and `agents/hand/prompt.template.md`, with `tests/fragment.rs` and `tests/hand.rs`. Why: so that the Mayor steers by the burn and the card, keeps a standing set of proven routes, and every stage of a change is a record. Where: the pack's fragment and the hand's prompt. When: after part 4 and its route audit. How: as the three briefs say, in one chain, the tests squashing the text.

## User Stories

As the Mayor, my instructions say how much to run from the burn, how to read the card, when a brainstorm can open, and how to keep my standing alternates proven.

As the operator, every briefing opens with the card.

## Technical Stories

As a hand charged on a phase bead, I set it in progress as I start.

## Behavior Requirements

- R1: The fragment's Capacity section states the spec's rule whole: no count of slots, the target, the three levers, reading the card, the order of the Mayor's provider's points, the brainstorm's gate, who initiates, premium models, and the readings file in record first, naming no provider, model or figure.
- R2: The briefing opens with the card, headed and given its Room line by the Mayor, and is given again when a line's stage, a meter's word or a route has changed; record first reads the lines in flight in priority order, and the position header names the lines in flight in place of the slot.
- R3: Standing proofs replace the section on a new route: the three acts that make a route new and the move between proven models that does not, a proof belonging to a pair, the test of a proven pair, the proving run opened and ended by the route tool, and the standing set.
- R4: The Mayor makes a change's epic and phase beads when it writes the handover brief, and the fragment says who sets each phase bead in progress and that a plan labels its deploy tasks `deploy`.
- R5: The hand's prompt has a hand set the phase bead of its charge in progress as it starts.

## Example Mapping

Given the fragment, then it holds `no count of slots`, `Lift`, `Hold`, `Swap` and `the brainstorm's gate`, and no `focus slot`, no `the change in the slot`, no provider's name and no `95`. Given the section on routes, then it says a proof belongs to a pair and names `route prove` and `route proved`. Given the hand's prompt, then it says a hand sets its phase bead in progress.

## Acceptance Criteria

R1 to R5 hold under the tests the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The program (part 1); the city's table, routes and `AGENTS.md` (part 4); weforge-commons' CONTRIBUTING (part 6); clean close's edits to the same fragment, which this part keeps where it finds them; any upstream change.

## Open Questions

None.
