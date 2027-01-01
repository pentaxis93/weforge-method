# Native pipeline implementation plan

Date: 2027-01-01. Slug: `native-pipeline`. Home: weforge-method.

Prepared for the Mayor's approval. Revised after the first critique and
elegance gate by Gemini Neon High. The revision keeps the existing helper
handoff, uses the build's existing graph and links to identify the record
layout, and puts the live proofs in the Mayor's delivery work.

**Spec:** `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`, recorded at
`f6da886f44eaaee37d59ec0efa714659602e1144`.

> Each task's bead carries the task section alone. Read this plan and the
> approved spec from weforge-method before implementing. The spec governs.
> Use the city's Superpowers test and review flow where the Mayor slings a
> convoy. A task states the result and the evidence it owes. Its worker
> chooses the implementation from the code that stands when the task runs.

**Goal:** Build and review the tasks of a part in one worktree on one branch,
and publish that part from the build that reviewed it.

**Architecture:** Keep `superpowers-build-from-convoy` and its upstream shared
drain. First make the shared lane safe to opt into. Move publication onto its
build root after the live proof, then remove the separate lane after it finishes
the work already begun there. Gas City's patch series, the two packs' Markdown
prompts and TOML formulas, Rust forge and store readers, and Nix checks are the
implementation surfaces.

## Rules across all three landings

- A part's tasks build on one another. Keep independent work separately
  landable. Each task leaves committed work and evidence its successor can
  consume. A code failure stops the drain. An external refusal parks the step
  without an outcome so the drain can continue from it.
- A build may outlive either of the first two landings. Keep its long prompt,
  task formula, check and publish helper reachable until it finishes. Carry
  both old and new records during the transition. Old-lane work stays on its
  original lane until it lands or its owner gives it up.
- A build's public writes go through `weforge-forge` after the applicable secret
  scan. Publish merges only the change that passed project checks and
  independent review. The city's merge autonomy still decides who may merge.
  Public text uses the slug and names no store ID.
- A part owns its branch, worktree and parked refs. An automatic step neither
  resets an unfinished task nor removes its work. The Mayor settles a restart
  that finds unfinished work. A worker reclaim within a running build keeps
  the work already there. A session, role and model family are traceable at
  each claim. Review belongs to another family.
- Check commands run from the worktree or scratch checkout they test. Run
  `weforge-check` on committed flake changes and wrap heavy uncommitted tests
  with `flock /var/mnt/scratch/heavy-run.lock`. Review the finished part for
  elegance and correctness on its landing head. Derive plans in order and
  read the derived task briefs before slinging them.

## Library

The plan needs the same answer as the spec's Library section about keeping an
integration batch small and bringing a moving main into it. That reading
supports the division into small landings and testing the joined tree before
it can land. The proofs below take their failure cases from the approved spec
and their controls from the installed programs. The private record is
`pentaxis93-library: citations/weforge-method/2027-01-01-native-pipeline-design.md`.
It lists no corrections.

## Repository checks

These checks use the city's Gas City 1.5.1 and the gascity-packs revision
`0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`. Record the installed versions again
when the proof runs.

