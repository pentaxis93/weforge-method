# lost-wakeup-alarm: implementation plan

Date: 2026-12-22. Status: planned by the lost-wakeup-alarm hand, alone, from
the spec the liaison approved on 2026-12-22, which the same patch corrects on
one read (Decisions, "The read"). Reviewed by `gpt-6.2-sol` in Codex and
revised by its triage (The review's round). Slug: `lost-wakeup-alarm`. Home:
weforge-method, the WeForge pack.

> **For agentic workers:** Part 1 is a rig part built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor). A
> task's bead carries only the text under its heading, since that is what
> `derive` puts in it, so each brief opens with a **Read first** line naming
> this plan's sections and the spec's that it rests on: read them, at the
> plan's and spec's paths in weforge-method, before starting. Part 2 is the
> city's, each task filed and charged by the Mayor. Steps use checkbox
> (`- [ ]`) syntax.

**Goal:** when a message between the city's sessions is left where no one will
read it, or a piece of work waits on nothing that can be checked, the Mayor is
told, with where to look, and nothing acts in its place.

**Architecture:** the wake's sweep, `weforge-wake sweep`, gains three cases.
Their judgments are functions of the rows the sweep already reads, in one new
module, `src/wake/lost.rs`, and the new read-only command
`gc weforge-method lost` calls the same functions, so that the count the Mayor
is mailed and the list it opens cannot disagree. The sweep makes one store call
fewer than it does now. The Mayor's fragment, the hand's prompt and the host's
restart command learn the forms that keep the three conditions from arising.

**Tech Stack:** Rust 1.98.1 in the pack's crate, with tests in `src/wake/` and
`tests/` over the crate's test double; Markdown prompts, help and records; bd
1.3.2; Gas City 1.5.1; Nix flakes for `nix flake check` and the deploy.

**Spec:** `docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`
(weforge-method), cited as "the spec", with its Design sections as "Design,
n".

## Global Constraints

Every brief's **Read first** line names these, since `derive` carries into a
task's bead only the text under its heading (`src/derive.rs`).

- **The tried patches.** Every task of Part 1 has a patch in
  `docs/superpowers/builds/lost-wakeup-alarm-plan/`, `<task>.patch`. Each was
  written and run before this plan was reviewed: they apply in order on
  5ed9f3c3, and "What was tried" says what passed. A patch is the task's
  starting point and not its authority. The worker applies it, reads every
  line of it against the brief and the spec, mends what it finds wrong, and
  owns the result. Where `main` has moved and a hunk does not apply, `git apply
  -3` and the brief settle it. The brief says what must hold, so a worker who
  finds a better way to hold it takes it and says so in the bead's notes.
  Task 1.7 deletes the directory, since git's history keeps it.
- **Test first.** A patch's tests are applied before its source and seen to
  fail for the reason the brief gives: `git apply --include='tests/*' <patch>`,
  then `git apply --exclude='tests/*' <patch>`. Unit tests in `src/` arrive
  with the source.
- **Building and checking.** The pack's crate is the repository's root. On
  Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=<scratch>/lost-wakeup-alarm/target`, where `<scratch>` is
  the `scratch` key of `~/.config/weforge/workspace.toml`. `cargo test --test
  wake` takes about seven minutes, since several scenarios wait out real
  bounds; run it detached or with a ten-minute tool bound. The tests in
  `tests/city_move_*.rs` that need `sqlite3` fail on the compute pool, which
  has none, with or without this change; `nix flake check` runs them. Wrap
  every `nix build` and `nix flake check` in
  `flock /var/mnt/scratch/heavy-run.lock` with no timeout, started detached,
  and read its log. A task's own verification runs the tests it names, then
  `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- **Detection only.** No case nudges, wakes, restarts, forwards, archives or
  changes a bead. The sweep writes its mail to the Mayor, the nudge that
  follows it and its own state, as today. The command writes nothing.
- **What stays as it is.** `CORE` is unchanged. Every other case gets exactly
  the rows it gets now. The Mayor's and the liaison's owed turns,
  `liaison-stuck` and the watchdog behave as before on mail that was read; the
  one change is on mail that could not be read (Decisions, "The mail").
- **Public text.** No mail, commit, test or record holds a store ID of the
  live city, a private name, or a book of the library. No mail of the sweep
  holds a store ID, a title, or a recipient that is a session's ID. Text that
  names the change names it by its slug, `lost-wakeup-alarm`, and never by a
  store ID. Commit subjects are one imperative sentence with no
  prefix and no attribution lines. No em dashes. Plain American English with
  the serial comma (weforge-commons ADR 0037).
