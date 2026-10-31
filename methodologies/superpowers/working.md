# Working with Superpowers

This project develops with Superpowers through WeForge Method's Superpowers
integration. These answers to Superpowers' choices hold for every session in
the project, including a subagent working inside someone else's run:

- Partner: Superpowers' partner is the caller, who requested the work.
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
  inside the clone. The worktree's name is the change's slug, read from the
  spec's `Slug:` header line or from the `Slug:` body line of the issue the
  work starts from. A change with no slug yet gets one when it is first named:
  two or three words in kebab case that name the change, not a step of it.
- Base branch: the repository's default branch.
- Planning store: when the environment sets `BEADS_DIR`, the project's work is
  planned in that Beads store, where each change is an epic and its work is
  beads. A claim or a close made on one machine reaches the others only when
  the store syncs, so run `bd sync` before and after claiming a bead, after
  decomposing a plan into beads, after closing a bead, and before the session
  ends.
