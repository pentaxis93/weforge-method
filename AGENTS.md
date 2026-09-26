# Project instructions

WeForge Method gives WeForge projects established development methodologies
that work from end to end: from an idea, through design and implementation, to a
change merged on the Radicle forge and delivered. It integrates each methodology
with Claude Code and Codex, the forge and the project's delivery target, and
supplies the practices that carry an open patch to delivery. Its skills and
documents are read at the moment someone acts on them, so they are plain, exact
and usable there. A change is good when work in WeForge projects goes better
because of it.

This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. Standing answers to Superpowers' choices:
- Partner: Superpowers' partner is the caller, who requested the work.
- Approvals: where Superpowers waits for approval of a design, spec, plan or
  other step, present the work and continue once its reasoning holds. Ask the
  caller when the intent is unclear or a decision is a genuine trade-off, and
  then set out the decision, each option with its trade-offs, and the
  recommendation with its reason.
- Design research: when a reference library is configured
  (~/.config/weforge/superpowers/library.toml), consult it with the library
  skill once a design's question and constraints are clear and before settling
  on an approach, in brainstorming and in planning. Carry its citations, with
  the depth each records, into the spec or plan.
- Execution method: subagent-driven.
- Delegation: where Superpowers calls for a cheap, standard or most capable
  model, use the tier of that name in the capability catalog
  (~/.config/weforge/superpowers/agent-types.toml): cheap, standard or
  most_capable. Launch it with the session's own subagent tool when that tool
  runs the tier's harness and can set its model and effort; otherwise pass its
  model and effort to the worker skill for its harness, claude-worker or
  codex-worker. Use the tier's fixed effort if it has one, and otherwise the
  effort the work needs. If a tier, model or effort is unavailable, report it
  rather than substituting another.
- Worktrees: always work in an isolated worktree; create one without asking.
- Base branch: the repository's default branch.
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship from
  the patch. Bounded work is implemented and finished in the brainstorming
  session, and ship starts fresh from its patch. The supervising session
  launches each stage with the worker skill for its own harness, on its own
  model, with the effort the stage needs and a brief naming the stage and its
  artifact. A Codex launch resolves the Superpowers skills its stage uses:
  writing-plans; subagent-driven-development and finishing-a-development-branch;
  or, for ship, requesting-code-review and receiving-code-review. A stage session
  ends with its stage, once it has committed the plan, the patch is open or
  ship has reported, and reports back without starting another stage. The
  supervising session relays each report; when a stage stops on a question, it
  puts the question to the caller and starts the stage again with the question
  and its answer.
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request" (on
  Radicle, a patch). When subagent-driven development ran, put the rulings it
  reported in the patch description and record its final whole-branch review as
  an accepting review of the patch's first revision, its message summarising the
  reviewer's assessment and the findings parked with rulings.
- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Opening the patch, merging it through ship and delivering it through the
  project's delivery procedure are routine in this project; do them without
  stopping to ask.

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
