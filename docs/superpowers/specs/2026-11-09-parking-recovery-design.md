# Parking and recovery

Date: 2026-11-09. Status: approved by the operator on 2026-11-09, after an
outside review and one round of changes; revised the same day from the
plan's spike (the park is bd's `blocked` status; the drill's cut a firewall
table), approved by the Mayor; revised on 2026-11-10 from part 3's first run
(`weforge-stop` releases the drain's reservations, and the task review's two
reviewers read the context path from the workflow root) and again from its
second run (three prompts that must record a key on the workflow root say
so) and from its third (a copy of Gas City's worker role lets a step write
the beads its contract names), at the Mayor's charge. Home: weforge-method, the WeForge
pack. Slug:
`parking-recovery`. Change 5 of the city upgrade, the arc `gascity-adoption`,
whose record is weforge's
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`; this change
revises two sentences of that record (The arc record, below).

## Intent

The loop stops wasting work, and first it must be able to finish. The
Superpowers integration's drill failed twice, in two rigs, on Gas City 1.5.1
letting a worker claim a drain item's workflow root: a graph.v2 root carries
`gc.routed_to` set to its launch target and is ready at once, and 1.5.1's
claim and demand paths match it with no kind filter. What a worker does with
a claimed root varies by model, and when it closes the root the drain counts
the item finished, so no chained dispatched build survives it. Upstream fixed
it on `main` on 2026-10-14 (#7497); the release the city runs was cut without
it, and no release carries it.

Behind that fault stand the gaps the pilot's verdict named: a failure outside
the code sent a task through six review rounds on a host that could not
build, and nobody was told; a drain ran on past the failed item into its
dependants; a failed item had no retry, so the only way on was a second run
that re-ran every stage; closing a build's root left its item workflows and
their sessions alive; and the integration's own runs added two more, a convoy
review iterating on a failed drain and a publish that refused a valid build on
the form of its traces, beside the cold read's finding that a parked merge has
no way back. The operator's bar: "we could not ship, because our users would
be furious to have their tokens wasted."

This change gives the city a gc that carries #7497, and then makes the loop
park instead of iterate, stop instead of run on, resume instead of restart,
and finish instead of refuse. It sets the arc's effort target for the proof
run, and it closes on a drill that puts a deliberate failure outside the code
in the path of a dispatched build and watches the build park, reach the
operator's phone, resume in place and merge with no hand.

## Principles this change applies

The arc's two principles govern every choice below. **A distribution supplies
the minimum glue**: every piece added here is first sought in Gas City's own
vocabulary, and the change adds a program only where 1.5.1 has nothing and
`main` has a fix no release carries. **Users adapt to the system**: upstream's
defaults run as shipped, the item ceremony included, and what they cost is
measured before any of it is lightened.

Gas City and bd turn out to have most of what parking needs. bd's `blocked`
status holds a bead and everything behind it: a blocked bead is neither ready
nor closed, so no worker is offered it or its dependants, every loop, scope
check and finalizer above it waits, and nothing in gc (the orphan sweep, the
reaper, the release of a dead session's work, a lease) closes, resets or
reopens it. Gas City's own metadata says why: the core pack's `mol-do-work`
writes `gc.work_outcome=blocked` for work it could not complete, "also mail
the escalation target". A blocked bead set back to `open` is offered again to
the role its `gc.routed_to` names. And a drain skips a convoy member that is
already closed. The design below is these four facts, arranged.

## Goals

- The city's gc carries #7497, as a reviewed build of the release it already
  runs, so that a chained dispatched build runs from sling to merge.
- A lane that meets a failure outside the code parks its item and tells the
  Mayor, in Gas City's own vocabulary, instead of entering a review loop.
- A chained drain does not start a failed item's dependants, and the convoy
  review does not run on a failed drain.
- A parked item, a parked review and a parked merge each resume in place by
  one act of the Mayor's, re-running nothing that passed.
- A build is stopped whole by one command, its item workflows and its publish
  helper included, leaving the part's tasks and convoy for a re-sling.
- Publish takes a valid build's commits from the store's record of each item's
  worktree, whatever form its traces use.
- The arc's effort target is set per task, from the pilot's second run
  re-measured by the integration's method, beside the integration's figure.
- The bridge publishes and does nothing else.

## Non-goals

- A lighter item formula. Superpowers' item runs as shipped; the proof run
  records each task's review findings so that the question is decided on more
  than seven tasks, by the change that follows the proof run.
- A build from upstream's `main`, or a cherry-pick series beyond #7497. The
  drain's predecessor-failed fix and the cancel cascade (#7944) are on `main`
  and arrive with the first release that carries them.
- An upstream contribution. On the operator's word (Approaches, below) none is
  prepared in this change; the two pieces of glue upstream lacks, and the
  wording of the task review's context path, of three records on the
  workflow root and of the worker role's rule, are named as such so that a
  pin bump knows what to retire.
- The Codex usage reader. gc logs about 62% of Codex sessions' output because
  its reader keeps a fixed 64 KiB tail; this change reads Codex's own rollouts
  for its measurement and leaves the finding open with its cause.
- The Mayor's fragment beyond the rules this change needs (the resume rule,
  the chain constraint, the never-started session). Cutting the fragment to
  what upstream has no notion of is the Mayor's change, which keeps these
  rules when it does.
- Clean close: what publish leaves in a rig after a merge, and the pin moved
  by publish. The Mayor's hand moves the pin here, under the arc's convention.
- A second methodology, a dashboard, or any view beyond the Mayor's briefing.

## Anti-goals

- Machinery at a seam where gc has a word for it. A step that parks sets
  one status, two metadata keys and one mail; nothing new is created.
- A park with no way back, or a resume that re-runs a passed stage.
- A stop that half-works. The pilot's root close left two item workflows and
  their sessions alive; a stop that does not reach every item root is worse
  than none.
- A proof rescued by hand. The drill completes the change only if no hand
  touched the build between the sling and the merge, the operator's act on the
  failure's cause excepted, since that act is the drill.
- Pre-empting upstream's shape before measuring it. The per-task review pair
  stays, and its findings are counted.

## Constraints

- **Gas City 1.5.1, bd 1.3.2, Dolt 2.6.2**, pinned in pentaxis93-nix-config;
  gascity-packs at `0b0d962`. A pin bump is a reviewed deploy, never a build
  from head. The gc this change delivers is that release built from source
  with one patch, and the derivation returns to upstream's tarball at the
  first release carrying #7497.
- **Where the gc lives.** `modules/gascity/packages.nix` in
  pentaxis93-nix-config fetches the release tarball by URL and SHA-256; it is
  the operator's repository, not a rig, so its part is worked by a hand the
  Mayor starts. Its deploy restarts Babbie and runs from a workstation,
  through weforge-infra's procedure, as a proposal with a deadline.
- **graph.v2 as shipped.** `needs` orders and does not gate on outcome;
  `condition` reads launch variables, not runtime metadata; the separate
  drain reads no `on_item_failure` policy (it is consulted by the shared
  drain alone); work is handed out by bd's readiness (a pool's work query
  and demand run `bd ready --metadata-field gc.routed_to=<role>`, and the
  control dispatcher reads bd's `is_blocked`), which counts any closed
  blocker as satisfied whatever its outcome, so gc's own rule against a
  blocker closed `gc.work_outcome=blocked` does not hold work there, while a
  blocker in bd's `blocked` status does; a failed child of a loop iteration
  aborts its scope (`gc.on_fail=abort_scope`), and a check gate counts a
  failed iteration as a spent attempt; a workflow
  whose step never becomes ready sits open with no time limit and no sweep;
  `gc convoy delete --force` on a build root closes the root, its steps and
  the drain control, and not the item workflows, which are molecules of their
  own linked by `gc.drain_control_id`.
- **The pack's layers and surfaces.** A rig's four layers sort `gc` <
  `superpowers` < `weforge-method` < `weforge-superpowers`; the two WeForge
  packs never ship the same relative asset path; a prompt replaced at the same
  relative path in a higher layer is upstream's listed stable interface
  ("basic asset shadowing"). The pack's commands are `run.sh` stubs that exec
  a Rust program on Babbie's `PATH`, so a new program reaches the city by a
  nix-config input bump and a rebuild. Programs are Rust (weforge-commons ADR
  0014).
- **The dispatched route** is `superpowers-build-from-convoy` for every rig
  part, on the city's pins of the day. Codex Sol runs the pinned roles, and
  its usage is only partly in gc's log, so a measurement on Codex reads the
  rollouts under `~/.codex/sessions`.
- **Public text names the change by its slug**; store identifiers stay in the
  store. This document names findings by their titles.
- **The checks**: `nix flake check` for the pack; `gc lint .`, `gc doctor`
  with both `formulas-win` checks and the city starting and syncing for the
  city; nix-config's own checks for the gc build, and `gc version` on Babbie.

## Approaches

Fifteen choices were laid out in the brainstorm and settled there, one at a
time; the design records each as it stands. Three set the shape.

**How the city's gc comes to carry #7497.** Three ways were weighed. A
1.5.1 build from source with the one commit applied: the Go code and its
tests apply cleanly onto the tag, the only conflicts being twelve generated
golden snapshots and a contributor note in a file the tag lacks; it keeps the
tested release plus the one fix within the arc's constraint. Moving the city
to upstream `main`: it would also bring the drain's predecessor-failed stop
and the cancel cascade, but `main` is 1,560 commits past the release on a
line the release diverged from by 172, nothing in the city has run it, and it
is the build from head the constraint forbids. Waiting for the next release:
no date, and no chained build finishes meanwhile. The operator chose the
first, with #7497 alone riding; a series of cherry-picks is a fork to
maintain, and the drain stop has an answer in the pack already.

**How an item parks.** Three mechanisms were weighed. Parking in Gas City's
own vocabulary: the lane holds its step in bd's `blocked` status with
`gc.work_outcome=blocked` and a reason, mails the Mayor once, and readiness
does the rest, holding the item, the drain and the build in place with the
worktree intact. Failing the item as upstream does, plus the mail, which ends
the build and makes every resume a new run. Exec check gates that classify a
failure, which is machinery at every seam for a judgement the lane already
makes when it writes the error. The operator chose the first. A park is never
a close: a step closed failed, whatever its metadata, releases its dependants
to bd's readiness, aborts a loop's iteration and spends a gate's attempt, as
the plan's spike showed in a scratch city.

**Whether to prepare an upstream contribution.** The arc's convention is that
glue upstream lacks is prepared as a contribution and filed by the operator,
one at a time. The operator set it aside for this change: WeForge is new in
the ecosystem, a contribution checked in haste costs more standing than it
buys, and the two pieces here are each a paragraph of prompt text, one of
which upstream's `main` already makes moot. Contributing smoothly as we work
stays an aspiration for when the work has matured. The convention stands for
the arc; this change departs from it on the operator's word, and names the two
pieces as upstream's to have, so that the pin bump that takes a fix retires
the copy. The same holds for the wording part 3's first run found wanting:
Superpowers' task review stores its context path on the workflow root, and two
of its reviewers' prompts do not say so; the integration pack's copies add
"from workflow root metadata", four words, and the fix is upstream's to have.
So too for the wording part 3's second run found wanting: Superpowers'
`implement` and the base's `finalize` are gated on an artifact path that the
check reads from the workflow root, and the base's `repair-review` records
the repair status that `finalize` and publish read there, while none of the
three prompts names the root as that record's destination and Gas City's
worker role lets a worker update only the bead it claimed; the integration pack's copies name the root in
upstream's words for such a record. So too for the rule part 3's third run
found Codex keeping where a prompt does name the bead: Gas City's worker
role, the fragment every gascity and Superpowers role includes, says "Use
no bead id except one from immediately preceding claim" and "Update or close
exactly one explicit claimed bead id", and the run operator refused
the WeForge pack's stacked `prepare-worktree`, which records on the workflow
root and the source anchor; the integration pack's copy of the fragment keeps
both rules and adds one exception to them: a bead that the claimed bead's
description or result contract tells the worker to update is updated, by the
id the contract gives or tells it how to find, and never closed. A pack's
fragment replaces gascity's of the same name because Gas City loads the
layers' fragments in binding order and a later definition wins, not by the
gascity pack's stable override interface, which names assets and formulas
only. Nothing in the city waits on upstream, which is what the convention
was for.

The other twelve choices are recorded in the design where each lands: the
drain's gate, the resume, the stop, the review's gate, the publish repair, the
parked merge's way back, the ceremony, the effort target, the bridge, the
parts and their order, the drill, and the findings' disposition.

## Design

### The gc

pentaxis93-nix-config's `packages.nix` builds `gc` from the v1.5.1 source
with #7497 (`2f9b10d5c`, "keep expanded latches out of worker claims and
demand") applied as a patch: the Go changes to `build_desired_state.go`,
`cmd_hook.go`, `cmd_hook_claim.go` and `workquery.go` with their tests, which
apply cleanly; the twelve golden snapshot files regenerated or their tests
excluded from the build's check, as the builder finds cleaner; the
contributor note dropped, since its file does not exist at the tag. The build
is the release's own form, `CGO_ENABLED=0`, static, with `main.version` set
so that `gc version` on Babbie says which 1.5.1 it is. The derivation says in
its comment that it returns to upstream's tarball at the first release that
carries the fix, and names the commit.

The deploy is weforge-infra's standing procedure: the input bumped,
`tests/run`, `.#metal-1` deployed from a workstation, detached, with
deploy-rs confirming. It restarts Babbie, so it is a proposal with a deadline
through the Mayor's channel, never a wait. After it, a chained dispatched
build can finish, and the first one that does, part 3 below, is the fix's
proof before the drill.

