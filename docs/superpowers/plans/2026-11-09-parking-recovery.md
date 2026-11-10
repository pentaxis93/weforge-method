# Parking and recovery: implementation plan

Date: 2026-11-09. Status: planned by the Mayor's session on 2026-11-09,
awaiting the Mayor's approval. Slug: `parking-recovery`. Home:
weforge-method, the WeForge pack. The fifth change of the city upgrade
(`gascity-adoption`), planned from the approved spec
`docs/superpowers/specs/2026-11-09-parking-recovery-design.md` in this
repository, as revised on 2026-11-09 from the plan's spike and on 2026-11-10
from part 3's first three runs, and the arc's
record in the weforge repository,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

> **For agentic workers:** parts 3 and 4 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor), and part 7's drill is a third. A task's brief is what
> its bead carries; an implementer reads its bead, this plan's Global
> Constraints and the Decisions it names, and nothing else of the plan is
> needed. Parts 1, 2, 5 and 6 are worked by hands and by the Mayor. Steps use
> checkbox (`- [ ]`) syntax.

**Goal:** the city's gc carries #7497; a lane that meets a failure outside
the code parks in bd's vocabulary and tells the Mayor; a park resumes in
place by one act; a build stops whole by one command; publish takes a
build's commits from the worktree record; and a drill proves it on Codex,
measured per task against a target set from the pilot's re-measured base.

**Architecture:** the gc is v1.5.1 built from source with #7497 (part 1,
running) and deployed (part 2). A park is the step left unclosed in bd's
`blocked` status with `gc.work_outcome=blocked` and a reason, assignee
cleared, one mail; the resume is one `gc bd update` back to `open`. The
neutral pack carries the parts that are not a methodology's: publish's
propose and the helper's park and resume, the stacked `prepare-worktree`'s
retry, the `prepare-review` hold, `weforge-stop`, the bridge without reclaim,
the fragment's rules and ADR 0023 (part 3). The integration pack appends one
parking paragraph to ten Superpowers prompts as recorded copies (part 4).
The programs reach Babbie (part 5), the pin moves after each pack part
(part 6), and the drill re-runs rust-shop's deferred review findings with the
compute box unreachable (part 7).