- **What tests never freeze.** No test asserts the wording of a mail, the help
  or a prompt beyond a key, a case's name, a count, a command's name and the
  absence of store IDs (the spec's Tests). Existing assertions stand unless a
  brief names the change.
- **Records.** The record takes the next free number in `docs/adr/` when its
  task runs (`rad sync --fetch` first); 0050 is free at this plan, and the
  patch carries it. It is Proposed until a release contains it (ADR 0001).
- **One chain.** Each task is blocked by the one before it alone, and ends
  with one commit.

## Review Focus

Inputs the spec implies that no single task's tests exercise by themselves.

1. **The rows of every other case.** The sweep's read now returns deferred
   beads. Check that `open_beads` (`src/wake.rs`) splits them off before
   `Beads::all` and `Stores` are filled, for both of its callers, the sweep
   and `src/wake/prompt.rs`, and that no other reader of `Beads` reaches
   `deferred`.
2. **One read for two inboxes.** Check that the Mayor's and the liaison's
   keys and unread mail, projected from the one read, are what the two reads
   gave: the recipient matched exactly, read mail left out by its label.
3. **A session told of twice.** One run may find a hand quiet, gone,
   uncharged, waiting on a prompt and leaving its mail. Check the precedence
   in Decisions, "The holder", against the order of `CASES`, and that a
   skipped `sessions` or `hands` case leaves no false tell behind it.
4. **An address missed is a false letter.** Check `mailboxes` against Gas
   City's `MailboxAddressesIncludingRuntimeName`
   (`internal/session/mailbox_address.go` and `alias.go` at v1.5.1).
5. **The host's restart command.** It runs on a workstation under `set -e`,
   through two shells and ssh. Check that a failed or slow archive cannot stop
   the deploy, and that nothing the operator pastes changed besides.

## Decisions this plan makes

The spec leaves these to the plan ("Unverified repository claims" and "Left to
the plan"). Each was settled against the live city on 2026-12-22 between
00:41Z and 01:50Z (weforge-method at 5ed9f3c3, gc 1.5.1, bd 1.3.2).

### The verified claims

| Spec claim | Found | Decision |
| --- | --- | --- |
| How the sweep reads a session's addresses | The open session beads' metadata holds `alias`, `alias_history` (joined by commas) and `session_name`, and the bead's ID is the session's. The sweep's `sessions` case reads those beads at every run already. | The addresses come from the records that case has read, passed on in the run's own state as `waiting` and `unsessioned` are (`State::mailboxes`). No call is added. A run that skipped `sessions` skips the two cases that need them. |
| The city's mail is in the city's store | The city configures no storage binding or bead class, and every rig's store holds no mail. In the city's store all mail is ephemeral. At 01:59Z its ephemeral table held 100 open mails and its other table none; `bd list --json -n 0 --type message --status open` gave the same 100, a mail of a minute and a half before among them, and `--include-ephemeral` gave no more. Session beads differ: without that flag bd lists one of 24, and the sweep's read has it. | The mail is read where the sweep reads the Mayor's today, by the same query without its recipient. |
| What a running build leaves in progress with no assignee | In eight days of the event log (100,990 bead events) no bead but a workflow's root stood so beside phase beads, two coordination tasks in the city's scope and one standing review. The live stores held 2 such roots, 23 phase beads, one epic, and one task that an open bead blocks. | No exclusion beyond the spec's: `gc.kind` of `workflow`, a `gc.root_bead_id`, a phase bead and an epic. |
| Which types are not work | The stores hold `bug`, `epic`, `feature`, `spike` and `task`, and of machinery `convoy`, `session`, `spec` and `startup-health-episode`. Gas City registers fourteen types of its own (`RequiredCustomTypes`). `spec` is one of them, a formula step's specification. | Those fourteen are left out by name, and every other type is read. A type no one listed is then told of, which is noticed, where a list of work types would pass it over in silence. |
| A deferred bead's date in bd's JSON | `defer_until`, present only where a date was set, tried in a throwaway store. `bd undefer` or the date's passing returns the bead to `open`. | Read as the spec says. |
| The readers of the outcome's scopes | Beyond the spec's floor: `docs/reference.md` and `docs/roadmap.md` describe the cases; the watchdog reads `last_complete`; the wake's own `skips` reads the names. No reader holds a list of the names. | Nothing else changes. |
| The next free ADR number | 0050. design-desk's plan claims it and is built after this change. | This change takes the number free at its Task 1.7, and design-desk the next (For the Mayor). |

Found beside the spec's list:

- **README.md says nothing of the wake.** The account of what it tells is in
  `docs/reference.md`, which Task 1.7 changes in its place.
- **The sweep's own advice names a bare wait.** Its mail about a quiet hand
  says to "mark the bead blocked, and the sweep reads it as waiting". Followed
  with nothing named, that is what case C tells of. Task 1.4 changes the
  advice.
- **ADR 0037 says that a deferred bead is outside the sweep's read.** That is
  now true of the dated case alone, and Task 1.7 says so there.
- **A cancelled restart is announced by a broadcast too,** and its unread
  copies stand as letters: two of the letters standing on 2026-12-22 were
  such. The Mayor's fragment gives that broadcast the same opening as the
  notice, so that one archive clears both (Task 1.6).
- **No program watches the wait record yet.** The spec's table names the
  owner-merge patrol, which that change has planned and not built. What shows
  a recorded proposal today is the capacity card, whose line stands in the
  stage `merge`. No live bead carries the record. It stays a named wait, as
  the spec and the liaison's condition have it, on a bead that is not
  deferred.

### The read

The spec had case C read the deferred beads in a read of its own, so that no
existing case sees one. The Mayor's charge adds that the sweep costs no more
than now, and a read of its own is one more bd call for each scope at every
run, seven on the operator's city. The sweep's one read of each scope
therefore asks for the deferred status too, and `open_beads` splits those beads
off as it returns. Every existing case keeps the rows it has, and a test holds
it. The liaison agreed on 2026-12-22 (its mail of 00:48Z): the split keeps
what the separate read was for, and how the read is made is the plan's. The
spec's Design 4 and 8, its parts, and its answer 12 are corrected in this
plan's patch.

### The mail

One read lists the open mail of every recipient, `bd list --json -n 0 --type
message --status open`, and the Mayor's and the liaison's keys and unread mail
are projected from it. The doctor's order keeps its own read of the Mayor's
mail. One thing changes: a read that fails is now one failure for both standing
sessions, so the owed turns of both wait for the next run, where one inbox's
failure used to leave the other's turn to go on. The case is skipped and
counted as before.

### What the sweep costs

- **Calls to the stores:** one fewer at a run, but for the one read named
  below, which no bead on the city would cause today. The two reads of the mail
  become one, and nothing else is added: the addresses, the deferred beads and
  every judgment come from rows already read. Timed on Babbie at a load of 17,
  the two reads took 0.31 s and 0.32 s, and the one read of every recipient's
  mail 0.54 s to 0.70 s; the read of all four statuses is the read of three
  with three more rows.
- **What is added is the telling.** Each condition that stands is one mail and
  its share of one nudge, no oftener than every six hours: eight sends a day
  at most for letters and open waits together, against about 240 runs, and one
  for each session that leaves its mail. That is right, since the mail is what
  the change is for, and it stops when the Mayor has cleared the condition.
  Each standing condition also costs its key's digest, one `sha256sum`, at
  each run.
- **A name for the mail costs nothing.** `holder-owed` takes the change's slug
  from the hand's alias or from the bead's own row, and asks no store for one.
  It reads a hand's charge from what the `hands` case has just cached. It asks
  for a hand's comments only where that case did not: where it was skipped, or
  where the hand's bead waits on a proposal, and then once for each count of
  comments, since the record it reads is kept from run to run.
- **The controller's tick does not wait for the sweep.** Gas City starts an
  exec order in a goroutine of its own and ends its tick without it
  (`launchDispatchOne` in `cmd/gc/order_dispatch.go` at v1.5.1). The sweep
  bears on the tick by the load it puts on the store and the host, which is
  what the lower count of calls keeps down.
- **The bounds:** `holder-owed` 20 s, `letters` 10 s and `open-waits` 10 s.
  Each is a judgment over rows in memory and a digest.

The run time before the deploy, by day, from the city's event log (each
`order.fired` of `wake-sweep` to its `order.completed`; a whole run is one that
completed with no `order.skipped` or `order.failed` beside it, and every run
fired counts among the runs):

| Day (UTC) | Runs | Whole | Median, s | 95th percentile, s |
| --- | --- | --- | --- | --- |
| 2026-12-15 | 244 | 244 | 7.1 | 25.7 |
| 2026-12-16 | 242 | 241 | 9.5 | 32.2 |
| 2026-12-17 | 243 | 241 | 10.8 | 43.5 |
| 2026-12-18 | 241 | 239 | 9.8 | 45.8 |
| 2026-12-19 | 242 | 238 | 10.4 | 44.4 |
| 2026-12-20 | 239 | 236 | 9.4 | 48.6 |
| 2026-12-21 | 225 | 223 | 14.1 | 69.7 |

Part 2 takes the same measure for the day before its deploy and the day after.

### The judgments

`src/wake/lost.rs` holds pure functions: they take rows and a time and return
what is lost, and neither read nor send. The three cases in `src/wake.rs` and
the command are the shell around them. That puts the many rules under direct
tests on plain rows, and leaves the double to test only the edges: which read is
made, what is mailed, and that nothing else is called (library record, 1). The
rows are read once, whole, and projected for each recipient, and never by one
query for each (library record, 2).

- `mailboxes(records) -> HashMap<String, Vec<String>>`: each open session's
  addresses, by its ID.
- `letters(mail, mailboxes, now, limit) -> Found<Letter>`, oldest first.
- `holders(sessions, beads, mail, mailboxes, now) -> Found<Holder>`.
- `waits(beads, now, limit) -> Found<Wait>`, oldest first, over `class_of`, which gives the class a bead would be in, and `names_its_wait`,
  the one place that says a wait is named.

workflow-deep-dive's part 1 builds on these next. It adds a key to
`wait::Record`, which `Record::waits` answers for, and classes of its own; the
class is an open set in the function and in the command's JSON.

`Found` holds the items and the count of rows that could not be judged, for want
of an ID or a time. Such a row hides no other: the case tells of the items and
then ends as skipped, so that three runs in a row tell the Mayor, as a dated
bead with no readable date does. The command lists the items and exits 1.

Two facts of a run outlast a case that fails after it learned them, beside those
`Wake::case` keeps today: the addresses, so that the `sessions` case's failing
second read hides no lost mail, and the sessions the `sessions` and `hands`
cases told of, so that either one failing afterward does not let a second mail
of the same session go out.

### The holder

- **Precedence.** A session is passed by where the `sessions` case told of it,
  or where the `hands` case found it not started, quiet or gone at this run
  (`State::told_here`).
  An alert of the `hands` case that is still open counts, since the condition
  stands and the Mayor holds its mail. A hand with no readable charge is still
  told of: that mail is about its charging, and the spec's tests ask for both.
  The Mayor's fragment has the Mayor write that hand's record before any nudge,
  since it may be a person's. A pending prompt gives no
  precedence.
- **In no turn.** Gas City's state `asleep` or `suspended`, or `active` or
  `awake` with a `last_active` more than two minutes old. Gas City's zero
  time is no activity yet, and idle. A live session whose activity cannot be
  read is not judged, and is counted as such. Any other state, a session being created or one
  drained, is neither.
- **A suspended hand whose bead is claimed** reads as gone in the `hands` case
  today, and is told of there. The live check's probe therefore holds no bead
  (Task 2.3).
- **A person's hand** is left out by the kind the sweep reads from its charge's
  record (`kind_of`), which is cached. Where the record's read fails, the hand
  is passed by at that run and the case ends as skipped once the rest are told.
- **A session with no alias** is named by its rig and its template. Its other
  names hold its ID, and Gas City finds no session by its `agent_name`, so the
  mail points to `gc session list`.
- **Mail under a runtime name.** Gas City's API reads it and its `mail inbox`
  does not, whatever name it is given. Its `mail send` keeps mail under the
  alias or the ID, so such mail comes from the API alone, and none stood on
  2026-12-22. It counts as the session's, and the Mayor's fragment gives the
  store's own list as the way to read it.

### The command

`gc weforge-method lost [--json] [--city <path>]`. Its text form is the spec's,
with `  now <alias>` at the end of a letter's line where an open session holds,
as its present alias, the one a closed recipient had. Those closed sessions are read by one call
(`bd list --include-ephemeral --type session --status closed --id <ids>`,
0.4 s for nine), and only where a letter is addressed to an ID. A session whose
record is gone, or a read that fails, leaves the line without it. `--json`
prints one object, `letters` and `waits`, each a list of objects with the same
facts (its help gives the fields). The limit is the sweep's:
what `city.toml`'s overrides give the city's order `wake-sweep`, the last that
sets it, or else `WEFORGE_WAKE_QUIET` in the caller's environment, or else
fifteen minutes.

On the live stores the judgment finds, at 2026-12-22 01:00Z, 23 letters to 22
recipients, the oldest of 40 days, among them replies to a worker's question,
and five beads `blocked` with nothing named. The three deferred beads each have
an open blocker.

### What was tried

On 2026-12-22, on the compute pool, from 5ed9f3c3:

- the seven patches apply in order;
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass
  after each;
- each task's new tests fail on the tree before it as its Order says;
- `cargo test --lib --test wake --test prompt --test wait` passes after the
  third patch (476 tests) and after the fourth (483);
- the whole suite after the seventh passes 2,419 tests and fails 29, all of them
  in `tests/city_move_*.rs`, and the same 29 fail on 5ed9f3c3 there, since the
  pool has no `sqlite3`;
- the changed restart command was run whole with stand-ins for `ssh`, `gc` and
  the deploy: the archive names the broadcast's own time, and the deploy follows
  where it works, where it fails, where the host cannot be reached and where the
  host gives it no time.

`nix flake check` was not run on them; Task 1.7 runs it.

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1 | weforge-method (rig) | the dispatched path, one convoy | this plan merged |
| 2 | the operator's city and its host | a deploy hand, a hand, and the Mayor | Part 1 merged |

Part 1 is made from this plan by `gc weforge-method derive <plan> --part 1`.
The city is not a rig, so the Mayor files Part 2's tasks in the city's scope, in
the order given, each blocked by the one before it, Task 2.1 labeled `deploy`.

### Part 1: weforge-method, the sweep tells of what is lost

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public, default
branch `main`, rig `weforge-method` (prefix `wm`). Built by the dispatched path:
one convoy over Tasks 1.1 to 1.7 in that order, slung once this plan is merged.
It adds three cases to the wake's sweep, the command that lists what two of them
found, the texts that say how a wait is named and a restart's notice spent, and
the pack's record. It changes `src/`, so its programs reach the city by Part 2's
deploy, and `agents/`, so its merge opens a `route-audit` task. The part is done
when the seven tasks are on `main`, `nix flake check` passes there, and its
review by a model of another family than its authors' has passed.

**Requirements**

1. The sweep reads the open mail of every recipient once, with no limit on the
   rows, and the Mayor's and the liaison's owed turns and every case's dedup
   behave on it as they do now.
2. The Mayor is told, in one mail under one fixed key, how many unread mails
   stand at addresses no open session can receive at, but a person's, and how
   old the oldest is.
3. The Mayor is told of each session that holds work, is in no turn and has
   left mail unread for fifteen minutes, but a hand a person works in.
4. The Mayor is told, in one mail under one fixed key, how many beads wait on
   nothing a reader watches, in which scopes, and how old the oldest is; no
   other case is given a deferred bead.
5. `gc weforge-method lost` lists each such mail and bead by the same judgment,
   as text and as JSON, and writes nothing.
6. No case of the three acts on what it finds, no mail of theirs holds a store
   ID or a title, and each repeats no oftener than every six hours.
7. The Mayor's fragment says how to answer each of the three and spends a
   restart's notice at the time it names; the hand's prompt says how a hand
   names a wait; the host's restart command archives its notice before the
   deploy.
8. The pack's record, the ledger of departures, the reference, the roadmap and
   the order's comment describe the three cases and the command.

#### Task 1.1: the open mail read once

**Covers:** 1

**Files:**
- Modify: `src/wake.rs`, `tests/wake.rs`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.1.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints, and of its Decisions "The mail" and "What the sweep costs"; in the
spec, `docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design
6.

No behavior is added. `reads()` lists the open mail of every recipient once
(`open_messages`, by `messages(&[])`) in place of one read for the Mayor and one
for the liaison, and projects each one's dedup keys and unread mail from it
(`addressed`, then `keys_of` and `unread_of`, which now take `&[&Value]`). The
doctor keeps its own read of the Mayor's mail, `messages(&["--assignee",
name])`. Three pieces the later tasks share are drawn out as they stand:
`is_unread(row)`, `quiet_limit(env) -> Result<u64, String>` (the parse of
`WEFORGE_WAKE_QUIET`, its refusals word for word) and `session_records()`, the
`sessions` case's read of the open session beads.

The fixtures in `tests/wake.rs` answer the one read: `OPEN_MAIL` replaces
`MAYOR_OPEN_MAIL`, a row that names no recipient is the Mayor's, a listed
session has its record, and a bead or a mail with no time is as young as the
run, so that no later case tells of a row a scenario did not date. Two
scenarios change in what they say. In
`a_failed_nudge_is_tried_again_and_stops_no_other_case`, mail that cannot be
read now skips the case for both sessions (Decisions, "The mail"). In
`a_session_that_is_not_running_is_never_nudged`, the mail is ten minutes old
and not thirty, since later it would be a letter as well.

**Order:** first `git apply --include='tests/*'
docs/superpowers/builds/lost-wakeup-alarm-plan/1.1.patch` and `cargo test
--test wake the_unread_mail_is_read_from_the_store`, which must fail at its
assertion on the nudge, the sweep having asked for the mail by recipient, which
the fixture no longer answers. No behavior is added, so the calls made are what
the tests hold. Then `git apply --exclude='tests/*'` the same patch, read it,
and run the verification, which must pass.

Verify: `cargo test --lib --test wake`, then clippy and fmt.

Commit: `Read the open mail of every recipient once in the wake's sweep`.

- [ ] **Step 1: the tests, seen to fail as the Order says.**
- [ ] **Step 2: the source, read against the brief.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

#### Task 1.2: mail no session will take

**Covers:** 2, 6

**Files:**
- Create: `src/wake/lost.rs`
- Modify: `src/wake.rs`, `src/wake/wheel/tests.rs`, `tests/wake.rs`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.2.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints, and of its Decisions "The verified claims", "The judgments" and
"What the sweep costs"; in the spec,
`docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design 3 and
6.

`src/wake/lost.rs` begins with `mailboxes` and `letters` (Decisions, "The
judgments"). A session's addresses are its ID, its alias, its runtime name and
every alias in `alias_history`, trimmed, as Gas City's
`MailboxAddressesIncludingRuntimeName` gives them. A letter is an open mail
without the label `read`, addressed to neither `human` nor any of those
addresses, and older than the limit, which is the sweep's quiet limit.

The `sessions` case leaves the addresses in `State::mailboxes` as soon as it has
read the records. The field is not saved, is `None` where they were not read,
and is kept by `Wake::case` where the case then fails. `Sweep` keeps the open
mail (`Sweep::mail()`). The case `letters` stands after `item-due` with ten
seconds, outside `CORE`. It mails one condition: case `letters`, identity
`letters`, `every: Some(SIX_HOURS)`, with the count, the count of recipients,
the oldest's age and `gc --city <city> weforge-method lost`. It names no
recipient, since one may be a session's ID.

Tests: in the module, mail at each kind of address of an open session is no
letter, and mail to a closed session's ID and to an alias no session holds is
one; the limit's edge; read mail; a mail with no time hides no other and is
counted. In
`tests/wake.rs`, sixty-one letters are one mail that counts them, holds no ID
and no recipient, and is sent again only after six hours; the mail is read once
a run with `-n 0`; a failed read skips the case, and a failed read of the start
failures does not. The scopes' list in
`every_case_skipped_is_a_skipped_run` gains the name.

**Order:** first `git apply --include='tests/*'
docs/superpowers/builds/lost-wakeup-alarm-plan/1.2.patch` and `cargo test
--test wake letters_are_told`, which must fail at the assertion on the keys
told, no `letters` mail having been sent. Then `git apply --exclude='tests/*'`
the same patch, read it, and run the verification, which must pass. Read
`mailboxes` against Gas City's source at v1.5.1 (Review Focus, 4).

Verify: `cargo test --lib --test wake`, then clippy and fmt.

Commit: `Tell the Mayor of unread mail that no session will take`.

- [ ] **Step 1: the tests, seen to fail as the Order says.**
- [ ] **Step 2: the source, read against the brief.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

#### Task 1.3: a session that holds work and leaves its mail

**Covers:** 3, 6

**Files:**
- Modify: `src/wake/lost.rs`, `src/wake.rs`, `tests/wake.rs`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.3.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints, and of its Decisions "The judgments" and "The holder"; in the
spec, `docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design
2.

`holders` finds each open session, but the Mayor and the liaison, that is a
hand by its alias or is assigned a bead of the shared read (`assigned_to`), is
in no turn (`between_turns`), and holds unread mail at least `RESTART_AFTER`
seconds old at any of its addresses. It gives the session, its first bead, its
oldest mail's ID and that mail's age. A mail counts by its own age, whatever
the session has done since and whoever sent it.

The case `holder-owed` follows `hands` with twenty seconds, outside `CORE`. It
passes by a session in the new `State::told_here` (not saved), where the
`sessions` case puts each it tells of, and the `hands` case each it finds not
started, quiet or gone, and not one it finds uncharged, once the mail is filed
or found open. `Wake::case` keeps that set where either case then fails.
`state.reported`, which the `hands` case reads, is left as it is. The case
leaves out a hand whose kind is `Kind::HandWithPerson`. The mail is case
`holder-owed`, identity the session's alias, or else its ID, with the oldest
mail's ID, so that a later mail left after the first is answered is told of
again; `every: Some(SIX_HOURS)`. It names the alias, the rig, the change's slug
where one is known and the age, and points to `gc mail inbox` and `gc session
peek`; for a session with no alias, the rig, the template and `gc session
list`. The slug is the end of a hand's alias, or what the bead's
`weforge.publish.slug` says, and never a label, which may be any word.

Tests: in the module, each state and each edge of the two limits, a session
that holds nothing, and the standing two. In `tests/wake.rs`: a hand is told of
once, by its alias and with no ID, and is itself neither nudged, woken nor
reset; a later mail is told of under a new key; a person's hand is not told of;
an uncharged hand and one that waits on a prompt are told of beside those
mails; a quiet hand is told of as quiet alone, where the `hands` case then fails
too; a pool worker is named with no ID.

**Order:** first `git apply --include='tests/*'
docs/superpowers/builds/lost-wakeup-alarm-plan/1.3.patch` and `cargo test
--test wake a_hand_that_leaves_its_mail`, which must fail at the assertion on
the keys told, no `holder-owed` mail having been sent. Then `git apply
--exclude='tests/*'` the same patch, read it, and run the verification, which
must pass. Walk Review Focus, 3.

Verify: `cargo test --lib --test wake`, then clippy and fmt.

Commit: `Tell the Mayor of a session that holds work and leaves its mail`.

- [ ] **Step 1: the tests, seen to fail as the Order says.**
- [ ] **Step 2: the source, read against the brief.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

#### Task 1.4: a wait that names nothing

**Covers:** 4, 6

**Files:**
- Modify: `src/wake/lost.rs`, `src/wake.rs`, `src/wait.rs`, `tests/wake.rs`,
  `tests/prompt.rs`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.4.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints, and of its Decisions "The verified claims", "The read" and "The
judgments"; in the spec,
`docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design 4.

`open_beads` asks each scope for `open,in_progress,blocked,deferred` and splits
the deferred rows into `Beads::deferred`, by scope, before it fills `all` and
`stores`. Both its callers keep the rows they had.

`waits` gives each bead that `class_of` puts in a class (`Blocked`; `Deferred`;
`Unheld`, in progress with no assignee, neither an epic nor labelled
`phase:<name>`), that `names_its_wait` does not clear, and whose last update is
older than the limit. The types in `NOT_WORK` are in no class. A wait is named,
by a value that parses and not by a key's presence:

- in any class, by a `blocks` edge to a bead of the read, deferred ones
  included (`blocked_by`, drawn out of `waits_on_store`), or by being a
  workflow's root or step;
- on a deferred bead, by `defer_until` alone;
- on a bead that is not deferred, by the wait's record
  (`wait::Record::waits`, new, which the `hands` case now asks too); in the
  city's scope by the label `escalation` with a proposal that parses as the
  channel's; and, where the bead is `blocked`, by `due_at`.

The case `open-waits` follows `letters` with ten seconds, outside `CORE`, and
mails one condition as that case does: the count, the scopes by name, the
oldest's age and the command. The quiet hand's mail no longer advises marking a
bead blocked with nothing named: it names a blocking dependency or, for a time,
a due date. `QUIET_WAITS` in `tests/wake.rs` follows it.

Tests: in the module, each row of the spec's Tests, case C, told and not told,
and an escalation in a rig's scope, which no watchdog reads. In
`tests/wake.rs`, one bead of each class is counted in one mail that names the
scopes and holds no ID or title; a deferred bead past its due date and assigned
to a hand reaches no other case.

**Order:** first `git apply --include='tests/*'
docs/superpowers/builds/lost-wakeup-alarm-plan/1.4.patch` and `cargo test
--test wake waits_that_name_nothing`, which must fail at the assertion on the
keys told, no `open-waits` mail having been sent. Then `git apply
--exclude='tests/*'` the same patch, read it, and run the verification, which
must pass. Walk Review Focus, 1.

Verify: `cargo test --lib --test wake --test prompt --test wait`, then clippy
and fmt.

Commit: `Tell the Mayor of work that waits on nothing that can be checked`.

- [ ] **Step 1: the tests, seen to fail as the Order says.**
- [ ] **Step 2: the source, read against the brief.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

#### Task 1.5: the command that lists what is lost

**Covers:** 5

**Files:**
- Create: `commands/lost/run.sh` (executable), `commands/lost/help.md`,
  `tests/lost.rs`
- Modify: `src/wake/lost.rs`, `src/wake.rs`, `src/bin/wake.rs`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.5.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints, and of its Decisions "The command" and "The judgments"; in the
spec, `docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design
5.

`weforge-wake lost [--json]` reads the rigs, the beads, the open mail and the
session records by the sweep's own functions, judges them with `letters` and
`waits`, and prints. It exits 0 done, 1 where a read failed, 2 on invalid
arguments, as `prompt` does; a row it cannot judge is a failed read, once the
rest is listed. It takes no lock and touches no state. Its home follows
`commands/prompt/`.

The help says what a letter and a wait are, what each class lacks, and the
commands that answer each: `gc mail read` and `gc mail archive`; `bd dep add`,
`bd update --due` and `bd defer --until`. The Mayor's fragment points to it for
those commands, since `tests/fragment.rs` keeps upstream's own out of the
fragment.

Tests, in `tests/lost.rs`: the text's lines and the JSON for two letters and a
wait, one letter with the alias that now runs, and none where a session only
once had that alias; a row that cannot be judged; only listing calls are made
and no state is written; the closed sessions' read failing; nothing lost; a
failed read exits 1 and no city exits 2; the help and the launcher exist.

**Order:** first `git apply --include='tests/*'
docs/superpowers/builds/lost-wakeup-alarm-plan/1.5.patch` and `cargo test
--test lost`, which must fail in every scenario, `lost` being no subcommand.
Then `git apply --exclude='tests/*'` the same patch, read it, and run the
verification, which must pass.

Verify: `cargo test --lib --test lost --test wake --test pack`, then clippy and
fmt.

Commit: `Add the command that lists the mail and the waits that are lost`.

- [ ] **Step 1: the tests, seen to fail as the Order says.**
- [ ] **Step 2: the source, read against the brief.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

#### Task 1.6: the Mayor's responses, the hand's wait, and a notice spent

**Covers:** 7

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/hand/prompt.template.md`, `docs/delivery.md`, `tests/fragment.rs`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.6.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints, and of its Decisions "The verified claims" (what was found beside
the list) and "The command"; in the spec,
`docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design 7.

The Mayor's fragment, under "Hands and work that stops", gains three bullets
before "A park", each a condition and what the Mayor does with it: a session
that leaves its mail, answered as a quiet hand, an uncharged one after its
record is written; mail no session will take, read from `lost`, sent on where
it still matters and archived otherwise; a wait that names nothing, named or
ended, with the forms the sweep reads. The rule for a dated check says that a
deferred bead is watched by its defer date alone. Under "The liaison", the act
that restarts archives the notice's unread copies first, by the notice's exact
time, and a restart called off is announced under the same opening and archived
with it.

The hand's prompt says that a hand which sets its bead aside names what it
waits on, by a blocking edge or a due date, and leaves no bead `blocked` with
neither. `agents/hand-codex/prompt.template.md` is a link to the same file and
is left as it is.

`docs/delivery.md`'s host restart archives the notice's unread copies on Babbie
at the time it named, before `bin/deploy`. The archive is bounded to a minute
and its ssh by its own timeouts. One that fails says so in the log and does not
stop the deploy, and none runs with a time it could not read.

design-desk's part 1 changes the same prompt and fragment, and is built after
this part. It adds the wait on an owner or the liaison to the forms. change-path
rewrites step 2 of `docs/delivery.md`; whichever lands second keeps the archive
between the wait and the deploy (For the Mayor).

Tests, in `tests/fragment.rs`: the documented restart command, run by its
existing stand-ins, archives at the deploy's own time by the subject the
broadcast gave, and deploys at its time where the archive fails, the host
cannot be reached or it gives no time; the fragment names `weforge-method lost`
and the archive's command. No test asserts wording.

**Order:** first `git apply --include='tests/*'
docs/superpowers/builds/lost-wakeup-alarm-plan/1.6.patch` and `cargo test
--test fragment -- archive`, which must fail in its two new tests, no archive
being in the texts. Then `git apply --exclude='tests/*'` the same patch, read
it, and run the verification, which must pass. Walk Review Focus, 5.

Verify: `cargo test --test fragment --test pack --test hand --test links --test
skills --test liaison`, then clippy and fmt.

Commit: `Say how a wait is named and a restart's notice spent`.

- [ ] **Step 1: the tests, seen to fail as the Order says.**
- [ ] **Step 2: the source, read against the brief.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

#### Task 1.7: the record

**Covers:** 8

**Files:**
- Create: `docs/adr/0050-mail-no-session-takes-and-a-wait-that-names-nothing-are-told-to-the-mayor-by-the-wake-s-sweep.md`
  (the number checked at the build)
- Modify: `docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md`,
  `docs/adr/0037-a-dated-check-carries-its-date-as-the-bead-s-due-date-and-the-wake-s-sweep-calls-it.md`,
  `docs/upstream/departures.md`, `docs/reference.md`, `docs/roadmap.md`,
  `orders/wake-sweep.toml`
- Delete: `docs/superpowers/builds/lost-wakeup-alarm-plan/`
- Patch: `docs/superpowers/builds/lost-wakeup-alarm-plan/1.7.patch`

**Brief:**

**Read first:** in the plan,
`docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`, its Global
Constraints and all of its Decisions; in the spec,
`docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`, Design 1 and 8
and "The records".

The record, Proposed, holds what the spec's "The records" lists, as it was
built: the three cases, why none acts, the rule for a wait that names nothing
with its source and its proofs, why the sweep is the home and the unread mail
what is read, the command, and the consequences of the two reads. ADR 0024 and
ADR 0037 each gain an amendment line, and ADR 0037's sentence on a deferred bead
is made true. The ledger gains two rows under "What the city adds where upstream
has nothing". The reference and the roadmap say what the sweep now tells and
name the command, and the order's comment says it in brief.

If 0050 is taken when this task runs, take the next number in the file's name,
its heading and every link the patch adds. Then delete the directory of
patches, whose work is done.

**Order:** apply `docs/superpowers/builds/lost-wakeup-alarm-plan/1.7.patch`,
and check each statement of the record against the code as it now is. Then
delete the directory of patches and run the verification, which must pass.

Verify: `cargo test --test pack --test links --test order`, then `nix flake
check` under the lock (Global Constraints), then clippy and fmt.

Commit: `Record that lost mail and unnamed waits are told to the Mayor`.

- [ ] **Step 1: the record, checked against the code.**
- [ ] **Step 2: the directory of patches deleted.**
- [ ] **Step 3: the verification.**
- [ ] **Step 4: the commit.**

### Part 2: the operator's city, the deploy and the live check

The operator's city and its host; not a rig. The Mayor files these tasks in the
city's scope once Part 1 is merged, each blocked by the one before it, and
charges Task 2.1 to a deploy hand and Task 2.3 to a hand. Task 2.2 is the
Mayor's own act.

#### Task 2.1: the measure before, and the deploy

Labeled `deploy`. First record on the task the sweep's run time over the last
whole day, by the measure below. Then deploy by `docs/delivery.md`: the pack's
input moved to Part 1's merge, the host rebuilt from it, and the pin moved. Done
when `gc weforge-method pin --check` prints `level:`, `gc weforge-method lost
--help` prints the command's help, and the first run of `wake-sweep` after the
pin's move has ended and what it mailed is noted.

The measure, for a day `D` as `YYYY-MM-DD`, from the city's directory:

```sh
cat .gc/events.jsonl | jq -cR 'fromjson? | select(.subject == "wake-sweep")' |
jq -rs --arg day "$D" '
  def secs: (.[0:19] + "Z" | fromdate) + ("0." + (.[20:] | rtrimstr("Z")) | tonumber);
  reduce .[] as $e ([];
    if $e.type == "order.fired" then . + [{at: $e.ts, whole: true}]
    elif length == 0 then .
    elif $e.type == "order.completed" then .[-1].took = ($e.ts | secs) - (.[-1].at | secs)
    elif ($e.type | IN("order.skipped", "order.failed")) then .[-1].whole = false
    else . end)
  | map(select(.at | startswith($day)))
  | ([.[] | select(.took) | .took] | sort) as $t
  | def at(i): $t[i | floor] * 10 | round / 10;
    "\($day): \(length) runs, \(map(select(.took and .whole)) | length) whole, " +
    "median \(at(($t | length) / 2)) s, p95 \(at(0.95 * (($t | length) - 1))) s"'
```

A run that never completed, one that failed or was cut off, is among the runs and
not among the whole. Take a day once it is over, so that no run of it is still
going, and one on which no one ran the sweep by hand: a scheduled run that finds
its lock held ends at once, having judged nothing, and would count as whole. Two
scheduled runs do not meet, since a run is cut at four minutes and the next
comes five after it began. Gas City rotates the log about weekly: where the log's first event is
later than the day's start, read the newest archive before it, with `{ zcat
.gc/events.jsonl.archive-<newest>.gz; cat .gc/events.jsonl; }` in place of the
first `cat .gc/events.jsonl`.

#### Task 2.2: the backlog cleared

The Mayor's. `gc weforge-method lost` lists what stood at the deploy, about
23 letters and five waits on 2026-12-22. For each letter: read it, send on what
still matters to whoever holds that work now, archive it. For each wait: name it
or end it. Any restart notice still standing goes by `gc mail archive
--all-recipients --from mayor --subject-prefix "restart at " --limit 1000`,
looked at first with `--dry-run`. Done when `lost` lists nothing that stood at
the deploy but what the Mayor has recorded a reason to leave.

#### Task 2.3: the live check, and the measure after

Worked by a hand. It changes no repository file; its record is a note on its
bead for each case, with the output. Every probe is made for the check and
removed after it. A run that skipped one of the three cases is read by its
`skipped:` line and does not count. A case that fails is noted, the Mayor files
its fix, and the task stays open until the case passes.

1. **A session that leaves its mail.** Make a probe hand that holds no bead in
   the `weforge-method` rig, alias
   `weforge-method/weforge-method.lost-wakeup-probe`, by `gc weforge-method hand
   weforge-method lost-wakeup-probe --no-attach`. Once it has started and its
   first turn has ended, suspend it with `gc session suspend <alias>`, and send
   it one mail with no `--notify`. Note the mail's `created_at`. By the second
   whole run that fires after the mail is fifteen minutes old, the Mayor has a
   mail that names the probe and its unread mail. That is how the spec's "within
   15 minutes and two completed runs" is read: a run just before the limit
   rightly tells nothing. A mail that the probe has no readable charge comes too,
   and is expected.
2. **A letter.** Send the same probe a second mail, at its session's exact ID,
   and note the recipient the store kept (`gc bd --city <city> show <mail> --json`,
   `assignee`). Close the probe with `gc session close <alias>`. Once the mail
   is more than fifteen minutes old, `lost` lists it, and the letters mail of the
   next run that sends one counts it. Where a letters mail is open or was sent within six
   hours, `lost` is the evidence.
3. **A wait that names nothing.** Make a task in the city's scope titled
   `lost-wakeup-alarm: a probe`, and set it `blocked` with nothing named. Once
   its last update is more than fifteen minutes old, `lost` lists it as
   `blocked`, and the open-waits mail counts it, read as in case 2. Then give it
   a due date a day on. That is an update, which alone would take it off the list
   for fifteen minutes, so look again once they have passed: `lost` still does
   not list it.
4. **No ID in any mail.** None of the three mails holds a store ID, a title or
   a recipient that is an ID.
5. **A notice spent.** This case needs a restart that was announced by the
   broadcast after the deploy, and waits for the first. Note the notice's exact
   subject, and what the archive said when it ran at the restart: its output is
   in the Mayor's turn, or in `deploy.log` for a restart of the host. The case
   passes where that archive ran without a fault, and `gc mail archive
   --all-recipients --from mayor --subject-prefix "<the subject to its colon>"
   --limit 1000 --dry-run`, run before any other archive of such notices,
   matches nothing. Its output names at
   least one copy it archived then; where it found none unread, take the next
   restart. `lost` alone would not
   show this: it gives no subject, and leaves out a copy whose session is still
   open.
6. **Nothing acted.** The probe was not nudged, woken or reset by the sweep:
   the event log shows no such event for it but the check's own.
7. **The measure after.** Over the first whole day after the deploy, by the measure under "Task 2.1" in
   `docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md`: the share of whole runs is no lower than the day before's.
   The median and the 95th percentile are noted beside the day before's, with
   the tick's 95th percentile from the benchmark's watch for both days, since
   the city's load moves all three.

Remove the probes: close the probe's bead and session, archive its mail, and
remove its worktree and branch with `gc weforge-method close hand
weforge-method lost-wakeup-probe`. Done when the seven are noted as
passed. The Mayor then checks the change's completion condition and closes the
epic.

## What each part needs before it starts

| Part | Before it starts |
| --- | --- |
| 1 | this plan and the spec on weforge-method's `main`; after the real `derive`, the Mayor reads each task bead's description before the sling, since `--dry-run` renders none |
| 2 | Part 1 merged; for Task 2.3's last case, one whole day after the deploy |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| Part 1 merged with its checks and review, and the pack on the city at its commit | Part 1; Task 2.1 |
| The live checks: the holder, the letter, the wait, no store ID, the notice | Task 2.3, cases 1 to 5 |
| The sweep's run time recorded before and after, and no lower share of whole runs | Task 2.1; Task 2.3, case 7 |
| The backlog cleared | Task 2.2 |
| The epic's brief rewritten to the spec, and the phase beads closed | the brief was rewritten at the brainstorm's close; the phase beads by whoever the loop names |

## Left to the builder

Within the spec and the Decisions above: the wording of the three mails, the
help, the prompts and the records, and the internal shape of the code, where the
patch can be bettered.

## For the Mayor

- **Part 1's convoy**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-22-lost-wakeup-alarm.md --part 1` and slung
  with the variables it prints.
