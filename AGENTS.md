# Project instructions

WeForge Method exists so that agents build products that are good at their
purpose. It supplies shared development practice for human and agent contributors
across Codex and Claude Code. Its standard is practical craft judgment: a change
wins when agents make better products in those products' own terms. Contributors
write plain, compact guidance that puts that judgment at the step where agents
act, with engineering and verification serving the product.

This project selects the WeForge Superpowers integration. Before methodology
work, including direct superpowers:brainstorming, load weforge-superpowers.
Where the integration's skills or policy contradict upstream Superpowers,
upstream governs
([ADR 0004](docs/adr/0004-upstream-methodologies-are-unmodified-dependencies.md)).

Architecture decisions are recorded in [docs/adr/](docs/adr/). A change that
meets [ADR 0001](docs/adr/0001-record-architecture-decisions.md)'s test adds an
ADR in the same change.

[docs/roadmap.md](docs/roadmap.md) describes the project's direction and history.

Checks: `python3 methodologies/superpowers/checks/check.py`; behavioral scenarios
and assessment limits live with the integration. Babbie consumer changes also
require Babbie's `tests/run` from its checkout.

Delivery target and procedure: [docs/delivery.md](docs/delivery.md).
