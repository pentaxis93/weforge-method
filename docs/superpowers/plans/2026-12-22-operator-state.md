# Operator-state implementation plan

Slug: `operator-state`

Date: 2026-12-22

**Spec:** `docs/superpowers/specs/2026-12-22-operator-state-design.md`

**Goal** — Make everything the city puts to its operator usable whenever it is read, and measure what the city asks by reading its existing proposal records.

**Architecture** — Land the shared rule first, teach the people-facing paths second, then change the existing channel, watchdog, and wake. The liaison's item list remains the queue. Proposal records, existing delivery stamps, and the bead's due date feed the reading.

**Tech Stack** — Rust, clap, Serde, the project's UTC clock and bounded process runner, Gas City and Beads, Markdown, TOML, and the existing pack and integration tests. The build runs the part's tasks in order through the city's continuation.

## Order and completion

| Part | Scope | May start when | Completion |
| --- | --- | --- | --- |
| 1. Shared record | weforge-commons rig | Plan phase closes | The record and its readers are on canonical main. |
| 2. Texts | weforge-method rig | Part 1 merges | The pin delivers the texts and the Mayor reads the open queue. |
| 3. Programs | weforge-method rig | Part 2 is delivered and its open queue has been read, the city side of `factory-definition` has merged, and the wake changes on `merge-stack-2` have landed | Programs are deployed, the pin shows the delivered level, and the Mayor verifies one proposal through the new path. |
| 4. City files | City scope, Mayor | Part 2 is delivered | The city's changes are merged and read back through the effective instructions. |

Derive Parts 1–3 once in preview before building and make one convoy per
part under its part epic. The cross-rig wait for Part 2 is a dispatch
condition on the Part 1 merge read-back, since the scopes cannot carry an
edge between them. The program convoy and its entry task wait on the
same-scope completion of Part 2's build and on the city-side part of
`factory-definition`. The Mayor checks the pin and queue read-back separately
before dispatch. If the pin is waiting on program changes from another
merge, deliver the compatible pack before accepting Part 2. Part 4 is a
single city task. It can go ahead of Part 3. The Mayor owns the deploy phase
and the post-delivery work, outside the implementation convoys.

At the first start after Part 2 is delivered, the Mayor reads each open
proposal's ask, delivery record, waits, deadline, and lapse. Keep an item
whose grounds and form still hold. Close an obsolete one with its reason.
Close and replace an item whose ask or grounds need revision, in the same
turn, recording both outcomes. Read back the stored results. Keep early
answers and vetoes with the text they answered. During the transition the
old renderer still appends its terminal block. The title and first lines of
the new item carry the phone answer.

After Part 3, use the verification in `docs/delivery.md` and check a safe,
real item or a disposable city's fixture. Read the stored proposal, its
first screen, the liaison answer and read-back, and the fallback with no
running liaison. Use a fixture for the fallback, reminders, and simulated
clock so the live carrier receives only real items. Seven days after
delivery, the Mayor records `gc weforge-method asked` on the change's epic
beside the design's baseline. The baseline was a 16-day cohort, read partly
by hand. Label the dates and evidence for each comparison, especially the
legacy fields the command cannot reconstruct. Close the change once Parts
1–4, the queue read, the phone passage, and the seven-day reading are on
record.

Revert affected parts in reverse dependency order where the policy itself
has to go back. A text-only revert leaves old callers able to send. Before
rolling back the program, inspect open proposals carrying explicit
`needs: word` with `waits`, or a lapse. The older binary keeps `waits` and
the due date, but can describe a word as a hand and cannot report the new
fields. A rollback of the binary also reopens the delivery-clock defect.
Read the open timed queue before restoring it, and close or replace any
item the older code would incorrectly advance. Reconcile from the records
on each bead. Leave the proposal corpus in place.

## Ground read before planning

- WeForge Method `ed7969bd`, the shared instructions at weforge-commons
  `e26ac39`, and the city-side branch of `factory-definition` at
  `f2f06fb8`. That branch changes the Mayor's identity detection in
  `src/channel/mcp.rs` and `src/watchdog.rs`, the answer text in
  `src/channel/message.rs`, state location, and the shared advisories in
  `factory/defaults/claude.toml`. Preserve the routing and state behavior on
  rebase. Part 2 can land on either side of that merge. Its builder checks
  the installed owner of each prompt before editing. The wake references
  below were read at `merge-stack-2`'s `afc1b939`, where the sweep batches
  store reads and owns deduplication through `sweep_mail`. Verify those
  wake changes even if the stack lands at new commit IDs. The `change-path`
  docs and city parts also change the deployment procedure. Coordinate
  overlapping files and preserve the route and clearance checks that land.
