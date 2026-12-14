# Liaison discipline: implementation plan

Date: 2026-12-14. Status: planned by the hand `liaison-discipline` the Mayor
charged on 2026-12-14, from the approved spec, after the facts the spec leaves
to the plan were read in Gas City's and Beads' sources and probed in a scratch
store. Slug: `liaison-discipline`. Home: weforge-method, with one part in
weforge-infra and the deploy in the city.

**Spec:** `docs/superpowers/specs/2026-12-14-liaison-discipline-design.md`
(weforge-method).

> **For agentic workers:** parts 1 and 2 are rig parts built by the dispatched
> path (`superpowers-build-from-convoy` over one convoy each, slung by the
> Mayor) from the build inputs `gc weforge-method derive` makes from this plan.
> A task's bead carries its brief alone, and each brief opens by sending its
> worker to this plan's Global Constraints and Decisions on weforge-method's
> `main`, which bind it. Part 3 is the deploy, the Mayor's and the liaison's,
> in the city. Steps use checkbox (`- [ ]`) syntax; each carries only its
> step's title, and the step's instruction is the brief above it.

**Goal:** the liaison keeps everything in motion as items in a store of its
own behind one command, takes each up from its record, sees the whole at each
prompt and is called when an item's due time comes, and takes its own fresh
starts; the note it rewrote at each pause is gone.

**Architecture:** a new library module, `src/item/`, holds the store's place,
the items' shape on a bead, the acts, the list's order, the session's load and
the status line; a new program, `weforge-item`, run as `gc weforge-method
item`, gives the acts to the liaison and the two hooks to Claude Code. The
store is a Beads store at `<city>/.gc/weforge-liaison/.beads`, prefix `lia`,
which no rig and no route names, so nothing that reads the city's work reads
it. The wake's sweep gains one case that reads it, and a pack order backs it up
beside the city's stores. The liaison's prompt gains one section and its skills
change, the Mayor's text and the departures change with them, and ADR 0044
records the decision.

**Tech Stack:** Rust (edition 2024, `rust-version` 1.98) with the crate's
existing dependencies and no new one (weforge-commons ADR 0014); the pack's
test double (`src/bin/test_double.rs`, answers mode); bd 1.3.2 with the pack's
backports and Dolt 2.6.2, as `nix/beads.nix` pins them and the package's
checks put on `PATH`; Gas City 1.5.1 with the pack's series; Claude Code's
hooks; Nix flakes; Radicle 1.10.

## The order

1. **Part 1, weforge-method, the items and the liaison's texts.** One convoy,
   one patch, one delivery. The code and the texts arrive together, so that the
   liaison is restarted once onto the whole mechanism, and the program is inert
   in a city until its store is made (Decision 3).
2. **Part 2, weforge-infra, the store held still for Babbie's archive.** One
   task. It may be built beside part 1. Part 3 does not wait for its delivery:
   until Babbie is next deployed, the nightly archive reads the store's live
   directory as it reads any changing file, which Babbie accepts, and the
   store's recovery copy is the backup part 1's order makes either way.
3. **Part 3, the deploy.** After part 1 has merged: the programs installed, the
   store made, the pin moved and the liaison restarted on the new text, then
   the once-only move of the last note's threads into items, and the checks
   that close the change.

No agy run of this change starts on 2026-12-14 before 17:00Z (the circle's
measured window). The order of the builds among the city's work is the
Mayor's; this plan sets only what each part needs before it.

## Global Constraints

Every task's brief opens by sending its worker here; these and the Decisions
bind every dispatched task.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "Capture"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact.
- **The live city is untouched by every dispatched task.** No test, step or
  verification runs `gc`, `bd` or any pack program against the city on Babbie
  or its stores, makes the liaison's store there, or edits a file of the city.
  Tests use the test double, temporary directories and stores a test makes
  itself. Part 3 says what of the city it touches.
