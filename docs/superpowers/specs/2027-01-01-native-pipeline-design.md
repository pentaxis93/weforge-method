# A part is built in one worktree, by upstream's own shared lane

Date: 2027-01-01
Slug: native-pipeline
Home: weforge-method
Status: Derived in the city on 2027-01-01 from the feature's derivation brief, by Claude Opus 5.6.
Reviewed on 2027-01-01 by gpt-6.2-sol and revised to that review.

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
runs one task at a time and stops when a task fails. The build formula the city
runs already carries it, behind a setting the city has never turned on. The
smallest change that solves the problem is to turn it on, give it the one
worktree it expects, and remove what the old choice made necessary. This design
does that, and gives every remaining difference its reason.

A smaller change was weighed: keep a worktree for each task and mend only
publish, so that it joins main by a merge. It would answer the six failures and
keep everything that caused them, the chain, its check and the second worktree,
to be maintained from then on.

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
2. A part is built in one worktree, on one branch, by upstream's shared drain,
   through the build formula the city already runs.
3. Main is joined by a merge, and a conflict with main is a review finding,
   mended and reviewed inside the build.
4. Once that is proven, publish becomes steps of the build itself, and no
   longer a second workflow that a step of the build launches and waits for.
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

The formula stays `superpowers-build-from-convoy`. It already holds both of
upstream's drains, chosen by upstream's own variable `drain_policy`: `separate`,
its default, and `same-session`. The live city compiles the second today, its
per-task reviews included. The Mayor slings the proof's parts with
`drain_policy=same-session`; when they have passed, that becomes the default,
and later the only choice. No second formula is made.

**What the shared drain gives**, read in Gas City 1.5.1's source:

- It takes the part's open tasks as the build starts, in the order of their
  blocking dependencies, and makes one task's workflow at a time. Tasks already
  closed are left out, however they closed.
- When a task fails, it skips the rest and closes failed. Today each later task
  starts anyway and fails step by step on a missing worktree.
- It copies the worktree recorded on a task (`work_dir`) to every step of that
  task's workflow.
- It groups a task's steps for one session, but a session is given only the
  steps routed to its own role. The author's session is therefore not handed a
  review.

**What it does not give.** It does not make the worktree, and it does not keep
two builds out of one. Its name promises one session, but the grouping works
within one task's workflow, so the next task may go to a new session. That is
welcome, since a long part would otherwise fill one session's context. That a
review is another family's rests, as now, on the city's model table. And a
session that was already running may sit in another directory, so every prompt
goes on naming the worktree from the task's record and never assumes the
current directory.

**Who makes the worktree.** Upstream's prompt for a shared task expects "an
existing shared worktree", and no step of upstream's makes one. That is the one
gap the pack fills. It shadows the prompt of the build's first step,
`prepare-convoy`, as it shadows `prepare-review` today. Under `same-session`,
the step does what upstream's prompt says, and then:

1. refuses, before it touches anything, while another build of the same convoy
   is open;
2. on the part's first build, takes the default branch's head from
   `weforge-forge default-branch` and records it on the part as its base;
3. runs upstream's `gc worktree ensure` for `<rig>/worktrees/<part>`, on the
   branch `<slug>-part-<n>`;
4. locks the worktree with the reason `piece <part>`, by which the part's clear
   already finds its folders;
5. on a later build, sets aside an unfinished task's work, as below;
6. records the path as `work_dir` on every task that is still open.

`gc worktree ensure` binds a worktree to its bead, store, base, creator, owner
and generation, and refuses one whose values differ. So the step gives the same
values for every build of a part: the part's bead and its store, the base
recorded on the part, and fixed values for the rest. Tried in a scratch
repository on 2027-01-01, after main had moved: with the recorded base it
returned the worktree untouched, a new commit and an uncommitted file still in
it; with main's new head as the base it refused.

**Where a task starts.** Upstream's first step of a shared task,
`implement-item`, gets a copy with two additions. It records the task on the
workflow root as `gc.source_anchor_id`, with the summary's path, since later
steps and the gate read them there. And on a task with no
`weforge.worktree.base`, it requires a clean tree and records HEAD under that
key. On a task that has the key it changes nothing: the task is under way, and
this is a worker taking it up.

