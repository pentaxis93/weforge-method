# The liaison: implementation plan

Date: 2026-11-15. Status: planned by the Mayor's session on 2026-11-15,
approved by the Mayor on 2026-11-15. Slug: `liaison-agent`. Home: weforge-method,
the factory's repository (weforge-commons ADR 0024). Work beside the route
to the factory release, expedited at the operator's word, planned from the
approved spec as revised on 2026-11-15 from this plan's spike.

**Spec:** `docs/superpowers/specs/2026-11-15-liaison-agent-design.md`
(weforge-method).

> **For agentic workers:** parts 1 and 2 are weforge-method rig parts and
> part 3 a weforge-commons rig part, each built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor) from
> the build inputs this plan commits. A task's brief is what its bead
> carries: for parts 1 and 2 with this plan's Global Constraints and
> Decisions, and for part 3 its task's section alone, which is written to
> stand by itself. Part 4 is a hand's, part 5 the operator's, and part 6
> the Mayor's with a hand for the city's files. Steps use checkbox (`- [ ]`)
> syntax.

**Goal:** every WeForge city has a standing session, `liaison`, that the
operator talks with at their own pace; it carries their word to the Mayor by
mail, takes the Mayor's proposals first and settles or carries them, and
writes a change's handover; a notified mail to a standing session opens a
turn even when it arrived during one; and a city with the liaison off alerts
its operator exactly as today.

**Architecture:** part 1 teaches the wake's sweep to open an owed turn of a
standing session. Part 2 gives the WeForge pack the liaison's agent, its
prompt and its channel, the three skills, the Mayor's section on the
liaison, first refusal in the channel and the watchdog, the checks, the
documents and the record; it lands on the pack and the city as they are
today, ahead of `factory-definition` and `personal-pack`. Part 3 accepts
weforge-commons' record and re-pours CONTRIBUTING. Part 4 puts the
liaison's charter, as the operator adopted it in part 5, beside the Mayor's
in the private pack. Part 6 declares the liaison's session in WeForge's own
city, with Remote Control, its channel's file and the bound, moves the pin,
runs the drill, and retires the strategy session.

**Tech Stack:** Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2, pinned in
pentaxis93-nix-config; gascity-packs at `0b0d962`; Rust 1.98.1 in the
pack's crate with its existing dependencies and no new one (weforge-commons'
ADR 0014); `curl` for the carrier, as the channel runs it; POSIX `sh` for
command shims; Nix flakes; Radicle 1.10.3.

## Global Constraints

Every dispatched task of parts 1 and 2 carries these in its brief.

- Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2 are pinned in
  pentaxis93-nix-config. Gas City's source at v1.5.1 is at
  `/var/mnt/scratch/gascity-src/gascity`, read only; nothing in this change
  edits upstream or prepares a contribution.
- The principles bind every task. The liaison is additive: a city whose
  liaison is off, crashed or stuck works and alerts as a city without one,
  and every program that asks whether a liaison runs treats a failed answer
  as no liaison. A distribution supplies the minimum glue: an agent, a
  named session, mail, a named template and an agent's suspension. A
  program reports the facts and the sessions decide.
- The change lands on the pack and the city as they are today, before
  `factory-definition` and `personal-pack`: the Mayor is the city's own
  agent, its template is `mayor`, its channel is the city's hand-written
  `.mcp.json`, and the city's settings are environment variables in
  `city.toml`'s `[[orders.overrides]]`. Nothing in parts 1 and 2 writes the
  city's files, a `factory/` directory, a settings file or an example pack.
- The city's scope is bridged to the public weforge repository and a rig's
  scope to its repository: every bead, mail, patch, commit message, report
  and test fixture is public text, names the change by its slug,
  `liaison-agent`, never by a store ID, and carries no credential, key or
  ping URL. Nothing names the operator's private tools, their record or
  their charter's words.
- A ping URL is a secret: read from the file that
  `WEFORGE_CHANNEL_ESCALATION_PING` names, given to `curl` on standard input
  and in no argument, never printed, logged or put in an error, as
  `src/channel/carrier.rs` does today.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`, Proposed until a release contains it (ADR 0001), naming no
  model or version. ADR 0029 is this change's, proposed beside the spec; a
  record another one changes gains `Amended <date> by [ADR NNNN](<file>):
  <what>.` under its Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names,
  each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt
  --check`.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/liaison-agent/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached (`setsid -f
  nohup nix flake check < /dev/null >
  /var/mnt/scratch/liaison-agent/<task>-check.log 2>&1`) and read from the
  log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available.
- Programs start children as the pack's programs do (`src/process.rs`,
  `run_bounded` for anything that reaches the network), with an explicit
  environment and `gc --city <city>` on every call.
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode), in `tests/wake.rs`'s, `tests/watchdog_lifecycle.rs`'s and
  `tests/channel_mcp.rs`'s style; files a test needs are made in a
  temporary directory, a ping file holding a made-up URL. Prompt, fragment
  and skill tests squash the text and assert phrases, in
  `tests/fragment.rs`'s and `tests/skills.rs`'s style.
- The build runs on `main` as it stands at the sling. Other changes may
  land on the same files first (`clean-close`'s part 1 builds now): a brief
  that changes a shared file (`src/lib.rs`, `Cargo.toml`, `README.md`,
  `docs/delivery.md`, `docs/roadmap.md`, the fragment, `src/watchdog.rs`,
  `src/wake.rs`) names its change by content, and the task applies it to the
  text it finds.
- The spec is on weforge-method's `main` at its path. A brief that names a
  passage of it, as "the spec's "First refusal"", means that passage, read
  there whole; the brief and the Decisions win where they are more exact.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep
  their words; only the documents a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A liaison that cannot be read.** `gc session list` that fails, times
   out or answers what the program cannot read is no liaison: `escalate`
   delivers at once and the watchdog applies no bound (Tasks 2.4, 2.6).
2. **A liaison's comment is the operator's answer, and its record of
   delivery is not.** A comment authored `liaison` on a proposal's bead is
   an answer, reported to the Mayor with its author; the delivery the
   liaison records is metadata, never a comment, so that putting a
   proposal to the operator is never read as their answer (Tasks 2.5, 2.6).
3. **Never twice.** `escalate`, the button and the watchdog each read the
   delivery record immediately before the carrier and record it at once
   after; a second push of the button, a watchdog run after the button,
   and a button after the watchdog send one alert in all (Tasks 2.4 to
   2.6).
4. **Mail to a liaison that is off.** `escalate` never mails a liaison it
   did not read as running, since a notified mail to a suspended agent's
   session is accepted and makes a session bead for it (Task 2.4; the
   spike, item 5).
5. **An owed turn opened once.** The wake nudges an idle standing session
   once for the mail it has left unread past the grace, never for a mail
   already read or already covered, never for the session's own mail, never
   into a busy session and never for a session that is not running (Task
   1.1).
6. **The Mayor's text unchanged where the spec keeps it.** The Mayor's
   handoff, its briefing and every passage the spec does not name read as
   before; only the new section and the five sentences change (Task 2.3).

---

## What the spike settled

Run on 2026-11-15, 03:45Z to 04:25Z, from Babbie, by this plan's session,
in scratch cities under `/var/mnt/scratch/liaison-agent/plan/`, on the
city's pins; the log, item by item with each command and its result, is
`/var/mnt/scratch/liaison-agent/plan/results.md`, the outputs under
`spike/trace/`, the forms that worked under `spike/kept/` and the source
reading in `source-read.md`. Every `gc` call ran under `env -i` with its
homes, runtime and temporary directories inside the spike; the spike's own
supervisor ran in the foreground on its own port; nothing was registered
with the running supervisor, no session of the running city was started,
stopped or nudged, and its supervisor and stores were the same processes at
the end. Sessions ran a stand-in harness, so no Remote Control name was
registered. One scratch city was in the factory's layout, one a clone of
the city's repository in today's layout with its imports by path. Its log
records a safety event, stopped before any order ran, and the rule it
teaches: a copy of the city loses its secret paths before its first load.

- **The name and the address (run).** A named session `name = "liaison"`
  of the pack's agent has the alias, session name and mail address
  `liaison`, `GC_TEMPLATE=weforge-method.liaison` and
  `BEADS_ACTOR=liaison`, in `.gc/agents/liaison`; the template name is not
  an address. **Settled:** Decisions "A standing session".
- **The prompt (run).** The charter's line and the strategy passage render
  as the spec says, in both layouts, and the Mayor's prompt holds neither.
  **Settled:** Decisions "The liaison's agent".
- **The channel (run).** A pack's `agents/liaison/mcp/` server projects to
  the liaison's own `.mcp.json`; a `.template.toml` reads the agent's `env`,
  which a city sets by a patch; the Mayor's root `.mcp.json` and a hand's
  projection are untouched. **Settled:** the button is the channel's tool,
  in the liaison's own directory (Decisions "The liaison's agent", "The
  button").
- **The off switch (run).** A patch of `weforge-method.liaison` setting
  `suspended = true` loads and lints, and the running city drops the
  liaison's session and keeps the Mayor's. **Settled:** the spec's switch,
  in today's `city.toml` (part 6's commented line).
