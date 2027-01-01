# A part is built in one worktree, by upstream's own shared lane

Date: 2027-01-01
Slug: native-pipeline
Home: weforge-method
Status: Derived in the city on 2027-01-01 from the feature's derivation brief, by Claude Opus 5.6. Not yet reviewed.

Sources: weforge-method at `fd106680`; Gas City at v1.5.1, which the city runs
with its own patches, and at v1.6.1 (`45fdc87c`); gascity-packs at `0b0d9625`,
the city's pin, and at `d2eca325`; the city's configuration and its record of
builds as they stood that day. A claim these sources do not establish is marked
unverified.

## Intent

The city turns an approved plan into merged work by a build: workers take the
part's tasks, other models review them, and publish merges the result. Anyone
who knows Gas City should recognize that flow, and the city should maintain as
little of its own in it as the job allows.

Most of it is upstream's already. The pack's own additions grew around one
choice: each task gets a worktree of its own, and a task that follows another
starts from that one's last commit. Upstream gives each task a worktree so that
tasks can run side by side. Ours cannot. A later task needs the earlier one's
code, and publish refuses a part whose tasks do not form a single chain. So the
city pays for separate worktrees and gets no parallel work from them. It pays
in a copied formula, a 119-line prompt that computes where each worktree
starts, a check of the whole chain at publish, a second worktree to deliver
from, a rebase that replays every commit, and a family of bugs in the joins
between tasks.

The record shows what this costs. The pack's continuation has run 142 builds to
an end: 81 merged, 48 were stopped and 13 failed. Of the 13 failures, 6 came at
publish because main had moved or conflicted, after every task had passed. The
record seldom says why a build was stopped, so this design claims nothing from
that number.

Upstream has a form for tasks that build on each other: the shared drain, which
runs one task at a time in one worktree and stops when a task fails. The
smallest change that solves the problem is to use it. This design does that,
removes what the old choice made necessary, and gives every remaining
difference its reason.

Taken for granted here, since the operator was not in the session: that a
part's tasks will go on depending on each other, as plans are written today;
that the unit the city reviews and merges is the part; and that the city stays
on Gas City's release line with a small series of patches.

## Decided and proposed

### Decided by the operator before this session

- **2026-11-17.** Upstream Gas City is the anchor, and native is the default.
  Where WeForge rebuilt something upstream has, it reverts, each revert
  reviewed first, because a rebuild can hold a part upstream lacks. Reason: a
  native mechanism can be counted on without maintaining it, and users who know
  upstream should meet no new mechanism for what it designs well.
- **2026-12-19.** Less internal machinery is better. New machinery is built
  only where what exists cannot carry the work, and the design says why.
- **2026-11-28, confirmed 2026-12-23 and 2027-01-01.** Only a real dependency
  stops work.
- **Every review is by a model of another family than the author's,** whatever
  shape the steps take.
- **2026-12-27** ([ADR 0075](../../adr/0075-whoever-finishes-a-piece-clears-it-on-their-word-and-nothing-guesses-what-is-finished.md)).
  Whoever finishes a piece of work clears it, on their word. Reason: the sweep
  that guessed what was finished removed things in use four times.

### Decided by the operator in this session

None. No question of theirs arose.

### Proposed by this design

1. The city follows gascity-packs' build pack with the Superpowers pipeline,
   and not Gas Town's Polecats and Refinery.
2. A part is built in one worktree, on one branch, by upstream's shared drain.
3. Publish is three steps of the build itself, and no longer a second workflow
   that a step of the build launches and waits for.
4. Main is joined by a merge, and a conflict with main is a review finding,
   mended and reviewed inside the build.
5. Gas City carries upstream's #7634 until the city takes a release that has
   it.
6. Every difference that stays is a row of the departures ledger.

## Design

### 1. Which upstream model the city follows

