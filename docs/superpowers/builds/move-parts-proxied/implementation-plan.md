---
schema: gc.build.plan.v1
workflow:
  id: move-parts-proxied-1
  formula: build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: mayor
  stage: plan
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:a31b6f0d61047f047205fdc2c80934a23680012176e082d5fc9a35cdc2bfd059
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-method implementation plan: move-parts reads proxied stores

## Summary

One task: `Store::all` in `src/move_parts.rs` falls back to a plain listing when bd refuses read-only access for a proxied store, tested through a `bd` shim, and the help says so.

## Current System

`src/move_parts.rs`: `Store::bd` runs `bd <args> --json` with the store's `BEADS_DIR` and returns an error carrying bd's stderr, or its stdout when stderr is empty, for any nonzero exit. `Store::all` calls it with `list --all --limit 0 --include-infra --include-ephemeral --include-gates --include-templates --readonly`. bd 1.3.2 on a proxied store exits nonzero and prints the JSON object above, whose `code` is `proxy.readonly.unsupported`.

`tests/move_parts.rs` runs each scenario through `commands/move-parts/run.sh` against embedded bd 1.3.2 stores made in a temporary directory, with `store_environment` building each child's environment. `commands/move-parts/help.md` is the command's help.

## Proposed Implementation

1. In `Store::all`, keep the read-only listing first. When it fails and bd's output parses as a JSON object whose `code` is `proxy.readonly.unsupported`, run the same listing without `--readonly`. Do not match on the message text. Every other failure returns the error unchanged (R1, R2). Keep the change inside `Store`; `move_parts` and the dry-run path stay as they are.
2. In `tests/move_parts.rs`, add a helper that writes an executable `bd` shim into the fixture's temporary directory and runs the command with that directory first on `PATH`. The shim prints the proxied refusal object above and exits 1 when its arguments include `--readonly`, and otherwise execs the real bd found before the shim was added. Add scenarios: the existing move scenario's graph moves through the shim (R1); `--dry-run` through the shim writes nothing (R1, R2); a shim refusing `--readonly` with another code, such as `readonly.other`, makes the command exit nonzero with that code in its output (R2).
3. In `commands/move-parts/help.md`, add one sentence beside the store requirement: a proxied store, which refuses strict read-only access, is listed without it, and the move still checks every relationship before it writes (R3).

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |

## Non-Goals

No change to the bridge, the forge program, any formula or prompt, or bd.

## Verification

`cargo test --test move_parts` passes with the new scenarios, and `nix flake check` passes. After the merge, the Mayor builds the program from the merged commit and runs the dry run against `~/cities/weforge/.beads`; Babbie's deployed build takes the fix with the next nix-config input bump.
