# Remove what a feature's merged work left

Remove what a feature left behind once its work is merged: a hand's session,
the assignment of its beads, its worktree and branches, a build's convoy, the
files and processes no entry names, and, once the feature is closed, its
scratch. A close removes only what it can prove
is merged or empty, lists what it leaves and why, and removes work that will
never merge only on a decision someone recorded. Its inverse is
`gc weforge-method hand`.

```sh
gc weforge-method close hand <rig> <slug> [--proposal <id>] [--discard]
gc weforge-method close hand city <slug> --repo <path> [--proposal <id>] [--discard]
gc weforge-method close build <build root> [--rig <rig>] [--discard]
gc weforge-method close sweep [--dry-run]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

## close hand

`<rig>`, `city`, `<slug>` and `--repo` are `gc weforge-method hand`'s, and
resolve to the same repository, worktree and session alias. The work is merged
when the branch's tip is an ancestor of the forge's default branch's head
(`weforge-forge default-branch`), or when `--proposal <id>` reads merged
(`weforge-forge state <id> --fetch`: `status` merged and a full `merged_commit`)
and the head it merged at is the tip or descends from it, whatever that head's
checks did; the fetch brings that head into the repository first, so that an
owner's own revision is there to be held. A branch with no commit past the head
counts as merged. When the local branch is gone, as after a run that failed
part-way, the proof is of the forge branch's tip, by the same rule. With neither
branch there is nothing to prove.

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
   child makes its own session, waits for its parent to exit and then runs
   the same command again from the city, writing to
   `<city>/.gc/runtime/packs/weforge-method/close-hand-<slug>.log`. That run
   starts without `GC_SESSION_ID`, `GC_SESSION_NAME`, `GC_ALIAS`, `GC_AGENT`
   and `GC_DIR`, so that it is no session's process: Gas City's sweep of the
   process table ends a process started with a closed session's
   `GC_SESSION_ID` as that session's orphan, which would end the close
   before it reached the branches. It proves again before it removes, as any
   close from the city does; under `--discard` it runs without `--proposal`,
   which step 1 has already withdrawn. Every step runs its calls from the city, which
   the close does not remove, wherever the command was run.

   No one reads that run's log, so where it does not finish it mails the Mayor
   (`gc mail send mayor --notify --from controller`): when it was refused or
   stopped on a failure, had a step fail, or left the hand's beads, its
   worktree's directory, its branch or its forge branch in place; and when the
   child could not start it. The mail names the hand, which of these it was,
   the log and the command that finishes the close, with its `--repo` (which
   the close makes absolute at its start, resolving it where it has a `..`),
   `--proposal` or `--discard`, quoted for a shell, and none of the run's
   lines. A mail that cannot be sent is said in the log. A run that is killed
   mails nothing: what it leaves is for the sweep, which the `left-behind`
   doctor check reads.
3. Release the hand's beads, once the session is closed or gone. When the
   session did not close, it prints `left: beads of <alias>, its session
   did not close` and releases nothing, since a live hand may still be
   working its bead. Otherwise, in the rig's scope and then the city's (a
   hand at `city` has the city's alone), it lists the beads assigned to the
   alias, open or in progress, and releases each in one write while the
   alias still holds it: `gc bd update <id> --status open --assignee ''
   --if-assignee <alias> --if-status <its status>`, which also removes the
   bead's routes (`gc.routed_to`, `gc.run_target`), the claim's work
   metadata (`gc.work_branch`, `gc.work_dir`, `gc.session_id`,
   `gc.session_name`, `gc.claimed_at`, `gc.continuation_group`,
   `gc.session_affinity`), and exits 13, writing nothing, when the alias no
   longer holds it. It prints `released: bead <id>` for each bead released,
   and `left: bead <id> held by another` for one whose lease no longer
   held, which it changes no further. It runs under `--discard` too, since
   a discarded hand holds nothing either. Upstream's close leaves a bead
   assigned to a closed session's alias, and its orphan sweep keeps a bead
   in progress that a hand claimed, so after a deliberate close a bead
   would name a hand that no longer exists. Gas City routes an open,
   unassigned bead that keeps a work branch and the claiming session's id
   or name back to that session's agent, which for a hand's bead is the
   hand agent, to which nothing is ever routed; removing them in the
   release's own write leaves no moment at which the bead could be routed.
   A bead that stays assigned would have the wake's sweep report a hand
   closed on purpose as gone.
   In a city whose `capacity.toml` has the new shape it then removes the
   alias's entry from `hands.json`, the record of the hand's kind that
   `gc weforge-method hand` wrote, and prints `released: kind record` where
   it removed one.
4. Remove the worktree. Then, when the close closed a session, released a
   bead or removed the worktree, look again every 5 seconds for
   `WEFORGE_CLOSE_LOOK_AGAIN` seconds (default 150), because Gas City
   writes into a session's directory after the session closes and may
   start a session under the alias again. A directory that comes back
   holding nothing but litter is removed again; one holding anything else
   is left. A session open again under the alias is closed, printing
   `returned: session <alias> at <UTC>` and `closed: session <alias>`, and
   the alias's beads are released again as in step 3. Last, whatever the
   seconds, each bead the close released is read again: one that is open
   and unassigned and carries any key step 3 removes is cleared by `gc bd
   update <id> --if-assignee '' --if-status open` with the same removals
   and printed `unrouted: bead <id>`, and one that someone holds now is
   `left: bead <id> held by another`.
5. Delete the local branch when its tip is the commit proved merged (any tip
   under `--discard`), and its remote-tracking refs. Any other tip is left.
6. Delete the forge's branch of the slug with `weforge-forge delete-ref`,
   leased to its head, when that head is the commit proved merged or an
   ancestor of the default branch's head (any head under `--discard`). Any
   other head is left.
7. Bring the repository's main checkout level with the default branch's head
   by a fast-forward, when it is on that branch with no change to a tracked
   file and no commit past the head. Any other case is left with its reason
   (`it has commits past <12 hex>` for a local commit the forge lacks).

`--discard` skips the proof and removes the branches at any tip. It is for work
that will never merge, and it needs a decision recorded on the feature's bead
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
`weforge-forge state <proposal> --fetch` reads `merged` with a full
`merged_commit`, as the merged check reads it: whatever head the proposal
merged at, whatever its checks did. The fetch brings the merged head into the
repository before the proof; `--discard` proves nothing and reads `state`
without it. At a merge no branch of the proposal is deleted on Radicle, since a
patch's branch is the patch's; on a forge whose `state` names a proposal's
branch, as GitHub's does, step 3 removes it. An owner who pushed a commit to the proposal, or
merged over a check, closes the build as the factory's merge does. The command
refuses, with exit 2 and nothing changed, when a record is missing or the
proposal is not merged.

A build whose publish ended at `proposed` (the helper root records
`gc.build.publish_reason=proposed`) is not refused while its proposal is open;
it waits for its owner. Before it reads the forge, and never under `--discard`,
the close writes the wait's record on the part (`weforge.wait.*`: the proposal,
the repository, the time, the build and the tested commit among the heads),
each key only where the part holds none, so that a record a hand wrote first
keeps its time and its heads. An open proposal then ends the command with
`waits: part <part>: proposal <id>`, exit 0, and nothing removed: the record is
all a build that waits leaves. Run again, it writes nothing more and says the
same. A part already closed that holds no record gets none: its wait has ended,
and a build's root closing late does not start it again. A merged proposal goes
on to the steps below, and the record stays for the patrol. A forge that cannot be read fails the command as it always has, with
the record left standing. A build that did not record `proposed` writes no
record, and an open proposal there is refused as above.

Then, in order, each step skipping what is already gone and a failed step
printed while the later steps still run:

1. Bring the repository's checkout level with the merged commit by a
   fast-forward, when it is on the default branch with no change to a tracked
   file. A checkout already past the merged commit holds it and is level, and
   nothing is said. Any other case is left with its reason. Where the forge's
   default branch does not hold the merged commit the checkout is left with
   `the default branch does not hold the merge`, so that it never moves past
   the default branch. Under `--discard` or with no proposal recorded the
   target is the forge's head instead, and a checkout past it is left with `it
   has commits past <12 hex>`.
2. At a merge, prove the work and record the merge, before anything is
   removed; a failure here removes nothing. The factory's heads are the part's
   `weforge.wait.heads`, else the tested commit alone, and the newest is the
   last. A commit is proven when the merged head holds it (is that commit or descends
   from it) or the default branch's head does. Where neither the tested commit
   nor the newest head is proven, the owner replaced the history: the close
   writes the ref `refs/weforge/replaced/<part>` at the newest head, records it
   as `weforge.close.replaced` on the part, and prints `kept: ref
   refs/weforge/replaced/<part>`. The ref is the Mayor's to delete once the
   work in it is settled; no close or sweep deletes it. The close then records
   the merge on the part: `weforge.close.merged_commit`, `weforge.close.merged_at`,
   `weforge.close.merged_head` and `weforge.close.as_tested`, which is `pushed`
   where the merged head is none of the heads, otherwise `moved` where the
   merge's tree is not the merged head's, `yes` where it is, and `unread` where
   the default branch does not hold the merged commit. The merge's tree is read
   from the oldest commit on the default branch's first-parent line that holds
   the merged commit. A key already there is not written again.
3. Remove the delivery worktree, and the delivery branch while its tip is the
   tested commit (any tip under `--discard`). Any other tip is left. At a merge,
   where `state` names the proposal's `branch`, read `weforge-forge branches`:
   where it lists the branch at the merged head, delete it with `delete-ref`
   leased to that head, printing `removed: forge-branch <branch>`
   (`would-remove:` in a dry run); not listed is `gone:`, and another head, or a
   refused lease, is `left:` with the reason. `close sweep` takes the same step
   for a build it closes, reading `state` of the proposal the helper root
   records.
4. For each member of the convoy, remove the worktree its record's `work_dir`
   names, whatever its tree holds, and delete the refs under
   `refs/weforge/parked/<member>/`. A path that git does not list as a worktree
   of the repository is left. A convoy whose status cannot be read and whose
   bead the rig's store does not hold is `gone`; any other failure on the convoy
   is printed as `close build: convoy <convoy> of part <part>: <reason>`.
5. Remove the working directory whole when it is `weforge-build.<slug>.<n>`
   directly under the real path of the repository's `worktrees` directory; when
   it is inside the checkout, remove the untracked files under it and nothing
   tracked, printing each as a `report`.
6. Close the convoy when it is open. Then close the part with the reason
   `Merged as <commit>` when none of its tasks is open and the merged head
   holds the newest head or none of the heads (the ref keeps that work). Where
   a task is open, or the merged head holds an earlier head and not the newest
   (a round's work the merge does not hold), the part is left open with the
   merge recorded, and the close prints `recorded: part <part>
   weforge.close.merged_commit`.

A worktree or working directory that an open session works in, or that an open
task names (`work_dir` of an open bead in the rig's store or the city's), is not
removed: it is left with `left: <path>: an open session names it` or `an open
task names it`, and so is its delivery branch. The session the close runs in
(`GC_SESSION_ID`, or `GC_ALIAS`) and the build's own beads, its root, its helper
root, their steps and the convoy's members, guard nothing, so that the build's
own pointer closes what it always closed.

`--discard` is for a build given up, and needs a decision recorded on the
build's bead first. It needs only the build root: with no helper the convoy is
the root's `gc.input_convoy_id`, the part the parent of the convoy's first
member and the repository the rig's path, and what the helper would have
recorded is skipped as `gone:`. It skips the proof, withdraws an open proposal
(`removed: proposal`) before anything is removed, brings the checkout level with
the forge's head, removes the delivery branch at any tip, closes the convoy and
leaves the part and its tasks open (`left: part`), the part being the Mayor's.

## close sweep

The sweep is for what merged work already left on the machine. It reads the
city's rigs, open sessions and open beads, each repository's default branch and
branches on the forge (`weforge-forge default-branch`, `branches`), and each
worktrees directory by its real path: every rig's `worktrees` and the city's
`.gc/worktrees`, which also holds the worktrees of repositories that are not
rigs. A read it needs that fails is exit 1 before anything is changed.

Then, in order, each step by the rule of `close build` or `close hand`, skipping
what an earlier step handled:

1. For every build in a rig's store whose helper root records
   `gc.build.publish_status=published` and `weforge.forge.merge.merged_commit`,
   the steps of `close build`: its item worktrees and parked refs whatever they
   hold, the delivery worktree and its branch, the copies of it that an older
   publish moved aside (worktrees and branches named `publish-<helper root id>`
   and a suffix set apart by `-`, `.` or `_`), the working directory or the
   untracked reports under an artifact root inside the checkout, the convoy and
   the part. The confirmed merge is the proof of the work in them; it is not
   proof that no one is using them, so a worktree or working directory an open
   session or an open task names is left, as below.
2. An item worktree whose task is closed and whose part records a merge
   (`weforge.close.merged_commit`, or a close reason `Merged as <commit>`),
   where the build is no longer in the store, with the refs under
   `refs/weforge/parked/<task>/`. A part that carries the wait's record
   (`weforge.wait.proposal`) is not taken for a merged one: its tasks'
   worktrees stay.
3. `gc convoy --rig <rig> check`, which closes the convoys whose children are
   all closed, and each open part that records a merge and has no open bead
   beneath it. A part that carries the wait's record is not closed, whatever
   else it records; it is the Mayor's, and closes once the Mayor has removed
   the record.
4. A hand's worktree, `weforge-method.<slug>`, whose session is closed, whose
   branch's tip is on the default branch and which holds that tip and no change
   to a tracked file or untracked file but a session's litter, with the branch.
5. Any other worktree under a worktrees directory that is clean in the same
   sense and whose head is on the default branch.
6. A local branch no worktree holds whose tip is on the default branch.
7. A branch on the forge whose head is on the default branch, removed with
   `weforge-forge delete-ref` leased to its head. A branch that a build's close
   has dealt with in this run is not taken up again.
8. A directory under a worktrees directory that holds nothing but litter, or
   nothing at all and is the target of no repository's `worktrees` link. Any
   other directory git does not list is `left:` with its reason.
9. The store processes of a scope that `.gc/scope-ownership.json` names and that
   is neither the city nor a rig: what restarts the store server (`bd
   db-proxy-child --root <root>/.beads/dolt`, `gc
   __gc-managed-dolt-scope-watchdog <root>/.gc/runtime/packs/dolt/...`) gets
   `SIGTERM` first, then the server (`dolt sql-server --config ...`). A
   process that stopped after the table was read is `gone:`. The process table
   is `/proc`, or the directory `WEFORGE_CLOSE_PROC` names.
10. The pack cache, with `gc import prune --apply` under its own seven-day guard.
11. Each rig's checkout, brought level with the forge's head as `close build`
    does, and the litter's exclusion appended once to each rig's repository and
    the city's `info/exclude`.
12. What a closed feature keeps under the environment's scratch directory: each
    file or directory directly under it whose name is a feature's slug, or the
    slug followed by `-` or `.` and anything else, where every epic carrying
    that slug with no parent, in the city's scope and in each rig's, is closed.
    A slug is a label of two words or more in kebab case, lowercase letters
    and digits joined by single hyphens, so neither `member:<repository>` nor
    a one-word label such as `archive` is one; a label of that shape on an
    epic is taken for the slug it is by the loop's convention (`weforge-method.loop`), so an
    environment's own directory on scratch takes a one-word name. The slug is
    live, and owns its entries without removing them, while any bead of any
    type carrying it is open, in progress or blocked, and while a hand session
    open under `weforge-method.<slug>` names it. The longest slug that matches
    owns the entry, so `old-feature-two-notes` is `old-feature-two`'s and not
    `old-feature`'s. An entry no slug owns, or whose slug is live, is not the
    sweep's and is not named.
13. A closed feature's publish evidence: each directory of
    `<city>/.gc/runtime/packs/weforge-method/evidence/` named by a feature's
    slug, where the feature is closed and no longer live by step 12's rule, and
    no open bead records a file inside it as its
    `weforge.publish.evidence_path`, no session or task works in it and no
    process uses it. The text a delivered feature keeps is the one `push`
    committed under `docs/evidence/`.

The scratch directory is the `scratch` key of the environment's workspace
configuration, `.config/weforge/workspace.toml` under the home that the running
account's passwd entry names (never `HOME`, which a check's or an order's
environment replaces with the city), or the file `WEFORGE_WORKSPACE_SETTINGS`
names, an absolute path, where it is set. With no file or no key, step 12 reads
nothing. A file that cannot be read or breaks the format fails the sweep, with
`close sweep: scratch: <reason>`, after every other step has run.

Step 12 is the scratch rule's other half. What work writes outside its
worktree, a build's cache, a trial's copies or a measurement's readings, goes
in the scratch directory under its feature's slug, in `<slug>/` or an entry
whose name begins `<slug>-` or `<slug>.`, and nowhere at its top under another
name. Work with no epic, such as a finding a hand carries alone, keeps its
scratch under the hand's slug, which the sweep leaves while the hand is open,
and the hand removes it before its close. While a feature is open, what it
keeps there is its own to trim: the share is shared and has a size, and the
wake's doctor run mails the Mayor when it is 70 percent full.

It never removes a worktree or a feature's scratch that an open session names
(`gc session list`: its `work_dir` or its `worker_dir`, the directory its
process works in) or an open bead names by `work_dir` or, where a session
claimed it, `gc.work_dir`, or that a running process works in, or anything
holding a commit the default branch lacks, and says so with `left:`. A session
or bead names a worktree when its directory is the worktree or lies inside it.
A process works in a path when its working directory, its program, a file it
holds open or an absolute path among its arguments is that path or lies inside
it (the process table is `/proc`, or the directory `WEFORGE_CLOSE_PROC` names).

A sweep runs for minutes, and a hand may start meanwhile. So just before it
removes a worktree or a directory under a worktrees directory it looks again,
reading the sessions and the open beads of the city and of the rig anew, and
leaves one that a session or a bead now names; one that a process works in
(`a process works in it`); a worktree made since the sweep began (`it was made
during this sweep`); a directory with no `.git` changed since then, and a
closed hand's worktree, another worktree or a directory that no longer holds
what it was judged by (`it changed during this sweep`). What it cannot read
again it leaves, and that step fails. One another removed meanwhile is `gone:`;
in a confirmed build's own steps it is `left:` as `it is gone`, and the next
sweep finishes the build.

Before a worktree or directory named as a hand's, outside a confirmed build's
own steps, it also takes, in a city whose `capacity.toml` holds `[policy]`, the
locks `gc weforge-method hand` holds while it makes the worktree and starts the session, the city's hand of that
name and the rig's, and holds them through the removal. A lock still held after
30 seconds, as by a close watching its hand, leaves the worktree or directory
(`its hand is starting or closing`); one that cannot be taken at all leaves it
too (`its start lock could not be taken`), and that step fails. A dry run takes
no lock and reads the sessions and beads once.

It lists as `left:` a local
branch, a forge branch and a worktree holding unmerged work, a checkout it
cannot bring level, a directory under a worktrees directory that holds more
than litter, and each untracked file in a rig's checkout that no build names,
by its helper root's working directory or by a close of this run
(`left: report <path>: no build names it`). The item worktrees of a build
whose merge is confirmed are the one exception to the rule on unmerged commits:
a delivery rebased onto a moved target leaves their own commits off the default
branch, and the confirmed merge is their proof.

It deletes no ref under `refs/weforge/replaced/`: such a ref keeps the work of
history an owner's merge replaced (see `close build`), and the Mayor deletes it.

`--dry-run` prints `would-remove:`, `would-close:`, `would-record:` and
`would-move:` in place of `removed:`, `closed:`, `recorded:` and `moved:`, and
`untracked: <checkout> <path>` for a session's litter that shows in a checkout,
and changes nothing. A checkout behind its forge, which it could fast-forward,
prints `left: checkout <repo>: behind <forge's head 12 hex>`; one it could not
move prints its reason, as in an acting run. It leaves Gas City's convoy check out, which has
no mode that only reads. The `left-behind` doctor check runs it.

