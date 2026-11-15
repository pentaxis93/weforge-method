# Remove what a change's merged work left

Remove what a change left behind once its work is merged: a hand's session,
worktree and branches, a build's convoy, and the files and processes no entry
names. A close removes only what it can prove is merged or empty, lists what it
leaves and why, and removes work that will never merge only on a decision
someone recorded. Its inverse is `gc weforge-method hand`.

```sh
gc weforge-method close hand <rig> <slug> [--proposal <id>] [--discard]
gc weforge-method close hand city <slug> --repo <path> [--proposal <id>] [--discard]
gc weforge-method close build <build root> [--rig <rig>] [--discard]
gc weforge-method close sweep [--dry-run]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused. `hand` and `build`
are made; `sweep` is accepted and refuses with exit 2 until it is.

## close hand

`<rig>`, `city`, `<slug>` and `--repo` are `gc weforge-method hand`'s, and
resolve to the same repository, worktree and session alias. The work is merged
when the branch's tip is an ancestor of the forge's default branch's head
(`weforge-forge default-branch`), or when `--proposal <id>` reads merged at the
tip; a branch with no commit past the head counts as merged. When the local
branch is gone, as after a run that failed part-way, the proof is of the forge
branch's tip, by the same rule. With neither branch there is nothing to prove.

It refuses, with exit 2 naming what it found and changing nothing, when the tip
is not merged, when the worktree has a change to any tracked file, when it
holds an untracked file that is not under `.gc`, `.claude`, `.agents` or
`.codex`, the session's litter, or when the worktree's own HEAD is neither the
branch's tip nor held by the default branch's head, a commit that removing the
worktree would lose. A change to a tracked file under one of those names is a
change like any other. The checks of the worktree hold under `--discard` too.

Then, in order, each step skipping what is already gone and a failed step
printed while the later steps still run:

1. With `--discard` and a `--proposal` that is open, withdraw it before
   anything is removed. A failed withdrawal is exit 1 with nothing else
   removed.
2. Close the open session under the alias. When the session is the one running
   this command (`GC_ALIAS` is its alias or `GC_SESSION_ID` its id), the command
   first detaches: the parent prints `detached: <pid>` and exits 0, and the
   child makes its own session, waits for its parent to exit and runs the
   steps, writing to
   `<city>/.gc/runtime/packs/weforge-method/close-hand-<slug>.log`.
3. Remove the worktree, then look again every 5 seconds for
   `WEFORGE_CLOSE_LOOK_AGAIN` seconds (default 150), because Gas City writes
   into a session's directory after the session closes. A directory that comes
   back holding nothing but litter is removed again; one holding anything else
   is left.
4. Delete the local branch when its tip is the commit proved merged (any tip
   under `--discard`), and its remote-tracking refs. Any other tip is left.
5. Delete the forge's branch of the slug with `weforge-forge delete-ref`,
   leased to its head, when that head is the commit proved merged or an
   ancestor of the default branch's head (any head under `--discard`). Any
   other head is left.
6. Bring the repository's main checkout level with the default branch's head
   by a fast-forward, when it is on that branch with no change to a tracked
   file. Any other case is left with its reason.

`--discard` skips the proof and removes the branches at any tip. It is for work
that will never merge, and it needs a decision recorded on the change's bead
first: no timer, name or age decides that work is finished. It keeps the
clean-worktree rule, since a change no commit holds is not discarded by a
decision about a branch.

## close build

`<build root>` is the build's root bead, in the rig's store (`--rig`, else the
rig whose prefix is the root ID's). The root records the helper root, and the
helper root records the proposal, the tested commit, the repository, the
delivery worktree, the part, the convoy and the working directory
(`weforge.publish.*`, and `weforge.forge.propose.id`); `weforge.publish.branch`
is recorded only by the old publish. The work is merged when
`weforge-forge state <proposal>` reads merged at the tested commit with a merge
commit and passing or absent CI, the rule of the merged check. The command
refuses, with exit 2 and nothing changed, when a record is missing or the
proposal is not merged.

Then, in order, each step skipping what is already gone and a failed step
printed while the later steps still run:

1. Bring the repository's checkout level with the merged commit by a
   fast-forward, when it is on the default branch with no change to a tracked
   file. Any other case is left with its reason.
2. Remove the delivery worktree, and the delivery branch while its tip is the
   tested commit (any tip under `--discard`). Any other tip is left.
3. For each member of the convoy, remove the worktree its record's `work_dir`
   names, whatever its tree holds, and delete the refs under
   `refs/weforge/parked/<member>/`. A path that git does not list as a worktree
   of the repository is left.
4. Remove the working directory whole when it is `weforge-build.<slug>.<n>`
   directly under the real path of the repository's `worktrees` directory; when
   it is inside the checkout, remove the untracked files under it and nothing
   tracked, printing each as a `report`.
5. Close the convoy when it is open. Then close the part with the reason
   `Merged as <commit>` when none of its tasks is open; when one is, record
   `weforge.close.merged_commit` and `weforge.close.merged_at` on the part and
   leave it open.

`--discard` is for a build given up, and needs a decision recorded on the
build's bead first. It needs only the build root: with no helper the convoy is
the root's `gc.input_convoy_id`, the part the parent of the convoy's first
member and the repository the rig's path, and what the helper would have
recorded is skipped as `gone:`. It skips the proof, withdraws an open proposal
(`removed: proposal`) before anything is removed, brings the checkout level with
the forge's head, removes the delivery branch at any tip, closes the convoy and
leaves the part and its tasks open (`left: part`), the part being the Mayor's.

## Output

On standard output, one line each:

```text
removed: <kind> <path or ref>
closed: <kind> <alias or id>
recorded: part <id> weforge.close.merged_commit
moved: <checkout> <old 12 hex>..<new 12 hex>
gone: <kind> <path or ref>
left: <kind> <path, ref or id>: <reason>
waiting: <path> for Gas City's last write
returned: <path> at <UTC>, its newest file written at <UTC>: <entries>
detached: <pid>
```

`gone:` is for a thing already absent, `left:` for a thing kept with its
reason, and `returned:` for a directory that came back, printed before it is
removed again. The kinds are `worktree`, `branch`, `forge-branch`, `parked-ref`,
`directory`, `working-directory`, `report`, `session`, `convoy`, `part`,
`proposal` and `checkout`. An item worktree's path and a convoy's or part's ID
are store text, so the output stays out of mail, patches and commit messages.

## Exit status

`0` done; `1` a command it ran failed, after every later step has run; `2` a
refusal or invalid arguments, before anything is changed.
