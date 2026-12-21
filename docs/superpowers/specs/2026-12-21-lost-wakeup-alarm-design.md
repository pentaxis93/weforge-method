# lost-wakeup-alarm: design

Date: 2026-12-21

Slug: lost-wakeup-alarm

Home: weforge-method

Status: derived alone, on the pinch route, on 2026-12-21, by a hand of the
weforge-method rig on Claude Opus 5.5 (`claude-opus-5-5`), from the Mayor's
charge of 2026-12-21 22:59Z and the change's brief on its epic (the operator's
intent of 2026-11-21). The operator was not in the chair; every answer that
would have been theirs is marked so under Answered from silence.

Sources read: weforge-method at 5ed9f3c3 (including
`skills/derivation/SKILL.md`, the method followed here); weforge-commons at
7f668a3; pentaxis93-city (the city's repository, `~/cities/weforge`) at
6a82587; Gas City at tag v1.5.1 (4f698fe2) and gascity-packs at c6f0a9aa,
read for what upstream does with unread mail, failed nudges and stale work;
bd's source at version 1.3.2; the operator's standing decisions and the city's
planning stores, read live between 2026-12-21 23:03Z and 23:20Z. Claims about
the repositories, tools or host that these sources do not establish are marked
[unverified] and gathered under Unverified repository claims (for the plan).

## Intent

A city of sessions works by crossings: one session mails another and waits, or
sets a piece of work aside until something happens. When a crossing is lost,
nothing errors. The mail sits unread, the wait never ends, and the work stops
in silence. Someone running a small city would see only that nothing is
happening, and could not tell why.

This change makes that silence speak. When a message between the city's
sessions is left where no one will read it, or a wait has no end, the Mayor
is told, with where to look. It is detection only. It does not retry,
acknowledge or redeliver anything; that is acknowledged-crossings, a later
change. The Mayor judges what to do, as it does with every other condition the
city's watch reports.

Much of this exists already, and this design adds only what is missing. The
wake's sweep opens a turn the Mayor or the liaison owes for unread mail. It
restarts a Mayor that does not take that turn, and tells the Mayor of a
liaison that does not. The watchdog takes the Mayor's mail unread past an hour
outside the city. The sweep also mails dated checks, prompts that wait, quiet
or gone hands, stalled steps and parks. Three things are not covered:

1. **Mail to a hand that the hand does not take.** A hand that waits on its
   bead, or that a person works in, is never reported quiet. If the mail meant
   to wake it does not, nothing tells anyone.
2. **Mail no session will ever take.** Gas City leaves mail where it is when its
   recipient's session closes, and nothing in upstream reports unread mail. In
   the city's store on 2026-12-21, 86 unread mails were addressed to sessions
   that the session list did not hold. Some are replies carrying a decision
   that a worker had asked for.
3. **A wait that names nothing.** A bead set `blocked` with nothing blocking it,
   a bead deferred with no date, or a bead in progress that nobody holds. Each
   stays exactly as it is, and nothing returns to it. A rough reading of the
   stores on 2026-12-21 found about a dozen, the oldest since 2026-11-15.

## Decided and proposed

### Decided by the operator before this session

- **The change's intent** (2026-11-21, through the liaison, 16:54Z; the
  brief on the change's epic). When a message between a city's sessions goes
  unread, or a wait has no end, someone is told, instead of the city falling
  silent. Detection only: no retry, acknowledgement or redelivery protocol;
  that is acknowledged-crossings, after the release. Reason, the operator's:
  it is the silent kind of failure; nothing errors and the work stops, and a
  new operator running a small city could not diagnose it. The wake-up
  failures themselves are left until the store is fixed under
  city-performance, and looked at again then.
- **acknowledged-crossings follows** (2026-11-21, the same conversation).
  Every crossing acknowledged and every wait bounded is architecture across
  the protocol, and comes after this detection. Reason, the operator's: with a
  healthy store wake-ups mostly get through, so it can follow.
- **What may stop work** (standing decision, 2026-11-28 02:03Z). The city
  has no holds. Only a real dependency stops work, planned as a dependency
  relationship, so every wait names something that can be checked: a merge,
  another bead, a machine reading, the operator's word. Reason, the
  operator's: that week's stalls came from holds that outlived their reasons.
- **workflow-deep-dive** (2026-11-28, widened 2026-12-10). No work falls
  through the cracks, and queue management, the city's model configuration and
  when to spend capacity are designed as one work line. That line is
  separate from this change. This spec goes to it as material and closes
  nothing there.
- **How the city treats the operator's time** (standing decision,
  2026-12-09 16:08Z). Nothing the city asks of the operator needs an answer
  sooner than 24 hours, and the city never tracks when they are awake. Reason,
  the operator's: humans and agents work on different time frames, and the
  city is designed so that when they answer does not matter, within a day.