- **Part 2's tasks**, filed in the city's scope in the order given, each blocked
  by the one before, Task 2.1 labeled `deploy`.
- **change-path's restart command.** Its plan, in weforge-infra, replaces the
  command of step 2 in `docs/delivery.md` with one that runs on the host, sends
  the same broadcast, and sleeps to the time it named. It needs one line between
  that wait and the activation, the archive of the notice's unread copies by its
  time (`$t`), bounded and never stopping the deploy. Its hand is yours to tell.
- **What lands before and after.** gemini-api-credits lands first in the same
  rig and touches none of these files as planned. design-desk and
  workflow-deep-dive's part 1 come after, and each takes this change's text as
  it finds it: design-desk's `weforge.wait.on` is added to `Record::waits`,
  which both the `hands` case and `names_its_wait` ask, and its record takes the
  next number after this one, 0050 being used here. workflow-deep-dive folds
  its stranded changes and this change's `open-waits` into one mail under this
  change's key, and adds its classes and its `weforge.wait.for` in the same two
  functions, as its hand proposed on 2026-12-22.
- **The route audit** Part 1's merge opens for `agents/`.

## Library

The need: at the depth of a technique, how to add many rules to a program whose
rules are now tested only through its calls to other programs, and how to widen
one of its reads without changing what the rest of it sees, to decide the
module's shape and where its tests stand. The spec's own Library section covers
the design's reading; this plan's is its own.

