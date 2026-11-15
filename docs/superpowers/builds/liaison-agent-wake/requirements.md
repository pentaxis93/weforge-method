---
schema: gc.build.requirements.v1
workflow:
  id: liaison-agent-1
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

# weforge-method requirements: the wake (liaison-agent, part 1)

## Problem Statement

The change `liaison-agent` gives every WeForge city a standing session, the liaison, beside the Mayor, and every crossing between them is a notified mail. A notified mail that arrives while its recipient is in a turn is queued by Gas City and typed into the pane once it is quiet, by a poller that is started only when a notice is queued; on 2026-11-12 a wake's mail that arrived during a Mayor's turn reached the Mayor an hour and fifty minutes later, and the cause is not in Gas City's source. This part has the wake's sweep open the owed turn: for each mail a running standing session, the Mayor or the liaison, has left unread past a grace of two minutes, the sweep nudges that session once, so that a turn opens within ten minutes of the session falling idle. The spec is `docs/superpowers/specs/2026-11-15-liaison-agent-design.md`, "The wake"; the plan is `docs/superpowers/plans/2026-11-15-liaison-agent.md`, Part 1, whose task's brief, with the plan's Global Constraints and Decisions ("A standing session", "The owed turn"), is carried whole into its bead.

## W6H

Who: the city's Superpowers implementer. What: `src/wake.rs`'s sweep, `tests/wake.rs`, the sweep order's comment, the README's paragraph on the wake and the roadmap's line. Why: so that the Mayor's and the liaison's crossings by mail never wait on a turn someone else opens. Where: the WeForge pack's wake. When: after the plan's merge, first of the change's parts. How: as Task 1.1's brief says.

## User Stories

As the operator, a word I give the liaison while the Mayor is in a turn reaches the Mayor's next turn within ten minutes of that turn ending.

## Technical Stories

As a standing session, a mail left unread past the grace is nudged for once, and never again.

## Behavior Requirements

- R1: A notified mail to a standing session that is still unread past the grace while the session runs is nudged for once by the wake's sweep, so that a turn opens within ten minutes of the session falling idle, whether the mail arrived while it was idle or during one of its turns.
- R2: A mail already read, a mail already nudged for and a session that is not running are never nudged, and the README says what the sweep does.

## Example Mapping

Given the Mayor running and an unread mail to it created three minutes before the run, then the sweep runs `gc --city <city> session nudge mayor ...` once and prints `nudged: mayor: unread mail`; on the next run with the mail still unread, no nudge. Given the mail read, then no nudge and the state forgets it. Given the liaison's session absent from the session list, then no nudge for it. Given a mail one minute old, then no nudge.

## Acceptance Criteria

R1 and R2 hold under the tests the brief names, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The liaison's agent, the channel and the watchdog (part 2); the city's files (part 6); any change to Gas City's nudge queue or poller; any upstream contribution.

## Open Questions

None.
