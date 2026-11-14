---
schema: gc.build.requirements.v1
workflow:
  id: factory-definition-2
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

# weforge-method requirements: the city's side (factory-definition, part 2)

## Problem Statement

The change `factory-definition` makes WeForge's factory one Nix flake and a city a copy of its template that holds only its owner's choices. This part, the second of three that build the definition, gives the pack's programs the city's settings file and one state directory for each city, gives the pack the Mayor's agent with its channel, and adds WeForge's defaults, the template's two copies, the test of what they are free of and the check of a city's copied remainder. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`, revised from the plan's spike; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 2, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: the settings file and its example; one state directory for each city; the Mayor in the pack, its prompt and its channel; WeForge's defaults and the template's two copies; what the template is free of; the doctor check of the copied remainder. Why: so that one revision of one repository fixes the whole factory and a merge reaches Babbie by one switch with no restart. Where: the repository's root, `nix/` and `factory/`. When: on `main` as it stands at the sling, after part 1 of this change merged. How: as the 6 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured.

As the Mayor, a merge to the factory's `main` reaches the city by the `pin` order at a seam I can make, and a switch that breaks the city is undone by one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, and write nothing into a person's own harness configuration.

## Behavior Requirements

- R1: The pack's programs read the city's `weforge.toml`, with an environment variable first and every integration off without either, and the factory ships the example.
- R2: The watchdog and the wake keep their state in one directory for each city, outside the city and the store, carried once from where it was.
- R3: The Mayor's agent, prompt and channel are the pack's, the prompt opening with the charter's slot, the channel projected into the Mayor's own working directory for either harness, and the channel and the watchdog know the Mayor by its session's name.
- R4: WeForge's defaults are fragments of the factory, and the template has a Claude copy and a Codex copy from one source, each making a city with `gc init --from` that lints.
- R5: A test fails on a path, host, secret's path, forge or provider in the template, the defaults or the pack's text outside the allowed places.
- R6: A doctor check names each of a city's copied lines that is WeForge's and differs from the installed template's copy for its provider.

## Example Mapping

Given a directory holding only the `factory` link, then `gc init --from <link>/template/claude` makes a city that lints with `0 remote import(s)`; given no link, init fails. Given `[session]` in `overrides.toml`, then it wins over the defaults; in `city.toml`, then it does not. Given no `weforge.toml`, then the watchdog pings nothing and reports no failure. Given `GC_TEMPLATE=weforge-method.mayor`, then the channel offers `escalate`.

## Acceptance Criteria

R1 to R6 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the other parts of this change; any upstream change.

## Open Questions

None.
