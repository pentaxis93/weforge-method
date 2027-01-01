# A part is built in one worktree, by upstream's own shared lane

Date: 2027-01-01
Slug: native-pipeline
Home: weforge-method
Status: Derived in the city on 2027-01-01 from the feature's derivation brief, by
Claude Opus 5.6. Reviewed twice on 2027-01-01 by gpt-6.2-sol and revised to
each review, then revised to the liaison's three corrections of that day.
Approved by the liaison on 2027-01-01 at
b6d12f7efca1f34ea4642b6157fdf1a50d2f5db9.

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

The record of builds shows what this costs. Nearly half of the builds that
failed did so at publish, because main had moved or conflicted, after every
task had passed.

Upstream has a form for tasks that build on each other: the shared drain, which
runs one task at a time and stops when a task fails. The build formula the city
runs already carries it, behind a setting the city has never turned on. The
smallest change that solves the problem is to turn it on, give it the one
worktree it expects, and remove what the old choice made necessary. This design
does that, and gives every remaining difference its reason.

A smaller change was weighed: keep a worktree for each task and mend only
publish, so that it joins main by a merge. It would answer those failures and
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
a rule for how small.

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

1. makes sure that it is the part's only build. It parks, before it touches
   anything, while another build of the same part is open, by whatever convoy,
   or while a live session still holds a step of a stopped one;
2. parks where a finished task of the part has a worktree other than the
   part's: that part was begun on the old lane and is finished there, slung
   with `drain_policy=separate`;
3. on the part's first build, takes the default branch's head from
   `weforge-forge default-branch` and records it on the part as its base. A
   worktree or a branch of that name that already exists is then someone
   else's, and it parks;
4. runs upstream's `gc worktree ensure`, with the values below;
5. locks the worktree with the reason `piece <part>`, by which the part's clear
   already finds its folders;
6. on a later build, checks where the last one stopped, as below;
7. records the path as `work_dir` on every task that is still open.

`gc worktree ensure` binds a worktree to what it is given, and refuses one
whose values differ. So every build of a part gives the same:

| Value | Given |
| --- | --- |
| Repository and root | The rig's repository and its `worktrees` directory |
| Path and branch | `<root>/<part>` and `<slug>-part-<n>` |
| Base, as the ref and as the commit | The commit recorded on the part |
| Bead and store | The part's bead and the store that holds it |
| Creator and owner | The step that makes it, and the part |
| Generation | A constant: a part has one worktree in its life |

Tried in a scratch repository on 2027-01-01, after main had moved: with the
recorded base it returned the worktree untouched, a new commit and an
uncommitted file still in it; with main's new head as the base it refused.

**Where a task starts.** Upstream's first step of a shared task,
`implement-item`, gets a copy with two additions. It records the task on the
workflow root as `gc.source_anchor_id`, with the summary's path, since later
steps and the gate read them there. And on a task with no
`weforge.worktree.base`, it requires a clean tree and records HEAD under that
key. On a task that has the key it changes nothing: the task is under way, and
this is a worker taking it up.

**Where a task ends.** Upstream's `record-item-result`, which follows the
task's reviews and makes its commit, gets a copy with one addition: it scans
what it is about to send for secrets, and then pushes the part's branch to the
forge with `weforge-forge push-ref`. So the branch on
the forge always ends at the last task that passed its reviews, and an
unfinished task's commits are never on it. The fix step of the whole part's
review scans and pushes its repairs the same way. This is the rule that a session pushes
what it made, kept at the place where the work is fit to keep; the part's bead
owns the branch, and the part's clear already removes it there as well.

**Nothing is sent before it is scanned.** Today a build's work first leaves the
host at publish, after the scan, and a push to a public repository cannot be
taken back. So each of these pushes first runs the scan that publish runs,
under the same conditions, over every commit it would send: from the forge's
branch, or from the part's base where there is none yet, to HEAD. Publish still
scans the joined tree before it proposes.

**When the push does not go through,** the task has passed all the same, and it
must not count as failed, since a failed task makes the drain skip every task
after it. The step parks in place, as a step does for any failure outside the
code: it stays open and blocked, writes no outcome, and mails the Mayor once.
The drain waits at it, and nothing that passed runs again.

