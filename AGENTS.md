# Project instructions

WeForge Method gives WeForge projects established development methodologies
that work from end to end: from an idea, through design and implementation, to a
change merged on the Radicle forge and delivered. It integrates each methodology
with Claude Code and Codex, the forge and the project's delivery target, and
supplies the practices that carry an open patch to delivery. Its skills and
documents are read at the moment someone acts on them, so they are plain, exact
and usable there. A change is good when work in WeForge projects goes better
because of it.

Architecture decisions are recorded in [docs/adr/](docs/adr/). A change that
meets [ADR 0001](docs/adr/0001-record-architecture-decisions.md)'s test adds an
ADR in the same change.

Decisions that bind more than one WeForge repository are recorded in weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that touches such a decision cites the record there or proposes one.

[docs/roadmap.md](docs/roadmap.md) describes the project's direction and current
capabilities.

Checks: `nix flake check`. Qualification scenarios live in the
[Superpowers integration](methodologies/superpowers/README.md#qualification-scenarios).

Delivery target and procedure: [docs/delivery.md](docs/delivery.md).

## Sessions

WeForge's sessions start through the weforge city on Babbie: `gc session new
claude` in `~/cities/weforge`, or `gc session new <rig>/claude` for a session in
a rig's scope. The city gives a session the WeForge pack's skills and its scope
in the planning store; weforge-commons' CONTRIBUTING.md
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) says how the work runs.
