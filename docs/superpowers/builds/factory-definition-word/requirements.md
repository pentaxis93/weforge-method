---
schema: gc.build.requirements.v1
workflow:
  id: factory-definition-6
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

# weforge-method requirements: the word, the loop and the documents (factory-definition, part 6)

## Problem Statement

WeForge's factory cannot be installed by anyone, because it is not one thing and not yet a product: what builds it is spread over four repositories, and it does what its first operator chose in every city. The feature `factory-definition` makes it one Nix flake in weforge-method with a city template, and draws the line between what is Gas City's, what is the product's and what is its owner's. This part, the fifth of five that build the factory, adds the skill `weforge-method.loop` and has the Mayor's, the hand's and the liaison's text cite it, cuts what names the operator's machine or the operator, says "feature" for the unit of work in every text the pack ships and its programs print, tests what the product is free of, and writes the README, the delivery document, the roadmap and three records. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 6, carries each task's complete brief into its bead, with the plan's Global Constraints and Decisions.

## W6H

Who: the city's Superpowers implementer per task. What: The skill `weforge-method.loop`, and the prompts that cite it; the cuts, and what a released factory does said as it does it; the word; what the product is free of; the README, the delivery document, the roadmap and the records. Why: so that a session of any city reads how the work runs from the installed factory, in text that names no other project and uses one word for the unit of work. Where: `skills/loop/`, the prompts and the fragment, every shipped text, the programs' strings, `tests/`, `README.md`, `docs/` and `AGENTS.md`. When: on `main` as it stands at the sling. How: as the 5 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured, and the factory merges nothing, publishes nothing and passes no proposal until I set its lines.

As the Mayor, I see the city's autonomy at every start, make a seam when an upgrade waits, and undo an upgrade that breaks the city with one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, write nothing into a person's own harness configuration, and hold each cautious default in the program that performs the act.

## Behavior Requirements

- R1: The pack holds the skill `weforge-method.loop`, which describes how the work runs in any city, and the Mayor's fragment, the hand's prompt and the liaison's prompt cite it and state the rules they cited a record for.
- R2: The pack's text and its programs' strings name no machine, no person and no scratch layout, and say what a released factory does as it does it.
- R3: "Feature" is the term for the unit of work in every text the pack ships and its programs print, and a test fails when the retired term returns.
- R4: A test fails on a path, host, secret's path, machine's layout, provider, Radicle ID, other WeForge repository or person's address in the template, the defaults, the pack's text or its programs' strings, outside the places it allows by name.
- R5: The README carries the account's install steps and the autonomy settings, `docs/delivery.md` describes the install and the upgrade command, the roadmap and `AGENTS.md` describe the factory, and three records state the decisions.

## Example Mapping

Given the shipped text, then no line names a Radicle ID, a host, a path under a home or a secrets directory outside the test's allow list, and none uses the retired term from the test's closed list. Given the Mayor's fragment, then it cites `weforge-method.loop` and states the three doors itself.

## Acceptance Criteria

R1 to R5 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its signature check, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the feature `owner-merge`; the other parts of this feature; any upstream change.

## Open Questions

None.
