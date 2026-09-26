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

[docs/roadmap.md](docs/roadmap.md) describes the project's direction and current
capabilities.

Checks: `python3 checks/check.py`. Qualification scenarios live in the
[Superpowers integration](methodologies/superpowers/README.md#qualification-scenarios).
A change to the catalog, a skill manifest or a skill's files stays within what
Babbie accepts, as the [delivery procedure](docs/delivery.md#what-babbie-accepts)
describes.

Delivery target and procedure: [docs/delivery.md](docs/delivery.md).
