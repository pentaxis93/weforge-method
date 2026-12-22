# lost-wakeup-alarm: design

Date: 2026-12-21

Slug: lost-wakeup-alarm

Home: weforge-method

Status: derived alone, on the pinch route, on 2026-12-21, by a hand of the
weforge-method rig on Claude Opus 5.5 (`claude-opus-5-5`), from the Mayor's
charge of 2026-12-21 22:59Z and the change's brief on its epic (the operator's
intent of 2026-11-21). The operator was not in the chair; every answer that
would have been theirs is marked so under Answered from silence. Reviewed on
2026-12-21 by `gpt-6.2-sol` at high effort, in Codex (the run's record shows
that model on every turn), read-only against the live repositories; its ten
findings are answered under The outside review and the spec is revised to
those answers, for the liaison's triage and approval. Approved by the liaison
on 2026-12-22 (its mail of 00:06Z), read whole at 092f8949, with every
finding's answer and every answer from silence standing and five changes,
which are written into this text: restart notices are spent at their time,
the operator's decision on the gates is recorded, `For the operator` states
facts, the one-record condition carries its reason, and the completion
records the sweep's run time. Corrected on 2026-12-22 with its plan, by the
liaison's word of 00:48Z: the deferred beads come in the sweep's one read of
each scope and are split off as it returns, in place of a read of their own,
so that the change adds no call to a store.

Sources read: weforge-method at 5ed9f3c3 (including
`skills/derivation/SKILL.md`, the method followed here); weforge-commons at
7f668a3; pentaxis93-city, the city's repository, at 6a82587; Gas City at tag
v1.5.1 (4f698fe2) and gascity-packs at c6f0a9aa, read for what upstream does
with unread mail, failed nudges, mailbox addresses and stale work; bd's source
at version 1.3.2; the operator's standing decisions and the city's planning
stores, read live between 2026-12-21 23:03Z and 23:20Z. Claims about the
repositories, tools or host that these sources do not establish are marked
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

1. **Mail that a session holding work does not take.** A hand that waits on
   its bead, or that a person works in, is never reported quiet, and a pool
   worker's mail is read by no case. If the mail meant to wake the session does
   not, nothing tells anyone.
2. **Mail no session will ever take.** Gas City leaves mail where it is when its
   recipient's session closes, and nothing in upstream reports unread mail. In
   the city's store on 2026-12-21, 86 unread mails were addressed to
   recipients the session list did not hold, by a rough reading. Some are
   replies carrying a decision that a worker had asked for.
3. **A wait that names nothing.** A bead set `blocked` with nothing blocking it,
   a bead deferred with no date, or a bead in progress that nobody holds. Each
   stays exactly as it is, and nothing returns to it. A rough reading of the
   stores on 2026-12-21 found about a dozen, the oldest since 2026-11-15.

## Decided and proposed

### Decided by the operator before this session

- **The change's intent** (2026-11-21, through the liaison, 16:54Z; the
  brief on the change's epic), for before the factory release. When a message
  between a city's sessions goes unread, or a wait has no end, someone is
  told, instead of the city falling silent. Detection only: no retry,
  acknowledgement or redelivery protocol; that is acknowledged-crossings,
  after the release. Reason, the operator's: it is the silent kind of
  failure; nothing errors and the work stops, and a new operator running a
  small city could not diagnose it. The wake-up failures themselves are left
  until the store is fixed under city-performance, and looked at again then
  (the operator's decision, in the same brief). The factory release has since
  been replaced as the route's milestone by the private city (the operator's
  decision of 2026-12-21).
- **This change stays before the private city** (2026-12-21 23:14Z, in the
  liaison's conversation, recorded by the liaison on the private city's epic).
  Of the gates once set for the release, lost-wakeup-alarm and
  workflow-deep-dive, the two that stop work from getting lost, stay before
  the private city. native-patrol, native-pipeline and declared-wiring move to
  stand before the first client's city. Reason, the operator's: those three
  were made gates because handing the factory to other people with WeForge's
  rebuilds of upstream's features would embarrass it, and the private city's
  first user is the operator. The operator also learns from using their own
  city before those designs settle. Cost accepted: some build work may be
  redone later, on a city already in use. The operator chose the liaison's
  recommended option.
- **acknowledged-crossings follows** (2026-11-21, the same conversation; the
  brief on that change's epic). Every crossing acknowledged and every wait
  bounded comes after the release, in its first round of cleanups. Reason, the
  operator's: it is architecture across the protocol, and with a healthy store
  wake-ups mostly get through, so it can follow the release.
- **What may stop work** (standing decision, 2026-11-28 02:03Z). The city
  has no holds. Only a real dependency stops work, planned as a dependency
  relationship, so every wait names something that can be checked: a merge,
  another bead, a machine reading, the operator's word. Reason, the
  operator's: that week's stalls came from holds that outlived their reasons.
- **workflow-deep-dive** (filed 2026-11-28 by the operator's decision of
  02:03Z; moved before the release and widened by the operator's decisions of
  2026-12-10, on that change's epic). No work falls through the cracks; queue
  management, the city's model configuration and when to spend capacity are
  designed and built as one work line. Reason, the operator's (2026-12-10):
  work falling through the cracks was found more serious than thought, and
  the essential choice, when to burn tokens and when to hold back, would be
  split by designing those apart. That line is separate from this change.
  This spec goes to it as material and closes nothing there (the Mayor's
  charge).
- **How the city treats the operator's time** (standing decision,
  2026-12-09 16:08Z). Nothing the city asks of the operator needs an answer
  sooner than 24 hours, and the city never tracks when they are awake or
  asleep. What is tied to a time is asked at least 24 hours ahead or arranged
  so that a late answer degrades the work rather than stopping it. Reason,
  the operator's: humans and agents work on different time frames, and the
  city is designed so that when they answer does not matter, as long as it is
  within a day.
- **A mechanism upstream Gas City already has** (standing decision,
  2026-11-17, as replaced the same day). Upstream's native way is the default,
  and a deviation needs a good reason, recorded; a rebuild is reverted
  consciously, each revert reviewed first. Reason, the operator's: a native
  mechanism is one WeForge can count on without maintaining it, and users who
  know upstream should meet no new mechanisms for what upstream designs well.
- **Building internal machinery** (standing decision, 2026-12-19, its
  reason replaced the same day). Held as a principle, weighed by its reason
  and not applied as an absolute rule: less is better, and new machinery is
  built only where what exists cannot carry the work, and the design says why.
  Reason, the operator's: internal machinery must be kept working by the
  city's own sessions for its whole life, so a design is weighed by what it
  serves, how it connects, what it costs and how long it lives.
- **A rule in the city's records that binds how work is done** (standing
  decision, 2026-12-14). Such a rule binds only by a load-bearing reason, and
  reaches no further than that reason.