The record holds the passages cited, at `pentaxis93-library:
citations/weforge-method/2026-12-22-lost-wakeup-alarm.md`. Two judgments rest on
it, and are the plan's own: the rules are functions of plain rows with the
reads and the mail in a thin shell around them, tested directly, with a few
tests across the edges (library record, 1); the rows are read once and
projected, never asked for one recipient at a time (library record, 2). The
library held nothing on pinning a program's present behavior before changing
it; the record lists the terms searched. It lists no correction to the
catalogue.

## The review's round

The plan at 730f7af4 was reviewed on 2026-12-22 by `gpt-6.2-sol` at high effort,
in Codex 0.177.1, read-only; the run's record shows that model and effort. The
report is kept beside this plan as `2026-12-22-lost-wakeup-alarm-review.md`.
Verdict: not approvable, with six blocking findings and eight should-fix. Each
was checked against the live files or the live city before it was decided. No
finding changes the spec's intent. The report's line numbers are those of the
plan and patches it read. The commits named here are the branch's as it was
merged; the reviewer read the same text before the branch was rebased.

1. **Blocking: the read may miss ephemeral mail.** Checked, and it does not.
   The reviewer's sandbox could not reach the store. The live proof is now in
   "The verified claims": the plain read gave all 100 open mails, every one
   ephemeral.