| What happens | What is sent | How it goes on |
| --- | --- | --- |
| The scan finds something, or cannot run | Nothing | A secret is taken out of the task's own commits, which no one else has yet, and is replaced where it was issued; for a false alarm, the scanner's allowance lands first. The Mayor then resumes the step, which scans again |
| The project's outbound check refuses | Nothing; nothing is reworded to find what passes | The project's owner, through the Mayor; then the step resumes |
| The forge cannot be reached, or refuses the push | Nothing, or the push stands unconfirmed | The step resumes once the cause is gone; a push that already stands is found and not made again |

The fix step of the whole part's review parks for the same three.

**A worker that dies.** The step it held goes back to ready, and the next
worker goes on in the same worktree, where the commits and the uncommitted
files still are. In 1.5.1 the claim sometimes has to be freed by hand first
(section 8).

**A part slung again.** Tasks that passed stay as they are. `prepare-convoy`
checks that the forge's branch is contained in the worktree's HEAD, so that no
accepted work is missing. Then, if an open task has a recorded base and the
worktree holds anything after it, a commit or an uncommitted file, the step
parks, and its mail gives the worktree, the base, what lies after it, and the
commands to settle it. There are two cases, and the step tells them apart by
the forge's branch.

Where the forge's branch goes past the task's base, the task passed and was
pushed, and the build was stopped before the task was closed. The mail says so
and gives the command that closes it as passed. The Mayor closes it, resumes
the step, and resets nothing.

Where the forge's branch ends at the base, or there is none yet, the task is
unfinished. The Mayor keeps that work at a ref under
`refs/weforge/parked/<task>/`, reads the ref back, resets the branch to the
base, and resumes the step. The task then starts where its first test can fail,
and its next worker can take from the ref what was good. The clear already finds
such refs and reports them.

No step resets anything by itself. Today's prompt does, for a worktree that is
one task's alone; in a worktree that holds a whole part, a mistake would cost
accepted work. If this case turns out to come often, the proof and the first
builds will show it, and the commands can then become a step.

**What belongs in one part.** Work that does not depend on the rest of a part
belongs in a part of its own, where nothing here holds it. Within a part, a
task waits for the one before it because it is built on that one's code. This
now carries more than it did: a failed task skips all that follow it, and
`derive` makes every task follow the one before. So the plan's writer alone
keeps it true that only a real dependency stops work, and has to be told.

The text they read is the skill `weforge-method.loop`. Its section "The home
and the parts" already ends with "Work that can run in parallel goes in separate
parts", and its paragraph on the plan then asks for parts, "one for each
repository", which says the opposite. Part 1 mends both: the first says that a
part's tasks are built in one worktree, one on the other, that a failed task
stops those after it, and that work which does not need the rest goes in a part
of its own, in the same repository too; the second asks for at least one part
for each repository.

### 3. Publish

**First, as it is.** For the worktree's proof, the publish workflow stays, and
its propose prompt gains one short section for a part with one worktree. Every
task's `work_dir` is the part's worktree; each task's base is an ancestor of
the next one's, and the last one's of HEAD, which also contains the forge's
branch; the part's worktree is itself the one to deliver from; and main is
joined as section 4 says. Nothing else of publish changes, so what the proof
tests is the worktree.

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
exist only where the build is slung both to push and to open a proposal. With
both off, `publish` alone records `not_published`, and a build that passed
passes. With one of them on, it fails closed, as now.

**Today's three prompts and their pointer are the contract.** What they refuse,
record and resume carries over, with the reconciling of a proposal whose result
was not recorded, the attempt recorded before a merge, one more attempt for
each resume, the mail sent once, and the main checkout brought up to the merge.
The changes are these:

- every record is on the build's own root, with no copy;
- the proposal's ID is on the part too, so that a part slung again updates the
  proposal it has, and never opens a second;
- nothing waits for another workflow;
- the chain of worktrees and the delivery worktree are gone;
- main is joined as section 4 says.

So each outcome has one step that records it and one way on:

