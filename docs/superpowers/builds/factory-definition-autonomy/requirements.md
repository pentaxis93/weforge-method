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

# weforge-method requirements: the settings file and the factory's autonomy (factory-definition, part 3)

## Problem Statement

WeForge's factory cannot be installed by anyone, because it is not one thing and not yet a product: what builds it is spread over four repositories, and it does what its first operator chose in every city. The feature `factory-definition` makes it one Nix flake in weforge-method with a city template, and draws the line between what is Gas City's, what is the product's and what is its owner's. This part, the second of five that build the factory, gives the pack's programs the city's settings file, `weforge.toml`, with its integrations and its `[autonomy]` table, so that `weforge-forge merge` refuses without `merge = "factory"`, a proposal passes at silence only with `proposal_deadline`, the bridge publishes only the scopes `publish_stores` names, and a city with nothing configured records its proposals and reports no fault. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 3, carries each task's complete brief into its bead, with the plan's Global Constraints and Decisions.

## W6H

Who: the city's Superpowers implementer per task. What: The settings file, its example, and channels that expand nothing; a proposal with nothing configured, and the deadline's line; the merge held by `weforge-forge`, and the build that stops at its proposal; the stores published by the line alone; the skills' merge, the `autonomy` command and the Mayor's account of the table. Why: so that a released factory changes nothing outside its own workspace without its owner's act, and the default is held by the program that performs the act. Where: `src/settings.rs`, `src/bin/settings.rs`, the forge program, the channel, the watchdog, the wake, the bridge, `publish`'s step prompts, the `ship` and `radicle` skills, the Mayor's fragment and the hand's prompt. When: on `main` as it stands at the sling. How: as the 5 briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured, and the factory merges nothing, publishes nothing and passes no proposal until I set its lines.

As the Mayor, I see the city's autonomy at every start, make a seam when an upgrade waits, and undo an upgrade that breaks the city with one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, write nothing into a person's own harness configuration, and hold each cautious default in the program that performs the act.

## Behavior Requirements

- R1: The pack's programs read the city's `weforge.toml`: its integrations, with an environment variable first and every integration off without either, and its `[autonomy]` table, which nothing but the file sets; an unknown line is an error under which no autonomy setting is on; the factory ships the example; and no MCP declaration of the pack expands a variable.
- R2: With no settings file a proposal is recorded and stands in the briefing, nothing pings, and nothing is reported as a fault for an integration not configured; without `proposal_deadline` every proposal waits and the watchdog passes none.
- R3: Without `merge = "factory"`, `weforge-forge merge` refuses with `operator-merge`, and a build parks at its reviewed proposal and resumes to its close once the operator has merged it.
- R4: The bridge publishes the scopes `publish_stores` names and no others, and makes a hub's first commit under the person's own git identity.
- R5: The `ship` and `radicle` skills merge through `weforge-forge merge`, `gc weforge-method autonomy` prints the city's settings, and the Mayor's fragment and the hand's prompt say what the settings are and that no session edits them.

## Example Mapping

Given no `weforge.toml`, then `weforge-forge merge` prints `{"refused": "operator-merge", ...}` and exits 3, `escalate` records a proposal that waits and answers `delivery: recorded`, the watchdog passes none, and the bridge publishes nothing. Given `WEFORGE_BRIDGE_PUSH` set and no line, then the bridge still publishes nothing. Given the three lines, then the merge runs, a proposal passes at its deadline and the named scopes are published.

## Acceptance Criteria

R1 to R5 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its signature check, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the feature `owner-merge`; the other parts of this feature; any upstream change.

## Open Questions

None.