Upstream ships two. In Gas Town, each bead goes to a Polecat with a worktree
and a branch of its own, and a Refinery merges the branches into main one at a
time. In the build pack, a convoy of tasks is drained by a formula, reviewed as
a whole, and published.

**The city follows the build pack.** Three reasons, each enough to decide
against the Refinery today:

- The city's tasks are not separately fit for main. A plan cuts a part into
  tasks that depend on each other, and the review that counts for a merge reads
  the part.
- Publish merges only what a model of another family has read, at the tree that
  lands ([ADR 0069](../../adr/0069-the-forge-program-merges-only-reviewed-work.md)).
  For each bead alone that means a review, a full check and a proposal for
  every task.
- The Refinery merges by a direct push or through GitHub. The city delivers to
  Radicle as well.

Gas Town does have the better answer to one thing: small pieces reach main
sooner, and conflicts stay small (library record, 1). The city gets the same
effect by planning small parts. That is the plan's to do, and nothing here adds
a rule for it.

From Gas Town the city takes one idea and no code: **work in progress lives on
a branch.** The Witness salvages a dead Polecat's work by pushing its commits
to its branch. With the part's work on a branch from its first commit, nothing
needs salvaging.

### 2. One worktree and one branch for a part

A new formula, `superpowers-build-part`, in the Superpowers integration,
replaces `superpowers-build-from-convoy`. It extends the same upstream base,
`build-from-convoy-base`, and sets that base's own variable `drain_policy` to
`same-session`. The live city compiles upstream's `same-session` form of the
present formula today, its per-task reviews included.

**What the shared drain gives**, read in Gas City 1.5.1's source:

- It makes one task's workflow at a time, in the order of the tasks'
  dependencies, and passes over tasks already closed.
- When a task fails, it skips the rest and closes failed. Today each dependent
  task starts anyway and fails step by step on a missing worktree.
- It puts the worktree recorded on a task (`work_dir`) on every step of that
  task's workflow, and a pool session starts in the directory its step names.
- It groups a task's steps for one session, but a session receives only the
  steps routed to its own role. The author's session is therefore never handed
  a review, and reviews stay with another family.

**What it does not promise.** Upstream calls this policy "same-session", and
says to use it only where one shared worktree and conversation is wanted. We
want the worktree. The grouping works within one task's workflow, so the next
task may go to a new session. That is welcome, since a long part would
otherwise fill one session's context.

**Who makes the worktree.** Upstream's prompt for a shared task expects "an
existing shared worktree", and no step of upstream's makes one. That is the one
gap the pack fills. The build's first step, `prepare-convoy`, gets a prompt of
the pack's that does what upstream's prompt does, and then:

1. takes the default branch's head from `weforge-forge default-branch`;
2. runs upstream's `gc worktree ensure` for `<rig>/worktrees/<part>`, on the
   branch `<slug>-part-<n>`, from that head;
3. locks the worktree with the reason `piece <part>`, by which the part's clear
   already finds its folders;
4. records the path as `work_dir` on every task that is still open.

`gc worktree ensure` is in the city's release. Tried in a scratch repository on
2027-01-01, it made the worktree through a linked `worktrees` directory as the
rigs have, and returned the same worktree untouched when called again with a
new commit and an uncommitted file in it. So a second build of the same part
goes on in the same worktree, at the commit where the first one ended.

**Where a task starts.** Upstream's first step of a shared task,
`implement-item`, gets a copy with these additions:

- It records the task on the workflow root as `gc.source_anchor_id`, and the
  summary's path there too, since later steps and the gate read them from the
  root.
- On a task with no `weforge.worktree.base`, it requires a clean tree and
  records HEAD under that key.
- On a task that has one, an earlier build left the task unfinished. It keeps
  whatever lies after that base, uncommitted files included, at a ref under
  `refs/weforge/parked/<task>/`, as today, and then resets the branch to the
  base. The step that writes the failing test needs a tree in which the task is
  not done. To keep the earlier work instead, the Mayor removes the key from
  the task before slinging.
