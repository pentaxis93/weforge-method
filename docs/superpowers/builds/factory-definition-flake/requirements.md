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

# weforge-method requirements: the flake (factory-definition, part 2)

## Problem Statement

WeForge's factory cannot be installed by anyone, because it is not one thing and not yet a product: what builds it is spread over four repositories, and it does what its first operator chose in every city. The feature `factory-definition` makes it one Nix flake in weforge-method with a city template, and draws the line between what is Gas City's, what is the product's and what is its owner's. This part, the first of five that build the factory, pins Gas City, `bd` and Dolt once, pins and wraps the harnesses and the tools they call, gives the definition one version, and ships every pack a city imports as a directory with Python bound. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 2, carries each task's complete brief into its bead, with the plan's Global Constraints and Decisions.

## W6H

Who: the city's Superpowers implementer per task. What: Gas City, `bd` and Dolt pinned once in the flake; the tools, the harnesses and the wrappers; one version, read from `Cargo.toml`; the packs as an output, with Python bound. Why: so that one revision of one repository fixes the whole factory, every version exact. Where: the repository's root, `nix/`, `src/forge.rs` and `src/version.rs`. When: on `main` as it stands at the sling. How: as the 4 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured, and the factory merges nothing, publishes nothing and passes no proposal until I set its lines.

As the Mayor, I see the city's autonomy at every start, make a seam when an upgrade waits, and undo an upgrade that breaks the city with one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, write nothing into a person's own harness configuration, and hold each cautious default in the program that performs the act.

## Behavior Requirements

- R1: The flake pins Gas City with its patch, `bd` and Dolt once, as parts of their own, and checks that each reports its pinned version.
- R2: The flake pins the harnesses, both forges' tools and what `gc` and the checks call, and wraps `gc` with the metrics' opt-outs and with the lifecycle's delegation under the account's own Gas City home alone, and the harnesses with their auto-update off.
- R3: The definition has one version, the root `Cargo.toml`'s, which every program and the wrapped `gc` report with the revision.
- R4: Every pack a city imports is a directory of the factory, with every `python3` in the upstream copies bound to the definition's Python.

## Example Mapping

Given the flake, then `gc version` prints `1.5.1+7497` and the factory's line, and no shipped pack calls `python3` by name. Given `bd metrics` under the wrapped `gc`'s environment, then it reads `OFF`. Given `GC_HOME` naming another home, then the wrapped `gc` sets no delegation to the account's unit.

## Acceptance Criteria

R1 to R4 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its signature check, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the feature `owner-merge`; the other parts of this feature; any upstream change.

## Open Questions

None.
