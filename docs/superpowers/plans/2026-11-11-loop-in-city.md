# The Mayor: implementation plan

Date: 2026-11-11. Status: planned by the Mayor's session on 2026-11-11,
awaiting the Mayor's approval. Slug: `loop-in-city`. Home: weforge-method,
the WeForge pack. The sixth change of the city upgrade (`gascity-adoption`),
planned from the approved spec
`docs/superpowers/specs/2026-11-10-loop-in-city-design.md` in this
repository, as revised on 2026-11-11 from this plan's spike, and the arc's
record in the weforge repository,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

> **For agentic workers:** parts 1 and 5 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor), and part 8 is the third, made into beads by
> `gc weforge-method derive` from its section of this plan. A task's brief is
> what its bead carries. For parts 1 and 5 the bead carries the brief with
> this plan's Global Constraints and Decisions, and nothing else of the plan
> is needed; a derived part's bead carries its task's section alone, which is
> written to stand by itself.
> Parts 2, 3, 4, 6 and 7 are worked by hands and by the Mayor. Steps use
> checkbox (`- [ ]`) syntax.

**Goal:** every way work stops reaches the Mayor within minutes as one mail;
a new route is audited and proven before it is used; the Mayor reads one
coherent set of instructions in three layers; a change runs as phase beads;
a part's beads and build inputs are derived from the approved plan by a
command, and a build adds nothing to its repository but its final report;
and the Mayor hands its context to a fresh Mayor at a seam.

**Architecture:** stage one builds `weforge-wake`, a pack program run by three
city-scoped orders (`wake-closed` and `wake-crashed` on Gas City's events,
`wake-sweep` on a five-minute cooldown), adds the hand's sentence, the wake's
responses, the charge's record and the route audit's rule to the fragment
(part 1), delivers the program to Babbie with a read-only Healthchecks key
(parts 2 and 3), moves the city's pin and drills the wake (part 4). Stage two
builds `weforge-derive` and its command, publish's evidence step and
`weforge-evidence-check`, the fragment re-poured, the radicle skill's two
sentences and the record (part 5), delivers them (part 6), moves the pin,
cuts the city's prompt to its three layers, sets the context advisory and
hands the Mayor off (part 7), and proves the whole by weforge-commons' record
and CONTRIBUTING, derived, slung by the fresh Mayor and merged with no hand
(part 8).

**Tech Stack:** Gas City 1.5.1+7497, bd 1.3.2, Dolt 2.6.2, pinned in
pentaxis93-nix-config; gascity-packs at `0b0d962`; both WeForge packs at
`93816b5` until part 4; Rust 1.98 in the pack's crate with its existing
dependencies and no new one (ADR 0014 of weforge-commons); POSIX `sh` for
command shims and check scripts; upstream's `create_beads_from_tasks.py`,
run unmodified by `python3` with PyYAML from the supervisor's `PATH`; Nix
flakes; sops-nix and Bitwarden in weforge-infra; Radicle.

**Spec:** `docs/superpowers/specs/2026-11-10-loop-in-city-design.md`
(weforge-method).

## Global Constraints

Every dispatched task's brief includes these.

- Gas City 1.5.1+7497, bd 1.3.2 and Dolt 2.6.2 are pinned in
  pentaxis93-nix-config; gascity-packs is pinned at
  `0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`, read only, in the pack cache
  `/var/home/pentaxis93/.gc/cache/repos/5034dcabf6b099048268c251753d206a16b0234c413a949454eae6c0ef0d4da2/`;
  Gas City's source at v1.5.1 is at `/var/mnt/scratch/gascity-src/gascity`,
  read only. Nothing in this change edits upstream or prepares a
  contribution.
- The principles bind every task: a distribution supplies the minimum glue,
  users adapt to the system, and the command re-arranges and never
  composes. Add nothing that re-describes what Gas City already does, and
  change no upstream default before it has run.
- The city's scope is bridged to the public weforge repository and a rig's
  scope to its repository: every bead, mail, patch, commit message, report
  and test fixture is public text, names the change by its slug,
  `loop-in-city`, never by a store ID, and carries no credential, key, ping
  URL or output of a credentialed command. A program prints no store ID in
  a mail; a dedup key it sends carries none (a digest of an ID instead).
- A decision about the pack is a record in weforge-method's series (the next
  are 0024 and 0025), Proposed until a release contains it and revised in
  place until then (ADR 0001), naming no model or version. A record another
  one changes gains `Amended <date> by [ADR NNNN](<file>): <what>.` under its
  Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/loop-in-city/target`. Tests needing
  `bd` and Dolt are `#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]` and
  run under `nix flake check`.
- A tool call ends after ten minutes, so `nix flake check` is started
  detached with its log under `/var/mnt/scratch/loop-in-city/` and read from
  the log's end. One Nix command at a time; `free -m` first, stop below
  1 GiB available.
- Programs start children as the pack's programs do (`src/process.rs`), with
  an explicit environment and `gc --city <city>` on every call, and name the
  rig in every store call (`--rig <rig>`), the rig found from a bead ID's
  prefix in `gc --city <city> rig list --json` as `weforge-stop` finds it.
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode: canned answers per call and the call log, extended where a
  task says), in `tests/stop.rs`'s and `tests/hand_command.rs`'s style;
  prompt and fragment tests squash the text and assert phrases, in
  `tests/fragment.rs`'s style.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep
  their words; only the documents a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A failure no root's close reports.** The night's third failure was a
   worktree step closed `fail` with no loop around it, and its item root
   stayed open 28 minutes until the Mayor stopped it. `wake-closed` mails
   for a failed close of any bead in a workflow that is not one attempt of a
   loop, and its replay test of that run expects one mail (Task 1.2).
2. **A flood at the first run.** gc 1.5.1 hands an event order that has
   never run the whole log, and the city's log holds about 20,000
   `bead.closed` events. The program's own state starts at the log's head on
   its first run and mails nothing; a test runs it with no state over a
   stream of old failures and expects no mail (Task 1.1).
3. **Two forms of one payload.** The supervisor's stream nests the bead
   under `payload.bead`; the log file holds it flat under `payload`. The
   program reads both, and its tests feed both (Task 1.1).
4. **A folded failure that the Mayor has handled.** A second failure under a
   build whose first mail the Mayor has marked read is a new incident; one
   whose first mail is unread is folded. Both cases are tested against the
   double's inbox answer (Task 1.2).
5. **A key on a command line.** The Healthchecks key is read from its file
   and handed to `curl` on standard input (`--config -`), never as an
   argument, so it never shows in the process list; a test asserts no call
   in the log carries the key's text (Task 1.3).
6. **A derived copy committed.** `derive` writes only under the working
   directory outside the checkout, and its tests assert that the plan's
   repository has no new file after a run (Task 5.2).
7. **An ID published before its check.** The final report's evidence is
   written and checked before `push` makes or updates a proposal, so a
   stray store ID never reaches the forge (Task 5.3).

---

## What the spike settled

Run on 2026-11-11 under `/var/mnt/scratch/loop-in-city/spike/`, as the
earlier spikes ran: every command under `env -i` with `HOME`, `USER`, `LANG`,
`PATH` and `GC_HOME` inside the spike (`GC_SUPERVISOR_SYSTEMD_UNIT` and
`GC_SUPERVISOR_SCOPE` unset), `gc init --template minimal --default-provider
claude --no-start --skip-provider-readiness`, its own embedded store, imports
of scratch clones of gascity-packs at `0b0d962` and of weforge-method at
`93816b5`, and a rig `rigrepo` (prefix `rr`) added with `gc rig add
--start-suspended` and given the four rig imports. No agent session and no
controller was started, nothing ran against the live store, and the city,
its `GC_HOME`, the clones and their Dolt servers were removed at 00:57Z;
`gc cities` lists only `weforge`. The captures are kept at
`/var/mnt/scratch/loop-in-city/spike-out/`. What the city could not show was
read in Gas City's source at v1.5.1 and, read only, in the live city's
events log and `gc events` (allowed reads).

- **The script on Babbie.** `python3` on the supervisor's `PATH` is 3.13
  with PyYAML 6.0.3. Upstream's `create_beads_from_tasks.py`, run as shipped
  with `--city` on a `tasks.md` outside the rig's checkout, first with
  `--dry-run`, made both tasks (`issue_type` task, the payload's labels, the
  priority given, `acceptance_criteria`, metadata `gc.plan.key`,
  `gc.plan.kind=bead` and `gc.plan.parent_convoy`), the `blocks` edge, and
  the convoy (`gc convoy create` seeded with the first task, then `gc convoy
  add`), whose priority is 2 and which carries no label. It rewrote
  `tasks.md`: front matter `status: created`, `updated_at`,
  `created_beads_at`, and a `## Created Beads` table, `| Key | Kind | Bead ID
  | Title |`. Run again it refuses (`already has status: created; pass
  --force to rerun`); with `--force`, after a third task was added to the
  payload, it made only the third, added it to the convoy and chained it on
  the second, and rewrote no bead it had made. Every call it makes names
  `--rig <target_rig>`: it makes beads in a rig's scope alone. **Settled:**
  `derive` runs it unmodified as the spec says, writes descriptions the
  script then carries verbatim, rewrites a changed brief itself, and refuses
  a part whose repository is not a rig (the spec's revision; a finding,
  Left to the Mayor).
- **A task the script made, beneath a part.** `gc bd update <task> --parent
  <part>` keeps the ID (a top-level ID, not the hierarchical `<part>.<n>` of
  a task created with `--parent`); `bd ready` offers the first task with the
  part's epic open and holds the second. Beside a task of the drill's part
  (`issue_type` task, `parent` the part, labels the slug alone, priority 1),
  the script's task differs only by its `gc.plan.*` keys and its acceptance
  field. Gas City's drain builds its manifest from the convoy's `tracks`
  members and reads no parent (`internal/dispatch/drain.go`), and nothing in
  Gas City reads a `gc.plan.*` key. Draining needs a controller and workers,
  which the scratch city had not, so the first derived part to drain is part
  8, the route's proving run. **Settled:** the tasks are put beneath the part
  after the script, as the spec says.
- **The continuation and the skill's three files.** On the continuation's
  route nothing checks the three input files against a schema: the gate
  `build-artifact-valid.sh` runs only on the review, the implementation
  summary and the final report, and accepts an absolute path. The files are
  read by agents' steps: `prepare-convoy` ("source artifact paths are
  validated"), the pack's `prepare-review`, the code review's lanes and
  `finalize`, which traces them with hashes. The final report's
  `trace.upstream` may name absolute paths. **Settled:** `derive` writes the
  skill's form; whether those steps accept it on the route's models is the
  route audit's to read before part 8 (Task 7.3), with the fallback form the
  spec names ready to be planned if it finds otherwise (Left to the Mayor).
- **What publish needs.** The pack's publish pointer resolves `caller_root`
  (the build root), `part`, `convoy` (`gc.input_convoy_id` on the root),
  `artifact_root` (the sling's variable) and `slug` (the part's one label
  other than `member:*`) "from the build inputs and decomposition evidence";
  a derived part carries all of them, the part as every task's parent.
  **Settled:** publish needs nothing new to find a derived part.
- **What writes into the checkout.** Every report on the route is written
  under `artifact_root`, and the publish pointer's handoff beside the final
  report; the earlier builds' reports landed in the checkout because their
  `artifact_root` was relative. The only hard-coded `docs/superpowers/`
  paths in the route's packs are the brainstorming lane's, which is not on
  the route. **Settled:** an absolute `artifact_root` outside the checkout
  keeps the checkout clean; part 8 checks it at the merge.