- `gc session list --json` on Babbie gives the live rows' aliases and
  `session_name`, without a charge field. Scoped store reads give the
  assigned bead and its comments. The wake does that join under
  `hands` and `recorded`, using the charge parser. A per-act recreation of
  that join would need to handle hookless hands, ambiguous or unreadable
  charges, and every scope. The act lists **all open hands** by alias.
  It keeps them ahead of other affected sessions and does not print charge
  text, paths from a charge, or inferences about who is present.
- In an isolated tmux 3.6a server on the city host, the attached client's
  `#{client_activity}` held at `1797971563` after output written to the
  pane's tty. A key sent through the attached client's tty, without Enter,
  advanced it to `1797971567`. A bounded, targeted client read can therefore
  protect typing. Task 3.4 keeps the attachment guard whenever the
  city-to-tmux mapping, the target, or the activity reading cannot be
  established. A timestamp is an event for this guard alone.
- WeForge Infra `1c0971c5` owns the deploy engine (`bin/deploy` and
  `ops/src/restart_deploy/`) and its operations reference. Its workstation
  prerequisite states when the generic deployment route needs the
  operator's authority. The queued one-shot act, with a prepared ask,
  cutoff checks, notice, and follow-up, is authored per change on the
  city's host. The Method owns the shared notice recipe in
  `docs/delivery.md`. The Infra engine and its generic instructions
  serve both automation and people and already describe their verification
  and protected-route conditions. Parts 1, 2, and 4 cover the shared rule,
  authored act, and live instructions. There is no Infra convoy.

### Disposition of the design review's four follow-ups

| Observation | Evidence and disposition |
| --- | --- |
| Reminder and pass can run before delivery | Confirmed. `watchdog::attend` runs the clock even after a failed carrier send and while the liaison has not taken the proposal. `run_clock` reads `sent_at` and `deadline`, without checking `pinged_at`. Put the precondition and same-turn read-back in Task 3.3, where the delivery path and renderer already change. |
| A passed proposal open for an hour pages the operator | Confirmed, measured from `passed_mailed_at`, strictly over an hour. `watchdog::mayor` fails the dead-man check and `run` sends the failed condition to that check's carrier, where configured. This is the watchdog's Mayor condition, separate from the channel's reminder. File a finding for that condition's owner. Keep its distinction from the unearned pass addressed in Task 3.3. |
| Any comment other than the Mayor's or an order's acts as an answer | Confirmed by `watchdog::is_operator` and its uses in `due`, `report`, and `held`. File a finding to establish actual operator and liaison answer provenance before changing those functions. This plan preserves the existing answer and held behavior, including a veto whose reason is still owed. |
| The delivery document says sessions never log into workstations while this city's prompt says they can | Confirmed in step 2 of `docs/delivery.md` and the city's Mayor prompt. Task 2.2 describes the need for authority and a controller that survives the target's restart. Part 4 makes the city's actual access and exception explicit in the active location. Reachability alone is no evidence that a session holds the operator's authority. |

### Proposal contract for the build

The preview carries the ask and short need/deadline tail within the
existing 140-character limit. Below it the program prints these lines:

```text
Needs your hand · about <minutes> min
Silence: this waits for your hand.
Lapses: <UTC date and time>
```

For a word use `Needs a word · about <minutes> min`, then
`Silence: this waits for your answer.` or
`Silence: option 1 passes at <UTC date and time>.` as appropriate.
When `takes_minutes` is absent, show `minutes not stated`. Print the
`Lapses` line when a machine-readable lapse is present. The hand's
device, why it is theirs, what waits and what goes on, and the consequence
of a lapse are the opening sentences of the Mayor's position. Keep the
prose intact. Before Part 3 it also carries the lapse date. After Part 3,
new callers put the date in the field and the consequence in the position.
Legacy items with a prose date and no lapse field continue to show that
date in their prose. The body holds the choices, default's reason, act
instructions, and any `send_back` sentence.

The answer line says `Reply to the liaison in a few words. Yes, an option
number, no, or later is enough.` Use `Mayor` when no liaison runs.
The act's own report is the answer for a hand. The Method reference holds
the session and store ways in. The city may link to it.

A question about the operator's own thing stays a word asked in one line
under the single ownership sentence in the shared record. The prompts
carry that policy by reference. If the liaison later records the operator's
permission, the rule changes at that sentence, subject to observable disuse,
keeping the thing whole at a named place, and the boundary of the city's
work. Both answers leave all tasks ready according to their existing waits.

### Part 1: weforge-commons, the shared record

The design's sections 1–4 and the standing decisions of 2026-12-18 and
2026-12-22 are the ground. Publish the shared rule before any prompt
depends on it. Allocate the record's number in this build from current
main.

**Requirements**

1. A shared record governs what the city puts to the operator and how a
   script or manual act uses its own ground when it is run.
