---
schema: gc.build.requirements.v1
workflow:
  id: factory-definition-1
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

# weforge-method requirements: the flake (factory-definition, part 1)

## Problem Statement

WeForge's factory cannot be installed, because it is not one thing: its pins disagree and are spread over four repositories. The change `factory-definition` makes it one Nix flake in weforge-method. This part, the first of three that build it, pins Gas City, `bd` and Dolt once, pins and wraps the harnesses and the tools they call, gives the definition one version, and ships every pack a city imports as a directory with Python bound. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`, revised from the plan's spike; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 1, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: Gas City, `bd` and Dolt pinned once in the flake; the tools, the harnesses and the wrappers; one version, read from `Cargo.toml`; the packs as an output, with Python bound. Why: so that one revision of one repository fixes the whole factory and a merge reaches Babbie by one switch with no restart. Where: the repository's root, `nix/` and `factory/`. When: on `main` as it stands at the sling, after clean close's parts 1 and 5. How: as the 4 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured.

As the Mayor, a merge to the factory's `main` reaches the city by the `pin` order at a seam I can make, and a switch that breaks the city is undone by one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, and write nothing into a person's own harness configuration.

## Behavior Requirements

- R1: The flake pins Gas City with its patch, `bd` and Dolt once, as parts of their own, and checks that each reports its pinned version.
- R2: The flake pins the harnesses, both forges' tools and what `gc` and the checks call, and wraps `gc` with the lifecycle's delegation and the metrics' opt-outs and the harnesses with their auto-update off.
- R3: The definition has one version, the root `Cargo.toml`'s, which every program and the wrapped `gc` report with the revision.
- R4: Every pack a city imports is a directory of the factory, with every `python3` in the upstream copies bound to the definition's Python.

## Example Mapping

Given the flake, then `gc version` prints `1.5.1+7497` and the factory's line, and no shipped pack calls `python3` by name. Given `bd metrics` under the wrapped `gc`'s environment, then it reads `OFF`.

## Acceptance Criteria

R1 to R4 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the other parts of this change; any upstream change.

## Open Questions

None.
