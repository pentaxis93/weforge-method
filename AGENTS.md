# Project instructions

WeForge Method exists so that agents build products that are good at their
purpose. It supplies shared development practice for human and agent contributors
across Codex and Claude Code. Its standard is practical craft judgment: a change
wins when agents make better products in those products' own terms. Contributors
write plain, compact guidance that puts that judgment at the step where agents
act, with engineering and verification serving the product.

This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. Standing answers to Superpowers' choices:
- Partner: where Superpowers names a human partner or user, read the caller,
  the identity whose request started the work. Nothing is presumed about what
  kind of entity an identity is.
- Approvals: the caller supplies intent, which is information, not permission.
  Establish intent as brainstorming does, asking when it is missing. Every
  other approval, review or confirmation Superpowers asks for is settled by
  reasoning: a stage still presents its work to the caller, then proceeds
  without waiting when its reasoning holds. Put only genuine trade-offs to the
  caller, framed declaratively: the decision, each option with its
  trade-offs, the recommendation and why.
- Execution method: subagent-driven.
- Delegation: where Superpowers asks for a cheap, standard or most capable
  model, choose the tier in the capability catalog
  (~/.config/weforge/agent-types.toml) whose description fits the work, in
  either harness. Launch it with the session's own subagent tool when that
  honors the tier's harness, model and effort; otherwise with the
  claude-worker or codex-worker skill. Use a tier's fixed effort, and
  otherwise choose effort for the work. Report an unavailable tier, model or
  effort; never substitute another.
- Authoring: writing or reviewing skills, documentation, specs, plans and
  architecture decisions is design work; delegated, it goes to the catalog's
  tier for complex design and prose authoring (advanced).
- Worktrees: always work in an isolated worktree; create one without asking.
- Base branch: the repository's default branch.
- When implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request"
  (on Radicle, a patch); then continue with ship on it.
- Ship reviews with superpowers:requesting-code-review and handles findings
  with superpowers:receiving-code-review.
- Opening a patch, merging it through ship and delivering it through the
  project's delivery procedure are this project's normal course; carry them
  out without asking.

Architecture decisions are recorded in [docs/adr/](docs/adr/). A change that
meets [ADR 0001](docs/adr/0001-record-architecture-decisions.md)'s test adds an
ADR in the same change.

[docs/roadmap.md](docs/roadmap.md) describes the project's direction and history.

Checks: `python3 checks/check.py`. Qualification scenarios live in the
[Superpowers integration](methodologies/superpowers/README.md#qualification-scenarios).
Babbie consumer changes also require Babbie's `tests/run` from its checkout.

Delivery target and procedure: [docs/delivery.md](docs/delivery.md).
