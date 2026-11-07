---
schema: gc.build.requirements.v1
workflow:
  id: mayor-channel-senders-1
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

# weforge-method requirements: the senders and the record (mayor-channel, part 1c)

## Problem Statement

The pack's five senders mail `human`: the merge step's refusal, both publish pointers' failures, the bridge's refusal and the Mayor's briefing; and the bridge fails a scope silently on an error that is not a refusal, writing no order outcome. The change `mayor-channel` turns every sender to the Mayor with `--notify`, makes the bridge write gc's order outcome and mail the Mayor once on an error three runs long, rewrites the Mayor's fragment for the channel (the position header, the `escalate` tool and its three doors, lazy consensus, mail that is rare and visible), and records the decision as the pack's ADR 0021. The spec is `docs/superpowers/specs/2026-11-07-mayor-channel-design.md`; the plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md`, Part 1c, carries the three tasks' briefs, and its spike settled how gc 1.5.1 reads an order's outcome.

## W6H

Who: a Sonnet 5.5 implementer per task. What: `src/bridge.rs` and the test double's bridge mode; three workflow prompts; the Mayor's fragment; `README.md`, `docs/delivery.md`, `docs/roadmap.md`; ADR 0021 and ADR 0020 revised in place; their tests. Why: so that nothing in the pack writes to `human`, and the bridge's failures are recorded and heard. Where: the pack's crate, assets, fragment and documents. When: after part 1b's merge. How: as the three briefs say.

## User Stories

As the Mayor, I am mailed, never `human`, when a merge is refused, a publish fails, or the bridge refuses or keeps failing a scope; and my fragment tells me how to brief, escalate and run lazy consensus.

As the operator, `gc mail inbox human` receives nothing new from the pack.

## Technical Stories

As a maintainer, the bridge's outcome follows core's contract exactly, its fingerprint ignores timestamps, process IDs and temporary paths, and the tests pin the third-run mail, the prompts' recipient and the fragment's duties.

## Behavior Requirements

- R1: the bridge writes `GC_ORDER_OUTCOME_FILE` in core's form when a scope failed (`partial` when another succeeded, `skipped` when none did, each failed scope with its fingerprint's text), last, and exits 0 once it has run every scope and 1 only when it cannot run.
- R2: the bridge keeps each failing scope's fingerprint in its record (`weforge/bridge.json`, an optional `error` beside the optional publication), mails the Mayor once with `--notify` and the key `weforge-bridge:<scope>:error:<fingerprint>` on the third consecutive run with the same fingerprint, and clears it on a success; its refusal mail goes to the Mayor with `--notify` and its key unchanged.
- R3: `publish/merge.md` and both `publish.md` pointers mail the Mayor with `--notify`, their markers and keys unchanged; no prompt says `mail send human`.
- R4: the fragment says the briefing is given on attach and on start with a position header and open proposals first, the `escalate` tool for the three doors only as a proposal under lazy consensus, the lifecycle's acts (acknowledge, move the deadline, `closed_by=mayor`, `Passed by lazy consensus at <time>`), mail rare and visible and never to `human`, and the two former waits as a briefing line or a proposal; its sling and convoy commands stand unchanged.
- R5: ADR 0021, *The Mayor's interface is an MCP server in the pack, and Healthchecks is its first carrier*, is written; ADR 0020 says the Mayor and the third-run mail; the README, the delivery procedure and the roadmap describe seven programs, the channel, the watchdog, the city's `.mcp.json` and overrides, and the bridge's outcome.

## Example Mapping

Given a forge error on scope `weforge` three runs running, then one mail to `mayor` with `--notify` on the third and a `partial` declaration naming `weforge` on each, status 0. Given two errors differing only by a timestamp, then one fingerprint. Given the fragment, then it contains `position header` and `lazy consensus` and no `mail send human`.

## Acceptance Criteria

R1 to R5 hold; the three tasks' tests pass; no file of the pack's programs, prompts, fragment or current documents mails `human`; `nix flake check` passes at the preflight.

## Out Of Scope

The channel and the watchdog (parts 1a, 1b); the hand's prompt, whose text stays; the city's pin, `.mcp.json` and overrides (part 4); weforge-commons' record (part 5).

## Open Questions

None.