- **No test freezes approved text** (the operator's decision of 2026-11-19). No
  new or changed test compares prose with a stored copy or asserts a sentence,
  a phrase or a heading of a help file, the README, a record, a fragment, a
  skill, a prompt or a mail. A test of the machinery that carries text is
  wanted: that a program's output carries a fact as a field or a line's
  prefix, that a mail is sent once with its key, that a help file exists for
  each act the program parses, that a skill's file has the name its directory
  gives it. Where a task removes an existing assertion of a phrase, it removes
  it and writes no new one (Decision 14).
- **Nothing private, no store IDs.** Every commit message, text, fixture,
  comment and mail is public. It names the change by its slug,
  `liaison-discipline`, never by a store ID, names no path of the operator's
  home, holds nothing of the operator's own record and nothing of the
  liaison's notebook. A fixture's item titles are invented.
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's passages and this plan's Decisions, and nothing beyond them.
- Tests follow `tests/capacity_meter.rs`'s and `tests/wake.rs`'s style: a
  program runs by its binary with the test double linked as each external
  program it calls, in answers mode (`STUB_FIXTURE`, answers keyed by the
  program's name and its exact arguments, popped per call, and the call log).
  A test of what bd itself stores runs the real `bd` against a store the test
  makes in a temporary directory (`bd init --prefix lia --skip-agents
  --skip-hooks --non-interactive --quiet`, embedded, which needs no server) and
  is marked `#[ignore = "runs bd"]`, as the package's checks run ignored tests
  with bd and Dolt on `PATH` (`flake.nix`, `nativeCheckInputs`). `HOME` and
  `DOLT_ROOT_PATH` are temporary directories in every such test, as
  `tests/bridge_dolt.rs` sets them. `WEFORGE_NOW` fixes the clock
  (`src/clock.rs`). A new or changed test is seen failing before its code
  changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`, Proposed until a release contains it (ADR 0001), naming no
  model or version; its number is the next free one at the build (0044 at
  this plan's writing). A record another one changes gains `Amended <date> by
  [ADR NNNN](<file>): <what>.` under its Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/liaison-discipline/target`. A tool call
  ends after ten minutes, so `nix flake check` is started detached and under
  the host's lock for heavy jobs (`setsid -f nohup flock
  /var/mnt/scratch/heavy-run.lock nix flake check < /dev/null >
  /var/mnt/scratch/liaison-discipline/<task>-check.log 2>&1`) and read from the
  log's end. `free -m` first, and stop below 1 GiB available. A single `cargo
  test` needs no lock.
- Each task of part 1 ends with `cargo test` for its named tests (with
  `-- --include-ignored` where it added a test that runs bd), `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check` passing; part 1's last
  task runs weforge-method's `Checks:` line. Part 2's task follows
  weforge-infra's own checks.
- **What a deploy record holds.** A record on a bead or in a mail gives
  outcomes and counts, never a command's raw output: `item init` prints an
  absolute path and `item list` prints item titles.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone.
- **Model.** Every implement task of parts 1 and 2 is implemented on Codex's
  GPT-6.2 Sol and reviewed on Claude Opus, the city's routes for implement and
  review; a task's own line says so.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **One door.** No code but `src/item/` reads or writes the liaison's store,
   and the sweep's case reads it only through `src/item/` (Tasks 1.1, 1.7).
2. **A private item says nothing.** No act writes to a private item a pointer,
   a party waited on, a reason, or a line beyond its fixed word, and no output
   prints more of it than its handle and state (Tasks 1.2, 1.3, 1.4).
3. **Nothing reads as a whole that was not read.** The status line and the
   list never print an empty count, or no deadline, for something they did
   not read; each unread thing is named as unread (Tasks 1.3 to 1.5).
4. **The hooks speak only in the liaison's session,** and the start hook
   prints nothing in any session (Task 1.5).
5. **A re-run repeats nothing, and a race breaks no rule.** Every act run
   twice after a lost result leaves the effect of one run, and every rule over
   several beads is checked under the store's lock (Tasks 1.1 to 1.3).
6. **The texts carry the logic and their reasons,** from the spec's passages,
   with no rule added that the spec does not give and nothing left that
   refers to the note (Tasks 1.8, 1.9).

---

## What the plan established

The spec leaves to the plan how the liaison's store is made and whether the
city's machinery can hold a store that belongs to no rig. These were read in
Gas City 1.5.1's and bd 1.3.2's sources, in the city's files and in
weforge-infra, and probed with a store made in a scratch directory.

1. **A store of the liaison's own can be made.** `bd init --prefix lia
   --proxied-server --non-interactive --skip-agents --skip-hooks
   --init-if-missing --quiet`, run in a directory of its own outside any rig,
   made a store with its own database, `lia`, and its own proxied server under
   its `.beads/dolt`. Run again, it exits 0 and changes nothing. `bd` reached it
   from a session of the city by `BEADS_DIR` alone: create with a due time and
   a label, comment, status, list and show all worked, and a warm `bd list`
   took about 0.1 s. The store's configuration holds no absolute path, so it
   moves with the directory that holds it. `bd init` also makes a `.git` and a
   `.gitignore` in that directory, which is why the store has a directory of
   its own.
2. **The city's machinery need not hold it, and does not see it.** Every
   program that reads the stores for work or care enumerates the city and `gc
   rig list` and nothing else: Gas City's hook and claim read the session's
   scope and the city's routes; the wake's sweep (`open_beads` in
   `src/wake.rs`), the capacity card and the bridge (`src/bridge.rs`) read the
   city and its rigs; the dolt pack's backup (`mol-dog-backup.sh`) backs up the
   city and `gc rig list`. A store that no route and no rig names is outside
   all of them by construction, which is the separation the operator chose.
3. **Gas City leaves it alone.** `gc dolt cleanup` drops only databases whose
   names begin with its test prefixes (`testdb_`, `beads_t` and the like,
   `cmd/gc/dolt_cleanup_drop_planner.go`), and its reaper protects bd's own
   proxied servers (`bdOwnedProxyDoltConfig`, `cmd/gc/dolt_cleanup_reaper.go`).
   The orphan sweep judges temporary directories only.
4. **What the city does not give it.** The dog's backup reaches only the city
   and the rigs, so the store would have no backup; the bridge publishes only
   them, so it has no hub and no push to the forge. Babbie's nightly archive
   (weforge-infra, `docs/operations.md`, the backup rule) holds still or
   leaves out every store it reads: the city's live Dolt directories are left
   out and held on the local volume, and `cities/weforge/.dolt-backup`, which
   the dog writes under its lock `<city>/.gc/runtime/packs/dolt/backup-sync.lock`,
   is read while that lock is held.
5. **What a session's environment carries.** A session of the city has
   `BEADS_DIR` set to its own scope, and `BEADS_DOLT_AUTO_START=0`,
   `BEADS_ROUTING_MODE=off` and `GC_BEADS_SCOPE_ROOT` beside it; the probe
   reached the store with `BEADS_DIR` replaced, which `crate::rigs::bd_json`
   already does for any scope root.
6. **How a session's start and compaction are seen.** Gas City installs
   Claude Code's `PreCompact` hook (`gc handoff --auto "context cycle"`) and
   its prompt hooks (nudges and mail), and the pack's overlay
   (`overlay/per-provider/claude/.claude/settings.json`) adds its own hooks to
   the same settings. Claude Code passes every hook a JSON input on standard
   input with the provider's `session_id`; `SessionStart`'s input says by
   `source` whether the session started, resumed, was cleared or was compacted,
   and `UserPromptSubmit`'s output is added to the turn. The liaison's session
   is the one whose `GC_ALIAS` is `liaison`, and it runs on Claude Code alone:
   the city patches `weforge-method.liaison` with a Claude model and Remote
   Control, and no other harness has a liaison template.
7. **Where a deadline is.** A dated check's is bd's `due_at`; a proposal's is
   the metadata key `weforge.escalation.deadline`
   (`crate::channel::DEADLINE`), in the form `Utc` writes.
8. **No text of weforge-commons describes the note.** Only historical specs
   there name the liaison's notebook, so no record there is cited or proposed.

The fallback the spec names, a label in the city's store, is therefore not
taken.

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

### The store

**1. Its place, prefix and reach.** The store is at
`<city>/.gc/weforge-liaison/.beads`, with prefix and database `lia`, in
proxied-server mode as every store of the city is. `crate::item::store::Store::at(city)`
names it; every call to it goes through `crate::rigs::bd_json` with the root
`<city>/.gc/weforge-liaison`, which sets `BEADS_DIR`, and the program also
removes `BEADS_DB` and `BD_DB` from the environment it passes, since bd reads
them before `BEADS_DIR`. Every act that writes, and every write of the load,
holds an exclusive `flock` on `<city>/.gc/weforge-liaison/lock` (through
`libc`, waiting up to 5 seconds, then exit 1 naming the lock) from its first
read to its last write, so that a rule over several beads, as one item in hand
per party, is checked and kept as one step. Reason: `.gc` is the city's own directory and already
holds the pack's directories (`weforge-capacity`); it is not under
`.gc/runtime`, which Babbie's archive leaves out and Gas City starts afresh;
and a directory of its own keeps bd's `.git` and `.gitignore` out of anything
else. `lia` is a prefix no rig of the city uses.

**2. Made once, by `init`, and never by Gas City.** `gc weforge-method item
init` makes the directory and runs fact 1's `bd init` there, and refuses (exit
3) where `lia` is a prefix in the city's `.beads/routes.jsonl`. It calls no
`gc` command and writes no route, so the store never joins the city's
routing. Reason: the separation is by construction only while nothing
registers the store.

**3. A city without the store has none of this.** Where the store's directory
does not exist, the status line prints nothing, the start hook writes nothing,
the sweep's case does nothing and the backup does nothing, each without error;
the acts that need the store say that the city has no liaison's store and that
`item init` makes it (exit 3). Reason: part 1 is delivered before part 3 makes
the store, and a city that runs no liaison never makes one.

**4. Not published, backed up beside the city's stores.** The store has no hub
and is pushed nowhere. `gc weforge-method item backup`, run by the pack order
`item-backup` every 6 hours (the dog's interval), takes the dog's lock
(`GC_DOLT_BACKUP_LOCK_FILE` or `<city>/.gc/runtime/packs/dolt/backup-sync.lock`,
waiting up to 5 seconds, and skipping the run where it is held, as the dog
does), makes the backup destination `file://<city>/.dolt-backup/lia` with `bd
backup init` where `bd backup status --json` shows none, and runs `bd backup
sync`. Reason: the operator chose a store of the liaison's own and nothing in
the design needs it public; the store holds what is in motion, so its loss
would be the loss this change prevents, and the dog's directory under the
dog's lock is what Babbie's archive already holds still (fact 4). Part 2 leaves
the live directory out of the archive.

### The item on a bead

**5. Fields and states.**

| The item's | On the bead |
| --- | --- |
| title | the title, at most 80 characters, refused above (Reason: the status line prints up to three) |
| whom it comes to | the label `to:operator` or `to:liaison` |
| whose subject is private | the label `private` |
| priority | bd's priority, 0 to 4, 2 by default |
| its own due time | bd's `due_at`, set by `--due` |
| what it points at | the metadata key `weforge.item.points`, a JSON array of pointer strings (Decision 6) |
| the key of what it came from | the metadata key `weforge.item.key`, the first 12 hex characters of the key's SHA-256 (Decision 9) |
| the keys of the notes already written | the metadata key `weforge.item.applied`, a JSON array of such digests (Decision 9) |
| when it was last taken up | the metadata key `weforge.item.taken_at`, the command's clock |
| on whom it waits | the metadata key `weforge.item.waiting_on`, a pointer or `party:<name>` |
| since when it stands as it does | the metadata key `weforge.item.since`, the command's clock at its last change of state |
| its record | the bead's comments, each opening with the act's word (Decision 7) |
| queued, in hand, waiting on another, closed | bd's `open`, `in_progress`, `blocked`, `closed` |

`bd update --metadata` merges the keys it is given into the object, so a key
that no longer holds is removed with `--unset-metadata`: leaving a wait removes
`weforge.item.waiting_on`. Reason: each field is one bd already keeps and
lists, so the order and the list need no second reading, and `due_at` is the
field the pack's programs already read as a due time.

**6. Pointers.** A pointer is a string of one of these forms, each copied from
a tool's output: `bead:<id>` and `mail:<id>` (a bead or a mail of the city's or
a rig's store), `file:<absolute path>@<sha256>` (the command reads the file
and writes the digest itself when given `file:<path>` alone), `patch:<id>`,
`change:<slug>` and `session:<name>`. There is no pointer into the operator's
own record: a private item's handle is its title, by which that record finds
it. Reason: exact identity, with the version a file had,
is what the spec asks of a pointer, and the kind says what take-up can open.

**7. The record's words.** The command writes each line itself, opening with
its act's word: `captured`, `arrived`, `note`, `taken up`, `set down`,
`waiting on <pointer>`, `changed`, `closed`, `left in hand by a session that
ended`. A line of an item that is not private carries the liaison's text after
a colon; a private item's carries the word alone. bd stamps each comment's
time, so no line carries a time. Reason: the stamp is the store's, and a time
the session wrote would be the error the spec's fourth point removes.

**8. A private item.** Captured with `--private`, its title is its handle,
which must be one word of 1 to 32 characters of `a-z`, `0-9` and `-`, coined
for the item. Every free text and every pointer is refused (exit 3) before
anything is written or printed: `--points`, `--line`, a note's text, a party it
waits on (it waits by the bare `set-down --waiting`), a change that adds a
pointer, and a close reason. A `--key` is allowed, since only its digest is
stored.
Reason: the spec's "An item whose subject is private", for every act.

**9. Safe to run again.** Every write is done under the store's lock
(Decision 1). Capture takes `--key <k>`, the identity of the arrival it records
(a mail's or a bead's id, copied from a tool's output), and without one uses
its title and its sorted pointers; the stored key is the first 12 hex
characters of that text's SHA-256. Before it creates, it lists the items of
every status with that key (`bd list --json -n 0 --metadata-field
weforge.item.key=<digest> --status all`) and answers the item found, closed or
not, without a second create. Every other act is one record line and one
change of fields or state, written in that order: the line first, then the
fields. A run that finds its own line already newest on the item (`bd comments
<id> --json`) writes no second line and goes on to the fields, so a run cut off
between the two is finished by the next; a run that finds both done writes
nothing. A note or an arrival may carry `--key <k>`, whose digest the act adds
to `weforge.item.applied` after its line; a run whose key is there writes
nothing, so two arrivals with the same words, a private item's bare
`arrived` among them, are two lines when their keys differ. Reason: the act is keyed by the thing it records, so a
replay after a lost answer finds its own effect (library record, 1, 4); a
durable record does not remove the gap between an act and its record, so the
acts themselves are safe to repeat (library record, 5).

### The command

**10. The acts.** `weforge-item <act>`, run as `gc weforge-method item <act>`.
Every act takes `--city` (default `GC_CITY`). Output is lines of the form
`<field>: <value>`; exit 0 done, 1 a call failed (nothing written where it
failed before its write), 2 invalid arguments, 3 refused by a rule, with the
rule on standard error.

| Act | Form | Answer |
| --- | --- | --- |
| `init` | `item init` | `store: <path>` |
| `capture` | `item capture --title <t> --to operator\|liaison [--priority <0-4>] [--due <time>] [--points <pointer>]... [--key <k>] [--private] [--line <text>]` | `item: <id>`, with ` existing` where the key found one |
| `take-up` | `item take-up <id>` | the record whole, then each pointer opened (Decision 11) |
| `note` | `item note <id> [--key <k>] <text>` or `item note <id> [--key <k>] --arrived [<text>]` | `noted: <id>` |
| `change` | `item change <id> [--add <pointer>]... [--remove <pointer>]... [--priority <n>] [--due <time> \| --no-due] [--to operator\|liaison] [--requeue]` | `changed: <id>` |
| `set-down` | `item set-down <id> (--queued \| --waiting-on <pointer or party:<name>> \| --waiting) [--line <text>]`; `--waiting` bare only for a private item | `set down: <id> <state>` |
| `close` | `item close <id> --reason <text>` (a private item: `item close <id>`) | `closed: <id>` |
| `list` | `item list` | Decision 12 |
| `start` | `item start` | each item returned, then the list |
| `boundary` | `item boundary` | exit 0 with nothing in hand and the store read; exit 1 naming what is in hand or that the store could not be read |
| `status` | `weforge-item status`, the prompt hook | Decision 13 |
| `session` | `weforge-item session`, the start hook | nothing |
| `backup` | `item backup`, the order | `backup: synced` or `backup: skipped <why>` |

`take-up` refuses (exit 3, naming the item in hand) where another item that
comes to the same party is in hand, and `change --to` refuses to move an item
in hand to a party that already has one, so that at most one of the
operator's and one of the liaison's own are in hand; both are checked under
the store's lock. `capture --due` and `change --due` take a UTC time in the
form `YYYY-MM-DDTHH:MM:SSZ`, the form `crate::clock::Utc::parse` reads, and
refuse any other. The `fresh-start` skill's one line
is `gc weforge-method item boundary && gc runtime request-restart`.

**11. What take-up opens.** It prints the item's fields and its record whole
(`bd comments <id> --json`, since `bd show --json` gives only a count of
comments), then, for each pointer: a `bead:` its `bd show <id> --json` and its
`bd comments <id> --json`, for the store `crate::workflow::rig_of` names from
`crate::rigs::listing_or` (with a bounded `gc --city <city> rig list --json`
as its fallback), through `crate::rigs::bd_direct` where the city's files name
the store and `gc --city <city> bd ...` otherwise, matching each answer to its
pointer by exact id; a `mail:` `gc --city <city> mail peek <id>`, which marks
nothing read; a `file:` its path, the recorded digest, the digest now, and `changed` or
`unchanged`; any other pointer `not opened: <pointer>`. It then prints the
deadline that governs (Decision 12) and records the take-up in the load
(Decision 13). A pointer it could not read is `not read: <pointer>: <why>`, and
the take-up still puts the item in hand. A private item prints its handle and
state and the line `the matter is in the operator's own record under this
handle`. Reason: the spec's "The item command" and "The check is the take-up".

**12. The list and the deadline.** The deadline of an item is its own
`due_at` where it has one, and otherwise the earliest of each pointed bead's
`due_at` and `weforge.escalation.deadline`, read at the list and the take-up.
An item holds a due time of its own only where nothing it points at holds one:
`capture --due` and `change --due` refuse (exit 3, naming the bead) where a
pointed bead holds a deadline, and `change --add` of such a bead to an item
with a due time of its own refuses until `--no-due` clears it. `list` prints,
one line per item: in hand; then queued, the overdue and those due within 24
hours first by deadline, then the rest by priority and then age (oldest
first); then waiting, each with on whom and for how long since
`weforge.item.since`. A waiting item whose `waiting_on` is a bead now closed is
marked `its wait has ended` and listed among the queued, by the same order.
Each line gives the id, the title, whom it comes to, the priority, the
deadline and the state, and nothing of the record. The item that comes to the
operator whose `weforge.item.taken_at` is newest is marked `last in hand`. The list ends
with the load's line. A pointed bead that could not be read is named, and the
deadline of its item said to be unread. Reason: the spec's "The item command";
the library holds no book on the order of a personal queue, so this order rests
on the spec and the design's own judgment, with waiting items kept apart as
in-flight work is kept apart in a work queue (library record, 3).

**13. The load and the status line.** The load is `<store root>/load.json`:
`{"session": <the provider's session_id>, "began": <time>, "compactions": <n>,
"taken": [<ids>]}`. The start hook (`weforge-item session`, Claude Code's
`SessionStart`) reads its JSON input: `source` `startup` or `clear` writes a
new load with `began` from the command's clock; `compact` adds one to
`compactions` where `session` matches; `resume` changes nothing where it
matches and writes a new load where it does not. `take-up` adds the item's id
to `taken` where absent. The status line (`weforge-item status`, Claude Code's
`UserPromptSubmit`) prints one line in the liaison's session, `GC_ALIAS` being
`liaison`, and nothing elsewhere or where the store does not exist:

```text
items: in hand <title> (operator), <title> (own) | queued <n> | waiting <n> | due: <title> <time>, <title> <time>, <title> <time>, +<n> more | load: since <time>, <n> taken up, <n> compacted
```

`in hand: none` where none is. The due part names at most three, by deadline,
of the open items whose deadline is within 24 hours or past. Where the store
cannot be read the line says `items: could not be read`; where a pointed
deadline cannot be read the due part ends `deadlines unread for <n>`; where the
load is absent, unreadable or of another session it says `load: unread`. One
deadline of 3 seconds bounds the whole status act, from reading its input to
printing, and the hooks' timeout is 10, so the harness does not cut it; where
it is cut all the same, Claude Code shows nothing for that prompt and the next
prompt prints the line again. On this path the act reads no comments and makes
no `gc` call: it reads the items with one `bd list`, the pointed deadlines only
through `crate::rigs::bd_direct` (a store the city's files do not name gives
`deadlines unread`), and the load from its file. Both hooks go in
`overlay/per-provider/claude/.claude/settings.json`. The status line and the
load are given for Claude Code alone in this change: the liaison has run on
it alone (fact 6), and the pack's liaison template names no provider. A city
that runs its liaison on Codex or Antigravity has no status line and no load,
and its liaison reads `item list` when it would know them; ADR 0044 records
the gap, and the change that moves the liaison to another harness gives that
harness the two hooks. Reason: the spec's "The status line", read
from the evidence the provider gives, since the session cannot read its own
load.

### The sweep and the texts

**14. Tests of the texts.** The spec's "Tests" asks that the texts be held by
the phrases they must and must not hold. The operator's decision of 2026-11-19
forbids a new test that asserts a phrase of a prompt or a skill, and the spec
does not say it sets that decision aside. So the assertions in
`tests/skills.rs` and `tests/liaison.rs` that require the note are removed and
none is written in their place; those on the alias guard, the notebook's pass
and the commands' names stay, with the act each guard precedes changed from
the note's mail to the act the skill now does (Task 1.8 names each edit); the new skill is held by the machinery tests the
repository already runs over every skill; and the texts are held by Review
Focus 6 and by part 3's search of the delivered texts for the note. Reason: the
narrower, standing decision governs where the later text did not take it up;
the liaison as envoy, or the operator, may say otherwise at this plan's
approval.

**15. The sweep's case.** `item_due` in `src/wake.rs` reads the store through
`crate::item` with the case's own budget, takes each item `open` or `blocked`
whose own `due_at` has passed, and mails the liaison where
`crate::standing::running(sessions, "liaison")` finds one, the Mayor where not,
by `mail_to` with the case `item-due`, the identity `<id> <due_at>`, the
subject `liaison: an item came due`, and the body `An item of the liaison's
came due at <due_at>: <title>.` and a second line `Read gc weforge-method item
list.` Where the store does not exist the case does nothing. Reason: the spec's
"An item's own due time opens a turn"; the key holds the due time, so a new due
time is mailed again at it, and an open mail suppresses a repeat as the dated
case's does.

**16. Names.** The skill is `skills/items/SKILL.md`, named `items`
(`weforge-method.items` in a session). The order is `orders/item-backup.toml`.
The ADR is `0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md`.

**17. The spec's two headings.** The spec's `## The goal` and `## Not this
change's` were renamed `## Intent` and `## Non-goals` with this plan, their
text unchanged, since `derive` reads a spec's Intent and Non-goals by those
headings. Nothing of it is left to a task.

## Parts, in order

### Part 1: weforge-method, the items and the liaison's texts

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 1.1 to 1.9 in that order. The part gives the pack the
program `weforge-item` and its library: the liaison's store and its making, the
acts on items, the list and its order, the session's load, the status line and
the start hook, the store's backup and its order, and the sweep's case for an
item's due time; then the liaison's prompt section and skills, the Mayor's
text, the departures, and the ADR. It is inert in a city until `item init` is
run there (Decision 3): with no store, no hook prints and no case or order
acts. The liaison is restarted once, at this part's delivery, onto the whole
mechanism.

**Requirements**

1. `weforge-item`, run also as `gc weforge-method item`, makes the liaison's
   store at `<city>/.gc/weforge-liaison/.beads` with prefix `lia`, once and
   without registering it anywhere, and reaches it alone.
2. Capture, note, change, set down and close write an item's fields, state and
   record as Decisions 5 to 8 give them, each safe to run again (Decision 9),
   and a private item holds only what the spec allows it after every act.
3. Take-up puts one item in hand per party, prints its record whole, opens what
   the city's and the rigs' stores hold that it points at, reports a changed
   file, names each thing it did not open, and reads the deadline from what it
   points at.
4. The list orders the open items as Decision 12 gives; a start returns every
   item left in hand to queued with its line; the boundary check passes only
   with nothing in hand and the store read.
5. The status line prints in the liaison's session alone, at each prompt, the
   counts, what is in hand, at most three titles due and the session's load,
   names what it could not read, and the start hook keeps the load.
6. The store is backed up every six hours under the dog's lock into the city's
   `.dolt-backup`.
7. The sweep mails the liaison, or the Mayor where no liaison runs, once when a
   queued or waiting item's own due time comes; no other program or case of
   the pack reads the store.
8. The liaison's prompt gains its section on items and fresh starts and loses
   the note; `leave-note`, `fresh-start` and the notebook's skill change as
   the spec says; the `items` skill gives the command's use; the Mayor's text
   and the departures say the same.
9. ADR 0044 records the decision and amends ADRs 0029, 0033 and 0037; the
   README, the skills' index, the roadmap and the sweep's order describe what
   is.

#### Task 1.1: the program, the store's place and `init`

**Covers:** 1

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `src/item/mod.rs`, `src/item/store.rs`, `src/bin/item.rs`, `commands/item/run.sh`, `commands/item/help.md`, `tests/item.rs`
- Modify: `src/lib.rs`, `Cargo.toml`, `README.md` and `docs/delivery.md` (where each names the programs the package installs, and their count)

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-14-liaison-discipline.md` on `main`); they
bind this task.

`src/item/store.rs` defines `crate::item::store::Store` with `Store::at(city: &Path) -> Store`
(root `<city>/.gc/weforge-liaison`), `Store::exists(&self) -> bool` (its
`.beads` directory exists), `PREFIX = "lia"`, and `Store::bd(&self, env, args,
bound) -> Result<Value, String>`, which removes `BEADS_DB` and `BD_DB` from a
copy of `env` and calls `crate::rigs::bd_json(&self.root, ...)`; a second
`Store::bd_plain` runs bd for a call whose answer is not JSON (as `init`'s),
through `crate::process::run_bounded` with the same environment. `init` is
`Store::init(&self, city, env)`: refuse with `ItemError::Refused` where
`<city>/.beads/routes.jsonl` lists the prefix `lia`; create the root; run `bd
init --prefix lia --proxied-server --non-interactive --skip-agents --skip-hooks
--init-if-missing --quiet` in it with a 120-second bound (Decisions 1, 2). It
calls no `gc`. `Store::lock(&self) -> Result<StoreLock, ItemError>` takes
Decision 1's lock, held until the guard drops.

`src/item/mod.rs` holds `ItemError::{Usage, Refused, Failed, NoStore}` with the
exit codes 2, 3, 1 and 3, and `pub mod store;`. `src/bin/item.rs` parses the
acts of Decision 10 with clap (each act not built in this task answers that it
is not built yet, exit 1, and the form parses), `--city` defaulting to
`GC_CITY`, and prints `store: <path>` for `init`. Add the `[[bin]]`
`weforge-item` to `Cargo.toml`, `pub mod item;` to `src/lib.rs`, and
`commands/item/run.sh` (`exec weforge-item "$@"`, mode 0755) with
`commands/item/help.md` giving every act's form, answer and exit codes in the
style of `commands/derive/help.md`. Add `weforge-item` where `README.md` and
`docs/delivery.md` name the programs the package installs, and their count,
which `tests/pack.rs`'s `the_documents_name_every_program_the_package_installs`
holds.

Tests in `tests/item.rs`, with a harness after `tests/capacity_meter.rs`'s
linking the test double as `bd` and `gc`: `init_makes_the_store_with_its_own_prefix`
(the double's call log shows exactly the `bd init` above, run in
`<city>/.gc/weforge-liaison`, with `BEADS_DIR` naming its `.beads`);
`init_calls_no_gc_and_writes_no_route` (no `gc` call; `routes.jsonl`
unchanged byte for byte); `init_refuses_a_prefix_the_city_routes`
(exit 3); `an_act_without_the_store_says_so` (exit 3, no bd call);
`every_act_has_a_help_entry` (each subcommand of the clap command appears in
the help file as a form `item <act>` inside a code span, and each such form in
the help names a subcommand the parser has; the forms are read, not the prose);
`the_lock_is_exclusive` (a second `Store::lock` from another process waits and
then fails, exit 1); and `tests/pack.rs`'s existing test of the installed
programs passing with the new program named.

Verify: `cargo test --test item --test pack`, clippy, fmt.

Commit: `Add weforge-item, the liaison's items command, with the store's place and init`.

- [ ] **Step 1: write the tests**; expected: `item` fails to build.
- [ ] **Step 2: write the module, the store, the program and the command.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: capture, note, change and close

**Covers:** 2

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `src/item/bead.rs`, `src/item/acts.rs`
- Modify: `src/item/mod.rs`, `src/bin/item.rs`, `commands/item/help.md`, `tests/item.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.

`src/item/bead.rs` gives `Item` read from a bead's JSON (`bd show <id> --json`,
the first element) with the fields of Decision 5, `Pointer` parsed and printed
in Decision 6's forms (a `file:` pointer without a digest has its digest
computed from the file's bytes at capture or change; a path that cannot be read
is refused, exit 3), and `State::{Queued, InHand, Waiting, Closed}` from bd's
statuses. `src/item/acts.rs` gives `capture`, `note`, `change` and `close` as
Decisions 7 to 9 give them, each under the store's lock: each reads the clock
with `crate::clock::now(env)` for `weforge.item.since`, adds the act's line by
`bd comment` first, then sets its fields with `bd update --metadata` (and
`--unset-metadata` for a key that no longer holds), finishing a run cut off
between the two (Decision 9). Capture refuses a title over 80 characters, a `--due` that is not
RFC 3339, and for `--private` every field Decision 8 forbids. Capture's key
lookup runs before its create (Decision 9). `note --arrived` writes `arrived`
with its text, or `arrived` alone on a private item. A close of a closed item
answers `closed: <id>` and writes nothing.

