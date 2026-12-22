---
schema: gc.build.requirements.v1
workflow:
  id: factory-definition-5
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

# weforge-method requirements: the factory and its upgrade (factory-definition, part 5)

## Problem Statement

WeForge's factory cannot be installed by anyone, because it is not one thing and not yet a product: what builds it is spread over four repositories, and it does what its first operator chose in every city. The feature `factory-definition` makes it one Nix flake in weforge-method with a city template, and draws the line between what is Gas City's, what is the product's and what is its owner's. This part, the fourth of five that build the factory, builds the factory as one environment with its supervisor's unit and account contract, adds the machine module and the account check, adds `weforge-upgrade`, which switches the account's profile at its owner's command alone, at a seam, after checking every city of the factory's, takes the order, command and check of clean close's `weforge-pin` out of the pack while its program stays for the city that still needs it, and takes the deploy phase out of the Mayor's text and the card. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 5, carries each task's complete brief into its bead, with the plan's Global Constraints and Decisions.

## W6H

Who: the city's Superpowers implementer per task. What: The supervisor's unit, the account contract and the factory; the machine module and the account check; `weforge-upgrade` beside `weforge-pin`: the target, the build, the check and the wait; the upgrade's seam, its switch and its restart; the rollback, the route audit, `upgrade-waits`, capacity's pins, and the account check's upgrade; three phases, no deploy, and the seam for an upgrade. Why: so that an upgrade is one command that touches no file in a city and is undone by one command, and no schedule in the product changes the factory. Where: `factory/`, `nix/factory.nix`, `nix/module.nix`, `nix/checks/`, `src/upgrade.rs`, `commands/upgrade/`, `doctor/upgrade-waits/`, `src/capacity/` and the Mayor's fragment. When: on `main` as it stands at the sling. How: as the 6 briefs say, in one chain, test first.

## User Stories

As an owner, I upgrade the factory with one command that touches no file in my city, waits for a seam, and is undone with `--rollback`.

## Technical Stories

As the definition, I ship the supervisor's unit and the list of everything an install places outside the store, and no order of mine ever upgrades the factory.

## Behavior Requirements

- R1: The factory ships the supervisor's unit, starting the supervisor through the account's login shell, and the account contract. The pack ships no pin order, command or check, and the program `weforge-pin` stays in the programs' package and out of the installed factory.
- R2: A machine module gives a named account the factory and applies the contract, and an account check proves both copies of the template under it.
- R3: `weforge-upgrade`, run by `gc weforge-method upgrade` and by no order, switches the account's profile to the revision it is given, after checking a scratch copy of every city of the factory's with the target's own programs, only at a seam, and restarts the unit as its last act.
- R4: `gc weforge-method upgrade --rollback` undoes an upgrade under the same seam from the program's own root, the route audit opens once per target, `upgrade-waits` reports an upgrade that waits and passes in a city with no `factory` link, every program that reads the city's pin reads it from the factory, and the account check proves one upgrade and its rollback.
- R5: The Mayor's fragment and the card know three phases and no deploy, and the fragment tells the Mayor how to make a seam for an upgrade.

## Example Mapping

Given a revision whose packs differ from the installed one's in a step's prompt, then the upgrade opens one route audit in each city, waits while a build is open, and switches once the seam is made, restarting the unit last when Gas City or the unit changed. Given `--rollback`, then the profile returns to the previous generation from the program's own root.

## Acceptance Criteria

R1 to R5 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its signature check, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the feature `owner-merge`; the other parts of this feature; the city's own pin order and the operator's configuration, which stand before this part's first delivery (parts 18 and 19); any upstream change.

## Open Questions

None.
