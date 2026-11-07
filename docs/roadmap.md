# WeForge Method direction

WeForge Method gives WeForge projects established development methodologies,
as the WeForge pack in a Gas City city, with the Radicle forge and each
project's delivery target. Superpowers is the first. It carries work from an idea to an
open patch, and the WeForge package carries the patch through review, merge and
delivery.

## Open direction

- **Decision framing:** a WeForge skill for presenting a decision: the decision,
  each option with its trade-offs, and the recommended option with its reason.
- **First release:** `v0.1.0`, versioned as [ADR 0002](adr/0002-release-with-semantic-versioning.md)
  describes, with its public API declared: the pack's import name, commands,
  programs' contracts and skills' names.
- **Adoption of the Superpowers integration:** supplying the integration's
  answers and capability catalog to the city's sessions through the pack, which
  nothing loads since the loader was retired.
- **The workspace configuration:** deciding whether and how the pack reads
  `~/.config/weforge/workspace.toml`, which has no reader here.
- **Further methodologies:** new integrations join when a WeForge project calls
  for one.

## Current capabilities

- The WeForge pack, which a city imports as `weforge-method` and pins in
  `packs.lock`: a `publish` formula, a `bridge` order, a `move-parts` command,
  a merge gate and the `formulas-win` doctor check, which carry work through
  the forge and the planning store and check that the pack's formulas win in
  every rig.
- The pack's programs in Rust: `weforge-forge`, `weforge-bridge`,
  `weforge-merged-check`, `weforge-move-parts` and `weforge-hand`, installed by
  the flake's package `weforge-method` and tested by `nix flake check`. The pack
  calls them by name on `PATH`.
- The hand, the pack's session for a person: the agent `weforge-method.hand` at
  the city and `<rig>/weforge-method.hand` in every rig, interactive, claiming
  nothing and never draining, and the command `gc weforge-method hand`, which
  makes a change's worktree and starts or attaches to the hand in it.
- The pack's skills, found under the import name: `weforge-method.ship`,
  `weforge-method.reshape`, `weforge-method.radicle` and
  `weforge-method.documentation`.
- The Superpowers integration, kept as material: files that answer the
  questions Superpowers leaves open, so that Superpowers runs as published from
  brainstorming to an open patch in WeForge projects, and a capability catalog
  binding Superpowers' cheap, standard and most capable models to harnesses and
  models.
- Documentation conventions: the documentation skill says where each document
  goes, how a project keeps it current and when `docs/` grows into a tree sorted
  by the reader's need.
- Issues and beads: where a planning store is provided, the work that answers
  an issue is a bead naming the issue as its external reference, one comment
  on the issue says it is taken up, and the merge resolves it, as the
  `weforge-method.radicle` skill describes. A change's slug, as weforge-commons'
  `CONTRIBUTING.md` defines it, names its branch, worktree, spec, plan and
  issues.
- Delivery by the flake: a merge to `main` reaches Babbie through
  pentaxis93-nix-config's `weforge-method` input and reaches a city through the
  pin in `packs.lock`, as the delivery procedure describes.
- Architecture decisions that explain how the pack is built.

The [integration guide](../methodologies/superpowers/README.md) explains how work
runs. The [delivery procedure](delivery.md) describes delivery to Babbie and the
city and its verification.