| What happens | Who records it | How it goes on |
| --- | --- | --- |
| A task failed | `prepare-review` parks, before publish, as now | The Mayor mends the cause, stops the build and slings again |
| Finalization failed, or a review or its evidence is missing or does not match | `publish-propose` closes failed, and the two steps after it close failed without acting; one mail | The same |
| A store ID stands in the public text | `publish-propose` names the thing and sends again | At once |
| The project's outbound check refuses, at the proposal or at the merge | That step parks; nothing is reworded to find what passes | The project's owner, through the Mayor; then the step resumes |
| A check fails, the scan finds something, the tree is not clean, or the proposal has a head the build does not know | `publish-propose` parks | The step resumes once it is mended |
| Main conflicts, or the joined change is not the reviewed one | `publish-propose` parks | The build is stopped and slung again (section 4) |
| The forge refuses the merge for a passing reason | `publish-merge` parks | The step resumes alone |
| Main or the tree changed after the proposal | `publish-merge` parks | `publish-propose` is reopened and updates the proposal; then the merge resumes |
| The operator merges by hand | `publish-merge` parks, and the mail says what it waits for | On resume it finds the merge |
| The gate does not confirm the merge | `publish` closes failed; one mail; nothing merges again | The Mayor reads the forge and settles it |
| The clear refuses | `publish` passes, and the part carries the merged commit for whoever waits for it | The Mayor clears the part |

A parked step is blocked in place, and the Mayor resumes it with the record it
uses today.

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
approves records two commits: the branch's head as it read it, and the commit
of main it read the change against. `publish-propose` then:

1. requires that HEAD is the head that was approved;
2. merges the forge's present head of main, where the branch lacks it;
3. compares two differences: from the recorded commit of main to the approved
   head, and from main's present head to the joined head. Each is taken in the
   form the forge contract's fingerprint uses, without line numbers and blob
   IDs;
4. if they are the same, the review holds. The checks and the scan run on the
   joined head, and that head is what it pushes, proposes, and records the
   review for.

If they differ, the merge stays on the branch, nothing is proposed, and the
step parks. If the merge conflicts, it is taken back, and the step parks. Either
way the Mayor stops the build and slings the same part again. Every task is
closed, so it goes straight to the review, which now reads the joined tree, or
finds the conflict and has it mended.

This comparison is the build's own, on either forge. Radicle's gate makes a
like comparison of its own, but the build records its review at the head it
proposes, so that gate alone would not notice. GitHub's merge does not read
reviews at all, as ADR 0069 says.

**The GitHub adapter learns one thing.** It lands by a rebase wherever the
repository allows one. A rebase drops merge commits, and with them a conflict's
resolution. Where the branch holds a merge that main lacks, the adapter leaves
the rebase out and takes the next method the repository allows, a merge commit
and then a squash, as it does today where a rebase is not allowed. With none
left it refuses, and the step parks.

One fault there is older than this design and stays apart from it. If main
moves in the moment before GitHub merges, the adapter reports that the landed
tree is not the tested one, and a resume then takes the merge as good. It
happens today with any method, so it goes to the Mayor as a finding of its own.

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
| Could `pre_start` make the hand's worktree? | No. A hand of the city takes its repository from `--repo`, which a template cannot know, and for any hand the command refuses a wrong path or branch at once, in words, where a failed `pre_start` shows only as a session that does not start. |
| Build artifacts put store IDs in the repository | It no longer happens. `derive` keeps a build's files outside the repository, and publish commits no report ([ADR 0078](../../adr/0078-the-proposal-holds-the-delivery-s-report-and-its-text-names-no-store-id.md)). Closed with no change. |
| A worker ends a large task after its first piece | Section 5. |
| A recovered review still closes its task as failed | Section 6. |
| The fix step's commit rests on a prompt alone | The reviewer now treats an uncommitted change in the part's worktree as a required finding, and `publish-propose` refuses an unclean tree. Two readers see what one prompt asked for. |
| An owner's rebase or squash on Radicle leaves the proposal open | Stays parked. It arises only where the owner merges by hand in a way the forge does not record, and the Mayor can clear such a part on their word. |
| Empty directories under the worktrees root are never swept | The sweep goes with less-code, and nothing takes its place. An empty directory does no harm, and a new build that needs the path takes it. |
| `prune-branches` | Upstream's order prunes only branches named `gc/*`, and no repository of the city has one. It stays as shipped. The clear removes a part's branch, here and on the forge. |
| How a build runs inside a part, and the stacked worktree | This design. |
| The stall timeout for a worker stuck before it claims, left here by native-watch | Stays unset. It applies to every agent of the city, the Mayor included, and no case is on record that needs it. The request for a setting per agent stands. |