**A worker that dies.** The step it held goes back to ready, and the next
worker goes on in the same worktree, where the commits and the uncommitted
files still are. Nothing is reset within a build. In 1.5.1 the claim sometimes
has to be freed by hand first (section 8).

**A part slung again.** Only here is work set aside, once, by `prepare-convoy`,
before any task starts. Since one task runs at a time and nothing runs after a
failure, at most one open task has a base, and what lies after that base is
that task's alone. The step:

- finds the open task with a recorded base. With none, it changes nothing: the
  commits at the branch's end are finished tasks or the review's repairs.
- stops and parks, touching nothing, if there are two such tasks, or if a task
  that closed after passing has commits that are not in that base. The Mayor
  then decides.
- otherwise keeps everything after the base, uncommitted files included, at a
  ref under `refs/weforge/parked/<task>/`, as today; resets the branch to the
  base; removes the key; and names the ref on the task, so that its next worker
  can take from it what was good.

The task then starts where its first test can fail. The part's clear already
finds these refs and reports them.

**Where the work is kept.** As today, a part's commits are on this host until
publish proposes them. Pushing each task's commits would guard against losing
the disk, and no build on record has lost one.

### 3. Publish

**First, as it is.** For the worktree's proof, the publish workflow stays, and
its propose prompt gains one short section for a part with one worktree. Every
task's `work_dir` is the part's worktree; each task's base is an ancestor of the
next one's, and the last one's of HEAD; the part's worktree is itself the one to
deliver from; and main is joined as section 4 says. Nothing else of publish
changes, so what the proof tests is the worktree.

**Then, inside the build.** Today the build's last step launches a second
workflow, hands it its context in a private file, holds a worker for hours to
wait for it, and copies its records back. Upstream publishes from a stage of
the build. Three steps do the same work on one root:

| Step | What it does |
| --- | --- |
| `publish-propose` | Checks that the build is fit to publish, joins main, runs the project's checks and the secret scan, proposes the branch, and records the build's review on the proposal |
| `publish-merge` | Merges under the city's autonomy setting, behind today's gate, `weforge-merged-check`, with one attempt |
| `publish` | After the gate has passed: records the outcome and clears the part |

`publish` keeps the base's step name, so the workflow's outcome comes from the
same place as now, and the clear still comes after the gate. The first two
exist only where the build is slung to push and to open a proposal. Otherwise
`publish` alone records `not_published`, as now.

Nothing of what today's prompts decide is lost:

| What happens | What the build does | How it goes on |
| --- | --- | --- |
| The drain or the finalization failed, or a review or its evidence is missing | Records the reason; the publish steps close failed; one mail | The Mayor mends the cause and slings again |
| A store ID stands in the public text | The worker names the thing and sends again | At once |
| The project's outbound check refuses | `publish-propose` parks; nothing is reworded to find what passes | The project's owner, through the Mayor |
| A check fails, the scan finds something, the tree is not clean, main conflicts, or the joined change is not the reviewed one | `publish-propose` parks | Resumed once mended, or, for the last two, the build is stopped and slung again (section 4) |
| The proposal exists and its result was not recorded | It is read back from the forge and reused, never made twice | At once |
| The forge refuses the merge for a passing reason | `publish-merge` parks | Resumed alone: one more attempt for each resume |
| Main or the tree changed after the proposal | `publish-merge` parks | `publish-propose` is reopened and updates the same proposal; then the merge resumes |
| The operator merges by hand | `publish-merge` parks, and the mail says so | On resume it finds the merge and goes on |
| The clear refuses | The build passes, and the part carries the merged commit for whoever waits for it | The Mayor clears the part |

A parked step is blocked in place. The Mayor resumes it with the record it uses
today, now on the build's root alone.

What falls away: the handoff file, the helper's root and the copying between
two roots, the worker held to wait, the check of the chain of worktrees, and
the delivery worktree.

### 4. Joining main

**By a merge, not a rebase.** A rebase replays each commit, can conflict at
each one, and gives every commit the reviewers read a new name. A merge
conflicts once, and the reviewed commits land as they were reviewed. It also
follows the rule for branches here, that a pushed branch only moves forward.
Taking main's changes into the branch and then landing the branch is
established practice (library record, 2).

**A conflict is a finding.** The reviewer of the whole part tests whether the
branch merges with main's present head, by `git merge-tree`, which changes
nothing. If it does not, that is a required finding. The fix step, which is the
implementer's, merges main into the branch and resolves it, and the next round
reviews the joined tree. So a model of another family reads the resolution, and
the loop that already exists does the work.