### Parking in Gas City's vocabulary

A failure is **outside the code** when the same command would fail on a
correct tree: a tool or command missing, no space, a host or service
unreachable (the compute client, the store, the forge, a registry),
permission denied, a resource exhausted, an infrastructure timeout. A compile
error, a failing test, a lint finding or a flaky test is the code's, and the
lane keeps working it. The test a lane applies is one sentence: can this be
changed by editing the repository? Two clauses keep the test honest in both
directions. A lane never works around the environment by editing the
repository: no change to build routing, Nix or Cargo configuration, test
runners or environment scripts to get past an unreachable host, a missing
system tool or an exhausted resource; such a failure parks. And a missing
command or permission error that the worktree's own changes introduced
(`weforge.worktree.base..HEAD`, a script path, a binary's name, a mode bit)
is the code's, and the lane fixes it.

A lane that meets such a failure **parks**: it sets its step's status to
`blocked`, records `gc.work_outcome=blocked` and `gc.failure_reason=<class>:
<the command's first line of error>`, clears the step's assignee, sends one
`gc mail send mayor --notify` whose subject carries the change's slug and
whose body names the rig, the task's title, the step and the reason, with no
store identifier, and ends without closing the step or writing `gc.outcome`.
The status then holds everything downstream: the item's next step is never
offered, the item root stays open, the separate drain waits for it, and the
build's `prepare-review` waits for the drain; inside a loop, the iteration's
scope check and the loop itself wait. The build stands at the exact step, the
worktree and every commit made so far in place, with no time limit; nothing
in gc sweeps it.

The rule is prompt text, stated once and placed in the steps that run commands
in Superpowers' item and review formulas: `verify-test-fails`,
`verify-test-passes` and `implement-change` of `superpowers-development`; the
two review lanes and the two apply-findings lanes of
`superpowers-task-review`; and `request-code-review`, `gap-analysis-review`
and `process-code-review` of `superpowers-code-review`. A reviewer whose
verification command fails outside the code parks the lane instead of
recording the failure as a finding, which would send the item back through the
loop the rule exists to stop. Each is an asset shadow in the integration pack
at upstream's relative path (`assets/workflows/<formula>/<step>.md`),
upstream's text with the paragraph appended, recorded in the pack's
`upstream.toml` with the file's digest and the appended text so that the tests
prove the copy differs from upstream by nothing its record does not name. Two
of them, the task review's `spec-compliance-review` and `code-quality-review`,
are already copies that say where the review context path is (Approaches), so
their copies carry that one substitution and the paragraph, and their records
both. The record's form grows one field for an appended paragraph beside the
substitution it already has. Nothing of gc, the base formulas or the neutral
pack changes for this.

The record of the decision is a new ADR in this repository, 0023: a failure
outside the code parks the work in Gas City's own vocabulary, and a park
resumes in place by setting the parked step open again; the same rule governs
items, the review suffix and the publish helper.

### The chained drain

A chain stops at a failed item without any new mechanism, because the pack's
stacked `prepare-worktree` is already the gate. When an item fails for the
code's reasons, its root closes `fail`; gc expands the dependant's workflow;
and the dependant's first step, the pack's `prepare-worktree`, requires every
blocker `closed` with `gc.outcome=pass` and fails closed otherwise, before
any implementation is done and before any review. Since `needs` orders and
does not gate, the dependant's later steps still become ready one after
another and each fails on the missing worktree before the item closes
`fail`: the Superpowers integration's first drill measured that cost for one
dependant as 27 beads, 3 sessions, 16 minutes and 10k output tokens, with no
review. A parked item never reaches this path, since its root stays open.
The integration pack's README and this document say so, and name upstream
`main`'s predecessor-failed fix as what retires that cost at the pin bump.

The arc record's remedy, `on_item_failure = "skip_remaining"` on the separate
drain, is withdrawn: 1.5.1 reads the policy in the shared drain alone, and in
separate mode `continue` and `skip_remaining` behave identically.

### The convoy review on a failed drain

The base's `prepare-review` prompt is shadowed in the neutral pack at
`assets/workflows/build-from-convoy-base/prepare-review.md`. On a passing
drain it does what the base's does. When any item did not pass
(`gc.build.implementation_drain_outcome=fail`, or an item root closed other
than `pass`), it records the failed items and their reasons on the build
root, sends one mail to the Mayor with the slug, and holds: the step stays in
bd's `blocked` status with `gc.work_outcome=blocked`, its assignee cleared,
and is not closed. The review expansion, `repair-review`,
`finalize` and `publish` never become ready, and the passed items' commits
stand in their worktrees. This hold differs from a parked step: the drain and
the failed item's root are already closed, so setting `prepare-review` open
would only hold again. Its way back is the fallback of the next section, and
its mail says so: the Mayor fixes or re-plans the failed task, stops the
build whole with `weforge-stop`, and re-slings the same convoy, whose drain
skips what passed. The step is methodology-neutral and so is its shadow,
which is why it is the neutral pack's; the two packs never ship one path.

The consequence accepted: on a failed drain, `finalize` never writes
upstream's `status: blocked` final report with `gc.restart.*` metadata. Those
restart entrypoints are upstream's resume, which the city does not use; ours
is the re-sling of the convoy, and the park's record is on the root and in
the Mayor's mail.

### Resume

A park resumes in place by one act of the Mayor's, once the cause is gone:
one update sets the step open, clears its assignee and removes the park's
two keys, `gc --city <city> bd --rig <rig> update <step> --status open
--assignee "" --unset-metadata gc.work_outcome --unset-metadata
gc.failure_reason`. The keys go in the same act because they would otherwise
outlive the park: a step that parked, was resumed and then failed for the
code's reasons would still carry `gc.work_outcome=blocked`, misreporting a
code failure as a park. The step's blockers are already satisfied and its
`gc.routed_to` still names its role, so a worker claims it and runs it from
its prompt in the item's worktree; clearing the assignee in the same update
keeps the step's continuation group. When it closes `pass`, the item, the
drain and the build go on. Nothing earlier re-runs, not even the item's own
earlier steps. A continuation group pins a step to a session only while that
session lives: gc releases the pin on the next reconciler tick after the
session closes, so a resumed step is never refused on affinity.

The fallback, when the hold is `prepare-review`'s on a failed drain, or when a
resume does not progress: the Mayor first stops the build whole with
`weforge-stop`, since an open root with the same key makes a re-sling return
the existing root and do nothing, and since each convoy member stays reserved
to the closed drain (`gc.exclusive_drain_reservation`) until the stop releases
it, and a new drain refuses a member reserved to another; then it re-slings
the same continuation over the same convoy. A closed root does not match the
sling's idempotency key, so a new workflow starts; the drain skips every
member already closed, so a passed task is neither re-run nor counted. The
stacked `prepare-worktree` meets the parked task's worktree on this retry: it
keeps the worktree only when its `HEAD` is the recomputed base and its tree is
clean, and when the worktree is ahead of the base or holds uncommitted work
(Superpowers commits only when it records the item's result) it keeps what it
holds at a ref, `refs/weforge/parked/<source anchor>/<UTC time>`, records the
ref on the source anchor, and resets the worktree to the base, so that
`verify-test-fails` starts from a tree in which the task is not yet
implemented and `propose` later reads only the retry's commits. (The base is
recomputed from the blockers or the forge's head, never read from the reused
worktree; when the forge's head has moved under an unblocked task, the
existing check fails closed and names it, and the Mayor removes the worktree
before the re-sling.) The fallback re-runs that one item's lane and review
pair, never an earlier task or stage.

The Mayor's rule, written into its fragment as it stands: a park's mail names
the step and the reason; the Mayor removes the cause when the documents allow
(as it freed the compute host's mirrors and Babbie's store before), and
otherwise sends a proposal through door 3, an act only a hand outside the
city can do, with `waits`; then it resumes in place by the one update, and by
the stop and re-sling when the hold is `prepare-review`'s or the resume does
not progress; a parked build is never an escalation in itself.
Two more sentences join the fragment: a part's blocking edges must form one
chain, since the stacked worktree joins nothing, and the Mayor checks the
edge shape before the sling; and a session the Mayor created that has not
started within the reconciler's ten-minute lease is closed and created again.
The fragment's sentence on expired claims names gc's two mechanisms, the
orphan sweep for a dead holder and lease recovery for an expired lease.

### Stopping a build whole

`gc weforge-method stop <build root>` is a pack command backed by a Rust
program, `weforge-stop`, beside the hand. It reads the build root, its drain
control's `gc.drain_manifest.v1` for every item root, and
`weforge.publish.helper_root` when publish launched a helper; it runs `gc
convoy delete --force` on the build root first, so that the drain control is
closed and nothing above the items can advance, then on the helper root, then
on each item root in the reverse of the manifest's order, a dependant before
its blocker, since a root closed `skipped` releases its dependant's first
step; it then sweeps for any open bead whose `gc.drain_control_id` is the
drain's or whose `gc.root_bead_id` is one of the roots it closed, and closes
what it finds; it then releases each convoy member's
`gc.exclusive_drain_reservation` that names the drain control it closed, since
only the drain's own terminal handlers release its reservations, a forced
delete releases none, and gc's drain refuses a member reserved to another
control, so that a re-sling's drain could not start; a reservation naming
another drain is left. Beyond that release it touches neither the part's tasks
nor the input convoy, so the same convoy can be re-slung; and it prints what
it closed and released and which sessions held claims on it, so that the Mayor
can read them in `gc session list`. It is tested against the test double in
the order it closes. The README marks it as retiring when the city's gc
carries #7944, whose run-cancel walks the item workflows and whose claim gate
closes any step under a settled root.

### Publish takes a build's commits from the worktree record

`propose` (`assets/workflows/publish/propose.md`, step 2) takes each convoy
item in order and reads its source anchor's `work_dir` and
`weforge.worktree.base`, which the pack's `prepare-worktree` stamped; the
item's own commits are `git -C <work_dir> rev-list --reverse <base>..HEAD`.
An item whose anchor lacks those records, whose worktree is missing or is not
a worktree of the rig's repository, whose base is not an ancestor of its
head, or whose range is empty (`base` equal to `HEAD`: a task that closed
`pass` with no commit, which `is-ancestor` alone accepts), is a blocker, and
the step fails with that reason. For a chained item the step also requires
that its `weforge.worktree.base` equals its blocker's `HEAD` (the anchor
named by `weforge.worktree.stacked_on`), so that a stacking mismatch fails
here with its reason rather than as a cherry-pick conflict. Trace entries are no
longer read for commits; when the final report carries `git:<sha>` entries,
each must be among the commits found, and a disagreement fails the step. The
source of truth is the tree the review approved.