### 9. Where this meets superpowers-current

That change owns Superpowers' text and the review prompts. This one fixes what
they can rely on: one branch for a part, and for each task a recorded base with
the task's commits after it. That is the pair of commits a reviewer is given.
The review of the whole part is asked three things: to treat a conflict with
main and an uncommitted change as required findings, and to record the two
commits it approved. If one task reviewer replaces the two, only the review's
formula and prompts change, and this flow does not.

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
- The GitHub adapter's choice of merge method is tested for a merge on the
  branch, a merge in main's history only, and a repository that allows nothing
  but a rebase.
- In part 2, the programs that read a build (the queue, the wait for a merge,
  the watcher and the clear) are tested with publish's records on the build's
  own root, beside the old form with a helper.

**The proof of part 1, in the live city.** One real part of at least three
tasks, in which a worker is ended in the middle of a task with uncommitted work
in the tree. Each claim's record shows the session, its role and its model's
family, and each step's work is in the part's worktree and on its branch. The
next worker goes on from the uncommitted work, every review is by another family
than the author, the part merges, and the clear leaves nothing behind. On a
scratch part:

- a task whose review fails once and then passes, and whose followers run;
- a task that fails, whose followers are skipped; the part slung again parks on
  the work left, and once the Mayor has settled it, the task starts clean and
  the tasks that passed are still there;
- a planted false secret in a task that passed, and then in a repair: nothing
  reaches the forge, the step parks, the task does not count as failed, and the
  tasks after it run once it is settled;
- a push that the forge cannot take, which parks and resumes the same way;
- a build stopped after a task's push and before its close: the part slung again
  says that the task passed, and no commit is lost;
- a second sling while the first is open, which parks;
- a part begun on the old lane, which the new one refuses;
- a conflict with main that the review finds and the fix step mends;
- main taking a piece of the part after its review, which sends it back to the
  review once, and not again.

**The proof of part 2.** One real part published from inside its build. On a
scratch part: a proposal and a merge each interrupted before its result is
recorded; a refused merge that is resumed; an operator's merge that is found; a
gate that does not confirm; and a build slung with one of the two flags.

**The proof that old builds finish.** At each of the first two landings, three
builds slung before it end well after it: one holding a step whose long prompt
is a file, one with a task still to start, and one with publish still to come.

No test may fix a prompt's wording.

## The records

- **A new ADR,** at the next free number when it is written (an open proposal
  holds 0080): a part is built in one worktree on one branch by upstream's
  shared drain, publishes inside its build, and joins main by a
  merge. It amends ADR 0018 (the copied `do-work`, the publish helper and its
  pointers), ADR 0022 (the stacked worktree as glue to keep) and ADR 0023
  (`skip_remaining`, which that record set aside because only the shared drain
  reads it, and its rule that a retry starts from the base by itself).
- **The departures ledger:** the rows of section 7, and the sentence that
  leaves a worktree's salvage to this design, replaced by its answer.
- **The reference, the integration's README and the Mayor's prompt** say the
  new flow where they describe the old.
- **The skill `weforge-method.loop`** says what belongs in one part (section 2).

## The parts, in order

All three are weforge-method's. The city's own settings and its deployment stay
with the Mayor, by the delivery runbook.

**What an old build reads when a part lands.** A step that already exists keeps
its text: a short prompt is stored in it, and a long one is named by a folder of
the pack cache that belongs to one commit of the pack. A task's workflow, and
the publish workflow, are made only when the build reaches them, and then from
the pack as it is by then. A build's drain names its task formula, so each kind
of build goes on with its own. Two rules follow:

