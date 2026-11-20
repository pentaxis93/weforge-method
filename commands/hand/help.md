# Start a hand in a change's worktree

Make a change's worktree and start the hand, the pack's session for a person,
in it. This is what an operator does by hand today: make the worktree, start
the session in it with the change's slug as its alias, and attach. Its inverse
is `gc weforge-method close hand`.

```sh
gc weforge-method hand <rig> <slug> [--no-attach] [--kind <kind>] [--move <up|down> --reason <text>]
gc weforge-method hand city <slug> --repo <path> [--no-attach] [--kind <kind>] [--move <up|down> --reason <text>]
```

- `<rig>` is a rig's name. The repository is the rig's, and the worktree goes
  in the rig's `worktrees` directory. `--repo` is refused with a rig.
- `city` is for a part no rig can take. `--repo <path>` names an existing git
  repository and is required; the worktree goes in `<city>/.gc/worktrees`.
- `<slug>` is the change's slug. It must be a valid git branch name and hold no
  `/`.
- `--no-attach` creates the session without attaching to it. With an open
  session of the slug already, it prints that session's id and attaches to
  nothing.
- `--kind <kind>` names the kind of work where the hand's bead carries no
  phase that gives it (see "The hand's kind"). It is refused against a bead
  with a phase, for an open session, and for `orchestrate` and `upkeep`.
- `--move <up|down> --reason <text>` is the Mayor's move of the kind's tier by
  one class. It needs a reason and a bead, and is refused from any session but
  the Mayor's (`GC_ALIAS` is `mayor`) and a person's (no `GC_ALIAS`).
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.

## What it makes and reuses

The worktree is `weforge-method.<slug>` in the worktrees directory. If git
already lists it, the command reuses it. If the path exists and git does not
list it, the command refuses and names the path, unless the directory holds
nothing but a session's files, which are `.gc`, `.claude`, `.agents` and
`.codex` (an empty directory included): then it takes the path as absent,
removes the directory and makes the worktree. Otherwise it makes the
worktree on the branch `<slug>`: the existing branch if the repository has one,
else a new one from the head `weforge-forge default-branch` reports.

The session is named by its alias, `<rig>/weforge-method.<slug>` or
`weforge-method.<slug>`, and runs the agent `<rig>/weforge-method.hand` or
`weforge-method.hand`. If a session with that alias is open, the command
attaches to it and makes no other. Otherwise it starts one with the slug as its
alias and its title, and attaches. The command starts the session without
`TMUX` in its environment, so that running it inside a tmux pane is allowed on
purpose.

## The hand's kind

In a city whose `capacity.toml` has the new shape (a `[policy]` table), a hand
starts on the model and effort of its kind of work, and the command accepts no
model by name. Before it makes anything it finds the kind:

1. An open session for the alias refuses `--kind` and `--move`, and otherwise
   is attached to as before. If its recorded kind is not the one its bead's
   phase now gives, the command refuses and names `gc session close <alias>`;
   after the close, running the command again starts the hand on the new kind
   in the same worktree.
2. The open bead assigned to the alias, in the city's store and, for a rig's
   hand, in the rig's too, gives the kind by its `phase:<name>`
   label: `brainstorm` is `design`, `plan` is `plan`, `build` is `implement`,
   `deploy` is `deploy`. Two or more beads are refused, even one in each store. With no bead, or a
   bead with another phase or none, `--kind` is needed; without it the command
   refuses and starts nothing.
3. A `--kind` beyond `research`, `implement`, `review` and `critique` is taken
   only from the Mayor or a person.
4. `--move` needs `--reason`, a bead and a Mayor or a person, and a class one
   step up or down that holds a model on the hand's provider.

A hand whose kind resolves to a provider other than Claude's is refused,
whether the table ties the kind to that provider or the kind has no tie and
falls to the city's own provider: a hand starts in Claude Code. Then the
worktree is made, the move is written as a comment on
the bead, in the store the bead is in (`Policy move: <kind> one tier <up|down>: <reason>`) and a mark
(`weforge.policy.moved=<kind>:<up|down>`), the kind and provider are recorded in
`hands.json` in the table's directory, and the session is started. `close hand`
removes the record. In a city of today's shape the command starts as it always
did, says once on standard error that the city has no policy yet, and refuses
`--kind` and `--move`.

## What the launcher does

The pack's provider `hand` starts every hand through `weforge-launch`. In a
city of the new shape the launcher reads the hand's record in `hands.json` by
the session's alias, resolves its kind on the recorded provider with the
recorded move, and starts Claude Code on that model and effort in place of the
ones Gas City passed. A hand that starts again, whether from a restart or a
resumed session, starts on the same. Where there is no record for the alias, or
the kind cannot be resolved, or the table cannot be read, the launcher starts
the hand on what Gas City passed and adds a line to `launch.log` in the pack's
directory for the city; a city of today's shape gets no line. The launcher
never keeps a hand from starting and writes nothing to standard output or
error.

## Output

On standard output, one line each:

```text
worktree: <path> made|reused
branch: <slug> made|existing
kind: <kind> <tier> <model>@<effort> [moved up|down]
session: <alias> started|attached|existing [<id>]
mail: <alias>
```

The `kind:` line is printed only in a city of the new shape, for a session it
starts. `existing` is for `--no-attach` with an open session, and then carries its id.
The mail address is the alias. The worktree's path is the real one, with no
link in it, even when the worktrees directory is a link.

Inside tmux the attached session is a tmux client within a pane of the outer
one, and its prefix is the outer's. Press `C-b` twice to reach the inner client,
and the inner status bar sits above the outer's.

## Exit status

`0` done; `1` a command it ran failed (git, gc or the forge), with that
command's message on standard error; `2` invalid arguments, or a refusal such
as an unknown rig, a missing city or `--repo`, or a directory at the
worktree's path that is not a worktree and holds more than a session's files.