2. **Blocking: the measure drops runs that never completed.** Taken. Every run
   fired is counted, the events are matched by their exact subject and type,
   and the table is taken again. The rotation is read by the day's start.
3. **Blocking: the live check's times.** Taken. Each case names the time it
   counts from, and the due date is read again once the bead has aged. The
   spec's bound needs no change: its fifteen minutes come before its two runs.
4. **Blocking: an empty `lost` does not prove a notice spent.** Taken. Case 5
   waits for an announced restart and reads the archive's own dry run. The
   probe's stored recipient is read by `gc bd show`, which reads ephemeral
   beads.
5. **Blocking: calls the cost left out.** Taken. The slug comes from the hand's
   alias or the bead's row, and a charge from what the `hands` case cached. The
   copy of the addresses in memory is a few kilobytes and is left.
6. **Blocking: one bad row hides the rest.** Taken. `Found` counts what could
   not be judged and keeps the rest, a mail addressed to no one is a letter, and
   the addresses outlast a failed read of the start failures.
7. **Should-fix: the precedence and a case that fails.** Taken in part. The
   hands that were filed a mail outlast the case's failure. An open alert still
   gives precedence: the spec's rule is what the `hands` case finds at this run,
   and its condition stands with its mail before the Mayor.
8. **Should-fix: a session's unread activity, and the uncharged hand.** Taken.
   Such a session is not judged, a failed read of one charge stops no other
   hand, and the fragment has the record written before a nudge.