### A parked merge's way back

The way back is the same resume, and it needs the helper to park rather than
end. Today a terminal failure in `push` or `open-pr` closes the step failed,
the helper's finalizer closes the helper root, the pointer reads the terminal
outcome and closes the build's publish step failed: nothing is left to
resume. So the helper's failure handler parks the way an item does: it holds
the failing bead, the `push` step or `open-pr`'s iteration, in bd's `blocked`
status with `gc.work_outcome=blocked` and the reason, its assignee cleared,
and records `gc.build.publish_status=parked` and the reason on the helper
root beside the records it keeps today, so that the helper's
`workflow-finalize` never becomes ready, the helper root stays open, and the
pointer step keeps waiting as it does through any publish. The mail is
unchanged, one per park.

`open-pr` runs behind a check gate (`merged.sh`, `max_attempts = 1`) whose
work is an iteration bead. A parked iteration is never closed, so the gate
sees no failed attempt, and the resume re-runs the same iteration as the same
attempt: one helper serves the build throughout. A step that closed `pass`
and must run again is reopened with `gc bd reopen`.

The Mayor, reading the park's mail and `weforge-forge state`, records
`weforge.publish.resumed_at=<UTC>` on the helper root and resumes: for a
transient refusal (the forge or node unreachable, the attempt marker set with
no result), `open-pr`'s iteration alone, by the one update; for a moved
target or a changed tree, `push` first, reopened and left to close `pass`,
and then `open-pr`'s iteration, in that order, so that `open-pr` merges the
updated proposal. Two prompts change:

- `push`, finding a recorded proposal whose base is no longer the forge's
  head, or whose items' commits have changed, makes a fresh delivery
  worktree from the forge's head, cherry-picks the
  items' commits again, re-runs the checks, and updates the same proposal's
  revision with `weforge-forge propose --id`, never a second proposal; it
  records the new base, tested commit and revision.
- `open-pr`, finding `weforge.forge.merge.attempted` set, reads the forge's
  state; a merged proposal at the tested head is the success path as today;
  an open proposal whose current revision's head is the recorded tested
  commit, with a resume marker newer than the last attempt's time, is merged
  once more, and the attempt's time is recorded, so that one attempt per
  resume is the invariant in place of one attempt ever. A head that is not
  the recorded tested commit is a park, not a merge. A refusal after a resume
  mails again, the dedup key carrying the resume's time.

The pointer step is unchanged: it closes on the helper's terminal outcome as
it does now, and a parked helper has none yet. The forge program is
unchanged.

### The bridge publishes

The bridge loses its second job: the `bd reclaim --older-than 16h` call, its
constant and its test go. ADR 0020's consequences and the README say the
bridge does not touch claims. A claim that neither of gc's mechanisms releases
is a finding for the Mayor to file when it is seen.

### The ceremony and the effort target

Superpowers' item runs as shipped: the TDD lane, the two-review pair with its
fix hops, the close. Seven tasks have completed it, one with findings applied
and none with a required finding on record, which is too little to remove a
stage Superpowers itself prescribes; and the one task measured on the
continuation was cheap. The proof run records each task's review findings, as
the integration's method already does, so that the lighter-item question is
decided on more data by the change after the proof run.