- **How a design is made** (standing decision, 2026-12-21 21:46Z, until
  2026-12-25 14:00Z). Designs are derived without the operator in the loop.
  An answer that would be theirs is labelled as answered from silence, review
  is by a model of another family, and the liaison approves the finished spec.
  The Mayor's charge applies it to this design.
- **Who reviews a piece of work** (standing decision, 2026-12-11; weforge-
  commons ADR 0040). A model of another family than the author's, at its
  kind's tier, counted by the model the run's record shows. Reason, the
  operator's: the rule's purpose is a mind of another family checking what one
  family made, and naming one provider was an accident of history.

### Set by the liaison, the approver, before this session

- **One wait record** (the liaison's condition on keeping this design, carried
  by the Mayor's mail of 2026-12-21 23:40Z; the liaison's, not the
  operator's). A wait is recorded in one place, the method's
  (`weforge.wait.*`, which `src/wait.rs` owns), and the design adds no other
  wait record beside it. Reason, the liaison's (its approval of 2026-12-22):
  two records of one wait come to disagree, and each needs its own reader.
  This design adds no record: it reads the records the stores already keep.

### The repository's ground

- **The city's watch is Gas City's** (weforge-method ADR 0049, status
  Proposed, amending ADR 0024; amended by ADR 0041). The controller and
  programs notice, the Mayor judges, and a person hears only what the Mayor
  cannot act on. A condition is mailed under one key that holds no time.
- **A dated check carries its date as the bead's due date** (ADR 0037), and
  the sweep's `dated` case calls it for open and blocked beads.

### Decided by the operator in this session

None: the operator was not in the chair.

### Proposed by this design

1. **Tell the Mayor; act on nothing.** Each of the three gaps becomes a case of
   the wake's sweep that tells the Mayor, in the form ADR 0049 set. No case
   nudges, wakes, restarts, forwards, archives or changes a bead. The sweep
   writes only what it writes today: its mail to the Mayor, the nudge that
   follows that mail, and its own state.
2. **A session that holds work and leaves its mail is told after fifteen
   minutes.** This is the limit at which the liaison is told of today, applied
   to hands and to every other session assigned open work. A hand a person
   works in is left out.
3. **Mail no session will take is told as one standing condition.** This
   covers unread mail at an address no session can receive at, by Gas City's
   own mailbox addresses, except mail to the person (`human`).
4. **A wait that names nothing is told as one standing condition.** It is
   read from the stores by the standing decision's rule that every wait names
   something checkable, and a wait counts as named only where a reader that
   exists today watches it.
5. **One read-only command, `gc weforge-method lost`,** lists what the second
   and third cases found, so that the Mayor can act on each item. The sweep's
   mail, which is public, holds only counts.
6. **The hand's prompt and the Mayor's fragment say how a wait is recorded,** in
   the forms the sweep reads.
7. **A restart notice is spent at the time it names.** The act that restarts
   archives the notice's unread copies first, by Gas City's own archive filter,
   so that a notice never becomes a letter.

## Design

### 1. What is watched today, and what this adds

| A crossing or wait | What tells of it now (weforge-method at 5ed9f3c3) | This design |
| --- | --- | --- |
| Mail to the Mayor, unread while it is idle | `owed`: nudge at 2 min, restart at 15 min (`src/wake.rs` `owed_turn`, `restart_mayor`); the watchdog fails the outside check at 60 min (`src/watchdog.rs` `MAIL_LIMIT_SECS`) | unchanged |
| Mail to the liaison, unread while it is idle | `owed`: nudge at 2 min, the Mayor told at 15 min (`liaison-stuck`) | unchanged |
| Mail to a hand, unread | nothing; a hand is quiet only if it works alone, is idle past the quiet limit and its bead waits on nothing the store records (`hands`) | **case A** |
| Mail to another session assigned open work (a pool worker), unread | nothing | **case A** |
| Unread mail at an address no session can receive at | nothing, here or upstream | **case B** |
| Unread mail to a live session that holds no work (upstream's dispatchers, fixtures, a session a person works in that is not a hand) | nothing | not told (Answered from silence, 3) |
| Unread mail to `human` | nothing | not told (Answered from silence, 4; the operator's) |
| A wait on a date | `dated` (ADR 0037), for open and blocked beads | unchanged |
| A wait on another bead | the store's blocking edge; that bead's own state | unchanged |
| A wait on an owner's merge or word | the owner-merge patrol and the watchdog's reminders | unchanged |
| A wait on a prompt, a stalled step, a parked build | `prompts`, `pool`, `parks` | unchanged |
| A hand gone or not started | `hands` | unchanged |
| A wait that names nothing | nothing | **case C** |

Why the sweep, and why no new program: the sweep already reads, each five
minutes, every open bead of every scope, the session list and the Mayor's and
liaison's open mail. It already mails a condition under one key with its
repeat, and nudges the Mayor after its run's mail. Each case below is a
judgment over those reads, plus a read of the open mail and of the deferred
beads. A new order, program or session would repeat the reads, the keys and
the run's budget (the standing decision on internal machinery). Upstream has
nothing to use in its place:

- Gas City v1.5.1 sweeps only read mail. Its mail sweep closes message beads
  labelled `read` past their retention, and never touches unread mail.
- A nudge that fails is retried and then dropped as a dead letter, with no
  event.
- Mail is left in place when its recipient's session closes.
- bd's `stale` lists beads by age alone. Nothing upstream reads a `blocked`
  status with no blocker or a `defer` with no date.

The departure is recorded with what would retire it (section 8).

Why the unread mail and not the failed nudge: the mail is what is lost. Gas
City withdraws a nudge whose mail has been read, so a failed nudge for read
mail loses nothing. A mail sent without `--notify` has no nudge to fail at
all. Reading the mail's state catches both, and needs no event that upstream
does not raise (library record, 3).

### 2. Case A: a session that holds work and leaves its mail

- **Who.** Every session, not closed, that is not the Mayor or the liaison
  and that either runs under a hand's alias (`charge::is_hand_alias`) or is the
  assignee of an open, in-progress or blocked bead in any scope, by the
  session's ID, name or alias (`assigned_to`). A hand whose charge's record
  reads `Works: with a person` is left out: its mail waits for the person's
  next prompt, at the person's own pace (the standing decision of
  2026-12-09). A hand with no readable record is not left out.
- **When.** The session is not in a turn, and holds unread mail at least 15
  minutes old. Not in a turn means:
  - it is asleep or suspended; or
  - it is live and its last activity (Gas City's, which covers a command it
    runs) is more than two minutes old (`GRACE`).

  The mail is counted by its own age, whatever the session's activity since.
  A session's last activity does not show that it saw its mail, since a
  hook's injection of mail is capped. That rules out the reading the Mayor's
  `owed` uses, which counts only mail later than the last activity. Every
  sender counts, the session itself included. design-desk's review run mails
  its hand from the hand's own alias, and a hand's `HANDOFF` left unread by its
  next start is itself a lost crossing. Fifteen minutes is the limit at which
  the sweep restarts the Mayor and tells of the liaison (`RESTART_AFTER`).
- **Precedence.** A session the `hands` or `sessions` case told of at this run
  (gone, not started, quarantined and the like) is not told again here.
  A pending prompt does not stop the tell. The prompt and the unread mail are
  two conditions, and the prompt's mail goes to its owner as today.
- **What.** One mail to the Mayor for each such session. It gives the session's
  alias (or "a pool worker in <rig>" where it has none), the change's slug
  where known, the rig, the age of its oldest unread mail, and where to look:
  `gc mail inbox <alias>` and `gc session peek <alias>`. It holds no store ID.
  The key is the session's address with the oldest unread mail's ID, so that
  mail left unread after the first is answered is told again. It repeats every
  six hours while it stands, as `liaison-stuck` does.
- **What the program does not do.** It does not nudge, wake or restart the
  session. That would be a retry of the crossing, which this change leaves to
  acknowledged-crossings. The sweep's existing nudge of the Mayor after its own
  mail is the alarm reaching its recipient, as ADR 0024 set, not a retry of
  the lost mail.

This sits beside design-desk without replacing it. That change, planned and
not built at 5ed9f3c3, found by probes that `--notify` wakes a live idle or
suspended hand. It therefore decided not to extend the owed-turn rule's nudge
to hands (`docs/superpowers/plans/2026-12-19-design-desk.md`, decision 2).
Case A adds no nudge. It tells the Mayor when the mail was not taken. That
covers mail no `--notify` carried, a wake that did not happen, and the review
run's exit mail.

### 3. Case B: mail no session will take

A letter is a mail bead that is open and not labelled `read`, whose recipient
(its assignee) is not `human` and is none of the addresses any session that
is not closed can receive at. Those addresses are Gas City's own, as
`internal/session/mailbox_address.go` gives them for a session's bead:

- its alias, or else its ID;
- its ID;
- every alias in its retained alias history;
- its runtime session name.

This is the wider set of addresses, the one Gas City's API reads by
(`MailboxAddressesIncludingRuntimeName`), so that no mail a session can reach
is counted as lost. The plan settles how the sweep reads these addresses: from
the session beads' metadata, or from a command that gives them [unverified].
A letter counts once it is older than the sweep's quiet limit
(`WEFORGE_WAKE_QUIET`), so that a session restarting under its alias is not
read as gone.

Since a session's alias history is among its addresses, mail to an alias
reaches the alias's next session. A letter is therefore mostly one of three
kinds:

- mail addressed to a session's ID, such as a reply to a worker that has since
  drained;
- mail to a hand that was closed before it read the mail;
- mail to a session that was removed.

On 2026-12-21 most of the unread mail to recipients the session list did not
hold were the Mayor's notices of a restart, sent to sessions that the restart
then closed. Some were the Mayor's replies to a question a worker had asked.

- **What.** One mail to the Mayor for the whole condition, under one fixed
  key. It gives how many letters, to how many recipients, the age of the
  oldest, and `gc weforge-method lost` to list them. It holds no recipient,
  since a recipient may be a session's ID, which is a store ID.
- **Repeat.** Every six hours while any letter stands. That is the repeat of
  `checks` and of the room the Mayor cannot fill. A letter clears only by the
  Mayor's act, so an hourly return would spend the Mayor's turns on a list
  that has not changed (library record, 2). While the mail is open, a letter
  that arrives in the meantime is not mailed apart. It is in the listing the
  Mayor reads when it handles the mail, and in the next tell's count
  (Answered from silence, 18).
- **What clears it.** The Mayor reads each letter, sends on what still
  matters to whoever now holds the work, and archives the rest
  (`gc mail archive`). That act is the Mayor's, by its existing authority over
  the city's mail, and is not a protocol of the program's.

### 4. Case C: a wait that names nothing

The standing decision of 2026-11-28 says every wait names something that can
be checked. Case C reads the open beads of every scope, and tells the Mayor of
each one that waits on nothing it can check. A wait counts as named only where
a reader that exists today watches it, since a record no reader reads is a
wait that names nothing in effect. The proofs, each read by its parsed value
and not by the presence of a key:

- **A blocking edge.** A `blocks` edge from the bead to a bead that is open,
  in progress, blocked or deferred in the same read (`waits_on_store`'s edge
  reading, without its status clause).
- **A due date, on a bead the `dated` case reads.** That is an open or blocked
  bead with a due date (ADR 0037). A due date on a deferred bead is not a
  proof, since `dated` does not read deferred beads.
- **A defer date, on a deferred bead.** bd returns the bead to open at that
  date.
- **The wait record**, as `wait::Record::parse` reads it, with a proposal
  (and design-desk's `weforge.wait.on`, once that lands, by the same parser). A
  record whose values do not parse is not a proof.
- **An escalation.** A bead labelled `escalation` in the city's scope whose
  proposal the channel's store reads (`src/channel/store.rs`), which the
  watchdog reminds of or resolves. `weforge.escalation.waits` alone is not a
  proof, since it is a boolean written either way.
- **A workflow bead.** `gc.kind` is `workflow`, or the bead has a
  `gc.root_bead_id`. These are read by `pool` and `parks`.

A bead with none of these proofs waits on nothing when it falls in one of three
classes:

1. **`blocked`.**
2. **`deferred`.** bd's `defer` without `--until` is an icebox from which
   nothing returns a bead. A deferred bead with only a due date is not watched
   either.
3. **`in_progress` with no assignee.** Three kinds of bead are left out, since
   something the city already reads holds each:
   - a phase bead (labelled `phase:<name>`), whose state is its parts';
   - an epic;
   - a bead a running build holds [unverified: the plan reads which beads a
     running build leaves in progress with no assignee, and leaves them out].

   An in-progress bead assigned to a session that has gone belongs to
   upstream's orphan sweep, or to the hands case for a hand.

Mail, session and other beads of no work type are not read [unverified: the
plan lists the issue types the stores hold and leaves out each that is not
work]. A bead counts once its last update is older than the sweep's quiet
limit, so that a session setting a bead blocked has time to name its wait.

- **Reads.** The sweep's read of each scope's open beads, which every other
  case shares (`open_beads`, statuses `open,in_progress,blocked`), asks for
  `deferred` too and splits those beads off as it returns. Only case C is
  given them, so no existing case sees a deferred bead it did not see before,
  and no call to a store is added.
- **What.** One mail to the Mayor for the condition, under one fixed key. It
  gives how many such beads, in which scopes (the city, or a rig by name), the
  oldest one's age, and `gc weforge-method lost` to list them. It holds no
  store ID or title.
- **Repeat.** Every six hours while any stands, for the reason given in case
  B, and with the same handling of a bead that arrives while the mail is open.
- **What clears it.** Naming the wait or ending it. The Mayor can add a
  blocking edge (`bd dep add`), set a due date, write the wait record, assign
  the bead, return it to `open`, or close it. The choice is the Mayor's.

Ready work is not this case. A bead that is open and unblocked waits for
someone to take it up. Whether ready work is taken up is the queue's question,
and that belongs to workflow-deep-dive's line. The room case already tells the
Mayor of room left unused while ready work waits.

### 5. The listing: `gc weforge-method lost`

```sh
gc weforge-method lost [--json] [--city <path>]
```

It is read-only, as `gc weforge-method prompt list` is: it takes no lock,
reads and writes no state of the wake, and mails no one. It prints, for the
Mayor's eyes on the host, every letter and every wait that names nothing, by
the same judgment the sweep's cases make. One function serves both, so that
the two cannot disagree. Each item is judged on its own (library record, 5).

```text
letter  <mail ID>  to <recipient>  from <sender>  <age>
wait    <scope>  <bead ID>  <status>  <age>  <slug or ->  <class>
```

`<class>` is `blocked`, `deferred` or `unheld`. With `--json` it gives the same
facts as objects. Where a letter's recipient is a closed session whose alias
now runs as another session, the letter's line also gives that alias, so that
the Mayor can send the letter on.

Its home follows `prompt`:

- `commands/lost/run.sh` runs `weforge-wake lost`;
- `commands/lost/help.md` is its help;
- `src/bin/wake.rs` parses the subcommand, as it parses `prompt`.

Upstream has no command that lists either thing, which is the reason for the
command. The reason is recorded in the ledger.

### 6. The sweep's run

- **Cases.** `holder-owed` (case A) follows `hands`. `letters` and
  `open-waits` follow `item-due`. Each has a judging budget of its own, as
  every case does. None joins `CORE`, so a run that skips one is partial and
  not incomplete, and the watchdog's reading of `last_complete` is unchanged.
- **Mail reads.** One read per run lists the open mail of every recipient in
  the city's store: `bd list --type message --status open -n 0`. The `-n 0` is
  required, since bd lists 50 by default. The Mayor's and the liaison's open
  mail, their dedup keys and their unread mail are projected from it exactly as
  `open_rows`, `keys_of` and `unread_of` give them today, from one read per
  recipient. A failed read skips the cases that need it, as a failed shared
  read does today.

  This assumes the city's mail is in the city's store, which is where the
  sweep reads the Mayor's mail today. Gas City can relocate a bead class to
  another store [unverified: the plan checks the city's configuration, and
  reads the mail where `gc mail` reads it if it differs].
- **Keys.** `holder-owed` keys by its identity (the session's address and its
  oldest unread mail). `letters` and `open-waits` key by their fixed names. All
  take ADR 0049's form, with no time in any key.
- **The mail's form.** The body is that of ADR 0024: the case, the rig and
  the slug where known, and where to look. It holds no store ID, title, pane
  text or reason, since the mail is public and a rig may be private. It says
  what to read first, as an alert that says where to look should (library
  record, 2, 6).

### 7. What the Mayor and a hand do

**The Mayor's fragment** (`template-fragments/weforge-method-mayor.template.md`,
"Hands and work that stops") gains three responses, each a diagnosis and a
disposition under the Mayor's existing authority:

- *A session leaves its mail.* Read its inbox and its pane, and respond as to
  a quiet hand (ADR 0024: read it and nudge it once). A session that has gone
  is a gone hand.
- *Letters.* List them, send on what still matters to whoever holds that
  work now, and archive the rest.
- *Waits that name nothing.* List them, then name each wait in a form the
  sweep reads or end it.

The fragment adds no retry of its own. How a crossing is retried is
acknowledged-crossings' to design. As with every watcher's mail, a tell is
marked read once it is handled, since its repeat is what keeps a standing
condition in front of the Mayor. The fragment's rule for a dated check gains
one clause: a deferred bead is watched only by its defer date.

**A restart notice is spent at its time.** Most letters today are the
Mayor's restart notices to sessions that the restart then closed. Without
a change each restart would leave a new batch, told every six hours until
cleared by hand. The notice goes out as one broadcast (`gc mail send --all
--notify --from mayor -s "restart at <UTC>: <what restarts>"`), from the
Mayor's fragment ("restart" under the liaison's section) and from
`docs/delivery.md`'s host restart. Gas City gives a mail no expiry and a
broadcast no mark of its own. It does give an archive by filter across every
recipient, for advisory backlogs:

```sh
gc --city <city> mail archive --all-recipients --from mayor   --subject-prefix "restart at <UTC>:" --limit 1000
```

That command archives only unread copies. A dry run on 2026-12-21 matched
117 unread notices of past restarts. A notice is of no use to a session that
has not read it by the time it names. So the act that restarts runs this
command for its own notice, by its exact time, just before it restarts:

- the Mayor, before the deploy or the sling that moves the pin;
- `docs/delivery.md`'s detached command, on the host before `bin/deploy`.

The copies are archived within five minutes of being sent, inside the sweep's
quiet limit, so none becomes a letter. A notice whose act is cancelled is
archived the same way at its cancellation. The sweep gains no rule for
notices: a notice that escapes this, as when a step is skipped, is a letter
like any other, and the same command clears it (Answered from silence, 22).

**The hand's prompt** (`agents/hand/prompt.template.md`) gains one rule. A hand
that sets its bead aside records what it waits on in a form the sweep reads:

- a blocking edge to the bead it waits on;
- a due date for a time;
- the wait record for an owner or the liaison, once design-desk adds it.

It never uses a bare `blocked` status. A bare status is what case C tells of.
design-desk changes the same prompt, and whichever lands second takes the
other's text as it stands.

These two texts and the ADR are where the rule's forms are kept. They are the
city's sessions' texts, and the sweep that reads the forms is the city's.
weforge-commons' loop text is not changed. If factory-definition's `loop`
skill later carries the loop, it can cite the ADR (Answered from silence, 14).

### 8. Records and readers

- **The ADR** (section "The records").
- **The ledger.** `docs/upstream/departures.md`, "What the city adds where
  upstream has nothing", gains two rows, each with what retires it:
  - the sweep's tells of mail a session holding work leaves, of letters, and of
    waits that name nothing, retired by upstream reporting mail left unread past
    a bound and a status that blocks with nothing named;
  - the command `lost`, retired by an upstream command that lists both.
- **Readers in weforge-method at 5ed9f3c3.** The review's search gives this
  floor, not a ceiling, for the plan:
  - *The open beads and the shared reads.* The design leaves what
    `Beads::all` and `Stores` hold as it is, which keeps these readers' inputs
    whole:
    `prompts` and its charge reading, `pool`, `hands` with its blocker set and
    the boot report, `parks`, `dated`, `room` with its holds and pipeline, the
    `prompt list` command (`src/wake/prompt.rs`), and the capacity pipeline and
    card and the own pack's hooks, which read `Stores` by their own reads
    (`src/capacity/pipeline.rs`, `src/capacity/card.rs`,
    `src/own_pack/hooks.rs`).
  - *The mail reads.* `owed`, the prompts' routing, every case's dedup against
    open mail (`keys_of`) and the doctor's own read of the Mayor's mail. The
    projection from one read must give each exactly what it reads now.
  - *The case names.* These feed the wake's persisted `skips`,
    `case-unwatched`, the queued nudges, the outcome's declared scopes
    (`src/outcome.rs`), and Gas City's reading of an order's outcome (its
    decoder, `gc order run`'s output and the `order.skipped` event). The
    watchdog reads only `last_complete`.
  - *The command.* `src/bin/wake.rs`, `commands/`, and the order inventory
    test (`tests/order.rs`).
  - *The texts.* The sweep's case table and its tests (`src/wake.rs`
    `CASES`, `tests/wake.rs`), the order's comment (`orders/wake-sweep.toml`),
    the wake's reference (`docs/reference.md`), the README's account of what
    the wake tells, the roadmap's capabilities (`docs/roadmap.md`), the
    Mayor's fragment (its rules for a wait and for a restart's broadcast),
    the hand's prompt, `docs/delivery.md`'s host restart, and
    `docs/upstream/departures.md`.
  - *In flight.* design-desk's plan, which changes the wait record, the
    command `wait` and the same prompt and fragment, and factory-definition's
    plan, which moves the loop's text. Each is built beside, as section 7 and
    The parts say.
  - *Outside this repository.* The city's pinned configuration and the host's
    operations notes describe the sweep, and the plan reads them for what the
    new cases change.