- Until part 3, no file such a build can still reach is removed, and every new
  instruction that holds only for one worktree says so.
- `gc weforge-method pin` removes unused folders of the cache each time the pin
  moves, and a folder a week old can go while a build still reads from it. It is
  to leave them while any build is open; a later move removes them. This is a
  fault today as well, and it is mended first, in part 1.

**Part 1: one worktree.** #7634 in the patch series; `prepare-convoy`,
`implement-item` and `record-item-result`; the two sentences of section 5; the
review's two findings (a conflict with main, an uncommitted change) and the
record of the commits it approved; the scan and the push of a task that passed;
publish's section for one worktree; the GitHub adapter's choice; the pin's
pruning; the two sentences of the skill `weforge-method.loop`; the ADR and the
ledger's rows. Its delivery rebuilds Gas City and ends with the proof. It waits
for nothing but the Mayor's rule that the build flow does not change while
film-sigils' parts build. No other build stops for it, since a build uses the
shared drain only when slung with it.

**Part 2: publish in the build, and the new default.** It waits for part 1's
proof. `same-session` becomes the default, the three publish steps come in, the
readers of a build's records take both forms, and the Mayor's prompt says the
new flow, in the pack and in the city's own copy.

**Part 3: the old lane goes.** It waits until every part begun on the old lane
is merged or given up, and every build slung before part 2 has ended, parked
ones included. Removed:

| What | Lines |
| --- | --- |
| The copied `do-work` formula, its stacked-worktree prompt and its test | 242 |
| The copied `publish` formula and its three prompts | 504 |
| The two pointers that launch and wait for it | 258 |
| The copied formula for a task with its own worktree, and its first prompt | 110 |

With them go the formula's step for the separate drain, the clear's handling of
rebased deliveries, the readers' branch for a helper's root, `stop`'s case for
a helper, and the wording about stacked worktrees.

One of the two pointers serves `superpowers-build`, upstream's whole factory,
which the city does not run. It goes without a replacement.

**The readers to change**, as a floor for the plan:

- programs: `src/workflow.rs`, `src/work/queue.rs`, `src/wait.rs`,
  `src/merged.rs`, `src/stop.rs`, `src/derive.rs`, and those under `src/watch/`
  and `src/clear/`. `src/wake/`, `src/close/` and `src/policy/record.rs` read
  the helper too and are on their way out: what still stands when part 2 is
  built is changed with the rest;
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
| 3. A task's base alone cannot authorize a reset | Taken, and carried further by review 2: no step resets anything |
| 4. The branch and worktree need a durable owner | Taken. The part owns them, with fixed values, tried after main had moved. Pushing was declined at first, and review 2 was right that the branch rule asks for it |
| 5. Publish's outcomes and resumes were left open | Taken. Section 3's table, and the clear after the gate |
| 6. A clean merge does not prove the review still holds | Taken. The part's change is compared before and after, on either forge; the GitHub adapter does not rebase a branch with a merge |
| 7. An old build can reach new text | Taken. Three parts, the removal last, and new wording bound to its mode |
| 8. The list of readers was short | Taken. The list is in the parts, and the count is corrected |
| 9. Decisions and design choices | Taken. The missing choices are in Answered from silence. Skipping later tasks trades nothing of the operator's: on one branch they would build on the failed one's code |
| 10. Findings closed on thin evidence | Taken. The claims still open are marked below |
| 11. The proof did not match what is promised, and the wait on less-code is not a real dependency | Taken. The wait is gone |
| 12. The library's place and the build figures in public text | The figures are out. The library's place stays: the city's rule for a spec's Library section asks for it, and it names no book |

**Review 2**, 2027-01-01, by gpt-6.2-sol, on the revision at `61dd8745`, this
time with the epic's text. It confirmed the decisions against the epic, the
three parts and the line counts. Verdict: approvable after revision.