- **Mail to a suspended session (run).** Accepted, exit 0, the mail made;
  a notified one also made a `start-pending` session bead and the
  reconciler enqueued the suspended liaison's start. **Settled:** `escalate`
  mails the liaison only when it has read a running one (Review Focus 4).
- **A notified mail during a turn (read, and read of the running city).**
  Gas City waits 30 seconds for idle, then queues the nudge and starts the
  session's poller, which types it into the pane once it is quiet for 3
  seconds; hooks only ride along. The live Mayor has a poller, nothing
  queued, and an idle pane that stays quiet. Why the incident's notice
  waited is not in the source. The run was not completed: under the
  machine's load the scratch stores stopped every stand-in session's start.
  **Settled:** part 1 nudges again from the wake's sweep, which re-queues
  and restarts a lost poller, with a bound of ten minutes the drill
  measures (Decisions "The owed turn").
- **The fresh start and the note (read).** `gc runtime request-restart`
  gives the same session a first start with its whole prompt and its start
  command's `args`, Remote Control's name among them, within a patrol tick
  plus the harness's start; `gc handoff --auto`'s note is marked read once
  injected into the same conversation. **Settled:** Decisions "The three
  skills"; the drill times the fresh start.

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **A standing session** is a session whose alias is `mayor` or `liaison`.
  A program reads whether one runs from `gc --city <city> session list
  --json`: a row whose `alias` is that name, or whose `template`'s last
  dot-separated element is that name, with `closed` not true and `state`
  `active` or `awake`. A read that fails, times out, or answers what the
  program cannot read is the same as no row. Nothing else says whether a
  liaison runs: no setting, no file. The rule is written once, in part 1, as
  `src/standing.rs`: `pub fn running<'a>(sessions: &'a [Value], name: &str)
  -> Option<&'a Value>` over the rows of a session list a program has
  already read, and the wake, the channel and the watchdog all use it.
- **The liaison's agent**, `agents/liaison/`:
  - `agent.toml`: `description = "The operator's standing session: talks
    with the operator and carries their word to the Mayor"`, `scope =
    "city"`, `work_dir = ".gc/agents/liaison"`. It has no `prompt_mode`,
    no `args` and no patch of its own, and runs the city's default model.
    Declared without its named session, the agent starts nothing: the
    session is the city's declaration (part 6).
  - `prompt.template.md`, whose first line is
    `{{- with templateFirst . "liaison-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}`,
    then a template comment `{{- /* ... */ -}}` saying that the line opens
    the prompt with a person's own pack's charter for the liaison when a
    pack the city imports defines `liaison-charter`, and renders nothing
    otherwise; then the prompt's declarations (the spec's "The liaison's
    prompt"); then the passage on the strategy tool, opened by
    `{{- $tool := templateFirst . "strategy-tool" }}` and `{{- if $tool }}`
    and closed by `{{- end }}`, as the spike rendered it.
  - `mcp/weforge-channel.template.toml`: `name = "weforge-channel"`, a
    `description`, `command = "weforge-channel"`, `args = ["serve"]`, and
    `[env] WEFORGE_CHANNEL_ESCALATION_PING = "{{
    .WEFORGE_CHANNEL_ESCALATION_PING }}"`, which Gas City expands from the
    agent's `env`. The pack names no path: the city gives the agent's `env`
    the file's path by a patch (part 6). Gas City projects it to the
    liaison's own `.gc/agents/liaison/.mcp.json` and to no other session.