### 9. The private city

The operator decided on 2026-12-21 at 23:14Z that this change stays before
the private city, the route's next milestone (Decided by the operator). The
design depends on nothing of one host, the operator's own pack or a
particular forge. The three cases read only Gas City's sessions and mail and
the planning stores, and they tell the city's Mayor, which every WeForge city
runs. The private city takes part 1 with the pack.

The last rung differs by city. On the operator's city, mail the Mayor leaves
unread reaches the operator through the watchdog's outside check. A city that
configures no such check (the watchdog's `WEFORGE_WATCHDOG_CITY_PING`) ends
at the Mayor's restart. That is true today and this design does not change it.
Whether a client's city must have an outside check is the hosting work's to
decide, not this change's.

## Tests

In `tests/wake.rs`, with its double of `gc` and `bd`:

- **Case A.** A hand, idle past two minutes, holding unread mail 15 minutes old
  is told once, with its alias and no store ID. These are told too:
  - an asleep or suspended hand;
  - a pool worker assigned an open bead;
  - mail older than the session's last activity;
  - mail from the hand's own alias, as design-desk's review run sends it;
  - a hand whose record cannot be read;
  - a hand waiting on a prompt.

  These are not told:
  - mail 14 minutes old;
  - a session active within two minutes;
  - a hand whose record reads `Works: with a person`;
  - a session holding no work that is not a hand;
  - the Mayor or the liaison;
  - a session the `hands` case told of at this run.

  The program sends no nudge, reset or wake to the session. Mail left unread
  after the first is answered is told under a new key.
- **Case B.** These are letters, told in one mail with their count and oldest
  age:
  - a mail older than the quiet limit to a closed session's ID;
  - a mail to an alias no session holds.

  These are not letters:
  - mail to `human`;
  - mail to a session's ID, alias, retained alias or runtime name, while that
    session is live, asleep or suspended;
  - read mail;
  - mail younger than the limit.

  More than 50 open mails are all read. A failed mail read skips the case with
  its reason. The fixed key repeats no oftener than six hours.
- **Case C.** One bead of each class is told: `blocked` with no proof,
  `deferred` with no defer date, and `in_progress` with no assignee. These are
  told too:
  - a deferred bead with only a due date;
  - a blocked bead whose blocker is closed;
  - a blocked bead whose wait record does not parse;
  - a bead whose only escalation key is `weforge.escalation.waits` = `false`.

  Each proof and exclusion of section 4 is not told. A representative bead of
  each type that is not work is not read. No existing case's input gains a
  deferred bead.
- **The listing.** `lost` prints what the cases find, from the same judgment,
  in both forms, and writes no state of the wake.
- **The run.** The open mail is read once, with `-n 0`. The Mayor's owed turn,
  `liaison-stuck` and every case's dedup behave as before on the projected
  mail.

No test may freeze the mail's or the help's wording beyond its key, its case
name and the absence of store IDs. The wording is prose and will be revised.

## The records

- **A new ADR in weforge-method**, numbered the next free number when it lands
  (0050 is claimed by design-desk's plan [unverified: the plan takes the number
  free at its time]). Its title: *Mail no session takes, and a wait that names
  nothing, are told to the Mayor by the wake's sweep*. It records:
  - the three cases;
  - detection only, and why no case acts;
  - the rule for a wait that names nothing, its proofs, and its source, the
    standing decision of 2026-11-28;
  - why the sweep is the home, and why the unread mail is read and not the
    failed nudge;
  - the command.

  It amends ADR 0024, whose sweep gains cases, and cites ADR 0049 for the form
  and ADR 0037 for dated checks.