2. The proposal's extended form and the treatment of a bare veto are
   discoverable at the existing proposal ADR and contributor entry points.

#### Task 1.1: Record what the city puts to the operator

**Covers:** 1, 2

Files are `docs/adr/`, `README.md`, and `CONTRIBUTING.md`. Add
**What the city puts to the operator holds whenever it is read** in the
repository's ADR series. Keep the four kinds with the test of what silence
does. State the order of the decision on record, the operator's part as
given by ADR 0051, a hand only the operator can lend, and the judgment or
reversible act the city owns. Use one ownership sentence for the unresolved
question, and record the city boundary. State the first screen, bare veto,
phone answer, and two independent dates. A proposal published for the
operator must give 24 hours of notice or describe what degrades when it
lapses. Keep the doors, silence setting, deadline floor, and reminder terms
from the existing records. Accounts are grouped in conversation and ask
nothing. A sitting is made ready for the operator to start.

Write the act rules once here. Require a later-safe, single run with
preconditions and its own notice. A stop names the stage, the failed or
unreadable fact, what changed if anything, and what can be done from the
current state. Use the city's reading for closure. A manual act or a
credential that can only be read by the operator states the exact
necessary return. A replacement closes the old version with its reason.
An act in the queue holds only its real dependency. At the existing
ADR 0016 Status add a link to the extended form and the immediate effect of
a bare veto, with the reason sought separately. Add the README entry and
one sentence linking the form and acts in the contributor loop.

Verify: Read the new record beside the three doors and clock in ADR 0016,
the route in ADR 0028, the setting in ADR 0031, and the decision order in ADR
0051. Check all new relative links and `git diff --check`. Run the rig's
`cargo test` at the build. Stop if the next number was taken, renumber on
rebase, and read the index and both inbound links from the merged head.

### Part 2: weforge-method, the prompts, skills, and references

The rules go live with the texts and are applied by the liaison and Mayor
before the new fields exist. Keep runtime commands and their assertions
working on the installed binary. The part is done after the pin and the
Mayor's queue read described above.

**Requirements**

1. The liaison's conversation and the Mayor's instructions use item facts
   and the shared record. They handle queue order, notifications, notice
   and handoff without inferring the operator's state.
2. The fresh-start and notebook instructions, delivery reference, recovery
   way in, local ADR, and tests agree with the passages that actually run.

#### Task 2.1: Make the two prompts carry the rule

**Covers:** 1

Edit `agents/liaison/prompt.template.md`,
`template-fragments/weforge-method-mayor.template.md`,
`tests/liaison.rs`, and the matching assertions in `tests/fragment.rs`.
Read present headings and the actual prompt imports. The pack's shared
fragment holds the shared duties and the city supplies its facts.

The liaison works at the operator's pace. After the section on the
operator's part, put the test, the four usable sources in design §1, and
the UTC and recorded city schedule rules. At the answer and escalation
passages, give the order of tests and the phone answer. An option number
resolves to the text shown in that turn, free text counts, and a bare no
holds while the reason is sought. On taking a proposal ring where it has
a deadline, lapse, or states a concrete blocked step. Otherwise use the
existing `in_conversation` receipt. Keep the proposal's first-refusal route,
the button's existing duplicate-delivery handling, and watchdog fallback
and reminders. Record an `in_conversation` receipt when the item is actually
put in the conversation. A standalone alert has an actionable cost of delay. A
queued or delivered item says nothing about whether it was seen.

At the end of each reply re-read the eligible queue head from its records
and give it whole. Order imminent deadline or lapse first, then work
stopped on an item, then the existing queue order. Put a workstation act
in conversation once and return it to that place only when due within a
day. Any continued subject is read from the operator's latest message.
The full list on request is two short lines per item with need, estimate,
and age. Give accounts once as a grouped list (act, date, how to put it
back) on the first operator reply after they accumulated. The proposal
answer, queue head, and accounts use the existing item and proposal paths.

The Mayor's fragment cites the shared record, uses the four kinds and
current-record rule, specifies the first screen and the form in existing
prose. Use the ask, device or word and estimate, why it is theirs, what
waits and what goes on, any lapse and its UTC date and consequence, then
what silence does. The Mayor states how to replace an older act and close a lapsed proposal.
Name the proposal as the wait where a step really needs it. Use a blocking
edge in city scope and a note across scopes pending the wait record's
existing implementation. Date checks for the world and the city. Hand off
after replying to the person's latest message, with a line in that reply,
and read the open proposals and their ages at every start. Keep a prompt in
a person's hand for that person. Queue their further bead for them to take
at a fresh start.

For a city-controlled restart, the Mayor receives the liaison's answer
before proceeding. The liaison leaves a line every time, sets down its work
and answers. For a restart controlled by the operator's act, the act gives
notice when it runs and owns the timing. The Mayor keeps current records
while it waits. Give the same unconditional line before a fresh start.