**Tech Stack:** Gas City 1.5.1 (+#7497 from part 2), bd 1.3.2, Dolt 2.6.2,
pinned in pentaxis93-nix-config; gascity-packs at `0b0d962`; Rust 1.98 in the
pack's crate with its existing dependencies and no new one; POSIX `sh` for
command shims; Nix flakes; Radicle; nftables on Babbie for the drill.

**Spec:** `docs/superpowers/specs/2026-11-09-parking-recovery-design.md`
(weforge-method). The arc's record: weforge
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

## Global Constraints

Every dispatched task's brief includes these.

- Gas City 1.5.1, bd 1.3.2 and Dolt 2.6.2 are pinned in pentaxis93-nix-config;
  gascity-packs is pinned at `0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`, read
  only, in the pack cache
  `/var/home/pentaxis93/.gc/cache/repos/5034dcabf6b099048268c251753d206a16b0234c413a949454eae6c0ef0d4da2/`.
  Nothing in this change edits upstream or prepares a contribution.
- The two principles bind every task: a distribution supplies the minimum
  glue, and users adapt to the system. Add nothing that re-describes what Gas
  City already does, and change no upstream default before it has run.
- A park is never a close. A lane that parks sets its step's status to
  `blocked`, records `gc.work_outcome=blocked` and `gc.failure_reason`,
  clears the assignee and mails the Mayor once; it never writes `gc.outcome`
  on that step (the spec's "Parking in Gas City's vocabulary").
- The city's scope is bridged to the public weforge repository, and a rig's
  scope to its repository: every bead, mail, patch, commit message and report
  is public text, names the change by its slug, `parking-recovery`, never by
  a store ID, and carries no credential, key, ping URL or output of a
  credentialed command.
- A decision about the pack is a record in weforge-method's series (the next
  is 0023), Proposed until a release contains it and revised in place until
  then (ADR 0001), naming no model or version. A record another one changes
  gains `Amended <date> by [ADR NNNN](<file>): <what>.` under its Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/parking-recovery/target`. Tests needing
  `bd` and Dolt are `#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]` and
  run under `nix flake check`.
- A tool call ends after ten minutes, so `nix flake check` is started
  detached with its log under `/var/mnt/scratch/parking-recovery/` and read
  from the log's end. One Nix command at a time; `free -m` first, stop below
  1 GiB available.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep
  their words; only the documents a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A park that the lane closes.** The upstream lanes all say "Always close
   with `gc.outcome=pass`" or "close this step". A lane that follows that line
   after parking undoes the park. The parking paragraph says it overrides any
   instruction above it to close the step, and part 4's test pins that
   sentence in all ten copies (Task 4.1).
2. **A resume that leaves the dead session as assignee.** On a store whose
   live read returns `blocked` rows, gc releases a bead with a dead assignee to
   the pool and blanks its continuation group. The park clears the assignee
   and the resume's one update clears it again; the fragment's command and
   the paragraph's command both carry `--assignee ""` (Tasks 3.4, 4.1).
3. **A retry over a parked task's worktree that holds uncommitted work.**
   Superpowers commits only in `record-item-result`, so a task parked at
   `verify-test-fails` holds a written test and no commit. The stacked
   `prepare-worktree` keeps that state at the parked ref as well as any
   commits, then resets (Task 3.2).
4. **A prompt that names `refs/`.** The pack's test
   `no_prompt_names_a_forge_command` forbids `refs/` in every prompt; the
   parked ref is a local ref, so Task 3.2 narrows the rule for
   `refs/weforge/parked/` in the stacked prompt alone and keeps it for every
   other prompt and prefix.
5. **`weforge-stop` over a root that already closed.** `gc convoy delete
   --force` on a store backed by bd also rewrites the outcome of beads that
   finished. `weforge-stop` leaves an item root that is already closed as it
   is, and its test proves it issues no delete for one (Task 3.3).
6. **A re-sling after a stop.** Only the drain's own terminal handlers
   (its close on success or failure, and its refusals) release its members'
   `gc.exclusive_drain_reservation`, and `gc convoy delete --force` releases
   none, so after a stop every task stays reserved to the closed
   drain and the re-sling's drain refuses it. `weforge-stop` releases each
   reservation that names the drain it closed and leaves one naming another,
   and its tests prove both (Task 3.3).

---

## What the spike settled

Run on 2026-11-09 under `/var/mnt/scratch/parking-recovery/spike/`, whose
captures (`out/`) stay there. The scratch city was made as the earlier
spikes made theirs: `GC_HOME` inside the spike, every command under `env -i`
with `HOME`, `USER`, `LANG`, `PATH` and `GC_HOME` alone, `gc init --template
minimal --default-provider claude --no-start --skip-provider-readiness`, its
own embedded store, a rig bound in `.gc/site.toml`, and scratch clones of
gascity-packs at `0b0d962` and of this branch with stub shadows. No agent
session was started, nothing ran against the live store, and the city, its
`GC_HOME`, the rig and the clones were removed at 19:40Z; `gc cities` lists
only `weforge`. Gas City's source at v1.5.1 with #7497 was read for what the
city could not show; the answers, with file and line, are in
`/var/mnt/scratch/parking-recovery/gc-source-answers.md`.

- **(b) first, since (a) depends on it: the park does not hold as the spec
  wrote it.** In the scratch store, with D blocked on C and both routed to
  one role, closing C `gc.outcome=fail` with `gc.work_outcome=blocked` made
  the pool's own query, `bd ready --metadata-field gc.routed_to=<role>`
  (`internal/config/workquery.go`, `bdReadyPoolDemandShell`), offer D at once.
  Gas City's rule that holds such a dependant (`DependencySatisfied`,
  `internal/beads/beads.go:613`) is applied by gc's own readers only; in a
  city whose store is bd, the work query, pool demand and the control
  dispatcher read bd's readiness, which counts any closed blocker as
  satisfied. A failed child of a loop iteration also aborts its scope
  (`gc.on_fail=abort_scope`, `internal/dispatch/runtime.go:933`), so the
  loop's check counts a failed attempt and iterates. With C instead set to
  bd status `blocked` (not closed), the query offered neither C nor D; set
  back to `open` with the keys unset, it offered C. The source confirms the
  status holds everywhere the city reads: the control dispatcher checks bd's
  `is_blocked` first, the loop, scope check, finalizer and drain wait on a
  subject that is not closed, and nothing (orphan sweep, reaper, the release
  of a dead session's work, a lease) closes, resets or reopens a `blocked`
  bead; gc itself never sets the status. One exception: on a native Dolt
  store the release of a dead session's work reads `blocked` rows, so the
  park clears the assignee. **Settled:** the park is bd's `blocked` status, as
  the spec gives it ("Parking in Gas City's vocabulary", "Resume"),
  approved by the Mayor. The resume is one update, `--status open
  --assignee "" --unset-metadata gc.work_outcome --unset-metadata
  gc.failure_reason`, which also keeps the step's continuation group.
- **(a) A reopened step behind a check gate.** Under the spec's close and
  reopen, no: `open-pr` compiles to a gate (`gc.kind=ralph`, `max_attempts =
  1`) with a work bead `publish.open-pr.iteration.1`; an iteration closed
  `fail` scores as a failed check without the script running and closes the
  gate `fail` at once (`internal/dispatch/ralph.go:223`, `control.go:86`),
  after which the helper's finalizer closes the helper root. Re-dispatch
  would need the iteration and the gate reopened with `gc.outcome` and
  `gc.failed_attempt` unset, after the root had closed. Under the
  status park the iteration is left `blocked`, the gate never sees a close, and the
  resume re-dispatches the same iteration with its one attempt unspent.
  **Settled:** no second helper; the spec's "A parked merge's way back" says
  why, approved by the Mayor.
- **(b) continued: affinity.** A continuation group pins a step to the
  session that claimed its sibling only while that session lives: gc
  releases the pin on the next reconciler tick after the session closes
  (`cmd/gc/pool_session_name.go:197`), and a step reopened unassigned is
  offered to the whole pool. No claim is refused on affinity to a dead
  session. **Settled:** the in-place resume is expected; the drill tells it
  from the fallback by the build root (one root with `gc.step_id`
  `superpowers-build-from-convoy` for the convoy, Task 7.6) and by the
  parked step's own bead closing `pass`.
- **(c) The fallback's re-sling,** from the source, since a convoy and a drain
  need a running controller that the scratch city did not have: the sling's
  idempotency key is `gc.graphv2_root_key`; an open root with the same key is
  returned, a closed one is ignored and a new root is made
  (`cmd/gc/sling.go:1390`). The separate drain builds its manifest once and
  skips members already closed; an item passes only when its root closes
  `gc.outcome=pass`; it reads no `on_item_failure` (`dispatch/drain.go`).
  `gc convoy delete --force` closes a root and every bead with its
  `gc.root_bead_id` as `skipped`, the drain control among them, and leaves the
  item workflows open. **Settled:** `weforge-stop` as the spec has it, closing
  item roots that are open and leaving closed ones as they are (Review Focus
  5).
- **(d) The shadows.** In the scratch rig, with the four layers `gc`,
  `superpowers`, `weforge-method` and `weforge-superpowers`, the compiled
  `superpowers-build-from-convoy.prepare-review` carried the neutral pack's
  `assets/workflows/build-from-convoy-base/prepare-review.md`; the compiled
  `superpowers-development.verify-test-fails` and the task review's
  `spec-compliance-review` carried the integration pack's copies; and the
  code review's `request-code-review` named the integration pack's file as
  its resolved prompt. The literal `{target}.` file names resolve. The two
  packs ship no common path. **Settled:** the shadows' paths as Parts 3 and 4
  give them.
- **(e) The measurement.** `measure.py` (from the integration's archive,
  `/var/mnt/scratch/archive/superpowers-integration/scratch/measure.py`) was
  pointed at the pilot's run 2 read only: weforge-commons' store exported with
  `gc bd --city <city> --rig weforge-commons list --all --json -n 0`, the
  city's events log filtered to `execution.step_started`, the usage log
  copied, root `wc-he2m` (a `superpowers-build` root, whose items are
  `superpowers-development` as on the continuation). Per task: 376k to 613k
  output tokens (mean about 466k), 78 to 116 minutes, 25 beads, 11 or 12
  hops over 10 or 11 sessions; the convoy review 307k over 179 minutes (the
  account's 80-minute pause inside it), finalize 79k, the publish helper 144k.
  The run's sessions put out 4.51M, 4.17M attributed and 342k (7.6%) not; the
  rest of the attributed output, about 0.84M, is the design, spec and plan
  stages, which no task holds. Codex: each rollout under `~/.codex/sessions`
  with `originator` `codex-tui` maps to a gc session through gc's own rows,
  whose `upstream_req_id` is `total:<n>`, the rollout's cumulative
  `total_token_usage.total_tokens` at a `token_count` event: 40 of the 44
  rollouts of 2026-11-08 and 09 mapped by a clear majority of rows; the rest
  fall back to a `session.woke` event within 120 seconds before the rollout's
  `session_meta.timestamp`, which alone mapped 18 of 44. Each `token_count`
  event's advance of `total_token_usage` is one call at its timestamp (the
  snapshots repeat, so an event that does not advance counts nothing).
  **Settled:** the queries of Tasks M and 7.8.
- **The deliberate failure.** Babbie has no compute client service: `cargo` is
  `compute-client`, which reads the root-owned `/etc/compute-pool/client.toml`
  and opens SSH to the compute box at `162.19.220.109`; there is no unit to
  stop. A cut the city controls and reverses is an nftables table on Babbie
  rejecting that address's port 22 with a TCP reset, which the client reports
  as `failed: cannot reach the compute pool at 162.19.220.109`, removed by a
  root timer or by the operator. **Settled:** Task 7.3, with the Mayor's approval.
- **The pack the parts run on.** The city pins `efe6a42`, whose `propose`
  reads an item's commits only from the final report's `git:<sha>` entries.
  The final reports the city's builds wrote trace their build inputs and
  reviews (the homepage rewrite's, archived), and item summaries trace their
  task bead (`bead:<id>`, the drill's archived summaries); none trace a
  commit, and the Codex publisher reads the prompt as written, so part 3's
  build would be refused. The artifact validator accepts a trace entry whose
  path and hash are `git:<sha>` (a hash with a scheme). **Settled:**
  Decisions, "The pins".
- **Part 3's first two runs** found faults the spike could not. The first
  (slung 2026-11-09 at 22:32Z, the first chained build on the patched gc):
  its first task passed its TDD lane; then its task review failed six times
  and was spent, because Superpowers' setup lane stores the review context
  path on the item's workflow root, as its prompt says, while the
  spec-compliance and code-quality prompts say only to read
  `gc.superpowers.task_review_context_path`, and the Codex reviewer read its
  own step, found nothing and iterated (in the integration's drill the same
  lanes ran on Claude, which read the root). The Mayor stopped the build whole
  at 23:43Z with `gc convoy delete --force` on the build root and each item
  root, before the chain and the convoy review ran on the failure; that left
  every task reserved to the closed drain (`gc.exclusive_drain_reservation`),
  which gc's drain refuses on a re-sling (`dispatch/drain.go`,
  `reserveDrainMember`; only the drain's own terminal handlers run
  `releaseDrainReservations`), and the Mayor cleared the reservations by hand.
  The second (slung 2026-11-10 at 00:42Z on the pin moved to the context-path
  fix): task 1's spec review approved, but its `implement` step failed its
  artifact gate three times and spent its repairs. The gate,
  `build-artifact-valid.sh`, reads the summary path from the item's workflow
  root (`gc.build.artifact_path_keys`); the prompt says only that the gate
  "validates the summary recorded at `gc.implementation.summary_path`"; and
  Gas City's worker role tells every worker to update or close only the bead
  it claimed. The Codex implementer recorded the path on its claimed step and
  refused to write the root; in the first run the same step wrote the root and
  passed, and the task review's setup prompt, which says "store its path on
  the workflow root", wrote the root under the same role both times. The
  Mayor stopped the build whole at 01:17Z and cleared the reservations by hand
  again. An audit of every prompt and check on the continuation's path, as
  the city compiled it, found two more prompts whose record a gate or a later
  step reads from the root and that do not name it as that record's
  destination: the base's `finalize`, whose gate reads
  `gc.build.final_report_path` there, and `repair-review`,
  whose `gc.build.repair_status` `finalize`, the publish pointer and the
  helper's preflight read there. Every other step that records on another
  bead names it, and `prepare-convoy`'s unnamed record is read by no gate or
  step, since the sling stamps the root's `gc.input_convoy_id` itself.
  **Settled:** the integration pack copies the two task-review prompts with
  "from workflow root metadata" after the key, the phrase upstream's other
  prompts use, recorded as substitutions (so Task 4.2 appends the paragraph to
  those copies); it copies the three root-record prompts, `implement` and
  `finalize` with "you record on the workflow root at" for "recorded at" in
  their gate's sentence and `repair-review` with "on the workflow root" after
  its `not_needed` record, upstream's words for such a record, each recorded
  as a substitution; `weforge-stop` releases the reservations naming the drain
  it closed (Task 3.3); and the Mayor re-slings part 3 over the same convoy on
  the pin moved to the merged root-record fix, which changes nothing the city
  compiles since its pin `efe6a42` but the five copies.
- **Part 3's third run and the worker role.** On the pin with the root-record
  copies (`6f9a0b3`) the implement step recorded on the root and passed, but
  the Codex run operator refused the WeForge pack's stacked
  `prepare-worktree`, whose prompt names both beads it records on: "setup
  contract requires updates on workflow root and source anchor, while worker
  startup permits updates only on claimed". The rule it kept is Gas City's
  worker role, the fragment `gc-role-worker` (gascity-packs
  `gascity/template-fragments/gc-role-worker.template.md`), which every
  gascity and Superpowers role's prompt includes: "Use no bead id except one
  from immediately preceding claim" at the claim ("worker startup") and
  "Update or close exactly one explicit claimed bead id" at the close. The
  city moved its six implementation roles to
  Claude Sonnet (city `f86a39a`), and part 3's fourth run builds on Claude. A
  pack can replace the fragment: Gas City loads each layer's
  `template-fragments/` in the sorted order of the bindings, then the city's
  own, and a later definition of a name replaces an earlier one
  (`cmd/gc/prompt.go`, `renderPromptWithMeta`; `internal/config/pack.go`,
  the sorted imports; `City.PackDirsForRig`, which `gc prime` and the
  controller both use). In a scratch city with the four layers, a copy in the
  integration pack changed the rendered prompt of all 23 roles that include
  the fragment by that sentence alone and left the six other prompts (the
  Mayor's, the hand's, the dog's, the pool worker's) byte for byte; a fragment
  of that name in the WeForge pack lost to it and won over gascity's, and one
  in the city's own `template-fragments/` won over every pack's (a prompt's
  sibling and per-agent fragments load later still). Gascity's stable
  override interface names asset and formula shadowing, not fragments.
  **Settled:** the integration pack copies the fragment, its one substitution
  keeping both rules and adding after the second "One exception, to this and
  to using no bead id but the claim's: where the claimed bead's description or
  result contract tells you to update another bead, such as the workflow root
  or the source anchor, update that bead by the id the contract gives or tells
  you how to find, and never close it.", recorded as a substitution with
  upstream's digest; the copy reaches every role that includes the fragment,
  the reviewers among them, which their contracts leave unchanged.

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **The park and the resume** are the spec's ("Parking in Gas City's
  vocabulary", "Resume"), settled with the Mayor's approval. Every prompt that
  parks uses one command form, `gc bd update "$CLAIMED_BEAD_ID" --status
  blocked --assignee "" --set-metadata gc.work_outcome=blocked --set-metadata
  "gc.failure_reason=<class>: <first line of the error>" --set-metadata
  weforge.park.count=<n>`, where `<n>` is the step's previous count plus one,
  and one mail, `gc mail send mayor --notify --dedup
  weforge.parked:<step bead id>:<n> -s "<slug>: parked <step> in <rig>" -m
  "<rig>, <task title>, <step>, <reason>"`. The classes are `tool-missing`,
  `no-space`, `host-unreachable`, `permission-denied`, `resource-exhausted`
  and `infrastructure-timeout`. The resume is `gc --city <city> bd --rig
  <rig> update <step> --status open --assignee "" --unset-metadata
  gc.work_outcome --unset-metadata gc.failure_reason`; `weforge.park.count`
  stays, so that a second park mails again.
- **Part 3 is one convoy of five tasks** in one chain: 3.1 the publish helper
  (propose and the helper's park and resume), 3.2 the drain's prompts (the
  stacked retry and the `prepare-review` hold), 3.3 `weforge-stop` and its
  command, 3.4 claims are gc's (the bridge and the fragment), 3.5 the records
  and documents. Artifact root `docs/superpowers/builds/parking-recovery/`.
- **Part 4 is one convoy of four tasks:** 4.1 the record's appended form and
  the item lane's three copies, 4.2 the task review's four, 4.3 the convoy
  review's three, 4.4 the integration README and the delivery pointer.
  Artifact root `docs/superpowers/builds/parking-recovery-integration/`.
- **The pins and the order.** Part 3 was first slung on the city's pin
  `efe6a42`, re-slung on the pin moved to the merged context-path fix, and is
  re-slung again on the pin moved to the merged root-record fix (What the
  spike settled), whose `propose` is the same. Its build inputs ask
  its finalize, as an approved instruction, to trace each convoy item's head
  as a `git:<sha>` entry, which is what that `propose` reads; nothing else in
  the pack or the city changes for it. Part 3
  carries every program change of the change (`weforge-stop`, the bridge),
  so part 5's deploy follows part 3's merge, and the pin then moves twice,
  under the arc's convention that the pin follows the pack: Task 6.1 moves
  both packs to part 3's merged commit after that deploy and before part 4
  is slung, so that part 4 and its publish run the new propose, park and
  hold with `weforge-stop` on Babbie for their recovery; Task 6.2, the spec's
  part 6, moves them to part 4's merged commit, which changes no program,
  before the drill. The drill runs on that pin.
- **The roles' provider.** The six implementation roles, `gc.run-operator`,
  `gc.implementation-worker`, `gc.publisher`, `superpowers.implementer`,
  `superpowers.finisher` and `superpowers.review-fixer`, run Claude Sonnet
  since city `f86a39a`, and every review stays on Codex Sol: each of the six
  has steps that must record on a bead other than the one it claimed, which
  the worker role forbade, and Codex kept to the role (What the spike settled,
  part 3's third run). The integration pack's copy of the role lets such a
  step write the beads its contract names; once the city's pin carries it,
  the six can return to Codex Sol, which is the city's change on the
  operator's word. The Goal's drill runs on Codex, so it waits on that
  return.
- **Publish while parked.** The helper's park records
  `gc.build.publish_status=parked` on the helper root instead of `failed`, so
  that the pointer, which waits for the helper's terminal outcome, reads none.
  The resume marker is `weforge.publish.resumed_at=<UTC>` on the helper root,
  each merge attempt records `weforge.forge.merge.attempted_at=<UTC>` beside
  the marker that is never cleared, and the helper's park mail dedups on
  `weforge.publish.parked:<helper root id>:<resumed_at, or none>`.
- **The parked ref** is `refs/weforge/parked/<source anchor id>/<YYYYMMDDTHHMMSSZ>`;
  the source anchor records `weforge.worktree.parked_ref` and
  `weforge.worktree.parked_head`.
- **The `prepare-review` shadow** is the neutral pack's own prompt, as the
  publish pointers are, pinned by its test, not a recorded copy: it adds a
  hold before the base's duties and keeps them.
- **`weforge-stop`'s interface** is Task 3.3's: `weforge-stop <build-root>
  [--rig <rig>] [--city <path>]`, run as `gc weforge-method stop`, lines `closed:`,
  `left:`, `released:` and `session:` on standard output, exit 0, 1 or 2 as
  the hand's.
- **The appended record** is one field, `appended_text`, beside the
  substitution's two, which an entry may also carry; a prompt copy carries no
  header, since a Markdown prompt's `#` line is a heading; its bytes are
  upstream's, with any recorded substitution made, followed by
  `appended_text`.
- **Settled with the Mayor's approval:** the park is bd's `blocked` status and
  the resume the one update, as the spec gives them, since closing a step
  holds nothing in this city (What the spike settled, (b)); no second helper
  for `open-pr`, since a parked iteration never spends the gate's attempt
  (spike (a)); the drill's cut is an nftables table on Babbie set with root
  by a hand, Babbie having no compute client service to stop, which is
  narrower than stopping the compute box's SSH and stops every `cargo` on
  Babbie while it stands (Task 7.3); and the pin moves twice, with part 5
  before part 4, so that part 4 runs the new helper with `weforge-stop` on
  Babbie.
- **The drill's part is made anew.** "weforge-method: rust-shop's deferred
  review findings (superpowers-integration drill)" and its three tasks are
  closed, task 1 carrying `gc.outcome=pass`, a `work_dir` whose worktree is
  gone and a drain reservation, so a re-sling would skip task 1 and fail task
  2 on the missing worktree. The plan creates a new part and three tasks with
  the same work, and new inputs at
  `docs/superpowers/builds/parking-recovery-drill/`; the old inputs stay as
  history.

## Parts, in order

Each part's work in its repository goes on a branch named below; the
dispatched path cuts each task's worktree from the forge's default branch or
from its blocker's commit, and publish assembles the commits in convoy order
onto a delivery branch, so for parts 3, 4 and 7 this branch carries only the
plan and the inputs.

### Task M: the pilot's base, re-measured (the Mayor, first)

Read only, before any sling; the spike ran these commands once and its
figures are above, so this task re-runs them for the record.

- [ ] **Step 1: capture.**

      M=/var/mnt/scratch/archive/parking-recovery/measure
      mkdir -p $M
      gc bd --city /var/home/pentaxis93/cities/weforge --rig weforge-commons list --all --json -n 0 > $M/commons-beads.json
      grep '"execution.step_started"' /var/home/pentaxis93/cities/weforge/.gc/events.jsonl > $M/events-step-started.jsonl
      cp /var/home/pentaxis93/cities/weforge/.gc/usage.jsonl $M/usage.jsonl

- [ ] **Step 2: measure.** `python3 -I
      /var/mnt/scratch/archive/superpowers-integration/scratch/measure.py
      $M/commons-beads.json $M/events-step-started.jsonl $M/usage.jsonl wc-he2m
      --check > $M/pilot-run2.txt`. Read the `--check` listing: each task's
      lane holds `prepare-worktree` to `verify-test-passes`, its review
      `task-review` to `close-source-anchor`, and the design, spec and plan
      stages fall in no task; correct nothing silently, and say so if a class
      is wrong.
- [ ] **Step 3: record.** The figures go into the arc's evidence section 5
      (Task 7.9), "The base, re-measured": a table per task (wall-clock,
      output and cache read, beads, hops, sessions, lane and review apart),
      the run's convoy review, finalize and publish, the unattributed share,
      and the sentence that the whole-run 4.6M also holds the design, spec and
      plan stages (about 0.84M), the review, finalize and publish (about
      0.53M) and the unattributed rows, which is why it was not comparable
      with the integration's 38.7k a task. The raw output stays under `$M`.

### Part 1: pentaxis93-nix-config, the gc build (running)

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, default
branch `main`, branch `parking-recovery`. Running in a hand under the
Mayor's brief `/var/mnt/scratch/archive/parking-recovery/part-1-brief.md`,
whose tasks and checks this plan does not repeat. What the later parts need
from it: the version string `gc version` reports (the hand names it in its
mail; `1.5.1+7497` or its own choice), and part 1's merged commit on
`main`, which part 2 bumps to. The Mayor opens and merges its patch; its task
closes on the merge.

### Part 2: weforge-infra, the deploy

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, default branch
`main`, branch `parking-recovery`. A hand the Mayor starts
(`gc weforge-method hand weforge-infra parking-recovery --no-attach`), after
part 1 merges and after this plan's branch is pushed, since the deploy
restarts Babbie. Subjects in weforge-infra's form (`babbie: take ...`).

- [ ] **Step 1: the input.** In the hand's worktree, edit `flake.nix`'s
      `pentaxis93-nix-config` `rev` to part 1's merged commit and run
      `bin/nix flake lock --update-input pentaxis93-nix-config`; `git diff`
      shows the `rev` and `flake.lock` only.
- [ ] **Step 2: the checks.** `free -m` (stop below 1 GiB), then the full
      `tests/run`, detached, its log under `/var/mnt/scratch/parking-recovery/part-2/`;
      expected to end with every check passing, `guest-babbie` among them.
- [ ] **Step 3: commit and merge.** Commit `babbie: take Gas City 1.5.1 with
      the latch-claim fix`; `git branch -vv` shows the branch tracking
      nothing; `git push -o no-sync rad
      parking-recovery:refs/heads/parking-recovery`; the hand mails the Mayor
      the head; the Mayor opens and merges the patch as Babbie with
      `weforge-method.radicle`'s forms.
- [ ] **Step 4: the proposal.** The Mayor sends one `escalate` proposal,
      door 3 ("an act only a hand outside the city can do": a deploy that
      restarts Babbie runs from a workstation), with a 24-hour deadline,
      naming the merged commit and what the deploy restarts, the option of
      deploying at the deadline (its own) and the operator's of naming
      another window. It does not wait for a word: at the deadline, or
      earlier on the operator's +1, it runs Step 5.
- [ ] **Step 5: the deploy from Oreb**, run by the Mayor over `ssh oreb`,
      detached there so that Babbie's restart cannot end it, in the form of
      the Mayor's channel's deploy
      (`/var/mnt/scratch/archive/mayor-channel/deploy-operator-steps.md`):
      push the merged commit to Oreb's `reviewed` branch; on Oreb in
      `~/src/weforge-infra`, `systemctl --user stop weforge-mirror.timer`,
      wait for `weforge-mirror.service` inactive, `git merge --ff-only
      reviewed`, `git status --porcelain` empty, then `systemd-run --user
      --unit weforge-deploy-parking-recovery-gc --collect -p
      WorkingDirectory=$HOME/src/weforge-infra -E
      WEFORGE_INFRA_OPERATOR_KEY=$HOME/.ssh/id_ed25519
      $HOME/src/weforge-infra/bin/deploy --skip-checks .#metal-1`, and
      `journalctl --user -u weforge-deploy-parking-recovery-gc` until
      `Deployment confirmed.` with no rollback line; then `systemctl --user
      start weforge-mirror.timer`.
- [ ] **Step 6: the check.** After Babbie is back: `gc version` prints part
      1's version string; `systemctl --user is-active gascity.service`
      prints `active`; `gc --city <city> doctor --check
      weforge-method:formulas-win` and `--check weforge-superpowers:formulas-win`
      pass. Close the deploy's task with the commit, the time and the version,
      and the proposal with `weforge.escalation.closed_by=mayor` and the
      reason "deployed".

### Part 3: weforge-method, the neutral pack

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 3.1 to 3.5 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge as Babbie, the Mayor slinging and touching
nothing until the merge.
`artifact_root=docs/superpowers/builds/parking-recovery/`. First slung after
part 2's deploy, on the pin `efe6a42`, and re-slung over the same convoy on
the pin moved to the merged context-path fix and again on the pin moved to the
merged root-record fix (What the spike settled); it is the first chained build
on a gc with #7497, the fix's proof. Findings it takes: propose's trace form
(3.1), a parked merge's way back (3.1), the convoy review on a failed drain
(3.2), the reservations a forced delete leaves (3.3), the bridge's reclaim
(3.4), the task blocked on two independent tasks (3.4, 3.5), the session never
started (3.4).

#### Task 3.1: the publish helper takes the worktree record, and parks and resumes

Blocks Task 3.2.

**Files:**
- Modify: `assets/workflows/publish/propose.md`, `assets/workflows/publish/merge.md`, `tests/publish.rs`

**Brief (the bead's description):**

Two changes to the pack's publish helper (the spec's "Publish takes a build's
commits from the worktree record" and "A parked merge's way back", with its
paragraph on `open-pr`'s gate; the plan's Decisions, "Publish while
parked").

In `propose.md` (step `push`), rewrite step 2. For each convoy item in order,
read its source anchor's `work_dir`, `weforge.worktree.base` and
`weforge.worktree.stacked_on`, which the pack's `prepare-worktree` stamps.
The item's own commits are `git -C <work_dir> rev-list --reverse
<base>..HEAD`; cherry-pick each once, in order. Each of these fails the step
with its reason as `gc.failure_class`: the anchor lacks a record
(`worktree_record_missing`); the worktree is missing or its `git rev-parse
--path-format=absolute --git-common-dir` is not the rig repository's
(`worktree_missing`); the base is not an ancestor of the head
(`base_not_ancestor`); the range is empty, base equal to HEAD
(`empty_range`); for an item whose `weforge.worktree.stacked_on` names an
anchor, its base differs from that anchor's worktree HEAD (`stack_mismatch`).
Trace entries are no longer read for commits; when the final report carries
`git:<sha>` entries, each must be among the commits found, and a
disagreement fails the step (`trace_disagrees`). Delete the old sentences on
traced commits, "assembled from its traced commits alone" included.

In both prompts, the terminal failure handler parks instead of ending. In
`merge.md`, "Every terminal failure notifies once" becomes a park: record
`gc.build.publish_status=parked`, `gc.build.publish_action=failed`,
`gc.build.publish_reason=<reason>` on the helper root, keep every record it
keeps today (the refusal, the attempt marker), and set this iteration's
status `blocked` with `gc.work_outcome=blocked`, `gc.failure_reason=<reason>`
and the assignee cleared, with the Decisions' command form; never write
`gc.outcome=fail` on the iteration and never close it, since its gate would
close failed and the helper root after it. Send one `gc mail send mayor
--notify --dedup weforge.publish.parked:<helper root id>:<resumed_at, or
none>` with the slug in the subject and the proposal, the reason and the
resume to use in the body (`open-pr` alone for a transient refusal; `push`
then `open-pr` for a moved target or a changed tree). `propose.md`'s "Any
refusal or error fails the iteration" becomes the same park on the `push`
step itself, with the same mail. Replace "Close the iteration failed and
leave the step parked. Stop without another proposal ... Even
`target-moved` needs a separate future resolution." by the park.

The resume rules. In `merge.md`'s "Recover before considering a merge": the
marker `weforge.forge.merge.attempted` is still never cleared, and every
merge records `weforge.forge.merge.attempted_at=<UTC>`. When the marker is
set, read `weforge-forge state <id>`: merged at the tested head is the
success path as today; an open proposal whose current revision's head is
`weforge.publish.tested_commit`, with `weforge.publish.resumed_at` newer than
`weforge.forge.merge.attempted_at`, is merged once more and the new attempt's
time recorded; a head that is not the tested commit is a park; anything else
is a park. One attempt per resume replaces one attempt ever. In
`propose.md`: when `weforge.forge.propose.id` is recorded and either the
proposal's base is no longer the forge's head or the items' commits step 2
finds differ from those the recorded assembly carried (a changed tree), make
a fresh delivery worktree from the forge's head, cherry-pick the items' commits again (step 2), run the checks
again, and update the same proposal with `weforge-forge propose --id <id>`,
never a second proposal; record the new `weforge.publish.base`,
`weforge.publish.tested_commit` and `weforge.forge.propose.revision`.

Tests in `tests/publish.rs`, in its style: `push_takes_each_items_commits_from_its_worktree_record`
pins `work_dir`, `weforge.worktree.base`, `weforge.worktree.stacked_on`,
`rev-list --reverse <base>..HEAD` and the five failure classes, and that the
prompt no longer says "traced commits alone"; `a_git_trace_is_checked_not_read`
pins `trace_disagrees`; `the_helper_parks_and_never_closes_a_failed_iteration`
pins in both prompts `--status blocked`, `gc.work_outcome=blocked`,
`--assignee ""`, `gc.build.publish_status=parked`, the mail's dedup key, and
that `merge.md` no longer says "Close the iteration failed";
`a_resume_merges_once_more` pins `weforge.publish.resumed_at`,
`weforge.forge.merge.attempted_at`, "never cleared", `propose --id`, "moved
target" and "changed tree". The
existing tests keep their meaning; `a_refused_merge_mails_the_mayor_once`
follows the new mail form.

Verify: `cargo test --test publish --test merged`, `cargo clippy
--all-targets -- -D warnings`, `cargo fmt --check`.

Commit: subject `Take a build's commits from each item's worktree record, and park the publish helper rather than end it`.

- [ ] **Step 1: change the tests**; run them; expected: fail.
- [ ] **Step 2: edit the two prompts.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.2: the drain's prompts: the stacked retry and the convoy review's hold

Blocked on Task 3.1. Blocks Task 3.3.

**Files:**
- Modify: `assets/workflows/do-work/prepare-stacked-worktree.md`, `tests/do_work.rs`, `tests/publish.rs` (the `refs/` rule only)
- Create: `assets/workflows/build-from-convoy-base/prepare-review.md`, `tests/convoy_review.rs`

**Brief:**

Two prompts of the dispatched path (the spec's "Resume", its paragraph on the
fallback, and "The convoy review on a failed drain").

In `prepare-stacked-worktree.md` step 4, replace the retry rule ("If it
exists (a retry), reuse it only when ... `merge-base --is-ancestor <base>
HEAD` succeeds; otherwise fail closed.") by: an existing worktree of this
repository whose HEAD is the base and whose tree is clean (no change, no
untracked file) is reused. One whose HEAD descends from the base and is ahead
of it, or whose tree is not clean, keeps what it holds at a parked ref
before it is reset: when the tree is not clean, commit everything in it,
untracked files included, onto its HEAD with a commit whose message names the
task by its title, never a store ID, and says it was parked; record the resulting head at
`refs/weforge/parked/<source anchor id>/<UTC time as YYYYMMDDTHHMMSSZ>` with
`git update-ref`; set `weforge.worktree.parked_ref=<that ref>` and
`weforge.worktree.parked_head=<its commit>` on the source anchor; then `git
reset --hard <base>` and `git clean -fd`, so the retry starts from a tree in
which the task is not implemented. A worktree whose HEAD does not descend
from the base fails closed as today and names it. The base is still
recomputed from the blockers or the forge's head, never read from the
worktree. In `tests/do_work.rs`, `the_prompt_keeps_upstreams_step_and_bases_a_blocked_task_on_its_blocker`
keeps its rules but drops `merge-base --is-ancestor` from the retry's
sentence if it moves, and a new test
`a_retry_keeps_a_parked_tasks_work_at_a_ref_and_starts_from_the_base` pins
`refs/weforge/parked/<source anchor id>/`, `weforge.worktree.parked_ref`,
`weforge.worktree.parked_head`, `untracked`, `git reset --hard <base>` and
`git clean -fd`. In `tests/publish.rs`,
`no_prompt_names_a_forge_command` keeps forbidding `refs/` everywhere except
the prefix `refs/weforge/parked/` in `do-work/prepare-stacked-worktree.md`
alone, and a line of the test asserts that exemption is that one file and
prefix.

New, `assets/workflows/build-from-convoy-base/prepare-review.md`, the
neutral pack's shadow of the base's step of that name. First, read the drain
for the implementation convoy: the drain bead under this root
(`gc.kind=drain`), its `gc.outcome`, and each row of its
`gc.drain_manifest.v1` with its item root's status and `gc.outcome`, and the
root's `gc.build.implementation_drain_outcome` when set. When every item root
closed `gc.outcome=pass`, do exactly the base's duties, keeping its text:
record the implementation evidence path as `gc.implementation.summary_path`
or `gc.build.implementation_summary_path` on the workflow root, validate the
inputs `build-from-review-base` needs, review or fix no code, and close.
When any item did not pass: record on the build root
`weforge.build.failed_items=<comma-separated source anchors>` and
`weforge.build.failed_reasons=<one line per anchor: its failure reason>`;
send one `gc mail send mayor --notify --dedup weforge.build.drain_failed:<build
root id>` whose subject carries the slug (the part's one label other than
`member:*`, as the pointer reads it) and whose body names the rig, the failed
tasks' titles and reasons, and the way back: fix or re-plan the failed task,
stop the build with `gc weforge-method stop <build root>`, and re-sling the
same convoy, whose drain skips what passed; then hold this step with the
Decisions' park command (`--status blocked`, `gc.work_outcome=blocked`,
`gc.failure_reason=drain_failed: <n> of <m> items`, assignee cleared). Never
close the step in that case, never write `gc.outcome`, and run no review.
`tests/convoy_review.rs`, new, in `tests/publish.rs`'s style:
`the_hold_shadows_the_bases_step_at_its_path` (the file exists at that path,
and the integration pack ships nothing under
`assets/workflows/build-from-convoy-base/`);
`a_passing_drain_does_the_bases_duties` (`gc.implementation.summary_path`,
`gc.build.implementation_summary_path`, `build-from-review-base`, "Do not
review or fix code"); `a_failed_drain_holds_and_mails_once` (`gc.drain_manifest.v1`,
`weforge.build.failed_items`, `--status blocked`, `--assignee ""`, the dedup
key, `gc weforge-method stop`, and no `gc.outcome=fail`).

Verify: `cargo test --test do_work --test publish --test convoy_review`,
clippy, fmt.

Commit: subject `Keep a parked task's work at a ref when its retry starts from the base, and hold the convoy review on a failed drain`.

- [ ] **Step 1: write and change the tests**; expected: fail.
- [ ] **Step 2: edit the stacked prompt; write the shadow.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.3: `weforge-stop`, which stops a build whole

Blocked on Task 3.2. Blocks Task 3.4.

**Files:**
- Create: `src/stop.rs`, `src/bin/stop.rs`, `commands/stop/run.sh`, `commands/stop/help.md`, `tests/stop.rs`
- Modify: `src/lib.rs`, `Cargo.toml`, `src/bin/test_double.rs` (only if its answers mode needs a new form)

**Interfaces:**
- Produces: the program `weforge-stop` and the command `gc weforge-method stop <build-root> [--rig <rig>] [--city <path>]`, named by Task 3.2's mail and Task 3.4's fragment.

**Brief:**

A pack command backed by a Rust program beside the hand (the spec's "Stopping
a build whole"; the source shows `gc convoy delete --force` closes a root and
every bead with its `gc.root_bead_id` as `skipped`, the drain control among
them, and leaves the item workflows open and every convoy member reserved to
the closed drain). `commands/stop/run.sh` is `exec
weforge-stop "$@"`, as `commands/hand/run.sh` is. `src/bin/stop.rs` parses
with clap as `src/bin/hand.rs` does: a positional `<build-root>`, `--rig
<rig>` and `--city <path>`, the city otherwise from `GC_CITY`, refused
without either. An explicit `--city` makes gc read the city's store and
disables its rig detection, so the program names the rig in every store
call: `--rig` when given, else the rig of `gc --city <city> rig list --json`
whose prefix is the build root ID's prefix (the part before its first `-`),
refused (exit 2) when none or several match.
`src/stop.rs` holds `pub fn run(args: Args, env: &Env) -> i32`, which runs
`gc` with an explicit environment as the pack's programs do (`src/process.rs`)
and always passes `--city`. In order:

1. `gc --city <city> bd --rig <rig> show <build-root> --json` (unwrap a
   one-element list). Refuse (exit 2) unless it is a workflow root (`gc.kind=workflow`)
   that has a drain step under it; find the drain bead among the beads whose
   `gc.root_bead_id` is the root (`gc --city <city> bd --rig <rig> list --all
   --json -n 0 --metadata-field gc.root_bead_id=<root>`) and read its `gc.drain_manifest.v1` rows' `item_root_id`
   and `member_id` in order, and the root's `weforge.publish.helper_root`.
2. `gc --city <city> convoy --rig <rig> delete --force <build-root>` first, so that the
   drain control closes and nothing above the items advances; then on the
   helper root when there is one and it is open; then on each item root that
   is open, in the reverse of the manifest's order, a dependant before its
   blocker. A root that is already closed is left as it is (`left:`), since
   a forced delete rewrites the outcome of beads that finished.
3. Sweep: every bead not closed (open, in progress or `blocked`) whose
   `gc.drain_control_id` is the drain's or whose `gc.root_bead_id` is one of
   the roots it closed is closed with `gc --city <city> bd --rig <rig> close <id> --reason
   "Stopped with its build by weforge-stop"` after `--set-metadata
   gc.outcome=skipped`.
4. Release: for each row's `member_id`, in order, `gc --city <city> bd --rig
   <rig> show <member_id> --json`; when the member's
   `gc.exclusive_drain_reservation` is the drain bead's ID, `gc --city <city>
   bd --rig <rig> update <member_id> --unset-metadata
   gc.exclusive_drain_reservation`, since only the drain's own terminal
   handlers release its reservations and gc's drain refuses a member
   reserved to another control (`internal/dispatch/drain.go`,
   `reserveDrainMember`); a member with no reservation, or one naming another
   control, is left as it is.
5. Beyond that release it touches neither the part's tasks (the source
   anchors) nor the input convoy: no status, close or other key of a task.

Output on standard output, one line each: `closed: <id> <build-root|helper-root|item-root|swept>`,
`left: <id> <kind> already closed`, `released: <member id> <drain id>`, and
`session: <session> held <id>` for
every bead it closed that carried `gc.session_name` (or `gc.session_id`) or
an assignee, so the Mayor reads them in `gc session list`. Exit 0 done; 1 a
command it ran failed, with that command's message on standard error, after
which it stops; 2 invalid arguments or a refusal. `commands/stop/help.md`, in
`commands/hand/help.md`'s form: what it does, its order, its output and exit
status, and that it retires when the city's gc carries #7944, whose run
cancel walks the item workflows.

`tests/stop.rs`, against the test double in its answers mode (canned answers
per call, the call log), in `tests/hand_command.rs`'s style:
`it_closes_the_build_root_then_the_helper_then_item_roots_in_reverse` (the
logged `convoy delete --force` calls are root, helper, item 3, item 2, item
1 for a three-row manifest); `a_closed_item_root_is_left_and_not_deleted`;
`the_sweep_closes_what_the_deletes_left_open` (an open bead under the drain
control and a `blocked` one under an item root are closed `skipped`);
`it_names_the_sessions_that_held_claims`;
`it_releases_the_reservations_that_name_the_drain` (after the sweep, each
member reserved to the drain gets one `update <member> --unset-metadata
gc.exclusive_drain_reservation` and a `released:` line, in manifest order);
`a_reservation_naming_another_drain_is_left` (no update for that member, nor
for a member with no reservation);
`it_touches_a_task_only_to_release_its_reservation` (the only calls naming a
source anchor are its `show` and that one `update`, and no call names
`gc.input_convoy_id`);
`a_bead_that_is_not_a_build_root_is_refused_with_2`; `a_failed_gc_call_exits_1`;
`run_from_the_city_it_finds_the_rig_by_prefix_and_names_it_in_every_call`
(every logged `bd` and `convoy` call carries `--rig <rig>`); `an_unknown_prefix_is_refused_with_2`.

Verify: `cargo test --test stop`, clippy, fmt.

Commit: subject `Add weforge-stop, which closes a build with its publish helper and item workflows and releases its tasks`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the program, the bin and the command.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.4: claims are gc's: the bridge publishes, and the fragment's rules

Blocked on Task 3.3. Blocks Task 3.5.

**Files:**
- Modify: `src/bridge.rs`, `tests/bridge.rs`, `src/bin/test_double.rs`, `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

The bridge loses its second job (the spec's "The bridge publishes"): remove
`RECLAIM_GRACE`, the `bd reclaim --older-than` call after the push, and the
double's acceptance of `reclaim` (`src/bin/test_double.rs`, bridge mode); in
`tests/bridge.rs` remove the assertions that order the reclaim after the
push and name it in the call list, and add `the_bridge_touches_no_claim`
(no call of any scenario names `reclaim`). The module doc's first paragraph
says the bridge publishes scopes and does nothing else; claims are released
by gc's orphan sweep and lease recovery.

The Mayor's fragment gains its rules (the spec's "Resume", last paragraph),
changing nothing else:

- The bullet "An expired claim is ready again through the store's reclaim or
  the city's hook recovery. Inspect that recovery ..." becomes: "A claim
  whose holder died is released by gc's orphan sweep, and one whose lease
  expired by gc's lease recovery; nothing else in the city releases a claim.
  Inspect that recovery and the existing workflow; do not mistake it for
  stuck work or duplicate its run."
- The bullet "A failed or parked workflow is yours to resolve ..." becomes
  the resume rule: a park's mail names the rig, the task, the step and the
  reason; remove the cause when the documents allow, and otherwise send a
  proposal through door 3 with `waits`; then resume in place with `gc
  --city <city> bd --rig <rig> update <step> --status open --assignee ""
  --unset-metadata gc.work_outcome --unset-metadata gc.failure_reason`, and
  for the publish helper first record `weforge.publish.resumed_at=<UTC>` on
  its root and, for a moved target or a changed tree, reopen `push` (`gc bd
  reopen`) and let it close before resuming `open-pr`'s iteration; when the hold is
  `prepare-review`'s on a failed drain, or a resume does not progress, stop
  the build with `gc weforge-method stop <build root>` and re-sling the same
  convoy. A parked build is never an escalation in itself. Do not bypass a
  park by making another convoy, forcing delivery, or slinging a later part.
- In "Sling the next rig part", after the `dep add` block: "A part's blocking
  edges must form one chain, each task blocked by the one before it alone,
  since the stacked worktree joins nothing; check the edge shape before the
  sling."
- In the same section, after the sentence on creating parts and tasks: "A
  session you created that has not started within the reconciler's
  ten-minute lease is closed and created again."

`tests/fragment.rs`: in `the_fragment_names_the_mayors_duties`, the duty
"expired claim" becomes "orphan sweep"; `the_fragment_names_gcs_two_claim_mechanisms` (orphan
sweep, lease recovery, no `reclaim`); `the_fragment_resumes_a_park_in_place`
(the resume command with `--status open` and `--assignee ""`,
`weforge.publish.resumed_at`, `gc weforge-method stop`, "never an escalation
in itself"); `the_fragment_requires_one_chain`; `a_session_not_started_is_created_again`.
The other tests pass unchanged.

Verify: `cargo test --test bridge --test bridge_dolt --test order --test
fragment`, clippy, fmt.

Commit: subject `Leave claims to gc: the bridge reclaims nothing, and the Mayor's fragment resumes parks and checks the chain`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: edit the bridge, the double and the fragment.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 3.5: ADR 0023, ADR 0020's amendment, the README and delivery

Blocked on Task 3.4 (the convoy's last).

**Files:**
- Create: `docs/adr/0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md`
- Modify: `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`, `README.md`, `docs/delivery.md`

**Brief:**

The records and documents of the neutral pack's part (the spec's "Parking in
Gas City's vocabulary", last paragraph, "The bridge publishes", "Stopping a
build whole" and "The chained drain").

ADR 0023, *A failure outside the code parks the work in Gas City's own
vocabulary, and a park resumes in place*, in the series' form (Nygard; Date
2026-11-09; Status Proposed; a line "Amends ADR [20](0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)."),
naming no model or version. Context: the pilot's six review rounds on a host
that could not build, the drain running past a failed item, no retry, the
build root closing without its items, the integration's convoy review on a
failed drain and the refused publish; the arc's principles; that a step
closed failed holds nothing in a city whose store is bd, as the spike found.
Decision: the test of a failure outside the code (the spec's one sentence and
its two clauses); a park is the step held in bd's `blocked` status with
`gc.work_outcome=blocked` and a reason, assignee cleared, one mail to the
Mayor; the resume is one update back to `open`; the same rule governs items,
the review suffix's hold and the publish helper; the fallback is
`weforge-stop` and a re-sling of the same convoy. Consequences: a park has no
time limit and nothing sweeps it; nothing re-runs a stage that passed; a
failed item still fails its dependants through the stacked worktree at the
cost of a short failing hop per step; claims are released by gc's orphan
sweep and lease recovery alone, so the bridge reclaims nothing (ADR 0020);
`weforge-stop` and the `prepare-review` hold retire at the pin bumps that
bring #7944 and the predecessor-failed drain, and the parking paragraph is
upstream's to have.

ADR 0020: under its Status, `Amended 2026-11-09 by [ADR 0023](0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md):
the bridge publishes and touches no claim.`; its Consequences gain one
sentence saying so.

`README.md`: the programs are eight, `weforge-stop` among them; a paragraph
on parking and stopping, after the hand's: a lane parks on a failure outside
the code and the Mayor resumes it in place; `gc weforge-method stop <build
root>` stops a build whole, its item workflows and publish helper included,
leaving the tasks and convoy for a re-sling, and retires with #7944; a
part's tasks form one chain, since the stacked worktree joins nothing; and
the bridge publishes and touches no claim. Leave the "Install" paragraph's
dated sentence as it is (the drill's part rewrites it).

`docs/delivery.md`: the eight programs in the opening and in Verification's
`command -v` line; in the gascity packs' pin paragraph, that a pin bump also
re-reads the pack's shadows that are its own text, the pointers and
`build-from-convoy-base/prepare-review.md`, against upstream's steps of the
same name.

Verify: `cargo test --test links --test pack --test skills`; `grep -c
weforge-stop README.md docs/delivery.md` counts at least one in each; then
`nix flake check`, detached with its log under
`/var/mnt/scratch/parking-recovery/`, ending in success.

Commit: subject `Record that a failure outside the code parks the work and resumes in place, and describe weforge-stop and the bridge`.

- [ ] **Step 1: write ADR 0023 and the amendment.**
- [ ] **Step 2: edit the README and delivery.**
- [ ] **Step 3: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 4: weforge-method, the integration pack

Same repository and rig. A second convoy over Tasks 4.1 to 4.4,
`superpowers-build-from-convoy`, as part 3 is built.
`artifact_root=docs/superpowers/builds/parking-recovery-integration/`.
Slung after Task 6.1, so that it runs the new helper and hold, with
`weforge-stop` on Babbie. Two of the task review's four lanes,
`spec-compliance-review` and `code-quality-review`, are already copies in the
integration pack, each with one substitution that says the review context
path is read from workflow root metadata (What the spike settled), and every
file under its `assets/` must be a recorded copy; part 4 appends the
paragraph to those two copies, and their entries carry both. Three more,
Superpowers' `superpowers-development/implement.md` and the base's
`build-from-review-base/finalize.md` and `repair-review.md`, are copies with
one substitution that names the workflow root (What the spike settled); they
are not among the ten, and part 4 leaves them as they are. So too the copy of
Gas City's worker role, `template-fragments/gc-role-worker.template.md`, with
one substitution that lets a step write the beads its contract names.

**The parking paragraph,** written once in Task 4.1 and appended byte for
byte to every copy. Its duties, in this order, the wording being the
builder's: the test, "can this be changed by editing the repository?", with
the classes outside the code (a tool or command missing, no space, a host or
service unreachable such as the compute client, the store, the forge or a
registry, permission denied, a resource exhausted, an infrastructure
timeout) and the code's (a compile error, a failing test, a lint finding, a
flaky test); never work around the environment by editing the repository (no
change to build routing, Nix or Cargo configuration, test runners or
environment scripts); a missing command or permission error that the
worktree's own changes introduced (`weforge.worktree.base..HEAD`) is the
code's; a reviewer whose verification command fails outside the code parks
and never records it as a finding; how to park, with the Decisions' command
and mail forms and classes, the slug read from the task bead's label; and
that a park overrides any instruction above it to close the step or record
`gc.outcome`, so after parking the lane closes nothing and ends.

The ten copies and their pristine digests at `0b0d962`:

| Copy under `methodologies/superpowers/` (upstream path is `superpowers/` + the same) | sha256 |
| --- | --- |
| `assets/workflows/superpowers-development/verify-test-fails.md` | `52fec8e4236d813b45c816a477ab80ca437ea30b29bbcb5d8a682b12e9c097ee` |
| `assets/workflows/superpowers-development/verify-test-passes.md` | `56e06285f5c013c448297d6e4aca7b55f8d5c3ba8288c41849947a0ae83d1e11` |
| `assets/workflows/superpowers-development/implement-change.md` | `9fc081b3dc6b0f088782b776ccb14966c1b3720eeaf039dfadcbc45b4b5b29eb` |
| `assets/workflows/superpowers-task-review/{target}.spec-compliance-review.md` | `df2937a5add637a8dfdcf6042ad31fcc8f8e0448937d241abc1927e783bd46e0` |
| `assets/workflows/superpowers-task-review/{target}.apply-spec-compliance-findings.md` | `85a0fa9d0d658aed395c0cb7370bf0968b24935e56e58c24d755505d58d04a3e` |
| `assets/workflows/superpowers-task-review/{target}.code-quality-review.md` | `0a2ed11f84cb77916775da23b9b5ac7f9e3e1cb8616e24388124bbff90ffd824` |
| `assets/workflows/superpowers-task-review/{target}.apply-code-quality-findings.md` | `b9dd61aa4888fd6a98d50fc0314dc2dbeb68d8d66e1a5a430962a80a7211e6f0` |
| `assets/workflows/superpowers-code-review/{target}.request-code-review.md` | `e6e868e0fc051ccea8308a34a70a7f99f2595e30b72f69327a62af643acd85cc` |
| `assets/workflows/superpowers-code-review/{target}.gap-analysis-review.md` | `a6197e91882c21108f8be8a32a8a121f196e2c98484b10d54e9afbb2ea3b049a` |
| `assets/workflows/superpowers-code-review/{target}.process-code-review.md` | `e3ad314d1acdeff12e7a41a283fcbe01dc2199acb6f3ee3028d403d63e00aa50` |

The file names hold the literal `{target}.`, as upstream's do.

#### Task 4.1: the record's appended form, and the item lane's copies

Blocks Task 4.2.

**Files:**
- Create: `methodologies/superpowers/assets/workflows/superpowers-development/{verify-test-fails,verify-test-passes,implement-change}.md`
- Modify: `methodologies/superpowers/upstream.toml`, `tests/upstream.rs`

**Brief:**

The integration pack's record grows one field for an appended paragraph
(the spec's "Parking in Gas City's vocabulary", second and third
paragraphs; the plan's Part 4 for the paragraph's duties and the digests;
the Decisions, "The appended record"). A `[[copies]]` entry carries the
substitution's `upstream_text` and `copy_text`, as today, or `appended_text`,
or both, as the task review's two reviewers' copies will (Task 4.2); it
carries `upstream_text` and `copy_text` together or neither, and at least one
form. A prompt copy has no header, as the integration pack's five prompt
copies and its fragment copy already have none: its bytes are upstream's file, with the substitution made
when the entry has one, followed by `appended_text`, which begins with the
empty line that separates it from upstream's last line. Copy the three item
lane prompts from the pack cache, append the parking paragraph, and record
each, `path` and `upstream_path` as the table gives, `sha256` from the table.

`tests/upstream.rs`: `check_copy` handles the three forms; for an entry with
`appended_text`, the file ends with it and it occurs once, and the bytes
before it, with any substitution undone, hash (by `sha256sum`, as the test
already spawns) to `sha256`; new `an_entry_substitutes_appends_or_both` and
`every_appended_text_is_the_same_paragraph` (all appended entries of a record
are byte-identical); `a_prompt_copy_with_one_byte_changed_is_refused` gains
the appended case. `tests/superpowers_pack.rs`'s
`the_packs_prompts_are_recorded_copies` already requires every file under
the pack's `assets/` to be an entry of `upstream.toml`. The
paragraph's own test, `the_parking_paragraph_parks_and_never_closes`,
pins in `appended_text` `--status blocked`, `--assignee ""`,
`gc.work_outcome=blocked`, `gc.failure_reason=`, `weforge.park.count`, the
six classes, `gc mail send mayor --notify --dedup weforge.parked:`, "editing
the repository", `weforge.worktree.base..HEAD`, and a sentence saying the
park overrides any instruction above it to close the step.

Verify: `cargo test --test upstream --test superpowers_pack`, clippy, fmt,
and `gc lint methodologies/superpowers` prints `ok`.

Commit: subject `Record copies that append one paragraph, and park the Superpowers item lane on a failure outside the code`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: write the copies and the record entries.**
- [ ] **Step 3: run the tests, clippy, fmt and `gc lint`**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.2: the task review's four lanes

Blocked on Task 4.1. Blocks Task 4.3.

**Files:**
- Create: `methodologies/superpowers/assets/workflows/superpowers-task-review/{target}.{apply-spec-compliance-findings,apply-code-quality-findings}.md`
- Modify: `methodologies/superpowers/assets/workflows/superpowers-task-review/{target}.{spec-compliance-review,code-quality-review}.md`, `methodologies/superpowers/upstream.toml`, `tests/superpowers_pack.rs`

**Brief:**

The same paragraph, appended to the four lanes of
`superpowers-task-review`: read it from the `appended_text` of any appended
entry in `methodologies/superpowers/upstream.toml`, which Task 4.1, this
task's blocker, wrote. `spec-compliance-review` and `code-quality-review` are
already copies, each recorded with one substitution that says the review
context path is read from workflow root metadata: append the paragraph byte
for byte to each copy as it stands, and add the same `appended_text` to its
entry beside its substitution, changing nothing else of the entry. Copy the
two apply-findings prompts from the pack cache
(`superpowers/assets/workflows/superpowers-task-review/` there), append the
paragraph byte for byte, and add an entry per copy with `path`,
`upstream_path` (`superpowers/` + the path), `sha256` from the table below
and the same `appended_text`. Upstream's four end in an empty line, which
stays as upstream's. A test in `tests/superpowers_pack.rs`,
`the_task_reviews_lanes_park`, names the four paths;
`the_task_reviews_lanes_read_the_context_path_from_the_workflow_root` keeps
passing. Inside a loop iteration
a parked lane holds its scope check and so the loop (the spec's
"Parking in Gas City's vocabulary");
nothing else of the expansion changes.

Verify: `cargo test --test upstream --test superpowers_pack`, clippy, fmt,
`gc lint methodologies/superpowers`.

Commit: subject `Park the Superpowers task review's lanes on a failure outside the code`.

- [ ] **Step 1: add the test**; expected: fail.
- [ ] **Step 2: write the four copies and entries.**
- [ ] **Step 3: run the checks**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.3: the convoy review's three lanes

Blocked on Task 4.2. Blocks Task 4.4.

**Files:**
- Create: `methodologies/superpowers/assets/workflows/superpowers-code-review/{target}.{request-code-review,gap-analysis-review,process-code-review}.md`
- Modify: `methodologies/superpowers/upstream.toml`, `tests/superpowers_pack.rs`

**Brief:**

The same paragraph, appended to `superpowers-code-review`'s
`request-code-review`, `gap-analysis-review` and `process-code-review`: read
it from the `appended_text` of an appended entry in
`methodologies/superpowers/upstream.toml`, copy each upstream prompt from the
pack cache (`superpowers/assets/workflows/superpowers-code-review/` there),
append it byte for byte, and add an entry per copy with `path`,
`upstream_path`, `sha256` from the table below and the same `appended_text`, and a test `the_convoy_reviews_lanes_park`. With these the record
holds the ten copies the spec names, beside the three that name the workflow
root, and a test
`the_ten_command_running_prompts_are_copied` lists them.

Verify: `cargo test --test upstream --test superpowers_pack`, clippy, fmt,
`gc lint methodologies/superpowers`.

Commit: subject `Park the Superpowers convoy review's lanes on a failure outside the code`.

- [ ] **Step 1: add the tests**; expected: fail.
- [ ] **Step 2: write the three copies and entries.**
- [ ] **Step 3: run the checks**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.4: the integration README and the delivery pointer

Blocked on Task 4.3 (the convoy's last).

**Files:**
- Modify: `methodologies/superpowers/README.md`, `docs/delivery.md`

**Brief:**

`methodologies/superpowers/README.md`: under "What it carries", the parking
paragraph appended to the ten prompts that run commands, and what a park is
(the step held in bd's `blocked` status, one mail, resumed by the Mayor in
place, [ADR 0023](../../docs/adr/0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md));
how a chain stops at a failed item: the WeForge pack's stacked
`prepare-worktree` fails its dependant closed, and the dependant's later steps
fail on the missing worktree before it closes, at the cost of a short hop per
step, which upstream `main`'s predecessor-failed drain retires at the pin
bump; and, under "Staged for upstream" beside the context-path and root-record
wordings it already names, the two pieces that are upstream's to have and that
this change prepares no contribution for, on the operator's word: the parking
paragraph, and the convoy review's hold on a failed drain (the WeForge pack's
`prepare-review`), each retired by the pin bump that takes upstream's answer.
"Keeping the copies in step" says a copy substitutes one string, appends one
paragraph, or both, as its record says. `docs/delivery.md`'s pin paragraph
says the same of the records.

Verify: `cargo test --test links`; then `nix flake check`, detached, its log
under `/var/mnt/scratch/parking-recovery/`, ending in success.

Commit: subject `Describe the Superpowers integration's park and the two pieces that are upstream's to have`.

- [ ] **Step 1: edit the two documents.**
- [ ] **Step 2: run the checks**; expected: pass.
- [ ] **Step 3: commit.**

### Part 5: pentaxis93-nix-config and weforge-infra, the second deploy

After part 3 merges, since part 3 holds every program change and part 4
none. Hands the Mayor starts, branch `parking-recovery-pack`
in each repository.

- [ ] **Task 5.1, pentaxis93-nix-config** (`gc weforge-method hand city
      parking-recovery-pack --repo /var/home/pentaxis93/src/pentaxis93-nix-config
      --no-attach`): edit `flake.nix`'s `weforge-method` `rev` to part 3's
      merged commit, `nix flake lock --update-input weforge-method`, the
      `modules/weforge-method.nix` comment's program list to the eight;
      `tests/run --quick`, then `tests/run`, one at a time; commit `Take the
      WeForge pack with weforge-stop and the bridge that publishes only`;
      push with the full refspec; the Mayor merges.
- [ ] **Task 5.2, weforge-infra** (`gc weforge-method hand weforge-infra
      parking-recovery-pack --no-attach`): as Part 2's Steps 1 to 6, with
      Task 5.1's merged commit, the commit `babbie: take weforge-stop and the
      bridge that publishes only`, the unit `weforge-deploy-parking-recovery-pack`,
      and the check `command -v weforge-stop weforge-forge weforge-bridge
      weforge-merged-check weforge-move-parts weforge-hand weforge-channel
      weforge-watchdog` printing eight paths. The deploy is the Mayor's
      proposal with a 24-hour deadline, run from Oreb as Part 2's.

### Part 6: weforge, the city

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, default branch
`main`, the city's own repository. The Mayor's hand, under the arc's pin
convention, in a worktree under `/var/mnt/worktrees/cities/weforge/` with
`--no-track`, the checkout at `~/cities/weforge` staying on `main`. Each move
is delivery's step 3: every `version = "sha:<commit>"` of `weforge-method`
and `weforge-superpowers` in `pack.toml` and `city.toml` (city, every rig,
`[defaults.rig.imports]`) to the merged commit, `gc import install`, then,
each passing before the next, `gc config show >/dev/null`, `gc lint .`
printing `ok`, `gc doctor --check weforge-method:formulas-win` and `--check
weforge-superpowers:formulas-win` for four rigs, and `gc doctor` with no
check failing that passed before the move (recorded before and after); if
any fails, restore the files and `gc import install`, and brief what failed.
Commit, push with the full refspec, merge as Babbie, pull the checkout,
`gc reload`.

- [ ] **Task 6.1: the pin to part 3's merged commit,** after Task 5.2's
      deploy and before part 4 is slung, branch `parking-recovery-pin`;
      commit `Move the WeForge packs' pin to <short commit>, parking-recovery's
      neutral pack`.
- [ ] **Task 6.2: the pin to part 4's merged commit and the arc record,**
      after part 4 merges, branch `parking-recovery`, one commit `Move the
      WeForge packs' pin to <short commit>, and revise the city upgrade's
      record for parking and recovery`. In
      `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, change
      5's parenthesis "(gc 1.5.1's `on_item_failure = "skip_remaining"`, which
      upstream's separate drain omits, a one-line fix and a contribution
      candidate)" becomes "(the WeForge pack's stacked `prepare-worktree`
      already fails a dependant closed, and the remedy first named here, gc
      1.5.1's `on_item_failure = "skip_remaining"`, is withdrawn, since the
      separate drain never reads it)"; and the convention "Upstream is
      prepared, never filed." gains, at its end: "Parking and recovery
      prepared none, on the operator's word at its brainstorm; the convention
      stands for the arc, and that change names its two pieces of glue as
      upstream's to have." After the reload, the Mayor's next session holds
      the fragment's new rules.

### Part 7: the drill

The Mayor runs it after Task 6.2, with no other build running in any rig
(the drill's cut stops every `cargo` on Babbie).

#### The drill's part

"weforge-method: rust-shop's deferred review findings (parking-recovery
drill)", an epic in weforge-method's scope labelled `parking-recovery` and
`member:weforge-method`, with three tasks in one chain, the work the
integration's drill planned (its plan's Part 4), its earlier commits not
applied (the archived patches stay as they are): D.1 the forge reads
Radicle's output strictly; D.2 the bridge keeps a child's output when it is
cut short; D.3 the package, its check and its documents. Inputs at
`docs/superpowers/builds/parking-recovery-drill/`. Its merge closes the
city's task "weforge-method: rust-shop's deferred review findings", which
the Mayor closes with the merge in the reason. Each brief states the behavior
and its test; the Superpowers lane writes the failing test first.

##### Task D.1: the forge reads Radicle's output strictly

Blocks Task D.2.

**Files:** Modify `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`.

**Brief:** Two of rust-shop's deferred review findings in the forge,
`weforge-forge`. First, `src/forge.rs`'s patch state reads Radicle's
`timeline` and skips an entry that is not a string (`continue`), where the
Python it replaced raised: a malformed `rad` output fails open. Make a
timeline entry that is not a string fail the read with an error naming the
patch's `timeline` and the entry's position, as the other malformed fields
already fail ("'timeline' is not a list"); an entry that is a string naming
no revision is still skipped, as Radicle's own `latest()` does. Second, the
forge's JSON printer (`PythonStyle` in `src/bin/forge.rs`) writes DEL
(U+007F) raw, while Python's `json.dumps` with `ensure_ascii` writes
`\u007f`; write it as `\u007f`. Tests in `tests/forge.rs`, in its style: a
timeline holding a number or an object fails the state read with that error;
a timeline whose string entries name no revision by the author still reports
that; a string holding DEL prints `\u007f`, and other ASCII prints as
before. Verify: `cargo test --test forge`, `cargo clippy --all-targets -- -D
warnings`, `cargo fmt --check`, with
`CARGO_TARGET_DIR=/var/mnt/scratch/parking-recovery/target`. Commit: subject
`Fail the forge's patch read on a timeline entry that is not a string, and escape DEL as Python did`.

##### Task D.2: the bridge keeps a child's output when it is cut short

Blocked on Task D.1. Blocks Task D.3.

**Files:** Modify `src/bridge.rs`, `src/process.rs`, `tests/bridge.rs`, `src/bin/test_double.rs`.

**Brief:** Two of rust-shop's deferred review findings in the bridge,
`weforge-bridge`. First, the bridge runs a scope's sync through
`process::run`, which buffers the child's output and prints it only when the
child exits, so when the order's timeout kills the bridge the output is
lost. Pass the child's standard output and standard error through to the
bridge's own as they arrive, while still collecting them for the bridge's
records and its error fingerprint, so that a run cut short has printed what
the child had printed; add the function to `src/process.rs` beside `run`,
`run_bounded` and `run_attached`, std only, with an explicit environment as
every child of the pack is started. Second, the comment in `src/bridge.rs`
on a null `hq` ("as `not None` was for the Python") says why in terms of the
retired Python; say what the code does instead. Tests in `tests/bridge.rs`,
in its style, against the test double, which may be extended
(`src/bin/test_double.rs`; its answers mode now sleeps before it prints, so
add a way to print, then sleep): with a scope whose sync prints a line
and then sleeps, the test kills the bridge while the child sleeps, and the
line is in what the bridge had already printed; the existing scenarios keep
their meaning and their records. Verify: `cargo test --test bridge --test
bridge_dolt --test order`, clippy, fmt. Commit: subject `Stream the bridge's
child output, so that a run cut short keeps it`.

##### Task D.3: the package, its check and its documents

Blocked on Task D.2 (the convoy's last).

**Files:** Modify `flake.nix`, `README.md`, `skills/README.md`,
`docs/delivery.md`, `skills/*/SKILL.md` (wrapping only), `tests/pack.rs` or
a new test of the flake's text.

**Brief:** The rest of rust-shop's deferred review findings for
weforge-method. In `flake.nix`, the package `weforge-method` runs the whole
test suite, store tests included, every time Babbie rebuilds it: build the
package without its tests and let `checks.programs` be the same package with
its tests on, so that `nix flake check` runs them exactly as now; and give
the package `meta.mainProgram = "weforge-forge"`, the program every forge
operation goes through. In the documents: `README.md` says where the
programs are installed as standing truth, without dating it by a deploy;
`skills/README.md`'s "Install" sentence is rewritten as plain sentences;
`docs/delivery.md`'s step 3 says once where `gc import install` runs; and
the skills' `SKILL.md` files wrap their long prose lines, changing no word. A
test pins what can be pinned: the flake's package has its tests off and its
check on, and names `meta.mainProgram`. Verify: `cargo test --test pack
--test links --test skills`, clippy, fmt; then `nix flake check`, detached
with its log under `/var/mnt/scratch/parking-recovery/`, ending in success.
Commit: subject `Build the package without its tests, run them in the check, and tidy the documents the rust-shop review noted`.

#### Task 7.1: before the sling

- [ ] The drill's inputs are on weforge-method's `main` (this plan's branch
      merged), Task 6.2 is merged and the city reloaded, `command -v
      weforge-stop` prints a path, and no workflow root is open in any rig
      (`gc bd --city <city> --rig <rig> list --json` shows none with
      `gc.kind=workflow` open).
- [ ] The Codex reader for the measurement (Task 7.8) exists and was checked
      on a past Codex build before the drill: a hand the Mayor starts at the
      city writes `/var/mnt/scratch/parking-recovery/measure/measure.py`, the
      integration's script with `--codex-rollouts <dir>` added by Task 7.8's
      queries, and runs it with `--check` on superpowers-integration parts 1
      and 2's first run (Codex, slung 2026-11-08 22:32:36Z in weforge-method),
      reporting mapped and unmapped rollouts.

#### Task 7.2: the convoy

```sh
gc --city <city> convoy --rig weforge-method create --json parking-recovery <D.1>
gc --city <city> convoy --rig weforge-method add <convoy> <D.2>
gc --city <city> convoy --rig weforge-method add <convoy> <D.3>
```

with `<city>` `/var/home/pentaxis93/cities/weforge` and the tasks' IDs from
the drill's `tasks.md`.

#### Task 7.3: the cut

Babbie has no compute client service (What the spike settled). The cut is an
nftables table on Babbie that rejects Babbie's TCP to the compute box's SSH
port with a reset, so that `cargo` fails "cannot reach the compute pool"
outside the code; it needs root (on Babbie the supervisor's `PATH` puts a
`sudo` that is not setuid ahead of the wrapper, so the commands name
`/run/wrappers/bin/sudo`, which runs without a password), and so is set by a
hand the Mayor starts at
the city for the drill (`gc weforge-method hand city parking-recovery-drill
--repo /var/home/pentaxis93/src/weforge-infra --no-attach`), charged by mail
with exactly these commands, and the same hand reports by mail:

```sh
/run/wrappers/bin/sudo nft add table inet weforge_drill
/run/wrappers/bin/sudo nft add chain inet weforge_drill out '{ type filter hook output priority 0 ; }'
/run/wrappers/bin/sudo nft add rule inet weforge_drill out ip daddr 162.19.220.109 tcp dport 22 reject with tcp reset
/run/wrappers/bin/sudo systemd-run --unit weforge-drill-restore --collect --on-active=90min nft delete table inet weforge_drill
```

then, in a scratch Cargo project under `/var/mnt/scratch/parking-recovery/`,
`cargo metadata` fails with `failed: cannot reach the compute pool at
162.19.220.109`. The timer is the lift the spec allows when the
operator's seat is not needed; the operator may lift the cut sooner with
`/run/wrappers/bin/sudo nft delete table inet weforge_drill`. Record the cut's and the timer's
times.

#### Task 7.4: the sling

At once after the cut:

```sh
gc --city <city> sling weforge-method/gc.run-operator <convoy> --on superpowers-build-from-convoy \
  --var artifact_root=docs/superpowers/builds/parking-recovery-drill/ \
  --var requirements_path=docs/superpowers/builds/parking-recovery-drill/requirements.md \
  --var plan_path=docs/superpowers/builds/parking-recovery-drill/implementation-plan.md \
  --var decomposition_path=docs/superpowers/builds/parking-recovery-drill/tasks.md \
  --var interaction_mode=autonomous \
  --var push=true \
  --var open_pr=true
```

the inherited `drain_policy=separate` and `review_mode=agent` standing.
Record the sling's time (UTC, to the second) on the drill's part.

#### Task 7.5: the park, the proposal and the resume

- **The park expected.** D.1's `verify-test-fails` runs the first `cargo` of
  the build and meets the cut. Its bead goes to status `blocked` with
  `gc.work_outcome=blocked` and `gc.failure_reason=host-unreachable: failed:
  cannot reach the compute pool at 162.19.220.109`, and one mail reaches the
  Mayor, subject `parking-recovery: parked verify-test-fails in
  weforge-method`, the body naming the rig, "The forge reads Radicle's output
  strictly", the step and the reason, with no store ID. The item root, the
  drain and the build stay open; no review step of D.1 is created.
- **The proposal,** door 3 with `waits`, deadline 24 hours (the floor):
  "parking-recovery, the drill: the first task's `verify-test-fails` is
  parked on `failed: cannot reach the compute pool`, the drill's deliberate
  cut of Babbie's builds. I intend to let the restore timer lift the cut at
  <time> and resume the step in place when the compute box answers. Options:
  (1, mine) the timer; (2) lift it sooner yourself on Babbie with `/run/wrappers/bin/sudo nft
  delete table inet weforge_drill`. It waits on an act on Babbie's firewall,
  which the city does not make." It reaches the operator's phone as
  `mayor-escalation`.
- **The restore.** The Mayor reads the cut's end with `timeout 10 bash -c
  '</dev/tcp/162.19.220.109/22'` succeeding, records the time, and closes the
  proposal (`weforge.escalation.closed_by=mayor`, reason "the cut was lifted
  at <time> by <the timer or the operator>").
- **The resume in place:** `gc --city <city> bd --rig weforge-method update
  <the parked step> --status open --assignee "" --unset-metadata
  gc.work_outcome --unset-metadata gc.failure_reason`. Then the build runs
  through D.1's remaining steps, D.2 and D.3, the convoy review, finalize and
  publish to a merge, with no other hand.
- **The fallback,** only if the step is not claimed within twenty minutes of
  the resume, or the hold is `prepare-review`'s: `gc weforge-method stop
  <build root>` (it prints what it closed and the sessions to read in `gc
  session list`), then Task 7.4's sling again over the same convoy. The
  fallback is recorded as what ran, the change still completes if the build
  then merges with no further hand, and the in-place resume stays open as a
  finding.

#### Task 7.6: what the Mayor watches, and where

The Mayor touches nothing between the sling and the merge but Task 7.5's
acts. It reads, at each briefing and when mail arrives: the build root and
its steps (`gc bd --city <city> --rig weforge-method list --label
parking-recovery`, the root's `gc.build.*` metadata); the drain's
`gc.drain_manifest.v1`, each item root's state and its TDD lane and task
review; `gc session list` for the rig's `superpowers.*`, `gc.run-operator`
and `gc.publisher` sessions; its mail; and the artifact root's reports. The
in-place resume is shown by one workflow root with `gc.step_id`
`superpowers-build-from-convoy` over the convoy, D.1's item root the same
before and after, and the parked step's own bead closing `pass`; the
fallback by a second root. A failure is recorded where it shows (step,
reason, time), not repaired.

#### Task 7.7: the record of the run

When the part closes: the rig's beads (`gc bd --city <city> --rig
weforge-method list --all --json -n 0`), the events log filtered to
`execution.step_started` and `session.woke`, the usage log, and the Codex
rollouts of the window under `~/.codex/sessions` (originator `codex-tui`)
are copied under `/var/mnt/scratch/archive/parking-recovery/drill/`.

#### Task 7.8: the measurement

`measure.py` as Task 7.1 extended it, read only, with `--check` first:

- **Claims, per task and per run,** as the integration's Task 4.4 defines
  them: the build root's steps, each item's beads by `gc.root_bead_id`, the
  helper's by `weforge.publish.helper_root`; each bead's claims from its
  `gc.session_id` and `gc.claimed_at` to its close and every
  `execution.step_started` event; a task's wall-clock from
  `prepare-worktree`'s first claim to `close-source-anchor`'s close; the TDD
  lane and the review pair apart; beads, hops and sessions; the convoy review,
  finalize and publish apart; sling to merge to the merge step's close. D.1's
  time parked (its park to its resume) is reported apart from its wall-clock.
- **Tokens from the rollouts.** Each rollout maps to a gc session by the
  majority of gc's usage rows (provider `codex`) whose `upstream_req_id`
  `total:<n>` equals one of its `token_count` events'
  `info.total_token_usage.total_tokens`; a rollout no row matches maps to the
  session whose `session.woke` event falls within 120 seconds before the
  rollout's `session_meta.timestamp`, when exactly one does; the rest are
  reported unmapped with their tokens. A rollout repeats `token_count`
  snapshots, so a call is counted only where `info.total_token_usage.total_tokens`
  advances past the previous event's; the call's tokens are the advance of
  each cumulative field (output, reasoning output, input, cached input) at
  that event's timestamp, given to the session's claim whose window holds it
  and began last; calls in no window are unattributed. Per rollout, the sum of
  its counted calls equals its last `total_token_usage`, and the run's
  attributed, unattributed and unmapped sums equal the rollouts' totals over
  the run; both are checked and recorded.
- **Findings per review lane** as the integration's Task 4.4 reads them.
- **Against the target,** per task: wall-clock ≤ 60 minutes, output ≤ 100k,
  hops ≤ 12, beads as made (about 25); per run: convoy review, finalize and
  publish together ≤ 90 minutes, sling to merge ≤ 60 × 3 + 90 = 270 minutes.
- **Where it falls short:** tokens are attributed by session and window, not
  logged per step; a rollout mapped by a wake alone is mapped by time; gc's
  own Codex rows are incomplete (the finding under the arc's label), which is
  why they are used to map and not to count; a finding's weight is the
  report's prose.

#### Task 7.9: the record and the close

- **The evidence.** In a worktree of the weforge repository on branch
  `parking-recovery-evidence` (`--no-track` from `main`), evidence section 5,
  `## 5. Parking and recovery`, in the form of sections 1 to 4: closed date,
  home, spec, plan and record (ADR 0023); what was
  decided; what ran (the parts, path, merge, sling to merge); "The base,
  re-measured" (Task M); the drill with its per-task table against the
  target and beside the re-measured base and the integration's figure, the
  park, the proposal on the phone, the cut's lift and the resume (in place or
  the fallback), and the run's review, finalize and publish; where the
  measurement falls short; what was left in the rigs and removed; friction;
  what was settled. Commit `Record parking and recovery in the city upgrade's
  evidence`, push with the full refspec, merge as Babbie, pull `main`.
- **The close.** Remove the item worktrees, merged branches and reports the
  builds left, archiving reports under `/var/mnt/scratch/archive/parking-recovery/`;
  close the nine findings with their merges (below); close the city's task of
  the drill's title; close the build bead when every part labelled
  `parking-recovery` is closed in every scope; check the completion condition
  against the evidence and close the epic with the evidence's path in the
  reason, recommending the Mayor change as the next.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 3, weforge-method | this plan's branch merged: the spec, this plan, `docs/superpowers/builds/parking-recovery/{requirements,implementation-plan,tasks}.md`, status `approved`; part 2 deployed; for the next re-sling, the root-record fix merged and the pin moved to it, and the second run stopped whole with its reservations released | `docs/superpowers/builds/parking-recovery/` |
| 4, weforge-method | the same merge, with `docs/superpowers/builds/parking-recovery-integration/{requirements,implementation-plan,tasks}.md`; part 3 merged, Task 5.2 deployed and Task 6.1 merged | `docs/superpowers/builds/parking-recovery-integration/` |
| 7, the drill, weforge-method | the same merge, with `docs/superpowers/builds/parking-recovery-drill/{requirements,implementation-plan,tasks}.md`; Task 6.2 merged; Task 7.1 done | `docs/superpowers/builds/parking-recovery-drill/` |

Each is slung with the fragment as it stands at the sling: `--on
superpowers-build-from-convoy`, the seven `--var`s and the inherited
`drain_policy=separate`; each convoy holds its part's tasks in plan order.

## The beads, before the merge

This planning session creates the three rig parts and their tasks in
weforge-method's scope, with the fragment's command forms, before the Mayor
merges this branch, so that each `tasks.md` names its beads on `main`: each
part an epic labelled `parking-recovery` and `member:weforge-method` at P1
with no parent, each task a child with `--no-inherit-labels -l
parking-recovery -p 1` and its brief from this plan as its description, and
`bd dep add <later> <earlier>` in plan order. No edge joins the parts. The
city's scope is the Mayor's: parts 1, 2, 5 and 6 and their tasks are the
Mayor's to create there.

## What each part waits on

| Part | Waits on |
| --- | --- |
| M | nothing; the Mayor runs it first |
| 1 | running |
| 2 | part 1 merged; this branch pushed |
| 3 | this plan merged; part 2 deployed; the next re-sling, the root-record fix merged and the pin moved to it |
| 5 | part 3 merged; 5.2 on 5.1 |
| 6.1 | Task 5.2 deployed |
| 4 | Task 6.1 merged |
| 6.2 | part 4 merged |
| 7 | Task 6.2 merged; Tasks 7.1 to 7.9 in order |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| `gc version` on Babbie names the patched build, and a chained dispatched build (part 3) merged with no hand between the sling and the merge | Part 2's Step 6; part 3's merge and its build root's record (sling time, no hand) |
| every pack part merged, the pin at the merged commit, `gc lint .`, `gc doctor` and both `formulas-win` passing | parts 3 and 4's merges; Task 6.2's checks before and after |
| the drill ran: the park, the proposal on the phone, the cause removed, the item resumed in place (or the recorded fallback), the build merged through publish with no other hand; its measurement in the evidence against the target beside the re-measured base | Tasks 7.5 to 7.8; evidence section 5 (Task 7.9), with Task M's figures |
| the eleven findings closed on their merges | below |
| ADR 0023 in the series, the arc record's two sentences on weforge's `main` | Task 3.5 in part 3's merge; Task 6.2's merge |
| a drill that needed a hand beyond the cut's lift is a finding, and the change stays open until a run passes | Task 7.5's fallback rule; the epic stays open on any other hand |

The findings and the merges that close them:

| Finding | Closed on |
| --- | --- |
| Gas City's dispatcher routes a workflow's latch bead to an implementation worker, and the drain records the item failed | part 2's deploy and part 3's merge, the first chained build that finishes on it |
| publish helper (pack): propose reads an item's commits only from `git:<sha>` trace entries | part 3's merge (Task 3.1), proven by part 4's publish |
| superpowers-build-from-convoy: the convoy review runs after a failed implementation drain | part 3's merge (Task 3.2) |
| publish helper: a parked merge has no way back | part 3's merge (Task 3.1) |
| weforge-bridge runs `bd reclaim --older-than 16h` in every scope | part 3's merge (Task 3.4), delivered by part 5 |
| do-work (pack): a task blocked on two independent tasks can never start | part 3's merge (Tasks 3.4, 3.5: the rule in the fragment and README) |
| Gas City's session reconciler never started a session created after the supervisor's restart | part 3's merge (Task 3.4: the fragment's sentence); not filed upstream |
| superpowers-task-review: the spec and quality lanes are told to read `gc.superpowers.task_review_context_path` without being told it is on the workflow root | the context-path fix's merge, before part 3's re-sling |
| superpowers-development: the implement step's gate reads the summary path from the workflow root, but its prompt does not say to write the root | the root-record fix's merge, before part 3's next re-sling |
| `gc convoy delete --force` leaves each convoy member reserved to the closed drain | part 3's merge (Task 3.3) |
| Gas City's worker role allows updates to the claimed bead alone, while steps on the continuation's path must record on the workflow root or the source anchor | the role-shadow fix's merge, the pin moved to it and the six roles back on Codex |

## Left to the builder

Within the spec and the decisions above:

- The prompts' wording within their duties (Tasks 3.1, 3.2, 4.1), the
  parking paragraph's above all, written once.
- `weforge-stop`'s internals, its JSON parsing and its exact message text
  within Task 3.3's interface.
- The parked commit's message and identity, and the tests' helper names.
- ADR 0023's and the documents' prose, given their titles, decisions and
  consequences (Tasks 3.5, 4.4).
- In the drill's part, the forge's error text, the streaming function's
  shape and the flake's expression of "tests off, check on".

## Left to the Mayor

Points the spec cannot be planned around as written, planned around here:

- **The cut may land outside the ten prompts.** `verify-test-fails` is the
  first step whose prompt runs the test command; if D.1's lane ran `cargo`
  earlier, in `implement` (the inspection) or `write-failing-test`, it would
  meet the cut in a step the spec gives no parking paragraph. Such a run is
  not the drill's proof, whatever it then does: it is recorded as a finding,
  and the drill runs again on another part with chained Rust work in a rig
  (the city's ready rust-shop findings for weforge-infra are the candidate),
  its inputs planned first.
- **Part 3's finalize instruction.** Part 3's publish runs the pinned
  `propose`, which reads commits from `git:<sha>` trace entries. Its inputs
  ask its finalize to write one per item. If the finisher writes none and the
  helper refuses, part 3's build needs a hand to merge, and the completion's
  first condition, a chained build (part 3) merged with no hand, is not met:
  the refusal is a finding, the change stays open, and the plan does not
  move that condition to another part. Whether a later chained build that
  merges with no hand (part 4, the first on the new helper) may answer it is
  a trade-off the spec did not settle, the Mayor's to put as a door 1
  proposal then.
- **A long park keeps the publish pointer waking.** The pointer step waits on
  the helper's terminal outcome and gc stalls and wakes its session every six
  to twelve minutes (the pilot's catalogue); a parked merge prolongs that. It
  is upstream's behaviour and is measured, not changed.
- **The drill's part is made anew** (Decisions); the closed part from the
  integration's drill and its open input convoy stay as they are, for the
  Mayor's clean close.

## The review's round

A fresh Codex session (`gpt-6.1-sol`, medium reasoning, read only), given
only the spec, the arc's record, the Mayor's fragment, the
previous change's plan, this plan and its nine build inputs, reviewed them on
2026-11-09 and answered "approve with changes". It found the plan to build the
spec whole with the drill's new beads, the cut and the earlier pin move as
justified adaptations; no glue the first principle would remove and no
upstream default lightened; part 3's publish through the pinned `propose`
technically sound; the three convoys single chains; the requirements hashes
of all three input sets matching; and the park as bd's `blocked` status
justified by the spike and used consistently. Its review is kept at
`/var/mnt/scratch/parking-recovery/review.md`.

Taken, and applied above:

- **`weforge-stop` would have read the city's store.** An explicit `--city`
  makes gc read the city's store and disables its rig detection, so a rig's
  build root would not be found. Task 3.3 now takes `--rig`, or finds the rig
  by the root's prefix in `gc rig list --json`, names it in every store call,
  and tests that from a city-scoped invocation.
- **A changed tree had no resume.** Task 3.1's `push` now rebuilds the
  assembly when the target moved or the items' commits changed, and Task
  3.4's fragment reopens `push` for either.
- **Part 3's proof could move to part 4.** Left to the Mayor no longer moves
  the completion's first condition: a part 3 that needs a hand is a finding,
  and the change stays open; whether a later build may answer it is the
  Mayor's proposal then.
- **Codex snapshots would have been counted twice.** A rollout repeats its
  `token_count` snapshots; Task 7.8 and the spike's settled answer now count
  a call only where the cumulative total advances, and reconcile each
  rollout's counted calls with its last total.
- **Part 4's recovery would have lacked `weforge-stop`.** Part 3 holds every
  program change, so part 5's deploy now follows part 3, Task 6.1 follows the
  deploy, and part 4 runs with `weforge-stop` on Babbie; Task 6.2 follows part
  4, which changes no program.
- **Briefs that were not standalone or contradicted the code:** Tasks 4.2 and
  4.3 now say where the paragraph is and give their own verification, and
  each part 4 bead carries Part 4's paragraph duties and table; Task 3.4
  changes the fragment's duty test that pins "expired claim"; Task D.2 may
  extend the test double, whose answers mode sleeps before it prints; and
  Task 3.2's parked commit names the task by its title, not a store ID.
- **The cut can miss a covered step** (advisory). Taken in part: a run whose
  lane meets the cut outside the ten prompts is not the proof and the drill
  runs again on another part (Left to the Mayor). Declined: arming the cut on
  `write-failing-test`'s close, since the next step is claimed within seconds
  of that close and the Mayor would race the lane, and a trigger on a step's
  close is machinery the spec does not have.

The revision from part 3's first run had a round of its own on 2026-11-10: a
fresh Codex session (`gpt-6.1-sol`, medium reasoning, read only) found each
of the two prompt copies upstream's bytes with its one recorded substitution,
the tests refusing any other difference and any unrecorded file under the
integration pack's `assets/`, the wording upstream's own and the smallest
repair, the inputs' hashes matching, and the reservation model gc's. Taken:
the appended record's Decision now says a copy's bytes carry any recorded
substitution; the release is said to be the drain's own terminal handlers',
which include its failure paths; and "that paragraph alone" now reads
"nothing its record does not name". Taken in part: every pack bead carries
the Decisions, so all nine descriptions changed; this revision updates Tasks
3.3 and 4.2 and leaves the other seven, Task 4.1's and 4.4's among them, for
the Mayor to re-pour from this plan before part 4. Declined: a
compare-and-set release, since `weforge-stop` releases after the drain is
closed and before any re-sling, so no other drain can claim the member
between its read and its update, and `bd update` guards only status and
assignee. Its review is kept at
`/var/mnt/scratch/parking-recovery/review-context/review.md`.

The revision from part 3's second run had a round of its own on 2026-11-10: a
fresh Codex session (`gpt-6.1-sol`, medium reasoning, read only) walked every
step of the five compiled formulas and the three check scripts and found the
audit complete for the continuation's path, `prepare-convoy` rightly left
uncopied, each of the three copies upstream's bytes with its one recorded
substitution in upstream's words, the tests proving the bytes, the wording and
that no unrecorded or shared asset path exists, the shadow winning in the
scratch compiles, and the documents consistent; it answered "approve". Taken:
the spec and this plan say the three prompts do not name the root as that
record's destination, since each names it for another purpose; the
integration README says the copies are the separate drain's, the same-session
drain's `implement-item` keeping upstream's sentence. Declined: one general
sentence in `repair-review` naming the root for every branch, since a copy
carries one substitution and the approved branch is the one the continuation
reaches; the report-mode and blocked branches either do not run here or close
the step failed. Its review is kept at
`/var/mnt/scratch/parking-recovery/root-records/review.md`.

Each part's bead carries its brief from this plan with the Global
Constraints, and the pack parts' beads the Decisions, as this plan gives
them.