- **A mechanism upstream Gas City already has** (standing decision,
  2026-11-17). Upstream's native way is the default, and a deviation needs a
  good reason, recorded. Reason, the operator's: a native mechanism is one
  WeForge can count on without maintaining it.
- **Building internal machinery** (standing decision, 2026-12-19, its
  reason replaced the same day). Less is better: new machinery is built only
  where what exists cannot carry the work, and the design says why. Reason,
  the operator's: internal machinery is expensive to maintain for its whole
  life.
- **A rule in the city's records that binds how work is done** (standing
  decision, 2026-12-14). Such a rule binds only by a load-bearing reason.
- **How a design is made** (standing decision, 2026-12-21 21:46Z, until
  2026-12-25 14:00Z). Designs are derived without the operator in the loop.
  An answer that would be theirs is labelled as answered from silence, review
  is by a model of another family, and the liaison approves the finished spec.
- **Who reviews a piece of work** (standing decision, 2026-12-11). A
  model of another family than the author's, at its kind's tier, counted by
  the model the run's record shows.
- **The city's watch is Gas City's** (weforge-method ADR 0049). The controller
  and programs notice, the Mayor judges, and a person hears only what the
  Mayor cannot act on. A condition is mailed under one key that holds no time.

### Set by the liaison, the approver, before this session

