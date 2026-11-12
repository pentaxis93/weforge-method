---
schema: gc.build.requirements.v1
workflow:
  id: city-capacity-1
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

# weforge-method requirements: the program (city-capacity, part 1)

## Problem Statement

The change `city-capacity` lets the Mayor run the weforge city to its subscriptions' burn, with no count of slots, and shows the work and the burn on a card. Nothing in the city records Claude's gauge, nothing prints the work as a pipeline, and a role's model is a patch to `city.toml`. This part builds, in the pack's crate, the program `weforge-capacity`: `meter`, which an hourly order runs to record every provider's gauges; `card`, which prints the card from the stores, the readings and the routes; `route`, which moves a group of roles within its range to a proven model and runs a proof; and `models`, which a check runs to warn of a newer model; with the two records. The spec is `docs/superpowers/specs/2026-11-12-city-capacity-design.md`, as revised from the plan's spike; the plan, `docs/superpowers/plans/2026-11-12-city-capacity.md`, Part 1, carries each task's complete brief into its bead, with the plan's Global Constraints and Decisions.

## W6H

Who: the city's Superpowers implementer per task. What: `src/capacity.rs` and `src/capacity/`, `src/workflow.rs`, `src/bin/capacity.rs`, `orders/capacity-meter.toml`, `commands/capacity/` and `commands/route/`, `doctor/models-current/`, two records, the README, `docs/delivery.md` and the roadmap, with their tests. Why: so that the Mayor steers by recorded gauges and the stores, and moves work between providers only onto a proven route. Where: the pack's crate, orders, commands, checks and documents. When: before the city's part, which writes the table the program reads. How: as the eight briefs say, in one chain, against the test double.

## User Stories

As the Mayor, I read at every briefing the work in flight by stage and each meter's burn against its window, and I move a group of roles to another provider's model in one command when a meter runs ahead.

As the operator, I read from the card whether the city has room, what is queued for me and for the city, and how far each line has come.

## Technical Stories

As the meter's order, every hour I record each provider's gauges, and the kind of any failure, with no token or figure in any text.

As the route tool, I write the routes file the city includes before any command loads the configuration, and I refuse a model outside its group's range or not proven on the current pins.

## Behavior Requirements

- R1: `weforge-capacity` reads `capacity.toml` at the city's root as the plan's Decisions give it, refusing a table it cannot use, and keeps its readings as JSON lines in the directory the table names, appended under a lock and pruned past eight weeks.
- R2: `weforge-capacity meter` records a line per meter through the readers `claude-oauth-usage` and `codex-session-files`, or a line naming the kind of failure, with Claude's token given to `curl` on standard input alone and in no output, error or readings line; the `capacity-meter` order runs it hourly, city-scoped, with no work gate.
- R3: Each meter's burn is worked from the readings: the projection blending the window's rate and the last day's, the words chosen by the table's bands, `early` before a tenth of the window, a gated meter's spare, a shorter window's `over`, an old reading shown as of its time and a missing one as missing.
- R4: The lines, their stages, parts, progress bars, deploy tasks, `parked`, `held:` and `idle`, the queues and the limits are read from every scope by the spec's rules, the wake's resolution of a build's change shared with the wake unchanged.
- R5: `weforge-capacity route` shows, sets, proves and ends proofs as the Decisions say, writing the routes file whole by rename from its state before any `gc` call, reloading with `gc reload --soft`, recording each swap on the capacity bead, and refusing a model outside its range, unproven, or barred by Codex's command override; `gc weforge-method route` runs it.
- R6: `weforge-capacity card` prints the card from Queues down and, with `--json`, the same facts, naming no store ID; `gc weforge-method capacity` runs it.
- R7: `weforge-capacity models` and the `models-current` check warn when a provider offers a newer model of a family than the table names, when the resolved configuration names a model the table lacks, and when Codex's model list is more than fourteen days old.
- R8: Two records in the series state that a city's capacity is its subscriptions' burn and that a route's proof belongs to a pair and is kept standing, amending ADR 0024; the README, `docs/delivery.md` and the roadmap describe the program.

## Example Mapping

Given a Claude response with `weekly_all` 86 and a Fable row 90, then the readings hold `claude` and `claude:Fable` lines, and the token is in no argument. Given a window five days gone at 70% with 60% a day before, then the projection is 94 and the word `on pace`. Given an epic whose plan phase bead is closed and whose build bead is open, then its stage is queued, "planned, waits to build". Given `route set implement claude-sonnet-5-5` before any proof, then it refuses and names the `route prove` that would prove it. Given an absent routes file, then `route show` writes it with every role before it calls `gc`.

## Acceptance Criteria

R1 to R8 hold under the tests the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The city's table and its `city.toml` (part 4); the fragment and the hand's prompt (part 5); weforge-commons' record (part 6); a controller that acts on the burn; the cockpit's interface; any upstream change.

## Open Questions

None.
