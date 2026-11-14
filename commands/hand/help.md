# Start a hand in a change's worktree

Make a change's worktree and start the hand, the pack's session for a person,
in it. This is what an operator does by hand today: make the worktree, start
the session in it with the change's slug as its alias, and attach. Its inverse
is `gc weforge-method close hand`.

```sh
gc weforge-method hand <rig> <slug> [--no-attach]
gc weforge-method hand city <slug> --repo <path> [--no-attach]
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

## Output

On standard output, one line each:

```text
worktree: <path> made|reused
branch: <slug> made|existing
session: <alias> started|attached|existing [<id>]
mail: <alias>
```

`existing` is for `--no-attach` with an open session, and then carries its id.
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