With `WEFORGE_CLOSE_WITHIN=<seconds>`, the sweep is bounded: it prints
`reading: <what>` on standard error as it begins each step and each build,
cuts at that time each read it makes of a store directly, and once the time
has run out stops with `close sweep: out of time after <seconds>s, reading
<what>` and exit 1, its outcome unknown. A read through `gc`, which it makes
where it cannot reach a store directly, and its other calls are not cut: a
caller bounds those with its own timeout, as the `left-behind` check does.

## Output

On standard output, one line each:

```text
removed: <kind> <path or ref>
closed: <kind> <alias or id>
released: bead <id>
unrouted: bead <id>
recorded: part <id> weforge.close.merged_commit
recorded: exclude <path>
moved: <checkout> <old 12 hex>..<new 12 hex>
gone: <kind> <path or ref>
left: <kind> <path, ref or id>: <reason>
kept: ref <ref>
waiting: <path> for Gas City's last write
waits: part <id>: proposal <id>
returned: <path> at <UTC>, its newest file written at <UTC>: <entries>
returned: session <alias> at <UTC>
detached: <pid>
would-remove: <kind> <path or ref>
would-close: <kind> <id>
would-record: part <id> weforge.close.merged_commit
would-move: <checkout> <old 12 hex>..<new 12 hex>
untracked: <checkout> <path>
```

`gone:` is for a thing already absent, `left:` for a thing kept with its
reason, `kept:` for history a ref keeps, and `returned:` for a directory or a session that came back, printed
before it is removed or closed again. The kinds are `worktree`, `branch`,
`forge-branch`, `parked-ref`,
`directory`, `working-directory`, `report`, `session`, `convoy`, `part`,
`proposal`, `checkout`, `store-process`, `pack-clone`, `exclude` and
`scratch`. An item worktree's path and a convoy's or part's ID
are store text, so the output stays out of mail, patches and commit messages.

## Exit status

`0` done; `1` a command it ran failed, after every later step has run; `2` a
refusal or invalid arguments, before anything is changed.