| Finding | Resolution |
| --- | --- |
| 1. One owner before anything changes, and no automatic reset | Taken. One build for a part, by the part and not the convoy, and no live holder; the Mayor settles an unfinished task |
| 2. Prove that the branch holds the accepted tasks; old parts need a way | Taken another way. A task is pushed once it has passed, so the forge's branch is the record of what was accepted, with no new key. A part begun on the old lane is finished there |
| 3. The values for the worktree, and the push | Taken. The table of values, and the push |
| 4. The comparison's inputs, and a loop | Taken. Two recorded commits; a clean join that changes the part stays on the branch, so the next review reads it |
| 5. Publish's contract | Taken. Today's prompts are the contract, with the changes listed and every outcome given a step |
| 6. The GitHub method, and a race on main | The first half is taken. The race is older than this design and holds for every method, so it goes to the Mayor as its own finding |
| 7. Old builds can lose their prompts | Taken. The pin leaves the cache while a build is open |
| 8. Independent work in a part, and missing entries | Taken |
| 9. Rows and readers to correct | Taken |
| 10. The library's place and the figures | As finding 12 above |
| From its elegance gate: a fixed line ceiling, and a second live part that goes well | Both are out |

**The liaison's reading**, 2027-01-01, at `be01e7fa`: the design stands, with
three corrections, all taken in section 2. Each push is scanned first; each
outcome of a push has its way on, and a task that was pushed but not closed is
closed and never reset; and the rule on what belongs in one part has its text
and its part.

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
6. **The Mayor settles an unfinished task when its part is slung again.** A step
   could set the work aside and reset by itself, as today's does, and would save
   the Mayor a turn.
7. **One open build for a part, checked by the first step.** A lock in the
   shared drain would be surer, and would be upstream's to add.

8. **Main is merged in, and not rebased onto.** A rebase gives a straight
   history. Main already holds merges of this kind.
9. **The conflict is mended in the review loop.** A step of its own before the
   review would find it one round sooner, at the cost of another step and
   another prompt.
10. **A changed change goes back to the whole review.** A review of the
    difference alone would be quicker and would need a path of its own.
11. **A task is scanned and pushed once it has passed its reviews.** Pushing
    every commit would save more of an unfinished task, and would put work on
    the forge that may have to be taken back. Pushing nothing before publish, as
    today, would keep the one scan there. It would also leave accepted work on
    one disk and the branch no record of it. The cost is a scan for each task,
    and that work is public, in a public repository, before the whole part is
    reviewed.

12. **#7634 is carried, and the city's move to 1.6 is not awaited.** Waiting
    would save one patch and tie this design to a store migration.
13. **Wake mode and the stall timeout stay as shipped.** Gas Town sets its
    agents fresh, and some engineers would follow it.
14. **The pointer for `superpowers-build` is removed.** Keeping it would cover
    a factory the city might run one day.
15. **Publish moves into the build.** A workflow of its own can be launched
    alone, and nothing launches it so.
16. **A review holds while the part's change is the same.** Reading every joined
    tree again would be stricter, and would cost a review whenever main moves.
17. **On GitHub, a squash stands where only a squash is allowed.** What lands is
    then the tested tree, and not its history. It is so today.
18. **A part begun on the old lane ends there.** Carrying its commits over would
    let the old lane go sooner, by a path used once.
19. **Old pack folders stay while any build is open.** Keeping only those a build
    names would free more space and need a reader of every open step.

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
  by another family of the change that lands, and the autonomy settings keep
  their meaning.
- Nothing a build makes reaches the forge before the scan for secrets has passed
  over it.
- No age, name or timer decides that work is finished. No worktree with
  uncommitted work is removed, and no step of a build resets one.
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
- Nothing but the pin's move prunes the pack cache on this host.
- No reader outside this repository and the city's own depends on the publish
  helper's root.
- Resumed pool sessions have done no harm, no repository of the city has a
  branch named `gc/*`, and two workers ended a large task early: each was read
  from the city's records of one day.

## Mid-session asks

None

## Left to the plan

- The exact strings for the worktree's creator, owner and generation, and the
  names of the keys that hold the part's base and the two approved commits.
- Which of today's publish sentences the new prompts keep.
- How each reader recognizes a build whose records are on its own root.
- How the scratch part's failures are brought about.
- The parts chosen for the proofs, which are the Mayor's to name.
