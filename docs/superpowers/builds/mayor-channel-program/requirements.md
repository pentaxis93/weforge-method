---
schema: gc.build.requirements.v1
workflow:
  id: mayor-channel-program-1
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

# weforge-method requirements: the program (mayor-channel, part 1a)

## Problem Statement

Every escalation the WeForge pack and Gas City make goes to `human`, an inbox no session reads. The change `mayor-channel` gives the Mayor one escalation to the operator: a structured proposal that passes by lazy consensus, recorded as a bead labelled `escalation` in the city's scope and carried by a Healthchecks check, `mayor-escalation`, to the operator's phone. This part builds the program that sends it, `weforge-channel`: one library and two faces, an MCP server the Mayor's session loads from the city's `.mcp.json` with one tool, `escalate`, and a command, `gc weforge-method escalate`, for the drills. The spec is `docs/superpowers/specs/2026-11-07-mayor-channel-design.md`; the plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md`, Part 1a, carries each task's complete brief into its bead, and its spike settled the MCP protocol Claude Code speaks, the pings Healthchecks takes and the store's shapes.

## W6H

Who: a Sonnet 5.5 implementer per task. What: `src/clock.rs`, `src/channel/` (message, store, carrier, send, MCP), `src/bin/channel.rs`, `commands/escalate/`, `process::run_bounded`, the test support's stub endpoint and real city, `curl` in the flake's check inputs, and their tests. Why: so that the Mayor can reach the operator with one proposal whose framing a schema enforces, and nothing else can. Where: the pack's crate and launchers. When: first of weforge-method's three parts, after the plan's merge. How: as the five briefs say, test first, against a real bd store and a stub HTTP endpoint under `nix flake check`.

## User Stories

As the Mayor, I call `escalate` with the change's slug, its position, what I intend, the options with their trade-offs and why, and get back the bead's ID, the deadline and whether it was delivered; a repeated call after a failure makes no second proposal.

As the operator, my phone shows one line I can read whole, `[<slug>] <proposal> (by <deadline> UTC | <N> open)`, and the bead says how to answer from anywhere.

## Technical Stories

As a maintainer, the message's validation and rendering are pure and unit-tested; the send runs against a real store and a stub endpoint that records the pings; the MCP server is driven over pipes as Claude Code drives it, including its `server/discover` probe.

## Behavior Requirements

- R1: `clock::Utc` parses and writes `YYYY-MM-DDTHH:MM:SSZ` (and parses bd's fractional form), honours `WEFORGE_NOW`, and adds no crate.
- R2: `Proposal::from_tool` and `from_command` validate the message: slug, position, proposal, two or more options (the first is the proposal) and a reason unless it waits, `deadline_hours` 24 to 72 (default 72) with `deadline_reason` when not 72, the command alone taking `--deadline-minutes` with a reason; a proposal that waits has no deadline; every refusal names its field.
- R3: `input_schema()` is the tool's JSON Schema with the bounds and `additionalProperties: false`; `render` and `render_reminder` produce the text with the preview first (at most 140 characters, the deadline and the count of open proposals) and the headings, with no bead ID and no secret.
- R4: `channel::send` reads the ping file first (missing or empty fails naming the path, creating nothing), finds the open bead with the same title and proposal or creates it (type task, labels `escalation` and the slug, the epic's priority or P1, the rendering as description, the metadata `proposal` (its JSON), `sent_at`, `waits`, `deadline` and `remind_at` at two thirds), pings the carrier success then, a second later, `/fail` with the rendering, sets `pinged_at`, and returns `delivered`, or `queued` when the ping fails after the bead exists.
- R5: the carrier is one trait, `send(message)` and `clear()`, and `Healthchecks` is the only code that knows Healthchecks; it spawns `curl` with the URL on standard input and reports failures without the URL or `curl`'s messages.
- R6: `weforge-channel escalate` and `commands/escalate/run.sh` take the fields as arguments, print `bead:`, `deadline:` and `delivery:` lines, and exit 0, 1 or 2.
- R7: `weforge-channel serve` speaks newline-delimited JSON-RPC: `initialize`, `tools/list` (the `escalate` tool only when `GC_TEMPLATE` is `mayor`), `tools/call`, `ping`, `-32601` for every other request including `server/discover`, no answer to notifications; invalid arguments and refused callers are error results.
- R8: `process::run_bounded` kills a child at its deadline; the test support gains `StubEndpoint` and `RealCity`; the flake's `nativeCheckInputs` gain `curl`.

## Example Mapping

Given a city with an epic labelled `mayor-channel` at P1 and a stub endpoint, when `gc weforge-method escalate --slug mayor-channel …` runs, then one bead `Proposal: mayor-channel: …` exists at P1 with a 72-hour deadline, the stub saw `POST /ping/<secret>` then `POST /ping/<secret>/fail`, and the output ends `delivery: delivered`. Given the same call again, then no second bead and no ping. Given the stub answering 500, then `delivery: queued` and the bead without `pinged_at`. Given `tools/list` from a hand, then no tool. Given `deadline_hours: 12` from the Mayor, then an error result naming `deadline_hours` and no bead.

## Acceptance Criteria

R1 to R8 hold; the five tasks' tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the assembled tree at the preflight, with the store-backed tests run there.

## Out Of Scope

The watchdog (part 1b); the bridge, the prompts, the fragment and the documents (part 1c); the city's `.mcp.json` and overrides (part 4); Healthchecks' checks and secrets (weforge-infra).

## Open Questions

None.