Tests in `tests/item.rs`, each running the real `bd` against a store the test
makes (Global Constraints) and `#[ignore = "runs bd"]`:
`capture_writes_each_field_where_decision_5_puts_it`;
`capture_with_a_key_twice_makes_one_item`;
`capture_without_a_key_twice_makes_one_item` (same title and pointers);
`a_file_pointer_carries_its_digest`;
`a_note_run_twice_writes_one_line`;
`two_arrivals_with_different_keys_are_two_lines` (a private item's bare
`arrived` twice, with two keys);
`a_run_cut_off_after_its_line_is_finished_by_the_next` (the line written by
hand with `bd comment`, the fields not: the act run once adds no second line
and sets the fields);
`a_capture_after_its_item_closed_answers_the_closed_item`;
`every_act_stamps_since_from_the_injected_clock` (capture, note, change,
close, each under a different `WEFORGE_NOW`);
`a_due_time_beside_a_pointed_deadline_is_refused` (the test double as `gc`
answering a pointed bead with a `due_at`);
`close_needs_a_reason_and_deletes_nothing` (the bead stays, closed, with its
reason);
`a_private_item_holds_only_its_handle_and_state_after_every_act` (capture,
`note --arrived`, change of priority, close: the stored bead has no
`weforge.item.points`, no `weforge.item.waiting_on`, no close reason beyond
`closed`, and every comment is one bare word of Decision 7);
`a_private_item_refuses_every_free_text_and_pointer` (`--points`, `--line`, a
note's text, a close reason, a title that is not one word: exit 3 each,
nothing written, and the refused text absent from standard output and
error); and, with the test double as `bd` in answers mode,
`a_failed_create_changes_nothing` (the key lookup answers none, the create
exits 1: exit 1, and no comment or update was called).