**A review holds for the change it read.** Main can still move between the
review and publish, and even a merge without a conflict can alter what the part
brings, for example when main already took a piece of it. So the round that
approves records the commit it read. `publish-propose` merges main in and
compares the part's change before and after, each read from where it meets main
and in the normal form the forge contract's fingerprint uses. If they are the
same, the review holds, the checks run on the joined tree, and that tree is
proposed. If they differ, or the merge conflicts, it takes the merge back and
parks. The Mayor stops the build and slings the same convoy again: every task is
closed, so the build goes straight to the review.

This comparison is the build's own, on either forge. Radicle's gate makes a
like comparison of its own, but the build records its review at the head it
proposes, so that gate alone would not notice. GitHub's merge does not read
reviews at all, as ADR 0069 says.

**The GitHub adapter learns one thing.** It lands by a rebase wherever the
repository allows one. A rebase drops merge commits, and with them a conflict's
resolution. For a branch that contains a merge, it is to choose a merge commit,
or else a squash, and refuse where the repository allows neither. The check that
the landed tree is the tested one stays.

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
its patch series, with upstream's own test, and no build uses the shared drain
before it runs.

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
| `prepare-convoy` makes the part's worktree and sets aside an unfinished task | Upstream's shared task expects a worktree that no step makes | An upstream step that makes it |
| Publish goes through the forge contract, records the review and merges | Upstream's stops at a pull request on GitHub, and the autonomy settings are ours | A forge adapter upstream, with a merge step |
| The pack's copies of Superpowers' and the worker role's prompts | Each mends a fault that stopped builds, and the integration's README gives the reason for each | Upstream taking each mend |
| A step parks on a failure outside the code | Upstream's steps can only pass or fail, and a fail costs the whole build | Upstream's role parking such a step |
| `derive` writes upstream's three planning files from the approved plan, then runs upstream's own script | The plan is approved in the repository before any bead exists, and may span several repositories | An upstream reader of an approved plan |
| The Mayor does not use the `gc.mayor` skill | It is a second planning flow for the same work, without our approval of a spec and its outside review, or parts in several repositories. Our flow uses its script, its files and its sling | The two flows becoming one upstream |
| The hand's command makes its worktree | See the next section | `gc session new` making a worktree on a named branch |
| `gc weforge-method stop` | 1.5.1 leaves a canceled build's item workflows open | The release with #7944 |
| Gas City with #7634 | Section 6 | The release with #7634 |

### 8. The findings sent here

Thirteen came with the brief. The last row is one more, which native-watch's
design left to this one.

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

- The formula compiles under each setting to the steps and order the design
  names, in this repository's tests, and in the live city for each kind of rig,
  where the test also shows which pack's prompt and check won.
- The copies differ from upstream's files only as recorded, which the existing
  digest tests cover.
- Gas City's own tests for #7634 run with the whole series.
- The GitHub adapter's choice of merge method is tested for a branch with a
  merge and one without, under each of the repository's settings.
- In part 2, the programs that read a build (the queue, the wait for a merge,
  the watcher and the clear) are tested with publish's records on the build's
  own root, beside the old form with a helper.

**The proof of part 1, in the live city.** First, one small real part. Then a
real part of at least three tasks, in which a worker is ended in the middle of a
task with uncommitted work in the tree. Each claim's record shows the session,
its role and its model's family, and each step's work is in the part's worktree
and on its branch. The next worker goes on from the uncommitted work, every
review is by another family than the author, the part merges, and the clear
leaves nothing behind. On a scratch part:

- a task whose review fails once and then passes, and whose followers run;
- a task that fails, whose followers are skipped, and which starts clean when
  the part is slung again, with its earlier work at a ref;
- a second sling while the first is open, which is refused;
- a task added to the part between two builds;
- a conflict with main that the review finds and the fix step mends.

**The proof of part 2:** one real part published from inside its build, and on a
scratch part a refused merge that is resumed, and an operator's merge that is
found. A build slung before each part lands, with a task still to start and
publish still to come, finishes after it.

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

All three are weforge-method's. The city's own settings and its deployment stay
with the Mayor, by the delivery runbook.

