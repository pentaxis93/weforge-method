# Working with Superpowers

This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. These answers to Superpowers' choices hold
for every session in the project, including a subagent working inside someone
else's run:

- Partner: Superpowers' partner is the caller, who requested the work.
- Approvals: where Superpowers waits for approval of a design, spec, plan or
  other step, present the work and continue once its reasoning holds, except
  at the two checkpoints set out in the files the route has you read for
  brainstorming and writing-plans. Ask the caller when the intent is unclear or
  a decision is a genuine trade-off, and then set out the decision, each option
  with its trade-offs, and the recommendation with its reason.
- Delegation: where Superpowers calls for a cheap, standard or most capable
  model, use the tier of that name in the capability catalog, agent-types.toml
  in the integration's directory, which the header the route prints names:
  cheap, standard or most_capable. Launch it with the session's own subagent
  tool when that tool runs the tier's harness and can set its model and effort;
  otherwise pass its model and effort to the worker skill for its harness,
  weforge:claude-worker or weforge:codex-worker. Use the tier's fixed effort if
  it has one, and otherwise the effort the work needs. If a tier, model or
  effort is unavailable, report it rather than substituting another.
- Worktrees: always work in an isolated worktree. Work in the worktree you were
  given; when you start work on a change without one, create one without
  asking. When the Workspace section the route prints names a worktrees
  directory, create the worktree there with `git worktree add`, at the path
  that section gives, then enter it with the harness's tool for entering an
  existing worktree (in Claude Code, EnterWorktree with `path`). Where the
  harness has no such tool, or the tool refuses the path, work in the worktree
  by its path. Do not create the worktree with a harness tool that places it
  inside the clone.
- Base branch: the repository's default branch.
- Discarded work: what the project has decided not to keep is deleted, not
  archived or parked. That covers a branch or worktree whose work is merged or
  abandoned, a patch that will not be merged, a methodology's ignored working
  files, and backups and copies made along the way. Keep such a thing only
  while something named still depends on it, record what depends on it on the
  thing itself, and delete it when that ends. Delete without asking: the
  decision was made when the work was discarded. When it is unclear whether
  something was discarded, such as a worktree another session may still be
  using, leave it and report it.
