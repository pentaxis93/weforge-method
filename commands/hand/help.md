# Start a hand in a feature's worktree

Make a feature's worktree and start the hand, the pack's session for a person,
in it. This is what an operator does by hand today: make the worktree, start
the session in it with the feature's slug as its alias, and attach. Its inverse
is `gc weforge-method clear`.

```sh
gc weforge-method hand <rig> <slug> [--no-attach] [--kind <kind>] [--move <up|down> --reason <text>]
gc weforge-method hand city <slug> --repo <path> [--no-attach] [--kind <kind>] [--move <up|down> --reason <text>]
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
- `--move <up|down> --reason <text>` is the Mayor's move of the kind's tier by
  one class. It needs a reason and a bead, and is refused from any session but
  the Mayor's (`GC_ALIAS` is `mayor`) and a person's (no `GC_ALIAS`).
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
`weforge-method.<slug>`. The command chooses the Claude or Codex template in
that scope. If a session with that alias is open, the command
attaches to it and makes no other. Otherwise it starts one with the slug as its
alias and its title, and attaches. The command starts the session without
`TMUX` in its environment, so that running it inside a tmux pane is allowed on
purpose.

## The hand's kind

In a city with a `capacity.toml`, a hand starts on the model and effort of its
kind of work, and the command accepts no model by name. Before it makes
anything it finds the kind:

1. An open session for the alias refuses `--kind` and `--move`, and otherwise
   is attached to as before. If its recorded kind is not the one its bead's
   phase now gives, the command refuses and names `gc session close <alias>`;
   after the close, running the command again starts the hand on the new kind
   in the same worktree.
2. The bead assigned to the alias that is open, in progress, or blocked, in the
   city's store and, for a rig's hand, in the rig's too, gives the kind by its
   `phase:<name>` label: `brainstorm` is `design`, `plan` is `plan`, `build` is
   `implement`, `deploy` is `deploy`. A blocked bead counts, so that a hand
   restarted while its work waits keeps its kind and its charge's `Works:`.
   Two or more beads are refused, even one in each store. With no bead, or a
   bead with another phase or none, `--kind` is needed; without it the command
   refuses and starts nothing.
3. A `--kind` beyond `research`, `implement`, `review` and `critique` is taken
   only from the Mayor or a person.
4. `--move` needs `--reason`, a bead and a Mayor or a person, and a class one
   step up or down that holds a model on the hand's provider.

A charge that says `Works: alone` takes the kind's provider from the table.
A charge that says `Works: with a person` takes the kind's tier on Claude so
the person can reach the hand by name in Remote Control. Claude also keeps
Remote Control available when there is no readable charge. The Mayor's tier
move is applied on the selected provider. The command supports Claude and
Codex. While Codex's allowance is used up it refuses a new Codex hand, whose
work would be paid from credits, and says until when.

The command writes the move's reason and `weforge.policy.moved` mark on the
bead in its own store. It records the kind, provider, charge's working
arrangement and move in `hands.json` before it creates the session. `clear`
removes the record. A city with no `capacity.toml` starts its default
hand and refuses `--kind` and `--move`.

## What the launcher does

Gas City keeps the hand's template for the session's life. At each launch
`weforge-launch` reads `hands.json` by alias and resolves the kind and move
on the recorded provider. It writes the resulting model and effort to the
policy log and passes them to the harness. A Claude hand launched
directly without a record takes Gas City's defaults. A Codex hand needs its
record, which `gc weforge-method hand` creates. Launch failures due to the
policy are written to `launch.log` in the pack's runtime directory.

Claude opens Remote Control under `<slug> · <rig>` or `<slug> · city`.
To reach a Codex hand from a terminal on the city host, run
`gc session attach <alias>` from the city or rerun the hand command without
`--no-attach`. The phone handover uses Claude until access to the same
city-launched Codex thread is verified.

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

The `kind:` line is printed when the city has a `capacity.toml`, for a session
it starts. `existing` is for `--no-attach` with an open session, and then carries its id.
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

## When the model table is in force

New hands take their kind from the assigned bead's phase, or from `--kind`
where the phase supplies none. A hand that works alone takes its kind's
account. A hand with a person takes Claude so the person can reach it from
their phone.

```sh
gc weforge-method hand <rig> <slug> --on codex --tier down --reason "The build is small" --no-attach
```

`--on` and `--tier` select a different account or one tier up or down for this
start. Either needs `--reason` and an assigned bead, where the choice and the
reason are written. A hand with an open session keeps the options it started
with. If a charge now needs a person, close a non-Claude session and start it
again.
