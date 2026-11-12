---
schema: gc.build.requirements.v1
workflow:
  id: stability-sweep-1-1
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

# weforge-method requirements: the watchdog, the wake and the hubs (stability-sweep-1, part 1)

## Problem Statement

The city's first findings sweep, `stability-sweep-1`, gives each finding that makes the city's daily work unstable or its health unreadable the smallest fix that removes its cause. Three are this pack's. The watchdog gives each `gc` read 20 seconds while the loaded control plane takes 8 to 13 seconds and more in a burst, so on 12 November its `city-healthy` check went down twelve times by 14:05Z with the city working. The wake's sweep lists every scope three times, once per status, at about 1.8 seconds of CPU per `gc` call. And twice in two days a hub was left with a ref naming a missing object beside an interrupted pack, which stops that scope's publishing until a repair by hand; on 12 November one bridge push left two full packs and two cruft packs in weforge-method's hub within two seconds, so the hubs repack themselves beside the bridge's pushes. The plan is the city repository's `docs/superpowers/plans/2026-11-12-stability-sweep-1.md`, Part 1; each task's bead carries its complete brief from it, with its Global Constraints and Decisions.

## W6H

Who: the Superpowers implementer per task. What: `src/watchdog.rs`, `orders/watchdog.toml`, `src/wake.rs`, `src/bridge.rs`, their tests, `README.md` and ADR 0020. Why: so that the operator's check reports a city that cannot answer, not a slow one; the sweep costs a third of its calls; and no hub's own maintenance meets a push. Where: the pack's programs and their orders. When: after this branch merges. How: test first, with the pack's test double, as the briefs say.

## User Stories

As the operator, `city-healthy` goes down when the city does not answer, and not when its store is slow.

As the Mayor, a hub never stops publishing because its own maintenance ran beside a push, and when a hub's ref does name a missing object, the bridge's failure mail says which hub and which ref.

## Technical Stories

As the wake's sweep, I read each scope's open, in-progress and blocked work in one call.

As the bridge, I am the only process that repacks a hub, one run at a time.

## Behavior Requirements

- R1: The watchdog gives each `gc` read 45 seconds and its run 210 seconds, keeping the ping's reserve and the call floor; its order's timeout is 4 minutes, and the tests that pin the timeout and the budget say so. A read answered within the bound holds its condition; one that outruns it fails the condition, its reason naming the bound. Each run writes its condition lines, as printed, with the run's time, to its state file (`watchdog.json`, field `last_lines`), so that a down's reason is read on Babbie. The README says so.
- R2: The wake's sweep lists each scope with one `gc bd list --json -n 0 --status open,in_progress,blocked` (bd's comma form; a repeated `--status` overwrites the first) in place of one call per status, and reads the rows as before.
- R3: The bridge holds an exclusive `flock` for its run on `bridge.lock` in the directory that holds the hubs, a path no pin move changes, and a run that cannot take it exits 0 saying so; a killed run releases it. Before its first push it sets `gc.auto 0`, `maintenance.auto false` and `receive.autoGc false` in each hub, changing nothing already set. After a scope's push and fetch it runs `git gc --quiet` in that hub when the hub holds more than one pack or any loose object, then checks that every Dolt ref in the hub (`refs/dolt/data`, `refs/heads/*`) resolves to an object; one that does not fails the scope with a reason naming the hub and the ref, and the bridge repairs nothing. ADR 0020 gains an amendment saying that a hub runs no maintenance of its own and the bridge repacks it between pushes; the README's bridge paragraph says it in a sentence.

## Example Mapping

Given a `gc session list` that answers after 30 seconds, the watchdog's Mayor condition holds; after 50 seconds, it fails with a reason naming the 45-second bound. Given three scopes, the sweep makes three list calls. Given a hub with two packs after a push, the bridge runs `git gc` there once; given one pack and no loose object, it runs none. Given a hub whose `refs/dolt/data` names an object the hub lacks, the scope fails and the reason names the hub and the ref. Given a second bridge run while one holds the lock, the second exits 0 and touches no hub; given a run after a killed one, it takes the lock. Given a watchdog run, `watchdog.json` holds its condition lines afterwards.

## Acceptance Criteria

R1 to R3 hold under the tests the briefs name, each written to fail before its change, the missing-object case over a real bare git hub; the watchdog's ignored tests pass with `curl` on `PATH`; `nix flake check` passes.

## Out Of Scope

The meaning of the watchdog's conditions other than their time bounds and the record of their lines; the bridge's publishing to the forge; the city's settings (part 4); the deploy (loop-in-city part 6); the pack's formulas' deprecated contract, which follows upstream.

## Open Questions

None.