- It refuses to reset past the base of a task that has closed passed.

The reset can lose no other task's work, because nothing runs after a task that
failed. The first step changes no source, so running it again is harmless.

**A worker that dies.** The step it held goes back to ready, and the next
worker starts in the same worktree, where the commits and the uncommitted files
still are. Nothing moves, and nothing is removed until the part's clear.

### 3. Publish is part of the build

Today the build's last step launches a second workflow, writes a private file
to hand it its context, waits for hours for it to close, and copies its records
back. Upstream publishes from a stage of the build. The formula is ours, so the
steps can simply stand in it:

| Step | What it does |
| --- | --- |
| `publish-preflight` | Refuses a build that is not fit to publish: a failed drain, a missing review, a missing record. Reads the part and its slug from the convoy. |
| `publish-propose` | Joins main if it has moved, runs the project's checks and the secret scan, proposes the branch, and records the build's review on the proposal. |
| `publish` | Merges under the city's autonomy setting, confirms the merge, and clears the part. It keeps today's gate, `weforge-merged-check`, with one attempt. |

`publish` keeps the base's step name, so the workflow's outcome comes from the
same place as before. The three prompts are new files in the WeForge pack,
under `assets/workflows/publish-part/`, so that the texts older builds use stay
as they are. They carry over from today's prompts, unchanged in meaning: the
forge contract, the record of one merge attempt for each resume, the record of
the review, every refusal's park, and public text that names the slug and no
store ID. Every record goes on the build's own root.

What falls away:

- the handoff file, the helper's root and the copying between two roots;
- the wait, which needs a worker to hold its turn for hours;
- the check of the chain of worktrees, since there is one branch;
- the delivery worktree, since the branch can be proposed from where it is.

A parked publish step is blocked in place as now. The Mayor resumes it on one
root and not two.

### 4. Joining main

**By a merge, not a rebase.** A rebase replays each commit, can conflict at
each one, and gives every commit the reviewers read a new name. A merge
conflicts once, and the reviewed commits land as they were reviewed. It also
follows the rule for branches here, that a pushed branch only moves forward.
The forge's gate compares the change a proposal brings and not its commits, so
a clean merge keeps the review valid. Taking main's changes into the branch and
then landing the branch is established practice (library record, 2).

**A conflict is a finding.** The reviewer of the whole part tests whether the
branch merges with main's present head, by `git merge-tree`, which changes
nothing. If it does not, that is a required finding. The fix step, which is the
implementer's, merges main into the branch and resolves it, and the next round
reviews the joined tree. So a model of another family reads the resolution, and
the loop that already exists does the work.

**Main can still move between the review and publish.** `publish-propose` then
merges it in. If that conflicts, it aborts the merge and parks. The Mayor stops
the build and slings the same convoy again: every task is closed, so the build
goes straight to the review, which finds the conflict. Three builds on record
ran that way, with no task left to do, and merged within 1.2 to 1.6 hours.

### 5. The task is the measure of its steps

Twice on 2026-12-31 a worker on a large task made one small test pass and
closed the step, and the build would have failed on it. The steps read as one
test and one change. Two sentences mend this in prompts the pack already
copies:

- `implement-change` ends when every requirement of the task and every case its
  Verify paragraph names is met. Until then the worker goes on, with a failing
  test before each further change.
- `verify-test-passes` goes on with the implementation itself where a
  requirement is unmet and nothing blocks it, and does not record a failure.

### 6. What Gas City needs first

On 1.5.1, a task whose review failed in one round and passed in a later one
still closes its workflow as failed. Today that costs a failed drain at the
end. Under the shared drain it would skip every task after it. Upstream fixed
it in #7634, which is in 1.6.0 and not in 1.5.3. The change to the source is
small and passes `git apply --check` on plain 1.5.1. The pack carries it in
its patch series, and the shared lane is not used before it runs.

