# Developing with Superpowers

This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. These instructions answer Superpowers' choices:

- Partner: Superpowers' partner is the caller, who requested the work.
- Approvals: where Superpowers waits for approval of a design, spec, plan or
  other step, present the work and continue once its reasoning holds, except at
  two checkpoints where the caller confirms that the work carries their intent:
  the end of design, at the committed spec or a bounded change's short design,
  and the end of planning, at the committed plan. At a checkpoint, present the
  artifact to the caller and wait for the reply: answer a question and keep
  waiting, revise the artifact a correction concerns and present it again, and
  continue once the caller confirms it. Ask the caller when the intent is
  unclear or a decision is a genuine trade-off, and then set out the decision,
  each option with its trade-offs, and the recommendation with its reason.
- Design research: when a skill named `library` is available, consult it once a
  design's question and constraints are clear and before settling on an
  approach, in brainstorming and in planning. Carry its citations into the spec
  or plan.
- Specs and plans: they are the working files of one change. Commit them on the
  work's branch at Superpowers' default locations, `docs/superpowers/specs/` and
  `docs/superpowers/plans/`, where each stage reads them. They do not reach the
  default branch: when ship reshapes the patch, what lasts in them moves into
  ADRs and documentation, and deferred work into issues, the patch's commits are
  rewritten without them, and the patch description names the revision that
  holds them.
- Execution method: subagent-driven.
- Delegation: where Superpowers calls for a cheap, standard or most capable
  model, use the tier of that name in the capability catalog, agent-types.toml
  in the integration's directory, which the header above names: cheap, standard
  or most_capable. Launch it with the session's own subagent tool when that tool
  runs the tier's harness and can set its model and effort; otherwise pass its
  model and effort to the worker skill for its harness, weforge:claude-worker or
  weforge:codex-worker. Use the tier's fixed effort if it has one, and otherwise
  the effort the work needs. If a tier, model or effort is unavailable, report
  it rather than substituting another.
- Worktrees: always work in an isolated worktree; create one without asking.
  When the Workspace section below names a worktrees directory, create the
  worktree there with `git worktree add`, at the path that section gives, then
  enter it with the harness's tool for entering an existing worktree (in
  Claude Code, EnterWorktree with `path`). Where the harness has no such tool,
  or the tool refuses the path, work in the worktree by its path. Do not
  create the worktree with a harness tool that places it inside the clone.
- Base branch: the repository's default branch.
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship, the
  weforge:ship skill, from the patch. Bounded work is implemented and finished
  in the brainstorming session, and ship starts fresh from its patch. The
  supervising session launches each stage with the worker skill for its own
  harness, on its own model, with the effort the stage needs and a brief naming
  the stage and its artifact. A Codex launch resolves the plugin skills its
  stage uses: writing-plans; subagent-driven-development and
  finishing-a-development-branch; or, for ship, weforge:ship, requesting-code-review
  and receiving-code-review. A stage session ends with its stage, once it has
  committed the plan, the patch is open or ship has reported, and reports back
  without starting another stage. The supervising session relays each report.
  It holds the design checkpoint before launching writing-plans, and the
  planning checkpoint before launching subagent-driven development, starting
  the planning stage again from the committed plan with any correction to it.
  When a stage stops on a question, it puts the question to the caller and
  starts the stage again with the question and its answer.
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request" (on
  Radicle, a patch). When subagent-driven development ran, put the rulings it
  reported in the patch description and record its final whole-branch review as
  an accepting review of the patch's first revision, its message summarising
  the reviewer's assessment and the findings parked with rulings.
- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Discarded work: what the project has decided not to keep is deleted, not
  archived or parked. That covers a branch or worktree whose work is merged or
  abandoned, a patch that will not be merged, a methodology's ignored working
  files, and backups and copies made along the way. Keep such a thing only
  while something named still depends on it, record what depends on it on the
  thing itself, and delete it when that ends. Delete without asking: the
  decision was made when the work was discarded. When it is unclear whether
  something was discarded, such as a worktree another session may still be
  using, leave it and report it.
- Opening the patch, merging it through ship and delivering it through the
  project's delivery procedure are routine in this project; do them without
  stopping to ask.
