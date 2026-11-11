# WeForge Method direction

WeForge Method gives WeForge projects established development methodologies,
as the WeForge pack in a Gas City city, with the Radicle forge and each
project's delivery target. A city imports its methodology beside the pack, and
Superpowers is the methodology the city imports. It carries work from an idea to
an implemented and reviewed change, and the WeForge pack carries the change
through merge and delivery.

## Open direction

- **Decision framing:** a WeForge skill for presenting a decision: the decision,
  each option with its trade-offs, and the recommended option with its reason.
- **First release:** `v0.1.0`, versioned as [ADR 0002](adr/0002-release-with-semantic-versioning.md)
  describes, with its public API declared: the pack's import name, commands,
  programs' contracts and skills' names.
- **The workspace configuration:** deciding whether and how the pack reads
  `~/.config/weforge/workspace.toml`, which has no reader here.
- **The remote work app:** the operator's phone and watch app, through which they
  see the city's state at a glance and act. It replaces the channel's carrier,
  currently a Healthchecks check, and leaves the tool, the message, the
  escalation bead and the documents as they are
  ([ADR 0021](adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md)).
- **Further methodologies:** a methodology joins as a pack beside the WeForge
  pack when a WeForge project calls for one, and changes nothing in the WeForge
  pack.

## Current capabilities

- The WeForge pack, which imports nothing and which a city imports as
  `weforge-method` and pins in `packs.lock`: a `publish` formula, a `bridge` order, a `move-parts` command,
  a merge gate and the `formulas-win` doctor check, which carry work through
  the forge and the planning store and check that the pack's formulas win in
  every rig.
- The pack's programs in Rust: `weforge-forge`, `weforge-bridge`,
  `weforge-merged-check`, `weforge-move-parts`, `weforge-hand`, `weforge-stop`,
  `weforge-channel`, `weforge-watchdog` and `weforge-wake`, installed by the
  flake's package `weforge-method` and tested by `nix flake check`. The pack
  calls them by name on `PATH`.
- The Mayor's channel: the MCP server `weforge-channel serve` and its tool
  `escalate`, which send the operator one proposal under lazy consensus and
  record it as a bead labelled `escalation`, and the command `gc weforge-method
  escalate` for the lifecycle's drill. Healthchecks is the carrier. The Mayor's
  fragment gives the Mayor its instructions, and every sender of the pack mails
  the Mayor.
- The watchdog: the `watchdog` order, which reaches the operator by the same
  carrier when the Mayor cannot act, and runs the lifecycle's clock.
- The wake: `weforge-wake` and three city-scoped orders. `wake-closed` mails
  for a build that merges or fails outside a retry attempt; `wake-crashed`
  mails for a crashed session. The five-minute `wake-sweep` covers a charged
  hand that has not started, is quiet or is gone, a blocked step no lane
  mailed, and a down health check. One incident sends one mail; failures fold
  under their build until read. The Mayor's fragment describes the response
  and the charge's record
  ([ADR 0024](adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md)).
- The route audit: a formula's first use, a role's provider or model change,
  or a pin move that changes a formula, prompt, check or worker role opens a
  city-scope `route-audit` task. A hand checks each step's outputs against its
  consumers and the worker's authority, then the smallest ready real part
  proves the route alone on those pins. Its merge without a hand closes the
  audit; already running builds continue.
- The bridge's outcome: each run declares its failed scopes in gc's order
  outcome, and the same failure on three runs in a row mails the Mayor once.
- The hand, the pack's session for a person: the agent `weforge-method.hand` at
  the city and `<rig>/weforge-method.hand` in every rig, interactive, claiming
  nothing and never draining, and the command `gc weforge-method hand`, which
  makes a change's worktree and starts or attaches to the hand in it.
- The pack's skills, found under the import name: `weforge-method.ship`,
  `weforge-method.reshape`, `weforge-method.radicle` and
  `weforge-method.documentation`.
- The Superpowers integration pack, `weforge-superpowers` at
  `methodologies/superpowers/`, which a city imports beside the WeForge pack:
  the continuation formula `superpowers-build-from-convoy`, which runs
  Superpowers' implement, review and repair from a convoy the Mayor made; the
  shadow of the four Superpowers formulas' check paths; and its doctor check,
  `weforge-superpowers:formulas-win`. Each piece is staged as a contribution to
  upstream.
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

The [integration's README](../methodologies/superpowers/README.md) describes the
integration pack. The [delivery procedure](delivery.md) describes delivery to Babbie and the
city and its verification.
