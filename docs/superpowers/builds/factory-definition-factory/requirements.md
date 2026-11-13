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

# weforge-method requirements: the factory (factory-definition, part 1)

## Problem Statement

WeForge's factory cannot be installed, because it is not one thing: what builds it is spread over weforge-method, pentaxis93-nix-config, weforge-infra and the city's repository, its pins disagree, and a new program takes three repositories, two patches and a restart of Babbie to deliver. The change `factory-definition` makes the factory one Nix flake in weforge-method with every version exact, a city template that names no path, secret, forge or provider, and an install in an account as a Nix profile of its own that Babbie takes as an adopter would. This part builds the definition: the flake's four outputs, the packs, the wrappers, the unit, the account contract, the template and defaults, the Mayor's agent, the programs' settings file and state, the re-aimed pin, the checks, the documents and two records. The spec is `docs/superpowers/specs/2026-11-13-factory-definition-design.md`, revised from the plan's spike; the plan, `docs/superpowers/plans/2026-11-13-factory-definition.md`, Part 1, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: Gas City, `bd` and Dolt pinned once; the harnesses and tools pinned and wrapped; one version; every pack as a directory with Python bound; the settings file and its example; one state directory for each city; the Mayor's agent, prompt and channel in the pack; the defaults and the template's two copies; the test of what the template is free of; the remainder check; the unit, the account contract and the factory environment; the machine module and its VM check; `weforge-pin` re-aimed with its rollback, route audit and check; the fragment's seam; the README, delivery document, roadmap and records. Why: so that one revision fixes the whole factory and a merge reaches Babbie by one switch with no restart. Where: the repository's root, `nix/` and `factory/`. When: on `main` as it stands at the sling, after clean close's parts 1 and 5. How: as the sixteen briefs say, in one chain, test first.

## User Stories

As a person trying WeForge, I install one profile and make a city from its template on the one subscription I have, with no forge and no integration configured.

As the Mayor, a merge to the factory's `main` reaches the city by the `pin` order at a seam I can make, and a switch that breaks the city is undone by one command.

## Technical Stories

As the definition, I hold exactly what a city needs to run, every version exact, and write nothing into a person's own harness configuration.

As `weforge-pin`, I switch the account's profile once for every registered city, only after a scratch copy of each passes and no dispatched build is in flight.

## Behavior Requirements

- R1: The flake pins Gas City 1.5.1 with #7497, `bd` 1.3.2 and Dolt 2.6.2 once, as parts of their own, and a check proves each reports its pinned version.
- R2: The flake pins Claude Code, Codex, `gh`, Radicle's tools, git, jq, tmux and Python with PyYAML, and wraps `gc` with the unit's delegation, the user scope, the metrics' opt-outs and `flock`, `pgrep` and `lsof` after the account's `PATH`, `bd` and Dolt with the opt-outs, and the harnesses with their auto-update off.
- R3: The root `Cargo.toml`'s version is the definition's one version, read by the flake; every program prints `<name> <commit> <version>` and the wrapped `gc version` adds `weforge-factory <version> <revision>` after upstream's line.
- R4: The factory ships the WeForge pack, the Superpowers integration, gascity-packs' `gascity` and `superpowers` from a flake input at `0b0d962`, and core and `bd` from Gas City's source, as directories, with every `python3` in the upstream copies bound to the definition's Python and a check that none remains.
- R5: The watchdog, the channel, the wake and the bridge read the city's `weforge.toml`, the environment variable first, every integration off and no failure reported without either; the factory ships `weforge.example.toml`.
- R6: The watchdog and the wake keep their state in one directory for each city under `$XDG_STATE_HOME/weforge/cities/`, carried once from the pack's state directory.
- R7: The WeForge pack holds the Mayor's agent, city-scoped in `.gc/agents/mayor`, its prompt taking the city's facts from Gas City and an optional city fragment, and its channel as the agent's MCP server.
- R8: The factory ships WeForge's defaults as fragments and the template in a Claude and a Codex copy from one source; a city made with `gc init --from` over its `factory` link lints, imports nothing remote, and lets the owner's `overrides.toml` win over the defaults.
- R9: A test fails on a path under a home, a host or tailnet name, `/run/secrets`, or a provider's or model's name in the template, the defaults or the pack's text outside the allowed places.
- R10: The `factory-remainder` check names each of a city's copied lines that is WeForge's and differs from the installed template's copy for its workspace provider, and never names an owner's line.
- R11: The factory is one environment with `bin/`, the packs, the template, the defaults, the example, the manifest, `release.toml` and `weforge-factory.service`, whose `ExecStart` runs the supervisor through the account's login shell with the factory's `bin` first.
- R12: A NixOS module gives a named account the factory and applies the account contract, and a VM check makes a city from each copy under it, with the unit active, the channel the Mayor's alone and the account holding what the manifest lists.
- R13: `weforge-pin` builds the target revision, checks a scratch copy of every registered city, waits for a seam with no workflow open in any rig, switches the profile once under one lock, restarts the unit only when `gc` changed, soft-reloads every city, and retires clean close's pin-specific half.
- R14: `weforge-pin --rollback` undoes a switch under the same seam; the route audit opens per city when the route changes; `--check` and `pin-level` read the installed revision against the target; capacity's route proof reads its pins from the factory through the link.
- R15: The Mayor's fragment says how a seam is made for a switch and what an open session reads after one, and the pack's text no longer moves a version pin.
- R16: The README carries the account's install steps, `docs/delivery.md` describes the factory's delivery, the roadmap its capabilities, and two records state that the pack is installed with the factory and that a city's integrations are its own.

## Example Mapping

Given a directory holding only the `factory` link, then `gc init --from <link>/template/claude` makes a city that lints with `0 remote import(s)`. Given no link, then init fails. Given `[session]` in `overrides.toml`, then it wins over the defaults; in `city.toml`, then it does not. Given an open workflow in a rig of either registered city, then the pin waits with one task. Given a failed check in one city, then nothing switches. Given a switch whose `gc` is unchanged, then the unit is not restarted. Given no `weforge.toml`, then the watchdog pings nothing and reports no failure.

## Acceptance Criteria

R1 to R16 hold under the tests and checks the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The installer, its bootstrap and its uninstall; a release, its cache and its upgrade test; the box; macOS; the renames and list moves of the structure's record; a delivery on Codex alone; the install on Babbie, the city's files and the cutover (parts 2 and 3); the removals in pentaxis93-nix-config and weforge-infra (parts 4 and 5); weforge-commons' records (part 6); any upstream change.

## Open Questions

None.