Verify: Run `cargo test --test fragment --test liaison` with the repo's
toolchain. Read both rendered prompts for a phone word, an undated
workstation act, a due act, a bare veto, and the two restart owners. The
assertions follow the semantic edits at their original test locations.
Keep only the minimum wording needed for the existing behavioral checks.
Check the unique exception in the liaison prompt and the typography check
under its mail section in `tests/liaison.rs`.

#### Task 2.2: Align the skills, restart guidance, and reference

**Covers:** 2

Edit `skills/fresh-start/SKILL.md`, `skills/notebook/SKILL.md`,
`docs/delivery.md`, `docs/reference.md`, `docs/adr/`, and affected
`tests/fragment.rs` fixtures/assertions. The fresh-start skill leaves the
line before restarting. The notebook keeps no model of the operator's
hours or whereabouts. Use a declared, dated decision from its own record
for the city's temporary conduct.

In delivery step 2 describe separately the city-controlled route and the
exception an act of the operator's hand still owns. State the surviving
controller requirement, current authority, and protected paths by reference
to WeForge Infra operations. For the operator route, keep the command and
the fixture's command delimiters in this text-only change, including the act's `--notify`, planned
restart mark, and five-minute notice. If `change-path` has changed the
procedure, preserve its preparation, activation, and confirmation path.
Remove the advance liaison request
and the return-by-log instruction. The city's verification reads the host
back. State that this command is the notice and switch sequence, and that
the change's one-shot act supplies its preflight. Tie any order interference
to the recorded run window at execution. If a scheduled job has no
compatible runtime control, refuse before the notice while it conflicts,
and report the next safe opening from the recorded schedule.
The benchmark's planned-restart mark informs the watchdog's restart
accounting. The benchmark trigger can still run. Check the actual reading
lock and accessible trigger or window records. If the act cannot establish
a clear interval, it refuses or names the real dependency and carries the
cause on the proposal. Claim no
order suspension while an act is queued. Use the normal city-controlled
delivery procedure where the city itself is running the deploy.

At the start of an operator-controlled act, check the cleared canonical
commit, target, job schedule and actual heavy lock using the deploy path's
existing guards. List all open hands and the other affected sessions and
check what the act would interrupt before the notice starts. Read the
same operative preconditions again before switching after the five
minutes. Reuse the planned-restart mark, existing deploy guards, the
post-boot health and installed-build checks, and any route-specific
confirmation record. On failure report the first failed step, target and
commit, what reached activation, and the specific retry condition. An
unavailable city read leaves the outcome open until it can be checked.
Use the city's same verification after an answer arrives. Actual act
authors take these instructions with the shared record through their
charge.

Put the answer recovery path in one reference section. The liaison is the
first address, the Mayor takes the same words if no liaison runs, and the
existing find-and-comment path covers when neither answers. Make the
commands portable using the local city setting or a caller's city argument.
Add the local ADR **Proposals carry their needs, render for a phone, and
support one read-only report**. Name the shared ADR by its landed number
and path and explain optional records, the slug label invariant, and why
counts are read on demand. Add pointers under Status in Method ADRs 0021
and 0029, with delivery in the next part. Allocate the local number at
build time. Keep `--needs` and other program flags out of live instructions
until Part 3 delivers them.

Verify: Inspect the hand and city paths in the rendered instructions and
run `cargo test --test fragment --test liaison`. The existing restart
timing cases must still pass, including late notice/mark rejection. Verify
the link to the landed Commons record. Run `nix flake check` at the build
and use the delivery doc's pin read-back and the Mayor's queue review after
merge.

### Part 3: weforge-method, the proposal programs

Work from main after the Part 2 and factory-definition merges and the
merge-stack wake. Preserve the Mayor alias and template match, state
location, staged sweep and its safety guards. Keep those constraints in the
task briefs. The reminder defaults in `factory/defaults/claude.toml` need
the reply seam from Part 2. Ship the code with the reference and prompt
flags together. Derive and review a single ordered
convoy for this part. The Mayor's deploy and first-week reading are
subsequent city work.

**Requirements**

1. CLI and MCP share five optional fields, retain old record identity, and
   reject relative dates only at the two agreed entry points.
2. Send, alert, watchdog first delivery, and reminder render from current
   facts and preserve delivery, reply, and timer behavior, including the
   operator notice floor.
3. Wake reports lapsed proposals by slug and narrows only the Mayor's
   attached-client guard on proven input.
4. The channel's report is read-only and states its cohort and gaps. Help
   and prompt text match the installed interfaces.

#### Task 3.1: Extend proposal input and stored records

**Covers:** 1