- **The ledger** (section 8).

## The parts, in order

1. **Part 1, weforge-method.** The work:
   - the three cases;
   - the open mail read once, and the deferred beads split off the shared read;
   - the command `lost` with its help;
   - the Mayor's fragment and the hand's prompt, with the restart notice's
     archive in the fragment and in `docs/delivery.md`;
   - the reference, README, roadmap and order comment;
   - the ledger and the ADR;
   - their tests.

   Its terms:
   - Waits on nothing. It meets design-desk's part 1 in `src/wake.rs`, the
     hand's prompt and the Mayor's fragment. Whichever lands second rebases on
     the other. Case C reads `weforge.wait.on` as a named wait once that key
     exists.
   - Closes on `cargo test`, `nix flake check` (under the host's heavy-run
     lock) and a review of the patch by a model of another family.
   - Changing `src/` needs a deploy, and changing `agents/` opens a route audit.
2. **Part 2, the deploy on the operator's city.** The Mayor charges it and
   owns it. A hand it charges carries it, and that hand makes and removes the
   probes.
   - Waits on part 1's merge.
   - Deploys the pack by `docs/delivery.md`, whose steps name the repositories
     a deploy touches (the pin's inputs among them).
   - Reads the first run's three tells.
   - Records the sweep's run time over the day before the deploy.
   - The Mayor clears the backlog with `gc weforge-method lost`. It sends on
     each letter that still matters and archives the rest, and names or ends
     each wait. The old restart notices go by the archive filter of section 7,
     with the prefix `restart at ` alone.
   - Runs the live check (Completion).

## Completion

The change is done when:

- part 1 is merged with its checks and review, and the pack runs on the
  operator's city at its commit (`gc weforge-method pin --check` reads level);
- on that city, these live checks pass. Each runs against a probe made for the
  check and removed after it, on sweep runs that complete their cases (a run
  that skips a case is read by its skip and run again):
  - a probe hand, suspended, given a mail without `--notify`, is told to the
    Mayor within 15 minutes and two completed runs;
  - a probe session is mailed at its exact ID, the stored assignee is checked,
    and the probe is closed. The mail is then listed by `lost` and counted in a
    letters mail. The count is read from the tell after the open one is closed,
    or from `lost` where a letters mail is already open;
  - a probe bead set `blocked` with no proof is listed by `lost` and counted in
    an open-waits mail, read the same way;
  - none of the three mails holds a store ID;
  - after a restart announced by the broadcast, no copy of its notice is
    listed by `lost`;
- the sweep's run time on the operator's city is recorded over a day before
  the deploy and a day after it. It has not grown by enough to make partial
  runs that were whole: the share of runs that complete their cases is no
  lower after than before. The controller is over its line today, so the new
  reads must not cost the run its cases;
- the backlog found at the deploy is cleared: `gc weforge-method lost` lists
  nothing that was there at the deploy, or only items the Mayor has recorded
  a reason to leave standing (Answered from silence, 19);
- the epic's brief is rewritten to the approved spec, and this change's phase
  beads are closed by whoever the loop names.

## The outside review

Reviewed on 2026-12-21 by `gpt-6.2-sol`, high effort, in Codex 0.177.1. The
run's record shows that model and effort on every turn. It read weforge-method
at 5ed9f3c3 with this spec's first draft, weforge-commons at 7f668a3, the city
at 6a82587, Gas City at v1.5.1 and gascity-packs. Its sandbox could not open
the city's stores, so it did not verify the standing decisions, the epics or
the store's counts. The designer read those (Sources). Verdict: approvable
after revision. Each finding, and how the spec now answers it (the designer's
resolution, for the liaison's triage):

1. **Blocking: Gas City's mailbox semantics.** Taken. Case B now uses Gas
   City's own addresses, the wider API set with alias history and runtime
   name (section 3). The open mail read names `-n 0` (section 6). The mail's
   store is a claim for the plan.
2. **Blocking: last activity does not show a hand saw its mail.** Taken. Case
   A counts unread mail by its own age while the session is not in a turn,
   and gives its precedence over `hands`, `sessions` and `prompts` (section 2).
   The negative test that would have frozen the blind spot is now a positive
   one.
3. **Blocking: a date or key must have a working reader.** Taken. Section 4
   now names each proof by a reader that exists and by parsed values: a due
   date only where `dated` reads it, a defer date on a deferred bead, the
   parsed wait record and the channel's escalation. The tests take the
   reviewer's cases.
4. **Blocking: isolate the deferred rows; record the readers.** Taken. Only
   case C is given the deferred beads, and what the shared read gives every
   other case is unchanged. The reviewer's readers are in section 8.
5. **Should-fix: the decision record.** Taken where the sources bear it out:
   - the release timing is restored;
   - workflow-deep-dive's dates and reason are given from its epic;
   - ADR 0049 moves to the repository's ground, with its status;
   - commons ADR 0040 and its reason are cited;
   - the qualifications of the standing decisions are kept;
   - the design rule is attributed to the Mayor's charge.

   The healthy-store reason is the operator's as acknowledged-crossings' brief
   records it. The reviewer could not read that brief, and the designer did.
6. **Blocking: design-desk's completion signal and the detection boundary.**
   Taken. Case A counts the session's own mail, so the review run's exit mail
   from the hand's alias is covered. The Mayor's response is its existing one
   to a quiet hand. The fragment adds no retry. Section 2 tells the sweep's
   nudge of the alarm's recipient apart from a retry of the crossing.
7. **Should-fix: the commons sentence's scope.** Taken another way. The
   commons part is dropped. The forms are kept in the method's texts (the
   hand's prompt, the Mayor's fragment and the ADR), and `src/wait.rs` stays
   the wait record's owner.
8. **Blocking: narrowed coverage.** Taken another way. A rule bounded by
   detection is derived, which the reviewer offered as one option: case A
   covers every session assigned open work, so a pool worker's unread decision
   reply is told while it runs and as a letter once it closes. Sessions that
   hold no work stay untold, recorded in Answered from silence, 3. Three more
   answers are added there:
   - the tell no longer gives way to a pending prompt;
   - the fixed key holds newly found items until the open mail closes (18);
   - clearing the backlog is part of completion (19).
9. **Should-fix: reproducible acceptance and ownership.** Taken:
   - the probe for a letter uses an exact ID and a closed session;
   - a count is read without being masked by an open mail;
   - runs that skip a case are read apart;
   - the deploy's owner is named;
   - the writes detection makes are stated (Proposed, 1);
   - the repositories a deploy touches are left to `docs/delivery.md`, which
     names them.
10. **Blocking: private material.** Taken in part:
    - the host path in Sources is removed;
    - the host's lock is named by role;
    - the operator's city is named by role where its host was named.

    Declined where the method requires the text:
    - The Library section names its record by its place, as the library
      skill's form requires of every spec. The section names no book, and the
      reviewer found none.
    - The private city's question was the operator's open question, which the
      Mayor's charge asked the spec to state; the operator has since decided
      it (Decided by the operator). Its epic is in the city's public store.
    - The store's counts describe the city's own public store, as other specs
      in this repository do.

## Answered from silence

Each answer below was made by the designer (this hand), with no decision of the
operator's determining it. Those marked **the operator's** are ones the
operator would have answered.

1. **The Mayor is told, never the sender.** The sender of a letter has often
   gone, and ADR 0049 puts judgment with the Mayor. Telling the sender would
   need a second route that the Mayor's covers.
2. **Mail a session holding work leaves is told at 15 minutes and repeated
   every six hours.** These are the liaison's limit and repeat,
   `liaison-stuck`, so that the Mayor reads both the same way. "Not in a turn"
   reuses the owed turn's two-minute grace.
3. **Live sessions that hold no work and are neither standing nor hands are
   not told of.** These are upstream's dispatchers, fixtures and sessions a
   person works in that are not hands. Each takes mail by its own role, or not
   at all. On 2026-12-21 four such sessions held 64 unread mails, among them
   the Mayor's restart notices to upstream's dispatchers. A tell would recur
   with nothing for the Mayor to do. The residual failure is a crossing to such
   a session that matters and is never read while the session runs. It is told
   once the session closes, as a letter.
4. **Mail to `human` is not told (the operator's).** It is the person's
   mailbox, read at the person's pace, and the city never tracks that pace
   (the standing decision of 2026-12-09). In this city the operator talks
   through the liaison (ADR 0029). The operator may want a client's city, where
   a person might read `gc mail`, to watch it. Recommendation: leave it out,
   and let the hosting work decide how a client is reached. The liaison's
   approval keeps it as the city's own answer, and nothing about it waits on
   the operator.
5. **A hand a person works in is left out of case A,** for the reason in
   answer 4: its mail waits for the person.
6. **Letters and waits are each told as one condition under a fixed key,
   every six hours.** One mail per condition keeps the Mayor's turns level
   whatever the count (library record, 2, 5). Six hours is the repeat the
   sweep already gives conditions that clear only by the Mayor's act.
7. **A letter or a wait counts once it is older than the sweep's quiet
   limit.** This gives room for a restart, or for a hand to name its wait. The
   limit is the city's existing setting, so nothing new is configured.
8. **The proofs of a named wait, the three classes and their exclusions**
   (section 4). They are read from the standing decision of 2026-11-28, from
   the records the city keeps today, and from the readers that watch each.
   Ready work is left to workflow-deep-dive.
9. **The command's name, `lost`,** after the change. The word "stranded" is
   taken: it is upstream's word for a worker whose runtime has died
   (`session.stranded`), which the sweep already reads.
10. **A command at all.** The tells hold no IDs, so the Mayor needs a list on
    the host. `prompt` is the precedent.
11. **No line on the capacity card.** The tells and the listing reach the
    Mayor, and the card can add a count later if the Mayor misses one.
12. **The open mail read once per run, and the deferred beads split off the
    shared read.** One read keeps the store calls level as the cases grow. The
    split keeps every existing case's input as it is.
13. **The unread mail read, not the failed nudge** (section 1).
14. **No commons sentence.** The forms of a wait are kept in the method's
    texts and its ADR, since the sweep that reads them is the city's. A
    convention binding every project's sessions would reach further than its
    reason (the standing decision of 2026-12-14).
15. **The mail's content: counts, scopes, oldest age, where to look,** and no
    recipient, ID or title, under ADR 0024's rule for public mail.
16. **The completion's probes and their bound.** The bound is 15 minutes and
    two completed runs.
17. **The design does not merge lost-wakeup-alarm, acknowledged-crossings and
    workflow-deep-dive into one design with a general wait record.** It reads
    the records that exist and adds none, which also meets the liaison's
    condition. Merging the three intents is the operator's, since they set them
    apart and in an order. This design leaves them apart, as they set them.
18. **A newly found letter or wait waits for the next tell while the fixed
    mail is open.** It appears in the listing the Mayor reads when it handles
    the open mail. Re-arming the key for each new item would end the one mail
    per condition.
19. **Clearing the deploy's backlog is part of completion.** A first run would
    otherwise tell of the backlog for as long as it stood, and the live check
    could not be read against it.
20. **Case A counts every sender, the session itself included, and does not
    give way to a pending prompt.** A hand's own `HANDOFF` and design-desk's
    exit mail come from its own alias. A prompt and unread mail are two
    conditions with two owners.
21. **Case A covers any session assigned open work, not hands alone.** This
    bounds detection to sessions holding work, the crossings the loop rests on
    (finding 8).
22. **How a restart notice is spent** (the liaison's change 1, whose outcome
    is the liaison's). The way is the designer's: the act that restarts
    archives the notice's unread copies at its time, by upstream's archive
    filter on the notice's exact subject prefix. Archiving at the time named,
    not after the restart, keeps every copy inside the quiet limit. The
    subject's prefix is the key because the fragment and `docs/delivery.md`
    fix its form, and upstream offers no other mark on a broadcast. The sweep
    gains no rule, since the send's side already holds the means.

## Non-goals

- Retrying, acknowledging or redelivering anything, and bounding every wait
  with a required end. These are acknowledged-crossings.
- Whether ready work is taken up, the queue's order, and when capacity is
  spent. These are workflow-deep-dive.
- The wake-up failures themselves, which the operator left to
  city-performance's store fix.
- A general wait record that every wait must declare, or any record beside the
  method's.
- Reading Gas City's dead-lettered nudges (`gc nudge`).
- Changing what the Mayor's and the liaison's owed turns do.
- Watching mail to a person.
- A line on the capacity card.
- A change to weforge-commons.

## Constraints

- No case acts: no nudge, wake, restart, forward, archive or bead write. That
  is the operator's "detection only". The sweep writes only its mail to the
  Mayor, the nudge that follows it, and its own state, as it does today.
- The run stays within its budget. Every new case has its own judging bound,
  and the run's mail is sent as ADR 0024 sets: each case's first before any
  case's second, the rest left to the next run.
- `CORE` is unchanged, so the watchdog's reading of a completed sweep run
  (`last_complete`) means what it meant.
- The Mayor's and the liaison's owed turns, `liaison-stuck`, the watchdog and
  every other case behave as before, on inputs that are the same as before.
- No mail holds a store ID, a title, a recipient that is a session's ID, a
  pane's text or a reason.
- The command writes nothing.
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

Nothing waits on the operator.

- The gates question is closed: by the operator's decision of 2026-12-21
  23:14Z, this change stays before the private city.
- Mail to `human` stays unwatched, on the city's own answer (Answered from
  silence, 4).
- The three intents stay apart, as the operator set them (Answered from
  silence, 17).

## Unverified repository claims (for the plan)

- How the sweep reads each session's mailbox addresses (alias, ID, retained
  alias history, runtime name): from session beads' metadata, or from a
  command that gives them.
- That the city's mail is in the city's store, and not relocated by Gas City's
  bead classes.
- Which beads a running build leaves `in_progress` with no assignee, which
  case C must leave out.
- Which issue types the planning stores hold that are not work (mail, session
  beads, gates, molecules, convoys), and which case C must leave out.
- That bd's JSON gives a deferred bead's defer date in a field the sweep can
  read. The deferred listing of 2026-12-21 showed `due_at` and no defer field,
  which may only mean that none was set.
- Every reader of the sweep outcome's scopes, which gain three names, beyond
  the floor in section 8.
- The next free ADR number in weforge-method when part 1 lands; 0050 is
  claimed by design-desk's plan.

## Mid-session asks

None

## Left to the plan

- The exact reading of a session's state (asleep, suspended, live) and its
  activity from Gas City's session list, for case A.
- Whether case A shares a loop over sessions with `owed` or `hands`. The design
  asks only that its tell is its own case's mail and that it never nudges.
- Each new case's judging bound within the run's budget.
- The `--json` shape of `lost`.
- The wording of the three mails, the fragment's responses and the hand's
  rule, within what the design says each must hold.
- The probes for the live check, and their removal.
- Where the sweep's run time and its complete or partial runs are read from
  for the completion's measure (the order's history or the wake's outcome).
- Reading the city's configuration and operations notes for what the new cases
  change (section 8).