**The base is re-measured first.** The pilot's second run, 4.6M output tokens
for six tasks, is the usage log's sum over every worker session of the whole
run, design, spec, plan and gates included; the integration's figure, 38.7k
output tokens for one task, is attributed per task by claim window. Both
runs' beads are in the stores. The plan's first task runs the integration's
`measure.py` over the pilot's run 2 in weforge-commons' store, per task, TDD
lane and review pair apart, and records the result in the arc's evidence
beside the 4.6M. The target is set now in absolute terms; the re-measurement
says how far the pilot's per-task figure stands from it, and the evidence
says why the whole-run figure was not comparable if it was not.

**The target, per task**, measured from `prepare-worktree`'s first claim to
`close-source-anchor`'s close, tokens attributed by claim window with the
unattributed share reported, on the models the city pins that day, comparisons
held within a provider:

| Measure | Target | Beside |
| --- | --- | --- |
| Wall-clock | ≤ 60 minutes | pilot 74 to 111; integration 44 |
| Output tokens | ≤ 100k | pilot about 770k (whole run ÷ 6); integration 38.7k |
| Session hops | ≤ 12 | pilot about 6; integration 10 |
| Beads | as the ceremony makes them, about 25 | pilot 25; integration 25 |

**Per run**, apart from the drain: the convoy review, finalize and publish
together ≤ 90 minutes; sling to merge ≤ 60 minutes × tasks + 90; no hand
between them. Each review lane's required and advisory findings are recorded
per task and for the convoy. On Codex the measurement reads the rollouts under
`~/.codex/sessions`, since gc's reader keeps a fixed 64 KiB tail; the caps
apply to what the rollouts show.