**What an old build reads when a part lands.** A step that already exists keeps
its text: a short prompt is stored in it, and a long one is named by a folder
that belongs to one commit of the pack. But a task's workflow, and the publish
workflow, are made only when the build reaches them, and then from the pack as
it is by then. So until part 3, no file such a build can still reach is
removed, and every new instruction that differs for one worktree says that it
is for a part built that way.

**Part 1: one worktree.** #7634 in the patch series; `prepare-convoy` and
`implement-item`; the two sentences of section 5; the review's two findings (a
conflict with main, an uncommitted change) and the record of the commit it
read; publish's section for one worktree; the GitHub adapter's choice; the ADR
and the ledger's rows. Its delivery rebuilds Gas City and ends with the proof.
It waits for nothing but the Mayor's rule that the build flow does not change
while film-sigils' parts build. No other build stops for it, since a build uses
the shared drain only when slung with it.

**Part 2: publish in the build, and the new default.** It waits for part 1's
proof. `same-session` becomes the default, the three publish steps come in, the
readers of a build's records take both forms, and the Mayor's prompt says the
new flow, in the pack and in the city's own copy.

**Part 3: the old lane goes.** It waits for the last build slung before part 2
to end, parked ones included; a parked one the Mayor cannot finish is stopped
and slung again on the new flow. Removed:

| What | Lines |
| --- | --- |
| The copied `do-work` formula, its stacked-worktree prompt and its test | 242 |
| The copied `publish` formula and its three prompts | 504 |
| The two pointers that launch and wait for it | 258 |
| The copied formula for a task with its own worktree, and its first prompt | 110 |

With them go the formula's step for the separate drain, the clear's handling of
rebased deliveries, the readers' branch for a helper's root, `stop`'s case for
a helper, and the wording about stacked worktrees. What parts 1 and 2 add in
formulas and prompts is to be less than half of these 1,114 lines.

One of the two pointers serves `superpowers-build`, upstream's whole factory,
which the city does not run. It goes without a replacement.

**The readers to change**, as a floor for the plan:

- programs: `src/workflow.rs`, `src/work/queue.rs`, `src/wait.rs`,
  `src/merged.rs`, `src/stop.rs`, `src/derive.rs`, and those under `src/watch/`
  and `src/clear/`, with any of the old watcher and close program that
  less-code has not yet removed;
- checks and manifests: both packs' `formulas-win` checks and the integration's
  `upstream.toml`, with the tests that read it;
- text: the reference, the delivery runbook, the integration's README, the
  Mayor's prompt in the pack and the city's own, and the contribution staged for
  upstream, which stays this same formula and is brought into step with it.

## Completion

- Every build the city slings uses the shared drain and publishes from its own
  steps, and both proofs have passed.
- The old lane's files are gone, and no program or prompt names them.
- Each difference between the city's flow and upstream's is a row of the ledger
  with a reason and an end, and each finding of section 8 is closed or parked
  with its answer.

## The outside review

**Review 1**, 2027-01-01, by gpt-6.2-sol (OpenAI), as the run's record shows,
on this spec at `2d13f4fc`. It read weforge-method at that commit, Gas City at
v1.5.1 and v1.6.1, both commits of gascity-packs, and the city's configuration
and build record. It could not read the feature's epic; the desk checked the
decisions and the findings against it. Verdict: approvable after revision.

| Finding | Resolution |
| --- | --- |
| 1. The shared path exists already, and a smaller repair was not weighed | Taken. No second formula; one worktree is proven before publish moves; the smaller repair is weighed in Intent |
| 2. The shared drain guarantees less than was said | Taken. Section 2 says what it does not give, and the proof covers each |
| 3. A task's base alone cannot authorize a reset | Taken. Work is set aside once, as a build starts and before any task, never while one runs; what is ambiguous parks; removing the key is no longer a way to resume |
| 4. The branch and worktree need a durable owner | Taken, but for one point. The part owns them, with fixed values, tried after main had moved. Pushing at each handoff is declined: a worker's commits stay on the host until publish today too, and none have been lost |
| 5. Publish's outcomes and resumes were left open | Taken. Section 3's table, and the clear after the gate |
| 6. A clean merge does not prove the review still holds | Taken. The part's change is compared before and after, on either forge; the GitHub adapter does not rebase a branch with a merge |
| 7. An old build can reach new text | Taken. Three parts, the removal last, and new wording bound to its mode |
| 8. The list of readers was short | Taken. The list is in the parts, and the count is corrected |
| 9. Decisions and design choices | Taken. The missing choices are in Answered from silence. Skipping later tasks trades nothing of the operator's: on one branch they would build on the failed one's code |
| 10. Findings closed on thin evidence | Taken. The claims still open are marked below |
| 11. The proof did not match what is promised, and the wait on less-code is not a real dependency | Taken. The wait is gone |
| 12. The library's place and the build figures in public text | Declined. The library's place is what the method asks a spec to name, and it names no book. The figures count this project's own builds and hold nothing of a private record |