Verify: `cargo test --test item -- --include-ignored`, clippy, fmt.

Commit: `Capture, note, change and close the liaison's items, each safe to run again`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write the item, the pointers and the four acts.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: take up and set down

**Covers:** 3

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `src/item/open.rs`, `src/item/load.rs`
- Modify: `src/item/acts.rs`, `src/item/mod.rs`, `src/bin/item.rs`, `tests/item.rs`, `tests/fixtures/item/` (canned `gc bd show` answers)

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.

`take_up`, under the store's lock, refuses where another item to the same
party is `in_progress` (Decision 10), writes `taken up` once, sets the item
`in_progress` with `weforge.item.taken_at`, adds the id to the load's `taken` where a load exists
(the load's file and type are Task 1.5's; this task writes the id through a
`Load::take(&mut self, id)` it defines in `src/item/load.rs` with the file's
shape of Decision 13), and prints what Decision 11 gives. `src/item/open.rs`
opens the pointers: beads and mails grouped by the store
`crate::workflow::rig_of` names from `crate::rigs::listing(city)`, one `bd show
<ids...> --json` per store and one `bd comments <id> --json` per bead, through
`crate::rigs::bd_direct`, else `gc --city <city> bd [--rig <rig>] ...`, the
answers matched to the pointers by exact id, all within the act's bound of 20
seconds; mails by `gc --city <city> mail peek <id>`; files by digest; anything
else `not opened`. It also
gives `deadline(item, opened) -> Deadline::{At(Utc), None, Unread}` by Decision
12, which Task 1.4 and Task 1.5 use. `set_down` writes `open` with `set down`
or `blocked` with `waiting on <pointer>` and the `weforge.item.waiting_on`
metadata, and the line; a private item's set-down is `--queued` or the bare
`--waiting`, which writes `blocked` and the word `waiting`. Leaving a wait
removes `weforge.item.waiting_on` with `--unset-metadata`.