### The drill

After the pin moves, the Mayor slings the integration's drill part again:
"weforge-method: rust-shop's deferred review findings", three chained tasks
with their build inputs already on `main`, run from the start (the archived
patches of its earlier commits are not applied, so the lane does its own work
and the stacked worktree runs between tasks). It runs on the city's pins of
the day, nothing being compared this time.

The deliberate failure: Babbie's builds are cut from the compute box for the
drill's window, so that `cargo`, which builds on compute-1 over SSH, fails
"cannot reach the compute pool" in the first task's `verify-test-fails`: the
pilot's class of failure, controllable and reversible. Babbie has no compute
client service to stop (`cargo` is the client, reading a root-owned
configuration), so the cut is an nftables table on Babbie that rejects its
TCP to the compute box's SSH port with a reset, set with root by a hand the
Mayor starts for the drill, together with a root timer that removes it. The
lane parks the step, and the mail reaches the Mayor. The Mayor makes no
change to Babbie's firewall, so the park becomes its proposal through door 3
with `waits`, which reaches the operator's phone through the channel; the
operator, or the timer set with the cut when the operator's seat is not
needed, lifts the cut; the Mayor resumes the step in place by the one update.
The build then runs through the remaining tasks, the convoy review, finalize
and publish to a merge, with no hand between the sling and the merge but the
cut's lift.