## Answered from silence

All are the designer's.

1. **The shared drain, where upstream's default is the separate one.** Both are
   upstream's own policies. The option not taken, upstream's default unchanged,
   would let tasks run in parallel, but it starts each from main and no step
   joins them.
2. **After a task fails, the rest are skipped.** It is upstream's default for
   this drain. Going on would let a task that does not need the failed one
   proceed, on top of the failed one's code.
3. **The present formula, by its setting, and not a new one beside it.** A new
   name would keep old builds wholly apart, and would leave two formulas to
   keep in step and the staged contribution without its subject.
4. **Three parts.** Moving publish with the worktree would take one proof fewer,
   and a fault would then have two possible causes. The removal stands alone
   because it must wait for the last old build.
5. **The branch is `<slug>-part-<n>`.** It is public, so it carries no store
   ID.
6. **An unfinished task starts again from its base when its part is slung
   again, with its earlier work kept at a ref.** Going on from what is there
   would save work that was good. It would also give the test-first steps a tree
   where the test already passes.
7. **One open build for a part, refused at the first step.** A lock in the
   shared drain would be surer, and would be upstream's to add.
8. **Main is merged in, and not rebased onto.** A rebase gives a straight
   history. Main already holds merges of this kind.
9. **The conflict is mended in the review loop.** A step of its own before the
   review would find it one round sooner, at the cost of another step and
   another prompt.
10. **A changed change goes back to the whole review.** A review of the
    difference alone would be quicker and would need a path of its own.
11. **Commits stay on the host until publish.** Pushing after each task would
    guard against a lost disk.
12. **#7634 is carried, and the city's move to 1.6 is not awaited.** Waiting
    would save one patch and tie this design to a store migration.
13. **Wake mode and the stall timeout stay as shipped.** Gas Town sets its
    agents fresh, and some engineers would follow it.
14. **The pointer for `superpowers-build` is removed.** Keeping it would cover
    a factory the city might run one day.

## Non-goals

- Running a part's tasks in parallel.
- A merge queue, a patrol agent, or any program that watches builds.
- Superpowers' own text, and how many rounds a review may take.
- Taking Gas City 1.6.
- How large a plan makes its parts.

## Constraints

- A build running when any part lands still finishes. What it can still reach
  stays until the last old build has ended.
- Publish alone merges a build's work, after the project's checks and a review
  by another family of the change that lands, and the autonomy settings keep their meaning.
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

- #7634 and its test apply on top of the city's patch series; the source change
  was checked against plain 1.5.1 only.
- A pool session for a step with `work_dir` starts in that directory for every
  role of a task and its review, on all three harnesses.
- An exec check named by `../assets/…` in the integration's formula finds the
  WeForge pack's script, as the prompts' shadowing does.
- GitHub's rebase drops a branch's merge commits, and refuses or misplaces a
  branch whose merge resolved a conflict.
- The artifact checks read a shared task's summary path from the workflow root,
  as they do for a separate task.
- The folder a long prompt is named by, which belongs to one commit of the
  pack, is kept as long as a build needs it.
- No reader outside this repository and the city's own depends on the publish
  helper's root.
- Resumed pool sessions have done no harm, and no repository of the city has a
  branch named `gc/*`; both were read from the records of one day.

## Mid-session asks

None

## Left to the plan

- The fixed values for `gc worktree ensure`'s creator, owner and generation,
  and the names of the keys that hold the part's base and the reviewed commit.
- Which of today's publish sentences the new prompts keep.
- How each reader recognizes a build whose records are on its own root.
- How the scratch part's failures are brought about.
- The parts chosen for the proofs, which are the Mayor's to name.
