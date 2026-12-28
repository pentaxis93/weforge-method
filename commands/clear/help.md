# Clear away a piece of work as it ends

Whoever finishes a piece of work says how it ended, and the command clears away
what it leaves: the session, the folders, the branches, the scratch. Work leaves
a branch only where it is seen to have landed or was given up in writing. What a
living session or process uses stays. What is left is named with its reason, and
the bead stays open with the Mayor. Its inverse for a hand is
`gc weforge-method hand`.

```sh
gc weforge-method clear [<bead or alias>] --done "<what was done>"
gc weforge-method clear [<bead or alias>] --set-down "<why>"
gc weforge-method clear [<bead or alias>] --given-up "<why>"
```

- With no piece, the caller's own: the one bead its alias holds, or the alias
  where it holds none.
- `--done`, the work is finished. `--set-down`, it stops here unfinished, and
  the bead stays open. `--given-up`, it will never land: the written decision,
  which covers each commit the piece's folders, branches and parked attempts
  stand at as it is given. A bead that is closed, or carries the record of an
  earlier clear, needs none of the three.
- `--proposal <id>` names the proposal the work went through, where the merge
  changed the commits so far that nothing else proves them.
- `--session <id>` names the session that is to end, where the caller is not it.
- `--city <path>` names the city when `GC_CITY` does not.

## The three kinds of piece

| | A hand's | A build | A feature |
| --- | --- | --- | --- |
| Named by | Its bead or alias | The part's bead | The epic |
| May be cleared when | It says so | No step of its workflow is open but publish's own, and its tasks are closed or it is given up | Every piece of it is closed |
| Folders | The hand's, any it made and its subagents' | Each task's, the delivery's and the build's files | Any still there |
| Branches | The slug's, here and on the forge | Those of its folders and its proposal | The slug's, in every repository of the feature |
| Scratch | `<scratch>/<slug>/` | None | `<scratch>/<slug>/` and the publish evidence |

A folder is a piece's by its name (the hand's worktree, a task's, a build's
files) or by Git's lock: `git worktree add --lock --reason "piece <bead or
alias>"`. `git worktree list -v` says whose a locked folder is.

A hand working under its feature's own slug, whose bead carries the slug as a
label, leaves an unlanded branch and the scratch for the next phase.

## What it refuses

Before it changes anything it looks, and refuses with every reason: a change no
commit has; a commit that has not landed and is on no branch; another unclosed
bead of the hand's; a session or a process working in a folder or the scratch;
a checkout in the scratch holding a change or a commit no remote of it has; a
session under the alias that is newer than the closed bead, or that is neither
the caller nor named by `--session`; a piece that may not be cleared yet. A
change of a tracked `.claude/settings.json` alone, which is where Gas City
writes its hooks, is logged and passed over. Files the repository's own rules
ignore, and a session's own directories, go with their folder.

## What it does, in order

A hand that ends its own session is carried on by a systemd user unit,
`weforge-clear-<bead or alias>`, and the command returns when that has started.
The unit mails the Mayor where something is left, where a step failed and where
it was cut off.

The command holds the lock that also guards a hand's start. It writes
`weforge.clear` on the bead and, where the work merged,
`weforge.close.merged_commit`; in the same write it hands the bead to the Mayor,
still in progress, without its routes (`gc.routed_to`, `gc.run_target`) and the
claim's work metadata (`gc.work_branch`, `gc.work_dir`, `gc.session_id`,
`gc.session_name`, `gc.claimed_at`, `gc.continuation_group`,
`gc.session_affinity`). Then:

1. closes the session and waits until Gas City has let go of it, at most twenty
   minutes;
2. on the forge, withdraws a given-up piece's open proposal, deletes a branch
   that landed or was given up, and pushes any other;
3. removes the folders, looking at each once more;
4. removes the local branches and a build's parked attempts that landed or were
   given up;
5. removes the scratch, unless another alias or an unclosed bead carries the
   slug;
6. closes a build's tasks, where given up, and its convoy;
7. removes the record of the hand's kind, comments on the bead what was done,
   and closes the bead where nothing is left.

It stops at the first thing that fails and names what it did not reach. Running
it again with the bead goes on from there.

A commit has landed when the default branch holds it, when the named proposal
merged with a head that holds it, or when each of its commits is on the default
branch under another number: the same change to the byte, by the same author at
the same second, with no merge among them. A build's tasks land through its
delivery.

## Exit status

`0` all is clear, or a hand's own clear was handed on; `1` something is left, or
a step failed; `2` refused, with nothing changed. What the command says also
goes to `<city>/.gc/runtime/packs/weforge-method/clear-<bead or alias>.log`.

The design is
`docs/superpowers/specs/2026-12-27-piece-end-clear-design.md`.