If the resumed step is not claimed and run, the Mayor stops the build whole
with `weforge-stop` and re-slings the same convoy; the fallback is recorded
as what ran, the change still completes if the build then merges with no
further hand, and the in-place resume stays open as a finding.
The run is measured by the integration's method, read from the rollouts, and
recorded against the target as the first figure on Codex.

### The arc record

Two sentences of the arc record are revised with this change's spec: change
5's remedy "gc 1.5.1's `on_item_failure = "skip_remaining"`, which upstream's
separate drain omits, a one-line fix and a contribution candidate" is
withdrawn, since the separate drain never reads the policy; and the
convention "Upstream is prepared, never filed" gains the note that this change
prepares none on the operator's word, the convention standing for the arc.

## Findings this change takes

Taken under this change's epic at P1, closed on the merge that answers each:

- Gas City's dispatcher routes a workflow's latch bead to an implementation
  worker, and the drain records the item failed. Closed by the gc deploy and
  the first chained build that finishes on it (parts 2 and 3).
- publish helper (pack): propose reads an item's commits only from `git:<sha>`
  trace entries, which no producer is bound to write. Part 3.
- superpowers-build-from-convoy: the convoy review runs after a failed
  implementation drain and iterates on nothing. Part 3.
- publish helper: a parked merge has no way back. Part 3.
- weforge-bridge runs `bd reclaim --older-than 16h` in every scope every ten
  minutes, and no document says so. Part 3.
- do-work (pack): a task blocked on two independent tasks of its convoy can
  never start. Taken as a rule, not a mechanism: the fragment and the README
  state the chain constraint, and the Mayor checks the edge shape before the
  sling. Part 3.
- Gas City's session reconciler never started a session created after the
  supervisor's restart. Taken as one sentence in the fragment; the bug is gc's
  and is not filed. Part 3.
- superpowers-task-review: the spec and quality lanes are told to read
  `gc.superpowers.task_review_context_path` without being told it is on the
  workflow root, so a Codex reviewer reads its own bead and the review loop
  exhausts. Found in part 3's first run; closed by the integration pack's two
  copies, merged before part 3's re-sling.
- superpowers-development: the implement step's gate reads the summary path
  from the workflow root, but its prompt does not say to write the root, and
  Gas City's worker role forbids any write but the claimed bead, so a Codex
  implementer refuses and the gate exhausts. Found in part 3's second run;
  closed by the integration pack's copies of `implement`, `finalize` and
  `repair-review`, which name the root, merged before part 3's next re-sling.
- Gas City's worker role allows updates to the claimed bead alone, while steps
  on the continuation's path must record on the workflow root or the source
  anchor; Codex keeps to the role and refuses, even where the prompt names the
  bead. Found in part 3's third run, on the stacked `prepare-worktree`; the
  city moved its six implementation roles to Claude meanwhile. Closed by the
  integration pack's copy of the role, which names the beads a step's
  contract may write, once the city's pin carries it and the roles run Codex
  again.
- `gc convoy delete --force` leaves each convoy member reserved to the closed
  drain, so a re-sling's drain refuses them. Found when the Mayor stopped part
  3's first run by hand; `weforge-stop` releases them. Part 3.

Not taken: Codex sessions' model calls are missing from gc's usage log. It
stays open under the arc's label with its cause recorded; this change's
measurement reads the rollouts, as the finding's note says.

Rejected: none. Relabelled to another change: none.

## Parts, in order

1. **pentaxis93-nix-config, the gc build.** `packages.nix` builds v1.5.1 from
   source with #7497 applied. A hand the Mayor starts, since the repository is
   not a rig. Checks: the repository's own; `gc version`.
2. **weforge-infra, the deploy.** The `pentaxis93-nix-config` input bumped,
   `tests/run`, `.#metal-1` deployed from a workstation as a proposal with a
   deadline. A hand. After it, chained builds finish.
3. **weforge-method, the neutral pack.** `propose` reads the worktree record,
   with the non-empty range and the chain assertion; the helper's park
   contract and the resume rules in `push` and `open-pr`; the stacked
   `prepare-worktree`'s retry behaviour (the parked ref and the reset to the
   base); the `prepare-review` shadow; the bridge without reclaim;
   `weforge-stop` and its command; the fragment's three rules and its reclaim
   sentence; ADR 0023 and ADR 0020's amendment; README and delivery.md.
   Dispatched through `superpowers-build-from-convoy`: the first chained
   build on a gc with #7497. Checks: `nix flake check`.
4. **weforge-method, the integration pack.** The parking paragraph as asset
   shadows of the ten command-running prompts (three of the item lane, four
   of the task review, three of the convoy review), with `upstream.toml`
   entries and the tests' appended-paragraph form; the README's account of
   the chain gate and the park, and of the two pieces that are upstream's to
   have. Dispatched, a second convoy. Checks: `nix flake check`; `gc lint` on
   the pack.
