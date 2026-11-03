# WeForge Method direction

WeForge Method gives WeForge projects established development methodologies,
working in Claude Code and Codex with the Radicle forge and each project's
delivery target. Superpowers is the first. It carries work from an idea to an
open patch, and the WeForge package carries the patch through review, merge and
delivery.

## Open direction

- **Decision framing:** a WeForge skill for presenting a decision: the decision,
  each option with its trade-offs, and the recommended option with its reason.
- **First release:** `v0.1.0`, versioned as [ADR 0002](adr/0002-release-with-semantic-versioning.md)
  describes, with its public API declared.
- **Harness compatibility:** keeping the worker skills, the integration's
  files, the route and the installation check
  current as Claude Code, Codex and Superpowers change.
- **Further methodologies:** new integrations join when a WeForge project calls
  for one.

## Current capabilities

- The Superpowers integration: files, each read by a session of a connected
  project at the moment it applies, that answer the questions Superpowers
  leaves open, so that Superpowers runs as published from brainstorming to an
  open patch in WeForge projects.
- The Superpowers integration's contract: the Superpowers instructions its
  answers depend on, which the route checks against each harness's installed
  Superpowers in every session, reporting an update that drops one.
- The workspace configuration: an environment names its scratch and worktrees
  directories once, and every session of a connected project is told them, so
  worktrees and temporary files land where the environment wants them.
- The `weforge` plugin for Claude Code and Codex, which this repository offers
  as its own marketplace. It holds the WeForge package's `weforge:ship`,
  `weforge:reshape`, `weforge:radicle` and `weforge:documentation`, and the
  worker skills `weforge:claude-worker` and `weforge:codex-worker`, which launch
  and observe Claude Code and Codex workers, including reading Codex plugin
  skills by path.
- Documentation conventions: the documentation skill says where each document
  goes, how a project keeps it current and when `docs/` grows into a tree sorted
  by the reader's need.
- The Superpowers integration's capability catalog, binding Superpowers' cheap,
  standard and most capable models to harnesses and models.
- A place for a reference library in design work: a session that has a
  `library` skill, which the environment installs, consults it in brainstorming
  and planning and carries its citations into the spec or plan.
- Issues and beads: where a planning store is provided, the work that answers
  an issue is a bead naming the issue as its external reference, one comment
  on the issue says it is taken up, and the merge resolves it, as the
  `weforge:radicle` skill describes. A change's slug, as weforge-commons'
  `CONTRIBUTING.md` defines it, names its branch, worktree, spec, plan and
  issues, and the integration's answers and the radicle skill carry it.
- A planning store: when the environment provides a Beads store through
  `BEADS_DIR`, the integration's answers have a session find its work there,
  record the brief on the change's epic, decompose an approved plan into a
  part per repository with its tasks beneath before execution, claim and
  close each task's bead during execution, close each part at its patch's
  merge, or with its last task when no patch delivers that task, and the epic
  after the last part with a recommendation for the next change, and sync the
  store before and after each claim, after decomposing, after each close, and
  before a session ends.
- The `weforge:method` skill: a project connects by committing its selection
  and a pointer in its `AGENTS.md`, and the skill's route tells each session
  which of the integration's files to read, and when, from the installed
  plugin.
- An installation check that an environment runs after every install and
  update. It reports a plugin that is missing or out of date, an installed copy
  that does not route an integration, and a skill that shares a name with the
  plugin's.
- A Babbie delivery procedure: Babbie's checkout follows this repository's
  `main`, both harnesses update the plugin from it, and the installation check
  and fresh sessions verify the result while the controller keeps running.
- The pack's programs in Rust: `weforge-forge`, `weforge-bridge`,
  `weforge-merged-check` and `weforge-move-parts`, installed by the flake's
  package `weforge-method` and tested by `nix flake check`, beside the Python
  the pack still calls.
- Architecture decisions that explain how the distribution is built.

The [integration guide](../methodologies/superpowers/README.md) explains how work
runs. The [delivery procedure](delivery.md) describes delivery to Babbie and its
verification.
