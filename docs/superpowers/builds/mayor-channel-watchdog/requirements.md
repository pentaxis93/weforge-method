---
schema: gc.build.requirements.v1
workflow:
  id: mayor-channel-watchdog-1
  formula: build-from-convoy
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

# weforge-method requirements: the watchdog (mayor-channel, part 1b)

## Problem Statement

When the compute host's disk filled on 2026-11-05 nobody was told, and nothing reaches the operator when the Mayor itself cannot act. The change `mayor-channel` adds a watchdog: the pack order `watchdog`, the program `weforge-watchdog`, every five minutes at city scope, which pings the Healthchecks check `city-healthy` while the Mayor's session runs and answers, the city's store answers, every escalation bead is attended and the bridge has run lately, and fails it otherwise; a dead Babbie, supervisor or watchdog alerts by silence. It is also where lazy consensus's clock runs: it reports the operator's comments and closes to the Mayor, delivers a proposal whose ping failed, sends the reminder, mails the pass, and keeps `mayor-escalation` up between proposals. The spec is `docs/superpowers/specs/2026-11-07-mayor-channel-design.md`, "The watchdog" and "The lifecycle"; the plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md`, Part 1b, carries both tasks' briefs.

## W6H

Who: a Sonnet 5.5 implementer per task. What: `src/watchdog.rs`, `src/bin/watchdog.rs`, `orders/watchdog.toml`, `Healthchecks::down`, their tests. Why: so that the operator hears of a city that cannot act, and a proposal's window runs without a person. Where: the pack's crate and orders. When: after part 1a's merge, whose library it uses. How: as the three briefs say, against the test double for `gc`, a real store and stub endpoints.

## User Stories

As the operator, when the Mayor's session stops, my phone shows `city-healthy` down naming why within a run, and up again when it is back.

As the Mayor, I am mailed with `--notify` when the operator comments on or closes a proposal, and when a proposal passes; the reminder reaches the operator without me.

## Technical Stories

As a maintainer, each condition and each once-only act is tested with the clock fixed by `WEFORGE_NOW`; every once-only act is marked on the bead, so a lost state directory reports nothing twice.

## Behavior Requirements

- R1: `orders/watchdog.toml` is exactly `scope = "city"`, `no_work_gate = true`, `trigger = "cooldown"`, `interval = "5m"`, `timeout = "2m"`, `exec = 'weforge-watchdog'`, and `tests/order.rs` pins it.
- R2: condition 1 holds unless two runs in a row found the Mayor's session not `active`, and when no mail to the Mayor but its own is unread past 60 minutes and no passed proposal is open past 60 minutes; condition 2 when the store answers within 60 seconds; condition 4 when the bridge, if enabled, last ran within 30 minutes.
- R3: a run keeps within 100 seconds; all holding pings `city-healthy` success; otherwise `/fail` with the first failed condition's line and then the others; a condition that cannot be evaluated has failed; the watchdog exits 0 when it pinged and 1 when it could not.
- R4: condition 3 reports each operator's comment (author neither `mayor` nor `order:*`) and close (without `closed_by=mayor`) newer than `reported_through` to the Mayor once, with `--notify` and no bead ID, and marks it.
- R5: condition 3 delivers an open bead without `pinged_at`, reminds once at `remind_at`, mails the pass once at the deadline, holds both while an operator's comment is newer than the acknowledgement, reminds a waiting proposal every 72 hours and never passes it, and marks each act on the bead.
- R6: while no escalation bead is open, the watchdog clears the carrier (`mayor-escalation` success) every run, and never while one is open.

## Example Mapping

Given the Mayor `asleep`, then one `/fail` to `city-healthy` whose first line names the state. Given a comment `+1` by `pentaxis93` on an open proposal, then one mail to the Mayor quoting it and none on the next run. Given a 60-minute proposal and runs every five minutes, then the reminder between 40 and 45 minutes and the pass between 60 and 65. Given no proposal open, then one success ping to `mayor-escalation` per run.

## Acceptance Criteria

R1 to R6 hold; the three tasks' tests, clippy and fmt pass; `nix flake check` passes at the preflight.

## Out Of Scope

The channel's library (part 1a, used as it is); the bridge (part 1c); the city's override and the checks' declarations (parts 4 and 3).

## Open Questions

None.
