---
schema: gc.build.requirements.v1
workflow:
  id: loop-in-city-wake-1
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

# weforge-method requirements: the wake (loop-in-city, part 1)

## Problem Statement

The Mayor learns too late that work has stopped. On the night of 9 to 10 November 2026 three failures that were not parks reached it only at its own 30-minute check-in, 30, 20 and 26 minutes late; one of them was a step that failed with no loop around it while its item root stayed open, so no root's close would have told anyone. A park mails the Mayor; a failure mails no one, and neither does a merge. A hand the Mayor has charged can die or go quiet with no signal, and a machine's failing health check reaches a phone and never the Mayor. The change `loop-in-city` gives the Mayor a wake for every way work stops; this part builds it in the WeForge pack. The spec is `docs/superpowers/specs/2026-11-10-loop-in-city-design.md`; the plan, `docs/superpowers/plans/2026-11-11-loop-in-city.md`, Part 1, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: a new pack program `weforge-wake` with three subcommands and three city-scoped orders; a new read in the channel's carrier; one sentence in the hand's prompt; three passages in the Mayor's fragment; ADR 0024; the README, the roadmap and `docs/delivery.md`; their tests. Why: so that every way work stops reaches the Mayor within minutes as one mail, and its check-in and watchers can retire. Where: the pack's root. When: on the city's pin `93816b5`, before the program's delivery to Babbie. How: as the five briefs say, in one chain, test first.

## User Stories

As the Mayor, a build that merges or fails, a crashed session, a charged hand that has not started, is quiet or is gone, a blocked step no lane mailed, and a check that goes down each reach me as one mail naming the slug, the rig and the case.

As the Mayor, the fragment tells me how to answer each wake, how to record a charge, and how a new route is audited and proven.

## Technical Stories

As `weforge-wake`, I read Gas City's events after the sequence number I last handled, in both payload forms, start at the log's head on my first run, and keep my own state under `GC_PACK_STATE_DIR`.

## Behavior Requirements

- R1: `weforge-wake crashed` mails the Mayor once for each `session.crashed` after the last it handled, naming the session, and its first run starts at the log's head and mails nothing.
- R2: `weforge-wake closed` mails once for a build that merges and once for a build that fails, a failure being a failed close of a bead in a workflow that is not one attempt of a loop, folded under its build while the first mail is unread.
- R3: `weforge-wake sweep` mails once per episode for a charged hand that has not started, is quiet or is gone, for a blocked step no lane mailed, and for a Healthchecks check that goes down.
- R4: the three orders run the program, city-scoped, with no work gate.
- R5: the hand's prompt carries the sentence on notes; the Mayor's fragment carries the wake's responses, the charge's record and the route audit's rule.
- R6: ADR 0024 records the decision; the README, the roadmap and the delivery procedure describe nine programs and the wake.

## Example Mapping

Given no state and a log full of old failures, then `weforge-wake closed` records the head and mails nothing. Given the night's third run, a worktree step closed `fail` with no `gc.attempt`, then one mail `loop-in-city: a build failed in weforge-method`. Given a second failure under the same build while the first mail is unread, then no mail; once read, a new mail. Given the drill's clean build, then one mail, `a build merged`, and no other. Given a charge with no session for longer than 15 minutes, then one mail `a hand has not started`. Given the key file, then the key reaches `curl` on standard input and no argument.

## Acceptance Criteria

R1 to R6 hold; each task's tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the assembled tree at the preflight.

## Out Of Scope

Gas City's stall timeouts; delivering the program to Babbie (parts 2 and 3); the city's pin and the order's settings (part 4); `derive`, publish's evidence and the fragment's re-pour (part 5); any upstream change or contribution.

## Open Questions

None.