| Claim in the spec | What the repository and city show | What the plan needs |
| --- | --- | --- |
| #7634 with its tests on the full series | See Backport evidence below. | Part 1 carries the verified backport. The shared lane stays off until the deployed binary has it. |
| Every pool role starts in `work_dir` on all harnesses | `internal/dispatch/drain.go` passes the task path to the item graph. `cmd/gc/session_lifecycle_parallel.go` resolves stamped and assigned work dirs in prepared starts, but a reused session is already running and can have a different current directory. Source and current formula compilation do not establish three live harnesses' behavior. | Each prompt enters the recorded path explicitly. The scratch proof records fresh and reused roles' start cwd and actual worktree for Claude, Codex and Antigravity. |
| `../assets/…` exec checks shadow like prompts | `internal/formula/parser.go` uses `winningAssetPath` for both. Its check-path tests cover layer priority and fallback. The installed shared task compiles to an absolute path to the gascity pack's artifact checker. | After adding inline publish, the compiled gate path must name the WeForge script under both city and rig import arrangements and the dispatcher must run it successfully. |
| GitHub's behavior for a topic with a merge | GitHub replays commits individually without a merge commit and disables a rebase where it cannot perform one safely. The adapter today prefers rebase before merge and squash. The robust selection is based on reachability and allowed methods, without depending on the exact GitHub message for a rejected replay. [GitHub's pull request merges reference](https://docs.github.com/en/pull-requests/reference/pull-request-merges) | Test the method chosen and refusal before the merge API call. The spec leaves the existing target-movement race with the adapter's separate finding. |
| Shared task summary reaches the artifact check | The installed shared item declares `gc.implementation.summary_path` first in `gc.build.artifact_path_keys`; gascity's `build-artifact-valid.sh` reads that field from the step and looks up the resolved path on the root named by `gc.root_bead_id`. The current shared prompt does not explicitly say to write the path there. | Stamp it on the root before closing `implement-item` and test the actual verifier. |
| Pin is the only cache-prune entry | `src/pin.rs` applies prune at the end of a move. `src/close/sweep.rs` also applies it from the explicit compatibility sweep, documented in `commands/close/help.md`. No scheduled close-sweep call was found in the city's and pack's orders or timers. `gc import prune --apply` itself is of course callable. | Protect the normal pin path. If an applicable sweep remains installed, cover it while it can prune live prompt paths. There is no reason to introduce a second automatic pruning path. |
| No outside reader of the publish helper | Tracked source searches across the city and its registered rig checkouts found no active reader of `weforge.publish.helper_root`, `weforge.publish.caller_root` or `gc.build.publish_status`. The city's only match was historical pilot evidence. | At Part 3 repeat the search on the landed revisions and check any new readers from delivery. |
| Resumed sessions caused no harm, no `gc/*` branches, two tasks ended early | The checked-out rig repositories and fetched remote-tracking refs had no `gc/*` branch. The prune order targets that prefix. One day's records establish the two short tasks, and give no basis for a universal claim about resumed sessions. | Keep the upstream prune order and current wake policy. The implementation and Verify prompts cover the observed early exits. Prove resumed work behavior directly below. |

### Backport evidence

The exact upstream commit is Gas City's `792305a916a47a8219f7ba40451c52e9a8258b46`.
The checkout produced by `nix/gascity-series.sh checkout` held all 17 patch
commits. A literal `git apply --check` rejected the two `BUILD.bazel` hunks.
Excluding them, runtime, the two Go test files and the design note applied.
Register the wiring file beside `quality_gate_fallback_test.go` and the
predicate file beside `runtime_test.go` in the corresponding release lists.

Use the 1.5.1 store APIs in the tests. The dispatch fixture uses its
`MemStore` directly, `beads.DirectMembers` and the original finalizer
signatures. The wiring fixture uses `TrackItem`, a single
`slingDeps.Store`, and the 1.5.1 `ProcessControl` context. On the full series,
18 top-level tests passed, including both recovery and failure cases. Upstream's
intentional skip of the nested ralph-with-children case remains. No runtime
code beyond the upstream hunk was needed. With that hunk removed, the two targeted recovery tests failed with the expected terminal verdict. The fixed source was restored. Run the tests using the pinned Go
toolchain with CGO disabled:

```sh
go test -p 3 -count=1 -v ./internal/dispatch ./cmd/gc -run \
  '^(TestTerminalAbortScopeFailureMember|TestRalphBodyMemberAbortPredicatesUnchanged|TestFinalizeCulpritSkipsExemptRalphMemberToNonRalphFailure|TestRalphFinalize)'
```

## Reader inventory

Use what is installed from `main` when the work starts. The
`old-model-programs` branch at `68786d85` changes the pin and deletes
`src/policy/record.rs` and the other policy readers. It touches
`src/close/build.rs`, `src/close/hand.rs`, `src/close/sweep.rs`,
`src/wake/doctor.rs`, `src/wake/sweep.rs`, `src/clear/remove.rs`,
`src/pin.rs` and `tests/pin.rs`. Its live watcher surface includes
`src/watch.rs`, `src/watch/codex.rs`, `src/watch/harness.rs` and
`src/watch/sessions.rs`, also on `watch-change-over` at `78ebb3ad`.
Use the post-cutover pin model path and watcher, keeping their session and
harness behavior. There is no native-pipeline change planned to the Codex,
harness or session files. Recheck `drop-evidence-check` and less-code for
removal of sweep readers. The work overlaps the following remaining files.

| File | Transition |
| --- | --- |
| `src/watch/builds.rs`, `src/watch/work.rs` | Read a native publish success or park from its owning build and deduplicate by that root. Keep the old helper event path through Part 2. `src/watch.rs` only changes if its callers need the new record shape. |
| `src/wake/builds.rs`, `src/wake/sweep.rs` | If still shipped, simplify their build-end/holder reads with the same root semantics. Otherwise make the equivalent change only in the surviving watcher or consumer. `src/wake/doctor.rs` has no publish-reader change. |
| `src/close/build.rs`, `src/close/sweep.rs` | If still shipped, preserve both layouts in close and its sweep until Part 3, including the late result after a helper park. If removed, the completion and cleanup route is `clear` and the watcher. `src/close/hand.rs` has no publish-reader change. |
| `src/policy/record.rs` | Old reader removed by old-model-programs. Keep it removed. Do not copy its helper assumptions into the model table. |
| `src/clear/find.rs`, `src/clear/landed.rs`, `src/clear/remove.rs` | Discover the part's direct record, owned tree and proposal. Keep old rebased delivery equivalence only for the old lane, then remove its remaining uses. |
| `src/workflow.rs`, `src/work/queue.rs`, `src/wait.rs` | Recognize the direct root and the recorded merge with clear still open. Keep the old route while callers may have either shape. |
| `src/merged.rs`, `src/stop.rs`, `src/derive.rs` | Gate the recorded proposal's confirmed merge from its owning root. Preserve the existing manual-merge contract. Stop owned item/graph steps and, only for the old lane, the helper. Preserve derive's input contract and update descriptions that name the old delivery path. |

Before the edits, repeat the search for `weforge.publish.helper_root`,
`weforge.publish.caller_root`, `weforge.publish.part`,
`weforge.publish.source_head`, `gc.build.publish_status`,
`prepare-stacked-worktree` and the publish command names on the landed
tree and city. Test each surviving reader at its entry point. Keep the
spec's order of landings regardless of which neighbor arrives first. Any
transitional code stays scoped to a reader that is still in use.

## Parts

### Part 1: weforge-method, One worktree for an opted-in build

**Waits on:** film-sigils Part 4 merged

Part 4 is film-sigils' last part and follows its earlier parts. The Mayor
confirms the final pin merge before landing the shared-lane patch. Task 1.1
is a standalone pin fix. The Mayor charges a hand directly so it can land
while the part's queue wait is active. If it lands separately, charge a hand with
the rest of Part 1 from main containing that patch. The old factory's stacked
drain would need a predecessor worktree from Task 1.1 for Task 1.2, so the
Mayor uses the hand route in that case. The part stays open through the landing
of the lane patch, delivery and proof. Task 1.1 creates no fourth part.
Because it changes an installed program, deliver the pin fix by the normal
program rollout. The guarded binary must run before the Part 1 pin moves.

The lane patch rebuilds Gas City and restarts Babbie. Deliver it at a later
restart than January 3, with whatever else is ready at that restart, by
[the delivery runbook](../../delivery.md). The Mayor owns the city and
system pins and the restart. The default stays `separate`. Verify the
deployed version includes #7634 before slinging a shared proof. The scratch
proof comes first, then a small real part selected by the Mayor. Before
slinging or merging the last build patch, the Mayor files a delivery and
proof task under the part, outside the convoy. A merge with this task open
records the merge commit and leaves the part open. After delivery and the
proofs, the Mayor closes the task and clears the part. Use the same merge
record and completion condition for a hand landing.

**Requirements**

1. A pin move preserves the cached prompts of open builds.
2. The pinned release carries the recovered-review fix and its regressions.
3. An opted-in part has one owned worktree and uses it through tasks, retries and review.
4. Only scanned, accepted task work and committed review repairs reach the part's branch.
5. The existing publish helper can land the shared part at the change reviewed. Separate builds keep working.
6. The ADR, departures and part-planning guidance explain the lane. The Mayor verifies delivery and both proofs before closing the part.

#### Task 1.1: Keep cached prompts while a build can read them

**Covers:** 1

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read the spec's “The parts, in order” section and the pin finish path in `src/pin.rs` on
the landed model-programs base. The pin can move with a build in progress.
Pruning is the only act to withhold. A build may be parked, waiting for a
task workflow or waiting on its publish helper. Look in the city and rig
scopes, including unclosed roots where a worker currently holds no step.
Count the running build through its root and convoy or published part
identity, using the existing store queries and the build forms that are
actually deployed. A failed or incomplete read earns a skipped prune. A
later pin move with no open builds prunes normally. Keep the compatibility
sweep from invalidating the same guarantee while it still ships and can
run (see Repository checks). This patch is complete without the shared lane.

Verify: Extend `tests/pin.rs` through the real pin finish entry point. An open
build in another rig, a blocked build and an unreadable scope leave
`import install` and the pin move working while making no `import prune
--apply` call. With all roots closed, a later move prunes. If the
compatibility sweep still ships, cover `src/close/sweep.rs::pack_cache` and show that an open
build keeps its cache too. Run `cargo test --test pin`, the affected sweep
test if present, and the flake checks on the patch.

#### Task 1.2: Carry Gas City's recovered-review fix and tests

**Covers:** 2

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §6 and `nix/gascity-series.sh`. Start from the release with
every name in `nix/gascity-series.txt` applied, using the series routine in
a scratch checkout. Backport upstream commit
`792305a916a47a8219f7ba40451c52e9a8258b46` from Gas City. Keep the runtime
change, both upstream regression files and their assertions. Adapt their
store API calls to 1.5.1 and place both files in the release's Bazel test
source lists. Register the files beside `quality_gate_fallback_test.go` in
`cmd/gc/BUILD.bazel` and `runtime_test.go` in `internal/dispatch/BUILD.bazel`.
Use the fixture's `MemStore` and `beads.DirectMembers` in dispatch. Adapt the
wiring fixture to `TrackItem`, `slingDeps.Store` and the release's
`ProcessControl` context. Keep the intentional upstream nested-loop skip.
The plan's Backport evidence gives the test selector and observed results.
Make the backport a commit in the series checkout, add `7634` last in the
series and export through the existing routine. Add the test selectors to
`nix/gascity.nix`'s checkPhase so the pinned derivation runs both suites.
Keep the upstream commit reference and removal point with the patch record.

Verify: With the two adapted test files present, reverting the runtime hunk
makes the recovered-loop assertions fail. Restoring it makes both
`internal/dispatch` and `cmd/gc` regression selections pass, including the
all-fail cases. The full-series routine reports any failure outside its
baseline. Run the flake check and confirm the built `gc version` names
`7634`. No shared build uses a binary that lacks that backport.

#### Task 1.3: Provision a shared worktree and resume without resetting it

**Covers:** 3

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §§2 and 5. Shadow the upstream prepare prompt in the root pack
at `assets/workflows/build-from-convoy-base/prepare-convoy.md`. Put shared
`implement-item.md` under the Superpowers integration's
`assets/workflows/superpowers-development/`. Keep upstream convoy validation
for both lanes. Provision and stamp anchors only when the persisted build
graph has the shared drain. A separate build ends preparation after
upstream validation. Establish one owner across all convoys
of the part before provisioning, including a live session on a stopped
build. A simultaneous second sling must leave one owner and no second
writer. Resolve a part by its bead and scope, and reject a part already begun
with separate task worktrees. Before the first ensure, refuse a colliding
branch or directory. Record the canonical default head as
`weforge.worktree.part_base` on the part. Pass that exact commit as both
base and base SHA to `gc worktree ensure`, repository's direct worktrees root,
path `<root>/<part>`, branch `<slug>-part-<n>`, the part bead and its store
reference, creator `prepare-convoy`, owner the part bead, generation `1`.
Lock it as `piece <part>` and give every open anchor the path as `work_dir`.
An interruption between these writes must allow the original owner to
finish provisioning from the recorded base while refusing an unrelated tree.

On re-sling, require HEAD to contain the confirmed forge branch, and inspect
the unfinished anchor's recorded base and the worktree before releasing the
drain. A push beyond that anchor's base with matching accepted evidence means
its close was interrupted. Give the Mayor the close-as-passed recovery.
Otherwise preserve its commits and uncommitted changes for the Mayor to
record at `refs/weforge/parked/<task>/` and verify before resetting. The
workflow itself never resets. If all tasks passed, a re-sling must still
produce enough implementation evidence for a new review. Preserve the
closed tasks' evidence where the new drain contains no item roots. In
`assets/workflows/build-from-convoy-base/prepare-review.md`, validate
closed-pass anchors and their prior item-root summary and trace records
for this part, then record combined evidence at
`gc.implementation.summary_path` on the build root. The preceding passed
work still has to be in the branch. A closed task without passing evidence
cannot become approved just because the drain skips closed tasks.

At shared task start, put the original anchor and the absolute summary
path on the item root as `gc.source_anchor_id` and
`gc.implementation.summary_path`. First entry needs a clean tree and records
HEAD as `weforge.worktree.base` on the task. Reclaimed work keeps its base and
any edits. Every role uses the recorded path explicitly. Clarify completion of
all requirements and Verify cases in the current integration's
`implement-change.md` and `verify-test-passes.md`. A verify step continues
the implementation when a requirement is unmet and it can proceed. Record
upstream prompt copies in the owning `upstream.toml`.

Verify: Compile the continuation and task item both ways. Use fixture store
and worktree reads for separate validation, shared provisioning, a competing
convoy, an interrupted ensure, reclaim with edits, and a re-sling with no
open tasks. Execute the resolved artifact checker with the shared item's
root summary and no summary path on the step. The separate graph keeps old
artifacts and the shared drain keeps upstream failure behavior.

#### Task 1.4: Checkpoint accepted tasks and review repairs on the branch

**Covers:** 4

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §2 and the existing parking paragraph. Both lanes currently
reference the same `record-item-result.md`. Give the shared item formula
its own checkpoint prompt path or gate the checkpoint on its graph lane.
Separate tasks keep the upstream record and commit flow. Use the same rule for
the shared case of the integration's
`superpowers-code-review/{target}.process-code-review.md`. Following
successful task review or a committed whole-part repair, require a clean
tree with the intended commits. Share the existing publish scan's
`github-mirrors scan --worktree ... --base ... --head ...` contract. Check
every commit since the forge's known held head, or since the recorded part
base on the first checkpoint. Require the exact head scanned to be the one
sent with `weforge-forge push-ref`. The item root's `gc.drain_control_id`
leads through the drain bead's `gc.root_bead_id` to the build's resolved
action flags. Checkpoint only when both authorize publication. When neither
does, keep local passing evidence and skip the remote push. A missing remote
checkpoint in a local-only run proves no interrupted close. A part's branch
moves forward only.

On scan failure, outbound refusal or push/announcement failure, park in
place, mail once and write no passing or failing outcome. A resumed step
re-reads the exact ref and worktree. If the forge already holds the
approved commit, reconcile the return, confirming the announcement where
needed. Never repeat the ref update on that path. GitHub's factory-owned branch listing can omit someone else's ref. In
`src/forge/github.rs`, require a shared checkpoint's branch to be absent on
first push or factory-owned at the expected old head on advancement. Keep the
existence/head check and write consistent across a branch-creation race.
Use the same forge contract on both adapters and preserve ordinary callers'
behavior. The parked task remains after reviews
and before the source anchor closes, so passed work never reruns.

Verify: Use fixture forge/store evidence to check scan-before-push for the task
and repair, failed scan without an outbound call, reconciliation after an
interrupted reply, and no attempt close on a park. Run
`cargo test --test forge_github --test publish`. A pre-existing foreign branch
must be refused even if it could fast-forward. Compile both lanes and prove
the separate item never runs the shared checkpoint.

#### Task 1.5: Carry the reviewed change through the existing helper

**Covers:** 5

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §§3–4 and the three prompts under `assets/workflows/publish/`.
In the whole-part review prompts
`methodologies/superpowers/assets/workflows/superpowers-code-review/`,
require a finding for a dirty tree or a conflict with main. The reviewer
uses `git merge-tree --write-tree` against the fetched canonical head and
leaves the worktree alone. The author merges and resolves inside the existing
repair loop. Approving lanes identify the exact head and main-side diff base they read.
When the branch lacks current main, a clean merge-tree check alone does
not make current main the diff base. Review the branch against its common
base with fetched main if that is the diff the lanes read. Record the agreed pair on the build root as `weforge.review.head` and
`weforge.review.base` when the review is approved. A missing or divergent
pair cannot authorize publish. Preserve the attempt report and trace
evidence. Only the shared lane takes this path.

Keep the existing pointer and handoff. The helper reads the caller root as it
already does. Identify the lane by its persisted drain, regardless of the
current formula default. For shared publish, use the part's worktree and
recorded review pair. Check every task's recorded path, passing ordered bases,
and that HEAD contains the forge's branch. Require the reviewed HEAD, then
merge main if needed. Use the existing forge fingerprint form from
`skills/forge/SKILL.md` on review base/head and current main/joined head, with
command failures surfaced. If a merge conflicts, abort only that new merge.
If the fingerprints differ, keep the joined commit locally. In either case
park and have the Mayor stop and re-sling for fresh review. For matching
fingerprints run project checks and scan the joined tree before the public
write, and record the review on the proposal at that head. Keep the separate
lane's chain, detached delivery tree and rebase until Part 3. Where a
shared-lane retry finds an existing proposal, read
`weforge.forge.propose.id` from the part, verify its identity and update it.
From the first successful creation, record the ID and revision on the
helper and the ID on the part. If initial creation is unconfirmed, park
with the attempted head, base and part context until the Mayor reconciles
the exact proposal. Never open again on an unknown previous result.

Pass the shared branch `<slug>-part-<n>` to propose. In
`src/forge/github.rs::open_proposal`, a fast-forward of a factory-owned
checkpoint branch must work even when its commits are worker-authored.
Keep the ownership check and the stricter replacement rule for rewrites.
Different parts of the same slug keep distinct branches.

In `src/forge/github.rs`, select among the repository's permitted merge
methods using the tested head and fetched target. Presence of any merge in
`target..head` excludes rebase, with merge commit then squash as the
fallback. A merge already in target does not affect the choice. With no
permitted method, return a forge refusal before the merge API call.
Preserve operator merge recovery and the gate's existing successful manual
merge contract.

In `src/clear/find.rs` and `src/clear/remove.rs`, recognize the shared worktree
and distinguish its owned branch from an unrelated path after a provisioning
interruption. A build's clear never publishes its remaining local commits.
Keep unlanded work local and report it, even when an earlier proposal
revision merged. Preserve the reachable accepted checkpoint and the work
the owner has yet to settle. Keep existing hand branch handling.

Verify: Run `cargo test --test forge_github --test publish --test merged
--test clear --test superpowers_pack`. Cover an owned checkpoint fast-forward,
topic and target-only merges, a rebase-only refusal and clear of an earlier
merge with a newer local commit. Check both lane graphs and the unchanged
helper handoff. Prove a matching joined diff may proceed, while a changed
diff or a missing reviewed pair authorizes no proposal.

#### Task 1.6: Record the first landing and validate its pack assets

**Covers:** 6

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §§7–9 and the plan’s Part 1 and Proofs sections. Write the new
ADR at the next free number, amending ADRs 0018, 0022 and 0023 on the
terms in the spec. Record the deployed lane and the staged move of publish.
Update the departures ledger, `skills/loop/SKILL.md`'s part and Plan
paragraphs, and the active-lane explanations in
`methodologies/superpowers/README.md`, `docs/reference.md` and
`docs/delivery.md`. Keep the old flow documented for builds that still use
it. Update both `formulas-win` doctors and the manifests where needed to
check the winning task, prompt and gate. Check the selected paths and behavior without fixing the prompts' wording.

Verify: Run the two packs’ formula and manifest checks in the candidate
checkout. Check that shared-only assets and separate assets both resolve
and that the ADR and ledger accurately state how each departure retires.

### Part 2: weforge-method, Publish on the build's own root

**Waits on:** Part 1 closed

Closing Part 1 means delivery and all its proofs passed. Use the shared drain
by default from this landing. Continue supporting explicit `separate` for
a part that already began there, with the old helper and every still-reachable
asset. The Mayor updates the city's own prompt and any continuation default
override in the city's repository with the matched pack pin. Current autonomy
settings continue to govern merges. Before the sling, the Mayor files a
delivery and proof task under the part, outside its convoy, as in Part 1.
After the gate, publish records the merge on the part if clear cannot close
it while the task is open. The Mayor closes that task only after the update
to the city's `agents/mayor/prompt.template.md`, the level pin and program
install, both publication proofs and the continuity witnesses. The Mayor then
clears the part. Part 3 reads that close.

**Requirements**

1. A shared build proposes, merges and records publish through its own steps.
2. Both record shapes drive the same queue, wait, watch, stop and clear behavior during the transition.
3. The operator guidance describes both lanes at the changeover. The Mayor verifies both proofs and old-build continuity before closing the part.

#### Task 2.1: Publish a shared build without a helper workflow

**Covers:** 1

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §§3–4. In
`methodologies/superpowers/formulas/superpowers-build-from-convoy.formula.toml`
add `publish-propose` and `publish-merge` only when the shared lane has
both flags true, followed by `publish`. Take the final outcome from
`publish`. Gas City 1.5.1 conditions compare one variable at a time. A
compile-only trial used a publish expansion with one private
`expand_vars` value composed from the lane and both flags. This produced
the three ordered steps for `same-session:true:true` and just `publish`
for both mixed pairs, both off, and separate. Keep the same slung formula.
Put the new WeForge-owned prompts in the root pack under
`assets/workflows/superpowers-build-from-convoy/publish-*.md`. The separate
terminal step still uses the root pack's old pointer and helper. A graph
already slung keeps its persisted drain and prompt paths. Flip the
default for new builds.
Run the merge gate through `../assets/scripts/checks/merged.sh` with
`max_attempts = 1`. Reuse the gate in `src/merged.rs` against the build root.

Use the current preflight, propose and merge prompts and pointer as
contracts. Keep part/convoy/slug checks, finalization and review/trace
validation, project checks, scan, proposal reconciliation, single attempt
before merge and per resume, independent gate, mail deduplication, publish
outcome artifacts, and the fast-forward of the rig checkout. Preserve the
reasons, machine-readable metadata and resume conditions in the spec's
outcome table. Put evidence on the build root as it becomes available.
The graph and its existing helper links distinguish layouts. Keep
`weforge.forge.propose.id` on the part. Reconcile a surviving proposal
before opening one. The native lane has no copied records or context file.

To recover an interrupted initial proposal, persist the exact attempt
(part, forge repository, expected head and base) before the outbound
call. GitHub already looks up an open PR by branch. Radicle currently
creates a fresh patch on every no-ID push. Provide a narrow read-back
through the forge contract to discover the factory's exact matching
Radicle proposal for that attempt. Include the part's public slug and
part number in the matching context. Accept one verified candidate,
park on ambiguity or an unavailable read, and only try creation again
after a successful read establishes absence. No prompt calls `rad`
directly. Cover interruption after creation and before either ID write
through the adapter entry point.

Keep `publish` alone where both flags are off. It records `not_published`
and a passing close only for a passing continuation. A mixed pair fails
closed. On run-enabled graphs a failed preflight records failure once and
neither later step acts. A park remains open without `gc.outcome`.
A changed tested head or target goes back to propose for a fresh tested
revision before merge. Recognize manual merges and interrupted result writes.
A merge command's result is evidence. Reserve the terminal published
status for `publish` after the one-attempt logical `publish-merge` gate
passes. Gas City records an exhausted check on the logical merge step as
`gc.outcome=fail`. Keep the terminal handler outside scope-abort work so
it can read that result, record failure and notify once without replaying
the merge. Clear the part only after the gate confirms it.
Keep a real merged commit on the part if clear cannot finish, and leave the
remaining cleanup to its owner.

Verify: Compile all flag pairs and both drains. Assert the shared graph has
the expected preflight, gated merge and terminal step order, and the old
graph can still finish using the helper. In pre-merge fixtures, record a
Radicle proposal before withholding its result, and prove lookup does not
create another patch. Exercise the graph controller with an unsatisfied
one-attempt merge check and confirm that the terminal step records failed
once, with no clear or replay. An operator merge still passes the existing
gate when the forge reports a valid merge commit.

#### Task 2.2: Read either record during the changeover

**Covers:** 2

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §3 and the plan's Reader inventory. In this task the surfaces
are `src/workflow.rs`, `src/work/queue.rs`, `src/wait.rs`,
`src/merged.rs`, `src/stop.rs`, `src/clear/{find,landed,remove}.rs`,
`src/watch/{builds,work}.rs`, and the consumers remaining from
`src/wake/{builds,sweep}.rs` and `src/close/{build,sweep}.rs`.
Use the post-landing sources of old-model-programs, watch-change-over,
drop-evidence-check and less-code as they stand. For a build that records on
its own root, follow the build's normal root and consume its proposal and
merge records there. For old builds continue following
`weforge.publish.helper_root` and `weforge.publish.caller_root`. Identify a
root by its workflow role and its record, never solely by a proposal ID or
commit written there. Deduplicate build/convoy recognition and clear's
discovery where a root is found by both relationships. Recognize actual
workflow roots separately from convoy beads. Prefer the verified proposal
ID on the part over an arbitrary old helper record. A recorded part keeps
a build placed even if the convoy has already closed. In
`src/clear/find.rs` keep ownership by part and recorded worktree, and route
rebased delivery bookkeeping to the old shape only. An open inline publish's
own step is the same clear exception as before. Preserve the merged wait and
read the part's merge checkpoint if cleanup cannot finish. Stop closes only
the workflows and steps the build owns. Apply compatibility to readers still
shipped after the overlapping changes and leave deleted readers deleted.

Verify: Cover both record shapes side by side, including old stopped or
parked builds, a new parked merge, a passing nonpublication, a confirmed
merge with clear still open, and elapsed repeat events. Run the affected
`capacity_queue`, `wait`, `merged`, `stop`, `watch` and `clear` test targets. Witness one notification and one clear for a shared merge.

#### Task 2.3: Record how the city operates both publish paths

**Covers:** 3

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read the plan's Reader inventory and Part 2. Update
`template-fragments/weforge-method-mayor.template.md`,
`docs/reference.md`, `docs/delivery.md` and the integration README to
describe the shared default and how to resume publication. The pack
version of the Mayor's instructions supplies the matched text for the
Mayor's city-repository update, which belongs to delivery. Keep the old
graph accessible for its final builds.

Verify: Run both packs' `formulas-win` checks in candidate rig shapes.
Read the candidate Mayor fragment against the resolved new and separate
graphs and their resume and clear paths.

### Part 3: weforge-method, Retire the separate lane

**Waits on:** Part 2 closed

The Mayor verifies that every old-lane part is merged or given up and that
every build slung before Part 2 has ended, including stopped or parked
builds with live holders. Record the evidence before removing reachable
files. A branch or worktree that holds unfinished work remains its owner's
to settle. This condition is for the removal and carries no hold on unrelated
work. After merge the Mayor delivers by the normal procedure, brings
the city's prompt into step and checks the installed graphs and ledger.

**Requirements**

1. New builds use the one shared drain and native publish stages. No reachable WeForge code calls the retired lane.
2. The tests, records and operator guidance describe the sole supported path.

#### Task 3.1: Remove the separate formula and its readers

**Covers:** 1

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read spec Design §§3 and 8 and the plan's Reader inventory. Remove
`formulas/do-work.toml`, its `prepare-stacked-worktree.md` and associated
coverage, `formulas/publish.toml` and its three prompts, both pointers,
`methodologies/superpowers/formulas/superpowers-development.formula.toml`
and the separate task's first prompt that only it uses. Keep any common
prompt used by the shared item. Replace the build-from-review-base pointer
with the native publish step where the graph still needs that asset, under
a name that makes its ownership clear. The whole-factory
`build-base/publish.md` pointer has no replacement. Remove the separate
drain, its variables and helper routing and copying. The existing
`build-from-convoy-base` would reintroduce the separate drain on loss of its
override. Keep the continuation's name, reuse the upstream review base
and retain only the convoy prep, shared drain and review handoff the city
uses. Remove rebase-oriented
delivery discovery, old worktree-chain validation, and reader compatibility
that served them. Remove the legacy guard and tests when the caller they
guarded goes. The build remains `superpowers-build-from-convoy`.

Verify: Compile the remaining graph and a shared item in each rig shape.
An old WeForge lane cannot be selected, even by setting its former variable.
Search the tracked source and installed formula layers for calls and
working references to the retired names and metadata. Historical ADRs and
the feature's own spec and plan retain their record. Run the affected Rust
and formula tests and the whole flake check.

#### Task 3.2: Update the contracts people and checks read

**Covers:** 2

**Read first in weforge-method**

- `docs/superpowers/specs/2027-01-01-native-pipeline-design.md`
- `docs/superpowers/plans/2027-01-01-native-pipeline.md` including Rules across all three landings

Read the spec's Records and the plan's Reader inventory. Update both
`formulas-win` checks, their Rust/flake checks and remaining manifests, including
`tests/publish.rs`, `tests/superpowers_pack.rs`, the old formula entries
in `tests/upstream.rs` and manifests, and pin route path tests in
`tests/pin.rs`, to prove the real continuation, shell gate and shared task shadow resolve.
Update `docs/reference.md`, `docs/delivery.md`, the integration README, the
two Mayor prompts, relevant command help and
`docs/upstream/superpowers-build-from-convoy.md`. Reconcile
`docs/upstream/departures.md` with the deployed graph and action owners.
Keep the upstream staged contribution in step with the existing
continuation. Each finding in the spec has either been settled or keeps the
specific owner and reason the spec names.

Verify: The full flake check passes and each candidate rig's resolved
continuation uses the shared drain and in-build publish. Read remaining
references to the retired machinery and the candidate Mayor prompt against
the final departures ledger.

## Proofs

The Mayor runs the live proofs and records each result on its proof part and
the delivering part. Keep detailed logs, hashes and claim identifiers in the
store or scratch. Public delivery text describes the cases and names the slug.
Run fault cases on a throwaway proof rig and forge with no production writer.
Use the normal formula and gate in those cases. A temporary witness or
controlled fault belongs to the proof environment and is removed with it.

### Part 1, scratch first

Start scratch from the delivered pin. Use three ordered small tasks, a stub
test and a branch the Mayor owns for advancing scratch main. Inspect
`gc formula --rig <rig> show superpowers-build-from-convoy --var drain_policy=same-session --json`
and the item formula for the winning prompt, review roles and resolved checker.
Use `gc convoy status`, `gc bd show --json` on root, task and step rows,
`git worktree list --porcelain`, the status and refs of the owned checkout,
and the forge's branch, state and review readbacks at each boundary.

| Case | Arrange in the proof rig | Evidence required |
| --- | --- | --- |
| Recovered review | Have the first task deliberately omit a harmless required assertion. Let an independent review record it, fix it, and obtain an actual pass in the next round. | Review rounds, item and drain outcomes, then the second and third tasks starting and passing. An earlier failed review must not decide the task's eventual outcome. |
| Terminal task fail and recovery | Close the middle task's first implementation iteration with a real, reproducible code failure. Use a final failure with known partial work left in its own task, and stop the build after the drain settles. Re-sling the same part. | The follower is skipped. Preparation parks on the incomplete work. Record its parked ref and read it back before the Mayor resets. On resume the failed task starts at its base and the accepted predecessor remains closed and still on the branch. |
| Scan rejection twice | In separate runs use a scanner test pattern the scratch scan reliably matches, first in a task checkpoint and then in a repair commit. Use fixture text only. Settle that proof branch's private commit, then resume. | Zero public writes on detection, the same step remains blocked without a task outcome, and followers run once repaired. The scan receives the full unsent range in both cases. |
| Push refusal | Point the disposable forge at a destination that refuses the proof branch push, then restore its working destination. Also interrupt once after the scratch remote records a successful push and before the worker records it. | Park and one notification on refusal. On retry re-read, scan and push only where needed. A confirmed accepted checkpoint makes the later step proceed without a second ref update. |
| Accepted push before close | Hold the downstream close-source-anchor step after the scratch branch readback, then stop the build while its anchor is still open. Re-sling. | The Mayor sees the already accepted head, closes the anchor as passed and resumes preparation without resetting it. The next task runs from that head. |
| Concurrent sling | Pause an active shared task with an owned worktree. Sling a second convoy for the same part. Repeat with the first build stopped and the holder still live. | Only one build can write the tree, no second worktree is made, and the competing build parks before any write. |
| Old-lane refusal | Use a separate-lane scratch part with its first task passed and its task worktree recorded. Try the shared setting. | Preparation parks without changing either worktree. The separate lane can finish it. |
| Conflict during review | Put conflicting changes on scratch main and the topic before approval. | The reviewer raises the conflict without changing the tree; the author resolves it in the loop and the next independent review reads the resolution. |
| Changed diff after review | After approval, land one of the proposed hunks on scratch main. Separately try a noninterfering main change. | The first case parks before propose; re-sling with closed tasks produces a new review, then publish succeeds without another park. The second keeps the fingerprint and lands after checks on the joined tree. |
| Provider work dirs | For each of Claude, Codex and Antigravity, witness a fresh task or review claim and a reused worker with an intentionally different startup directory. Read process cwd, effective path, step route and model record. | Work is done only in the recorded part worktree; the author cannot claim the review steps. A mismatch in startup cwd does not change the path used by the task. |

### Part 1, real part

The Mayor names a small weforge-method part with at least three dependent
tasks and enough implementation for an independent reviewer to find and
verify a real correction. Sling it with `drain_policy=same-session`. End a
worker after it has started its task and left a known uncommitted file, before
the task passed. Check the original claim and successor claim, their session
and model family, the file, the recorded path and the branch. Reclaim with
the existing procedure if 1.5.1 still holds the claim. The successor
continues from that file. Check each task's commits and review, the whole
part's discovery and repair of a real finding, the merge through the helper,
and the part's clear. A wholly clean review does not satisfy the requested
proof of a working review/fix loop.

### Part 2, scratch then real publication

On scratch, use the same gated stages and a controlled pause between an
outbound action and recording its result. Stop the propose worker in one
run after the forge shows the proposal but before the ID is recorded.
Stop the merge worker in another after the forge shows a merge but before
its outcome write. Reclaim each step and verify one proposal and one merge
through forge state and command trace. In separate runs exercise a refused
merge with explicit resume, a merge the Mayor performs as operator in scratch,
and a gate whose read reports a proposal still open or missing a valid merge commit. Verify one
attempt per resume, one park mail, and no clear or passing result while the
gate lacks confirmation. Compile and run both mixed flag pairs and the
both-off graph. Mixed flags produce a failed result with no checkpoint, proposal or merge. With both flags off, the workflow
preserves a passing continuation and records `not_published`.

The Mayor selects one small real part to publish from inside its build.
Verify the proposal, review, checks, confirmed merge and clear on its root,
including any remaining part merge wait. Read the canonical target and verify
it holds the recorded delivery.

### Builds that span a landing

Before each of the first two landings, mark three pre-landing builds in the
proof rig. One is executing a step backed by a long prompt in the old cache,
one still has an item workflow to materialize, and one has reached review
with publish not yet materialized. Keep them open through the pin change.
For each, read the old prompt path, late item or late publish path as
applicable, and see the pre-landing build close successfully after the
landing. If a land-and-restart cannot carry a worker pane, recover its claim
and read the same old asset after boot. Also confirm a later idle pin move
can prune the cache once no build needs it. The Mayor records the three
witnesses for each landing, and uses the list of old-lane parts and old
roots to establish the Part 3 removal condition.

## Plan verification

Run the following from the home. A dry run proves each part parses and the
rig/epic resolve. It does not create beads or prove that the linked part
numbers already exist. On actual derivation, inspect each resolved wait and
read the task descriptions, since the text under the task heading stands on
its own.

```sh
plan=docs/superpowers/plans/2027-01-01-native-pipeline.md
for part in 1 2 3; do
  gc weforge-method derive "$plan" --part "$part" --dry-run || exit
done
```
