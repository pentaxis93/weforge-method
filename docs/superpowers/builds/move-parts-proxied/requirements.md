---
schema: gc.build.requirements.v1
workflow:
  id: move-parts-proxied-1
  formula: build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: mayor
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: move-parts reads proxied stores

## Problem Statement

`gc weforge-method move-parts` moves a repository's open parts from the city's Beads scope into a rig's. It lists the source store with `bd list --all ... --readonly`. Since the city's topology move of 2026-11-03, every scope on Babbie is a proxied store, and bd refuses strict read-only access to one by design:

```
move-parts: /var/home/pentaxis93/cities/weforge/.beads: bd list --all: {
  "code": "proxy.readonly.unsupported",
  "error": "strict readonly is unavailable for dolt proxied-server backend; refusing to open a store that cannot guarantee mutation-free access",
  "mutates": false,
  "reason": "design",
  "schema_version": 1
}
```

So the command cannot run at all, dry or real, and gascity-pilot cannot move weforge-commons' open parts into its rig (the pilot plan's Task 17). The read-only listing exists so that a dry run writes nothing on an embedded store, and it must keep doing that there.

## W6H

Who: the Mayor and the operator, moving parts into rigs. What: the store listing in `weforge-move-parts`. Why: proxied stores refuse `--readonly`. Where: `src/move_parts.rs`, `tests/move_parts.rs`, `commands/move-parts/help.md`. When: every run of the command. How: list read-only where the store allows it, and plainly where bd refuses read-only access for a proxied store.

## User Stories

As the Mayor, I run `gc weforge-method move-parts --dry-run` and then the move against the city's proxied stores, and both complete as they do against embedded stores.

## Technical Stories

As a maintainer, a test proves the behavior against a store that refuses `--readonly` as the proxied backend does, without needing a proxied server in the test.

## Behavior Requirements

- R1: When `bd list ... --readonly` fails with the JSON error code `proxy.readonly.unsupported`, the command lists the store again without `--readonly` and proceeds; a dry run and a move both complete.
- R2: Any other failure of the listing, including any other error code, still stops the command with bd's message, as now. A store that accepts `--readonly` is listed read-only, as now, so a dry run on an embedded store still writes nothing.
- R3: The command's help says that a proxied store, which refuses strict read-only access, is listed without it.

## Example Mapping

With a `bd` on `PATH` that refuses `--readonly` with `proxy.readonly.unsupported` and otherwise runs the real bd, the existing move scenario moves the part and its tasks, and `--dry-run` prints `Would move ...` and writes nothing. With a `bd` that refuses `--readonly` with any other code, the command exits nonzero naming that error.

## Acceptance Criteria

R1 to R3 hold, the existing move-parts tests still pass, and `nix flake check` passes.

## Out Of Scope

Any other command or program of the pack, the bridge, and any change to bd itself.

## Open Questions

None.
