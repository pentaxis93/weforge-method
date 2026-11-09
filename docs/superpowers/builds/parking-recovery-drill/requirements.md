---
schema: gc.build.requirements.v1
workflow:
  id: parking-recovery-drill-1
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

# weforge-method requirements: rust-shop's deferred review findings (parking-recovery, the drill's part)

## Problem Statement

The reviews of rust-shop, the change that rewrote WeForge's programs in Rust, deferred findings in weforge-method: the forge skips a Radicle timeline entry that is not a string where the Python it replaced raised, so a malformed `rad` output fails open; the forge's JSON printer writes DEL raw where Python's `ensure_ascii` escaped it; the bridge buffers a child's output and prints it only when the child exits, so an order's timeout loses it; a bridge comment explains itself by the retired Python; the installed package runs the whole test suite, store tests included, on every Babbie rebuild; the package names no `meta.mainProgram`; and four documents carry small faults (the skills' Install sentence, unwrapped `SKILL.md` lines, a repeated `gc import install` in delivery's step 3, a README sentence dated by a deploy). This part fixes them in three chained tasks, and is the drill of the change `parking-recovery`: the first part slung after that change's pin, with Babbie's builds cut from the compute box at its start so that its first task parks outside the code, is resumed in place by the Mayor and merges with no other hand, measured per task. The integration's drill planned the same work and stopped on a Gas City fault before its second task closed; its commits are not applied, so this part does the work from the start. The plan, `docs/superpowers/plans/2026-11-09-parking-recovery.md`, Part 7, "The drill's part", carries each task's complete brief into its bead.

## W6H

Who: `superpowers.implementer` per task, under Superpowers' TDD lane and per-task review. What: `src/forge.rs`, `src/bin/forge.rs`, `src/bridge.rs`, `src/process.rs`, `flake.nix`, four documents and the skills' `SKILL.md` wrapping, and their tests. Why: so that the forge fails closed on malformed input, the bridge's output survives a timeout, Babbie's rebuild does not run the suite, and the documents hold no stale or awkward sentence. Where: the pack's crate, its flake and documents. When: after the change's part 6, on the city's pin of that day. How: as the three briefs say.

## User Stories

As the operator, when an order's timeout cuts the bridge short, its journal still shows what the sync had printed.

As a maintainer, a malformed timeline from `rad` is an error I see, not a revision silently skipped.

## Technical Stories

As Babbie, a rebuild of the package does not run the store tests; `nix flake check` still runs every test.

## Behavior Requirements

- R1: A Radicle timeline entry that is not a string fails the forge's patch read with an error naming the timeline and the entry's position; a string entry naming no revision is skipped as before.
- R2: The forge's JSON printer writes DEL (U+007F) as `\u007f` and other ASCII unchanged.
- R3: The bridge passes a child's standard output and error through as they arrive while still collecting them, so a run cut short has printed what the child printed; the null-`hq` comment says what the code does.
- R4: The flake's package builds without running its tests, `checks.programs` runs them as today, and the package names `meta.mainProgram = "weforge-forge"`; a test pins these.
- R5: `README.md`, `skills/README.md`, `docs/delivery.md` and the skills' `SKILL.md` files carry the four document fixes the brief names, changing no other meaning.

## Example Mapping

Given a patch whose timeline holds the number 3, when the forge reads its state, then it fails naming the timeline's entry 0. Given a string holding DEL, then the forge prints `\u007f`. Given a sync that prints `started` and then hangs past the bridge's timeout, then `started` is in the bridge's output.

## Acceptance Criteria

R1 to R5 hold; the three tasks' tests, clippy and fmt pass; `nix flake check` passes at the preflight.

## Out Of Scope

Delivering the programs to Babbie (the delivery procedure, after the merge); the other repositories' deferred findings; any change to the formulas, prompts, the parking rules or the integration pack.

## Open Questions

None.