Edit `src/channel/message.rs`, `src/channel/mcp.rs`,
`src/bin/channel.rs`, `src/channel/mod.rs`, `src/channel/store.rs`, and
the argument, serialization, and store cases in `tests/channel_message.rs`,
`tests/channel_command.rs`, `tests/channel_mcp.rs`, and
`tests/channel_send.rs`, `tests/channel_store.rs`, and affected fixtures and
constructors in `tests/watchdog_lifecycle.rs`. Add typed optional `needs` (word or hand),
`takes_minutes` (positive whole minutes), `cause` (nonempty lowercase
ASCII kebab-case segments, with digits allowed), `lapses_at` (the UTC
format `Utc::parse` uses, written as a normalized RFC 3339 UTC string
`YYYY-MM-DDTHH:MM:SSZ`), and `send_back` (one nonblank line).
Expose CLI `--needs`, `--takes-minutes`, `--cause`, `--lapses-at`,
and `--send-back`. Use the shared `build` validation and MCP schema.
A hand requires `waits` in the input, while an explicit waiting word is
valid. `waits` still means the clock cannot pass it.

Use optional fields omitted in serialized JSON when absent. Read old
`unclocked: true` as `needs: word` only if explicit needs is absent, in a
deserialization boundary, with no second runtime field. Use the effective
need on read, falling back from absent needs to waits (hand) or to word.
In `Proposal::under(None)`, retain explicit kinds and set `needs: word`
when converting a previously clocked proposal to a wait, before losing
that distinction. The city setting still removes the clock, including
for old records. Leave field order and bytes intact for the no-field
ordinary legacy shapes. `is_this_proposal` keeps its exact check and
accepts the same normalized old `unclocked` representation as a narrow
fallback. Re-serialize the old record using the same writer and compare
canonical JSON. Comparing `Proposal` structs includes the transient
`asked_hours` input, which the record skips. Legacy missing
fields remain absent so a changed ask or field is a different proposal.
Preserve partial-send recovery without rewriting old records just for
having been read, and never add a cause label.

Look up an open matching proposal before new-item validation. A retry of
an already recorded item returns its dates and receipt even after its
lapse. Use the existing clock and the effective provisional deadline
after applying autonomy to reject a new past lapse or a deadline later
than the lapse, before creating anything. Create the due date in the same
Beads create as the proposal's bead, using `--due`. Read it back before
sending, including on interrupted creation or retry. Keep it separate
from `deadline`. Read optional `due_at` on the channel's `Bead` type and
preserve its existing strict parsing for other fields, including
`closed_at`. An absent due date uses a valid record lapse, if any. Report
a malformed due date to the caller or watchdog without using it to
authorize delivery or consent. Populate the due date in the newly created
row used to render. Preserve the CLI and MCP receipt shapes. A deadline
shown in an internal queued receipt is provisional until first operator
delivery.

Match the seven expressions in design §3 with case-insensitive word
boundaries (including possessives) and match the three multiword
expressions across horizontal spacing. Use the existing regex
dependency. Use it at the CLI/MCP ask input and the no-bead alert text.
Refuse with a request for the UTC date. Preserve old recorded asks on
read and send, and permit a day word in a position.

Verify: Run `cargo test --test channel_message --test channel_send --test
channel_mcp --test channel_command --test channel_store --test
watchdog_lifecycle`. Include captured old JSON with
ordinary, waiting, and city-forced unclocked records. Prove a same-input
retry returns the same bead under the same policy and does not re-send an
already delivered item. Verify an interrupted create is completed on the
same bead and fields round-trip without a second slug label. Exercise loss
of the deadline setting, explicit word + waits, hand without waits, and
a moved deadline or pending due date on a retry. The day-word cases include
case, curly and straight possessives, whole-word negatives, three phrases,
a legal date, and a legal position.

#### Task 3.2: Render the proposal from current facts at the point of send

**Covers:** 2

Edit `src/channel/message.rs`, `src/channel/mod.rs`,
`src/channel/store.rs`, `src/watchdog.rs`, and
`tests/channel_message.rs`, `tests/channel_send.rs`,
`tests/channel_mcp.rs`, `tests/watchdog_lifecycle.rs`. Take the current
deadline, effective need, due date, open count including the item, and
liaison availability into one shared rendering path. Use the existing
140-character preview with the need in its tail. Then print the need and
minute estimate, what silence does, and the UTC lapse when given. Keep
device, reason, what waits, and the lapse consequence in the unparsed
position. For a word give `Yes, an option number, no, or later` to the
liaison, with the Mayor as fallback. For a hand print a return instruction
from `send_back` when supplied. Render the stored initial description for a human
store read and the rollback fallback, and render again from the record
on each actual proposal send. A fresh, persisted row and its open-list
read supply current dates and count for `send_with`, `alert_with`, and
the watchdog delivery. Reminders use the same answer destination and
first screen, with the reminder lead. Read whether the liaison runs
before rendering a proposal send. A successful liaison-only internal mail
uses the liaison answer. For direct fallback after the liaison mail fails,
take one fresh availability reading within the existing budget and use its
result. The authenticated liaison's own `alert_with` path knows its
destination and can supply it without a separate session-list call. Keep the liaison's internal find link outside the operator's
item. Keep stored descriptions for an unreadable proposal and the
existing alert prefix semantics.