9. **Should-fix: an escalation with no time, and the help's remedies.** The
   first is declined: `run_clock` (`src/watchdog.rs`) fails its condition on an
   escalation with no sent time or deadline, which reaches the operator, so that
   bead is watched. The remedies are now given by class.
10. **Should-fix: archive a handled alert.** Declined. Every watcher's mail in
    this pack is marked read and closed by Gas City's sweep an hour later
    (ADR 0049), the city leaves that sweep on, and the open key is what keeps
    one condition to one mail. A rule for these three alone would split it.
11. **Should-fix: the restart's ssh.** Taken: bounded, with no archive where the
    time cannot be read, and a test of each. change-path's command is brought to
    the Mayor.
12. **Should-fix: what `derive` keeps of the steps.** Taken. Each brief's order
    is prose, which the bead keeps, and names the test that must fail. The rule
    on slugs in commits says what it means.
13. **Should-fix: the successor's alias, and the neighbors.** Taken. Only a
    session's present alias counts, and the shared alert is under For the Mayor.
14. **Should-fix: the library's name, and the slug's source.** The slug is taken
    with 5. The library's record is named by its place, as the city's rule for
    every spec and plan has it; no book is named here.

A second review, of the revision at a2029ec7, was made the same day by the same
model at the same effort, and its report is
`2026-12-22-lost-wakeup-alarm-review-2.md`. It found findings 1, 3, 6, 9, 10 and
13 settled and gave these on the rest, with three new:

- **2.** The two logs are read as one group: taken. A run that finds the lock
  held is not made a skip. The scheduled runs cannot meet, by their timeout and
  interval, so the measure is taken on days without a run by hand.
- **4.** Taken: case 5 also needs what the archive said when it ran, and is read
  before another archive can hide it.
- **5.** Taken in the account of the cost: where the `hands` case passes a
  hand's bead by, its comments are read once for each count of them, and kept.
- **7.** Taken: a session is marked once its mail was filed or found open, and
  the marks of both cases outlast their failure.
- **8.** Taken: the fragment has the record read before a nudge of any hand.
- **11.** Taken in part: the archive is killed ten seconds after its minute. No
  bound goes around the ssh itself. What runs behind it is bounded, and a host
  that stops answering is dropped by its own timeouts.
- **12.** Taken: the red test of Task 1.4 is answered for the old read too, and
  fails for the missing mail alone.
- **14.** The hand's slug is taken whole from its alias. A build's bead keeps
  `weforge.publish.slug`, which a program of the pack writes and which every
  other mail of the sweep reads.
- **15.** Taken: the fragment gives the lookup for mail under a runtime name.
- **16.** Taken: the command reads the limit the city gives the sweep.
- **17.** Taken: each brief names the plan and the spec by path.

A closing check of 3228f067 by the same model at the same effort is
`2026-12-22-lost-wakeup-alarm-review-3.md`. Its verdict is still not
approvable. It found 8 and 17 settled. The rest was answered as follows, in the
text above and in the patches, and was not put to the reviewer again.

- **Taken:** the measure's days without a run by hand (2); an archive that names
  a copy it took (4); the cost's one exception stated (5); the marks of the
  `sessions` case (7); valid rows for the red test (12); the lookup by the
  mail's age and not by an empty inbox (15); and the city's overrides in their
  order, before the caller's environment (16).
- **Declined, for the Mayor to weigh:**
  - **An open alert keeps its precedence (7).** While the Mayor holds an
    unanswered mail that a hand is quiet or gone, a second mail about that
    hand's inbox gives it nothing more to act on: its answer to the first is to
    read the session. Once that alert is closed and the hand is no longer quiet,
    unread mail is told of.
  - **No bound around the workstation's ssh (11).** What runs behind it is
    bounded, an unanswering host is dropped within forty seconds, and the two
    ssh calls before it in the same command have no bound either. What is left
    is a host that answers and does not start a shell, moments before that host
    is restarted by hand.
  - **The slug on a build's bead (14).** It only heads the mail, a program of
    the pack writes it, and the sweep's other mails read it as it stands.