- **The three skills** are `weforge-method.leave-note` (the spec's "the
  handoff"), `weforge-method.fresh-start` (the spec's "the fresh start")
  and `weforge-method.handover` (writing a change's handover). The first
  two are the operator's slash commands and share no word or opening
  letter; the third is read by the session writing a handover, not called
  by the operator, and does not begin with either of the others.
  - `leave-note`: the spec's three steps; the note is a mail from the
    liaison to itself, `gc mail send liaison -s "The liaison's note, <UTC
    time>" -m "<note>"`, sent without `--notify`. It is not `gc handoff
    --auto`, whose mail Gas City marks read as soon as a hook injects it
    into the same conversation's next prompt (the spike, item 7), so that a
    note left before the operator goes on would not stand for a later
    start. The skill ends by saying the note stands and the conversation is
    open as it was.
  - `fresh-start`: runs `gc runtime request-restart`, and nothing else.
  - `handover`: the spec's "The handover" whole: what a handover holds, the
    one test for every line, the five ways it goes wrong, and where it is
    written (a strategy tool's place, by that tool's own instructions,
    where one is given and reachable; otherwise the body of the mail).
  The liaison's prompt says that on every start it reads its unread mail
  from itself, the newest note first, takes up what it points at, marks
  each note read, and waits for the operator.
- **The standing bead** (in the pack's text, "the bead of the operator's
  standing words", since `personal-pack`'s fragment section names its own
  standing bead) is the one open bead in the city's scope labelled
  `standing-word`, a task at P2 titled `weforge: the operator's standing
  words`, its description saying what it holds. Each standing word is one
  comment on it: a first line `kind: <the kind of question> · given
  <YYYY-MM-DD>`, then the operator's words. A withdrawal is a later comment
  `withdrawn: <the kind> · <YYYY-MM-DD>`, and the word's comment stays. The
  liaison makes the bead, once, before it records the first word, when
  none is open; it is a record, not work. The capacity card counts it as no
  line and the liaison as no hand.
- **First refusal in `escalate`.** `send_with` keeps its three steps and
  gains a fourth between the bead and the carrier: when a standing session
  `liaison` runs, it mails the liaison with `gc --city <city> mail send
  liaison --notify -s "Proposal: <slug>: <first line>" -m "<the rendered
  proposal, then: To find it: gc bd --city <city> list --label escalation
  --label <slug>>" --dedup weforge-channel:<slug>:<sent_at>:liaison`, under
  the wake's mail bound of 60 seconds, a timeout being a failed mail, records
  `weforge.escalation.liaison_mailed_at`, delivers nothing and returns the
  delivery `liaison`. A bead that holds `liaison_mailed_at` is not mailed
  again. When no liaison runs, or the mail fails, it delivers through the
  carrier as today. `Delivery` gains `Liaison`, printed `liaison`. The
  command `gc weforge-method escalate` takes the same path.
- **The delivery record** is `weforge.escalation.pinged_at`, meaning from
  now on "when the proposal reached the operator", beside
  `weforge.escalation.delivered_by`: `escalate`, `watchdog`, `liaison` (the
  button) or `conversation` (put to the operator in the conversation). A
  bead with `pinged_at` and no `delivered_by` was delivered by `escalate`
  or the watchdog before this change. Every deliverer reads the bead again
  immediately before the carrier, sends only when `pinged_at` is absent,
  and records both keys at once after a send that succeeded.
- **The button** is a second tool of `weforge-channel serve`, `alert`,
  offered to a session whose `GC_TEMPLATE`'s last element is `liaison` and
  to no other, as `escalate` is offered to the Mayor's alone. Its input: `line` (required, one to
  six lines: what is asked and why it needs the operator), `bead` (an
  escalation bead's ID, optional) and `in_conversation` (boolean, only with
  `bead`). With `bead`: an open escalation bead already holding
  `pinged_at` sends nothing and answers `already delivered at <time> by
  <who>`; otherwise, with `in_conversation`, it records the delivery as
  `conversation` and sends nothing; otherwise it sends the bead's rendered
  proposal with `From the liaison: <line>` above it and records `liaison`.
  Without `bead` it sends `From the liaison: <line>` through the same
  carrier and records nothing. A notification that is no proposal leaves
  the lifecycle's reading as it is: the lifecycle reads the beads, never
  the check's state; the watchdog sets the check up again at its next run
  while no proposal is open; and the wake's sweep already skips the
  escalation check.
- **The bound** is `WEFORGE_WATCHDOG_LIAISON_BOUND`, a duration of the
  watchdog order's environment in `<n>s`, `<n>m` or `<n>h`, `15m` when
  unset; a value the watchdog cannot read fails its third condition naming
  the variable, and the bound then is `15m`. The order's comment in
  `orders/watchdog.toml` names it with the other two variables and says
  that a bound under the wake's ten minutes alerts the operator before the
  liaison could act. `factory-definition`'s settings file carries it later
  (Left to the Mayor).
- **The watchdog's delivery**, in condition 3's attending: an open
  escalation without `pinged_at` and with no operator's comment newer than
  `sent_at` (a comment authored `liaison` is one) is delivered when no
  liaison runs, or when `now - sent_at` is at least the bound; it records
  `delivered_by = watchdog`. A proposal a liaison settled is so never
  delivered, even while that liaison restarts. A proposal
  the liaison answered, delivered or put to the operator in conversation is
  not delivered. The watchdog reads whether a liaison runs from the same
  `gc session list --json` it reads for the Mayor's condition, once per
  run, reading the bead again (`open_escalations`, filtered by its ID)
  immediately before the carrier. Nothing else of the
  lifecycle changes: the reminder, the pass, the report of every comment
  and close, `waits`, and the alarm of the dead-man's check.
- **The owed turn.** `weforge-wake sweep` gains a case, over the session
  list it already reads (an unreadable list fails the sweep, as today). For
  each standing session that runs and is idle, its row's `last_active`
  older than the grace of two minutes, it reads that session's unread mail
  (`gc --city <city> mail inbox <alias> --json`). Mail from the session
  itself is never counted, so that the liaison's note stands unread for its
  next start. When one or more counted mails are older than the grace and
  not yet nudged for, it sends one nudge for the session, `gc --city <city>
  session nudge <alias> "You have <n> unread mail. Read it with gc mail
  inbox."`, typed into an idle pane, which opens a turn; a busy session is
  left for the next run, so that nothing is queued behind a turn. The sweep
  keeps the IDs that nudge covered in its state, under the alias, forgets
  each once it is read or gone, and nudges again only for a mail it has not
  covered. A session that is not running is never nudged. Every mail to a
  standing session is sent with `--notify` by the fragment's rule and the
  pack's programs, so the case reads every unread mail from another sender
  as notified. The wake's bound is ten minutes from the session falling
  idle: the grace, the sweep's five minutes and the order's dispatch.
- **Where the Mayor's and the liaison's mail is written from.** The
  liaison's mail is sent from its session, whose alias is its sender; the
  Mayor's to the liaison from the Mayor's. The pack's programs mail the
  liaison only from `escalate`.
- **The records' numbers.** ADR 0029 in weforge-method and weforge-commons'
  ADR 0028 keep their numbers unless another record has taken one by the
  build, when the build takes the next free number and every link to it.

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched parts 1, 2 and 3 the dispatched path cuts each task's worktree
from the forge's default branch or from its blocker's head, and publish
proposes the part.

### Part 1: weforge-method, the wake

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Task 1.1, `superpowers-build-from-convoy`,
`nix flake check` at publish's preflight, publish merging through the
forge, the Mayor slinging and touching nothing until the merge.
`artifact_root=docs/superpowers/builds/liaison-agent-wake/`. Slung after
this plan's merge; it waits on nothing else. It takes the wake's open
finding of 2026-11-12, a wake mail that arrived while the Mayor was in a
turn and opened no turn for an hour and fifty minutes. Its program reaches
Babbie with part 2's (Left to the Mayor). The part is done when the case is
on `main`.

**Requirements**

1. A mail to a running standing session from another sender, still unread
   past the grace while the session is idle, gets one nudge of that session
   from the wake's sweep, so that a turn opens within ten minutes of the
   session falling idle, whether the mail arrived while it was idle or
   during one of its turns.
2. A mail already read, a mail already covered by a nudge, a session's mail
   to itself, a busy session and a session that is not running are never
   nudged; the rule of a standing session is written once for the pack's
   programs; and the README says what the sweep does.

#### Task 1.1: the owed turn in the wake's sweep

**Covers:** 1, 2

**Files:**
- Create: `src/standing.rs`, `tests/standing.rs`
- Modify: `src/lib.rs`, `src/wake.rs`, `tests/wake.rs`, `orders/wake-sweep.toml` (its comment), `README.md` (the paragraph on the wake), `docs/roadmap.md` (the wake's line)

**Brief:**

The spec's "The wake" (Decisions "A standing session", "The owed turn";
Review Focus 5). `src/standing.rs` holds the rule of a standing session as
the Decisions give it, and `pub const NAMES: [&str; 2] = ["mayor",
"liaison"]`; `src/lib.rs` declares it. In `src/wake.rs`'s sweep, after the
cases it has and over the session list it already reads, apply the
Decisions' case: for each name, the running row, its `last_active` read as
the hand case reads it (`src/wake.rs`, Go's zero time older than any
limit), `gc --city <city> mail inbox <alias> --json` only for an idle one,
the count of counted mails not yet covered, and one `gc --city <city>
session nudge <alias> "<text>"` under the wake's `MAIL_BOUND`. It prints
`nudged: <alias>: <n> unread mail`, never a subject or an ID. A new state
map, `owed: HashMap<String, Vec<String>>` keyed by alias, holds the covered
IDs and is saved with the rest; an ID no longer listed unread is dropped. A
failed nudge or inbox read is one line of the sweep's output, records
nothing, and stops no other case. The test double answers only what a test
gives it (`src/bin/test_double.rs`): an existing sweep test whose session
list holds a running `mayor` row with a `last_active` older than two
minutes gains an answer for `mail inbox mayor --json` with no unread mail,
and no other existing test changes. `orders/wake-sweep.toml`'s comment
gains one line: the sweep also opens an owed turn of an idle standing
session. The README's paragraph on the wake gains the sentence: every five
minutes the sweep also nudges an idle standing session, the Mayor or the
liaison, once for the mail from others it has left unread for two minutes,
so that a mail that arrived during a turn opens a turn once the session is
idle. The roadmap's line on the wake says the same in its words.

Tests in `tests/standing.rs`: `a_row_by_alias_or_template_s_last_element_is_running`;
`a_closed_or_asleep_row_is_not_running`. In `tests/wake.rs`, the double
answering `session list`, `mail inbox` and `session nudge`:
`an_idle_standing_session_with_mail_past_the_grace_is_nudged_once`;
`two_unread_mails_send_one_nudge`;
`a_busy_session_is_not_nudged_until_it_is_idle`;
`a_mail_younger_than_the_grace_is_not_nudged`;
`the_session_s_own_mail_is_never_counted`;
`a_covered_mail_is_not_nudged_again_and_a_new_one_is`;
`a_read_mail_is_forgotten`;
`the_liaison_is_nudged_as_the_mayor_is`;
`a_session_that_is_not_running_is_never_nudged`;
`a_failed_nudge_is_tried_again_and_stops_no_other_case`;
`the_output_names_no_subject_and_no_id`.

Verify: `cargo test --test standing --test wake --test order --test links`.

Commit: subject `Have the wake's sweep open an owed turn of an idle standing session for mail it left unread`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rule, the case and the documents' lines.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 2: weforge-method, the liaison

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 2.1 to 2.8 in that order, as part 1.
`artifact_root=docs/superpowers/builds/liaison-agent-liaison/`. Slung after
part 1's merge; it waits on neither `factory-definition` nor
`personal-pack`, and lands on the pack as it is. The agent it adds starts
nothing in a city until that city declares its named session (part 6). The
part is done when the agent, its prompt and channel, the three skills, the
fragment's section and its five sentences, first refusal in the channel
and the watchdog, the checks, the documents and the record are on `main`.

**Requirements**

1. The pack declares the agent `liaison` for the city, in its own
   directory, with its channel, and its prompt opens with the
   `liaison-charter` slot, declares the liaison's duties and limits, and
   renders the strategy tool's passage only where a pack defines
   `strategy-tool`.
2. The pack holds the skills `leave-note`, `fresh-start` and `handover`, as
   the spec's "The handoff" and "The handover" give them.
3. The Mayor's fragment holds the section on the liaison, its four changed
   sentences and its one added sentence, and nothing else of it changes.
4. `escalate`, where a liaison runs, writes the bead, mails the liaison
   with `--notify` and alerts no one; where none runs it delivers at once.
5. The liaison's tool `alert` delivers through the carrier once, records
   the delivery on a proposal's bead, records a proposal put to the
   operator in conversation, and is offered to the liaison's session alone.
6. The watchdog delivers a proposal that is unanswered and undelivered
   past the bound, once, and applies no bound where no liaison runs.
7. The capacity card counts the liaison as no hand and the standing bead
   as no line.
8. The README, `docs/roadmap.md` and `docs/delivery.md` describe the
   liaison and its setting, and the record states the decisions as built.

#### Task 2.1: the liaison's agent, its prompt and its channel

**Covers:** 1, 7

**Files:**
- Create: `agents/liaison/agent.toml`, `agents/liaison/prompt.template.md`, `agents/liaison/mcp/weforge-channel.template.toml`, `tests/liaison.rs`
- Modify: `tests/capacity_pipeline.rs`

**Brief:**

The seat (the spec's "The seat", "What the liaison does", "What the
liaison writes", "What the liaison never does", "What the liaison brings to
the operator" and "The liaison's prompt"; Decisions "The liaison's agent",
"The standing bead", "The three skills"). Write the three files as the
Decisions give them. Write the prompt with the pack's documentation skill
(`weforge-method.documentation`), from the spec's declarations and nothing
beyond them: it declares the liaison's purpose, which is the Mayor's job,
and whom it serves; what it does, writes and never does; what it answers
itself and what it always brings to the operator; the two standing duties
(the operator's word on its bead when it is said, a standing word in the
standing bead before it is first applied); the rule for its mail, the what
to the Mayor and the path left to it; that on every start it reads its
unread notes from itself and what they point at, marks them read and waits
for the operator; that it reads the stores, `gc weforge-method capacity`
and weforge-commons' `CONTRIBUTING.md` (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`)
for where the city stands and how the work runs, and restates neither;
that its tool `alert` is the button and how the proposal's mail reaches
it; that its two commands are `/weforge-method.leave-note` and
`/weforge-method.fresh-start`, the operator's to call; that a handover is
written with `weforge-method.handover`; that public text names a change by
its slug, and nothing of the operator's own record goes into mail or a
bead; and that it sends nothing to `human`. It prescribes no procedure of
conversation. The passage on the strategy tool says the spec's four
things, in the second person, with the entry rendered by `{{ $tool }}`.
The prompt names no tool, product, host, person, model or path: none of
`babbie`, `metal-1`, `compute-1`, `oreb`, `mani` or `.ts.net` as a whole
word, no `/home/`, `/var/`, `/run/secrets` or `~/`, and no provider's or
model's name; the commands `gc ...`, `CONTRIBUTING.md` and weforge-commons'
`rad:` ID are the pack's own and allowed.

Tests in `tests/liaison.rs`:
`the_liaison_is_city_scoped_in_its_own_directory`;
`the_prompt_opens_with_the_charter_s_slot` (its first line is the
Decisions' line exactly and the next begins `{{- /*`);
`the_strategy_passage_renders_only_with_the_entry` (the `$tool`
construct, opened and closed as the Decisions give it);
`the_prompt_declares_what_the_liaison_never_does` (dispatches nothing,
files no work, closes no bead not its own, no `escalate`, nothing to
`human`, no strategy hook);
`the_prompt_names_its_commands_tool_and_standing_bead` (`leave-note`,
`fresh-start`, `handover`, `alert`, `standing-word`);
`the_prompt_names_no_tool_host_person_or_path`;
`the_channel_is_the_liaison_s_and_names_no_path` (the file parses as TOML,
its `name` is `weforge-channel`, its one `env` value is the template of the
variable); and in `tests/capacity_pipeline.rs`,
`the_standing_bead_is_no_line_and_the_liaison_no_hand` (a city scope with
an open task labelled `standing-word` and a `liaison` session: the
pipeline's lines and the limits' hands are as without them). That test
passes before the change as after it: it guards the rule, and is written
first like the rest.

Verify: `cargo test --test liaison --test capacity_pipeline --test pack --test links`.

Commit: subject `Give the WeForge pack the liaison's agent, its prompt and its channel`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the prompt and the channel's file.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.2: the three skills

**Covers:** 2

**Files:**
- Create: `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `skills/handover/SKILL.md`
- Modify: `skills/README.md`, `tests/skills.rs`

**Brief:**

The operator's two commands and the handover (the spec's "The handoff" and
"The handover"; Decisions "The three skills"). Each skill has the front
matter the pack's skills have, its `name` the directory's and its
`description` saying when it is used, so that `tests/skills.rs`'s
front-matter test holds. `leave-note`: the three steps in order, the note's
form and its sending as the Decisions give them, what the note holds and
nothing else (only what is in motion and where its record is: the threads
open with the operator, what it promised to bring back, mail awaiting the
Mayor's answer), its time in UTC, and that it ends with the conversation
open as it was; it takes as long as it takes and needs no one to stay.
`fresh-start`: that it runs `gc runtime request-restart` and does nothing
else, that the controller starts a new liaison with its whole prompt, and
that it places nothing and writes no note. Both commands are the
liaison's: since the pack's skills reach every session, each first reads
`$GC_ALIAS` and, where it is not `liaison`, says the command is the
liaison's and does nothing. `handover`: what a handover
holds, the one test, the five ways it goes wrong, and where it is written,
as the spec gives them, for any session writing one, the liaison or the
Mayor, with the mail to the Mayor carrying the change's brief in public
terms in every case. The documents' use, the operator's own example and
the four consequences of the spec's "The handoff", go in the two
commands' skills where each applies. `skills/README.md` lists the three.
Write each with the documentation skill.

Tests in `tests/skills.rs`: `the_three_liaison_skills_are_present_under_their_names`;
`leave_note_writes_a_mail_to_itself_and_restarts_nothing` (it names `gc
mail send liaison` and neither `gc handoff` nor `request-restart`);
`fresh_start_requests_a_restart_and_writes_nothing` (it names `gc runtime
request-restart` and no `mail send`);
`handover_holds_the_test_and_the_five_ways` (squashed phrases: `a
condition on the outcome`, `a choice of path`, and one phrase of each of
the five ways);
`no_two_command_names_share_a_word_or_first_letter`;
`both_commands_are_the_liaison_s_alone` (each names `GC_ALIAS` and
`liaison` before its act).

Verify: `cargo test --test skills --test links`.

Commit: subject `Add the liaison's two commands and the skill for writing a handover`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the skills and the README's lines.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.3: the Mayor's section on the liaison and its five sentences

**Covers:** 3

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

The spec's "The Mayor's fragment" (Review Focus 6; Decisions "The
standing bead"). Add the section `### The liaison`, its text as the spec
gives it, which the builder may tighten and may not extend in meaning,
after `### Mail, observations and ping files`'s last paragraph and before
the fragment's closing `{{- end }}`, as its last section; where the spec's
text says "the standing bead", write "the bead of the operator's standing
words". Change four sentences by content and add one: in The change and
its phase beads, the Mayor makes a change's epic and phase beads when its
handover brief is written, by the liaison's mail or in the Mayor's own
session; in Escalation, `escalate` is the tool by which a
proposal reaches the operator, through the liaison where one runs; in The
brainstorm's gate, the Mayor tells whoever asked, the liaison or the
operator, that there is no room and when there will be; in Capacity's order
of the Mayor's provider's points, the operator's sessions, the liaison
among them, come second; and Hands and work that stops gains one
sentence, that a handover for a change that begins in the Mayor's own
session is written with `weforge-method.handover`. Change nothing else: the Mayor's handoff, its
briefing and every other passage read as they find them, `personal-pack`'s
section on the strategy tool among them where it has landed.

Tests in `tests/fragment.rs`: `the_fragment_has_the_liaison_s_section`
(squashed phrases of each of its paragraphs: `positive pole`, `The how
stays yours`, `do not comply in silence`, `Mail it no progress`, `Make the
epic from that brief`, `reaches the liaison first`, `Where no liaison runs,
a proposal reaches the operator as before`);
`the_five_sentences_name_the_liaison`;
`the_handoff_and_the_briefing_are_unchanged` (each of their paragraphs as
the test reads it from `main` at the build, held in the test).

Verify: `cargo test --test fragment`.

Commit: subject `Tell the Mayor of the liaison: its word is the what, and a proposal reaches it first`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the section and the five sentences.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.4: first refusal in `escalate`

**Covers:** 4

**Files:**
- Create: `src/channel/liaison.rs`
- Modify: `src/channel/mod.rs`, `src/channel/store.rs` (`CALL_TIMEOUT` made `pub(crate)`), `tests/channel_send.rs`, `commands/escalate/help.md`

**Brief:**

The spec's "First refusal", its first three paragraphs (Decisions "A
standing session", "First refusal in `escalate`", "The delivery record";
Review Focus 1, 3 and 4). `src/channel/liaison.rs`: `pub fn running(city:
&Path, env: &Env, deadline: Option<Instant>) -> bool`, reading `gc --city
<city> session list --json` through `run_bounded` with the bound
`src/channel/store.rs` gives its own `bd` calls (`CALL_TIMEOUT`, made
`pub(crate)`), and answering with `crate::standing::running(rows,
"liaison")` from part 1, false on any failure; and `pub fn mail(city, env,
subject, body, dedup) -> Result<(), String>`, `gc --city <city> mail send
liaison --notify -s <subject> -m <body> --dedup <key>` under a bound of 60
seconds, a timeout being an error, whose error carries neither the body nor
what `gc` echoed. In `send_with`, after the bead's metadata and before
the carrier: a bead holding `pinged_at` returns `delivered` as today; a
bead holding `liaison_mailed_at` returns `liaison`; when a liaison runs,
mail it as the Decisions say, record `liaison_mailed_at`, and return
`liaison`; otherwise, or when the mail fails, deliver through the carrier
and, on success, record `pinged_at` and `delivered_by = escalate`. The tool's answer
text says `liaison` for the new delivery, and `commands/escalate/help.md`
says where a proposal goes when a liaison runs.

Tests in `tests/channel_send.rs`, the double answering `gc session list`,
`gc mail send` and `curl`: `with_a_liaison_running_the_proposal_is_mailed_to_it_and_not_delivered`;
`with_no_liaison_the_proposal_is_delivered_at_once`;
`an_unreadable_session_list_is_no_liaison`;
`a_failed_mail_to_the_liaison_delivers_at_once`;
`a_resend_does_not_mail_the_liaison_twice`;
`a_delivery_records_who_delivered`;
`the_mail_names_the_change_by_slug_and_carries_no_bead_id` (its
subject, its body and its dedup key).

Verify: `cargo test --test channel_send --test channel_mcp --test channel_command`.

Commit: subject `Send the Mayor's proposal to a running liaison first, and to the carrier at once when none runs`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the routing.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.5: the liaison's button

**Covers:** 5

**Files:**
- Modify: `src/channel/mcp.rs`, `src/channel/mod.rs`, `src/channel/message.rs` (the input schema of `alert`), `tests/channel_mcp.rs`

**Brief:**

The spec's "First refusal", its paragraphs on the liaison's two courses,
the proposal in conversation, the delivery's record and "The button"
(Decisions "The button", "The delivery record"; Review Focus 2 and 3).
`tools/list` answers `alert` for a session whose `GC_TEMPLATE`'s last
element is `liaison`, `escalate` for the Mayor's, and nothing for any other.
`tools/call` of `alert` refuses any other session with a tool error naming
the liaison. Its input schema holds `line` (string, required, at most six
lines), `bead` (string) and `in_conversation` (boolean); `in_conversation`
without `bead` is refused. Its behaviour is the Decisions'. The bead is
read with the store's `open_escalations`, filtered by its ID, once before
deciding and again immediately before the carrier; an ID that is not an escalation bead,
or a closed one, is refused naming the ID (the ID is the liaison's own
store operation, never published). The carrier is the channel's carrier,
from `WEFORGE_CHANNEL_ESCALATION_PING`, with every rule `carrier.rs` keeps
for the URL. A comment is never written: the record is metadata alone. The
answer says, in one line, `delivered`, `recorded as put to the operator in
conversation`, `already delivered at <time> by <who>`, or the failure.

Tests in `tests/channel_mcp.rs`, with a temporary ping file holding a
made-up URL and the double answering `bd` and `curl`:
`alert_is_offered_to_the_liaison_alone`;
`alert_with_a_proposal_delivers_once_and_records_the_liaison`;
`alert_for_a_proposal_already_delivered_sends_nothing_and_says_so`;
`alert_in_conversation_records_and_sends_nothing`;
`alert_without_a_proposal_sends_the_line_and_records_nothing`;
`alert_writes_no_comment`;
`alert_refuses_a_bead_that_is_not_an_open_escalation`;
`the_ping_url_is_in_no_argument_output_or_error`.

Verify: `cargo test --test channel_mcp --test channel_send --test channel_store`.

Commit: subject `Give the liaison its button: deliver a proposal once, record it, or record it put in conversation`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the tool.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.6: the watchdog's bound

**Covers:** 6

**Files:**
- Modify: `src/watchdog.rs`, `tests/watchdog_lifecycle.rs`, `orders/watchdog.toml` (its comment)

**Brief:**

The spec's "First refusal", its paragraphs on the watchdog, the bound and
the rest of the lifecycle, and "The off switch and the bound" (Decisions
"The bound", "The watchdog's delivery", "The delivery record"; Review Focus
1, 2 and 3). The Mayor's condition reads `gc session list --json` inside
`session()` (`src/watchdog.rs`); have the run read it once, give `session()`
the rows, and answer whether a liaison runs with
`crate::standing::running(rows, "liaison")` from part 1, no liaison when
the read failed. Apply the Decisions' rule in `attend`'s delivery step,
which already reads the bead's comments; read the bead again
(`open_escalations`, filtered by its ID) immediately before the carrier;
record `delivered_by = watchdog` with `pinged_at`. Read the bound as the
Decisions say. `orders/watchdog.toml`'s comment names `WEFORGE_WATCHDOG_LIAISON_BOUND`
beside the other two variables, its default and what a bound under the
wake's does.

Tests in `tests/watchdog_lifecycle.rs`, in its style:
`with_a_liaison_running_a_young_proposal_is_held`;
`with_a_liaison_running_a_proposal_past_the_bound_is_delivered_once`;
`with_no_liaison_an_undelivered_proposal_is_delivered_at_once`;
`a_proposal_the_liaison_answered_is_not_delivered`;
`with_no_liaison_a_proposal_the_liaison_answered_is_not_delivered`;
`a_proposal_recorded_in_conversation_is_not_delivered`;
`a_proposal_the_button_delivered_is_not_delivered_again`;
`an_unreadable_session_list_applies_no_bound`;
`the_bound_is_read_from_its_variable_and_defaults_to_fifteen_minutes`;
`an_unreadable_bound_fails_the_condition_naming_it`.

Verify: `cargo test --test watchdog_lifecycle --test watchdog --test order`.

Commit: subject `Have the watchdog deliver a proposal a running liaison has not taken within the bound`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rule and the comment.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.7: the README, the roadmap and the delivery document

**Covers:** 8

**Files:**
- Modify: `README.md`, `docs/roadmap.md`, `docs/delivery.md`, `tests/pack.rs`

**Brief:**

The documents (the spec's "The surface and its versions"; Decisions "The
bound", "The three skills"). README: under `## The WeForge pack`, after the
paragraphs on the hand (the one that begins "A person who works in a
WeForge project" and the command's), paragraphs on the liaison, saying what it is and whom it serves, that the pack declares
the agent and a city declares its named session (`[[named_session]] name =
"liaison"`, `template = "weforge-method.liaison"`, `mode = "always"`)
beside the Mayor's, that it works in `.gc/agents/liaison` and its channel
reaches it there, that a city gives that channel the escalation check's
file by a patch of the agent's `env`, that an owner turns it off with a
patch of the agent that sets `suspended = true`, which no upgrade rewrites,
that `liaison-charter` is a template a person's own pack may define, the
names of its two commands and of the handover skill, the button, and the
bound with its variable and default. The README's paragraphs on the
channel and the watchdog gain first refusal: where a liaison runs a
proposal reaches it first and the watchdog delivers what it has not taken
within the bound. The roadmap's current capabilities gain the liaison, and
the channel's line says a proposal reaches a running liaison first.
`docs/delivery.md`'s verification gains: after the city declares the
session, `gc --city <city> session list` shows `liaison`, and `gc --city
<city> mcp list --agent weforge-method.liaison` names the channel. Write
with the documentation skill.

Tests: in `tests/pack.rs`, `the_readme_describes_the_liaison_and_its_switch`
(squashed phrases: `name = "liaison"`, `suspended = true`,
`liaison-charter`, `leave-note`, `fresh-start`, `handover`,
`WEFORGE_WATCHDOG_LIAISON_BOUND`).

Verify: `cargo test --test pack --test links`.

Commit: subject `Describe the liaison, its switch and its bound in the README, the roadmap and the delivery document`.

- [ ] **Step 1: write the test**; expected: fail.
- [ ] **Step 2: write the documents.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.8: the record

**Covers:** 8

**Files:**
- Modify: `docs/adr/0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md`, `docs/adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md` and `docs/adr/0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md` (their Status lines), `README.md` (the records' index, if it lists them)

**Brief:**

ADR 0029 is in the series as Proposed. Where another record has taken its
number since, renumber it to the next free one, its file name and every
link to it. Its Consequences gain, in its voice, the forms this part built:
the button is the channel's tool `alert`, offered to the liaison alone; a
proposal's delivery is recorded as `pinged_at` with `delivered_by`; the
bound is `WEFORGE_WATCHDOG_LIAISON_BOUND`; the liaison works in its own
directory, where its channel reaches it; and the wake's sweep opens an owed
turn. Its Status stays Proposed. Under ADR 0021's Status add `Amended
2026-11-15 by [ADR 0029](<file>): a proposal reaches a running liaison
before the carrier.`, and under ADR 0028's `Amended 2026-11-15 by [ADR
0029](<file>): a third template, liaison-charter, and the strategy tool's
entry rendered in the liaison's prompt.`, with the record's number as it
stands. Change nothing else of either record.

Tests: `cargo test --test links` passes with the links.

Verify: `cargo test --test links`, then `nix flake check` detached, read from its log's end.

Commit: subject `Record the liaison's mechanism as built, and the two records it amends`.

- [ ] **Step 1: write the record's consequences and the two lines.**
- [ ] **Step 2: run the links test and the flake check**; expected: pass.
- [ ] **Step 3: commit.**

### Part 3: weforge-commons, the record and CONTRIBUTING

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Tasks 3.1 and 3.2,
`artifact_root=docs/superpowers/builds/liaison-agent/`, from the inputs and
the record's proposal that weforge-commons' branch `liaison-agent` merges
to `main` before the sling. It runs beside parts 1 and 2 and waits on no
other part's merge. Done when the record is Accepted and CONTRIBUTING
re-poured on `main`.

**Requirements**

1. The record that the operator's conversation with the factory is the
   liaison's, and that the Mayor's word reaches the operator through it, is
   Accepted, and its README row says so.
2. CONTRIBUTING's loop says that a change's handover brief is written by
   the session that had the conversation, the liaison or the Mayor, that
   the liaison's mail carries the brief from which the Mayor opens the
   change, and that a decision that needs the operator reaches them as the
   Mayor's proposal through the liaison where one runs.

#### Task 3.1: the record accepted

**Covers:** 1

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. The record
`docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-word-reaches-the-operator-through-it.md`
is on `main` as Proposed. Where another record has taken its number since,
renumber it to the next free one, its file name, its heading and every link
to it, the README's index among them. Set its Status to `Accepted`, and its
README row's status likewise. Change nothing else of it. It cites ADRs
0015, 0016 and 0018 and changes none of them: add no line to any of the
three. Name the change by its slug, `liaison-agent`, and no store ID.

Verify: `cargo test`, the repository's checks as its `AGENTS.md` names them.

Commit: subject `Accept the record that the operator's conversation with the factory is the liaison's`.

#### Task 3.2: CONTRIBUTING

**Covers:** 2

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. In `CONTRIBUTING.md`'s loop: moment 1 says that intent
arrives as a slug from the operator's conversation with the city's
liaison, from the operator's own record, through an issue, or as work a
session notices and files at once, and that the Mayor makes the change's
epic and phase beads when the change's handover brief is written; moment 2
says that the handover brief is written by the session that had the
conversation, the liaison, or the Mayor for a change that begins in the
Mayor's own session, that the liaison's mail to the Mayor carries the brief
the epic will hold, in public terms, and that the Mayor opens the change
from that mail alone, making the epic and phase beads and starting the
brainstorm's session. The paragraph after the loop that says a decision
needing the operator reaches them as the Mayor's proposal says it reaches
them through the liaison where one runs, and still as the Mayor's proposal
under ADR 0016. Link the record. Change no other passage, and keep every
command form as it stands.

Verify: `cargo test`; `grep -n "which the Mayor writes" CONTRIBUTING.md`
prints nothing.

Commit: subject `Say in CONTRIBUTING that the liaison writes a change's handover and carries the Mayor's proposals`.

### Part 4: weforge-internal, the liaison's charter

Repository weforge-internal, private, default branch `main`, branch
`liaison-agent-internal`, which the hand's command makes. Not a rig: a hand
the Mayor starts with `gc weforge-method hand city liaison-agent-internal
--repo ~/src/weforge-internal`, charged once the operator has adopted the
charter's text (part 5). Its beads are made beneath the change's epic in
the city's scope, as CONTRIBUTING's planning moment says for a repository
that is not a rig. It runs beside parts 1 and 2. Done when the branch is
merged by the Mayor's form for a hand's branch.

The charter is private: nothing of it goes into a bead, a mail, a commit
message or this plan's repository, and the hand's notes name files by path
and the change by slug.

**Requirements**

1. The private pack defines `liaison-charter` beside `mayor-charter`, its
   text copied whole from the charter the operator adopted, and the
   repository's README says the pack holds it.

#### Task 4.1: the charter beside the Mayor's, and the README's line

**Covers:** 1

Copy the liaison's charter the operator adopted, whole and unchanged, from
the operator's own record beneath the capability's item, into
`pack/template-fragments/liaison-charter.template.md` as `{{ define
"liaison-charter" }}...{{ end }}`, beside `mayor-charter.template.md`, its
first and last lines the actions alone. Quote none of it anywhere else. The
repository's README, where it describes `pack/`, says that the pack holds
the liaison's charter beside the Mayor's, which the factory's liaison
prompt renders first, and names no word of it. Commit with a subject that
names no word of it, push with `git push -o no-sync rad
refs/heads/liaison-agent-internal:refs/heads/liaison-agent-internal`, and
mail the Mayor once with `--notify`, naming the branch, the commit by
subject and the verification's result.

Verify: in a scratch copy of the city under
`/var/mnt/scratch/liaison-agent/internal/`, made as this plan's spike made
its clone (`/var/mnt/scratch/liaison-agent/plan/results.md` gives the
commands, and its safety note binds: the copy's secret paths are removed
before its first load), with the private pack imported by its absolute
path and, until part 2 has merged, the spike's kept liaison agent
(`/var/mnt/scratch/liaison-agent/plan/spike/kept/`) in the copy's WeForge
pack: `gc prime --strict liaison` prints no `gc: shared template` line, and
its output begins with the charter followed by one blank line. No
supervisor. `git grep -c` over weforge-internal for the charter's first
sentence finds the one file. The copy's store processes are stopped and its
directory removed after.

### Part 5: the operator's own record, the charter adopted

The operator's, in their own record, which is private. No bead: a line on
the change's epic records that it is done, in the Mayor's words and naming
nothing of the record. It waits on nothing, and is done while parts 1 and 2
build.

**Requirements**

1. The liaison's charter is adopted by the operator, from a draft written
   for them in their own record beneath the capability's item.

#### Task 5.1: the draft, and its adoption

**Covers:** 1

The draft is written for the operator in their own record by a session
that reaches it, which the Mayor charges, early. It holds what is the
operator's own, and nothing the pack's prompt already declares: the
operator's own formulation of the what and the how, as they have stated
it; their principles, as the liaison's reference for judging routine
policy and what to bring them; and how they like a decision put to them.
It quotes nothing into a public place, and this plan writes none of it.
The operator reads it and adopts or changes it there. The Mayor records on
the change's epic, as its own call with the operator's word, that the
charter is adopted, with the date and no word of it, and then charges part
4's hand.

Verify: the epic holds the comment; the operator's word is recorded before
part 4's hand is charged.

### Part 6: weforge, the city: the liaison's seat, the pin, the drill

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `liaison-agent`. The
Mayor's. Task 6.1's files are written by a hand the Mayor starts with `gc
weforge-method hand city liaison-agent --repo ~/cities/weforge`, since the
Mayor writes no code; Tasks 6.2 to 6.4 are the Mayor's, the drill with the
operator. After parts 1 to 4 and the programs' delivery to Babbie by
today's procedure (`docs/delivery.md`, steps 1 and 2), done by hand; it
does not wait on `factory-definition`'s cutover. Its files are the city's
as they are today. Done when the drill is recorded, the city's `AGENTS.md`
describes no strategy session, and the strategy session is retired.

**Requirements**

1. The city declares the liaison's named session beside the Mayor's, gives
   it Remote Control by name and its channel's file, sets the bound, and
   moves the pins of the WeForge packs and the private pack.
2. The city's `AGENTS.md` says that the operator's conversation with the
   city is the liaison's and that a brainstorm opens at the liaison's mail,
   and describes no strategy session.
3. The drill shows the spec's completion on Babbie's city, each crossing
   timed and recorded.
4. The strategy session retires.

#### Task 6.1: the city's files (a hand)

**Covers:** 1, 2

On the branch, in the city's files as they are: `pack.toml` gains, after
the Mayor's, `[[named_session]]` with `name = "liaison"`, `template =
"weforge-method.liaison"` and `mode = "always"`, with a comment that the
pack declares the agent and the city its session. `city.toml` gains a
`[[patches.agent]]` for `weforge-method.liaison` with `args = ["--name",
"liaison", "--remote-control", "liaison"]` and the Mayor's comment's
reason, and `env = { WEFORGE_CHANNEL_ESCALATION_PING =
"/run/secrets/pings/mayor-escalation" }`, the path the city's `.mcp.json`
names, with a comment that it is a path and not a secret and that the
liaison's channel reads it; the `watchdog` override's `env` gains
`WEFORGE_WATCHDOG_LIAISON_BOUND = "15m"` with a comment on what the bound
is and what a bound under the wake's ten minutes does; and a commented
line shows the owner's off switch, a patch of `weforge-method.liaison`
setting `suspended = true`, not enabled. The pins move as
`docs/delivery.md`'s step 3 says, to part 2's merge or later, and
`[imports.weforge-internal]` to part 4's merge, then `gc import install`.
`AGENTS.md`'s Sessions: the operator talks with the city through the
liaison, from the phone by its name in Remote Control; a change's
brainstorm begins in that conversation, and the Mayor opens it at the
liaison's mail and gives the hand's name and the charge line through the
liaison; the operator may still talk with the Mayor; the paragraphs on a
strategy session and on a brainstorm opened from a handover the Mayor
writes are removed, and the rest of the section stands. Nothing of the
charter, of the operator's own record or of its tool is named. The hand
commits, pushes with `git push -o no-sync rad
refs/heads/liaison-agent:refs/heads/liaison-agent`, and mails the Mayor.

Verify: in a scratch copy of the city on the branch, made as this plan's
spike made its clone (its safety note binds), with no supervisor: `gc
config show` holds the named session `liaison` and the agent's `env`; `gc
prime --strict liaison` opens with the charter and one blank line; `gc mcp
list --agent weforge-method.liaison` names the channel at
`.gc/agents/liaison/.mcp.json` with its one variable, and `gc mcp list
--agent mayor` projects nothing; `gc prime --strict mayor` holds `### The
liaison` once part 2's pin is in the copy; with the off switch's line
enabled in the copy, `gc config show` loads and shows the agent suspended
(`gc lint` reads `pack.toml` alone, so it is no evidence for a line of
`city.toml`).

#### Task 6.2: the merge, the install and the first start (the Mayor)

**Covers:** 1

After the programs of parts 1 and 2 are on Babbie (`command -v
weforge-channel weforge-watchdog weforge-wake`, and `weforge-channel serve`
offering `alert` to a `GC_TEMPLATE` ending `.liaison` in a scratch run),
merge the hand's patch, pull it into `~/cities/weforge` and run `gc import
install` there. The reconciler starts `liaison` in `.gc/agents/liaison`.
Record on the change's epic: `gc session list` shows `liaison`; `gc mcp
list --agent weforge-method.liaison` names the channel; the live liaison's
harness has loaded its channel and offers `alert` and not `escalate`, read
by asking the liaison to list its tools, with the city's root `.mcp.json`
above its directory serving the Mayor alone (Left to the builder); the
operator's phone shows the session by name; the route audit the fragment's change opens is
open (Left to the Mayor). The Mayor takes its next handoff at a seam, so
that its prompt carries the section on the liaison.

Verify: the epic holds the record.

#### Task 6.3: the drill (the Mayor, with the operator)

**Covers:** 3

The spec's "Completion", each item recorded on the change's epic with its
times, by the Mayor, naming nothing of the operator's own record:

- **The word,** twice: once with the Mayor idle and once given while a
  Mayor's turn is running, each timed from the liaison's mail to the
  Mayor's turn; the second shows part 1's owed turn, within its ten
  minutes.
- **A change opened** from the liaison's mail alone, through to the
  operator starting the brainstorm from the hand's name and the charge
  line.
- **A proposal, three ways:** settled under a standing word the operator
  gave first, the phone quiet; delivered by the button with the liaison's
  line; and, with the off switch's line enabled in the city's files and the
  city reloaded, delivered at once by `escalate`, after which the line is
  removed again.
- **The handoff and the fresh start,** each command timed: the conversation
  open as it was after `/weforge-method.leave-note`; a new liaison by name
  on the phone after `/weforge-method.fresh-start`, taking up an open
  thread from the note and applying the standing word given before it.
- **The what and the how:** the drills' handover and mails to the Mayor
  read against the handover skill's test by a session other than the
  liaison, with its finding on the epic.

Verify: the epic holds each item's record; the proposals' beads hold their
deliveries' records.

#### Task 6.4: the strategy session retires (the Mayor)

**Covers:** 4

Close any open strategy session's hand with `gc --city ~/cities/weforge
session close <alias>`, after its work is a record, and open no other.
Record on the epic that the strategy session's work is the liaison's.

Verify: `gc session list` lists no strategy session; the city's `AGENTS.md`
on `main` describes none.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/liaison-agent-wake/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/liaison-agent-wake/` |
| 2, weforge-method | the same merge, with `docs/superpowers/builds/liaison-agent-liaison/{requirements,implementation-plan,tasks}.md`; part 1 merged | `docs/superpowers/builds/liaison-agent-liaison/` |
| 3, weforge-commons | weforge-commons' branch `liaison-agent` merged: the record's proposal and `docs/superpowers/builds/liaison-agent/{requirements,implementation-plan,tasks}.md` | `docs/superpowers/builds/liaison-agent/` |

Each convoy holds its part's tasks in plan order; the Mayor makes it at the
sling, through the city's continuation formula, with the fragment as it
stands at the sling.

## The beads

This planning session creates parts 1 and 2 with their tasks in
weforge-method's scope and part 3 with its tasks in weforge-commons', each
part an epic labelled `liaison-agent` and `member:<repository>` at P1 with
no parent, each task a child with `--no-inherit-labels -l liaison-agent -p
1`, its description the task's brief (for parts 1 and 2 with the Global
Constraints and the Decisions), and `bd dep add <later> <earlier>` in plan
order. In the city's scope it creates parts 4 and 6 as children of the
change's epic, labelled `liaison-agent` and `member:<repository>`, at P1,
with their tasks as children, chained in plan order within each part. Part
5 has no bead: a line on the change's epic records it.

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | weforge-method | wm-okkm4 |
| Task 1.1 | weforge-method | wm-okkm4.1 |
| Part 2 | weforge-method | wm-pi0ap |
| Task 2.1 | weforge-method | wm-pi0ap.1 |
| Task 2.2 | weforge-method | wm-pi0ap.2 |
| Task 2.3 | weforge-method | wm-pi0ap.3 |
| Task 2.4 | weforge-method | wm-pi0ap.4 |
| Task 2.5 | weforge-method | wm-pi0ap.5 |
| Task 2.6 | weforge-method | wm-pi0ap.6 |
| Task 2.7 | weforge-method | wm-pi0ap.7 |
| Task 2.8 | weforge-method | wm-pi0ap.8 |
| Part 3 | weforge-commons | wc-090f |
| Task 3.1 | weforge-commons | wc-090f.1 |
| Task 3.2 | weforge-commons | wc-090f.2 |
| Part 4 | the city | wf-ru5x.5 |
| Task 4.1 | the city | wf-ru5x.5.1 |
| Part 6 | the city | wf-ru5x.6 |
| Task 6.1 | the city | wf-ru5x.6.1 |
| Task 6.2 | the city | wf-ru5x.6.2 |
| Task 6.3 | the city | wf-ru5x.6.3 |
| Task 6.4 | the city | wf-ru5x.6.4 |
| Part 5 | the city | no bead: a line on the change's epic |

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | part 1 merged |
| 3 | weforge-commons' branch merged; beside parts 1 and 2 |
| 4 | part 5 done; beside parts 1 and 2 |
| 5 | nothing; done while parts 1 and 2 build |
| 6 | parts 1 to 4 merged and the programs of parts 1 and 2 delivered to Babbie by today's procedure; not `factory-definition`'s cutover |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| The word, twice, each timed from the mail to the Mayor's turn | Task 6.3's record on the epic; the second, given during a Mayor's turn, opens within part 1's ten minutes |
| A change opened from the liaison's mail alone, through to the brainstorm started | Task 6.3's record: the mail, the epic made from its brief, the hand's name and charge line given by the liaison, the brainstorm's session started |
| A proposal, three ways | Task 6.3's record and the three proposals' beads: `delivered_by` absent and a liaison's comment under the standing word; `delivered_by = liaison`; and, with the off switch, `delivered_by = escalate` at once |
| The handoff and the fresh start, each timed | Task 6.3's record: the note's mail, the conversation open, the new liaison by name on the phone, the thread taken up and the standing word applied |
| The what and the how | Task 6.3's reading by another session, on the epic |
| The records in both series, the checks pass, `AGENTS.md` describes no strategy session | Task 2.8 merged with ADR 0029; Task 3.1 merged with weforge-commons' record Accepted; `nix flake check` at each part's publish; Task 6.1 merged and Task 6.4's record |
| The follow-up, two weeks after completion | Dated in the operator's own record by the Mayor at completion (Left to the Mayor) |

## Left to the builder

- **The wake's bound on Babbie** is read and not run (the spike, item 6):
  the drill's second word, given during a Mayor's turn, measures it, and
  the Mayor records the time from the turn's end to the owed turn. A
  measure past ten minutes is a finding for part 1's grace or the sweep's
  interval.
- **The fresh start's time and Remote Control's name after it** are read
  and not run (the spike, item 7): the drill times the command to the new
  liaison's first answer and sees it on the phone by name.
- **The liaison's harness and its channel.** The spike ran a stand-in
  harness. That Claude loads the server projected into
  `.gc/agents/liaison/.mcp.json`, approves it there as it does the Mayor's
  at the city's root, and is not served the city's root `.mcp.json` from
  the directory above is first seen in Task 6.2; a difference is a finding
  for part 2's channel file.
- **Why the incident's queued notice waited an hour and fifty minutes** is
  not settled by the source; part 1 does not depend on it.

## Left to the Mayor

- **The seams with `factory-definition`,** which its plan takes at its
  sling, since this change lands first: the liaison's named session, its
  Remote Control, the bound's setting and the liaison channel's file of
  the escalation check, which part 6 puts in the city's files, move as the
  Mayor's do; and its checks of the template pass over the liaison's agent,
  prompt and skills.
- **The seams with `personal-pack`,** which lands second and takes them at
  its sling: its doctor check and its example pack meet the liaison's
  prompt and its `liaison-charter`; its section of the Mayor's fragment
  lands beside part 2's, each keeping the other's text, and the two
  standing beads are named apart (this change's is "the bead of the
  operator's standing words"); and its Task 4.1 edits a sentence of the
  city's `AGENTS.md` on a strategy session's outcome, which Task 6.1 here
  removes first. Until those seams are built, the liaison's prompt with an
  owner's pack is checked by Tasks 4.1 and 6.1's scratch copies.
- **The programs' delivery to Babbie** by today's procedure, by hand, after
  part 2's merge and with part 1's: pentaxis93-nix-config's input, then
  weforge-infra's pin and deploy, whose restart of Babbie is a proposal by
  the escalation's form; with `clean-close`'s parts where they fall on the
  same day.
- **The route audit** that part 2's merge opens, since it changes the
  fragment, before part 6's pin moves it into the city.
- **The charter's draft** for part 5, charged early to a session that
  reaches the operator's own record; then part 4's hand once the operator
  has adopted it.
- **The capability's wording in the operator's own record,** and the
  strategy session's place in it.
- **The follow-up,** dated in the operator's own record two weeks after
  completion, as the spec's "Completion" gives it.

## The review's round

One outside review, by a fresh reader given only the spec, ADR 0029,
weforge-commons' ADR 0028, `docs/delivery.md` and this plan, read only
(`/var/mnt/scratch/liaison-agent/plan/review.md`). It ran the upstream
validator on the nine build inputs (all passed, each hash its
requirements'), and read the code and Gas City's source. Each point was
checked against the code before it was taken.

Taken:

- The owed turn would have nudged the liaison for its own note, queued a
  nudge behind a busy turn where it could be lost and later typed as a
  spurious turn, and sent one nudge per mail into a sweep with a 100-second
  budget. It now counts no mail of the session's own, nudges only an idle
  session (its `last_active` past the grace, as the hand case reads it) and
  leaves a busy one to the next run, and sends one nudge per session per
  run; an unreadable session list fails the sweep as it does today, since
  the case reuses the sweep's read; the test double's fixtures are named.
- The rule of a standing session is written once, in part 1's
  `src/standing.rs`, and the channel and the watchdog use it.
- The watchdog never delivers a proposal that holds an operator's comment,
  a liaison's included, whether or not a liaison runs, so that a liaison
  restarting cannot ring the phone for a settled proposal.
- The spec claimed more than the spike showed: the wake no longer "closes
  the finding whatever its cause", the restart's whole start and its time
  are stated as read, the suspension as run in the factory's layout and
  loaded in today's, and `gc lint` is no longer evidence for a line of
  `city.toml` (Task 6.1 reads `gc config show`). The passage left "where
  the spike shows the means" is decided: the owed turn narrows that gap.
- The fragment's sentence that the Mayor makes a change's epic when it
  writes the handover brief contradicted the liaison's handover: it is
  among the changed sentences, in the spec, ADR 0029 and Task 2.3, and the
  sentence on the handover skill is named as added.
- Task 6.1 checks the Mayor's prompt for the section; Task 6.2 checks that
  the live liaison's harness loads its channel and offers `alert`, which the
  stand-in harness could not show (Left to the builder).
- Briefs made exact: the mail's bound in Task 2.4 and the store's bound by
  name; the re-read by `open_escalations` filtered by ID in Tasks 2.5 and
  2.6; the watchdog's session read given to `session()`; the prompt's
  denylist and the characterization test in Task 2.1; the README's place in
  Task 2.7; the two commands refusing any session but the liaison's.
- The dedup key of the liaison's mail carried the bead's ID into public
  metadata: it is the slug and the proposal's `sent_at`.
- "Left to the Mayor" planned the other changes' work: it names their
  seams only, and gains `personal-pack`'s sentence of the city's
  `AGENTS.md` and the two standing beads' names.
- The watchdog's report naming a comment's author was beyond the spec: it
  is dropped; the liaison's comment says whose answer it is, as the spec
  has it.

Declined, with the reason:

- *An `alert` with no proposal leaves the check down until the watchdog's
  next run, which may tell the phone "up".* That is the carrier's behaviour
  for every proposal today; a notification that is no proposal is the
  spec's, and the carrier is the pack's present one. The remote work app
  replaces it.
- *The race between two deliverers at once.* Each reads the record
  immediately before the carrier; the reviewer judged the remaining window
  acceptable, as does this plan.
- *The README line in weforge-internal.* The repository describes what its
  pack holds, as `personal-pack`'s part did.