Retain the existing send and read-back-before-retry guards, stage budgets,
and stamps. Reuse the fresh open-list read immediately before delivery
rather than trusting a snapshot made before the liaison check or the
watchdog comment reads. If the item closed at that read, skip delivery.
If already stamped, reuse the receipt. An initial internal mail records
`liaison_mailed_at`; a real carrier send or `in_conversation` handover
records `PINGED_AT` and `DELIVERED_BY` (`escalate`, `watchdog`,
`liaison`, or `conversation`). A city with no carrier may
record a proposal without sending one. Treat that receipt as recorded,
not as operator-facing delivery.

Verify: Run the four named suites. A moved deadline or lapse and changed
open count are reflected in alert and watchdog output. Exercise liaison
available, unavailable, interrupted initial mail, no carrier, conversation
receipt, one initial ring despite retries, and unreadable record fallback.
Assert ordering and destination and the preview's character limit. Keep
the fixture for the old terminal block only where a stored description is
deliberately used as a fallback.

#### Task 3.3: Keep the watchdog clock behind actual delivery

**Covers:** 2

Edit `src/watchdog.rs`, the clock-line rendering in
`src/channel/message.rs`, its send callers, and tests in
`tests/watchdog_lifecycle.rs` and `tests/channel_send.rs`. In
`attend`, report answers and attempt direct fallback as today. For
`run_clock` require a readable `pinged_at` from the row you just read
or successfully stamped. Reuse the row read around direct delivery.
A first delivery in this sweep is never also a reminder in this sweep.
A failed stamp or carrier send leaves the clock gated. An internal
liaison mail or a no-carrier record cannot age into consent. A
conversation receipt suffices. For a waiting item use the newest valid
reminder or first delivery as the 72-hour anchor. A clocked item retains
its deadline and two-thirds reminder. Preserve the held-answer behavior
and current autonomy setting.

For a normal clocked item, while there is no `PINGED_AT`, treat the initial
`DEADLINE` and `REMIND_AT` as provisional for the liaison's internal
queue. At an outbound carrier send or a conversation handover, if the
provisional deadline gives less than 24 hours, calculate the deadline
and two-thirds reminder from the handover time and the existing window.
Stamp those values together with the delivery receipt. Retain the
provisional deadline when it already gives the floor, and preserve a
deadline or reminder once delivered, including one the operator has moved.
This lets a 24-hour proposal survive ordinary liaison delay without
extending a window the operator was already given. Input via the short
`Window::Minutes` drill path explicitly uses the operator's recorded
direction and retains its existing send-time window and test behavior,
including a reminder at 40 minutes and pass at 60 minutes in the
one-hour drill. Require real delivery for the drill too. A policy window
represented in whole minutes at or above 24 hours follows the normal rule.

If activating the provisional clock would overshoot a future lapse,
deliver the item as a waiting word, with that UTC lapse and what a late
answer costs. Set the existing `WAITS` metadata in the delivery update.
Use that override consistently in rendering, reminders, and the reading
while retaining the word from the record. Normal timed proposals ring
through the renderer. If a conversation receipt arrives too late for the
announced deadline, record the item as a waiting word and have the
liaison correct the announcement in that turn through its existing
answer path. Preserve the receipt's existing shape. The world
deadline therefore neither silently passes the item nor hides a usable
remaining act. If the lapse has already arrived, skip first delivery and further clock messages and leave it to the
dated wake. A legacy record with a successful
delivery stamp retains its original clock. A failed carrier or stamp
leaves the clock gated. Preserve the existing carrier retry/error
boundary. A carrier success with a lost store write cannot be proved from
the bead. A subsequently confirmed receipt is required before the clock
can run. Use the existing timestamps and wait field, with no second
clock or notification stream.

Verify: `cargo test --test watchdog_lifecycle --test channel_send` covers
a queued item at reminder and deadline, failed first delivery or stamp,
a 24-hour clock through delayed liaison delivery, an exactly 24-hour
window, an already delivered legacy item and a moved deadline,
a future lapse inside the new window, a lapsed item, a veto, a timely
conversation receipt, usual timely pass, repeating waits, autonomy
disabled, and the existing one-hour drill. Exercise the test clock
following the recorded first handover and prove that the watchdog does
not send a first ring and a reminder on that same sweep.