The design is read against 1.5.1, which the city runs, and was checked against
1.6.1: the drain treats shared tasks, recorded worktrees and session groups the
same way in both. When the city takes 1.6, this patch goes, and so does
`gc weforge-method stop`, in favor of upstream's run cancel (#7944). Taking 1.6
brings a store migration that cannot be undone. It has its own work item, and
nothing here waits for it.

### 7. What stays, and why

Each of these becomes a row of the ledger, or is one already.

| What departs | Reason it stays | What ends it |
| --- | --- | --- |
| A build formula that starts from a convoy and fills in Superpowers' stages | The city plans before the build, and no pack ships this entry for Superpowers | Upstream taking the contribution already staged |
| `prepare-convoy` makes the part's worktree | Upstream's shared task expects a worktree that no step makes | An upstream step that makes it |
| Publish goes through the forge contract, records the review and merges | Upstream's stops at a pull request on GitHub, and the autonomy settings are ours | A forge adapter upstream, with a merge step |
| The pack's copies of Superpowers' and the worker role's prompts | Each mends a fault that stopped builds, and the integration's README gives the reason for each | Upstream taking each mend |
| A step parks on a failure outside the code | Upstream's steps can only pass or fail, and a fail costs the whole build | Upstream's role parking such a step |
| `derive` writes upstream's three planning files from the approved plan, then runs upstream's own script | The plan is approved in the repository before any bead exists, and may span several repositories | An upstream reader of an approved plan |
| The Mayor does not use the `gc.mayor` skill | It is a second planning flow for the same work, without our approval of a spec and its outside review, or parts in several repositories. Our flow uses its script, its files and its sling | The two flows becoming one upstream |
| The hand's command makes its worktree | See the next section | `gc session new` making a worktree on a named branch |
| `gc weforge-method stop` | 1.5.1 leaves a canceled build's item workflows open | The release with #7944 |
| Gas City with #7634 | Section 6 | The release with #7634 |

### 8. The findings sent here

