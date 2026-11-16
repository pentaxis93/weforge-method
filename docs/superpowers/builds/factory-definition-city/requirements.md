---
schema: gc.build.requirements.v1
workflow:
  id: factory-definition-4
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

# weforge-method requirements: the city's side (factory-definition, part 4)

## Problem Statement

WeForge's factory cannot be installed by anyone, because it is not one thing and not yet a product: what builds it is spread over four repositories, and it does what its first operator chose in every city. The feature `factory-definition` makes it one Nix flake in weforge-method with a city template, and draws the line between what is Gas City's, what is the product's and what is its owner's. This part, the third of five that build the factory, moves the Mayor's agent, prompt and channel into the pack, writes WeForge's defaults and the template in a Claude and a Codex copy, keeps the programs' state and a build's evidence in Gas City's own directory for the pack, and adds the doctor's checks of a city's copied lines, of a template nothing calls and of a bead typed `feature`. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 4, carries each task's complete brief into its bead, with the plan's Global Constraints and Decisions.

## W6H

Who: the city's Superpowers implementer per task. What: The Mayor in the pack, its prompt and its channel; WeForge's defaults and the template's two copies; the programs' state and a build's evidence in Gas City's directory for the pack; the doctor's three checks of a city. Why: so that a city made from the template holds only its owner's choices and runs on either provider alone. Where: `agents/mayor/`, `factory/`, `nix/template.nix`, `src/state.rs`, `src/evidence.rs`, `publish`'s evidence step and `doctor/`. When: on `main` as it stands at the sling. How: as the 4 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured, and the factory merges nothing, publishes nothing and passes no proposal until I set its lines.

As the Mayor, I see the city's autonomy at every start, make a seam when an upgrade waits, and undo an upgrade that breaks the city with one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, write nothing into a person's own harness configuration, and hold each cautious default in the program that performs the act.

## Behavior Requirements

- R1: The Mayor's agent, prompt and channel are the pack's: the prompt opens with the charter's slot, takes the city from Gas City and its facts from the `city-facts` slot, the channel is projected into the Mayor's own working directory for either harness, and the programs know the Mayor by its alias and by either template.
- R2: WeForge's defaults are fragments of the factory, and the template has a Claude copy and a Codex copy from one source, each making a city with `gc init --from` that lints and starts with nothing configured.
- R3: The programs keep their state in Gas City's own directory for the pack, and a build's evidence is written there.
- R4: Doctor checks name a city's copied lines that differ from the installed template's, a template name that no prompt calls, and a bead typed `feature`.

## Example Mapping

Given a directory holding only the `factory` link, then `gc init --from <city>/factory/template/codex <city>` makes a city that lints and starts with nothing configured. Given a city that defines `city-fact`, misspelt, then the doctor names it uncalled.

## Acceptance Criteria

R1 to R4 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its signature check, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the feature `owner-merge`; the other parts of this feature; any upstream change.

## Open Questions

None.