- **Event orders.** Orders with `scope = "city"` are listed once in a city
  whose rig imports the same pack. Without a controller a close emits no
  `bead.closed`: the live log's are the controller cache's (actor
  `cache-reconcile`). An event emitted with `gc event emit bead.closed` made
  the order due (`gc order check`: `event: 1 bead.closed event(s)`), `gc
  order run` ran its exec with `GC_PACK_STATE_DIR=<city>/.gc/runtime/packs/<pack>`,
  `GC_CITY`, `GC_STORE_SCOPE=city` and no event, and the order's cursor then
  stood past it. `gc events` needs the supervisor's API even to list; only a
  watch takes a sequence number. In the live city, read only, `gc events
  --watch --type bead.closed --after <head − 400> --timeout 3s` printed 41
  envelopes (`seq`, `type`, `ts`, `actor`, `subject`, `run_id`, `ok`,
  `payload`) and exited; the stream nests the bead under `payload.bead`, the
  log file holds it flat. A workflow's beads carry `gc.root_store_ref`,
  `rig:<name>`. **Settled:** the program reads with that watch after its own
  last sequence number, both forms (the spec's revision).
- **The night, replayed.** The live log's `bead.closed` events of the night of
  9 to 10 November: run 1's task-review loop control (`gc.kind=ralph`) closed
  `fail` at 23:38:47Z after six failed attempts, each attempt's beads
  carrying `gc.attempt`; run 2's implement gate's control closed `fail` at
  00:59:22Z after three; run 3's `prepare-worktree` (no `gc.kind`, no
  `gc.attempt`) closed `fail` at 03:20:19Z and its item root stayed open until
  the Mayor's stop closed everything `skipped` at 03:48:25Z. The spec's rule,
  a failed workflow root or a spent loop control, would have missed run 3.
  Every failed close in the city's log of November without `gc.attempt` and
  under a workflow is in a build that failed; none is in the three clean
  builds (part 3's fourth run, part 4, the drill). The rule as revised, run
  over the captured runs (`/var/mnt/scratch/loop-in-city/check/rule.py`),
  mails once for each of runs 1, 2 and 3 (run 1's second failure folded) and
  once, `merged`, for each clean build. A bead's build is found through the
  item root's `gc.drain_control_id` (the drain's `gc.root_bead_id`) and the
  publish helper's `weforge.publish.caller_root`. **Settled:** the spec's
  revision of "A build's end"; the captures are at
  `/var/mnt/scratch/archive/loop-in-city/wake-replay/`
  (`part3-run1.jsonl` to `part3-run4.jsonl`, `part4.jsonl`, `drill.jsonl`: the
  `bead.created`, `bead.updated` and `bead.closed` events of weforge-method's
  beads in each run's window, flat).
- **A crashed session.** `session.crashed` is emitted where the reconciler
  sees a session tmux counts as running whose agent's process is gone, with
  pane output and no rate-limit screen, once per episode
  (`cmd/gc/session_reconciler.go`), subject the session's display name,
  payload `session_id`, `template`, `reason`, and the pane in its message.
  tmux keeps a dead pane under `remain-on-exit`, and `IsRunning` excludes
  such a corpse (`internal/runtime/runtime.go`), and the reconciler starts a
  desired session again, emitting `session.woke` with no reason. The city's
  log, 177,000 events since 3 November, holds no `session.crashed`.
  **Settled:** `wake-crashed` as the spec has it, reading only the subject
  and the template, never the message; a killed hand is expected to reach
  the Mayor through the sweep, and the drill records which order woke it
  (the spec's revision).
- **The Healthchecks key.** weforge-infra mints each declared secret of a
  guest from a source (`ops/src/cmd/vm_create.rs`, `source`): `Env` sources
  come from Bitwarden's `weforge-infra` project through `bin/ops`, and
  `bin/ops secrets reconcile <machine>` fills what is missing into the
  guest's sops file and commits it. Babbie's ping files are such secrets,
  owned by `pentaxis93` at `/run/secrets/pings/<name>`. Healthchecks makes a
  read-only API key only in its project settings, by a person; a read-only
  key's check list carries no ping URL. **Settled:** Part 3.
- **The context advisory.** An agent's patch takes `context_advisory`, with
  `enabled`, `window_tokens` and `tiers` of `threshold` (a percentage of the
  window) and `message` (a template with `UsedK`, `WindowK`, `Pct`); Gas
  City's default is on, at 60 and 80 percent, with messages that tell the
  session to `gc session reset` itself (`internal/config/context_advisory.go`).
  **Settled:** Task 7.2.
- **The city's prompt.** Its lines 1 to 63 are Gas City's
  `cmd/gc/prompts/mayor.md` at v1.5.1 byte for byte. **Settled:** Task 7.2
  keeps them as they are.
- **The pack's root of upstream's script.** `gc formula show
  build-from-convoy --json` lists `search_paths`, among them
  `<cache>/gascity/formulas`, whose `../assets/scripts/` holds the script.
  **Settled:** Task 5.2.
- **The route's client.** The city's Codex sessions moved from Codex 0.165.0
  to 0.167.0 at 22:15Z on 10 November (city `ac79219`), after the drill
  proved the route; provider, model and effort stand. The spec's route names
  the pins, the provider, the model and the effort, so this is no new route
  (Left to the Mayor).

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **`weforge-wake`'s interface.** `weforge-wake closed|crashed|sweep [--city
  <path>]`, the city otherwise from `GC_CITY`; the orders run it by name.
  Each subcommand keeps its own state file, `$GC_PACK_STATE_DIR/wake-closed.json`,
  `wake-crashed.json` and `wake-sweep.json`, so that the three orders never
  write one file; each run holds an exclusive lock on its file's
  `<file>.lock` (`flock` through `libc`, which the crate already depends on)
  from its read to its write, a run that cannot take the lock within 30
  seconds exits 0 printing `busy:`, and the file is written whole by rename.
  `closed` keeps its last sequence number and the mail sent for each build;
  `crashed` its last sequence number; `sweep` its episodes. Standard output,
  one line each, carries no store ID: `seeded: <type> at <seq>`, `mailed:
  <case> <rig>`, `folded: <case> <rig>`, `quiet: nothing stopped`. Exit 0
  done; 1 a command it ran failed, after which it records nothing past the
  last event it handled, so the next run takes it again; 2 invalid
  arguments.
- **The three orders,** `orders/wake-closed.toml`, `orders/wake-crashed.toml`
  and `orders/wake-sweep.toml`: `scope = "city"`, `no_work_gate = true`;
  `trigger = "event"` with `on = "bead.closed"` and `on = "session.crashed"`,
  `trigger = "cooldown"` with `interval = "5m"`; `timeout = "2m"`; `exec =
  'weforge-wake closed'`, `'weforge-wake crashed'`, `'weforge-wake sweep'`.
- **Reading events.** `gc --city <city> events --watch --type <type> --after
  <last seq> --timeout 5s`, taking every envelope it prints; with no state,
  `gc --city <city> events --seq` is recorded as the start and nothing is
  mailed. A payload's bead is `payload.bead` when present, else `payload`.
- **The cases and the mail.** Every wake is `gc --city <city> mail send mayor
  --notify --from weforge-wake --dedup <key> -s <subject> -m <body>`, the
  dedup key `weforge.wake.<case>.<12 hex digits of the sha256 of the
  incident's key>`. Subjects: `<slug>: a build merged in <rig>`, `<slug>: a
  build failed in <rig>`, `<slug>: a step is blocked in <rig>`, `<slug>: a
  hand has not started`, `<slug>: a hand is quiet`, `<slug>: a hand is
  gone`, `wake: a session crashed in <rig>`, `wake: a check is down`; where
  no slug is found the subject begins `wake:`. The body is two lines: the
  case with the hand's alias, the session's name or the check's name where
  the case has one, and where to look, `gc --city <city> bd --rig <rig> list
  --label <slug>` (or `gc --city <city> session peek <alias>` for a hand,
  `gc --city <city> session list` for a crash). No store ID, no pane text,
  no task title, no failure reason. A city-scope bead's rig is `the city`.
  A build's slug is its root's `weforge.publish.slug`, else the one label
  other than `member:*` of the first task of its convoy
  (`gc.input_convoy_id`).
- **What the program reads that the Mayor has handled.** A mail is handled
  once it no longer stands in `gc --city <city> mail inbox mayor --json`,
  which lists the Mayor's unread mail, by the message ID `gc mail send --json`
  returned.
- **The charge's record** is two keys on the bead the work belongs to:
  `weforge.charge.hand=<the hand's alias>` and
  `weforge.charge.at=<UTC, RFC 3339>`, set by the Mayor before it mails the
  charge, standing until the bead closes.
- **The sweep's rules.** A charged hand (a bead not closed, whether `open`,
  `in_progress` or `blocked`, with `weforge.charge.hand`, in the city's scope
  or a rig's) whose alias names no open session in `gc --city <city> session
  list --json` has not started while no session of that alias has been seen
  since the charge, and is gone after one has; a session whose `state` is
  neither `active` nor `asleep` is gone; an `active` or `asleep` one whose
  `last_active` is older than the quiet limit is quiet.
  The quiet limit is `WEFORGE_WAKE_QUIET` (default `15m`), the order's
  setting. Each case mails once per episode; an episode ends when the hand
  is seen active again or the bead closes. A blocked step is a bead in bd's
  `blocked` status under a workflow. The lanes that park mail with a dedup key
  that names the episode: `weforge.parked:<step>:<weforge.park.count>` for a
  lane's park, `weforge.publish.parked:<helper root>:<weforge.publish.resumed_at,
  or none>` for publish's, `weforge.build.drain_failed:<build root>` for the
  convoy review's hold. The sweep mails for a blocked step only when no
  message to the Mayor carrying the key of its current episode stands in the
  city's mail, read or unread, once per step and episode. A check is down when the Healthchecks API lists its `status` as
  `down`; `city-healthy` and `mayor-escalation` are skipped; one mail per
  check each time it goes down.
- **The Healthchecks read** is the channel's carrier's, in
  `src/channel/carrier.rs` beside its pings: `GET
  https://healthchecks.io/api/v3/checks/` with the key read from the file
  `WEFORGE_WAKE_CHECKS_KEY` names, given to `curl` on standard input as
  `--config -` (`header = "X-Api-Key: <key>"`), bounded as the carrier's
  pings are. The row is absent when the variable is unset.
- **The working directory** of a derived build is
  `<the rig's worktrees directory>/weforge-build.<slug>.<part number>/`, the
  rig's worktrees directory being where `<rig path>/worktrees` resolves
  (`/var/mnt/worktrees/<rig>` for each of the city's rigs, a path the
  repositories ignore), beside the item worktrees, which are named by task
  ID, and the hands' worktrees, `weforge-method.<slug>`; clean close tells it
  by the prefix `weforge-build.`.
- **`weforge-derive`'s interface.** `gc weforge-method derive <plan> --part
  <n> [--city <path>] [--dry-run]`, run by `weforge-derive`. It reads the
  plan's `**Spec:**` line for the spec's path, relative to the repository
  that holds the plan. Its output, one line each: `part: <id>`, `convoy:
  <id>`, `made: <task number> <id>`, `rewrote: <task number> <id>`,
  `removed: <task number> <id>`, `left: <task number> <id> claimed`, and the
  sling's lines `rig: <rig>`, `var: artifact_root=<dir>/`, `var:
  requirements_path=<dir>/requirements.md`, `var:
  plan_path=<dir>/implementation-plan.md`, `var:
  decomposition_path=<dir>/tasks.md`, `var: interaction_mode=autonomous`,
  `var: push=true`, `var: open_pr=true`. Exit 0 done; 1 a command failed;
  2 a refusal (a section it cannot read, a repository that is not a rig, no
  change epic for the slug, a script that cannot be found).
- **The plan's form `derive` reads.** A part is `### Part <n>: <repository>,
  <title>` up to the next `### ` or `## ` heading. Its prose before the
  `**Requirements**` line says what the part changes and what completes it;
  the line is followed by a numbered list (`1. …`), the part's requirements.
  Each task is `#### Task <n>.<m>: <title>` up to the next heading of its
  level or above, and its whole text is its brief; a line `**Covers:**
  <numbers>` in it names the requirements it covers. The tasks are chained in
  their order. Lines beginning `- [ ]` are checklist, not brief, and are
  dropped.
- **The three files** are the skill's form. `requirements.md`: front matter
  `plan_slug`, `phase: requirements`, `rig`, `rig_root`, `artifact_root`,
  `status: approved`, `created_at`, `updated_at`; `# Requirements: <title>`;
  `## Problem Statement`, the spec's `## Intent` verbatim; `## Solution`, the
  part's prose; `## User Stories`, the part's requirements; `## Out Of
  Scope`, the spec's `## Non-goals` verbatim; `## Other Notes`, `Spec:
  <path>. Plan: <path>, Part <n>.`. `implementation-plan.md`: the skill's
  front matter with `requirements_file`; `## Summary`, the part's prose;
  `## Current System`, `As each task's brief describes it.`; `## Proposed
  Implementation`, one line per task, `Task <n>.<m>: <title> (requirements
  <numbers>)`; `## Testing`, each task's `Verify:` paragraph under its
  number; `## Rollout`, `One convoy of the part's tasks in order, slung
  through the city's continuation; publish merges it through the forge.`;
  `## Open Questions`, `The approved plan, <path>, Part <n>, leaves none
  open.`, its source named. `tasks.md`: the skill's front matter with
  `requirements_file` and `implementation_plan_file`; `# Tasks: <title>`; a
  `## Bead Creation Payload` whose fenced `yaml` block is a JSON object
  (JSON is YAML, and every string is then a quoted scalar, keys like `8.1`
  included) with `target_rig`, `labels: [<slug>]` and one convoy, key
  `part-<n>`, title `<repository>: <title> (<slug>)`, `description` the
  part's prose, whose beads are the tasks, key `<n>.<m>`, `type: task`, the
  change epic's priority, the task's brief as `description`, and
  `dependencies` the task before. Every path in them is absolute. The fixed
  sentences are the command's interface, and the only text it writes; no
  planning goes into them.
- **Publish's evidence.** A new step of the pack's `publish` helper,
  `write-evidence` between `preflight` and `push`, routed to `gc.publisher`,
  writes the final report rewritten as the change's evidence at
  `<artifact_root>/evidence.md` and records `weforge.publish.evidence_path`
  on the helper root; it is gated by `[steps.check]` `max_attempts = 3`, exec
  `../assets/scripts/checks/evidence.sh`, which runs `weforge-evidence-check`
  on the recorded file (`weforge-evidence-check --bead <step>`, which finds
  the file from the step's root). `weforge-evidence-check <file> | --bead
  <step> [--city <path>]` exits 1 naming each line that holds `<prefix>-<id>` for any prefix in `gc
  --city <city> rig list --json` (the city's included), 0 otherwise. `push`
  adds the file as the proposal's last commit at
  `docs/evidence/<YYYY-MM>-<slug>.md`, or `<YYYY-MM>-<slug>-<k>.md` with the
  least `k ≥ 2` free when that path is taken on the delivery base, subject
  `Record <slug>'s evidence`.
- **The records.** weforge-method ADR 0024, *Work that stops wakes the
  Mayor, by Gas City's events where it fires them and a sweep where it does
  not*; ADR 0025, *The Mayor reads three layers, and a part's beads and
  build inputs are derived from the approved plan*, with `Amended 2026-11-11
  by [ADR 0025](...)` on ADR 0022; weforge-commons ADR 0019, *A change runs
  as phase beads under its epic, and the store is built in layers*, amending
  ADR 0013 in place.
- **The advisory's two messages** are Task 7.2's.
- **Stage one's drill makes its failure by the pack's own step.** The stacked
  `prepare-worktree` fails closed on a worktree whose head does not descend
  from its base; the Mayor makes the drill task's worktree path a worktree
  of weforge-method at a commit with no parent before the sling (Task 4.3).
  It is the night's third failure made on purpose.
- **The drill's part and its inputs.** "weforge-method: the wake's drill
  (loop-in-city)", an epic in weforge-method's scope labelled `loop-in-city`
  and `member:weforge-method`, with one task, "Leave the repository as it
  is", whose brief asks for no change; its inputs, at
  `docs/superpowers/builds/loop-in-city-wake-drill/`, are made as the
  previous change's were. It never merges: its build fails at its first step
  and is stopped.
- **The deploy phase.** This plan names deploys (Tasks 3.4 and 6.2), so the
  change gets a deploy phase bead, which the Mayor makes when it approves
  this plan (Left to the Mayor).

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched parts 1, 5 and 8 the dispatched path cuts each task's worktree
from the forge's default branch or from its blocker's commit, and publish
assembles the commits in convoy order, so for parts 1 and 5 this branch
carries only the plan and the inputs.

**Stage one, the wake.**

### Part 1: weforge-method, the wake

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.5 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge as Babbie, the Mayor slinging and touching
nothing until the merge. `artifact_root=docs/superpowers/builds/loop-in-city-wake/`.
Slung once this plan is merged, on the city's pin `93816b5`, every role on
Codex Sol as the drill ran; the route is the drill's, so no audit (What the
spike settled, "The route's client"; the route audit's rule enters the
fragment with this part).
The part is done when the program, its orders, the hand's sentence, the
fragment's additions, ADR 0024 and the documents are on `main`.

**Requirements**

1. `weforge-wake crashed` mails the Mayor once for each `session.crashed`
   after the last it handled, naming the session, and its first run starts at
   the log's head and mails nothing.
2. `weforge-wake closed` mails once for a build that merges and once for a
   build that fails, a failure being a failed close of a bead in a workflow
   that is not one attempt of a loop, folded under its build while the first
   mail is unread.
3. `weforge-wake sweep` mails once per episode for a charged hand that has
   not started, is quiet or is gone, for a blocked step no lane mailed, and
   for a Healthchecks check that goes down.
4. The three orders run the program, city-scoped, with no work gate.
5. The hand's prompt carries the sentence on notes; the Mayor's fragment
   carries the wake's responses, the charge's record and the route audit's
   rule.
6. ADR 0024 records the decision; the README, the roadmap and the delivery
   procedure describe nine programs and the wake.

#### Task 1.1: `weforge-wake`, its state, and `wake-crashed`

**Covers:** 1, 4

**Files:**
- Create: `src/wake.rs`, `src/bin/wake.rs`, `orders/wake-crashed.toml`, `tests/wake.rs`
- Modify: `src/lib.rs`, `Cargo.toml`, `src/bin/test_double.rs` (only where its answers mode needs a new form)

**Brief:**

A new pack program, `weforge-wake`, that tells the Mayor work has stopped
and does nothing else (the spec's "The wake", "Reading events", "A crashed
session" and "The mail"; the plan's Decisions on its interface, reading
events, the cases and the mail). This task makes the program, its state and
its first subcommand, `crashed`; Tasks 1.2 and 1.3 add `closed` and `sweep`.

`src/bin/wake.rs` parses with clap as `src/bin/stop.rs` does: a subcommand
`closed`, `crashed` or `sweep` (the latter two may refuse with exit 2 until
their tasks land: `closed` and `sweep` are accepted by the parser and print
`not yet` with exit 2 in this task), `--city <path>`, the city otherwise from
`GC_CITY`, refused without either. `src/wake.rs` holds `pub fn run(args:
Args, env: &Env) -> i32` and runs `gc` as the pack's programs do
(`src/process.rs`, bounded calls as the watchdog's `run_bounded`), always
with `--city`.

State: each subcommand's own file, `$GC_PACK_STATE_DIR/wake-<subcommand>.json`,
refused (exit 2) when the variable is unset; an exclusive `flock` on
`<file>.lock` (through `libc`) held from the read to the write, a run that
cannot take it within 30 seconds printing `busy:` and exiting 0; written whole
by rename to a temporary file in the same directory after the run; an absent
or unreadable file is no state. `crashed`'s file holds the last sequence
number handled.

Reading: with no recorded sequence number for the type, run `gc --city
<city> events --seq`, record it, print `seeded: session.crashed at <seq>`,
mail nothing and exit 0. Otherwise run `gc --city <city> events --watch
--type session.crashed --after <seq> --timeout 5s` and take every JSON line
it prints in order (an exit after its timeout with no lines is nothing to
do). For each envelope: its `seq`, its `subject` (the session's display
name) and its payload, which is `payload.bead` when that is present and
`payload` otherwise (the stream nests a bead; the log file is flat;
`session.crashed`'s payload is `session_id`, `template`, `reason`). Never
read the envelope's `message`, which holds the pane. The session's rig is
the template's part before its first `/`, or `the city` when it has none.

Mail, once per envelope: `gc --city <city> mail send mayor --notify --from
weforge-wake --dedup weforge.wake.crashed.<first 12 hex digits of
sha256(session_id + ":" + seq)> -s "wake: a session crashed in <rig>" -m
"<subject> crashed.\nRead gc --city <city> session list; Gas City restarts a
pool's worker and returns its claim."` Record the envelope's `seq` after its
mail succeeds, so a failed send is taken again on the next run; print
`mailed: session-crashed <rig>`. A failed `gc` call exits 1 with its message
on standard error.

`orders/wake-crashed.toml`: `[order]` `scope = "city"`, `no_work_gate =
true`, `trigger = "event"`, `on = "session.crashed"`, `timeout = "2m"`,
`exec = 'weforge-wake crashed'`, with a comment in `orders/watchdog.toml`'s
manner saying it is upstream's to have, written in the core pack's pattern,
and retires at the pin bump that brings upstream's.

Tests in `tests/wake.rs`, against the test double in answers mode, in
`tests/stop.rs`'s style: `a_first_run_seeds_at_the_head_and_mails_nothing`
(no state; the double answers `events --seq` with 177464 and `--watch` with
three old crashes; no `mail send` call, the state holds 177464);
`each_crash_after_the_last_mails_once` (state at 10; two envelopes 11 and 12;
two `mail send` calls with `--notify`, `--from weforge-wake`, subjects
naming the rigs, and the state at 12); `a_payload_reads_nested_and_flat`;
`the_mail_carries_no_id_and_no_pane` (no call's arguments contain the
`session_id` or any text of the envelope's `message`);
`a_failed_send_records_nothing_past_it` (the second send fails: exit 1,
state at 11); `no_state_dir_is_refused_with_2`;
`a_held_lock_makes_a_second_run_busy` (a second run started while the first
holds the lock prints `busy:`, exits 0 and writes nothing); and in `tests/order.rs`'s
style, `the_crash_order_runs_the_wake_on_its_event` (the TOML's fields as
above).

Verify: `cargo test --test wake --test order`, `cargo clippy --all-targets --
-D warnings`, `cargo fmt --check`.

Commit: subject `Add weforge-wake, which mails the Mayor once for each crashed session, and its order`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the program, the bin and the order.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: `wake-closed`: a build's end, merged or failed

**Covers:** 2, 4

**Files:**
- Create: `orders/wake-closed.toml`, `tests/fixtures/wake/` (six reduced replays)
- Modify: `src/wake.rs`, `src/bin/wake.rs`, `tests/wake.rs`, `tests/order.rs`, `src/bin/test_double.rs` (if needed)

**Brief:**

`weforge-wake closed` (the spec's "A build's end" as revised from the spike,
and "One incident, one mail"; the plan's Decisions). It reads `bead.closed`
after its last sequence number exactly as Task 1.1 reads `session.crashed`,
seeding at the head on its first run, and classifies each closed bead from
its payload's `metadata`:

- **Merged:** `gc.outcome=pass`, `gc.kind=workflow`, and none of
  `gc.root_bead_id`, `gc.drain_control_id`, `weforge.publish.caller_root`: a
  build's own root. One mail, `<slug>: a build merged in <rig>`.
- **Failed:** `gc.outcome=fail`, the bead in a workflow (`gc.kind=workflow`
  or `gc.root_bead_id` set), and `gc.attempt` unset. Its build: the bead's
  `gc.root_bead_id` (or itself when it is a root); when that root carries
  `gc.drain_control_id`, the drain control's `gc.root_bead_id`; when it
  carries `weforge.publish.caller_root`, that. Read each hop with `gc --city
  <city> bd --rig <rig> show <id> --json` (unwrap a one-element list), the
  rig from the ID's prefix in `gc --city <city> rig list --json`.
- Anything else is not an incident: `skipped`, `canceled`, a pass of an item
  root or the helper, an attempt of a loop (`gc.attempt` set).

One incident, one mail: `wake-closed.json` records, per build root, the message ID
of the last mail sent for it (`gc mail send --json` returns it). A failure
under a build whose recorded mail still stands in `gc --city <city> mail
inbox mayor --json` (unread) is folded: no mail, `folded: build-failed
<rig>`. Otherwise it mails `<slug>: a build failed in <rig>` and records the
new ID. A merge always mails. The slug is the build root's
`weforge.publish.slug`, else the one label other than `member:*` of the
first task of the convoy its `gc.input_convoy_id` names (`gc --city <city>
bd --rig <rig> dep list <convoy> --type tracks --json`, then that task's
`show`), else the subject begins `wake:`. The body: `A build <merged |
failed> in <rig>.\nRead gc --city <city> bd --rig <rig> list --label
<slug>.` The dedup key: `weforge.wake.closed.<12 hex of sha256(build root ID
+ ":" + case + ":" + seq)>`.

The fixtures, in `tests/fixtures/wake/`, one per run, made from the
captures at `/var/mnt/scratch/archive/loop-in-city/wake-replay/`
(`part3-run1.jsonl`, `part3-run2.jsonl`, `part3-run3.jsonl`,
`part3-run4.jsonl`, `part4.jsonl`, `drill.jsonl`; each line one event of the
live log, flat): keep each event's `seq`, `type` and `ts`, and of its bead
only `id`, `status` and these metadata keys where present: `gc.kind`,
`gc.outcome`, `gc.attempt`, `gc.root_bead_id`, `gc.drain_control_id`,
`gc.input_convoy_id`, `weforge.publish.caller_root`,
`weforge.publish.slug`, `weforge.forge.merge.merged_commit`; replace every
bead ID by a synthetic one that keeps the prefix (`wm-t1`, `wm-t2`, … in the
order of first appearance, the same throughout a file); drop titles,
descriptions and every other key. A test helper serves `gc bd show <id>` from
the latest state of that bead in the fixture up to the event being handled,
and feeds the `bead.closed` events, nested, as the watch's output.

Tests, in `tests/wake.rs`: `the_night_mails_once_for_each_failure` (runs 1, 2
and 3 each give exactly one `build failed` mail, run 1's later failure
folded while its first is unread); `each_clean_build_mails_once_for_its_merge`
(run 4, part 4 and the drill each give exactly one `build merged` and no
other mail); `a_failure_after_the_first_was_read_mails_again` (the inbox
answer without the first message: a second mail);
`an_attempt_skip_or_cancel_is_not_an_incident`;
`an_item_root_and_the_helper_fold_into_their_build`;
`the_slug_comes_from_the_root_or_the_convoys_first_task`;
`the_closed_mail_carries_no_id` (no `mail send` argument holds a fixture
ID); `a_first_run_over_old_failures_mails_nothing`; and
`the_closed_order_runs_the_wake_on_bead_closed` in `tests/order.rs`.
`orders/wake-closed.toml`: as Task 1.1's order with `on = "bead.closed"`
and `exec = 'weforge-wake closed'`, and the same comment.

Verify: `cargo test --test wake --test order`, clippy, fmt.

Commit: subject `Wake the Mayor once for a build that merges and once for one that fails, a failure being any failed step outside a loop`.

- [ ] **Step 1: make the fixtures; write the tests**; expected: fail.
- [ ] **Step 2: write `closed` and its order.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: `wake-sweep`: the waiting hand, the blocked step and the health check

**Covers:** 3, 4

**Files:**
- Create: `orders/wake-sweep.toml`
- Modify: `src/wake.rs`, `src/bin/wake.rs`, `src/channel/carrier.rs`, `tests/wake.rs`, `tests/order.rs`, `src/bin/test_double.rs` (if needed)

**Brief:**

`weforge-wake sweep` (the spec's "The sweep" and "The charge's record"; the
plan's Decisions, "The sweep's rules", "The charge's record" and "The
Healthchecks read"). Each run reads state, mails once per episode, and
records the episodes in `wake-sweep.json`, under Task 1.1's lock.

- **A waiting hand.** For every bead not closed (`open`, `in_progress` or
  `blocked`) with `weforge.charge.hand`, in the city's scope (`gc --city
  <city> bd list --json -n 0 --status <each>`) and each rig's (`gc --city
  <city> bd --rig <rig> list --json -n 0 --status <each>`, the rigs from `gc
  --city <city> rig list --json`), filtered on the
  key: the alias is the key's value, the charge's time `weforge.charge.at`.
  In `gc --city <city> session list --json`, find the open session (`closed`
  false) whose `alias` is that alias. None, and none seen since the charge:
  `<slug>: a hand has not started` once the charge is older than the quiet
  limit; none after one was seen, or a `state` other than `active` or
  `asleep`: `<slug>: a hand is gone`; `active` or `asleep` with
  `last_active` older than the quiet limit: `<slug>: a hand is quiet`. The quiet limit is
  `WEFORGE_WAKE_QUIET`, a duration `<n>m` or `<n>s`, default `15m`. One mail
  per hand per episode; an episode ends when the hand is seen with
  `last_active` within the limit, or when its bead closes; then a later
  episode mails again. How a hand waiting on a long command reads as active
  is the builder's: read Gas City's own fields first (`last_active`, the
  session's state) and record in a comment what they showed; a test pins the
  choice, a hand whose session shows that activity read as not quiet.
- **A blocked step.** For every bead in bd's `blocked` status under a
  workflow (`gc.root_bead_id` set) in each rig's scope (`--status blocked`):
  the lane that parked it mailed with a dedup key naming the episode, which
  the Decisions list (`weforge.parked:<step>:<weforge.park.count>`, publish's
  and the convoy review's). When a message to the Mayor carrying that key
  stands in the city's mail, read or unread, the sweep sends nothing;
  otherwise `<slug>: a step is blocked in <rig>`, once per step and episode
  (an episode ends when the step leaves `blocked`). How a message's dedup key
  is read from the mail store is the builder's, from Gas City's mail beads
  as `gc mail send --dedup` records it. Its slug is found as Task 1.2 finds a
  build's.
- **A health check.** When `WEFORGE_WAKE_CHECKS_KEY` is set: a new function
  of the channel's carrier in `src/channel/carrier.rs`, beside its pings,
  reads the file it names (as `read_ping_file` reads a ping file) and runs
  `curl --silent --show-error --fail --max-time 30 --config -
  https://healthchecks.io/api/v3/checks/` with `header = "X-Api-Key:
  <key>"` on standard input, never as an argument, and returns each check's
  `name` and `status`. A check other than `city-healthy` and
  `mayor-escalation` whose `status` is `down` and was not `down` at the last
  run mails `wake: a check is down`, the body naming the check. A read that
  fails prints its reason without the key and mails nothing; the row is
  absent when the variable is unset. The carrier stays the only code that
  knows Healthchecks.

Bodies as the Decisions give them: the hand's alias and `gc --city <city>
session peek <alias>`, the step's rig and its list command, the check's
name. No store ID, no pane text. Dedup keys `weforge.wake.<case>.<12 hex of
sha256(<alias or step ID or check name> + ":" + episode start)>`.

`orders/wake-sweep.toml`: `scope = "city"`, `no_work_gate = true`, `trigger
= "cooldown"`, `interval = "5m"`, `timeout = "2m"`, `exec = 'weforge-wake
sweep'`, with a comment naming `WEFORGE_WAKE_QUIET` and
`WEFORGE_WAKE_CHECKS_KEY` as the city's settings in `[[orders.overrides]]`,
as `orders/watchdog.toml`'s comment names its two.

Tests: `a_charge_with_no_session_has_not_started`;
`a_hand_quiet_past_the_limit_mails_once_per_episode` (three runs: quiet,
still quiet, active, quiet again: two mails); `a_closed_or_missing_session_is_gone`;
`the_quiet_limit_is_the_orders_setting`; `a_bead_with_no_charge_is_never_reported`;
`a_charge_on_a_bead_in_progress_or_blocked_is_swept`; `an_asleep_hand_past_the_limit_is_quiet`;
`a_hand_showing_activity_is_not_quiet` (the builder's chosen signal);
`a_parked_step_whose_lane_mailed_is_left` (each of the three keys, the mail
read or unread); `a_step_parked_again_without_its_mail_mails_once` (a park
count moved past the last mail's key); `a_blocked_step_no_lane_mailed_mails_once`;
`the_sweep_and_the_closed_order_keep_separate_state`;
`a_check_that_goes_down_mails_once_and_the_channels_two_are_skipped`;
`the_key_never_reaches_an_argument` (the key's text is in no logged call's
arguments, and is the double's standard input to `curl`);
`no_key_no_check_row`; `the_sweep_order_runs_on_a_five_minute_cooldown` in
`tests/order.rs`.

Verify: `cargo test --test wake --test order --test watchdog`, clippy, fmt.

Commit: subject `Sweep for the stops Gas City fires no event for: a charged hand that has not started, is quiet or is gone, a blocked step no lane mailed, and a check that is down`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `sweep`, the carrier's read and the order.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.4: the hand's sentence, and the fragment's wake, charge and audit

**Covers:** 5

**Files:**
- Modify: `agents/hand/prompt.template.md`, `tests/hand.rs`, `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

Text only (the spec's "The charge's record", "What the Mayor does", "The
route audit" and Parts, stage one's part 1, "added to the fragment as it
stands"). Change nothing else of either file.

The hand's prompt, under "Your charge", after its second paragraph, gains
one sentence: a hand writes on the bead its charge names where the work
stands, as a note, at each step it finishes, and a session started in its
place begins from those notes. The hand still seeks no work and claims
nothing on start. `tests/hand.rs`:
`the_prompt_notes_the_work_on_the_bead_its_charge_names` pins "the bead its
charge names" and "begins from those notes"; the other tests pass
unchanged.

The Mayor's fragment gains three passages, in its voice, the wording the
builder's:

- In "Read the stores on every start, prime and briefing", after the bullet
  on failed or parked workflows, a bullet **when work stops**: the wake
  mails once per incident, names the slug, the rig and the case, and never a
  store ID, so read the rest in the rig's scope or with `gc session peek`. A
  build merged: close what the merge completes and sling what is next. A
  build failed: resolve it as a park, the cause removed and the step resumed
  where that is possible, otherwise the build stopped with `gc
  weforge-method stop <build root>` and the same convoy slung again. A
  quiet hand: read it and nudge it once. A hand gone, or one that does not
  answer the nudge: close it with `gc session close <alias>` before another
  is started on the same bead, so that two hands never share a worktree. A
  check down: act where the documents allow, otherwise a proposal. A crashed
  session: read the cause; a pool's worker is restarted by Gas City. Mark
  each wake read once it is handled, as every mail.
- In "Read the stores on every start, prime and briefing", a new bullet
  after the one on a part whose repository is not a rig (the only place the
  fragment speaks of a hand), **the charge's record**: before mailing a hand its
  charge, record it on the bead the work belongs to, `gc --city <city> bd
  [--rig <rig>] update <bead> --set-metadata weforge.charge.hand=<alias>
  --set-metadata weforge.charge.at=<UTC>`; it stands until the bead closes,
  and the wake's sweep reports a charged hand that has not started, is
  quiet or is gone. A hand a person works in gets no charge record.
- A new section **A new route is audited, then proven**: the three acts
  that make a route new (slinging a formula the city has never run; changing
  a role's provider or model; moving a pin that changes a formula, a step's
  prompt, a check or the worker role on the route), each the Mayor's; the act
  opens a task in the city's scope labelled `route-audit` naming the formula
  and the pins, and while it is open nothing is slung through that route but
  its proving run, builds already running continuing; the audit is a hand's,
  which reads every step on the path against what its gate, check or
  successor reads and from where, and against whether the step's prompt and
  Gas City's worker role let a worker on that model write it, fixes what it
  finds before anything is slung, and lists what it read in the task's
  notes; the proof is the smallest ready part of real work slung alone on
  those pins, whose merge with no hand closes the task with the merge in the
  reason; a proof on other models is not a proof.

`tests/fragment.rs`, in its style: `the_fragment_answers_each_wake`
("a build merged", "stop", "nudge", "gc session close", "two hands never
share a worktree", "proposal"); `the_fragment_records_a_charge_before_its_mail`
(`weforge.charge.hand=`, `weforge.charge.at=`, "before"); `the_fragment_audits_a_new_route`
(`route-audit`, the three acts, "proving run", "a proof on other models is
not a proof"). The other tests pass unchanged.

Verify: `cargo test --test fragment --test hand`, clippy, fmt.

Commit: subject `Have the hand note its work on its bead, and give the Mayor the wake's answers, the charge's record and the route audit`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the prompt and the fragment.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.5: ADR 0024, the README, the roadmap and delivery

**Covers:** 6

**Files:**
- Create: `docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md`
- Modify: `README.md`, `docs/roadmap.md`, `docs/delivery.md`

**Brief:**

The records and documents of the wake (the spec's "The wake", "The route
audit", "Upstream's to have" and "What retires").

ADR 0024, *Work that stops wakes the Mayor, by Gas City's events where it
fires them and a sweep where it does not*, in the series' form (Nygard; Date
2026-11-11; Status Proposed), naming no model or version. Context: the night
of 9 to 10 November, three failures that were not parks reaching the Mayor
30, 20 and 26 minutes late at its own check-in, one of them a step that
failed with its item root left open; a hand that dies reaching no one; a
health check reaching a phone and not the Mayor; a merge reaching no one;
the arc's two principles. Decision: one program, `weforge-wake`, and three
city-scoped orders; events where Gas City fires them (`bead.closed`,
`session.crashed`) and a five-minute sweep where it does not (a charged hand,
a blocked step no lane mailed, a check down, read with a read-only key
through the channel's carrier); a failure is a failed close in a workflow
that is not one attempt of a loop; one incident, one mail, folded under its
build until read; the mail names the slug, the rig and the case and nothing
the public scope must not carry; the charge is the Mayor's record on the
bead; the route audit's rule. Consequences: the Mayor's check-in and its
watchers retire, the watchdog unchanged behind the wake; Gas City's stall
timeouts stay unset; a killed hand reaches the Mayor through the sweep;
`wake-closed` and `wake-crashed` are upstream's to have and retire at the
pin bump that brings upstream's own; clean close inherits the audit's rule
for its pin move.

`README.md`: the programs are nine, `weforge-wake` among them; a paragraph
after the parking paragraph on the wake: its three orders, what each mails,
the charge's record, and that the two event orders are upstream's to have.
`docs/roadmap.md`: the current capabilities gain the wake and the route
audit. `docs/delivery.md`: the nine programs in the opening and in
Verification's `command -v` line; under Verification, that the first run of
each event order prints `seeded:` and mails nothing, and that
`gc --city <city> order list` lists `wake-closed`, `wake-crashed` and
`wake-sweep` once each; and in the pin paragraph, that a pin bump that brings
upstream's own wake orders retires the pack's.

Verify: `cargo test --test links --test pack --test skills`; `grep -c
weforge-wake README.md docs/delivery.md` counts at least one in each; then
`nix flake check`, detached with its log under `/var/mnt/scratch/loop-in-city/`,
ending in success.

Commit: subject `Record that work that stops wakes the Mayor, and describe weforge-wake and its orders`.

- [ ] **Step 1: write ADR 0024.**
- [ ] **Step 2: edit the README, the roadmap and delivery.**
- [ ] **Step 3: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: pentaxis93-nix-config, the wake's input

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
public, default branch `main`, not a rig: its part is in the city's scope,
beneath the change's epic, and is worked by a hand (`gc weforge-method hand
city loop-in-city-wake --repo /var/home/pentaxis93/src/pentaxis93-nix-config
--no-attach`), branch `loop-in-city-wake`, after part 1 merges. The part is
done when its `weforge-method` input names part 1's merged commit on `main`.

**Requirements**

1. Babbie's interior takes the WeForge pack's program `weforge-wake`.

#### Task 2.1: the input

**Covers:** 1

- [ ] **Step 1: the input.** In the hand's worktree, edit `flake.nix`'s
      `weforge-method` `rev` to part 1's merged commit and run `nix flake
      lock --update-input weforge-method` (through weforge-infra's `bin/nix`
      with `WEFORGE_INFRA_EXTRA_CHECKOUT="$PWD"`, as the repository's
      `AGENTS.md` says); in `modules/weforge-method.nix`, the comment's list
      of programs gains `weforge-wake` (nine). `git diff` shows the `rev`,
      `flake.lock` and the comment only.
- [ ] **Step 2: the checks.** `free -m` (stop below 1 GiB); `tests/run
      --quick`, then `tests/run`, one at a time, detached, logs under
      `/var/mnt/scratch/loop-in-city/part-2/`; every check passes, `babbie`
      among them.
- [ ] **Step 3: commit and merge.** Commit `Take the WeForge pack with the
      wake`; `git branch -vv` shows the branch tracking nothing; `git push
      -o no-sync rad loop-in-city-wake:refs/heads/loop-in-city-wake`; the
      hand notes the head on its bead and mails the Mayor; the Mayor opens
      and merges the patch as Babbie with `weforge-method.radicle`'s forms,
      runs `rad sync`, and closes the task and the part with the merge
      commit in the reason.

### Part 3: weforge-infra, the read-only Healthchecks key, the pin and the deploy

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, private,
default branch `main`, rig `weforge-infra` (prefix `wi`); worked by a hand
(`gc weforge-method hand weforge-infra loop-in-city-wake --no-attach`),
branch `loop-in-city-wake`, after part 2 merges. Subjects in the repository's
form (`<area>: <summary>`). The part is done when Babbie runs part 2's
merged interior with the read-only key at
`/run/secrets/healthchecks_read_key`, owned by `pentaxis93`, mode `0400`,
deployed from a workstation. Its part and tasks are in weforge-infra's
scope; the city's scope says of them the slug, the rig and the state.

**Requirements**

1. Babbie's secret `healthchecks_read_key` is sourced from Bitwarden's
   `HEALTHCHECKS_READ_API_KEY`, and declared, readable by the operator's user
   alone, once the key is held.
2. Babbie's `pentaxis93-nix-config` input names part 2's merged commit.
3. The key is held, the merged commit deployed from a workstation, and the
   sweep can read the checks.

#### Task 3.1: the proposal for the key (the Mayor, at once)

**Covers:** 3

- [ ] Sent by the Mayor when it approves this plan, before part 1's sling, so
      that the operator's act runs beside stages one's builds: one
      `escalate` proposal, door 3 with `waits` ("an act only a hand outside
      the city can do": a credential no machine holds), deadline 72 hours:
      "loop-in-city, part 3: the wake's sweep reads the city's health
      checks with a read-only Healthchecks key. I intend to provision it
      on Babbie as a declared secret once it is in Bitwarden. Please create a
      read-only API key in the Healthchecks project's settings and store it
      in Bitwarden's `weforge-infra` project as `HEALTHCHECKS_READ_API_KEY`.
      Options: (1, mine) that; (2) say no, and the sweep runs without its
      check row. It waits on an act in Healthchecks' settings, which the city
      cannot make." The proposal is the record; it stays open until the
      operator acts, and nothing else waits on it (Task 3.3).

#### Task 3.2: the source and the pin

**Covers:** 1, 2

- [ ] **Step 1: the source.** In `ops/src/cmd/vm_create.rs`'s `source`,
      `"healthchecks_read_key" if machine == "babbie" =>
      Some(Source::Env("HEALTHCHECKS_READ_API_KEY"))`, with a unit test
      beside the existing ones for the mapping; in `docs/prerequisites.md`,
      the Bitwarden variable (a read-only API key, read by the wake's sweep
      on Babbie). A source with no declaration changes no machine, so this
      merges whether or not the key is held.
- [ ] **Step 2: the pin.** `flake.nix`'s `pentaxis93-nix-config` `rev` to
      part 2's merged commit; `bin/nix flake lock --update-input
      pentaxis93-nix-config`.
- [ ] **Step 3: commit.** `babbie: name the wake's read-only Healthchecks
      key's source` and `babbie: take the WeForge pack with the wake`, two
      commits.

#### Task 3.3: the declaration, with the key held

**Covers:** 1, 3

- [ ] Only once the operator has stored the key (the proposal's bead says so),
      since a declared secret with no value in the sops file cannot be
      deployed. On the same branch: in `os/guest/babbie/default.nix`, beside
      the ping files, `sops.secrets.healthchecks_read_key = { owner =
      "pentaxis93"; mode = "0400"; };` with a comment naming the WeForge
      pack's wake as its reader; in `os/checks.nix`, beside the ping files'
      assertions, its owner and mode; in `docs/operations.md`'s Babbie
      section, a sentence beside the ping files on
      `/run/secrets/healthchecks_read_key`, which the city's `wake-sweep`
      order reads through `WEFORGE_WAKE_CHECKS_KEY`; commit `babbie: declare
      the wake's read-only Healthchecks key`; then `bin/ops secrets reconcile
      babbie`, which fills the secret into `os/guest/babbie/secrets.yaml`,
      encrypted, and commits, its output captured to a private file and read
      for `done:` or `unchanged:` alone, never pasted. Close the proposal with
      `weforge.escalation.closed_by=mayor` and the reason "the key is held".
- [ ] If the operator has not acted when Task 3.2 is ready, the part merges
      and deploys without the declaration (the sweep's row is absent in a
      city that sets no key), and this task follows on part 6's branch
      (Task 6.2), left open meanwhile; if the operator has still not acted
      then, it waits on the proposal alone and blocks nothing.
- [ ] **The checks.** `free -m`; `tests/run --check ops`, then `tests/run
      --quick`, then the full `tests/run`, one at a time, detached, logs under
      `/var/mnt/scratch/loop-in-city/part-3/`; every check passes,
      `guest-babbie` and `fixture-policy` among them.
- [ ] Push with the full refspec (`git push -o no-sync rad
      loop-in-city-wake:refs/heads/loop-in-city-wake`, `git branch -vv`
      first); the hand mails the Mayor; the Mayor opens and merges the patch
      as Babbie and runs `rad sync`.

#### Task 3.4: the deploy from a workstation

**Covers:** 3

- [ ] **The proposal,** door 3 ("a deploy that restarts Babbie runs from a
      workstation"), deadline 24 hours, naming the merged commit and what it
      restarts, the option of deploying at the deadline (the Mayor's) and
      the operator's of naming another window; at the deadline, or earlier
      on the operator's +1, the Mayor deploys. It waits for no word.
- [ ] **The deploy from Oreb,** run by the Mayor over `ssh oreb` (or `ssh
      mani`), detached there so that Babbie's restart cannot end it, in the
      form of the previous change's Part 2 Step 5: push the merged commit to
      Oreb's `reviewed` branch; on Oreb in `~/src/weforge-infra`, stop
      `weforge-mirror.timer`, wait for `weforge-mirror.service` inactive,
      `git merge --ff-only reviewed`, `git status --porcelain` empty, then
      `systemd-run --user --unit weforge-deploy-loop-in-city-wake --collect
      -p WorkingDirectory=$HOME/src/weforge-infra -E
      WEFORGE_INFRA_OPERATOR_KEY=$HOME/.ssh/id_ed25519
      $HOME/src/weforge-infra/bin/deploy --skip-checks .#metal-1`, and read
      `journalctl --user -u weforge-deploy-loop-in-city-wake` until
      `Deployment confirmed.` with no rollback line; start
      `weforge-mirror.timer` again.
- [ ] **The check.** After Babbie is back: `command -v weforge-wake` prints a
      path; `systemctl --user is-active gascity.service` prints `active`;
      when the key is held, `test -r /run/secrets/healthchecks_read_key`
      succeeds as `pentaxis93` and `stat -c '%U %a'` prints `pentaxis93
      400`. Close the deploy task with the commit and the time, the part
      with the merge, and the proposal with
      `weforge.escalation.closed_by=mayor` and the reason "deployed".

### Part 4: weforge, the city: the pin, the sweep's settings, the drill and the check-in

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, public, default
branch `main`, the city's own repository. The Mayor's, under the arc's pin
convention, in a worktree under `/var/mnt/worktrees/cities/weforge/` with
`--no-track`, the checkout at `~/cities/weforge` staying on `main`; its part
is in the city's scope beneath the change's epic. After part 3's deploy, so
that `weforge-wake` is on Babbie before its orders are. The part is done
when stage one's drill has passed and the check-in has retired.

**Requirements**

1. The city's packs are pinned at part 1's merged commit and the wake's
   orders run once each.
2. The sweep's quiet limit, and its key once held, are the city's settings.
3. Stage one's drill passes: four faults, each waking the Mayor, each timed,
   with no check-in, timer or watcher in its session.
4. The Mayor's check-in and its watchers retire.

#### Task 4.1: the pin and the sweep's settings

**Covers:** 1, 2

- [ ] **Step 1: the move,** delivery's step 3: every `version =
      "sha:<commit>"` of `weforge-method` and `weforge-superpowers` in
      `pack.toml` and `city.toml` (city, every rig, `[defaults.rig.imports]`)
      to part 1's merged commit, branch `loop-in-city-pin-1`; in
      `city.toml`, after the watchdog's override, `[[orders.overrides]]`
      `name = "wake-sweep"` with `[orders.overrides.env]` `WEFORGE_WAKE_QUIET
      = "15m"` and, when Task 3.3 is done, `WEFORGE_WAKE_CHECKS_KEY =
      "/run/secrets/healthchecks_read_key"`, with a comment naming the wake
      and the key's owner. `gc import install`.
- [ ] **Step 2: the checks,** each passing before the next: `gc config show
      >/dev/null`; `gc lint .` printing `ok`; `gc doctor --check
      weforge-method:formulas-win` and `--check
      weforge-superpowers:formulas-win` for the four rigs; `gc doctor` with
      no check failing that passed before the move (recorded before and
      after under `/var/mnt/scratch/archive/loop-in-city/`); `gc order list`
      lists `wake-closed`, `wake-crashed` and `wake-sweep` once each. If any
      fails, restore the files and `gc import install`, and brief what
      failed.
- [ ] **Step 3: commit and reload.** Commit `Move the WeForge packs' pin to
      <short commit>, the Mayor's wake, and set the sweep`; push with the
      full refspec; merge as Babbie; pull the checkout; `gc reload`.
- [ ] **Step 4: the first runs.** Within ten minutes, `gc order history
      wake-closed` and `wake-crashed` show a run; no wake mail reached the
      Mayor for anything that closed before the reload; `wake-sweep` has run
      and mailed nothing it should not (the plan's hand, charged by this
      plan's own bead, is open and active). Record the runs' times on the
      part.

#### Task 4.2: before the drill

**Covers:** 3

- [ ] No other build runs in weforge-method (`gc --city <city> bd --rig
      weforge-method list --json` shows no open `gc.kind=workflow` bead), and
      this plan's inputs are on weforge-method's `main`.
- [ ] **The Mayor shows itself unwatched,** recorded as a comment on the
      change's epic before the first fault: its session holds no scheduled
      task (its scheduled-task list, Claude Code's `CronList`, is empty),
      runs no background command or watcher of its own (its background
      task list is empty, and `ps -o pid,lstart,args -u pentaxis93` shows no
      `gc events --watch`, `sleep` loop or watcher it started), and it
      keeps no check-in while the drill runs, acting only on the mail and
      the turns that reach it; the rule leaves its memory at Task 4.4, once
      the drill has passed.
- [ ] Make the four drill beads, each recorded in the city's scope as a
      child of the change's epic, labelled `loop-in-city`, P1: "Wake drill:
      a failed close made by a workflow's own step", "Wake drill: a charged
      hand that never starts", "Wake drill: a charged hand whose process is
      killed", "Wake drill: a charged hand whose pane is removed"; and the
      drill's part in weforge-method's scope (Decisions), its one task, and
      its convoy, `gc --city <city> convoy --rig weforge-method create --json
      loop-in-city <task>`. This planning session makes the part and its task
      (The beads, before the merge); the task's brief is: "The wake's drill,
      loop-in-city, stage one. Make no change to the repository and commit
      nothing. This task's worktree has been prepared so that its first step
      fails by the pack's own rule, and that failure is the drill's subject:
      the Mayor is to be woken by it. If a step does run, record what it
      found and close it as its prompt says; never repair the worktree, and
      never park."

#### Task 4.3: the drill

**Covers:** 3

Each fault is made by the Mayor from its own session, one at a time, each
after the last one's mail has been handled. For each, the Mayor records on
its drill bead, as a note: the fault's time (`date -u
+%Y-%m-%dT%H:%M:%SZ` immediately before the act, or the bead's `closed_at`
for the failed close), the wake's mail (subject and its `created_at` from
`gc mail read <id> --json`), and the time of the Mayor's turn that took it
(the first tool call of that turn), and the two intervals, fault to mail and
mail to turn. The bounds the spec's "within minutes" means here: a failed
close's mail within two order ticks of the close (one minute); a charged
hand's within the quiet limit plus one sweep (20 minutes) of the charge or
the fault, since the sweep waits the quiet limit by design; a mail later
than its bound is recorded as a finding of its latency, and one that has not
come within 30 minutes ends that fault's wait and the drill's condition is
not met.

- [ ] **The failed close.** On weforge-method's `main` checkout, make the
      drill task's worktree path a worktree at a commit with no parent:
      `E=$(git -C /var/home/pentaxis93/src/weforge-method hash-object -t
      tree /dev/null)`, `C=$(git -C /var/home/pentaxis93/src/weforge-method
      commit-tree $E -m "The wake's drill: a head its base does not reach")`,
      `git -C /var/home/pentaxis93/src/weforge-method worktree add --detach
      /var/home/pentaxis93/src/weforge-method/worktrees/<task id> $C`. Sling
      the drill's convoy as the fragment says, `--on
      superpowers-build-from-convoy` with
      `artifact_root=docs/superpowers/builds/loop-in-city-wake-drill/` and
      the three paths under it, `interaction_mode=autonomous`, `push=true`,
      `open_pr=true`. Expected: the task's `prepare-worktree` finds the
      worktree's head not descending from its base and closes `fail`; within
      a tick, `wake-closed` mails `loop-in-city: a build failed in
      weforge-method`. Then: mark it read; `gc weforge-method stop <build
      root>`; `git -C /var/home/pentaxis93/src/weforge-method worktree remove
      --force <path>` and delete the commit's ref if any; close the drill
      task and its part with the reason "the wake's drill: failed by its own
      step and stopped". A later failure close under the same build while
      the first mail is unread is folded; after it is read, any further mail
      is recorded.
- [ ] **The hand that never starts.** On its drill bead, record a charge for
      `weforge-method.loop-in-city-drill-absent`, an alias no session has,
      and start nothing. Expected: after the quiet limit (15 minutes from
      the charge), the next sweep mails `loop-in-city: a hand has not
      started`. Then close the drill bead.
- [ ] **The hand whose process is killed.** `gc weforge-method hand city
      loop-in-city-drill-killed --repo /var/home/pentaxis93/cities/weforge
      --no-attach`; record the charge on its drill bead; mail the charge: "A
      drill of the wake. Note on the bead your charge names that you are
      waiting, then wait; do nothing else." When the note is on the bead,
      kill the hand's agent: the session's `session_key` and `session_name`
      from `gc session list --json`; the agent is the process whose
      arguments carry that `session_key` (`ps -eo pid,ppid,args`), and it is
      the pane's process or its descendant (`tmux list-panes -t
      <session_name> -F '#{pane_pid}'`); record both pids and the agent's
      arguments, then `kill -9 <agent pid>`. Expected: `wake-crashed` mails if Gas
      City counts it a crash, otherwise the sweep mails `a hand is gone`
      before the reconciler restarts it or `a hand is quiet` after; the note
      records which order and case woke the Mayor. Then `gc session close
      <alias>` and close the drill bead.
- [ ] **The hand whose pane is removed.** As the last, with the slug
      `loop-in-city-drill-pane`; when its note is on the bead, `tmux
      kill-session -t <session_name>`. Expected: the sweep mails `a hand is
      gone`, or `a hand is quiet` after the reconciler's restart. Then `gc
      session close <alias>` and close the drill bead.
- [ ] **The record.** The four faults' times and cases, as a comment on the
      change's epic, and archived with the drill's mails' subjects under
      `/var/mnt/scratch/archive/loop-in-city/drill-1/`.

#### Task 4.4: the check-in retires

**Covers:** 4

- [ ] The Mayor removes from its persistent memory the check-in and its
      cadence, and the rule "audit before a new route", which the fragment
      now holds (the spec's table of the Mayor's memory), and starts no
      watcher beside a build from now on. Close this part's task and the
      part with the drill's comment named in the reason. A build's clean end
      is proven by part 5's merge (Task 5.6 below).

**Stage two, the Mayor and the loop.**

### Part 5: weforge-method, derive, publish's evidence, the fragment and the record

Repository weforge-method, rig `weforge-method`. Built by the dispatched
path, one convoy over Tasks 5.1 to 5.5 in that order, as part 1 is built.
`artifact_root=docs/superpowers/builds/loop-in-city-mayor/`. Slung after
Task 4.4, on the pin `<part 1's merged commit>`, which changes nothing on the
route (part 1 changes the Mayor's fragment, the hand's prompt, orders and a
program; no formula, step prompt, check or worker role), so no audit; under
the wake, with no watcher of the Mayor's. The part is done when `derive`,
publish's evidence step and its check, the fragment re-poured, the radicle
skill's two sentences, ADR 0025 and the documents are on `main`.

**Requirements**

1. `weforge-derive` reads a part of an approved plan and the spec in the
   plan's form and writes the skill's three files into the build's working
   directory outside the checkout, re-arranging their text.
2. `gc weforge-method derive` finds or makes the part's epic, runs
   upstream's script unmodified, puts the tasks beneath the part, rewrites a
   changed brief, names a removed task, refuses what it cannot read, and
   prints the part, the convoy and the sling's variables.
3. Publish writes the final report as the change's evidence, by slug, into
   the proposal as one commit, behind a check that fails while a store ID
   remains.
4. The Mayor's fragment holds only what upstream has no notion of, with the
   wake's responses, the audit, the handoff, the phase beads' closes, record
   first and the posture; the radicle skill carries its two sentences.
5. ADR 0025 records the decision and amends ADR 0022; the README, the roadmap
   and the delivery procedure describe eleven programs and `derive`.

#### Task 5.1: `weforge-derive` reads a plan's part and writes the three files

**Covers:** 1

**Files:**
- Create: `src/derive.rs`, `tests/derive.rs`, `tests/fixtures/derive/` (a spec and two plans: one in form, one not)
- Modify: `src/lib.rs`

**Brief:**

The library half of `weforge-derive` (the spec's "From the approved plan to
a build", "The plan's form" and "The command" items 2 and 4; the plan's
Decisions, "The plan's form `derive` reads" and "The three files"). Pure
functions over text, no process started: `pub fn read_part(plan: &str, n:
u32) -> Result<Part, FormError>`, `pub fn read_spec(spec: &str) ->
Result<Spec, FormError>` (its `## Intent` and `## Non-goals` sections
verbatim), and `pub fn render(part: &Part, spec: &Spec, context: &Context)
-> Files` with `requirements_md`, `implementation_plan_md` and `tasks_md`,
where `Context` carries the slug, the rig, the rig's root, the working
directory, the spec's and the plan's paths, the change epic's priority and
the time. The slug is read from the plan's header line `Slug: `<slug>``
(the backticked word after `Slug:`); the spec's path from its `**Spec:**`
line.

Reading is the Decisions' form exactly: `### Part <n>: <repository>,
<title>`; the prose before the `**Requirements**` line; the numbered list
after it; each `#### Task <n>.<m>: <title>` with its whole text as its brief,
`- [ ]` lines dropped, its `**Covers:**` numbers, and its `Verify:`
paragraph (the paragraph that begins `Verify:`). A `FormError` names what
is missing and where (`no part 8`, `part 8 has no **Requirements** list`,
`task 8.2 names no **Covers:**`, `task 8.2 covers 3, which the part does not
list`, `task numbers are not 8.1, 8.2, … in order`), and nothing is guessed.
Rendering is the Decisions' layout exactly; the text of every section is the
plan's or the spec's, verbatim, or the Decisions' fixed sentences; the
payload is one JSON object written with `serde_json` inside the fenced
`yaml` block, so that every value is a quoted scalar and a description with
any character survives, and `tasks_md`'s front matter has `status:
approved`.

Tests in `tests/derive.rs`: `this_plans_part_8_reads_and_renders` (read this
repository's own `docs/superpowers/plans/2026-11-11-loop-in-city.md`, part
8: two tasks, 8.1 and 8.2, each brief equal to its section less its
checklist, the requirements as the part lists them; the rendered
`tasks_md`'s payload, parsed back with `serde_json`, has `target_rig`
`weforge-commons`, `labels` `["loop-in-city"]`, one convoy with its
`description`, bead keys the strings `"8.1"` and `"8.2"`, `"8.2"` depending
on `"8.1"`); `a_brief_is_carried_verbatim`
(a fixture brief with backticks, colons, `#` and a code block round-trips
through the payload byte for byte); `the_requirements_file_is_the_specs_and_the_parts_text`
(Problem Statement equals the fixture spec's Intent; User Stories the
part's list); `every_path_is_absolute`; one test per `FormError` above,
each on a fixture plan that breaks that rule; `nothing_is_composed`
(every line of the three files is a line of the plan, the spec, the front
matter or the Decisions' fixed sentences).

Verify: `cargo test --test derive`, clippy, fmt.

Commit: subject `Add derive's reading of a plan's part and its rendering of upstream's three files`.

- [ ] **Step 1: write the fixtures and tests**; expected: fail to build.
- [ ] **Step 2: write `src/derive.rs`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 5.2: `gc weforge-method derive` makes the part, runs upstream's script and prints the sling

**Covers:** 2

**Files:**
- Create: `src/bin/derive.rs`, `commands/derive/run.sh`, `commands/derive/help.md`
- Modify: `src/derive.rs`, `Cargo.toml`, `tests/derive.rs`, `src/bin/test_double.rs` (where its answers mode needs a new form)

**Brief:**

The program half (the spec's "The command" items 1 to 4, its rerun
paragraph and its refusal of a part that is not a rig's; the plan's
Decisions, "`weforge-derive`'s interface" and "The working directory").
`commands/derive/run.sh` is `exec weforge-derive "$@"`, as
`commands/stop/run.sh` is. `src/bin/derive.rs` parses with clap: a
positional `<plan>`, `--part <n>`, `--city <path>` (else `GC_CITY`, refused
without either), `--dry-run`. In order:

1. Read the plan and the spec (Task 5.1). The repository is the part's
   heading's; its rig is the rig of `gc --city <city> rig list --json` whose
   name equals it; none is a refusal (exit 2) naming the finding that
   upstream's script makes beads in a rig's scope alone.
2. The change's epic: `gc --city <city> bd list --label <slug> -t epic
   --no-parent --json` in the city's scope, exactly one, else a refusal; its
   priority is the part's and the tasks'.
3. The part: among `gc --city <city> bd --rig <rig> list --label <slug>
   --label member:<repository> -t epic --all --json`, the one whose
   `weforge.plan.part` is `<n>`, so that a change's several parts in one rig
   are told apart; exactly one is reused, none is made with `create
   "<repository>: <title> (<slug>)" -t epic -l <slug> -l member:<repository>
   -p <priority> -d "<the part's prose>" --metadata '{"weforge.plan.part":
   "<n>"}' --silent`, several is a refusal. A part made before this command,
   with no `weforge.plan.part`, is not taken. With `--dry-run` nothing is
   made in the store: the line is `part: <id>`, or `part: would be made`.
4. The working directory, `<realpath of <rig path>/worktrees>/weforge-build.<slug>.<n>/`
   (the rig's path from `gc --city <city> rig list --json`; a rig with no
   `worktrees` directory is a refusal); made if absent. When `tasks.md` exists
   there, its front matter's `status` and `created_beads_at` and its
   `## Created Beads` section are carried into the file rendered anew. Write
   the three files (Task 5.1's `render`).
5. Find upstream's script: the first entry of `gc --city <city> formula show
   build-from-convoy --json`'s `search_paths` whose
   `../assets/scripts/create_beads_from_tasks.py` exists; none is a refusal.
   Run `python3 <script> <dir>/tasks.md --city <city> --dry-run`, then,
   unless `--dry-run`, the same without it; both calls carry `--force` when
   the carried status is `created`, since the script refuses that status
   before it reads `--dry-run`. A nonzero exit is exit 1 with the script's
   standard error. With `--dry-run`, steps 6 and 7 print what they would do
   and write nothing in the store.
6. Read the `## Created Beads` table the script wrote: for each task key, its
   bead; a key made by this run (absent before) is printed `made:`; each
   task bead without a parent is put beneath the part, `gc --city <city> bd
   --rig <rig> update <id> --parent <part>`. For a key that existed before,
   compare the bead's description with the brief: when they differ and the
   bead is `open` with no assignee, `update <id> --description <brief>`,
   printed `rewrote:`; otherwise `left: … claimed`. A key in the table the
   plan no longer has is printed `removed:` and left.
7. Print the part, the convoy (the table's convoy row) and the sling's
   lines (Decisions). Nothing is written outside the working directory.

`commands/derive/help.md`, in `commands/stop/help.md`'s form: what it does,
its order, its output and exit status, that it refuses a part that is not a
rig's and why, and that the Mayor slings with the printed variables through
the skill's sling.

Tests in `tests/derive.rs`, against the test double: a fake `python3`
recorded and answered by the double (it writes a `## Created Beads` table
into the given `tasks.md` as upstream's script does): `it_makes_the_part_runs_the_script_twice_and_reparents`
(the logged calls: the epic list, the part's create, `python3 … --dry-run`,
`python3 …`, then one `update <id> --parent <part>` per task, in order);
`a_rerun_reuses_the_part_and_makes_only_the_new` (both script calls carry
`--force` once the file says `created`); `two_parts_of_one_rig_are_told_apart_by_their_number`;
`a_dry_run_writes_nothing_in_the_store`; `a_changed_brief_is_rewritten_while_unclaimed`;
`a_claimed_task_is_left`; `a_removed_task_is_named_and_left`;
`a_repository_that_is_not_a_rig_is_refused_with_2`; `no_change_epic_is_refused_with_2`;
`the_checkout_gains_no_file` (the plan's repository, a temporary git
repository, has a clean `git status --porcelain` after a run);
`it_prints_the_part_the_convoy_and_the_sling` (the lines in order, every
path absolute); `a_failing_script_exits_1`.

Verify: `cargo test --test derive`, clippy, fmt.

Commit: subject `Add gc weforge-method derive, which makes a part's beads and build inputs from the approved plan through upstream's script`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the program, the bin and the command.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 5.3: publish writes the evidence, checked for store IDs

**Covers:** 3

**Files:**
- Create: `assets/workflows/publish/write-evidence.md`, `assets/scripts/checks/evidence.sh`, `src/evidence.rs`, `src/bin/evidence_check.rs`, `tests/evidence.rs`
- Modify: `formulas/publish.toml`, `assets/workflows/publish/propose.md`, `src/lib.rs`, `Cargo.toml`, `tests/publish.rs`

**Brief:**

The final report is the one thing a build adds to the repository (the spec's
"The final report"; the plan's Decisions, "Publish's evidence").

`formulas/publish.toml` gains the step `write-evidence` between `preflight`
and `push` (`needs = ["preflight"]`; `push` then needs `write-evidence`),
`gc.run_target = "gc.publisher"`, `description_file =
"../assets/workflows/publish/write-evidence.md"`, gated by `[steps.check]`
`max_attempts = 3` with `[steps.check.check]` `mode = "exec"`, `path =
"../assets/scripts/checks/evidence.sh"`, `timeout = "2m"`.

`write-evidence.md`: read the final report the helper was launched with and
`weforge.publish.slug` from the helper root; write the change's evidence at
`<artifact_root>/evidence.md` (the helper root's `weforge.publish.artifact_root`)
as the final report's text with its front matter and its trace removed, the
change named by its slug, every store ID left out (the build root, convoy,
part, tasks, beads and sessions are named by what they are, never by ID),
and record `weforge.publish.evidence_path=<that absolute path>` on the
helper root. On a repair attempt (`gc.attempt` above 1), read the check's
errors from `gc.attempt_log` on the loop's control bead and remove each named
ID in place, as the gascity pack's artifact gates are repaired. Never write
into the delivery worktree or the checkout here.

`assets/scripts/checks/evidence.sh`: POSIX `sh`, as `merged.sh` is: `exec
weforge-evidence-check --bead "$GC_BEAD_ID"`. With `--bead <step>` the
program reads the step with `gc bd show <step> --json`, its
`gc.root_bead_id`, that root's `weforge.publish.evidence_path`, and checks
that file; a missing key fails naming it.

`weforge-evidence-check <file> | --bead <step> [--city <path>]`
(`src/evidence.rs`, `src/bin/evidence_check.rs`): the prefixes are every `prefix` of `gc --city
<city> rig list --json`, the city's included; a store ID is a word
`<prefix>-<lowercase base36>` optionally followed by `.<n>` groups, bounded
by non-word characters; it prints `<line>: <id>` for each and exits 1, or
exits 0 for none, 2 for an unreadable file or bad arguments.

`propose.md` (step `push`): after the items' commits (as today), commit the
file at `weforge.publish.evidence_path` as the proposal's last commit at
`docs/evidence/<YYYY-MM>-<slug>.md` (the month of the build's sling, UTC),
or the least `<YYYY-MM>-<slug>-<k>.md`, `k ≥ 2`, not on the delivery base,
subject `Record <slug>'s evidence`; a missing evidence path is the park
handler's, as any missing input. The commit is assembled again on a moved
target as the other commits are.

Tests: `tests/evidence.rs`: `an_id_of_any_scope_fails_naming_its_line`;
`a_slug_and_a_commit_pass`; `a_word_that_only_looks_like_a_prefix_passes`
(`wm-` alone, `wmx-1`, `swm-a1` with `wm` a prefix); `ids_with_children_are_found`
(`wm-gg7s.3`); `the_city_prefix_counts`. `tests/publish.rs`, in its style:
`the_evidence_step_sits_between_preflight_and_push_behind_its_check`
(the formula's order, needs, check and attempts); `the_evidence_prompt_names_its_record_and_repair`
(`weforge.publish.evidence_path`, `gc.attempt_log`, "slug", "store ID");
`push_commits_the_evidence_last_by_slug` (`docs/evidence/`, `<YYYY-MM>-<slug>`,
`Record <slug>'s evidence`); the existing tests keep their meaning.

Verify: `cargo test --test evidence --test publish --test merged`, clippy, fmt.

Commit: subject `Have publish commit the build's final report as the change's evidence by slug, behind a check that fails while a store ID remains`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the step, the check, the program and the propose change.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 5.4: the fragment re-poured, and the radicle skill's two sentences

**Covers:** 4

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`, `skills/radicle/SKILL.md`, `tests/skills.rs` (if it pins the skill's text)

**Brief:**

The fragment is re-poured whole, not patched, to hold what upstream has no
notion of (the spec's "The Mayor's three layers": "The fragment loses", "It
keeps", "It gains", the paragraph on the loop's shape, and "The Mayor's
memory"; its "The handoff" and "Record first"). The wording is the
builder's; the duties are these.

It loses: every command form that makes a bead or a convoy (the `create`,
`dep add`, `convoy create` and `convoy add` blocks), the seven-variable
sling block, the rule to pass `--city` and the commands that read the stores
(`gc --city <city> ready --json`, `bd --rig <rig> list --label`), the
artifact contracts and `docs/superpowers/builds/<slug>/` as the artifact root,
and the paragraph that describes gc's own recovery of claims.

It keeps, in substance: the slug across scopes and the parts per repository
(no edge across scopes; order between parts is the Mayor's); the forge's two
flags, `push` and `open_pr`, both required, and every forge operation
through `weforge-forge`; one chain of blocking edges per part; the park and
resume rules whole (the resume command, the publish helper's
`weforge.publish.resumed_at`, `gc weforge-method stop`, "never an escalation
in itself"); the hand and how it is charged, with Task 1.4's charge record;
a session not started within the reconciler's lease is closed and created
again; the `escalate` tool, the three doors and lazy consensus whole; the
briefing's shape; mail that is rare and visible, and `gc mail mark-read`;
the ping files; filing observations in their scope; Task 1.4's wake
responses and route audit.

It gains:

- **From the approved plan to a build:** for each part of an approved plan,
  run `gc weforge-method derive <plan> --part <n>`, then sling the part's
  convoy as the `gc.mayor` skill slings, through the city's continuation,
  with the variables `derive` printed; a part worked by a hand gets its beads
  the same way and no sling; a part of a repository that is not a rig is
  made as CONTRIBUTING's planning moment says, by the hand charged with it;
  plans approved before this change run with their committed inputs.
- **Who closes each phase bead:** the brainstorm's on the approved spec, by
  its session, which rewrites the epic's brief from the spec; the plan's on
  the approved plan merged with every part's beads made from it, by the
  Mayor when the plan's review passes; the build's when every part that
  carries the slug is closed in every scope, by the Mayor; the deploy's when
  the parts' deploy tasks are closed, by the Mayor. The Mayor makes a
  change's epic and phase beads when it opens a change, and nothing of a
  change is slung while its plan bead is open. For the loop's shape the
  fragment points to weforge-commons' CONTRIBUTING and does not restate it;
  until the record and CONTRIBUTING that this change's part 8 merges are on
  weforge-commons' `main`, these sentences state the loop ahead of them.
- **The handoff:** a seam is a moment when nothing is in the Mayor's own
  hands for any change, a build running in the city not being in its hands;
  at the advisory's first line a handoff is due and the Mayor takes the next
  seam; at the second it is overdue and it takes the next point at which
  nothing of its own is half-done; nothing forces it, and never in the
  middle of an exchange with the operator. Before a handoff whatever is not
  yet a record becomes one: the stores hold the position, the claims, the
  proposals and the decisions; the handoff's note (`gc handoff`) only what is
  in motion and where its record is; memory the why. Every start is the
  same: read the stores, read the note, give the briefing. For its first
  week under the rule the Mayor records its context at each handoff and
  after each fresh briefing, as a comment on the arc's epic.
- **Record first,** three rules: the briefing is the store read out and
  nothing enters it that is not a record first; what the operator tells the
  Mayor is written on the bead it concerns, in the operator's words, before
  it is acted on, an answer to a proposal going onto the proposal's bead
  before the Mayor closes it; the Mayor's own calls are recorded as a comment
  on the change's epic when made. A private rig's record is written in that
  rig's scope, and the city's scope says of it the slug, the rig and the
  state.
- **The posture:** what the plans did not foresee is the Mayor's to decide,
  act on and record with its reason; no step waits for the operator's word;
  a session someone is attached to is not a present operator; there are no
  formal approvals but the checkpoints. "Upstream is prepared, never filed":
  the operator files a prepared contribution by hand, one at a time.
- It says "the operator" for whoever holds the key and names no person,
  device or pane.

`tests/fragment.rs` is rewritten to the re-poured fragment, each test
pinning a duty above: the losses as absences (`convoy create`, `dep add`,
`--var artifact_root`, `docs/superpowers/builds/`, `gc.build.requirements.v1`,
`ready --json`, "orphan sweep" no longer described); the keeps and gains as
phrases (`derive`, `push`, `open_pr`, `weforge-forge`, "one chain",
`--status open`, `weforge.publish.resumed_at`, `gc weforge-method stop`,
`escalate`, "lazy consensus", `mark-read`, `/run/secrets/pings/`,
`weforge.charge.hand`, `route-audit`, "seam", `gc handoff`, "record first"
or its rules' phrases, "phase", "upstream is prepared, never filed", "the
operator"); `the_fragment_names_no_person_device_or_pane`;
`the_fragment_is_a_named_template` stays.

`skills/radicle/SKILL.md` gains two sentences where it describes pushing and
merging: after a merge pushed with `-o no-sync`, run `rad sync`; push a
branch by its full refspec, never a branch that tracks the default branch.

Verify: `cargo test --test fragment --test skills --test links`, clippy, fmt.

Commit: subject `Re-pour the Mayor's fragment to what upstream has no notion of, with the handoff, the phase beads and record first, and add the radicle skill's two sentences`.

- [ ] **Step 1: rewrite the tests**; expected: fail.
- [ ] **Step 2: re-pour the fragment; edit the skill.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 5.5: ADR 0025, ADR 0022's amendment, the README, the roadmap and delivery

**Covers:** 5

**Files:**
- Create: `docs/adr/0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md`
- Modify: `docs/adr/0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md`, `README.md`, `docs/roadmap.md`, `docs/delivery.md`

**Brief:**

ADR 0025, *The Mayor reads three layers, and a part's beads and build inputs
are derived from the approved plan*, in the series' form (Date 2026-11-11;
Status Proposed; a line "Amends ADR [22](0022-…md)."), naming no model or
version. Context: the Mayor reading Gas City's template, upstream's skill and
the fragment, which repeat and contradict each other on making beads,
approvals and the sling; build inputs composed by hand and committed with
store IDs; the arc's principles and this change's own, the command
re-arranges and never composes. Decision: the four layers and what each
holds (the spec's table); the fragment cut to what upstream has no notion of;
`derive` writes the skill's three files outside the checkout from the spec
and the plan's part, runs upstream's script unmodified and puts the tasks
beneath the part, and refuses a part that is not a rig's; nothing derived is
committed; publish commits the final report as the change's evidence by slug
behind a check for store IDs; the handoff at a seam; record first.
Consequences: a plan's part is the one place a build's needs are written;
plans approved before run with their committed inputs and
`docs/superpowers/builds/` stays as history; a failed derived build may call
for the fallback form; clean close tells a build's working directory by its
prefix; upstream's script reaching only rigs is upstream's gap.

ADR 0022: under its Status, `Amended 2026-11-11 by [ADR 0025](0025-…md): the
fragment and the city's prompt are cut to three layers, which ADR 0022 left
to this change.`

`README.md`: the programs are eleven, `weforge-derive` and
`weforge-evidence-check` among them; a paragraph on derive (what it reads,
writes and prints, where the working directory is) and on publish's evidence.
`docs/roadmap.md`: the current capabilities gain derive, the evidence, the
three layers and the handoff. `docs/delivery.md`: the eleven programs in the
opening and in Verification's `command -v` line; under Verification, that
`gc weforge-method derive --help` prints its help.

Verify: `cargo test --test links --test pack --test skills`; `grep -c
weforge-derive README.md docs/delivery.md` counts at least one in each; then
`nix flake check`, detached with its log under
`/var/mnt/scratch/loop-in-city/`, ending in success.

Commit: subject `Record that the Mayor reads three layers and that a part's inputs are derived from the plan, and describe derive and the evidence`.

- [ ] **Step 1: write ADR 0025 and the amendment.**
- [ ] **Step 2: edit the README, the roadmap and delivery.**
- [ ] **Step 3: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.6: the clean end's wake (the Mayor, at part 5's merge)

- [ ] Part 5's publish merges the part; within a tick `wake-closed` mails
      `loop-in-city: a build merged in weforge-method`. The Mayor, running
      no watcher of its own, records on the change's epic the merge's time
      (the merge step's close), the mail's `created_at` and its turn's time.
      This is the completion's clean end.

### Part 6: pentaxis93-nix-config and weforge-infra, the second deploy

After part 5 merges, since part 5 holds stage two's programs. Hands the Mayor
starts, branch `loop-in-city-mayor` in each repository.

**Requirements**

1. Babbie's interior takes `weforge-derive` and `weforge-evidence-check`.
2. Babbie is deployed from a workstation with that interior, and with the
   Healthchecks key if Task 3.3 waited.

#### Task 6.1: pentaxis93-nix-config

**Covers:** 1

- [ ] `gc weforge-method hand city loop-in-city-mayor --repo
      /var/home/pentaxis93/src/pentaxis93-nix-config --no-attach`: as Task
      2.1 with part 5's merged commit, the comment's list at eleven, the
      commit `Take the WeForge pack with derive and the evidence check`; the
      Mayor merges, runs `rad sync`, closes the task and its part.

#### Task 6.2: weforge-infra

**Covers:** 2

- [ ] `gc weforge-method hand weforge-infra loop-in-city-mayor --no-attach`:
      `flake.nix`'s `pentaxis93-nix-config` `rev` to Task 6.1's merged
      commit, `bin/nix flake lock --update-input pentaxis93-nix-config`, and
      Task 3.3's declaration and reconcile if it waited and the key is now
      held; the checks as Task 3.3's;
      commit `babbie: take the WeForge pack with derive and the evidence
      check`; push with the full refspec; the Mayor merges. The deploy is
      Task 3.4's, its proposal, its run from Oreb with the unit
      `weforge-deploy-loop-in-city-mayor`, and its check `command -v
      weforge-forge weforge-bridge weforge-merged-check weforge-move-parts
      weforge-hand weforge-stop weforge-channel weforge-watchdog weforge-wake
      weforge-derive weforge-evidence-check` printing eleven paths.

### Part 7: weforge, the city: the pin, the three layers, the advisory and the handoff

The Mayor's, under the arc's pin convention, as part 4; after Task 6.2's
deploy. The pin changes a route's files (publish's formula and prompts), so
it opens the route audit's task. The part is done when the city's prompt
holds the three layers, the advisory is set, a fresh Mayor runs on the cut
prompt, and the route audit's task is open for part 8.

**Requirements**

1. The city's packs are pinned at part 5's merged commit, and the route
   audit's task is opened by the move.
2. "This city" holds the city's facts and settings and one sentence of
   precedence; the Mayor's agent sets the context advisory's two tiers; the
   city's `AGENTS.md` names the phase beads among what a brainstorm leaves.
3. The Mayor hands off at a seam and starts on the cut prompt, its position
   memory gone, and gives its briefing from the store.

#### Task 7.1: the route audit's task (the Mayor, before the move)

**Covers:** 1

- [ ] The act that makes the route new opens the task first: in the city's
      scope, `route-audit` and `loop-in-city` labels, P1, titled "Route
      audit: superpowers-build-from-convoy and publish on the WeForge packs
      at <short commit>", its description naming the formula, the pins
      (both WeForge packs at part 5's merged commit, gascity-packs at
      `0b0d962`, gc `1.5.1+7497`, every role on Codex Sol as `city.toml`
      gives them) and what changed (publish's `write-evidence` step and
      check, `propose.md`). While it is open nothing is slung through the
      continuation in any rig but part 8; builds already running continue.

#### Task 7.2: the move, "This city", the advisory and `AGENTS.md`

**Covers:** 1, 2

- [ ] **Step 1: the move,** as Task 4.1's Steps 1 and 2, branch
      `loop-in-city-pin-2`, to part 5's merged commit; the overrides stand.
- [ ] **Step 2: "This city"** in `agents/mayor/prompt.template.md` (lines 1
      to 63, Gas City's template, unchanged): keep the rigs and the paragraph
      on members that are not rigs; gain, in the city's own sentences: the
      continuation formula's name (as now); that a derived build's working
      files go under `/var/mnt/worktrees/<rig>/weforge-build.<slug>.<n>/`,
      outside the checkout; that this city's workflow is autonomous and owns
      its gates, as weforge-commons' ADR 0015 decides, which is the
      `gc.mayor` skill's own exemption from its approval rule; that the
      workstations, Oreb and Mani, are within the Mayor's reach (`ssh oreb`,
      `ssh mani`) for what restarts Babbie; that design-grade writing goes to
      a subagent on the model `city.toml`'s comment on the Mayor names; and
      one sentence of precedence: where the template or the skill speaks
      generally and this section or the fragment speaks specifically, the
      specific governs. `city.toml`'s comments carry which model runs which
      role, which machine is which, and that scratch is lost at a restart,
      where they are not already said.
- [ ] **Step 3: the advisory.** The Mayor's `[[patches.agent]]` in
      `city.toml` gains `context_advisory = { enabled = true, window_tokens =
      1000000, tiers = [ { threshold = 35, message = "Context
      {{.UsedK}}/{{.WindowK}} (~{{printf \"%.0f\" .Pct}}%): a handoff is
      due. Take the next seam, a moment when nothing is in your own hands for
      any change; make what is not yet a record a record, then gc handoff.
      Not in the middle of an exchange with the operator." }, { threshold =
      55, message = "Context {{.UsedK}}/{{.WindowK}} (~{{printf \"%.0f\"
      .Pct}}%): the handoff is overdue. Take the next point at which nothing
      of your own is half-done, make it a record, then gc handoff." } ] }`,
      with a comment that the figures are the city's, tuned from what the
      handoffs show; `gc config show` accepts it.
- [ ] **Step 4: `AGENTS.md`.** In the brainstorm's paragraph, its outcome
      becomes the approved spec on that branch, the change's epic with its
      phase beads (the brainstorm's closed on the spec), and the triage of
      its findings.
- [ ] **Step 5: the checks and the merge,** as Task 4.1's Steps 2 and 3;
      commit `Move the WeForge packs' pin to <short commit>, cut the Mayor's
      prompt to three layers, and set its context advisory`; `gc reload`.

#### Task 7.3: the route audit

**Covers:** 1

- [ ] A hand the Mayor starts at the city on a worktree of weforge-method
      (`gc weforge-method hand city loop-in-city-audit --repo
      /var/home/pentaxis93/src/weforge-method --no-attach`), the charge
      recorded on the audit's task, charged by mail with these reads, each
      output under `/var/mnt/scratch/loop-in-city/audit/`: `gc --city <city>
      formula show <name> --rig weforge-commons --json` for
      `superpowers-build-from-convoy`, `superpowers-development`,
      `superpowers-task-review`, `superpowers-code-review`,
      `superpowers-review` and `publish`; every step's prompt and check
      script those name, as the city compiles them; Gas City's worker role as
      the integration pack copies it; and the skill's three files `derive`
      writes for part 8, which the hand makes by running `gc weforge-method
      derive <this plan> --part 8 --dry-run` itself (it makes nothing in the
      store). For every step on the
      path: what its gate, check or successor reads, and from which bead, key
      or file; whether its prompt and the worker role let a worker on Codex
      Sol write it; and, for `prepare-convoy`, the pack's `prepare-review`,
      the code review's lanes and `finalize`, whether they accept the
      skill's three files at absolute paths outside the checkout. The hand
      lists what it read in the task's notes, files a finding for what it
      cannot fix, and fixes what it finds as a weforge-method change before
      part 8 is slung (a fix is a pin move, which re-opens this task's read
      for what it changed). It mails the Mayor its outcome.

#### Task 7.4: the handoff

**Covers:** 3

- [ ] Before it, the Mayor removes from its persistent memory the arc's
      position, which the phase beads hold, and the other rules the spec's
      table moves into the fragment or "This city", keeping the why: lessons
      and the operator's standing rules. At the first seam after Task 7.2's
      reload, the Mayor records its context (its last call's input and cache
      tokens) as a comment on the arc's epic and runs `gc handoff "HANDOFF:
      <one line>" "<what is in motion and where its record is>"`. gc restarts
      it as a fresh conversation on the cut prompt. The fresh Mayor reads the
      stores, reads the note, gives the briefing from the store, and records
      its context after the briefing in the same comment's thread.
- [ ] **The proof,** for the completion: if the advisory's first line had
      fired in the Mayor's session before this seam, this handoff is the one
      on the advisory's line; otherwise the proof is the first handoff the
      Mayor takes on the line later in the change, recorded the same way, and
      the epic stays open until it is.

### Part 8: weforge-commons, the loop's record and CONTRIBUTING

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). The change's final
drill and the route's proving run: real work the change needs, made into
beads by `gc weforge-method derive` from this section and slung by the
Mayor freshly started on the cut prompt. A new record, weforge-commons ADR
0019, amends its ADR 0013 in place with the arc layer, the phase beads with
their checkpoints, who closes what, and the conventions the arc reached;
CONTRIBUTING is re-poured where it states the loop, with the sentences
weforge-commons' ADR 0015 assigned to this change. The part is done when
both are on weforge-commons' `main`, merged by publish with no hand.

**Requirements**

1. weforge-commons' ADR 0019 records that a change runs as phase beads under
   its epic, each blocked by the one before and closed by its owner, with
   the arc layer above the change and the store built in layers.
2. ADR 0019 records the conventions the arc reached: think in layers;
   disaggregate when a design depends on findings; completion is a run; the
   loop writes the evidence.
3. ADR 0013 is amended in place, with the amendment line under its Status,
   and the README's table of decisions names ADR 0019.
4. CONTRIBUTING's loop states the moments with the epic and its phase beads
   existing from the change's opening, and a change's parts as written by
   planning in the plan, a part's task beads made from the plan by the
   command.
5. CONTRIBUTING carries the sentences ADR 0015 assigned to this change: the
   approved spec is the decision, no later step holds finished work for a
   formal approval, and there is no operator gate.

#### Task 8.1: ADR 0019 and ADR 0013's amendment

**Covers:** 1, 2, 3

In weforge-commons, write `docs/adr/0019-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md`,
*A change runs as phase beads under its epic, and the store is built in
layers*, in the series' form as `checks/tests/records.rs` requires: the
title line `# 19. <title>`, `Date: 2026-11-11` before `## Status`, then
`## Status` (`Accepted`, and the line `Amends [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md)
in place.`), `## Context`, `## Decision`, `## Consequences`.

Context: the arc of the city upgrade (`gascity-adoption`) ran its changes as
an epic with brainstorm, plan and build beneath it, and kept that shape only
in the arc's record and the Mayor's memory; ADR 0013 stops at a change's epic
and its parts; a session that starts while a change is in its brainstorm
finds nothing of its position in the store.

Decision: the store is built in layers, and each layer's unit is one bead
whose brief orders the layer beneath: an arc is an epic in the city's scope;
a change is an epic with no parent, on which the arc depends; beneath the
change's epic, a phase is a task for each of brainstorm, plan and build, and
for deploy where the plan names one, labelled with the change's slug and
`phase:<name>`, each blocked by the one before; a part is an epic labelled
with the slug and `member:<repository>`, in its rig's scope or the city's;
a task is a child of its part, in one chain of blocking edges. A change's
epic and phase beads are made when the change is opened, by whoever opens
it. Who closes each phase, as a table: the brainstorm's on the approved
spec, its commit the reason, by the brainstorm's session; the plan's on the
approved plan merged with every part's beads made from it, by the Mayor when
the plan's review passes; the build's when every part carrying the slug is
closed in every scope, by the Mayor; the deploy's when the parts' deploy
tasks are closed, by the Mayor. The checkpoints: the operator approves the
spec after an outside review and one round; the Mayor approves the plan when
its review passes; nothing of a change is slung while its plan bead is open;
a checkpoint is a deliverable saved and approved where it was made, not a
gate that holds finished work. The conventions: think in layers; disaggregate
when a design depends on findings (a unit whose later part would be designed
before an earlier part's findings exist is an arc, its parts changes);
completion is a run, not a list; the loop writes the evidence (a change's
evidence is its build's final report, committed by publish by slug, named in
the epic's close).

Consequences: the store's ready list shows where each change stands, so the
Mayor keeps no state of its own; a session told a slug finds the change's
phase with a label search; CONTRIBUTING states the loop with the phase beads.

In `docs/adr/0013-weforge-s-work-runs-on-its-beads.md`, under its Status,
add `Amended 2026-11-11 by [ADR 0019](0019-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md):
the arc layer, the phase beads with their checkpoints, who closes what, and
the arc's conventions.` In `README.md`'s table of decisions, add ADR 0019's
row in the table's form, its status as the record gives it.

Public text names the change by its slug, `loop-in-city`, never a store ID,
and carries no credential; a record names no model or version.

Verify: `cargo test` at the repository's root (the `checks` crate: records,
links, README, planning), with `CARGO_TARGET_DIR=/var/mnt/scratch/loop-in-city/target`.

Commit: subject `Record that a change runs as phase beads under its epic, and amend ADR 0013 with the arc layer`.

- [ ] **Step 1: write ADR 0019, the amendment line and the README's row.**
- [ ] **Step 2: run `cargo test`**; expected: pass.
- [ ] **Step 3: commit.**

#### Task 8.2: CONTRIBUTING's loop re-poured

**Covers:** 4, 5

In weforge-commons' `CONTRIBUTING.md`, re-pour the passages that state the
loop, changing no other meaning: in "How WeForge is planned", **The loop**'s
moments so that a change's epic and its phase beads exist from the change's
opening (made by whoever opens the change, the Mayor or the brainstorm's
session, labelled with the slug and `phase:<name>`), the brainstorm closing
its phase bead on the approved spec, planning writing the plan and its parts
and its phase bead closing on the approved plan, a part's task beads made
from the plan by `gc weforge-method derive`, and the epic's close naming the
build's evidence committed by publish by slug; in "A change's parts", that
planning writes the parts in the plan, and a part's task beads are made from
the plan by the command, citing [ADR 0019](docs/adr/0019-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md).
Add, where the loop names decisions a session cannot settle, the sentences
weforge-commons' ADR 0015 assigned to this change: the approved spec is the
decision; everything from the plan to the deploy is a consequence of its
approval, and no later step holds finished work for a formal approval; there
is no operator gate. Leave the sentences on the Gas City pilot as they are.
Public text names the change by its slug, `loop-in-city`, never a store ID.

Verify: `cargo test` at the repository's root, with
`CARGO_TARGET_DIR=/var/mnt/scratch/loop-in-city/target`.

Commit: subject `State the loop in CONTRIBUTING with the phase beads and derived parts, and that the approved spec is the decision`.

- [ ] **Step 1: re-pour the passages.**
- [ ] **Step 2: run `cargo test`**; expected: pass.
- [ ] **Step 3: commit.**

### The final drill (the Mayor, part 8's run)

#### Task 8.0: derive, before the sling

- [ ] The dry run, `gc weforge-method derive
      /var/home/pentaxis93/src/weforge-method/docs/superpowers/plans/2026-11-11-loop-in-city.md
      --part 8 --dry-run`, is Task 7.3's to run, before Task 7.4: it makes
      nothing in the store and writes the three files the audit reads. After
      Task 7.4, once the route audit's reads are noted and nothing is to fix,
      the fresh Mayor runs it without `--dry-run`. It
      prints `part:`, `convoy:`, `made: 8.1`, `made: 8.2` and the sling's
      lines, the working directory
      `/var/mnt/worktrees/weforge-commons/weforge-build.loop-in-city.8/`.
      Check: the part is in weforge-commons' scope labelled `loop-in-city`
      and `member:weforge-commons`; its two tasks are its children, chained,
      in the convoy; `git -C /var/home/pentaxis93/src/weforge-commons status
      --porcelain` is empty.

#### Task 8.3: the sling and the merge

- [ ] **The sling,** by the fresh Mayor on the cut prompt, as the `gc.mayor`
      skill slings: `gc --city <city> sling weforge-commons/gc.run-operator
      <convoy> --on superpowers-build-from-convoy` with each `var:` line
      `derive` printed as `--var <line>`, the inherited `drain_policy=separate`
      and `review_mode=agent` standing. Record the sling's time on the part.
- [ ] **Touch nothing** until the merge. The spec's condition is a merge
      with no hand, and a resume is a hand: if the build parks or fails, the
      Mayor resolves it by the fragment's rule so that the work merges, the
      proof is recorded as failed with what stopped it, and the final drill's
      condition is met by the next derived part slung by a Mayor on the cut
      prompt and merged with no hand (Left to the Mayor).
- [ ] **At the merge,** the wake's `build merged` mail reaches the Mayor.
      Check and record on the change's epic: the merge on weforge-commons'
      `main` carries ADR 0019, ADR 0013's amendment, the README's row and
      CONTRIBUTING; the proposal's last commit is
      `docs/evidence/2026-11-loop-in-city.md` (or its `-<k>` form) and names
      the change by its slug, with no store ID (`weforge-evidence-check` on
      it exits 0); `git -C /var/home/pentaxis93/src/weforge-commons status
      --porcelain` is empty and nothing of the build is in the checkout; the
      route audit's task closes with the merge in the reason.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/loop-in-city-wake/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/loop-in-city-wake/` |
| the wake's drill, weforge-method | the same merge, with `docs/superpowers/builds/loop-in-city-wake-drill/{requirements,implementation-plan,tasks}.md`; Task 4.1 merged and reloaded; Task 4.2 done | `docs/superpowers/builds/loop-in-city-wake-drill/` |
| 5, weforge-method | the same merge, with `docs/superpowers/builds/loop-in-city-mayor/{requirements,implementation-plan,tasks}.md`; Task 4.4 done | `docs/superpowers/builds/loop-in-city-mayor/` |
| 8, weforge-commons | nothing of the build: its inputs are `derive`'s, outside the checkout; Task 7.2 merged and reloaded; Task 7.3's reads noted; Task 7.4 done; Task 8.0 run | `derive`'s `var: artifact_root=`, `/var/mnt/worktrees/weforge-commons/weforge-build.loop-in-city.8/` |

Parts 1, 5 and the drill are slung with the fragment as it stands at the
sling (`--on superpowers-build-from-convoy`, the seven `--var`s, the inherited
`drain_policy=separate`); part 8 with the skill's sling and `derive`'s
variables. Each convoy holds its part's tasks in plan order.

## The beads, before the merge

This planning session creates parts 1 and 5, the wake drill's part, and
their tasks in weforge-method's scope, with the fragment's command forms,
before the Mayor merges this branch, so that each `tasks.md` names its beads
on `main`: each part an epic labelled `loop-in-city` and
`member:weforge-method` at P1 with no parent, each task a child with
`--no-inherit-labels -l loop-in-city -p 1` and its brief from this plan as
its description (the brief with the Global Constraints, and for parts 1 and
5 the Decisions), and `bd dep add <later> <earlier>` in plan order. No edge
joins the parts. The city's scope is the Mayor's: parts 2, 3, 4, 6 and 7 and
their tasks, the drill's four city beads, the route audit's task and the
deploy phase bead are the Mayor's to create; part 3's part and tasks are in
weforge-infra's scope; part 8's epic is the Mayor's, made at the plan's
approval with `weforge.plan.part=8`, the title `weforge-commons: the loop's
record and CONTRIBUTING (loop-in-city)` and Part 8's prose as its
description, and its tasks are `derive`'s (Left to the Mayor, "The plan
bead's bootstrap").

## What each part waits on

| Part | Waits on |
| --- | --- |
| 3.1 | nothing: the Mayor sends it when it approves this plan |
| 1 | this plan merged |
| 2 | part 1 merged |
| 3 | part 2 merged (3.3 on the operator's act, not waited for) |
| 4 | Task 3.4 deployed; 4.1 to 4.4 in order |
| 5 | Task 4.4 |
| 6 | part 5 merged; 6.2 on 6.1 |
| 7 | Task 6.2 deployed; 7.1 to 7.4 in order |
| 8 | Task 7.4; 8.0 then 8.3 |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| stage one's drill passed with no check-in, timer or watcher: a failed close by a workflow's own machinery, a charged hand that never started, one whose process was killed and one whose pane was removed each woke the Mayor, each timed | Task 4.2's comment on the epic; Task 4.3's four drill beads and the epic's comment |
| a build's clean end woke the Mayor: the first part dispatched under the wake reached it with no watcher | Task 5.6, part 5's merge and its `build merged` mail |
| the final drill passed: part 8 planned in the plan's form, made by `derive`, slung by a fresh Mayor on the cut prompt, merged with no hand, the checkout holding no file of the build, the proposal carrying the final report by slug, the audit's task closed on the merge, and the phase beads closed in order | Tasks 8.0 and 8.3; the route audit's task's close; the phase beads' closes: plan (on this plan's merge and the beads made, part 8's tasks the bootstrap's exception, Left to the Mayor), build (every part closed), deploy (Tasks 3.4, 6.2) |
| the Mayor handed off at a seam on the advisory's line and came back with a briefing read from the store, its position memory gone | Task 7.4's comment and its thread |
| ADR 0019 on weforge-commons' `main` with CONTRIBUTING; ADRs 0024 and 0025 in this repository's series; the five findings closed on their merges | part 8's merge; parts 1 and 5; below |

The findings and the merges that close them, each closed by the Mayor with
its merge in the reason:

| Finding | Closed on |
| --- | --- |
| A failed workflow step, item root or exhausted loop sends no mail | part 1's merge (Task 1.2), delivered by Task 3.4 and Task 4.1, proven by Task 4.3's failed close |
| A session that dies or stalls reaches no one | part 1's merge (Tasks 1.1, 1.3, 1.4), proven by Task 4.3's three hands |
| Checks arrive as mail in the city | part 1's merge (Task 1.3) and part 3's merge (Tasks 3.2, 3.3), with the key held and the row read |
| The Mayor's prompt carries two Mayors | part 5's merge (Task 5.4) and Task 7.2's merge |
| Build artifacts commit bead IDs | part 5's merge (Tasks 5.2, 5.3), proven by part 8's merge |

## Left to the builder

Within the spec and the decisions above:

- `weforge-wake`'s internals and its message text within the Decisions'
  forms; how a hand waiting on a long command reads as active, from Gas
  City's own fields (Task 1.3).
- The fixtures' reduction in detail, within Task 1.2's rule.
- `derive`'s parsing within the form, and its error text.
- The fragment's, the prompt's and the records' prose, given their duties,
  titles, decisions and consequences (Tasks 1.4, 1.5, 5.4, 5.5, 8.1, 8.2).
- The evidence prompt's wording within its duties (Task 5.3).

## Left to the Mayor

Points the spec cannot be planned around as written, planned around here:

- **The plan bead's bootstrap.** The spec closes the plan's bead on the
  approved plan merged "with every part's beads made from it", and slings
  nothing while it is open; but part 8's beads are made by `derive`, which
  part 5 builds. This change is the one that cannot meet that rule as
  written. Planned around: at its approval the Mayor makes every part's beads
  that exist to be made by hand (parts 2, 3, 4, 6 and 7, the drill's city
  beads; parts 1, 5 and the drill's part are this session's), and part 8's
  epic beside them in weforge-commons' scope with `weforge.plan.part=8`, so
  that `derive` finds it; it closes the plan's bead with a reason that says
  part 8's tasks are made by `derive` at Task 8.0, the bootstrap's one
  exception, rather than leaving the bead open and slinging nothing. Every
  later change meets the rule as written.
- **A final drill that needs a hand.** If part 8's build parks or fails, the
  Mayor's resume is a hand and the proof fails (Task 8.3). The work still
  merges, and the next derived part slung by a Mayor on the cut prompt and
  merged with no hand is the proof; which part is the Mayor's to choose, and
  the epic stays open until it merges.

- **Upstream's script reaches rigs alone.** `derive` refuses a part of a
  repository that is not a rig (the spec's revision). pentaxis93-nix-config
  is not a member and will not be a rig, so its parts are made as
  CONTRIBUTING's planning moment says. A finding to file in the city's scope
  under the arc's label, upstream's, when the Mayor approves this plan.
- **The skill's form on the route's models is untried.** No gate checks the
  three files, but `prepare-convoy`, `prepare-review`, the code review's
  lanes and `finalize` read them on Codex Sol. Task 7.3 reads them before
  part 8. If it, or part 8's build, shows a step refusing the skill's form,
  the spec's fallback applies: `derive` writes today's form, which needs the
  plan's part to carry the sections the contracts require (`W6H`, `Example
  Mapping` and the rest), a revision of the plan's form and of Task 5.1,
  re-planned then; the disagreement is recorded as upstream's.
- **The route's client moved after the drill.** Codex 0.165.0 to 0.167.0 at
  city `ac79219`, provider, model and effort unchanged; under the spec's
  definition this is not a new route, and part 1 is slung without an audit.
  metal-one-space's build, running now in weforge-infra on that client, is
  its first run; if that build shows a seam the client brought, the Mayor
  may open an audit before part 1.
- **The audit holds every rig's slings.** Part 7's pin changes the route in
  every rig, so from Task 7.1 to part 8's merge nothing else is slung through
  the continuation; other changes' slings wait those hours.
- **The handoff may wait on the line.** If the advisory's first line has not
  fired by the end of part 8, the epic stays open until the first handoff on
  the line (Task 7.4), since the completion names it.
- **The deploy phase bead.** This plan names two deploys, so the Mayor makes
  "Deploy: the Mayor" beneath the change's epic, labelled `loop-in-city` and
  `phase:deploy`, blocked by the build's bead, when it approves this plan.
- **A key the operator has not supplied** leaves the sweep's check row absent
  until it is, and the third finding open on its delivery (Task 3.3).

## The review's round

A fresh Codex session (`gpt-6.1-sol`, medium reasoning, read only), given
only the spec, the arc's record, the Mayor's fragment, the previous change's
plan, this plan and its nine build inputs, reviewed them on 2026-11-11 and
answered "approve with changes". It found the plan to build the spec with no
substantial task outside it; no glue the principles would remove and no
upstream default changed; the deployment order sound, programs on Babbie
before the orders or formulas that call them; every convoy one chain; the
three requirements hashes matching; stage one's drill and the handoff's
proof as the completion asks; and the spike's revision of the spec justified
by what the spike recorded, with the limit that agents' acceptance of the
skill's files and a derived build's drain are proven only by part 8. Its
review is kept at `/var/mnt/scratch/loop-in-city/review.md`.

Taken, and applied above:

- **The plan bead's bootstrap.** Part 8's beads cannot exist before `derive`,
  so the plan bead's condition could not be met as written; Left to the
  Mayor now settles it as this change's one exception, with part 8's epic
  made at the approval and the exception named in the bead's close.
- **`derive` against upstream.** A rerun's dry run now carries `--force`
  too, since the script refuses `status: created` before it reads
  `--dry-run`; the payload is JSON in the `yaml` fence, so keys like `8.1`
  are strings, and its convoy carries the `description` the script requires;
  a part is found by `weforge.plan.part` as well as its labels, so that a
  change's several parts in one rig are told apart; `--dry-run` makes
  nothing in the store; `Open Questions` names its source.
- **The sweep's coverage.** Charges are read on beads that are open, in
  progress or blocked, not open alone; an asleep hand past the limit is
  quiet; a blocked step's lane is taken to have mailed only when a message
  with its episode's dedup key stands, not when a marker exists; a test pins
  how a long command reads as active.
- **Shared state.** The three orders keep separate state files, each run
  under a lock, with a test of an overlapping run.
- **The audit's ordering.** Task 7.3 runs `derive --dry-run` itself before
  Task 7.4, which removes the cycle with Task 8.0.
- **The missing key.** A declared secret without its value cannot deploy, so
  the declaration moves into Task 3.3 with the reconcile, made only once the
  key is held; Task 3.2 carries the source mapping and the pin alone.
- **The final drill's strict condition.** A resume is a hand: a part 8 that
  parks is recorded as a failed proof, and the next derived part merged with
  no hand is the proof.
- **The briefs.** Task 1.4 names an insertion point the fragment has; the
  evidence check takes `--bead <step>` and finds its file itself; the
  agentic workers' note says a derived bead carries its task's section
  alone; the drill's kill finds the agent's process by its session key
  rather than assuming the pane's; the drill's latency has bounds, the
  30-minute limit kept as the wait's end.

Declined:

- **Carrying the Global Constraints into derived briefs.** The spec makes a
  task's section its whole brief, and the command re-arranges and never
  composes; a constraint a derived task needs is written in its section, as
  part 8's two now say the public-text rule, rather than appended by the
  command from text written for another repository.
- **A YAML parser in the tests.** The payload is JSON, which PyYAML reads as
  YAML; the tests parse it with `serde_json`, and Task 8.0's dry run through
  upstream's script is the compatibility proof, without a Python dependency
  in the crate's checks.