- **One wait record** (the liaison's condition on keeping this design, carried
  by the Mayor's mail of 2026-12-21 23:40Z; the liaison's, not the
  operator's). A wait is recorded in one place, the method's
  (`weforge.wait.*`, which `src/wait.rs` owns), and the design adds no other
  wait record beside it. The mail gave no reason. This design adds no record:
  it reads the records the stores already keep.

### Decided by the operator in this session

None: the operator was not in the chair.

### Proposed by this design

1. **Tell the Mayor; act on nothing.** Each of the three gaps becomes a case of
   the wake's sweep that tells the Mayor, in the form ADR 0049 set. No case
   nudges, restarts, forwards, archives or changes a bead.
2. **A hand that owes a turn is told after fifteen minutes.** This is the
   rung the liaison already has, applied to hands. A hand a person works in is
   left out.
3. **Mail no session will take is told as one standing condition.** This
   covers unread mail whose recipient has no session, except mail to the
   person (`human`).
4. **A wait that names nothing is told as one standing condition.** This is
   read from the stores the sweep already reads, by the standing decision's
   rule that every wait names something checkable.
5. **One read-only command, `gc weforge-method lost`,** lists what the second
   and third cases found, so that the Mayor can act on each item. The sweep's
   mail, which is public, holds only counts.
6. **The hand's prompt and the commons' loop say how a wait is recorded,** in
   the forms the sweep reads.

## Design

### 1. What is watched today, and what this adds

| A crossing or wait | What tells of it now (weforge-method at 5ed9f3c3) | This design |
| --- | --- | --- |
| Mail to the Mayor, unread while it is idle | `owed`: nudge at 2 min, restart at 15 min (`src/wake.rs` `owed_turn`, `restart_mayor`); the watchdog fails the outside check at 60 min (`src/watchdog.rs` `MAIL_LIMIT_SECS`) | unchanged |
| Mail to the liaison, unread while it is idle | `owed`: nudge at 2 min, the Mayor told at 15 min (`liaison-stuck`) | unchanged |
| Mail to a hand, unread | nothing; a hand is quiet only if it works alone, is idle past the quiet limit and its bead waits on nothing the store records (`hands`) | **case A** |
| Unread mail whose recipient has no session | nothing, here or upstream | **case B** |
| Unread mail to another live session (a pool worker, a session a person works in that is not a hand, upstream's dispatchers, fixtures) | nothing | not told (Answered from silence, 3) |
| Unread mail to `human` | nothing | not told (Answered from silence, 4; the operator's) |
| A wait on a date | `dated` (ADR 0037) | unchanged |
| A wait on another bead | the store's blocking edge; that bead's own state | unchanged |
| A wait on an owner's merge or word | the owner-merge patrol and the watchdog's reminders | unchanged |
| A wait on a prompt, a stalled step, a parked build | `prompts`, `pool`, `parks` | unchanged |
| A hand gone or not started | `hands` | unchanged |
| A wait that names nothing | nothing | **case C** |

Why the sweep, and why no new program: the sweep already reads, each five
minutes, every open bead of every scope, the session list and the Mayor's and
liaison's open mail. It already mails a condition under one key with its
repeat, and nudges the Mayor after its run's mail. Each case below is a
judgment over those reads, plus one further read of the open mail. A new order,
program or session would repeat the reads, the keys and the run's budget (the
standing decision on internal machinery). Upstream has nothing to use in its
place. Gas City v1.5.1 sweeps only read mail (`internal/mail/beadmail` closes
message beads labelled `read` past their retention) and never touches unread
mail. A nudge that fails is retried and then dropped as a dead letter, with no
event. Mail is left in place when its recipient's session closes. bd's `stale`
lists beads by age alone, and nothing upstream reads a `blocked` status with no
blocker or a `defer` with no date. The departure is recorded with what would
retire it (section 8).

Why the unread mail and not the failed nudge: the mail is what is lost. Gas
City withdraws a nudge whose mail has been read, so a failed nudge for read
mail loses nothing. A mail sent without `--notify` has no nudge to fail at
all. Reading the mail's state catches both, and needs no event that upstream
does not raise.

### 2. Case A: a hand that owes a turn

A hand owes a turn when it holds mail from others, unread, that arrived after
its last activity. This is the same reading `standing::owed` (`src/standing.rs`)
makes for the Mayor and the liaison: mail that came before the last activity
was shown at that turn's prompt, and mail the hand sent itself waits for no
turn.

- **Who.** Every session the session list holds under a hand's alias
  (`charge::is_hand_alias`) that is live, asleep or suspended; a stopped or
  missing hand is the hands case's, which tells it as gone. A hand asleep or suspended with unread mail that was
  sent without `--notify` never wakes, since Gas City requests a wake only for
  `--notify` (its help for `gc mail send`). That is the case this most needs to
  catch. Two kinds are left out: a hand whose charge's record reads `Works: with
  a person`, whose mail waits for the person's next prompt at the person's own
  pace (the standing decision of 2026-12-09), and a hand the prompts' case read
  as waiting on a prompt at this run, which that case has already told of.
- **When.** The oldest owed mail is at least 15 minutes old. This is the
  limit at which the sweep restarts the Mayor and tells of the liaison
  (`RESTART_AFTER`).
- **What.** One mail to the Mayor: the hand's alias, the change's slug where
  known, the rig, the age of its oldest owed mail, and where to look
  (`gc mail inbox <alias>`, `gc session peek <alias>`). It holds no store ID.
  The key is the hand's alias with the oldest owed mail's ID, so that a later
  mail left unread after the first is answered is told again. It repeats every
  six hours while it stands, as `liaison-stuck` does.
- **What the program does not do.** It does not nudge, wake or restart the
  hand. That is the retry this change leaves to acknowledged-crossings, and the
  Mayor's response is the Mayor's (section 7).

This sits beside design-desk without replacing it. That change, planned and
not built at 5ed9f3c3, probed that `--notify` wakes a live idle or suspended
hand, and so decided not to extend the owed-turn rule's nudge to hands
(`docs/superpowers/plans/2026-12-19-design-desk.md`, decision 2). Case A adds
no nudge. It tells the Mayor when a hand's mail was not taken, which covers the
mail that no `--notify` carried and a wake that did not happen, and it holds
whatever design-desk's waits are.

### 3. Case B: mail no session will take

A letter is a mail bead that is open and not labelled `read`, whose recipient
(its assignee) is not `human` and matches no session in the session list that
is not closed: no session's ID, alias or name equals it. An alias without a rig
prefix matches a prefixed alias as `hand_session` already reads it. A letter
counts once it is older than the sweep's quiet limit (`WEFORGE_WAKE_QUIET`),
so that a session restarting under its alias is not read as gone.

Mail to an alias reaches the alias's next session, since Gas City keeps a
session's mailbox under its alias [unverified]. A letter is therefore mostly
one of three kinds:

- mail addressed to a session's ID, such as a reply to a worker that has since
  drained;
- mail to a hand that was closed before it read the mail;
- mail to a session that was removed.

On 2026-12-21 the city held 86. Most were the Mayor's notices of a restart,
sent to sessions that the restart then closed. Some were the Mayor's replies to
a question a worker had asked, which the worker never saw.

- **What.** One mail to the Mayor for the whole condition, under one fixed
  key: how many letters, to how many recipients, the age of the oldest, and
  `gc weforge-method lost` to list them. It holds no recipient, since a
  recipient may be a session's ID, which is a store ID.
- **Repeat.** Every six hours while any letter stands, which is the repeat of
  `checks` and of the room the Mayor cannot fill. A letter clears only by the
  Mayor's act, so an hourly return would spend the Mayor's turns on a list
  that has not changed.
- **What clears it.** The Mayor reads each letter, sends on what still
  matters to whoever now holds the work, and archives the rest
  (`gc mail archive`). That act is the Mayor's, and is not a protocol of the
  program's.

### 4. Case C: a wait that names nothing

The standing decision of 2026-11-28 says every wait names something that can
be checked. Case C reads every open bead the sweep already lists, and tells the
Mayor of each one that waits on nothing it can check. A bead waits on nothing
when it falls in one of these three classes:

1. **`blocked` with nothing named.** The status is `blocked` and none of
   these holds:
   - an open blocking edge (`waits_on_store`'s edge reading);
   - a due date (ADR 0037);
   - a defer date;
   - a wait record (`weforge.wait.proposal`, and design-desk's `weforge.wait.on`
     once that lands);
   - an escalation's record (`weforge.escalation.waits` or
     `weforge.escalation.deadline`);
   - being a workflow bead (`gc.kind` = `workflow` or a `gc.root_bead_id`),
     which `pool` and `parks` already read.
2. **`deferred` with no date.** The status is `deferred` with neither a
   defer date nor a due date. bd's `defer` without `--until` is an icebox
   from which nothing returns it.
3. **`in_progress` held by nobody.** The status is `in_progress` with no
   assignee. Four kinds of bead are left out, since each is held by something
   the city already reads:
   - a phase bead (labelled `phase:<name>`), whose state is its parts';
   - an epic;
   - a workflow bead;
   - a bead a running build holds [unverified: the plan reads which beads a
     running build leaves in progress with no assignee, and leaves them out].
   An in-progress bead assigned to a session that has gone is upstream's orphan
   sweep's, or the hands case's for a hand.

Mail, session and other beads of no work type are not read [unverified: the
plan lists the issue types the stores hold and leaves out each that is not
work]. A bead counts once its last update is older than the sweep's quiet
limit, so that a session setting a bead blocked has time to name its wait.

- **What.** One mail to the Mayor for the condition, under one fixed key: how
  many such beads, in which scopes (the city, or a rig by name), the oldest
  one's age, and `gc weforge-method lost` to list them. It holds no store ID
  or title.
- **Repeat.** Every six hours while any stands, for the reason given in case
  B.
- **What clears it.** Naming the wait or ending it: a blocking edge (`bd dep
  add`), a due date, the wait record, an assignee, back to `open`, or a close.
  That choice is the Mayor's.

The read of open beads adds `deferred` to the statuses it lists, which are
`open,in_progress,blocked` at 5ed9f3c3 (`open_beads`). Every other case that
reads the list keeps its own filter on status, so none of them reads a deferred
bead it did not read before [unverified: the plan checks each reader of
`Beads::all` and `Stores`].

Ready work is not this case. A bead that is open and unblocked waits for
someone to take it up, and whether ready work is taken up is the queue's
question, which belongs to workflow-deep-dive's line. The room case already
tells the Mayor of room left unused while ready work waits.

### 5. The listing: `gc weforge-method lost`

```sh
gc weforge-method lost [--json] [--city <path>]
```

It is read-only, as `gc weforge-method prompt list` is: it takes no lock,
reads and writes no state of the wake, and mails no one. It prints, for the
Mayor's eyes on the host, every letter and every wait that names nothing, by
the same judgment the sweep's cases make (one function, so that the two cannot
disagree):

```text
letter  <mail ID>  to <recipient>  from <sender>  <age>
wait    <scope>  <bead ID>  <status>  <age>  <slug or ->  <class>
```

`<class>` is `blocked`, `deferred` or `unheld`. With `--json` it gives the same
facts as objects. A letter's line also says, where the recipient is a closed
session whose alias now runs as another session, that alias, so that the Mayor
can send the letter on [unverified: whether `gc session list` holds closed
sessions with their alias, or the session's bead must be read].

Its home follows `prompt`: `commands/lost/run.sh` runs `weforge-wake lost`, and
`commands/lost/help.md` is its help. Upstream has no command that lists either
thing, which is the reason for the command, recorded in the ledger.

### 6. The sweep's run

- **Cases.** `hand-owed` follows `hands`; `letters` and `open-waits` follow
  `item-due`. Each has a judging budget of its own, as every case does. None
  joins `CORE`, so a run that skips one is partial and not incomplete.
- **Reads.** One read per run lists the open mail of every recipient (`bd list
  --type message --status open`), and the Mayor's and the liaison's open mail
  and unread mail are taken from it. At 5ed9f3c3 these come from one read per
  recipient (`open_rows`). One read in place of three keeps the run's store
  calls level. The 174 open mail beads of 2026-12-21 are one small listing.
- **Keys.** `hand-owed` keys by its identity (alias and oldest mail), and
  `letters` and `open-waits` by their fixed names. All take ADR 0049's form,
  with no time in any key.
- **The mail's form.** The body is that of ADR 0024: the case, the rig and
  the slug where known, and where to look. It holds no store ID, title, pane
  text or reason, since the mail is public and a rig may be private.

### 7. What the Mayor and a hand do

**The Mayor's fragment** (`template-fragments/weforge-method-mayor.template.md`,
"Hands and work that stops") gains three responses:

- *A hand owes a turn.* Read its inbox and its pane. If it is idle, nudge it
  once, or send the mail again with `--notify`. If it is gone, it is a gone
  hand.
- *Letters.* List them, send on what still matters to whoever holds that
  work now, and archive the rest.
- *Waits that name nothing.* List them, then name each wait or end it.

As with every watcher's mail, a tell is marked read once it is handled, since
its repeat is what keeps a standing condition in front of the Mayor.

**The hand's prompt** (`agents/hand/prompt.template.md`) gains one rule. A hand
that sets its bead aside records what it waits on in a form the store checks:

- a blocking edge to the bead it waits on;
- a due date for a time;
- the wait record for an owner or the liaison, once design-desk adds it.

It never uses a bare `blocked` status. A bare status is what case C tells of.
design-desk changes the same prompt, and whichever lands second takes the
other's text as it stands.

### 8. Records and readers

- **The ADR** (section "The records").
- **The ledger** (`docs/upstream/departures.md`, "What the city adds where
  upstream has nothing") gains three rows, each with what retires it:
  - The sweep's tells of a hand's owed turn, of letters and of waits that name
    nothing. Retired by upstream reporting mail left unread past a bound, and
    a status that blocks with nothing named.
  - The command `lost`. Retired by an upstream command that lists both.
  - The open mail read once. Not a departure, so no row.
- **Readers of the changed names** in weforge-method at 5ed9f3c3, for the plan
  to update:
  - the sweep's case table and its tests (`src/wake.rs` `CASES`,
    `tests/wake.rs`);
  - the order's comment (`orders/wake-sweep.toml`);
  - the wake's reference (`docs/reference.md`) and the README's account of what
    the wake tells;
  - the roadmap's capabilities (`docs/roadmap.md`);
  - the Mayor's fragment and the hand's prompt;
  - `docs/upstream/departures.md`.

  This list is a floor, not a ceiling. The outcome's scopes are the case names
  (`CASES`' comment), so a reader of the order's outcome by scope sees three
  new names [unverified: the plan finds every reader of the outcome's scopes].
- **The commons.** weforge-commons' `CONTRIBUTING.md`, the loop's first moment,
  gains one sentence saying the forms a wait takes: a blocking edge to what it
  waits on, a due date, or the wait record. A wait in any other form is told to
  the Mayor as a wait that names nothing. The reason is load-bearing, which the
  standing decision of 2026-12-14 asks of a rule: the sweep reads these forms
  and no other. Where the loop's text has moved to the pack's `loop` skill by
  the time the part lands (factory-definition, in flight), the sentence goes
  where the text is.

### 9. The private city, and the question open with the operator

The operator has an open question with no deadline: whether the private city
(the route's next milestone) keeps the gates set for the stranger's release.
This change is one of those gates. The design fits either answer.

- Nothing in it depends on Babbie, the operator's own pack or a particular
  forge. The three cases read only Gas City's session list, mail and the
  planning stores. They tell the city's Mayor, which every WeForge city runs.
- Its parts are ordered so that the pack's part stands alone. If the gate
  holds, the private city waits on part 1's merge, which its city takes with
  the pack, and on nothing of Babbie's. If the gate falls, the change lands on
  its own schedule and the private city takes it at its next upgrade.
- The last rung differs by city. On Babbie, mail the Mayor leaves unread
  reaches the operator through the watchdog's outside check. A city that
  configures no such check (the watchdog's `WEFORGE_WATCHDOG_CITY_PING`) ends
  at the Mayor's restart. That is true today and this design does not change
  it. Whether a client's city must have an outside check is the hosting work's
  to decide, not this change's.

## Tests

In `tests/wake.rs`, with its double of `gc` and `bd`:

- **Case A.** A hand that has been idle with mail from the Mayor after its last
  activity, 15 minutes old, is told once with its alias and no store ID. Each
  of these is not told:
  - mail 14 minutes old;
  - the hand's own mail;
  - mail older than its last activity;
  - a hand whose record reads `Works: with a person`;
  - a hand the prompts' case reads as waiting.

  An asleep or suspended hand is told. The program sends no nudge, reset or
  wake. A second unread mail after the first is read is told under a new key.
- **Case B.** A mail older than the quiet limit to a closed session's ID, and
  one to an alias no session holds, are told in one mail with their count and
  oldest age. Each of these is not a letter:
  - mail to `human`;
  - mail to a live, asleep or suspended session's ID or alias;
  - mail to a prefixed alias given without its prefix;
  - read mail;
  - mail younger than the limit.

  The fixed key repeats no oftener than six hours.
- **Case C.** One bead of each class is told: `blocked` with nothing named,
  `deferred` with no date, and `in_progress` with no assignee. Each exclusion
  of section 4 is not told. The deferred status is read without changing what
  any other case reads.
- **The listing.** `lost` prints what the cases find, from the same judgment,
  in both forms, and writes no state of the wake.
- **The run.** The open mail is read once, and the Mayor's owed turn and the
  liaison's `liaison-stuck` behave as before.

No test may freeze the mail's or the help's wording beyond its key, its case
name and the absence of store IDs. The wording is prose and will be revised.

## The records

- **A new ADR in weforge-method**, numbered the next free number when it lands
  (0050 is claimed by design-desk's plan [unverified: the plan takes the number
  free at its time]). Its title: *Mail no session takes, and a wait that names
  nothing, are told to the Mayor by the wake's sweep*. It records:
  - the three cases;
  - detection only, and why no case acts;
  - the rule for a wait that names nothing, and its source, the standing
    decision of 2026-11-28;
  - why the sweep is the home, and why the unread mail is read and not the
    failed nudge;
  - the command.

  It amends ADR 0024, whose sweep gains cases, and cites ADR 0049 for the form
  and ADR 0037 for dated checks.
- **The ledger** (section 8).
- **weforge-commons' `CONTRIBUTING.md`**: one sentence (section 8). No commons
  ADR. The rule it carries is the operator's standing decision, already on
  record. The sentence says how it is read, and that is a convention with its
  reason stated beside it.

## The parts, in order

1. **Part 1, weforge-method.** The three cases, the open mail read once and
   the deferred status read, the command `lost` with its help, the Mayor's
   fragment and the hand's prompt, the reference, README, roadmap and order
   comment, the ledger and the ADR, with their tests.
   - Waits on nothing. It meets design-desk's part 1 in `src/wake.rs`, the
     hand's prompt and the Mayor's fragment. Whichever lands second rebases on
     the other. Case C reads `weforge.wait.on` as a named wait once that key
     exists.
   - Closes on `cargo test`, `nix flake check` (under `flock
     /var/mnt/scratch/heavy-run.lock`) and a review of the patch by a model of
     another family.
   - Changing `src/` needs a deploy, and changing `agents/` opens a route audit.
2. **Part 2, the deploy on Babbie (pentaxis93-city).**
   - Waits on part 1's merge.
   - Deploys the pack by `docs/delivery.md`.
   - Reads the first run's three tells.
   - The Mayor clears the backlog with `gc weforge-method lost`. It sends on
     each letter that still matters and archives the rest, and names or ends
     each wait.
   - Then the live check (Completion).
   - Changes no file of the city's unless the plan finds an override to set.
3. **Part 3, weforge-commons.**
   - Waits on part 2's live check, so that the sentence describes what runs.
   - Adds the sentence to `CONTRIBUTING.md`, or to wherever the loop's text
     lives then.

## Completion

The change is done when:

- part 1 is merged with its checks and review, and the pack runs on Babbie at
  its commit (`gc weforge-method pin --check` reads level);
- on Babbie, these live checks pass, each against a probe made for the check
  and removed after it:
  - a probe hand, suspended, given a mail without `--notify`, is told to the
    Mayor within 25 minutes, which is the 15-minute limit and two runs;
  - a probe mail to a closed probe session is counted in a letters mail, and
    listed by `lost`;
  - a probe bead set `blocked` with nothing named is counted in an open-waits
    mail, and listed by `lost`;
  - none of the three mails holds a store ID;
- the backlog found at the deploy is cleared: `gc weforge-method lost` lists
  nothing that was there at the deploy, or only items the Mayor has recorded
  a reason to leave standing;
- weforge-commons' sentence is merged;
- the epic's brief is rewritten to the approved spec, and this change's phase
  beads are closed by whoever the loop names.

## Answered from silence

Each answer below was made by the designer (this hand), with no decision of the
operator's determining it. Those marked **the operator's** are ones the
operator would have answered.

1. **The Mayor is told, never the sender.** The sender of a letter has often
   gone, and ADR 0049 puts judgment with the Mayor. Telling the sender would
   need a second route that the Mayor's covers.
2. **A hand's owed turn is told at 15 minutes and repeated every six hours.**
   These are the liaison's limit and repeat, `liaison-stuck`, so that the
   Mayor reads both the same way.
3. **Live sessions that are neither standing nor hands are not told of.**
   These are pool workers, sessions a person works in that are not hands,
   upstream's dispatchers and fixtures. Each takes mail by its own role, or
   not at all. On 2026-12-21 four such sessions held 64 unread mails, among
   them the Mayor's restart notices to upstream's dispatchers. A tell would recur with nothing for the Mayor to do. Their
   mail becomes a letter once their session closes.
4. **Mail to `human` is not told — the operator's.** It is the person's
   mailbox, read at the person's pace, and the city never tracks that pace
   (the standing decision of 2026-12-09). In this city the operator talks
   through the liaison (ADR 0029). The operator may want a client's city, where
   a person might read `gc mail`, to watch it. Recommendation: leave it out,
   and let the hosting work decide how a client is reached.
5. **A hand a person works in is left out of case A,** for the reason in
   answer 4: its mail waits for the person.
6. **Letters and waits are each told as one condition under a fixed key,
   every six hours.** One mail per condition keeps the Mayor's turns level
   whatever the count. Six hours is the repeat the sweep already gives
   conditions that clear only by the Mayor's act.
7. **A letter or a wait counts once it is older than the sweep's quiet
   limit.** This gives room for a restart, or for a hand to name its wait. The
   limit is the city's existing setting, so nothing new is configured.
8. **The three classes of a wait that names nothing, and their exclusions**
   (section 4). They are read from the standing decision of 2026-11-28 and the
   records the city keeps today. Ready work is left to workflow-deep-dive.
9. **The command's name, `lost`,** after the change. The word "stranded" is
   taken: it is upstream's word for a worker whose runtime has died
   (`session.stranded`), which the sweep already reads.
10. **A command at all.** The tells hold no IDs, so the Mayor needs a list on
    the host. `prompt` is the precedent.
11. **No line on the capacity card.** The tells and the listing reach the
    Mayor, and the card can add a count later if the Mayor misses one.
12. **The open mail read once per run.** This keeps store calls level as the
    cases grow.
13. **The unread mail read, not the failed nudge** (section 1).
14. **The commons sentence, and no commons ADR** (The records). This is a
    convention with its reason, under the standing decision of 2026-12-14.
15. **The mail's content: counts, scopes, oldest age, where to look,** and no
    recipient, ID or title, under ADR 0024's rule for public mail.
16. **The completion's probes and the 25-minute bound.** The bound is the
    limit plus two of the sweep's five-minute runs.
17. **The design does not merge lost-wakeup-alarm, acknowledged-crossings and
    workflow-deep-dive into one design with a general wait record.** It reads
    the records that exist and adds none. Merging the three intents is the
    operator's, since they set them apart and in an order. This design leaves
    them apart.

## Non-goals

- Retrying, acknowledging or redelivering anything, and bounding every wait
  with a required end. These are acknowledged-crossings.
- Whether ready work is taken up, the queue's order, and when capacity is spent.
  These are workflow-deep-dive.
- The wake-up failures themselves, which the operator left to city-performance's
  store fix.
- A general wait record that every wait must declare.
- Reading Gas City's dead-lettered nudges (`gc nudge`).
- Changing what the Mayor's and the liaison's owed turns do.
- Watching mail to a person.
- A line on the capacity card.

## Constraints

- No case acts: no nudge, wake, restart, forward, archive or bead write. That
  is the operator's "detection only".
- The run stays within its budget. Every new case has its own judging bound,
  and the run's mail is sent as ADR 0024 sets: each case's first before any
  case's second, the rest left to the next run.
- `CORE` is unchanged, so the watchdog's reading of a completed sweep run
  (`last_complete`) means what it meant.
- The Mayor's and the liaison's owed turns, `liaison-stuck`, the watchdog and
  every other case behave as before.
- No mail holds a store ID, a title, a recipient that is a session's ID, a
  pane's text or a reason.
- Nothing is written to the planning stores by the sweep or the command.
- design-desk's records (`weforge.wait.on`, its boot-report line) are read as
  they land and not redesigned here.

## Library

Need: which published patterns detect a message never consumed and a wait that
never ends, and who should hear of each without the alarm becoming noise, to
decide what the sweep tells, to whom, and how often.

Form: citations. The library was read, and the record holds the passages
cited: pentaxis93-library:
`citations/weforge-method/2026-12-21-lost-wakeup-alarm-design.md`. The
wait and alarm side is covered. The message side (who should be told of a
message never consumed) is not covered by any book read, and the design's
answers there are its own.

The design's judgments rest on these passages:

- one tell per condition, with a body that says where to look and a slow
  repeat for conditions that clear only by the Mayor's act (library record,
  2, 6);
- the sweep reads the state that should have progressed, not the failed
  nudge (library record, 3);
- reporting rather than acting, since a limit alone cannot tell slow from
  gone (library record, 4);
- counts in the tells, with each item judged on its own in the listing
  (library record, 5).

The record lists four corrections to the catalogue.

## For the operator

- **Mail to you, `human`, is not watched** (Answered from silence, 4). In this
  city you are reached through the liaison. Say if a city should watch a
  person's mailbox.
- **The gates question stays yours.** It asks whether the private city keeps the
  gates set for the stranger's release, and this change is one of them. The
  design fits either answer (section 9).
- **The three intents stay apart** (Answered from silence, 17). One design
  with a general wait record could serve this change, acknowledged-crossings'
  bounded waits and workflow-deep-dive together. This design takes only the
  detection, and leaves merging the three to you.

## Unverified repository claims (for the plan)

- Gas City keeps a session's mailbox under its alias, so that mail to an alias
  reaches the alias's next session. This was inferred from upstream's
  `MailboxAddresses`, not tested.
- Which beads a running build leaves `in_progress` with no assignee, which
  case C must leave out.
- Which issue types the planning stores hold that are not work (mail, session
  beads, gates, molecules, convoys), and which case C must leave out.
- That adding `deferred` to the sweep's read of open beads changes nothing
  another case reads; every reader of `Beads::all` and `Stores` is checked.
- Whether `gc session list --json` holds closed sessions with their alias, or
  a closed session's alias must be read from its bead, for the listing's note.
- Every reader of the sweep outcome's scopes, which gain three names.
- The next free ADR number in weforge-method when part 1 lands; 0050 is
  claimed by design-desk's plan.
- That bd's JSON gives a deferred bead's defer date in a field the sweep can
  read. The deferred listing of 2026-12-21 showed `due_at` and no defer field,
  which may only mean that none was set.

## Mid-session asks

None

## Left to the plan

- The exact reading of a hand's state (asleep, suspended, stopped) from
  Gas City's session list, for case A.
- Whether case A shares the `owed` case's loop over sessions or is a case of
  its own after `hands`. The design asks only that its tell is a case's mail
  and that it never nudges.
- Each new case's judging bound within the run's budget.
- The `--json` shape of `lost`.
- The wording of the three mails, the fragment's responses, the hand's rule
  and the commons sentence, within what the design says each must hold.
- The probes for the live check, and their removal.