| Finding | Answer |
| --- | --- |
| Who removes a dead worker's worktree, and is its work salvaged? | Nobody needs to. The worktree is the part's, the work is on its branch, and the part's clear removes it. |
| How does the work of a pool worker closed at a boot come back? | Upstream returns it. In 1.5.1 the store can refuse that return for a step a dead session still holds. Upstream mended its orphan sweep for this in 1.6.0 (#8717). Until then the Mayor frees the step with `bd reclaim`, as now. The cure is the release, and the pack adds nothing. |
| Should pool workers wake fresh? | The setting stays unset. The packs the city runs ship no wake mode, a worker that ends after its work is replaced by a new session anyway, and no harm from a resumed one is on record. |
| Is our Mayor's flow a rebuild of `gc.mayor`? | In part, and it already uses that skill's working parts. It stays, for the reason in section 7. |
| Could `pre_start` make the hand's worktree? | No. A hand's repository need not be its rig's, and the command refuses a wrong path or branch at once, in words, where a failed `pre_start` shows only as a session that does not start. |
| Build artifacts put store IDs in the repository | It no longer happens. `derive` keeps a build's files outside the repository, and publish commits no report ([ADR 0078](../../adr/0078-the-proposal-holds-the-delivery-s-report-and-its-text-names-no-store-id.md)). Closed with no change. |
| A worker ends a large task after its first piece | Section 5. |
| A recovered review still closes its task as failed | Section 6. |
| The fix step's commit rests on a prompt alone | The reviewer now treats an uncommitted change in the part's worktree as a required finding, and `publish-propose` refuses an unclean tree. Two readers see what one prompt asked for. |
| An owner's rebase or squash on Radicle leaves the proposal open | Stays parked. It arises only where the owner merges by hand in a way the forge does not record, and the Mayor can clear such a part on their word. |
| Empty directories under the worktrees root are never swept | Gone with the old sweep, which less-code removes. |
| `prune-branches` | Upstream's order prunes only branches named `gc/*`, and no repository of the city has one. It stays as shipped. The clear removes a part's branch. |
| How a build runs inside a part, and the stacked worktree | This design. |
| The stall timeout for a worker stuck before it claims, left here by native-watch | Stays unset. It applies to every agent of the city, the Mayor included, and no case is on record that needs it. The request for a setting per agent stands. |

### 9. Where this meets superpowers-current

That change owns Superpowers' text and the review prompts. This one fixes what
they can rely on: one branch for a part, and for each task a recorded base with
the task's commits after it. That is the pair of commits a reviewer is given.
If one task reviewer replaces the two, only the review's formula and prompts
change, and this flow does not.

Two recent builds were stopped because their reviews went on, round after
round, with ever rarer findings. That is a matter of what the reviewer is
asked, so it is superpowers-current's. Nothing here bounds the rounds.

## Tests

What proves it works:

- The formula compiles to the steps and order of sections 2 and 3, in this
  repository's tests, and keeps every step name the base defines.
- The copies differ from upstream's files only as recorded, which the existing
  digest tests cover.
- The programs that read a build (the watcher, the wait for a merge, the queue
  and the clear) are tested with a build whose publish records are on its own
  root, beside the old form with a helper.
- Gas City's own tests for #7634 run with the series.
- **The proof, in the live city.** First, one small real part. Then a part of
  at least three tasks in which a worker is ended in the middle of a task with
  uncommitted work in the tree. It passes when the next worker goes on from
  that work, each review's record names a model of another family than the
  author's, the part merges, and the clear leaves nothing. On a scratch part:
  a task that fails, whose followers are skipped and whose second sling starts
  clean with the earlier work parked, and a conflict with main that the review
  finds and the fix step mends.

No test may fix a prompt's wording.

## The records

- **A new ADR,** at the next free number when it is written (an open proposal
  holds 0080): a part is built in one worktree on one branch by
  upstream's shared drain, publishes inside its build, and joins main by a
  merge. It amends ADR 0018 (the copied `do-work`, the publish helper and its
  pointers), ADR 0022 (the stacked worktree as glue to keep) and ADR 0023
  (`skip_remaining`, which that record set aside because only the shared drain
  reads it).
- **The departures ledger:** the rows of section 7, and the sentence that
  leaves a worktree's salvage to this design, replaced by its answer.
- **The reference, the integration's README and the Mayor's prompt** say the
  new flow where they describe the old.

## The parts, in order

Both are weforge-method's.

**Part 1: the new lane, beside the old.** #7634 in the patch series; the
formula `superpowers-build-part` with its prompts; the two sentences of
section 5 and the two review findings (a conflict with main, an uncommitted
change); the readers of a build's records taking both forms; the ADR and the
ledger's rows. It waits for less-code's removal of the old close and watch
programs, so that no reader is changed that is about to go. Its delivery
includes a rebuild of Gas City and ends with the proof. No other build has to
stop for it: the Mayor names the new formula for the proof's parts alone.

**Part 2: the old lane goes.** It waits for part 1's proof and for the last
build slung on the old formula to end. The Mayor's prompt names the new
formula. Removed:

| What | Lines |
| --- | --- |
| The copied `do-work` formula, its stacked-worktree prompt and its test | 242 |
| The copied `publish` formula and its three prompts | 504 |
| The two pointers that launch and wait for it | 258 |
| The old continuation, the copied formula for a separate task and its first prompt | 211 |

With them go the clear's handling of rebased deliveries, the readers' branch
for a helper's root, `stop`'s case for a helper, and the wording about stacked
worktrees in the review prompts. The doctor check that looks for the pack's
publish helper looks for the new steps instead. What part 1 adds in formulas
and prompts is to be less than half of these 1,215 lines.

One of the two pointers serves `superpowers-build`, upstream's whole factory,
which the city does not run. It goes without a replacement.

## Completion

- Every build the city slings runs on `superpowers-build-part`, and the proof
  has passed.
- The old lane's files are gone, and no program or prompt names them.
- Each difference between the city's flow and upstream's is a row of the ledger
  with a reason and an end, and each finding of section 8 is closed or parked
  with its answer.

## Answered from silence

All are the designer's.

1. **The shared drain, where upstream's default is the separate one.** Both are
   upstream's own policies. The option not taken, upstream's default unchanged,
   would let tasks run in parallel, but it starts each from main and no step
   joins them.
2. **A new formula beside the old, and not a change in place.** In place would
   need no second name. It would also make the first ordinary build the proof,
   with no way back but a revert.
3. **The branch is `<slug>-part-<n>`.** It is public, so it carries no store
   ID.
4. **An unfinished task starts again from its base, with its earlier work
   parked.** Going on from what is there would save work that was good. It
   would also give the test-first steps a tree where the test already passes.
5. **Main is merged in, and not rebased onto.** A rebase gives a straight
   history. Main already holds merges of this kind.
6. **The conflict is mended in the review loop.** A step of its own before the
   review would find it one round sooner, at the cost of another step and
   another prompt.
7. **Publish stands in the build.** A separate workflow could be launched
   alone. Nothing launches it so.
8. **#7634 is carried, and the city's move to 1.6 is not awaited.** Waiting
   would save one patch and tie this design to a store migration.
9. **Wake mode and the stall timeout stay as shipped.** Gas Town sets its
   agents fresh, and some engineers would follow it.
10. **The pointer for `superpowers-build` is removed.** Keeping it would cover
    a factory the city might run one day.
11. **Two parts.** One would be shorter, but it could not both prove the new
    lane and remove the old while older builds run.

## Non-goals

- Running a part's tasks in parallel.
- A merge queue, a patrol agent, or any program that watches builds.
- Superpowers' own text, and how many rounds a review may take.
- Taking Gas City 1.6.
- How large a plan makes its parts.

## Constraints

- A build running when either part lands still finishes. The old formula,
  helper and prompts stay until the last old build has ended.
- Publish alone merges a build's work, after the project's checks and a review
  by another family, and the autonomy settings keep their meaning.
- No age, name or timer decides that work is finished. No worktree with
  uncommitted work is removed or reset before that work is kept at a ref.
- Each claim stays traceable to its session, on the step that session held.

## Library

Need: when successive pieces of one change depend on each other, whether to
keep them apart or on one branch, and how that branch should take in a moving
main. The library was read, and two passages are cited. They are in
`pentaxis93-library: citations/weforge-method/2027-01-01-native-pipeline-design.md`.
The record lists no corrections to the catalogue.

## For the operator

None.

## Unverified repository claims (for the plan)

- #7634 applies on top of the city's patch series; it was checked against plain
  1.5.1 only.
- A formula in the integration can name prompts and the merge check that ship
  in the WeForge pack by `../assets/…`, as it names gascity's now.
- A build's own steps are compiled with their prompts when it is slung, so that
  a later change of the formula does not reach it. The helper of an old build
  is made only at its publish, which is why its files must stay.
- A pool session for a step with `work_dir` starts in that directory for every
  role of the review, on all three harnesses.
- The artifact checks read a shared task's summary path from the workflow root,
  as they do for a separate task.
- No reader outside this repository depends on the publish helper's root.
- less-code's removal covers the old close, watch and wake readers of the
  helper's records.

## Mid-session asks

None

## Left to the plan

- The exact flags of `gc worktree ensure` beyond those named, its owner and
  generation among them.
- Which of today's publish sentences the three new prompts keep.
- How each reader recognizes a build whose records are on its own root.
- The parts chosen for the proof, which are the Mayor's to name.