Tests in `tests/item.rs` (real `bd` for the item store, the test double linked
as `gc` for the pointed beads, `#[ignore = "runs bd"]`):
`take_up_prints_the_record_whole_and_each_bead_pointed_at`;
`take_up_names_each_pointer_it_did_not_open`;
`take_up_reports_a_changed_file` (the file rewritten after capture: `changed`);
`take_up_reads_the_deadline_from_the_bead_pointed_at` (a `due_at` on one, a
`weforge.escalation.deadline` on another, the earlier governs);
`one_item_of_each_party_in_hand` (a second operator's item refused naming the
first; a liaison's item taken up beside it);
`two_take_ups_at_once_put_one_item_in_hand` (two processes take up two
different queued items of the operator's at once: one succeeds, one is
refused);
`change_to_refuses_a_second_item_in_hand_for_a_party`;
`a_mail_pointer_is_peeked_not_read` (the double's log shows `mail peek`);
`take_up_twice_writes_one_line`;
`set_down_waiting_records_on_whom_and_since_when`;
`a_pointed_bead_that_cannot_be_read_is_named_and_the_item_still_taken_up`.

Verify: `cargo test --test item -- --include-ignored`, clippy, fmt.

Commit: `Take up a liaison's item by opening what it points at, and set it down`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write take-up, the opening of pointers, the deadline and set-down.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.4: the list, the start and the boundary

**Covers:** 4

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `src/item/list.rs`
- Modify: `src/item/acts.rs`, `src/item/mod.rs`, `src/bin/item.rs`, `tests/item.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.

`src/item/list.rs` reads every open item (`bd list --json -n 0 --status
open,in_progress,blocked`), the deadlines through Task 1.3's `deadline`, the
waited-on beads' statuses through Task 1.3's opening, and orders and prints
them as Decision 12 gives, ending with the load's line (Task 1.5 gives the
line; until then this task prints `load: unread`). The order is a pure
function `order(items, deadlines, ended_waits, now) -> Vec<Row>` so it is
tested without bd. `last in hand` is read from `weforge.item.taken_at`, so the list reads no
comments. `start`, under the store's lock, returns each `in_progress` item to `open` with the
line `left in hand by a session that ended`, prints `returned: <id>` for each,
then the list. `boundary` exits 0 where the list was read and nothing is in
hand, and 1 naming the item in hand or saying that the store could not be read.

Tests: unit tests of `order` in `src/item/list.rs` (overdue and due within a
day first by deadline; then priority, then age; waiting apart with how long;
an ended wait among the queued; `last in hand` on the right item), and in
`tests/item.rs` (`#[ignore = "runs bd"]`):
`start_with_nothing_queued_takes_up_nothing`;
`start_with_only_waiting_items_lists_an_ended_wait_among_the_queued`;
`start_returns_each_item_left_in_hand_with_its_line` (one and two left);
`start_with_an_unreadable_store_changes_nothing` (exit 1);
`the_list_prints_nothing_of_a_record`;
`boundary_fails_while_an_item_is_in_hand_or_the_store_is_unreadable`.

Verify: `cargo test --test item -- --include-ignored`, `cargo test --lib item`, clippy, fmt.

Commit: `List the liaison's items in their order, and return what a start finds in hand`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write the order, the list, the start and the boundary.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.5: the load, the status line and the hooks

**Covers:** 5

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `src/item/status.rs`
- Modify: `src/item/mod.rs`, `src/item/load.rs`, `src/item/list.rs`, `src/bin/item.rs`, `overlay/per-provider/claude/.claude/settings.json`, `tests/item.rs`, `tests/pack.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.

`src/item/load.rs` reads and writes `load.json` beside the store's `.beads`
(under the store's lock, written to a temporary file and renamed), and applies a `SessionStart` input as
Decision 13 gives. `weforge-item session` reads standard input as JSON, does
nothing and prints nothing where `GC_ALIAS` is not `liaison` or the store does
not exist, and exits 0 in every case where the input cannot be read, so that a
start is never stopped by it. `src/item/status.rs` builds the line of Decision
13 from one `bd list` and the load, under one 3-second deadline for the whole
act, reading standard input within it (a read that runs out is unread, and an
input not read in time leaves the load unread); it reads no comments and calls
no `gc`; `weforge-item status` reads the
prompt hook's JSON for `session_id`, prints the line where `GC_ALIAS` is
`liaison` and the store exists, nothing otherwise, and exits 0 in every case.
The list's last line (Task 1.4, in `src/item/list.rs`) becomes the load's
part of this line.

Add to the overlay's settings, beside the existing hooks:
`"SessionStart"`: `{ "type": "command", "command": "weforge-item session",
"timeout": 10 }` in the existing entry's `hooks`; and `"UserPromptSubmit"`: `[ {
"hooks": [ { "type": "command", "command": "weforge-item status", "timeout":
10 } ] } ]`.

Tests (`tests/item.rs`, `#[ignore = "runs bd"]` where they read a store):
`status_prints_in_the_liaison_s_session_alone` (no output with `GC_ALIAS`
`mayor` or a hand's alias, or without the store);
`status_names_at_most_three_due_titles_and_counts_the_rest`;
`status_prints_nothing_of_another_item_s_record`;
`an_unreadable_store_reads_as_unread_not_as_empty` (the line says `items: could
not be read`, no count);
`an_unreadable_load_reads_as_unread`;
`a_new_session_starts_a_new_load` (startup, then a take-up, then compact, then
a startup of another session id: the counts reset);
`the_start_hook_prints_nothing_in_any_session`;
`a_hung_bd_leaves_the_prompt_within_its_deadline` (the test double as `bd`
sleeping past the deadline: the act exits 0 within 4 seconds and says the
items could not be read); and in `tests/pack.rs`, the existing
`the_claude_overlay_registers_the_policy_doors_with_one_command` changed to
hold the policy's doors as before and the item hooks beside them (five
events; `SessionStart` with the policy's command and `weforge-item session`;
`UserPromptSubmit` with `weforge-item status`; each with a timeout).

Verify: `cargo test --test item --test pack -- --include-ignored`, clippy,
fmt.

Commit: `Show the liaison its items and its load at each prompt`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write the load, the status line, the two hooks and the overlay's entries.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.6: the store's backup and its order

**Covers:** 6

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `src/item/backup.rs`, `orders/item-backup.toml`
- Modify: `src/item/mod.rs`, `src/bin/item.rs`, `tests/item.rs`, `tests/order.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.

`src/item/backup.rs` does Decision 4: where the store does not exist it prints
`backup: skipped no store` and exits 0; otherwise it opens the lock file
(creating its directory) and takes an exclusive `flock` through `libc`,
retrying for up to 5 seconds, and where it stays held prints `backup: skipped
the dog's backup holds its lock` and declares the run skipped through
`crate::outcome` where `GC_ORDER_OUTCOME_FILE` is set; under the lock it runs
`bd backup status --json`, and where its `.dolt.configured` is not true (the
field the dog's script reads) creates `<city>/.dolt-backup/lia` and runs `bd
backup init file://<city>/.dolt-backup/lia --json`, then `bd backup sync`, each
through `Store::bd`/`Store::bd_plain`, all under one deadline of 240 seconds
from the act's start, and prints `backup: synced`. A failure exits 1 with the failing call named. `orders/item-backup.toml`
is in the form of `orders/bridge.toml`: `scope = "city"`, `no_work_gate =
true`, `trigger = "cooldown"`, `interval = "6h"`, `timeout = "5m"`, `exec = 'weforge-item
backup'`, with a header comment giving the order's reason in the style of
`orders/wake-sweep.toml`'s.

Tests (`tests/item.rs`, the test double as `bd`): `backup_without_a_store_skips`;
`backup_skips_while_the_dog_holds_its_lock` (the test holds the lock file);
`backup_makes_its_destination_once_and_syncs` (a status answer whose
`.dolt.configured` is false, then one where it is true: the directory made and
`init` called once over two runs);
`a_failed_sync_exits_one_naming_it`; and in `tests/order.rs`,
`the_item_backup_order_runs_on_a_six_hour_cooldown`, in the form of
`the_order_runs_the_bridge_on_a_cooldown`.

Verify: `cargo test --test item --test order`, clippy, fmt.

Commit: `Back up the liaison's store beside the city's, under the dog's lock`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write the backup act and the order.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.7: the sweep's case, and the store kept from the city's work

**Covers:** 7

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Modify: `src/wake.rs`, `src/item/mod.rs` (a read of due items for the sweep), `orders/wake-sweep.toml` (its description), `tests/wake.rs`, `tests/capacity_card.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.

Add the case of Decision 15 to the sweep beside `dated` in `src/wake.rs`, with
its own budget as every case has, registered where the cases are run, reading
through a function `crate::item::due(city, env, now, bound) ->
Result<Option<Vec<Due>>, String>` (`None` where the store does not exist; each
`Due` its id, title and `due_at`). No other case and no other program reads
the store. Extend `orders/wake-sweep.toml`'s header comment by one clause: the
sweep also mails the liaison once when an item of its own store comes due, the
Mayor where no liaison runs.

Tests in `tests/wake.rs`, with its existing harness and the test double: the
case mails the liaison for a queued and for a waiting item whose due time has
passed, with the key of Decision 15; no mail for an item in hand, a closed one
or one not yet due; the Mayor where the session list shows no liaison; no
second mail over two runs while the first is open; nothing where the store
does not exist; and **isolation**: with a store holding items of every state,
some due, every other case's mail and calls are those of the same run without
the store, and in particular `dated` mails the Mayor nothing for an item while,
as the positive control, it still mails the Mayor for a dated check of the
city's in the same run. In
`tests/capacity_card.rs`, the card's output and call log with such a store in
the fixture city are those without it. (Gas City's hook and claim read only a
session's scope and the routes, which no act writes, as Task 1.1's
`init_calls_no_gc_and_writes_no_route` holds; part 3 checks the live hook.)

Verify: `cargo test --test wake --test capacity_card`, clippy, fmt.

Commit: `Call the liaison when one of its items comes due`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write the case and the read it uses.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.8: the liaison's prompt and skills

**Covers:** 8

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `skills/items/SKILL.md`
- Modify: `agents/liaison/prompt.template.md`, `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `skills/notebook/SKILL.md`, `skills/README.md`, `tests/skills.rs`, `tests/liaison.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.
Load `weforge-method.documentation` and write in the style of the texts you
change. The spec's passages are the source; nothing is added that they do not
give.

In `agents/liaison/prompt.template.md`: remove what the spec's "What changes in
the texts", "What goes" lists for this file (the passage `**The note at each
pause.**`, the last row of `## What you keep`'s table, the sentence that the
two commands are the operator's to call, the reading of the note and the
writing of a first note at a start with the first line about a session that
left nothing, and in `## Your mail` the wait for the note to be current before
a delivery or a planned restart). Add one section, `## Your items`, placed
after `## What you keep`, holding: the logic (the spec's "The logic", in two
paragraphs, and its limits from "What the mechanism does not do" in one); the
five passages of the spec's "Working with items" (Capture; The check is the
take-up; With the operator, with the order; The liaison's own work; The record
at the end of a turn), each with its reason; the passage on fresh starts from
the spec's "Fresh starts", with the exception for the liaison's own restart
under `## What is not yours`'s rule on a session's start, and the charter's
line; what a start does, from the spec's "A start"; and one sentence that the
liaison's items are not the plan, so the rule that the Mayor files work does
not reach them. Name the command as `gc weforge-method item` and send its use
to `weforge-method.items`. In `## Your mail`, put in place of the removed wait
the spec's "Before a delivery or a planned restart". In `## What you keep`'s
table add a row: what is in motion goes in an item of the liaison's store, by
`weforge-method.items`, since a later start takes it up from there.

`skills/items/SKILL.md`, name `items`: when to use it (in the liaison's
session, for each act on an item); the guard on `$GC_ALIAS` as `leave-note`
has it; each act's form from Decision 10 with when the prompt calls for it;
pointers by Decision 6; a private item by Decision 8; what take-up prints and
that the liaison opens what it names as not opened; the exit codes and what to
do on each (a failed act run again before the turn ends; the operator told
where the store cannot be reached).

`skills/leave-note/SKILL.md`: remove `## Keeping the note`, `## When the note
stands`, the file that holds the note's id and every sentence of the
introduction and of step 4 that refers to them; step 4 becomes the look over
the conversation for anything in motion that is not yet an item, which it
captures; marking handled mail read comes last, as the spec's "What stays,
changed" says. `skills/fresh-start/SKILL.md`: the liaison's to take, and the
operator's to call; its one line is Decision 10's; what a start does now; no
note. `skills/notebook/SKILL.md`: only where it names the leave-note as the
place for what is in motion, and where it orders the reading at a start (the
index, then the list). `skills/README.md`: the `items` row, and the
leave-note and fresh-start rows as they now are.

Tests (Decision 14), each edit named:

- `tests/skills.rs`: remove `leave_note_writes_a_mail_to_itself_and_restarts_nothing`'s
  phrases of the note (keep its check that leave-note restarts nothing),
  `the_note_is_kept_by_its_id`, `fresh_start_reads_the_note_by_its_id` and
  `fresh_start_requests_a_restart_and_writes_nothing`'s requirement of the
  note. In `both_commands_are_the_liaison_s_alone`, the act leave-note's guard
  precedes becomes `gc weforge-method item capture`, and fresh-start's stays
  `gc runtime request-restart`. In `leave_note_makes_the_pass_after_its_first_step`,
  the position of `gc mail send liaison` becomes the position of `gc
  weforge-method item capture` (the pass still comes after step 1 and before
  the capture); its phrase list loses `After a first start` only if the
  notebook's pass no longer says it, and keeps the rest.
- `tests/liaison.rs`: remove `the_start_reads_the_index_before_the_note`,
  `the_liaison_keeps_its_note_at_each_pause`,
  `a_start_reads_its_note_and_writes_its_own` and
  `the_liaison_answers_the_mayor_once_its_note_is_current`; in
  `the_liaison_keeps_one_notebook_of_its_own`, drop `the leave-note` from the
  phrases it requires. `the_prompt_names_its_commands_tool_and_standing_bead`
  stays as it is: the prompt still names both commands and keeps the passage
  on a mail titled `context cycle`, to which it adds that the item in hand is
  taken up again (the spec's "The check is the take-up", after a compaction).
- New, a test of machinery: `fresh_start_s_line_restarts_only_at_a_boundary`
  in `tests/skills.rs` takes the one fenced `bash` block of
  `skills/fresh-start/SKILL.md`, runs it with `sh -c` and the test double
  linked as `gc` (answers mode) and a stub `weforge-item` reached through `gc
  weforge-method item`, and holds that `gc runtime request-restart` is called
  when the boundary exits 0 and not when it exits 1 for an item in hand or for
  an unreadable store.

Verify: `cargo test --test skills --test liaison --test prompt`, clippy, fmt.

Commit: `Give the liaison its items and its fresh starts, and remove its note`.

- [ ] **Step 1: remove the tests that require the note**; expected: the remaining tests pass before the texts change.
- [ ] **Step 2: write the prompt's section and the skills' changes.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.9: the Mayor's text, the departures, the ADR and the documents

**Covers:** 8, 9

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `docs/adr/0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md`
- Modify: `template-fragments/weforge-method-mayor.template.md`, `docs/upstream/departures.md`, `docs/adr/0029-*.md`, `docs/adr/0033-*.md`, `docs/adr/0037-*.md`, `README.md`, `docs/roadmap.md`

**Brief:**

Read first this plan's Global Constraints and Decisions; they bind this task.
Load `weforge-method.documentation`.

`template-fragments/weforge-method-mayor.template.md`, the passage on a
delivery that changes a standing session's launch configuration: in place of
going ahead when the liaison answers that its note is current, the Mayor goes
ahead on the liaison's answer that it has set down the item in hand, as the
spec's "Before a delivery or a planned restart" gives; the broadcast is as it
was. `docs/upstream/departures.md`: the row on the liaison's note becomes the
row on what still departs, the liaison's fresh start as a command of its own
taken at a boundary with no item in hand, with its reason and what would
retire it (an upstream restart that checks a session's own condition before it
asks the controller); and a line below the table, where the file lists what
the city adds, for the liaison's store and the sweep's call on an item's due
time.

ADR 0044, Proposed, in the form of the series: the context (the spec's "The
problem" and the store facts of this plan's "What the plan established"), the
decision (items are beads of a store of the liaison's own, prefix `lia`,
reached by one command and by the sweep's one case, backed up beside the
city's stores and published nowhere; the status line at each prompt; fresh
starts the liaison's at a boundary; the note removed), the consequences, and
how it stands beside ADRs 0029, 0033 and 0037. Under each of those three's
Status add `Amended 2026-12-14 by [ADR 0044](0044-...md): <what>.`: 0029, the
fresh start is the liaison's to take and the leave-note writes no note; 0033,
the liaison's continuity across its starts is its store; 0037, the sweep's
second dated case calls the liaison for an item's own due time. Use the next
free number at the build if 0044 has been taken.

`README.md` (its passage on the two commands and the note), `docs/roadmap.md`
(the lines on the liaison's note and commands): say what is now.

Run the repository's `Checks:` line, `nix flake check`, detached under the
heavy-run lock (Global Constraints), and read the log's end.

Verify: `cargo test`, clippy, fmt, and `nix flake check` passing in its log.

Commit: `Record the liaison's store and its items, and say so in the Mayor's text and the documents`.

- [ ] **Step 1: write the Mayor's passage, the departures and the ADR.**
- [ ] **Step 2: amend the three ADRs and the documents.**
- [ ] **Step 3: run the tests, clippy, fmt and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: weforge-infra, the store held still for Babbie's archive

Repository weforge-infra, rig `weforge-infra`. Built by the dispatched path:
one convoy over Task 2.1. Babbie's nightly archive holds still or leaves out
every store it reads (that repository's `docs/operations.md`, the backup
rule). The liaison's store, made by part 3, is a live Dolt directory that its
services keep rewriting and that recovery does without, since recovery
restores the store from the backup in the city's `.dolt-backup`, which the
archive already reads while the dog's lock holds it still. This part treats the
store's live directory as the archive and the volume treat each rig's.

**Requirements**

1. Babbie's local paths and the archive's exclusions hold
   `~/cities/weforge/.gc/weforge-liaison/.beads/dolt`, as they hold the city's
   and each rig's `.beads/dolt`, and the check that lists them holds it.
2. The recovery document says how the liaison's store is restored: made again
   by `gc weforge-method item init` once the city is back, then restored from
   `cities/weforge/.dolt-backup/lia`.

#### Task 2.1: the liaison's store among Babbie's live stores

**Covers:** 1, 2

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Modify: `os/guest/babbie/default.nix` (its local paths), `os/checks.nix` (`babbie-local-paths` and `babbie-backed-up`), `docs/recovery.md` (Restoring Babbie), `docs/operations.md` (where it lists the city's live stores)

**Brief:**

Read first weforge-method's plan
`docs/superpowers/plans/2026-12-14-liaison-discipline.md` (on weforge-method's
`main`): its Global Constraints bind this task where they are not about
weforge-method's own code, and "What the plan established" and Decisions 1 and
4 describe the store. The liaison's store is a Beads store of the WeForge pack
whose `.beads` directory is `/var/home/pentaxis93/cities/weforge/.gc/weforge-liaison/.beads`;
its live Dolt directory is `/var/home/pentaxis93/cities/weforge/.gc/weforge-liaison/.beads/dolt`,
and its backup, written under the dog's lock, is
`/var/home/pentaxis93/cities/weforge/.dolt-backup/lia`.

Add the live Dolt directory to Babbie's local paths in
`os/guest/babbie/default.nix`, in the place and form the city's and the rigs'
`.beads/dolt` have there, so that it is held on the local volume and left out
of the archive as they are. In `os/checks.nix`, extend `babbie-local-paths` by
the same path, and `babbie-backed-up`'s exclusions by the path and by its
`.held-locally` copy, as the city's `.beads/dolt` has both. In
`docs/recovery.md`'s section on restoring Babbie, where it recreates the
city's databases and each rig's, add the liaison's: once the city's own scope
is back and the pack's programs are installed, `weforge-item --city
<city> init` makes an empty store, and `bd backup restore
/var/home/pentaxis93/cities/weforge/.dolt-backup/lia`, run with `BEADS_DIR`
naming the store's `.beads`, restores its items into that store, which is
the only case in which a restore over the store is right, since it is then
empty; where the local volume's copy of the live directory is whole after an
in-place restore, it is put back as the others are, and no restore is run. In
`docs/operations.md`, where the archive's held and left-out stores are listed,
add it in the same words. Change nothing else: no service, lock or schedule
changes, since the dog's lock already covers the backup.

Verify: weforge-infra's own checks, as its `AGENTS.md` gives them, passing.

Commit: `Hold the liaison's store on Babbie's local volume and out of the archive`.

- [ ] **Step 1: extend the two checks**; expected: they fail.
- [ ] **Step 2: add the local path and the documents' lines.**
- [ ] **Step 3: run the checks**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: the deploy (the Mayor and the liaison, in the city)

The deploy phase, `Deploy: liaison-discipline`, after part 1 has merged. It is
not derived; its tasks are the Mayor's and the liaison's, as named, and its
record is comments on the deploy's bead, each with its time copied from `date
-u` output. Part 2's delivery is not waited for (The order).

#### Task 3.1: the pin held, the programs and the store (the Mayor)

By `docs/delivery.md`, with one addition before its step 2: the Mayor holds the
`pin` order with an override in the city's `city.toml`, `[[orders.overrides]]`
`name = "pin"`, `enabled = false`, since the pin otherwise moves within ten
minutes of the install and would restart the liaison onto the new text before
its store exists, and the old pack has no `item` command. Then: the pack's
programs installed from part 1's merge; `weforge-item --city <city> init` run
once, by the installed program and not through `gc weforge-method`, and
`weforge-item --city <city> list` answering an empty list; and a check that the
charter wording the operator adopted is in force, the city's pin of
weforge-internal being at or after the commit that delivered it (the epic's
record names it). Record each outcome on the deploy's bead, not the commands'
output.

#### Task 3.2: the old liaison's last note (the Mayor)

The Mayor mails the liaison, as its old text says, that a delivery will
restart it, and waits for its answer that its note is current. It then removes
the override that held the `pin` order, and the pin moves and restarts the
liaison onto the new text. Once the old session has ended, and not before,
since until then it may write a newer note, the Mayor reads the one line of
the liaison's `$GC_DIR/.liaison-note` and confirms with `gc --city <city> mail
peek` that the note it names can be read. That note is frozen: it is the one
the move takes. The Mayor records on the deploy's bead that the note was read
and when, not its id.

#### Task 3.3: the move of the last note's threads (the liaison)

The Mayor mails the new liaison, with `--notify`, the charge and the note's id
(mail is the one place the id may go). The liaison reads the note with `gc
mail peek <id>` and numbers its threads in their order. For each thread it
either captures an item with `--key note:<id>:<n>`, where `<n>` is the thread's
number, or records why none is made (it ended, or it is already an item). For a
thread whose subject is private it coins a handle, captures the private item
with that key, and then writes the handle into the operator's own record; run
again, the key answers the same item, so the handle is the one first coined,
and the record is written where it is still missing. When every thread is
done, the liaison writes one comment on the deploy's bead listing each thread
by its number beside the item made for it (its title, or its handle alone for
a private one) or the reason none was made, and tells the operator in one line
that the move is done. Interrupted, it resumes from the same note: the keys
make no second item.

#### Task 3.4: the checks (the Mayor)

Each with its outcome on the deploy's bead:

1. The liaison reports its status line at its next prompt, with counts that
   match `gc weforge-method item list`.
2. `gc hook --json` read for the liaison's alias, the capacity card and the
   Mayor's pipeline show no item of the liaison's store, while they show the
   city's own work as before. Gas City's hook reads only a session's scope and
   the city's routes, which nothing of this change writes, so this live read is
   the hook's check, against the city's own work as its control; a scratch
   city built to test it again would cost more than it could find.
3. `gc order run item-backup` syncs, and `<city>/.dolt-backup/lia` exists.
4. The next run of `wake-sweep` ends without a skipped item case.
5. A search of the delivered liaison's prompt and of the skills
   `leave-note`, `fresh-start`, `notebook` and `items` finds no reference to
   the note: `Keeping the note`, `.liaison-note`, `your note`, `first note`.
6. The epic's completion holds: part 1 merged and the pin moved, the liaison
   restarted on it, and every thread of the last note an item or closed, once.

The Mayor then closes the deploy's bead by the loop. The change's epic stays
open until part 2 has also closed.

## Left to the Mayor

- Whether part 2 is built beside part 1 or after it, and when Babbie is next
  deployed to carry it; part 3 does not wait for it, and the epic waits for
  it.
- The moment of part 1's delivery among the city's work, and its announcement.

## Answered from the spec's silence

- The store's place, prefix and making, its backup, and that it is published
  nowhere (Decisions 1 to 4), from the facts this plan established.
- The fields and states on a bead, the pointers' forms, the record's words and
  the length of a title (Decisions 5 to 8).
- How an act is made safe to run again: a key from the arrival it records
  (Decision 9).
- That `take-up` refuses a second item of a party in hand rather than setting
  the first down (Decision 10), since a set-down needs the liaison's line of
  where the first stands.
- How the session's start and its compactions are read (Claude Code's start
  hook and its `source`), the time the status line is allowed, and what is
  shown when the harness's hook runs out of time (Decision 13).
- That the texts are not held by phrase tests (Decision 14), since the
  operator's standing decision forbids them; the liaison as envoy, or the
  operator, may say otherwise.
- The deploy's order: the store made before the pin moves, and the move of
  the last note done by the new liaison at the Mayor's mail (Part 3), since
  only the liaison can judge a thread ended and coin a handle.
- The spec's two headings renamed for `derive` (Decision 17).

## Library

The need: which published practice on work queues, task lifecycles and durable,
re-runnable state bears on the plan's choices of the item's states and
transitions, the list's order, what an item holds against what it points to,
and the safety of an act run again. Citations: the library was read, and the
record holds the passages cited, at pentaxis93-library:
`citations/weforge-method/2026-12-14-liaison-discipline.md`. The passages bear
on write safety (Decision 9, library record 1, 4, 5) and on keeping in-flight
work apart from the queue (Decision 12, library record 3); the library holds
no book on the order of a personal queue, and the order rests on the spec. The
record lists two corrections to the catalogue.

## The outside review

Reviewed on 2026-12-14 by a model of another family: Codex, in read-only mode,
whose own record of the run shows the model `gpt-6.2-sol` at high reasoning
effort. It checked the plan against the spec, the code and the files the plan
names, and against bd 1.3.2 and Gas City 1.5.1. Each finding below was checked
before it was taken.

| # | Finding | What was done |
| --- | --- | --- |
| 1 | The pin moves within ten minutes of the install, so the liaison could restart before its store exists, and the old pack has no `item` command | Taken: the `pin` order held by an override until the store is made by the installed program; the adopted charter checked (Task 3.1) |
| 2 | A retry could lose a record line, capture searched open items only, and equal note texts collapsed distinct arrivals | Taken: the line first, then the fields, a cut-off run finished by the next; capture's key searched in every status; keyed notes (Decision 9, Task 1.2) |
| 3 | The one-in-hand rule spans beads, which a per-bead guard cannot hold; the load could lose updates | Taken: one lock over the store for every write and the load (Decision 1, Tasks 1.1, 1.3, 1.5) |
| 4 | A private item had no form to wait, accepted a line, and a `record:` pointer invited a private identifier | Taken: the bare `--waiting`, every free text and pointer refused, a handle's form, no `record:` pointer (Decisions 6, 8, 10) |
| 5 | The move of the note could take an older note, merge threads or change a handle on retry; the epic could close before part 2 | Taken: the note read only after the old session ends, keys by note and thread number, the handle fixed by the key, the epic kept open for part 2 (Part 3) |
| 6 | `bd show --json` gives no comments; `listing` may give nothing; a mail read by `show` | Taken: `bd comments`, `listing_or` with a bounded fallback, answers matched by id, `gc mail peek` (Decision 11) |
| 7 | bd merges metadata; an own due time beside a pointed deadline; the time's form | Taken: `--unset-metadata`, the own due time refused beside a pointed deadline, the `Z` form (Decisions 5, 10, 12) |
| 8 | The status hook's bound left its input and reads outside it; other harnesses unsettled | Taken: one deadline over the whole act, no comments and no `gc` on that path, a hung `bd` tested; the line given for Claude Code alone, the gap recorded (Decision 13, Task 1.5) |
| 9 | The installed-program and overlay tests would fail | Taken: both documents and both tests changed in their tasks (Tasks 1.1, 1.5) |
| 10 | The backup's calls could outrun the order's timeout; the infra exclusions and the restore path were incomplete | Taken: one 240-second deadline under a 5-minute order timeout, the destination made, the dog's status field; both infra checks, the `.held-locally` copy, an absolute restore path, when a restore over the store is right (Tasks 1.6, 2.1) |
| 11 | The fresh-start line and the hook's isolation were not exercised | Taken for the line (Task 1.8). For the hook, not as a scratch-city test: Gas City's hook reads only a session's scope and the routes, and the live read at the deploy, with the city's own work as its control, is its check (Task 3.4) |
| 12 | Some tests could pass without the behavior | Taken: the help's forms compared with the parser, a failed create injected against a store, cut-off runs and every act's stamp tested (Tasks 1.1, 1.2) |
| 13 | The text-test exception needs approval, and the edits to retained tests were not named | Taken: each edit named (Task 1.8); the exception goes to the approval with this plan (Decision 14) |
| 14 | Inconsistent names and file lists | Taken: the store's path in the module, the files each task touches, the infra path and opening, checks scoped by part, Decision 17 restated |
| 15 | Raw output and private locators in public records | Taken: a deploy record holds outcomes and counts (Global Constraints). The Library section keeps the record's place, as the library skill requires that section to name it |

The revision to this review has not itself been reviewed.