#### Task 3.4: Teach the wake about lapsed proposals and recent input

**Covers:** 3

Edit `src/wake.rs` and `tests/wake.rs` on the merged wake. In `dated`,
extend the existing open/blocked filter to also accept in-progress
escalations. Identify them by the escalation label and, when there is
no workflow slug, use the single other label. Ordinary in-progress checks
stay with their owners. Use the existing sweep mail key scoped to bead and
due time. A lapse mail says the proposal came due and names its change.
The Mayor closes as lapsed with the consequence or records a replacement.

In `restart_mayor`, preserve the preconditions on owed mail, idle state,
the completed prompt case, and the once-per-oldest-mail stamp. When the
Mayor row is attached, use its exact `session_name` and the socket
resolution already in `src/benchmark/ledger.rs` for the local server.
Prove the session exists on that server and read
`tmux -L <socket> list-clients -t =<session_name> -F '#{client_activity}'`
with the existing bounded process runner. Require the exact tmux target
and time values from the same clock, treating a missing/empty attached
reading, invalid/future timestamp, timeout, or unsupported runtime as
the old guard. If all clients read cleanly and the newest input is older
than 15 minutes, allow the existing reset path. A timestamp exactly at the
15-minute boundary holds the guard. Pass the sweep's clock into `restart_mayor` from `owed_turn`. Treat a
bounded tmux call error as held and let the rest of the sweep continue.
Keep the check close to reset, after the prompt and owed-mail guards.
Store neither client identities nor this observation.

Verify: `cargo test --test wake`. Using the suite's command doubles and
clock, cover the dated boundary, slug and in-progress proposal, an
ordinary in-progress check, and one mail per due stamp. For restart cover
old attached activity, recent input, equality at the boundary, multiple
clients (one recent), unreadable/absent client data or target, skipped
or positive prompt case, and once-per-mail reset. The liaison and ordinary
hands never use the new branch. Repeat the disposable tmux experiment if
the terminal-server build changes before delivery.

#### Task 3.5: Count the work put to the operator and finish the command help

**Covers:** 4

Add `src/channel/asked.rs` within the existing channel, wire it in
`src/channel/mod.rs` and `src/bin/channel.rs`, add
`commands/asked/{help.md,run.sh}` alongside the existing command
wrappers, and update `commands/escalate/help.md`, `docs/reference.md`,
the Part 2 prompt field instructions, `factory/defaults/claude.toml`, and
related command, report, fragment, and `tests/template.rs` coverage.
Give both default context advisories the reply seam from Part 2 and
keep the existing thresholds and record-first duties. The wrapper execs `weforge-channel asked "$@"`. Keep the
clock and store logic in their existing layers. Read all escalation rows
(with no limit) in the city, with created/close timestamps, due date and
existing metadata. Add a report-specific read in `src/channel/store.rs`
using the same scoped Beads JSON command. Project the returned rows
leniently for the report, preserving absent and unreadable timestamps as
separate states. Keep `Bead::from_json` strict for the channel and watchdog.
An unreadable creation time excludes the item from the two cohorts and
adds one to the report's gap count. A valid status can still contribute to
Open now, with an explicit old-age gap if needed. Read the city and clock using the channel's normal environment and the
`WEFORGE_NOW` fixture. `--days` is a positive integer defaulting to 7.
Refuse an invalid or overflowing range rather than silently truncating it.

Use `created_at` for the creation cohort and the closed timestamp for
elapsed wait. Use adjacent half-open intervals `[now-2d, now-d)` and
`[now-d, now)` where `d` is the chosen number of days in seconds. Use
`sent_at` for the short-lapse check and the original `lapses_at` for
that historical measure. Show current open count and oldest age
separately across all open proposals. Read all other counts from those
cohorts. Print compact pairs (current, previous) with explicit dates and
UTC as in design §9. Use these lines:

- **Put** — item count and counts of words and hands, inferred for older
  records as in Task 3.1. Count unreadable records as unstated for kind.
- **Minutes** — estimated total and number unstated. Print an em dash
  for a cohort with no stated estimates.
- **Rings** — count first carrier deliveries from `pinged_at` and
  delivery mode, counting a historical stamp with no mode as a first
  carrier delivery, and add at most one recorded reminder per proposal.
  Exclude conversation or no-carrier receipts from the carrier count.
  Print conversation receipts separately and label ring counts as a
  floor, for the cohort's items even if rung in a later window.
- **Sent back**, **Day words**, **Lapsing** — count nonempty `send_back`,
  a day expression in any user-facing prose field, including legacy asks
  (one count per proposal across ask, position, choice labels and trade-offs,
  reason, deadline reason, and send-back text), and a recorded lapse less than 24 hours after sending,
  respectively. A missing field is unstated and never inferred from
  historical prose. Include unknown counts where history cannot prove a
  zero, including any unreadable proposal records.
