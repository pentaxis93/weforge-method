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
  spec's `Slug:` header line, the slug the session was told, or the slug label
  of the issue the work starts from. A change with no slug yet gets one when it is first named:
  two or three words in kebab case that name the change, not a step of it.
- Base branch: the repository's default branch.
- Planning store: when the environment sets `BEADS_DIR`, the project's work is
  planned in that Beads store, where each change is an epic and its work is
  beads. A claim or a close made on one machine reaches the others only when
  the store syncs, so run `bd sync` before and after claiming a bead, after
  decomposing a plan into beads, after closing a bead, and before the session
  ends. A session's `BEADS_ACTOR` is the session's name, so the store shows
  who holds what. When `BEADS_ACTOR` is unset, give every `bd` command that
  name with `--actor`, since `bd` otherwise records the git user's name, which
  every session of that user shares. In the store, priority is capacity: the
  store's own `PRIME.md`, which `bd prime` prints at a session's start, says
  what each priority means there, and every bead is created with its priority
  named, since `bd` gives a new bead P2 otherwise.
- Finding work: when the environment sets `BEADS_DIR`, a session told a slug
  resolves it with `bd list --label <slug> -t epic --no-parent`, reads the
  epic's description, which is the change's brief, and works as its stage
  directs; its repository's part of the change is
  `bd list --label <slug> --label member:<repository>`. A session told nothing
  runs `bd ready --exclude-type epic`, which lists the ready tasks in priority
  order, leaving out epics and parts, which are containers. It proposes what
  it would take and why, and claims only once the caller agrees. Work noticed
  in any session, at any stage, is a bead filed at once, with a
  `discovered-from` dependency when something revealed it. A bead that answers
  an issue carries the issue as its external reference, and the project's
  conventions say how the issue is acknowledged and closed.
