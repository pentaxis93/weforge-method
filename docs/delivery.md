# Delivering WeForge Method

WeForge Method is delivered in two places: Babbie's system, which holds the
pack's four Rust programs, and the weforge city, which holds the pack. A merge
to `main` is delivered when pentaxis93-nix-config's `weforge-method` input names
it, Babbie has been rebuilt from it, and the city's pin in `packs.lock` has
moved to a commit compatible with the installed build.

The programs are `weforge-forge`, `weforge-bridge`, `weforge-merged-check` and
`weforge-move-parts`, built from this repository's flake package
`weforge-method`. The pack's order, command and gate call them by name on
`PATH`, so a pack commit and an installed build must agree on the programs'
contracts. Babbie also writes the environment's
`~/.config/weforge/workspace.toml`
([ADR 0012](adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md));
delivery does not place it, and this repository does not read it
([ADR 0019](adr/0019-the-weforge-pack-is-the-method-in-the-city.md)).

## Procedure

Delivery follows the merge, as ship's final step. Run each command from the
checkout it names.

1. In pentaxis93-nix-config, edit the `rev` of the `weforge-method` input to
   the merged commit and update the lock:

       nix flake lock --update-input weforge-method

   Commit and deliver that change as the repository's own procedure directs.
2. In weforge-infra, edit the `rev` of the `pentaxis93-nix-config` input to
   the commit from step 1 and update the pin:

       bin/nix flake lock --update-input pentaxis93-nix-config

   Check the result with `tests/run --check guest-babbie`. Then deploy the
   target `.#metal-1`, of which Babbie is a guest. A deploy that restarts Babbie
   runs from Oreb or Mani, not from inside the guest, because deploy-guard
   refuses it there:

       bin/deploy --skip-checks .#metal-1

   Run it detached on that machine. weforge-infra's `docs/operations.md`
   describes the procedure.
3. In the weforge city's repository, edit the `version = "sha:<commit>"` of
   `[imports.weforge-method]` in `pack.toml` to the merged commit, run
   `gc import install` to update `packs.lock`, and commit both files and merge
   them as a patch. Then pull the merge into `~/cities/weforge` and install it
   there:

       gc import install

   The city's pin moves only once the installed build is compatible with it, so
   take step 3 after step 2 when the commit changes a program's contract.

## Verification

On Babbie, confirm that the programs are installed:

    command -v weforge-forge weforge-bridge weforge-merged-check weforge-move-parts

Every name prints a path. Then confirm the city runs the new pack: `packs.lock`
names the merged commit. Read the next bridge run with
`journalctl --user -u gascity` and look for the `order exec bridge` lines: each
scope's `DOLT_PUSH` or forge push succeeds. A scope whose Radicle ref has
diverged is refused with `target-moved` by design; that refusal is not a
failed delivery. If a step fails, inspect what the earlier steps changed on the
target before running anything again.