- **Causes** — count explicit tags, descending counts with alphabetical
  ties, and include unstated. Give these starter tags in help:
  `workstation-deploy`, `sign-in-or-key`, `workstation-act`,
  `outside-account`, `decision`. Other valid tags are counted as given.
- **City waited** — for the closed items in each cohort, sort the valid
  nonnegative elapsed times and report nearest-rank p50 and p90
  (`ceil(p*n)`, one-based), count, and units. For one through four valid
  closes give the longest and the count. If no valid close is available,
  give the count and an em dash. Report unreadable timestamps as a gap.

Use no list of individual proposal content, no new persisted counters, and
no notification. The report's UTC dates and counts concern the city's own
records. Teach the Mayor to supply field values whenever applicable and the
liaison to run the report on request. The ordinary weekly review reads it,
and only the Mayor's first-week evidence is required for this change.

Verify: `cargo test --test channel_command --test channel_message --test
channel_send --test channel_mcp --test channel_store --test watchdog_lifecycle
--test wake --test fragment --test liaison --test template`. Add fixture-store cases for exact boundaries,
open and closed mixes, old and malformed records, first carrier,
conversation and no-carrier receipts, the reminder floor, lapse boundary,
ties and small counts. Assert no store writes and test the command wrapper
and help, including the help suite's host-name check. Run the existing full `nix flake check` at the build. On Babbie
the build follows the standing heavy-run procedure. The Mayor then follows
the program deploy and read-back in Order and completion.

### Part 4: city, the Mayor's live instructions

This part is owned by the Mayor and uses one task in the city's scope.

**Requirements**

1. The active city instructions and reminders implement the seam and the
   restart owner, with response recovery findable from the city.

#### Task 4.1: Align the city's active prompt and reminders

**Covers:** 1

Edit `agents/mayor/prompt.template.md` in the city's checkout or the
active city-facts fragment if factory-definition has moved the city's
paragraph there. Read the working city's `city.toml`, the effective
prompt, and `AGENTS.md`. Keep the stated distinction between a reachable
workstation, available deploy authority, and the exception that needs the
operator. Make the queued act own its own preflight, notice and outcome,
and use the method reference for the way in when neither session answers.
For any local context-advisory overrides in `city.toml`, phrase both
reminders with the reply seam and the record-first duty. The pack's
defaults follow in Part 3. If the city already uses those defaults, check
the effective wording after Part 3. Read the `change-path` city change
first if it already owns these lines. Adjust
any related text in `AGENTS.md` to match. Read private charters against the
same test through their owner. Keep the city change and its details in
their own scope.

Verify: Read the diff and run the city's existing lint and effective
prompt rendering against the live pin. Read the Mayor's and liaison's
reminder strings from effective configuration, follow the link for fallback
answers, and record the merged city head, pin and the two effective readings
on the city task.

## Library

The need was a technique for changing the proposal record without a
cutover, so that stored proposals retain their meaning through a phased
delivery. The design's Library section already informs the handover,
queue, and measurement choices. The plan's reading of incremental schema
change informs the unchanged-record and retry fixtures in Task 3.1
(library record, 1). The old store is itself the compatibility boundary
here, so the reader absorbs the change at the boundary without a data
rewrite. The private record is
`pentaxis93-library: citations/weforge-method/2026-12-22-operator-state.md`.
It lists no catalog corrections.

## Outside review

Gemini Neon High (`gemini-4-neon-high`) reviewed draft blob
`267e1251f6de05ed07697ed57a0de2ffa4195f28` on December 22, 2026 through
Antigravity CLI 1.5.20. The run record contains 38 entries for that model.
The review called for revision before derivation. The plan incorporates
the four blocking findings and the smaller interface findings:

1. First delivery activates a provisional clock where it would otherwise
   give less than 24 hours. Delivered deadlines and operator-directed short
   drills retain their contracts. A lapse that will precede a fair deadline
   leaves a waiting word for the dated case.
2. The renderer uses the five fields and keeps first-screen prose in the
   position without interpreting prefixes. Legacy prose retains its date
   and the word answer includes yes.
3. Part 3 updates the factory's shared context reminders, and Part 4
   updates the live city's local overrides where present.
4. The send and watchdog readers keep their strict store interface. The
   report handles missing or unreadable time evidence per row.
5. The task briefs specify compatibility by serialized records, lookup before
   lapse validation, the existing delivery keys, the exact tmux error
   fallback, the relevant test targets, and day-word coverage for both
   historical cohorts. Delivery-window checks use the existing receipt and
   wait metadata instead of the draft's proposed extra Mayor mail. The
   first-screen and rebase instructions travel with the derived parts.
