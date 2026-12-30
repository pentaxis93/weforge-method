# Start a hand in a feature's worktree

Make a feature's worktree and start the hand, the pack's session for a person,
in it. This is what an operator does by hand today: make the worktree, start
the session in it with the feature's slug as its alias, and attach. Its inverse
is `gc weforge-method clear`.

```sh
gc weforge-method hand <rig> <slug> [--no-attach] [--kind <kind>] [--on <account>] [--tier <up|down>] [--reason <text>]
gc weforge-method hand city <slug> --repo <path> [--no-attach] [--kind <kind>] [--on <account>] [--tier <up|down>] [--reason <text>]
```

- `<rig>` is a rig's name. The repository is the rig's, and the worktree goes
  in the rig's `worktrees` directory. `--repo` is refused with a rig.
- `city` is for a part no rig can take. `--repo <path>` names an existing git
  repository and is required; the worktree goes in `<city>/.gc/worktrees`.
- `<slug>` is the feature's slug. It must be a valid git branch name and hold no
  `/`.
- `--no-attach` creates the session without attaching to it. With an open
  session of the slug already, it prints that session's id and attaches to
  nothing.
- `--kind <kind>` names the kind of work where the hand's bead carries no
  phase that gives it (see "The hand's kind"). It is refused against a bead
  with a phase, for an open session, and for `orchestrate` and `upkeep`.
- `--on <account>` and `--tier <up|down>` change the account or move one
  tier from the table for this start. Either needs `--reason` and an assigned
  bead, where the choice and its reason go.
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.

## What it makes and reuses

The worktree is `weforge-method.<slug>` in the worktrees directory. If git
already lists it, the command reuses it. If the path exists and git does not
list it, the command refuses and names the path, unless the directory holds
nothing but a session's files, which are `.gc`, `.claude`, `.agents`,
`.codex` and `.gemini` (an empty directory included): then it takes the path as absent,
removes the directory and makes the worktree. Otherwise it makes the
worktree on the branch `<slug>`: the existing branch if the repository has one,
else a new one from the head `weforge-forge default-branch` reports.

The worktree is locked with the reason `piece <alias>`, in the act that makes
it, and one that is reused unlocked is locked, so that `clear` finds it and Git
neither prunes it nor removes it at a single `--force`. The command names a
session's files in the repository's `info/exclude`, and, where the environment
configures a scratch directory, makes `<scratch>/<slug>/`, the piece's scratch.

The session is named by its alias, `<rig>/weforge-method.<slug>` or
`weforge-method.<slug>`. An open session with that alias is reused. Otherwise the command chooses a
template and starts the hand. It clears `TMUX` when attaching so the command
can run from a tmux pane.

## The hand's kind and model

The hand starts on the model and effort of its kind. An assigned bead's
phase gives the kind: `brainstorm` is `design`, `plan` is `plan`, `build` is
`implement`, and `deploy` is `deploy`. An open, blocked or in-progress bead
counts. If the phase supplies no kind, give `--kind`. If more than one bead
is assigned to the alias, the command refuses the start.

A charge that says `Works: alone` takes the kind's account. A hand with a
person uses Claude for Remote Control, where it appears as
`<slug> · <rig>` or `<slug> · city`. A charge that cannot be read also keeps
Remote Control available. Use `gc session attach <alias>` from the city host
to reach a hand in the terminal.

```sh
gc weforge-method hand <rig> <slug> --on codex --tier down --reason "The build is small" --no-attach
```

Gas City saves the session's template, model and effort for future starts.
An open session refuses changes to its kind or launch options. If its charge
now needs a person, close a non-Claude hand and start it again in the same
worktree.

## Output

On standard output, one line each:

```text
worktree: <path> made|reused
branch: <slug> made|existing
scratch: <path>
kind: <kind> <tier> <model>@<effort> [moved up|down]
session: <alias> started|attached|existing [<id>]
mail: <alias>
```

The `kind:` line describes the new session's model and effort. `existing` is for `--no-attach` with an open session, and then carries its id.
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

## Hands opened before the change-over

Older hands keep their launcher and its `hands.json` record until they close.
With the old fragment in force, `--move <up|down> --reason <text>` is the
one-tier launch move for the Mayor or a person at a terminal. A city with
neither table starts its default hand.
