# Native watch: implementation plan

Date: 2026-11-20. Status: planned by a hand the Mayor charged on 2026-11-20,
from the approved spec, after the spike the spec makes the plan's first task was
run and the spec revised from its readings, and revised from its outside review
([The review's round](#the-reviews-round)). Slug: `native-watch`.
Home: weforge-method, with one part in the host's configuration and one in the
city's repository.

**Spec:** `docs/superpowers/specs/2026-11-20-native-watch-design.md`
(weforge-method).

> **For agentic workers:** parts 1 to 4 are weforge-method rig parts, built by
> the dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor) from the build inputs `gc weforge-method derive` makes
> from this plan. A task's brief is what its bead carries, with this plan's
> Global Constraints and Decisions. Part 5 is pentaxis93-nix-config's, which is
> not a rig: a hand the Mayor charges carries it. Part 6 is the city's and the
> Mayor's: every delivery, every act after a merge, and the completion. Steps
> use checkbox (`- [ ]`) syntax; each carries only its step's title, and the
> step's instruction follows it.

**Goal:** the city's watch works the way upstream Gas City designs it. The
controller and programs notice, the Mayor judges, and a person hears only what
the Mayor cannot act on: a session that does not come back, a hand that has not
started or is gone, a prompt that waits, a Mayor that owes a turn, room on a
meter and a stopped city are each told to the one who can act, in upstream's
form, again while they stand; and a restart is announced, checked and reported.

**Architecture:** part 1 changes how the wake tells: one dedup key for a
condition, sent at each run while it holds; each case of the sweep with its own
time budget and failure, declared through upstream's outcome file; the orders'
check and runs at a start that is not yet ready; the crash wake retired. Part 2
gives the sweep its cases for sessions: a session that does not come back, a
stalled step and a stranded worker, the hands by their assignment, the prompt
that waits, the Mayor's ladder and the boot's report; adds the command
`gc weforge-method prompt`, the doctor's order and the watchdog's two new rules;
retires the charge's metadata everywhere; and writes the words that say who
answers a prompt. Part 3 tells room to its owner in each case, gives the design
model's meter its word, tells a stopped meter and names a hold's owner. Part 4
writes the words on a restart, the ledger's three parts and the decision
record. Part 5 makes the host's supervisor unit a notify unit with a watchdog
that restarts on any exit. Part 6 delivers each part, removes the old lock
files, files the requests to upstream and records the completion.

**Tech Stack:** Rust (edition as `Cargo.toml` sets it) with the crate's
existing dependencies and no new one (weforge-commons ADR 0014): `serde`,
`serde_json`, `toml`, `clap`, `libc`; `curl` as a child process for the
supervisor's API, as the channel's carrier already calls it; the pack's test
double (`src/bin/test_double.rs`) and fixtures as `tests/wake.rs` uses them;
Gas City 1.5.1+7497 and its supervisor's API; Claude Code 2.1.322; TOML
manifests; Gas City's `text/template` prompts; Nix flakes and a NixOS user
unit; Radicle 1.10.3.

## The order

Parts 1 to 4 are slung one after another, each after the one before it has
merged: they all change `src/wake.rs`, and parts 2 to 4 re-pour the Mayor's
fragment. Each part's delivery is the Mayor's (part 6, Task 6.1) and leaves the
city watched, as the spec orders: no part removes a case of the watch before
the part that replaces it is delivered with it.

- **Part 1** removes the crash wake's order and adds nothing that tells of a
  session; the event behind it is raised only for a pane that outlives its
  agent, which the controller repairs (the spec's "A session that dies and
  comes back"), so nothing is unwatched by its removal.
- **Part 2** retires the charge's metadata in the same delivery that reads the
  hands from their assignment, so that the sweep never runs with neither.
- **Part 3** widens room's cases; it removes none.
- **Part 4** changes words only.
- **Part 5** is independent of the pack and may be delivered at any time after
  this plan merges, beside another part's deploy where the timing allows. The
  stop of the supervisor before its deploy is the stop at which the old lock
  files are removed (Task 6.4).

**What restarts at each delivery.** Babbie is a guest of its host, and a change
to its configuration restarts it (weforge-infra's operations document): every
deploy that installs programs or changes the host's unit is a restart of the
host, which ends every session; each starts again fresh, from its hook and its
notes, as native-continuity made it. A pin move with no deploy restarts a
session only where its launch configuration changed: the Mayor where its
fragment changed, the liaison where its prompt changed, and every hand where
the hand's prompt changed. Each restart is a planned one, gated as
native-continuity's practice has it and announced by Decision 25's broadcast
before it: the liaison asked first, the standing sessions handed off, and the
operator told through the liaison where a hand they work in restarts. The gate
and the announcement come before the deploy where there is one, and before the
pin's move where there is none.

| Part | Deploy (the host restarts) | Pin moves | Restarts at the move, after the deploy |
| --- | --- | --- | --- |
| 1 | yes: `weforge-wake`, `weforge-watchdog`, `weforge-capacity`, `weforge-pin`, `weforge-bridge` | yes; orders change, `wake-crashed` leaves | nothing |
| 2 | yes: `weforge-wake`, `weforge-watchdog`, `weforge-capacity`, `weforge-own-pack`, `weforge-close` | yes; `wake-doctor` arrives | the Mayor, the liaison, and every running hand |
| 3 | yes: `weforge-wake`, `weforge-capacity` | yes | the Mayor |
| 4 | no | yes | the Mayor, the liaison, and every running hand |
| 5 | yes: the host's unit, with the lock files removed before it | no | nothing |

Between a deploy and its pin's move the new programs run under the old
orders. So a program never needs more time than its order already gives: part
1 raises the sweep's order to four minutes and keeps the run's budget at the
present 100 seconds, and part 2, installed when part 1's order is in force,
raises the budget (Decision 6).

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "How a watcher tells"",
  means that passage, read there whole; the brief and the Decisions win where
  they are more exact. The spike's record is
  `docs/superpowers/builds/native-watch-plan/readings.md`, cited as "reading
  <n>".
- **No test freezes approved text** (the operator's decision of 2026-11-19).
  No new or changed test compares prose with a stored copy or asserts a
  sentence or a phrase of a help file, the README, the roadmap, a record, a
  fragment or a prompt. A test of the machinery that carries text is wanted:
  that a fragment renders, that a section is present, found by its heading,
  and a record by its title, as the spec's "What the tests hold" allows, with
  nothing asserted of the words within; that shared text has one source; that
  a help file exists for each command form a program parses; that a program's
  mail carries a fact (an alias, a case, a check's name) where a reader finds
  it. A test that today pins the
  words of a passage this change rewrites (in `tests/fragment.rs`,
  `tests/liaison.rs`, `tests/order.rs` and `tests/wake.rs`) is turned into a
  machinery test or removed in the task that rewrites the passage, never given
  the new words.
- **The live city is untouched by parts 1 to 4.** No test, step or
  verification runs `gc`, `bd`, `curl` or a pack program against the city on
  Babbie, its stores or its supervisor's API, or edits its `city.toml`. Tests
  use the test double and temporary directories, and a scratch city where a
  task names one.
- **Nothing private, no store IDs.** Every commit message, text, fixture, bead
  comment and mail is public: it names the change by its slug, `native-watch`,
  never by a store ID, names no host path of the operator's home, and holds
  nothing of the operator's own record. A watcher's mail names a session by its
  alias, a check by its name and a meter by its label, never a store ID; and
  no mail carries a pane's text or a prompt's command (the spec's "A session
  waiting on a prompt").
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's declarations and this plan's, and nothing beyond them.
- **One reader of each signal.** The supervisor's API is reached only through
  `src/supervisor_api.rs` (Decision 2); the owed turn is computed only by
  `standing::owed` (Decision 15); a hand's charge's record is parsed only by
  `charge::record` (Decision 11); an order's outcome is written only by
  `outcome::declare` (Decision 4).
- Tests follow `tests/wake.rs`'s and `tests/watchdog.rs`'s style: a program
  runs by its binary with the test double linked as `gc` and, where a task
  reaches the API, as `curl`, answering from a fixture keyed
  `["<program>", [<args>]]`. A new or changed test is seen failing before its
  code changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`. This change writes one, Task 4.3's; a test finds it by its
  title, so that a renumbering at integration changes no test (ADR 0001).
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/native-watch/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached (`setsid -f
  nohup nix flake check < /dev/null >
  /var/mnt/scratch/native-watch/<task>-check.log 2>&1`) and read from the log's
  end. One Nix command at a time; `free -m` first, and stop below 1 GiB
  available.
- Each task ends with `cargo test` for its named tests, `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check` passing; a part's last
  task runs `nix flake check`, weforge-method's `Checks:` line.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **A slow read skips one case, not the run.** No read a case makes can fail
   another case or the run; only the shared reads (Decision 7) are shared, and
   a case that needs a shared read that failed is skipped by name
   (Tasks 1.3, 2.1 to 2.6, 3.1).
2. **A standing condition is never mailed twice while its mail is open, and
   comes back once it has closed.** Every watcher's send carries a key with no
   time in it, and no state of the wake stops a send that the key would let
   through, except the five 6-hour cases and the park's read of its lane's own
   mail (Decision 5; Task 1.2).
3. **No pane text and no command in a mail.** The prompt's mail names the
   session and that a prompt waits (Task 2.3).
4. **A person's session is never answered.** No program answers a prompt; only
   the command `prompt answer` does, and it refuses nothing by itself, so the
   rule is the Mayor's and the liaison's words (Tasks 2.4, 2.7).
5. **The ladder's guards.** The Mayor is never restarted while attached, while
   waiting on a prompt, at a run whose prompt case was skipped, or twice for
   one mail (Task 2.5).
6. **The charge's metadata is gone.** No code, test fixture, fragment or help
   writes or reads `weforge.charge.hand` or `weforge.charge.at` after part 2
   (Tasks 2.1, 2.7).
7. **An order at a start that is not ready ends skipped, not failed,** and a
   failure after readiness still fails; an API that does not answer at all
   skips only the cases that read it (Decision 10; Task 1.4).
8. **One session, one case.** A session the sessions case reports is not
   reported again by the hands case (Decision 12; Task 2.2).

---

## What the plan established

The spec's part 0 asks for eight readings, run in a scratch city on the city's
own build of Gas City before any task was written. The record, with how each
was run and its evidence, is
`docs/superpowers/builds/native-watch-plan/readings.md`. The answers:

| The spec's reading | The answer | Reading |
| --- | --- | --- |
| A stable dedup key suppresses a send while its mail is open, and lets one through once it was read and closed | Yes; a read mail closes an hour after it was **sent**, at the controller's 5-minute sweep (spec revised) | 1 |
| The sweep's run with the new reads; how often a case times out | Today's run takes 49 s at the median and up to 101 s of a 100 s budget; 7.5 percent of runs fail, mostly on a 20 s call bound; the Mayor's inbox read takes 13 to 26 s; the new reads add about 15 to 20 s | 2 |
| Whether the controller's detection matches the destructive-command prompt | Yes; and Claude Code 2.1.322 withdraws that dialog itself after about two minutes (spec revised) | 3 |
| How the supervisor's API is reached, what it asks of a caller, what the list carries | `$GC_HOME/supervisor.toml`'s address, default `127.0.0.1:8372`; a write needs `X-GC-Request`; the city's list carries session and request IDs, one session's read carries the prompt, whose command field is the dialog's description line (spec revised); an answer by action and request ID, refused a second time | 4 |
| Where quarantine, a rate-limit hold and start failures are read | The session's record, an ephemeral row of the city's store, and a `startup-health-episode` record; not `gc session list` | 5 |
| How long `gc doctor`'s chosen checks take | Twelve checks in one call: 36 s on the live city | 6 |
| The unit as a notify unit; the watchdog's signal; the sessions after its restart | As the spec says: active on `READY=1`, restarted on a missed watchdog by the preserve path, the panes kept | 7 |
| The supervisor's record of its previous exit beside a controller's start | Not reliably: `clean` after a host's restart and after the watchdog's | 8 |

## Decisions this plan makes

Within the spec and its "Left to the planner and the builder", settled here so
that every brief can carry them. Each has its reason.

### The telling

1. **The wake keeps its program and gains forms.** The sweep, the prompt
   command and the doctor's order are forms of `weforge-wake`: `weforge-wake
   sweep`, `weforge-wake prompt list|answer`, `weforge-wake doctor`, and the
   existing `closed`. Reason: they share the wake's mail, its state and its
   reads, and a new program would add an installed name to every delivery's
   list (`docs/delivery.md`) for no separation that serves a reader.
2. **The supervisor's API is one module,** `src/supervisor_api.rs`: it reads
   `[supervisor] bind` and `port` from `$GC_HOME/supervisor.toml`, `GC_HOME`
   defaulting to `$HOME/.gc`, with `bind` `0.0.0.0` read as `127.0.0.1` and
   the defaults `127.0.0.1` and 8372 where the file or a key is absent; it
   calls `curl --silent --show-error --max-time <bound> --write-out
   '%{http_code}'`, sends `X-GC-Request: true` on every write, and returns the
   status and the body. Reason: reading 4; nothing in an order's environment
   names the address, and `gc` builds it so (`cmd/gc/cmd_supervisor_city.go:907-919`).
3. **The city's name for the API** is the name the supervisor registered it
   under: the entry of `$GC_HOME/cities.toml` whose `path` is the city's
   directory; where none matches, the city's `city.toml` `[workspace] name`,
   and where that is absent the directory's base name, as `gc init` names a
   city. The live city is registered as `weforge` and its `city.toml` names
   none. Reason: the API's routes are by the registered name, and reading two
   files costs no `gc` call where the sweep's time is short.
4. **An order's outcome is one module,** `src/outcome.rs`: `declare(env,
   Outcome::Skipped | Outcome::Partial, reason, scopes)` writes upstream's one
   JSON object, `{"outcome", "reason", "scopes": [{"scope", "reason"}]}`, to
   the file `GC_ORDER_OUTCOME_FILE` names, and does nothing where the variable
   is unset (a run by hand). Each scope is an object naming a case (Decision 8)
   and why it was skipped; upstream rejects any other field and decodes a
   malformed file as an unknown outcome (`internal/orders/exec_outcome.go:27-48`).
   The bridge's own writer (`src/bridge.rs:1316-1324`) moves into the module.
   Reason: upstream reads the file only from a run that exits 0 and records
   `order.skipped` with the outcome; the format is upstream's.
5. **One key for a condition.** Every sweep and doctor mail's dedup key is
   `weforge.wake.<case>.<digest>`, the digest the first 12 hex digits of the
   SHA-256 of the case's identity, which holds no time: a session's alias, and
   with it the prompt's request ID for a prompt (a hash of the dialog, not a
   store ID); a hand's alias; a park's step; a check's name; a meter's ID; a
   case's name for a case not watched; and, for a boot's report alone, the
   controller's start (one report for each start, by the spec). `closed` keeps
   its key for each incident, since a build's end is an event and not a
   condition. Where a condition holds at a run, the wake mails it unless a mail
   with its key is already open: it reads the open mail to the Mayor and to the
   liaison once at the run's start (`gc bd list --json -n 0 --type message
   --status open --assignee <name>`, as the parks case already reads it) and
   sends only for a key not among them, so that a standing condition costs no
   `gc mail send` while its mail is open; the send itself still carries the key,
   and upstream's suppression stands behind the read. A send that upstream
   suppresses is followed by no nudge, since the owed turn nudges any unread
   mail at two minutes (Decision 16). A park is also not mailed while its
   publish lane's own park mail is open, as today (`src/wake.rs:494-508`). Four
   cases repeat no oftener than every six hours, by `last_sent`: a check down,
   room where every line is held or parked, room with nothing queued, and room
   on the design meter told to the liaison, as the spec's table gives them; and
   a prompt in a session a person works in, told to the liaison (Decision 18).
   The wake's `Episode`, `Hand`, `Blocked`, `checks` and `unreadable` state
   retire; `room` keeps each meter's start of reading behind, for the quiet
   limit (Decision 22). Reason: the spec's "How a watcher tells", revised by
   reading 1; and a send and its nudge took 27.8 s on this host's store
   (`src/wake.rs:41-43`), which a run cannot spend on every standing condition.
6. **The budgets.** Part 1 changes the sweep's order to `timeout = "4m"` and
   keeps the run's budget at 100 seconds; part 2, installed when part 1's
   order is in force, raises the run's budget to 210 seconds, leaving 30 for
   saving and exit (The order). A `gc` read is bounded at 30 seconds, the
   Mayor's and the liaison's inbox reads at 45, the watchdog's bound for the
   same read; a send and its nudge keep 60. Each case has a ceiling of its own
   and stops at the earlier of its ceiling and the run's deadline: prompts
   20 s, the Mayor's ladder and the owed turns 60 s, sessions 30 s, hands 45 s,
   pool workers 20 s, parks 30 s, checks 20 s, the boot's report 45 s, room
   30 s, a stopped meter 10 s. They run in that order, the urgent first, so
   that a run short of time skips the least urgent; a case that has no time
   left when its turn comes is skipped like a case whose read failed.
   Reason: reading 2: the inbox read alone passes 20 s in a third of runs,
   the shared reads take 35 to 70 s, and the run already reaches its 100 s
   budget; four minutes still ends before the next 5-minute run. The ceilings
   are ceilings, not a sum: most cases take a few seconds where nothing is
   wrong.
7. **The shared reads,** made once at a run's start, each under its own bound:
   `gc rig list --json`, `gc session list --json`, each scope's open beads
   (`gc bd [--rig <rig>] list --json -n 0 --status open,in_progress,blocked`),
   and the open mail to the Mayor and the liaison (Decision 5). A case that
   needs one that failed is skipped. Reason: today they are read once, and a
   case must not re-read the store the run has read.
8. **A case skipped.** A case whose read fails or whose time ends is skipped:
   its state stands as it was, the others go on, and the run ends 0 with
   `outcome::declare(Partial, …)` naming the skipped cases, or `Skipped` where
   every case was skipped. A run in which none of the core cases, `prompts`,
   `owed`, `sessions` and `hands`, was skipped records its end in the wake's
   state as `last_complete`, which the watchdog reads (Decision 17); a case
   outside the core skipped again and again is the Mayor's, by the next rule,
   and never pages the operator. A case skipped at three runs in a row mails
   the Mayor, key `case-unwatched` and the case's name, that the case is not
   being watched; its count resets at its next run that completes it. The
   cases' names are fixed: `prompts`, `owed`, `sessions`, `hands`, `pool`,
   `parks`, `checks`, `boot`, `room`, `meter`. A key file the checks case
   cannot read is a skip of that case. Reason: the spec's "A watcher that
   cannot watch".
9. **What the wake keeps,** in `wake-sweep.json` in `state::city_dir`: `seq`,
   its cursor in the event log for the pool's events and the controller's
   starts (Decisions 14 and 20); `last_sent`, the time of the last send for
   each key of a 6-hour case; `restarted`, the IDs of the mail for which it
   has restarted the Mayor; `skips`, its count of runs in a row in which each
   case was skipped; `reported_start`, the controller's start it has reported;
   `charges`, each hand bead's parsed record by bead ID with the
   `comment_count` it was read at; `room`, each meter's start of reading
   behind; `owed`, as today; and `last_complete`. `wake-closed.json` keeps its
   cursor as today. Reason: the spec's list, and the caches Decisions 11 and
   22 need.
10. **A city not yet ready.** Each order's program first asks
    `GET /v0/city/<city>/health` with a 5-second bound. A 404 is a city the
    supervisor does not yet serve: its routes answer only from the controller's
    `OnStarted`, after the start's orders have run
    (`cmd/gc/city_runtime.go:659-666,745`, `internal/api/city_scope.go:76`).
    Then `closed --due` exits 1, not due, and keeps its cursor; `sweep`,
    `doctor`, `weforge-watchdog`, `weforge-capacity meter`, `weforge-pin` and
    `weforge-bridge` declare `Skipped` with the reason "the city is not yet
    ready" and exit 0. An API that does not answer at all, a refused
    connection or a timeout, is not a city starting: the sweep skips the cases
    that read the API, `prompts` and with it the ladder's reset, and every
    other case reads the stores and goes on, as the spec's "What fails" has it;
    the other programs go on as today. Where health answers and a later read
    fails, the run fails as today, so a failed order after a start still
    means a fault; `closed --due` that cannot read events once the city
    answers exits 0, as today, so that the run shows the failure. The watchdog
    skipping at a city that never comes up sends no ping, which is how the
    outside check hears of it. Reason: the spec's "The orders at a boot".

### Sessions

11. **A hand, its bead and its record.** A hand's bead is an open,
    in-progress or blocked bead whose assignee is a hand's alias:
    `weforge-method.<slug>` or `<rig>/weforge-method.<slug>`, `<slug>` not
    `liaison`. Its record is the newest comment whose first line is `Charge for
    <alias>` with the bead's assignee, read by `gc bd [--rig <rig>] comments
    <id> --json` only when the bead's `comment_count` differs from the cached
    one, and parsed by one function, `charge::record(comments, alias) ->
    Option<Charge { works: Alone | WithPerson, at: Utc }>`, by the form the
    fragment `weforge-method-charge-record` states. `at` is that comment's
    `created_at`, which is the clock for a hand that has not started: the
    record is written immediately before the assignment, by the role's steps.
    Reason: the spec's "The hands, by their assignment", and its "Left to the
    planner" on the clock and on who drives.
12. **The hands' cases.** For each hand's bead, with the hand's open session
    found among the session rows as `hand_session` finds one today:
    - *not started*: the bead's status `open`, no `started_at`, no open
      session, and `at` older than the quiet limit (15 minutes);
    - *gone*: the bead `in_progress` or `blocked` or with a `started_at`, and
      no open session, or a session that is stopped (`Phase::Stopped`);
    - *quiet*: a record that says `alone`, a live session, `last_active` older
      than the quiet limit, and the session not in the API's pending list;
    - *uncharged*: no readable record for the assignee, and, separately, an
      open session of the hand agent whose alias holds no open bead and no
      bead closed since the session was created, read for those sessions alone
      (`gc bd [--rig <rig>] list --json -n 0 --status closed --assignee <alias>
      --limit 1` in its rig's scope); a hand whose bead has closed waits for its
      close after the merge and is no fault. Each is mailed as a fault of its
      charging and the hand is treated as a person's.
    A starting session is neither gone nor unstarted, as today. A session the
    sessions case reports this run, quarantined, held or failing to start, is
    not reported by the hands case as well. Reason: the spec's cases, which no
    longer need the old `seen` flag: the claim's `started_at` says the hand
    once ran.
13. **A session that does not come back** is read from the session records,
    `gc bd list --json -n 0 --include-ephemeral --type session --status open`
    in the city's scope, and the start failures from `gc bd list --json -n 0
    --type startup-health-episode --status open` there. A record whose
    `sleep_reason` is `quarantine` or `context-churn` with a
    `quarantined_until` in the future is *quarantined*; `rate_limit`, *held for
    a rate limit*; `provider-terminal-error`, *stopped on a provider's error*;
    an open start-failure record with `startup_health_consecutive` of 2 or more
    is *failing to start*, named by `startup_health_session_name`. One key for
    each session and case. A pool worker's record is reported too. Reason:
    reading 5.
14. **The pool's cases** read the events after the sweep's own cursor `seq`
    in one call (`gc events --watch --after <seq> --timeout 1s`, every type,
    filtered by the wake: `execution.step_stalled`, `session.stranded` and
    `controller.started`), keep each stall's and stranding's subject until the next
    run, and mail the Mayor at that run for a stalled step whose bead is still
    in progress, or a stranded session still listed open. The cursor moves
    only past events the case has read whole. Reason: the spec's "A session
    that is alive and quiet" for a pool worker: what upstream has not cleared
    by the next run.
15. **The owed turn is one function,** `standing::owed(session, inbox, now)`:
    the unread mail in a standing session's inbox from another sender whose
    `created_at` is later than the session's `last_active`, with the oldest
    such mail's age. The sweep and the watchdog both call it. Reason: the
    spec's sign of a stuck Mayor, the same in both programs that act on it.
16. **The ladder.** For the Mayor: at 2 minutes owed the sweep nudges, as
    today; at 15 minutes it runs `gc --city <city> session reset mayor`, once
    for the oldest owed mail's ID, recorded in `restarted`, unless the Mayor's
    row says `attached`, its session is in the API's pending list, or the
    prompt case was skipped at this run. For the liaison, the nudge alone. The
    watchdog fails its Mayor condition where `standing::owed` gives a mail
    owed more than 30 minutes, beside its 60-minute rule for unread mail.
    Reason: the spec's "A Mayor that is itself stuck".
17. **The sweep's completed runs reach the watchdog.** The watchdog reads
    `last_complete` from `wake-sweep.json` in `state::city_dir` and fails a
    condition, "The sweep", where it is older than the limit, 60 minutes unless
    `WEFORGE_WATCHDOG_SWEEP_LIMIT` sets it (`<n>m`), or absent once
    the watchdog has itself run for the limit since its first run recorded in
    its own state. A completed run here is one in which the core cases ran
    (Decision 8). Reason: the spec's limit of 60 minutes to begin with. The
    spike measured each read and today's whole runs, not the sweep with its
    new cases, so it gives no ground to lower the limit: six days of today's
    sweep held two gaps past 30 minutes and one of 59, and a page to the
    operator for what is the Mayor's to mend is the cost the limit guards
    against. The Mayor may lower it by the watchdog's order's environment once
    the new sweep's gaps are on record (Left to the Mayor).
18. **The prompt's case and its owner.** The case reads the city's pending
    list. For each waiting session it finds the session's row and tells: a
    hand whose record says `alone` and a pool worker, to the Mayor; a hand a
    person works in, an uncharged hand, and the Mayor itself, to the liaison;
    the liaison, to the Mayor for its knowledge. The mail's subject and body
    name the alias and that a prompt waits, with `gc --city <city>
    weforge-method prompt list` to read it; key `prompt` with the alias and
    the prompt's request ID, so that a later prompt in the same session is
    mailed while the first one's mail stands read. The mail goes with
    `--notify` as every watcher's. A prompt in a hand a person works in, or in
    an uncharged hand, is told to the liaison and repeated no oftener than
    every six hours, by `last_sent`: the liaison reads its mail at once, its
    first mail has already brought the prompt to the operator, who alone can
    answer it, and six hours still catches a forgotten prompt (the liaison's
    answer of 2026-11-20). Reason: the spec's table, with the uncharged hand
    treated as a person's.
19. **The command.** `gc weforge-method prompt list [--json]` prints, for
    each waiting session, its alias, its kind of session (Decision 18's), the
    request ID, the options, and the last 40 lines of its pane as `gc session
    peek <alias> --lines 40` gives them. `gc weforge-method prompt answer
    <alias> approve|deny --request <id>` posts `{"action": …, "request_id": …}`
    and prints upstream's answer; a 409 is printed as refused and exits 1.
    Reason: reading 4: the command is read from the pane, the action names are
    upstream's, and the request ID keeps an answer to its prompt.
20. **The boot's report.** The sweep's first run that falls 5 minutes or more
    after the newest `controller.started` in the city's log, read with the
    pool's events after the sweep's cursor (Decision 14), so that no read of
    the whole log is made, and whose start
    is not `reported_start`, checks the four things of the spec's "The check
    after a boot" (the Mayor's and the liaison's sessions by
    `standing::running`; every hand's bead a session, from the hands' case;
    no session quarantined or failing to start, from the sessions' case; and
    `gc doctor --check beads-store,agent-sessions,order-firing-current --json`
    passing), and mails the Mayor one report, clean or naming what failed;
    then records the start. It carries nothing of the supervisor's previous
    exit (reading 8). Reason: the spec's design, and its "No separate order
    announces it".
21. **The doctor's order,** `orders/wake-doctor.toml`, cooldown 30 minutes,
    timeout 3 minutes, runs `weforge-wake doctor`: one `gc doctor --check
    <the twelve of reading 6> --json` call, and a mail to the Mayor for each
    check that fails, key `doctor` and the check's name; and the check of the
    wake's cursor: where `wake-closed.json`'s `last_at` is more than 15
    minutes old and `gc events --seq` is above its `last_seq`, the check
    `wake-closed-cursor` fails. The watchdog's bridge condition retires, since
    `order-firing-current` covers the bridge. Reason: the spec's "The doctor
    on a schedule", reading 6.

### Capacity

22. **Room's owners** follow the spec's table. The sweep reads the meters as
    `room_meters` does today and the card's lines. *Ready* is what today's
    case counts, a queued line neither held nor parked or a line the card
    marks idle (`Reason::Idle`: in build or deploy with no build running, and
    neither held nor parked, `src/capacity/pipeline.rs:262-268`), and an
    accepted fix batch not started (below); *held or parked*, every line held
    or parked and none ready; *nothing*, no line queued, idle, held or parked.
    Keys `room-ready`, `room-held` and `room-none` with the meter's ID. The
    design meter's case is `room-design`: to the Mayor where a line is in the
    stage `Briefed` or `Brainstorm`, or in `Plan` with its plan not merged, and
    to the liaison as a 6-hour case where none is. A meter is told only once it
    has read behind past the quiet limit, from `room`'s start for it, as today,
    so that the gap between a part's merge and the next part's sling, which the
    merge's own mail covers, mails nothing (`src/wake.rs:575-586`).
    **An accepted fix batch.** No text of the pack marks one, and a `fixes:`
    label alone names a backlog: at this plan's writing the city's scope held
    18 open beads so labelled and weforge-method's 17, nearly all unassigned,
    which would make every meter read behind "ready". The city already keeps a
    finding's stage as `weforge.stage` (`accepted`, `parked`, `waiting`,
    `expedite`), set by the Mayor, and names a batch by its `fixes:<repo>`
    label. So an accepted batch is the beads of one `fixes:<repo>` label whose
    `weforge.stage` is `accepted`, and it is ready work while none of those
    beads is assigned or in progress. The Mayor gave this answer on
    2026-11-20, so that the city keeps one record of a finding's stage.
    Reason: the spec's "Room on a meter".
23. **The design meter's word.** A meter within another gains a word of its
    own, by the same bands of the table worked on its own projection, and still
    no spare. The card shows it on its row. Reason: the spec's "Today that
    meter has no pace word, and gains one"; the bands are the city's already.
24. **A hold's owner.** A hold's reason, `weforge.capacity.hold`, opens with
    `mayor:` or `operator:`. The card shows the owner on the line's note; the
    notice of room names the lines held by the operator; a reason with neither
    is read as the Mayor's, and the card marks it `owner?` so the Mayor puts it
    right. Reason: the spec's "Holds", and its "exact form of a hold's
    reason".

### A restart and the host

25. **A planned restart is announced** by `gc mail send --all --notify` from the
    Mayor, at least 5 minutes ahead, with the subject `restart at <UTC>: <what
    restarts>`; `--notify` gives each running session a turn to read it, which
    `--all` alone does not (`cmd/gc/cmd_mail.go:1862-1864`). Reason: the
    spec's "Before a restart someone planned".
26. **The unit.** `Type=notify`, `NotifyAccess=main`, `WatchdogSec=10min`,
    `WatchdogSignal=SIGTERM`, `Restart=always` with `RestartPreventExitStatus=3`
    kept, everything else of the host's unit as it is. Reason: reading 7; the
    supervisor signals every 10 seconds between reconciles and has taken at
    most 3 minutes from its start to its cities' readiness, so 10 minutes
    leaves room above every interval the host has shown; and the planner's
    charge on the restart.

## Parts, in order

### Part 1: weforge-method, the telling

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.5 in order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge. It changes installed programs, so its
delivery is the programs' on Babbie before the pin moves (Task 6.1): the
deploy restarts Babbie, a planned restart, and the move after it restarts no
session. The part is done when its merge is on `main`: the API's
and the outcome's modules, the wake's one key for a condition with the repeat
of a standing one, each case's budget and failure, the orders' readiness, and
the crash wake retired with the texts that name it.

**Requirements**

1. The pack's programs reach the supervisor's API by one module and declare an
   order's outcome by one module.
2. Every watcher's mail carries one stable key for its condition and is sent
   at each run where the condition holds; the three 6-hour cases are repeated
   no oftener than every six hours.
3. Each case of the sweep has its own budget and failure; a run with a case
   skipped declares itself partial, one with every case skipped declares
   itself skipped, and a case skipped three runs in a row is told to the Mayor.
4. At a start of the city that is not yet ready, the build wake's check says
   not due and the pack's other orders end skipped.
5. The crash wake's order is retired, with every text that names it.

#### Task 1.1: the supervisor's API and the order's outcome

**Covers:** 1

**Files:**
- Create: `src/supervisor_api.rs`, `src/outcome.rs`
- Modify: `src/lib.rs`, `src/bridge.rs` (its outcome writer moves to the module)
- Test: `tests/supervisor_api.rs`, `tests/outcome.rs`, `tests/bridge.rs`

`supervisor_api` is Decisions 2 and 3: `Api::for_city(city, env)` finds the
address and the city's name; `get(path, bound)` and `post(path, json, bound)`
return `(status, body)` or an error naming what failed, never the address's
secrets (there are none on loopback, and none is read). `outcome` is Decision
4. The test double stands in for `curl` and records its arguments.

- [ ] **Step 1: Write the failing tests.**
  In `tests/supervisor_api.rs`: `the_address_is_read_from_gc_home`,
  `the_defaults_stand_where_the_file_is_absent`, `an_any_address_bind_is_read_as_loopback`,
  `the_city_s_name_is_its_registered_name`, `a_write_carries_the_request_header`
  (the double's recorded arguments hold `X-GC-Request: true` for a post and
  not for a get), and `a_status_and_body_are_returned` (the double answers
  `{"ok":1}` and `409`). In `tests/outcome.rs`: `a_skip_writes_upstream_s_object`
  (the file holds `{"outcome":"skipped","reason":…,"scopes":[]}`),
  `a_partial_names_its_scopes` (each scope an object with `scope` and
  `reason`, and no other field), and `no_variable_writes_nothing`; the
  bridge's tests of its outcome pass unchanged.
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test supervisor_api --test outcome`.
- [ ] **Step 3: Write the modules.**
  `curl` is run by `process::run_bounded` with `--max-time` the bound's
  seconds; the status is read from `--write-out`'s last line.
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test supervisor_api --test outcome` passes, and `cargo
clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

#### Task 1.2: one key for a condition, and the repeat

**Covers:** 2

**Files:**
- Modify: `src/wake.rs`
- Test: `tests/wake.rs`

The sweep's `sweep_mail` takes the case and the identity and no start
(Decision 5). The episodes retire: a check down, a hand's case, a park and a
meter behind are each mailed at every run where they hold and no mail with
their key is open, by the run's one read of the open mail, and `follow` nudges
only a send that upstream did not suppress and did not nudge. The park keeps
its read of its lane's own mail. A meter keeps its start of reading behind for
the quiet limit. The 6-hour cases,
a check down among them in this part, send only where `last_sent` for the key
is absent or six hours old, and record it when the send was not suppressed.
`hand_mail_exists` and the old state's migration retire; a state file of the
old shape is read for `owed` and the cursor and the rest dropped. `closed` is
unchanged.

- [ ] **Step 1: Turn the episode tests into condition tests, and write the new ones.**
  The tests of `tests/wake.rs` that assert a mail is sent once per episode
  become tests that it is sent at each run while its condition holds, with the
  same key each time: `a_standing_check_is_sent_with_one_key_at_each_run`,
  `a_suppressed_send_is_not_nudged`, `a_check_down_is_repeated_no_oftener_than_six_hours`
  (two runs an hour apart send once, a run six hours on sends again, the
  double answering the first send `already_done: false`),
  `an_open_key_makes_no_send` (the open mail holds the key; the double records
  no `mail send`), `a_park_is_not_mailed_while_its_lane_s_mail_is_open`,
  `a_meter_behind_waits_the_quiet_limit`, and `a_key_holds_no_time` (two runs
  with different clocks send one key). Tests of the old state's migration are
  removed.
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test wake`.
- [ ] **Step 3: Write the keys and the repeat.**
- [ ] **Step 4: Run them and see them pass,** with `tests/wake.rs` whole.

Verify: `cargo test --test wake` passes, no key the wake sends holds a time
except a boot's report's (none yet), and clippy and fmt pass.

#### Task 1.3: each case's budget and failure

**Covers:** 3

**Files:**
- Modify: `src/wake.rs`, `orders/wake-sweep.toml`
- Test: `tests/wake.rs`, `tests/order.rs`

Decisions 6, 7 and 8, with the run's budget kept at 100 seconds in this part
(The order). The sweep becomes the shared reads, then a list of cases,
each a function given the shared reads, the state and its own deadline, and
returning `Done` or `Skipped(reason)`. Today's cases are `owed`, `hands`,
`parks`, `checks` and `room`; parts 2 and 3 add the others. The run's output
keeps one line for each mail and nudge as today, and adds `skipped: <case>:
<reason>` for each case skipped. `last_complete` and `skips` are kept.

- [ ] **Step 1: Write the failing tests.**
  `one_slow_read_skips_one_case` (the double makes `mail inbox mayor` time
  out; the checks and parks cases still mail, the run exits 0, and the outcome
  file names `owed`), `a_failed_shared_read_skips_the_cases_that_need_it`
  (`session list` fails: `owed` and `hands` skipped, `checks` done),
  `every_case_skipped_is_a_skipped_run`, `a_case_past_the_run_s_time_is_skipped`,
  `a_completed_run_is_one_whose_core_cases_ran`,
  `a_case_skipped_three_runs_in_a_row_is_told`
  (the third run mails `case-unwatched` with the case's name, the fourth does
  not mail it again while it is open, a completed run resets the count), and
  `a_completed_run_is_recorded`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the cases and their budgets.**
  Change `orders/wake-sweep.toml`'s `timeout` to `"4m"` and its comment to
  say why, and `tests/order.rs`'s assertion of the sweep's timeout with it.
- [ ] **Step 4: Run them and see them pass,** with `tests/wake.rs` and
  `tests/order.rs` whole.

Verify: `cargo test --test wake --test order` passes, and clippy and fmt
pass.

#### Task 1.4: the orders at a start that is not yet ready

**Covers:** 4

**Files:**
- Modify: `src/wake.rs`, `src/watchdog.rs`, `src/capacity.rs` (the meter's
  entry), `src/pin.rs`, `src/bridge.rs`, `orders/wake-closed.toml` (its
  comment)
- Test: `tests/wake.rs`, `tests/watchdog.rs`, `tests/capacity_meter.rs`,
  `tests/pin.rs`, `tests/bridge.rs`

Decision 10, by one function `supervisor_api::city_ready(city, env) ->
Ready | NotYet | NoAnswer` that each program calls first: `NotYet` for a 404,
`NoAnswer` for a refused connection or a timeout. Only the sweep acts on
`NoAnswer`, and only in part 2, whose cases read the API; here it is passed
by. Each program's existing tests keep a double
answering health ready; the new tests answer it not ready.

- [ ] **Step 1: Write the failing tests.**
  For each program: `a_city_not_yet_ready_ends_skipped` (exit 0, the outcome
  file says skipped, no other `gc` call made). For the wake's check:
  `the_check_is_not_due_while_the_city_starts` (exit 1, the cursor unchanged)
  and `the_check_is_due_on_a_failed_read_once_the_city_answers` (exit 0, as
  today); for each program, `no_answer_is_not_a_city_starting` (the run goes
  on as today).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the readiness checks.**
- [ ] **Step 4: Run them and see them pass,** with each program's tests whole.

Verify: the named test files pass, and clippy and fmt pass.

#### Task 1.5: the crash wake retired

**Covers:** 5

**Files:**
- Delete: `orders/wake-crashed.toml`
- Modify: `src/wake.rs`, `src/bin/wake.rs`, `docs/delivery.md`, `README.md`,
  `docs/roadmap.md`
- Test: `tests/wake.rs`, `tests/order.rs`

`Command::Crashed`, `crashed()` and its state file retire; `weforge-wake
crashed` is refused as an unknown form. `docs/delivery.md` drops `wake-crashed`
from the orders a delivery checks and from what an event order's first run
prints; the README's account of the wake says that a session that dies is
restarted by the controller and that the sweep reports one that does not come
back (part 2 delivers that case; until then the README says so of the
controller alone). The roadmap's lines on the wake's orders say the same
(`docs/roadmap.md:85-86` at this plan's writing). The Mayor's role's line on a crashed session changes in
Task 2.7, with the rest of its section. ADR 0024's amendment is Task 4.3's
record.

- [ ] **Step 1: Change the tests.**
  Remove the crash wake's tests from `tests/wake.rs` and the crash order's
  test from `tests/order.rs`, and add to `tests/wake.rs`
  `the_crash_form_is_refused`, which runs `weforge-wake crashed` and reads
  exit 2.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Remove the form and the order, and write the texts.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`.

Verify: `cargo test` passes whole; `grep -rn 'wake-crashed\|session.crashed'
src orders docs/delivery.md docs/roadmap.md README.md` finds nothing; `nix flake check`
passes.

### Part 2: weforge-method, sessions

Repository weforge-method, rig `weforge-method`, as part 1. One convoy over
Tasks 2.1 to 2.7 in order. It changes installed programs and the Mayor's
fragment, the liaison's prompt and the hand's prompt, so its delivery is the
programs' first, a planned restart of Babbie, after the proof in a scratch city
(Task 6.2), and then the pin's move, gated (Task 6.1): the Mayor, the liaison
and every running hand restart again at the move. The part is done when its
merge is on `main`: the prompt command, the sweep's cases for sessions, hands,
prompts and the pool, the Mayor's ladder, the boot's report, the doctor's
order, the watchdog's rules, the charge's metadata gone, and the words that say
who answers a prompt.

**Requirements**

1. The sweep reads the hands from their beads' assignment and their charge's
   record; the charge's metadata is written and read nowhere.
2. The sweep tells the Mayor of a session that does not come back, a stalled
   step and a stranded worker that upstream has not cleared.
3. The sweep tells a waiting prompt to its owner by the spec's table.
4. `gc weforge-method prompt` lists the sessions that wait on a prompt, with
   the dialog each shows, and answers one by its request ID.
5. A Mayor that owes a turn is nudged at 2 minutes, restarted at 15 and
   reported outside at 30; the watchdog fails when the sweep has completed no
   run of its core cases for 60 minutes.
6. The doctor runs every 30 minutes and tells each failing check and a wake
   whose cursor stands; the sweep reports each start of the city once.
7. The Mayor's role, the liaison's prompt and the hand's prompt say who
   answers a prompt and what a refused removal leaves; the texts that named
   the charge's metadata no longer do.

#### Task 2.1: the hands by their assignment, and the metadata retired

**Covers:** 1

**Files:**
- Create: `src/charge.rs`
- Modify: `src/wake.rs`, `src/capacity/pipeline.rs`, `src/own_pack/hooks.rs`,
  `src/close/hand.rs`, `commands/close/help.md`, `src/lib.rs`
- Test: `tests/charge.rs`, `tests/wake.rs`, `tests/capacity_pipeline.rs`,
  `tests/capacity_card.rs`, `tests/strategy.rs`, `tests/close_hand.rs`, and
  the fixtures `tests/fixtures/strategy/rig.json` and `city.json`

Decisions 11 and 12. The card's count of running hands counts the distinct
hand aliases among the assignees of open, in-progress and blocked beads that
are not a brainstorm's phase; the strategy hook attributes a hand's mail by
the beads assigned to the mail's sender; the close releases the alias's beads
with the keys it lists today less the two charge keys. Every fixture that sets
`weforge.charge.hand` sets the bead's `assignee` instead. This task also raises
the sweep's run budget to 210 seconds (Decision 6), since part 1's order,
in force when this part is installed, gives four minutes.

- [ ] **Step 1: Write the failing tests, and turn the old ones.**
  In `tests/charge.rs`: `the_newest_record_for_the_alias_governs`,
  `a_record_for_another_alias_is_passed_by`, `a_record_not_in_the_form_is_none`,
  `works_alone_and_with_a_person_are_read`, and `the_record_s_time_is_its_comment_s`.
  In `tests/wake.rs`, the hand tests read the assignment and the record: one
  test for each case of Decision 12, `a_person_s_hand_is_never_quiet`,
  `a_starting_session_is_neither_gone_nor_unstarted`,
  `a_hand_whose_bead_closed_is_not_uncharged`,
  `the_record_is_read_again_only_when_its_comments_change` (the double counts
  `comments` calls), and the malformed-charge tests removed. The pipeline's,
  card's, strategy's and close's tests use assignees.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the record's parser, the cases and the readers.**
- [ ] **Step 4: Run them and see them pass.**

Verify: the named tests pass; `grep -rn 'weforge\.charge\.' src tests
commands` finds nothing; clippy and fmt pass.

#### Task 2.2: sessions that do not come back, and the pool

**Covers:** 2

**Files:**
- Modify: `src/wake.rs`
- Test: `tests/wake.rs`

Decisions 13 and 14, as the cases `sessions` and `pool`. The session records
and the start failures are read inside the `sessions` case, not as shared
reads, so that a slow read skips that case alone. The case runs before the
hands' case reads its sessions, and a session it reports is passed by there
(Decision 12).

- [ ] **Step 1: Write the failing tests.**
  One test for each of the four states of Decision 13, each mailing the Mayor
  once with the alias and a key that holds no time;
  `a_quarantine_past_its_time_is_not_reported`;
  `a_quarantined_hand_is_reported_once`, by this case and not as gone;
  `a_stalled_step_cleared_by_the_next_run_is_not_reported`;
  `a_stalled_step_still_held_is_reported`;
  `a_stranded_worker_still_listed_is_reported`; and
  `the_pool_s_cursor_moves_only_past_events_read_whole`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the cases.**
- [ ] **Step 4: Run them and see them pass,** with `tests/wake.rs` whole.

Verify: `cargo test --test wake` passes, and clippy and fmt pass.

#### Task 2.3: the prompt's case

**Covers:** 3

**Files:**
- Modify: `src/wake.rs`
- Test: `tests/wake.rs`

Decision 18, as the case `prompts`, run first. A pending list that cannot be
read, the API not answering among the reasons (Decision 10), skips the case,
which Task 2.5's ladder reads.

- [ ] **Step 1: Write the failing tests.**
  One test for each row of the spec's table and the uncharged hand, each
  asserting the recipient and that the mail holds the alias and none of the
  pane's or the prompt's text (the double's pending prompt carries a marker
  string the test looks for in every send's arguments); and
  `a_prompt_answered_between_runs_is_not_mailed_again`;
  `a_person_s_prompt_returns_to_the_liaison_after_six_hours`;
  `a_second_prompt_in_one_session_is_mailed` (the first prompt's mail read and
  open, a new request ID); and `an_api_that_does_not_answer_skips_only_this_case`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the case.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test wake` passes, and clippy and fmt pass.

#### Task 2.4: `gc weforge-method prompt`

**Covers:** 4

**Files:**
- Modify: `src/wake.rs` (or a module `src/wake/prompt.rs` it owns), `src/bin/wake.rs`
- Create: `commands/prompt/run.sh`, `commands/prompt/help.md`
- Test: `tests/prompt.rs`

Decision 19. `run.sh` is `exec weforge-wake prompt "$@"`. The kind of each
session is Decision 18's, by the session's row, the hands' records and the
standing names, read by the same functions the sweep's cases use.

- [ ] **Step 1: Write the failing tests.**
  `the_list_shows_each_waiting_session_s_pane` (the double's pending list holds
  two sessions; the output names both aliases, their kinds and request IDs, and
  the double's `session peek` text), `the_list_is_json_with_its_flag`,
  `an_answer_posts_the_action_and_request`, `a_refused_answer_exits_1`
  (the double answers 409), `an_unknown_action_is_refused_before_any_call`,
  and `a_help_file_exists_for_each_form`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the command and its help.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test prompt` passes, and clippy and fmt pass.

#### Task 2.5: the Mayor's ladder and the watchdog's rules

**Covers:** 5

**Files:**
- Modify: `src/standing.rs`, `src/wake.rs`, `src/watchdog.rs`, `orders/watchdog.toml` (its comment)
- Test: `tests/standing.rs`, `tests/wake.rs`, `tests/watchdog.rs`

Decisions 15, 16 and 17. The case `owed` holds the ladder. The watchdog's
conditions become: 1 the Mayor (its session, the 60-minute rule, the
30-minute owed turn, a passed proposal still open), 2 the store, 3 the
escalations, 4 the sweep; the bridge's condition retires with its constant.

- [ ] **Step 1: Write the failing tests.**
  `tests/standing.rs`: `mail_before_the_last_activity_is_not_owed`,
  `mail_from_the_session_itself_is_not_owed`, `the_oldest_owed_mail_s_age_is_given`.
  `tests/wake.rs`: `an_owed_turn_is_nudged_at_two_minutes`,
  `an_owed_turn_resets_the_mayor_at_fifteen`, `the_reset_is_made_once_for_a_mail`,
  `an_attached_mayor_is_not_reset`, `a_mayor_waiting_on_a_prompt_is_not_reset`,
  `no_reset_at_a_run_whose_prompt_case_was_skipped`, and
  `the_liaison_is_nudged_and_never_reset`.
  `tests/watchdog.rs`: `a_turn_owed_thirty_minutes_fails_the_mayor`,
  `a_sweep_with_no_completed_run_for_sixty_minutes_fails`,
  `a_partial_run_whose_core_cases_ran_counts`,
  `a_first_run_waits_for_the_sweep`, and the bridge's tests removed.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the ladder and the rules.**
- [ ] **Step 4: Run them and see them pass,** with `tests/watchdog_lifecycle.rs`.

Verify: the named tests pass, and clippy and fmt pass.

#### Task 2.6: the boot's report and the doctor's order

**Covers:** 6

**Files:**
- Create: `orders/wake-doctor.toml`
- Modify: `src/wake.rs`, `src/bin/wake.rs`, `docs/delivery.md`
- Test: `tests/wake.rs`, `tests/order.rs`

Decisions 20 and 21. The boot's report is the case `boot`, run after the
hands and the sessions so that it reads their results. `docs/delivery.md`
names `wake-doctor` among the orders a delivery checks.

- [ ] **Step 1: Write the failing tests.**
  `a_start_is_reported_once` (two runs after one `controller.started`, one
  report), `a_start_under_five_minutes_old_waits`,
  `the_report_names_what_failed` (the liaison not running, a hand's bead
  without a session), `a_clean_start_says_so`; for `weforge-wake doctor`:
  `each_failing_check_is_mailed_by_its_name`, `a_passing_doctor_mails_nothing`,
  `a_standing_cursor_fails_its_check`, `a_cursor_at_the_head_passes`; in
  `tests/order.rs`, `the_doctor_order_runs_the_wake_every_thirty_minutes`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the case, the form and the order.**
- [ ] **Step 4: Run them and see them pass.**

Verify: the named tests pass, and clippy and fmt pass.

#### Task 2.7: the words on prompts and hands

**Covers:** 7

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `template-fragments/weforge-method-charge-record.template.md`,
  `agents/liaison/prompt.template.md`, `agents/hand/prompt.template.md`,
  `README.md`, `docs/roadmap.md`, `docs/upstream/departures.md`
- Test: `tests/fragment.rs`, `tests/liaison.rs`, `tests/hand.rs`

The Mayor's section "Hands and work that stops" loses the charge's metadata
and its step, and gains: a prompt in a session that works alone is the Mayor's
to answer, read with `prompt list`, approved where harmless and within the
work's charge, declined or brought to the operator otherwise, and never one in
a session a person works in, whatever the command, with the operator's reason
(the spec's "What the operator chose"); a removal Claude Code reserves to a
person is never harmless; a quiet, gone, unstarted or uncharged hand and a
session that does not come back, each with what the Mayor does; and the line
on a crashed session goes. The liaison's prompt gains the spec's passages 2 and
3 of "The passages that change the liaison's prompt", rendering the operator's
decisions and adding no rule. The hand's prompt gains, for a hand that works
alone, that a command Claude Code refused and left to a person is written in
the note on its bead, what and why, where the Mayor reads it. The README's
account of charging a hand loses the metadata, and the roadmap's line on
charged hands says they are read from their assignment. The ledger's row for the
Mayor's charge metadata leaves (the spec's "The ledger").

- [ ] **Step 1: Turn the tests that pin these passages.**
  `tests/fragment.rs`'s assertions of the charge-metadata command and its
  phrases are removed, and replaced by machinery tests: the Mayor's fragment
  renders, its section on hands is present, and the charge-record fragment is
  rendered in it from its one source. The liaison's and the hand's prompt tests
  assert that each renders and each section is present, never its words.
- [ ] **Step 2: Run them and see the replaced tests fail on the old text where they test machinery that changes.**
- [ ] **Step 3: Write the passages.**
- [ ] **Step 4: Run the tests, then `nix flake check`.**

Verify: `cargo test` passes whole; `grep -rn 'weforge\.charge\.' .
--exclude-dir=docs --exclude-dir=target` finds nothing outside
`docs/superpowers/` and `docs/evidence/`; `nix flake check` passes.

### Part 3: weforge-method, capacity

Repository weforge-method, rig `weforge-method`, as part 1. One convoy over
Tasks 3.1 to 3.3 in order. It changes installed programs and the Mayor's
fragment: its deploy is a planned restart of Babbie, and the Mayor restarts
again at the pin's move, gated (Task 6.1).
The part is done when its merge is on `main`: room told to its owner in each
case, the design meter's word, a stopped meter told, and a hold's owner named.

**Requirements**

1. Room is told to the Mayor where there is work it may start and to the
   liaison where there is none, again while it stands, in the four cases of
   the spec's table, with an accepted fix batch counted as ready work.
2. The design model's meter has a pace word, and a meter whose readings are
   more than two hours old, or whose reader fails, is told to the Mayor.
3. A hold's reason names its owner, in the card, the notice of room and the
   Mayor's role.

#### Task 3.1: room's owners

**Covers:** 1

**Files:**
- Modify: `src/wake.rs`, `src/capacity/pipeline.rs`
- Test: `tests/wake.rs`, `tests/capacity_pipeline.rs`

Decision 22, as the case `room`. The pipeline gains `fix_batches_ready(stores)`,
which the card does not print and the case reads.

- [ ] **Step 1: Write the failing tests.**
  One test for each row of the spec's table and its recipient, with its key
  and its cadence (the 6-hour rows send once in six hours, the hourly rows at
  each run while unsuppressed); `an_accepted_fix_batch_is_ready_work`;
  `a_batch_with_an_assigned_bead_is_not`;
  `a_batch_not_accepted_is_not`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the case.**
- [ ] **Step 4: Run them and see them pass.**

Verify: the named tests pass, and clippy and fmt pass.

#### Task 3.2: the design meter's word, and a stopped meter

**Covers:** 2

**Files:**
- Modify: `src/capacity/burn.rs`, `src/capacity/card.rs`, `src/wake.rs`
- Test: `tests/capacity_meter.rs`, `tests/capacity_card.rs`, `tests/wake.rs`

Decision 23; and the case `meter`, which mails the Mayor, key `meter-stopped`
with the meter's ID, where a meter's newest reading is more than two hours old,
or the readings cannot be read, at each run under the general rule; the spec
names no longer cadence for it.

- [ ] **Step 1: Write the failing tests.**
  `a_meter_within_another_has_its_own_word`, `it_still_adds_no_spare`, the
  card's row carrying it, `a_meter_two_hours_old_is_told`,
  `an_unreadable_reader_is_told`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write them.**
- [ ] **Step 4: Run them and see them pass,** with the capacity tests whole.

Verify: the named tests and every capacity test pass, and clippy and fmt pass.

#### Task 3.3: a hold's owner

**Covers:** 3

**Files:**
- Modify: `src/capacity/pipeline.rs`, `src/capacity/card.rs`, `src/wake.rs`,
  `template-fragments/weforge-method-mayor.template.md` (its section
  "Capacity")
- Test: `tests/capacity_card.rs`, `tests/wake.rs`, `tests/fragment.rs`

Decision 24. The Mayor's section "Capacity" says how a hold's reason opens,
that the Mayor lifts its own, and that a hold of the operator's stays until
the operator lifts it through the liaison, with the spec's reason.

- [ ] **Step 1: Write the failing tests.**
  `a_hold_s_owner_is_shown`, `a_reason_with_no_owner_is_marked`,
  `the_notice_of_room_names_the_operator_s_holds`; `tests/fragment.rs`'s
  machinery test that the section is present.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write them.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`.

Verify: `cargo test` passes whole, and `nix flake check` passes.

### Part 4: weforge-method, the words

Repository weforge-method, rig `weforge-method`, as part 1. One convoy over
Tasks 4.1 to 4.3 in order. It changes no program. It changes the Mayor's
fragment, the liaison's prompt and the hand's prompt, so its delivery is the
pin's move, gated (Task 6.1): the Mayor, the liaison and every running hand
restart at the move. The part is done when its merge is on `main`: the words on
a restart, the ledger's three parts, the decision record, the roadmap, and the
texts that name what this change retires.

**Requirements**

1. The Mayor's role says how a planned restart is announced, what the boot's
   report asks of it, and what handled means for a watcher's mail; the hand's
   and the liaison's prompts say what the announcement means for each.
2. The ledger of departures holds the departures kept, what the city adds where
   upstream has nothing, and upstream's optional layer not taken.
3. A decision record says the city's watch is Gas City's, and amends ADR 0024
   and cites ADR 0033; the roadmap and every text that named the crash wake or
   the charge's metadata say what is now true.

#### Task 4.1: the words on a restart

**Covers:** 1

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/hand/prompt.template.md`, `agents/liaison/prompt.template.md`
- Test: `tests/fragment.rs`, `tests/hand.rs`, `tests/liaison.rs`

The Mayor's role gains: a planned restart is asked of the liaison first and
announced by Decision 25's broadcast at least 5 minutes ahead, going ahead at
the time given with nothing gated on any answer; the boot's report is read,
a hand reported gone started again by the charging steps, a start the Mayor's
own handoff note does not expect told to the liaison, and the result given to
the liaison; and a watcher's mail is handled once it is read and its decision
recorded, and marked read then, since its repeat is what keeps a standing
condition in front of the Mayor. Its rule that no one attaches before the city
reports it has started stays. The hand's prompt gains that a restart's mail
asks it to finish its step and write its note. The liaison's prompt gains the
spec's passage 1, rendering the operator's decisions and adding no rule.

- [ ] **Step 1: Write the machinery tests.**
  Each text renders, and each new section is present by its heading.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the passages.**
- [ ] **Step 4: Run them and see them pass.**

Verify: the named tests pass.

#### Task 4.2: the ledger's three parts

**Covers:** 2

**Files:**
- Modify: `docs/upstream/departures.md`
- Test: `tests/upstream.rs`

The table gains the four departures of the spec's "The ledger", the unit's in
the words revised by the spike; the two new parts follow it as the spec gives
them. `tests/upstream.rs`'s machinery test reads that each row of the table
has its four cells and that the two parts are present by their headings.

- [ ] **Step 1: Write the machinery test.**
- [ ] **Step 2: Run it and see it fail.**
- [ ] **Step 3: Write the ledger.**
- [ ] **Step 4: Run it and see it pass.**

Verify: `cargo test --test upstream` passes.

#### Task 4.3: the record, the roadmap and the texts that name what retires

**Covers:** 3

**Files:**
- Create: `docs/adr/0034-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md`
- Modify: `docs/roadmap.md`, `README.md`
- Test: `tests/pack.rs`

The record, Proposed, is the spec's "The record of this decision": the
watch is Gas City's; the watchers read upstream's signals and tell in
upstream's form; the city runs no patrol agent; it amends ADR 0024 (the crash
wake retires, the build wake keeps its condition and cursor with the reason in
the ledger, one key for a condition) and cites ADR 0033 for the ledger. Its
number is the next free one at integration; a test finds it by its title. The
roadmap says what the city's watch now does. The plan checks weforge-commons'
texts for the charge's metadata and the crash wake's mail, as the spec asks,
and found them in none of its Markdown at this plan's writing (`grep -rln
'weforge\.charge\.\|wake-crashed\|session.crashed'` over its `*.md`); the task
checks again and, where a text names one, files a request of that repository
by the radicle skill instead of changing it here.

- [ ] **Step 1: Write the machinery test.**
  The record is present by its title, with a status line and the two records
  it amends and cites linked.
- [ ] **Step 2: Run it and see it fail.**
- [ ] **Step 3: Write the record, the roadmap and the README.**
- [ ] **Step 4: Run the tests, then `nix flake check`.**

Verify: `cargo test` passes whole; a search of a checkout of weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) for the two names finds none, or each
hit is filed; `nix flake check` passes.

### Part 5: pentaxis93-nix-config, the supervisor's unit

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, public,
default branch `main`. Not a rig: the part is created beneath the change's
epic in the city's scope, labelled `member:pentaxis93-nix-config`, and the
Mayor charges a hand with it by the planning moment's form (the derive
command's help), the hand working alone in a worktree of that repository. The
hand opens and merges the repository's patch by the radicle skill; the deploy
is the Mayor's (Task 6.4). The part is done when its merge is on `main`.

**Requirements**

1. The host's unit for Gas City's supervisor is a notify unit with a watchdog
   interval and its signal, and restarts on any exit except a duplicate's
   exit 3.

#### Task 5.1: the unit

**Covers:** 1

**Files:**
- Modify: `modules/gascity.nix`
- Test: `checks/babbie.nix`

Decision 26. The unit's comment says why each line is there: the watchdog for
a supervisor that hangs, the signal the one the supervisor answers by its
preserve path, the restart on any exit for a supervisor that exits cleanly by
mistake, and upstream's own refusal of exit 3. The module's `restartIfChanged`
and `stopIfChanged` stay false, so the deploy changes nothing running until
the Mayor's planned restart.

- [ ] **Step 1: Write the failing check.**
  In `checks/babbie.nix`, the machine's test reads `systemctl --user show
  gascity -p Type -p WatchdogUSec -p Restart -p WatchdogSignal` for the
  operator's user and expects `notify`, `10min`, `always` and `15` (SIGTERM).
- [ ] **Step 2: Run it and see it fail.**
  The repository's own check, by its `AGENTS.md`.
- [ ] **Step 3: Write the unit.**
- [ ] **Step 4: Run it and see it pass.**

Verify: the repository's checks pass.

### Part 6: weforge, the city: the deliveries, the proof, the host's restart and the completion

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`. The Mayor's, in the city's scope
beneath the change's epic. Task 6.2 is a hand's, started by the Mayor with
`--no-attach` and charged by its three steps; the deploys are the Mayor's under
the operator's standing decision on deploys; the operator is told through the
liaison where a session they work in restarts. Done when the change's
completion, the spec's "Completion", is recorded on the epic.

**Requirements**

1. Each of parts 1 to 4 is delivered: its programs on Babbie where it has
   any, the pin moved, every restart planned and announced, the liaison's
   rendered passages read by the liaison first, and the city watched after
   each.
2. A scratch city shows what rests on Gas City's behaviour before WeForge's
   city takes part 2.
3. The charge's metadata is removed from every open bead that still holds it,
   at part 2's delivery.
4. Part 5's unit is in force, and the old poller lock files are removed at
   the supervisor's stop before its deploy.
5. Each present capacity hold's reason opens with its owner, at part 3's
   delivery.
6. The requests to upstream are filed as the alignment reaches them, and the
   completion is recorded.

#### Task 6.1: each part's delivery (the Mayor; the deploy)

**Covers:** 1

After each of parts 1 to 4 merges: deliver it by `docs/delivery.md`, its
programs first where it has any, so that the pin, which follows the pack only
once its programs are installed (ADR 0031), is not held behind it. Every deploy
restarts Babbie, and a move that changes a session's prompt restarts that
session (The order's table): before each, ask the liaison first, have the
standing sessions hand off, and announce it by Decision 25's broadcast at least
5 minutes ahead. Before the pin's move of parts 2 and 4, the liaison reads the
rendered passages of its own prompt in the merged pack (`gc --city <city>
prime liaison` or the template at the merge), and anything in them beyond the
operator's recorded decisions goes to the operator before the move, as the
spec's "The passages that change the liaison's prompt" and ADR 0032 require.
After each move, read that the city is watched: `gc --city <city> order list`
lists the part's orders and not the retired one, and the sweep's next run's
output holds no skipped case it did not hold before. The sweep's runs between
part 1's deploy and its pin's move run the old order's two minutes with
today's budget, which part 1 keeps for that reason (Decision 6). Record on the
epic, for each part, the merge delivered, the installed build and the pin's
commit.

Verify: `packs.lock` names part 4's merge or later, and `gc --city <city>
order list` lists `wake-closed`, `wake-sweep`, `wake-doctor`, `watchdog`,
`bridge`, `pin` and `capacity-meter`, and not `wake-crashed`.

#### Task 6.2: the proof in a scratch city (a hand)

**Covers:** 2

After part 2 merges and before its delivery, a hand in weforge-method makes a
scratch city as the plan's spike made its own (reading "How it ran"), under
`/var/mnt/scratch/native-watch/proof/`, on the city's build of Gas City,
importing the pack at part 2's merge with its programs first on the scratch
city's `PATH`, a stand-in for the harness, and the `prompter` stand-in of the
spike. It shows, as the spec's "What the tests hold" asks of a scratch city:

1. at a start of the controller, the build wake's check says not due and no
   order of the pack fails, and the sweep's boot report reaches the scratch
   Mayor once;
2. a standing condition's mail comes back once it was read and closed, under a
   short `[mail] retention_ttl`, and not while it is open;
3. a prompt seen by the sweep, mailed to its owner, listed by `prompt list`
   with its dialog, and answered by `prompt answer`;
4. a scratch Mayor whose stand-in shows no activity, nudged at its owed turn:
   whether the sweep's nudge moves its `last_active` (upstream discounts its
   own keystroke echo only within 3 seconds of an in-process record,
   `internal/runtime/tmux/tmux.go:3501-3523`), and the reset at 15 minutes
   following where it does not.

Where item 4 shows that the nudge counts as activity, the ladder cannot see a
stuck Mayor, and the hand stops and reports it to the Mayor before part 2 is
delivered. The record is `docs/superpowers/builds/native-watch-proof/readings.md`,
committed by the hand to weforge-method by the radicle skill. The live city is
not touched.

Verify: the record holds each item's reading, and the scratch city, its
supervisor and its tmux server are stopped.

#### Task 6.3: the charge's metadata removed (the Mayor)

**Covers:** 3

Right after part 2's pin moves, list the open, in-progress and blocked beads
in every scope that hold `weforge.charge.hand` or `weforge.charge.at`, and
remove both keys from each in one update with `--unset-metadata`. Each such
bead's charge's record and assignment stand. Record the count on the epic.

Verify: the same listing finds none.

#### Task 6.4: the unit in force, and the lock files (the Mayor; the deploy)

**Covers:** 4

After part 5 merges, deliver it beside another part's deploy where the timing
allows, as a planned restart (Task 6.1's gate and announcement). At the time
given, before the deploy: `systemctl --user stop gascity`, which takes the
preserve path and stops the city's controller, so that no poller can be taking
a lock; remove the files `<city>/.gc/nudges/pollers/*.pid.lock`; then deploy.
The deploy restarts Babbie, and the unit comes up in its new form. Wait for the
city's start and the boot's report where part 2 is delivered, and read the
unit with `systemctl --user show gascity -p Type -p WatchdogUSec -p Restart -p
ActiveState`. Record on the epic the restart's time, the number of lock files
removed, and the unit's properties.

Verify: the unit is `notify`, `10min`, `always` and `active`, and the pollers'
directory holds no `.pid.lock` file.

#### Task 6.5: the holds' owners (the Mayor)

**Covers:** 5

Right after part 3's pin moves, rewrite each present `weforge.capacity.hold`
so its reason opens with `mayor:` or `operator:` by whose decision it is,
asking the liaison where the record does not say. Record the holds and their
owners on the epic.

Verify: the card marks no hold `owner?`.

#### Task 6.6: the requests to upstream, and the completion (the Mayor)

**Covers:** 6

File the spec's ten requests to upstream under the standing decision on
upstream filings, as the alignment reaches each, request 4 in the spike's
words; record each filing's reference on the epic. Then record on the epic,
against the spec's "Completion", each condition with its evidence (The spec's
completion, mapped).

Verify: each condition of the spec's "Completion" has its evidence on the epic.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1 | this plan's branch merged: the spec, the inventory, this plan and the plan's readings | what `gc weforge-method derive` prints for part 1 |
| 2 | part 1 merged | what derive prints for part 2 |
| 3 | part 2 merged | what derive prints for part 3 |
| 4 | part 3 merged | what derive prints for part 4 |

Part 5 needs this plan merged and a hand charged with it; part 6's tasks wait
on the merges and deliveries they name.

## The beads

The Mayor makes the parts' beads at each sling: parts 1 to 4 with `gc
weforge-method derive docs/superpowers/plans/2026-11-20-native-watch.md --part
<n> --city ~/cities/weforge` in weforge-method's scope, each an epic labelled
`native-watch` and `member:weforge-method` at the change's priority, its tasks
chained in plan order. Part 5 is a part beneath the change's epic in the
city's scope, labelled `member:pentaxis93-nix-config`, with its one task, made
by the planning moment's form. Part 6 is the Mayor's in the city's scope, a
child of the change's epic labelled `native-watch` and `member:weforge`, with
its tasks as children chained in plan order, Tasks 6.1 and 6.4 also labelled
`deploy`. Part 5's beads are made by the hand charged with it, as the Mayor's
role says of a repository that is not a rig. This planning session makes none
of them, by its charge.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 to 4 | the part before it merged |
| 5 | this plan merged |
| 6 | Task 6.1 on each part's merge, and part 2's delivery also on Task 6.2; Task 6.2 on part 2's merge; Task 6.3 on part 2's pin move; Task 6.4 on part 5's merge; Task 6.5 on part 3's pin move; Task 6.6 on the rest |

## The spec's completion, mapped

| The spec's condition | Evidence |
| --- | --- |
| A session waiting on a prompt is told to its owner at the sweep's next completed run, and the Mayor has answered one in a session that works alone | the first prompt the sweep mails after part 2's delivery, its run and the Mayor's `prompt answer` (Task 6.6) |
| A hand closed under the watch is reported gone, with no charge metadata anywhere | the first hand gone after part 2's delivery, and Task 6.3's listing |
| A Mayor made to sit on an owed turn is nudged, restarted and, held stuck, reported outside, at the spec's bounds | Task 2.5's tests, Task 6.2's item 4, and the first owed turn the sweep nudges and the first reset it makes after part 2's delivery, from the sweep's output (Task 6.6) |
| A condition that stands is mailed again | Task 6.2, item 2, and a check that stays down past its first mail's close, after part 1's delivery |
| Room in each of the four cases reaches the one named | the sweep's room mails after part 3's delivery, each case's first (Task 6.6) |
| A start of the city leaves no failed order and one report with the Mayor | Task 6.2, item 1, and the first deploy's restart after part 2's delivery: the order history after it, and the boot's report |
| One slow read skips one case of the sweep and not its run | the first partial run after part 1's delivery, its `order.skipped` event |
| A hung supervisor is restarted by systemd | reading 7, and Task 6.4's unit in force; no hang is made for the proof |
| The ledger holds its three parts, and the decision record is merged | Tasks 4.2 and 4.3 on `main` |
| The findings carried in are closed by the build or stand with a stage | the findings' beads, closed with the part that closes each, or the stage the spec gives |

The proof of a host's restart is the next deploy that needs one, as the spec
says; none is made for the proof.

## Left to the builder

- **The wording of every text,** from the spec's declarations and this plan's,
  by the documentation skill.
- **Each mail's words** beyond the facts a test reads: the case, the alias, a
  check's name, a meter's label, the command to read more.
- **The code,** within the Decisions: what each program reads, writes and
  mails is fixed, and how it is written is the builder's.

## Left to the Mayor

- The sling of each part in order, and the charge of part 5's hand.
- Each delivery's gate and announcement, and Task 6.4's planned restart, at a
  time the Mayor chooses, beside another deploy where the timing allows.
- **The stage of a finding** (Decision 22): the Mayor sets `weforge.stage`
  to `accepted` on a batch's beads when it accepts them for a hand, as it
  does today; room counts the batch from then until one of them is taken.
- **The sweep's limit for the watchdog** (Decision 17) stands at 60 minutes;
  the Mayor may lower it by the watchdog order's environment once a week of the
  new sweep's completed runs is on record.
- The outside check's grace: the spec sets it at 15 minutes. The Mayor reads
  the city check's grace and, where it is not 15 minutes, brings it to the
  operator through the liaison, since the check is the operator's.
- The requests to upstream, in the order the alignment reaches them.

## The review's round

One review on Opus, by a fresh reader given the spec with its revision, this
plan, the spike's record, the plan's charge, a plan of the same form and the
code, read only, with read-only access to the live city and Gas City's source.
It returned nineteen findings. Each was checked against the code, the source or
the host before it was taken; all nineteen were taken, two of them by putting
a question to the one who owns it. None is against the sections the spike
revised, which the reviewer read; two touch the liaison's own words and go to
it with this plan (below). The weightiest:

1. **Every deploy restarts Babbie.** The pack's programs are in Babbie's
   system, and Babbie is a guest whose configuration's change restarts it.
   The order's table, Task 6.1 and Task 6.4 now treat each deploy as a planned
   restart of the host, gated and announced before the deploy; part 1 keeps
   the run's budget while its new order is not yet in force (The order;
   Decision 6).
2. **A `fixes:` label is a backlog, not an accepted batch.** Counted as
   ready work, it would have made every meter behind read "ready". The Mayor
   named the city's own record: a batch's beads whose `weforge.stage` is
   `accepted` (Decision 22).
3. **The sweep's time.** A standing condition would have cost a `gc mail
   send` at every run. The wake now reads the open mail once and sends only a
   key not open; the case budgets are ceilings in an order of urgency; the
   controller's start is read with the pool's events (Decisions 5 to 7, 20).
4. **The watchdog's limit** stays at the spec's 60 minutes, and counts a run
   whose core cases ran, so that a case outside the core never pages the
   operator (Decisions 8, 17).
5. **An API that does not answer is not a city starting:** only a 404 is, and
   no answer skips only the cases that read the API (Decision 10).
6. **A second prompt in one session** carries its request ID in its key
   (Decision 18).
7. **Part 2's order:** the charge's parser comes first, the prompt command
   after the cases it reads (Tasks 2.1 to 2.4).
8. **The liaison reads its rendered passages** before the pin moves for parts
   2 and 4, and anything beyond the operator's decisions goes to the operator
   (Task 6.1).
9. **A finished hand is not uncharged,** and a quarantined hand is reported
   once, by the sessions' case (Decision 12).
10. **Room keeps its idle lines and its quiet limit** (Decision 22).
11. **A park's identity and its lane's mail** are named (Decision 5).
12. **The test rule** allows a section found by its heading, as the spec
    does, and asserts no words within (Global Constraints).
13. **The orders' tests** are in `tests/order.rs` (Tasks 1.3, 1.5, 2.6).
14. **The 6-hour cases** are the spec's table's four and, by the liaison's
    answer, a prompt told to the liaison; a stopped meter follows the general
    rule (Decisions 5, 18; Task 3.2).
15. **The outcome's scopes are objects,** and the bridge's writer joins the
    module (Decision 4; Task 1.1).
16. **Whether the sweep's nudge counts as the Mayor's activity** was not read
    by the spike; the proof in a scratch city reads it before part 2 is
    delivered, and the plan stops there if it does (Task 6.2).
17. **The restart's broadcast** goes with `--notify` (Decision 25).
18. **The roadmap** changes in the parts that retire what it names (Tasks
    1.5, 2.7).
19. **Public text:** stray markup removed from this plan and the readings, two
    source paths corrected, and a path of the operator's home taken out of a
    brief.

Taking these, the plan also gained what the spec's "What the tests hold"
asks of a scratch city, which the draft had left out (Task 6.2).

**For the liaison, by its condition on the spike's revision.** Two points
reached its own words or its meter and went to it through the Mayor before
this plan merged. It answered on 2026-11-20, as envoy: Task 6.1's reading of
its rendered passages stands as written; and a prompt in a hand a person works
in comes back to it no oftener than every six hours (Decision 18).
