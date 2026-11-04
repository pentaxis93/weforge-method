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
2. In weforge-infra, bump the nix-config input and deploy Babbie with
   `bin/deploy`. Run it detached on the remote, since the deploy restarts
   Babbie.
3. In the weforge city, edit the `version = "sha:<commit>"` of
   `[imports.weforge-method]` in `pack.toml` to the merged commit, and install
   it:

       gc import install

   The city's pin moves only once the installed build is compatible with it, so
   take step 3 after step 2 when the commit changes a program's contract.

## Verification

On Babbie, confirm that the programs are installed:

    command -v weforge-forge weforge-bridge weforge-merged-check weforge-move-parts

Every name prints a path. Then confirm the city runs the new pack: `packs.lock`
names the merged commit, and the next bridge run appears in the journal without
an error. If a step fails, inspect what the earlier steps changed on the target
before running anything again.
