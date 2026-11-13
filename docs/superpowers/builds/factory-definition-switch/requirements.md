---
schema: gc.build.requirements.v1
workflow:
  id: factory-definition-3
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

# weforge-method requirements: the factory and its switch (factory-definition, part 3)

## Problem Statement

The change `factory-definition` makes WeForge's factory one Nix flake installed in an account as a profile of its own. This part, the last of three that build it, assembles the factory with the supervisor's unit and the account contract, adds the machine module and the account check, re-aims `weforge-pin` to switch the account's profile at a seam and undo it, tells the Mayor how to make the seam, and writes the documents and two records. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`, revised from the plan's spike; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 3, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: the supervisor's unit, the account contract and the factory; the machine module and the account check; `weforge-pin` re-aimed: the switch; the rollback, the route audit and `pin-level`, and capacity's pins; the fragment's seam and the factory in the pack's words; the README, the delivery document, the roadmap and the records. Why: so that one revision of one repository fixes the whole factory and a merge reaches Babbie by one switch with no restart. Where: the repository's root, `nix/` and `factory/`. When: on `main` as it stands at the sling, after part 2 of this change merged. How: as the 6 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured.

As the Mayor, a merge to the factory's `main` reaches the city by the `pin` order at a seam I can make, and a switch that breaks the city is undone by one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, and write nothing into a person's own harness configuration.

## Behavior Requirements

- R1: The factory ships the supervisor's unit, starting the supervisor through the account's login shell, and the account contract.
- R2: A machine module gives a named account the factory and applies the contract, and an account check proves both copies of the template under it and one switch made by the `pin` order.
- R3: `weforge-pin` switches the account's profile to the target revision after checking a scratch copy of every registered city with the target's own `gc`, only at a seam, survives the restart it schedules, and retires clean close's pin-specific half.
- R4: `weforge-pin --rollback` undoes a switch under the same seam and holds the revision it left, the route audit opens once per target, `pin-level` reads the factory's revision, and the capacity route's proof reads its pins from the factory.
- R5: The Mayor's fragment says how a seam is made for a switch, and the pack's text describes the factory as it is.
- R6: The README carries the account's install steps, `docs/delivery.md` and the roadmap describe the factory's delivery with its interim section, and two records state the decisions.

## Example Mapping

Given an open workflow in a rig of either registered city, then the pin waits with one task. Given a failed check in one city, then nothing switches. Given a switch whose unwrapped Gas City and unit are unchanged, then no restart is scheduled; given a changed one, the restart is scheduled after everything else. Given a rollback, then the revision left is not switched to again while its task is open.

## Acceptance Criteria

R1 to R6 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight; the account check, run detached, passes.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the other parts of this change; any upstream change.

## Open Questions

None.