5. **pentaxis93-nix-config and weforge-infra, the second deploy.** The
   `weforge-method` input moved to part 3's merged commit, which holds every
   program change, `tests/run`, deploy from a workstation. `weforge-stop` is
   on Babbie's `PATH`. Hands. It runs after part 3 and before part 4, so that
   part 4's build has `weforge-stop` for its recovery.
6. **weforge, the city.** The pin for both packs moved twice under the arc's
   pin convention: to part 3's merged commit after part 5's deploy and before
   part 4 is slung, and to part 4's merged commit before the drill; each time
   `gc lint .`, both `formulas-win` checks and `gc doctor`; with the second,
   the arc record's two sentences. The Mayor's hand.
7. **The drill**, as above, then evidence section 5 in the arc's record,
   written in the form of sections 1 to 4, with the re-measured base, the
   drill's measurement against the target, and the findings' closes.

The parts run in the order 1, 2, 3, 5, the pin's first move, 4, its second,
7. Parts 3 and 4 are two convoys in one rig, each under six tasks; part 3's
build stands alone as the fix's proof. Parts 1, 2, 5 and 6 are by hand
because their repositories are the operator's or the city's own, or the act
is a deploy; nothing in them is slung.

## Completion

The change is complete when:

- the city's gc carries #7497 (`gc version` on Babbie names the patched
  build), and a chained dispatched build (part 3) has merged with no hand
  between the sling and the merge;
- every pack part is merged, the pin has moved to the merged commit, and `gc
  lint .`, `gc doctor` and both `formulas-win` checks pass;
- the drill ran as its section says: the park, the Mayor's proposal on the
  operator's phone, the cause removed, the item resumed in place (or by the
  recorded fallback), and the build merged through the pack's publish with no
  other hand; its measurement is in the arc's evidence against the target,
  beside the re-measured base;
- the eleven findings taken are closed on their merges;
- ADR 0023 is in the series, and the arc record's two sentences are on
  weforge's `main`.

A drill whose build needed a hand beyond the cut's lift is a finding,
and the change stays open until a run passes.

## Left to the builder

- The patch's exact form in nix-config: a `.patch` of #7497's Go changes with
  the golden files regenerated or their tests excluded; the version string
  `gc version` reports.
- The exact metadata keys and times of the resume marker and the attempt
  record on the helper root, and the dedup key's form.
- The parked ref's exact name and what the source anchor records about it.
- `weforge-stop`'s output format and exit codes, within the pack's programs'
  conventions.
- The parking paragraph's wording, written once, and the `upstream.toml`
  record's field for an appended paragraph with its test.
- The `prepare-review` shadow's exact text beside the base's.
- How the re-measurement finds the pilot's run 2 beads and sessions in
  weforge-commons' store and the usage log.
- The drill's proposal text and deadline, and whether the timer or
  the operator lifts the cut.
- Which sessions `weforge-stop` names and how.

## Inputs

- The handover brief in the operator's outline, the brainstorm's only context.
- weforge at `331bd95`: the arc record, the arc's evidence (sections 1 to 4),
  the pilot's evidence (the two runs, the gates, the item roots, the cost, the
  gap catalogue, the verdict), the cold read's report, `city.toml`, the
  Mayor's prompt.
- The city's store: the seven findings under `parking-recovery` with their
  notes, and the Codex usage finding under the arc's label.
- weforge-method at `d1f486c`: README, `docs/delivery.md`, the `do-work` and
  `publish` formulas and their six prompts, the Mayor's fragment, the
  commands, ADRs 0018 to 0022, the Superpowers integration's spec and plan
  (the spike, the decisions, Part 4, Left to the Mayor), the integration pack
  whole, `docs/upstream/`.
- The integration drill's archive under
  `/var/mnt/scratch/archive/superpowers-integration/`: both runs' beads,
  events, usage and reports, and the leftovers.
- gascity-packs at `0b0d962`, from the city's pack cache: the gascity README's
  methodology contract and stable override interface, `build-from-convoy-base`,
  `build-from-review-base`, `implementation-base`, `do-work-item`, their
  prompts, the five Superpowers formulas on the continuation's path and their
  prompts, `implementation-review-approved.sh`; the core pack's
  `orphan-sweep` order and `mol-do-work` formula from gascity at `2e643dc`.
- Gas City's source at v1.5.1 and upstream's head, read for #7497's diff and
  its application to the tag, the release build, `dispatch/drain.go`, the
  readiness rule, the sling's idempotency key, `convoy delete`, the
  finalizer, `bd reopen`, the Codex usage reader and the session reconciler.
- pentaxis93-nix-config `modules/gascity/packages.nix`.
- weforge-commons at `298b062`: CONTRIBUTING.md, ADRs 0015 and 0016.
- The operator's words on record: no formal approval gates; never hold
  finished work for a go; no step of the city's waits for the operator's
  word; the operator enters by attaching to a session or by the Mayor's
  proposal on their phone; and, in this brainstorm, no upstream contribution
  for now.
