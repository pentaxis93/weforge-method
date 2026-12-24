# Native watch: the city notices a stop, announces a restart and recovers what a stop cut off, the way Gas City designs it

Date: 2026-11-20. Status: approved on 2026-11-20, and revised the same day
from the plan's spike ([What the plan's spike changed](#what-the-plans-spike-changed)),
the revision put to the liaison for its approval as envoy. It was written in an envoy
brainstorm, with the liaison in the operator's chair, each section taken by
the liaison before the next, and revised from its outside review
([What the outside review changed](#what-the-outside-review-changed)). The
liaison approved it as envoy under the operator's standing decision of
2026-11-19, and then, on the operator's decision of the same day to hand that
approval to their envoy too, the
[three passages that change the liaison's own prompt](#the-passages-that-change-the-liaisons-prompt).
Home: weforge-method, with one part in the host's configuration and the pin in
the city's repository.
Slug: `native-watch`. The second change of the arc upstream-alignment, and a
gate of the factory release.

## Intent

A session or a piece of work in the city can stop at any moment, and until
now much of that was noticed only when the operator happened to look. On
2026-11-19 a hand waited 17 minutes on a permission prompt until the operator
opened its view. The change's charge is that the city's watch works the way
upstream Gas City designs it: the city itself notices when a session or a
piece of work stops, announces a restart before it happens, and recovers what
a stop cut off, so that no stop waits for the operator to look.

Two decisions of the operator's govern it. Upstream is the anchor: native is
the default, each revert is reviewed first, and a deviation needs a recorded
good reason (the standing decision of 2026-11-17). And, for this arc, a
departure from upstream's architecture is not accepted easily: where an old
mechanism protected something real, the protection is found inside upstream's
architecture. The operator's reason is that the departures cripple Gas City's
architecture in ways the city would pay for later, and that fixing them will
never be cheaper than now.

The spec gives the charge's five outputs:

1. an inventory of everything upstream ships, which is a document of its own,
   [What upstream ships](../../upstream/inventory.md), since native-pipeline
   and the ledger read it too;
2. [the gate answer](#2-the-gate-answer), which went to the Mayor and the
   liaison ahead of the rest;
3. [the watch weighed](#3-the-watch-weighed): Gas Town's roles against
   WeForge's own watchers;
4. [a restart](#5-a-restart): the items native-continuity's spec left here;
5. [the design](#4-the-design) that brings the city into line, and
   [the ledger](#6-the-ledger) of what it keeps.

One sentence governs the design: **the controller and programs notice, the
Mayor judges, and a person hears only what the Mayor cannot act on.**

## Non-goals

- **How a session carries itself across an end.** That is native-continuity's,
  and built. This change rests on it: every start is a first start, and a
  session's work is on its hook.
- **The pool's workers and the build pipeline.** How work flows through the
  workers, the return of a dead worker's work and what becomes of its
  worktree are native-pipeline's. This change takes only the report of a
  worker or a step that upstream has not cleared
  ([What a restart cut off](#what-a-restart-cut-off-and-whose-it-is-to-recover)).
- **native-patrol,** and upstream filings outside this domain.
- **A drain of the city.** Upstream has none and the design builds none.
- **A patrol agent.** The city runs no Boot, Deacon, Witness or Dog
  ([The watch weighed](#3-the-watch-weighed)).
- **The liaison and its conversation with the operator,** and the operator's
  own alerting, which stay as they are.

## Terms

**Upstream** is Gas City at the version the city runs, 1.5.1, read in its
source at the tag `v1.5.1`. A citation such as `cmd/gc/city_runtime.go:660` is
a path and line in that source. **Gas Town** is upstream's pack `gastown` in
its packs repository, at the commit the city pins. The inventory says which
versions were read.

**The controller** is upstream's process for a city. Every `patrol_interval`
it runs a tick: it dispatches orders and then reconciles sessions. The city
sets the interval to 60 seconds. **The supervisor** is the one process for
the machine that hosts each city's controller.

**An order** is a file a pack ships that the controller runs by a trigger: a
cooldown, a schedule, a condition, an event. The core pack's orders, and the
pack's own, are programs with no model.

**The wake** is the pack's program `weforge-wake` and its orders: one for a
build that closed, one for a crash, and **the sweep**, which runs every 5
minutes. **The watchdog** is the pack's program `weforge-watchdog` and its
order, which every 5 minutes pings a check outside the city when the city is
healthy and fails it when it is not. **The outside check** is that check: the
operator hears from it, on their phone, when the pings fail or stop.

**A hand's alias, its bead and the charge's record** are as native-continuity
defined them: a hand's work is the bead assigned to its alias, and the
charge's record on that bead says whether the hand works alone or a person
works with it.

**A session that works alone** is a hand whose charge's record says `alone`,
a pool's worker, and the Mayor. **A session a person works in** is a hand
whose record says `with a person`, and the liaison.

**A prompt** is the provider's own request for approval of a command it
judges dangerous. Claude Code raises one even under full permissions.

## 1. What upstream ships for a watch

[The inventory](../../upstream/inventory.md) has every mechanism with its
citation. Upstream watches a city in three layers, and only the first two are
part of every city.

1. **The controller.** It starts sessions, notices the ones that died,
   restarts them, holds back the ones that keep dying, and returns the work of
   dead pool workers. Upstream states as an invariant that all of this
   functions "with only the controller running. No user-configured agent role
   is required" (`engdocs/architecture/health-patrol.md`).
2. **The core pack's orders.** Fifteen programs: the orphan sweep, the gate
   sweep, the mails for a gate that waits on a person, the reaper and the
   rest. They run in this city today, with their escalations pointed at the
   Mayor.
3. **A pack's roles, where a city wants them.** Gas Town's Boot, Deacon,
   Witness and Dog judge with a model. Upstream's guide for people coming from
   Gas Town calls them optional: of the Deacon, "You tune thresholds, not run
   a role" (`docs/getting-started/coming-from-gastown.md`).

Six facts from the inventory shape the design.

- **Upstream tells no one.** A crash, a quarantine, a restart of a session and
  a restart of the supervisor produce events and log lines and no mail or
  nudge. A quarantine produces no event either: `session.quarantined` is
  registered and has no emitter.
- **The crash event is rare.** `session.crashed` has one emitter, for a
  session whose pane lives while its agent process is dead
  (`cmd/gc/session_reconciler.go:2692-2727`). A session whose pane is gone,
  which is what a host's restart and a killed pane leave, is started again
  with no such event. The city's log holds none, though it holds 73
  `session.stranded` and 62 `execution.step_stalled`, which nothing of
  WeForge's reads.
- **A prompt is detected and told to no one.** The controller reads a pane
  for Claude's approval dialog, keeps the session awake, holds every
  destructive action off it, and serves the waiting sessions at the
  supervisor's API with a call that answers one
  (`internal/runtime/tmux/interaction.go`). It raises no event, has no
  command and sets no time limit.
- **Orders run before sessions.** At a boot and at every tick the controller
  dispatches orders and then reconciles sessions, on purpose
  (`cmd/gc/city_runtime.go:657-666`). A failed order is not retried.
- **The stall timeouts are the city's, not an agent's.** Upstream can restart
  a session that has been silent too long, by two settings of `[session]`,
  and says to set the first "above the longest legitimate alive-idle period
  for the city" (`internal/config/config.go:1609-1622`). A pinned named
  session is exempt from both (`cmd/gc/session_reconciler.go:3080-3096`).
- **An event order is told that something happened, not what.** For an order
  with the event trigger the controller writes its cursor at the head of the
  whole log before the order's program runs, and passes the program no event
  (`cmd/gc/order_dispatch.go:1858-1897`). A run that fails has already spent
  its events. The core pack's own event orders therefore read the events
  again themselves and keep their own state.

## 2. The gate answer

The operator held owner-merge's plan on 2026-11-17 until this design said
whether Gas City's native gates, `gh:pr` on GitHub, carry owner-merge's wait.
The answer went to the Mayor and the liaison on 2026-11-20, and the liaison
recorded that owner-merge's plan opens on its spec.

**No.** A `gh:pr` gate could do one of the wait's jobs, noticing that a GitHub
pull request was merged or closed, and none of the others.

What the gate is. It is a bead in the store, made with `bd gate create
--type=gh:pr --blocks <bead> --await-id=<number>`, with the repository in the
gate's metadata. The core pack's gate sweep, which already runs in this city
every 2 minutes, runs `gc bd gate check --type=gh --escalate`: it asks `gh pr
view`, closes the gate when the pull request is merged, which unblocks the
bead, and escalates when it is closed unmerged. Gas City's own formula gates
do not reach it: upstream's formula specification lists the gate types of
`[steps.gate]` under "Accepted But Inert" (`docs/reference/specs/formula-spec-v2.md`,
section 4), and the program records no gate type on a bead. No pack upstream
ships makes a `gh:pr` gate.

What Gas Town does instead. It keeps the work under a record of its pull
request, a patrol reads GitHub, and the work closes only once GitHub reports
the merge and the merge commit is on the target; a pull request closed
unmerged is mailed to the Mayor (`gastown/commands/pr-merge-reconcile`). That
is the shape owner-merge's spec already takes.

What a gate would not carry, each a requirement of owner-merge's approved
spec:

- **Radicle.** The gate types are human, timer, `gh:run`, `gh:pr` and bead.
- **The owner's word.** The gate reads a pull request's state and title.
- **The factory's identity and its one path to the forge.** The gate shells
  out to the GitHub program under the controller's login, which on this host
  is a person's account. The operator decided on 2026-11-18 that the factory
  reads and writes every forge as itself, through `weforge-forge`.
- **The close at a merge.** A gate that closes only unblocks a bead.
- **A wait that is not a block.** The spec keeps the part unblocked on
  purpose, and a gate works by blocking.
- **A proposal reopened after a decline, the cases the patrol cannot read,
  and the card's merge stage.** The sweep also hides a failing read of
  GitHub, since its GitHub line ends in `|| true`.

Taking the gate would leave the patrol in place for Radicle, for the owner's
word and for the close, and add a second reader of GitHub under another
identity. The wait is a kept rebuild, and [the ledger](#6-the-ledger) holds it.

Two things were not established, and the answer does not turn on them: what
the store's escalation of a closed pull request does, and whether the sweep
checks gates in a rig's store.

## 3. The watch weighed

### Which reading of upstream governs

The charge names Gas Town's four roles, and Gas City's own documents call
them optional. Three readings were put to the liaison.

*Gas City's.* The watch is mechanical: the controller and programs notice,
and what they notice wakes the one seat of judgment the city already has, the
Mayor. Chosen.

*Gas Town's shape, built for this city:* a Deacon, a Witness for each rig,
Dogs and a Boot, with prompts and patrols written for WeForge's roster. It
would judge a stuck session without the Mayor's attention and put a watcher
of the watcher inside the city. It would also add three or four standing
sessions that draw on the subscriptions at every hour, and prompts of
WeForge's own to keep, which is a rebuild in upstream's shape and not a
return to upstream's code. Gas Town's own record shows what the shape costs:
its Witness's patrol loop died silently for 14 to 63 hours until a program
was added to watch it, and an earlier Boot was started again about 500 times
an hour.

*Gas Town's roles as shipped:* upstream's own code, with nothing to keep. But
its patrols look for witnesses, refineries and polecats the city does not
run, and the import would bring Gas Town's Mayor and workers into the city's
configuration.

The liaison chose the first as envoy, on the standing decision that upstream's
native way is the default: it is the reading Gas City's own documents give,
and the second would be the kind of departure that decision guards against.
It set two conditions, which the design meets: it says how a stuck Mayor is
noticed and within what bound, using what upstream ships first
([A Mayor that is itself stuck](#a-mayor-that-is-itself-stuck)); and capacity
left unused while ready work exists reaches the one who can use it
([Room on a meter](#room-on-a-meter)).

### Gas Town's four roles, and where their work lies here

| Role | Its work in Gas Town | In this city |
| --- | --- | --- |
| Boot | Watches the Deacon, the patrol's judge. | Not taken. The city's judge is the Mayor, and its watcher is a program: a nudge for an owed turn, then a restart, then the outside check. |
| The Deacon | Patrols the city: witnesses, refineries, dogs, starved queues, the store, `gc doctor`. | Not taken. Its mechanical duties are already the core pack's orders. Its run of `gc doctor` becomes an order. Its check for a session with open work and no movement is the sweep's. Its judgment of who is stuck is the Mayor's. |
| The Witness | Returns a dead worker's beads and salvages its worktree; finds stuck polecats. | Not taken. The controller and the orphan sweep return a pool worker's work. Whether a worktree is salvaged is native-pipeline's to weigh. |
| The Dog | Carries out a warrant: three nudges, then a kill. | Not taken as an agent. The one session the Mayor cannot judge is itself, and for it the same ladder runs as a program. |

### WeForge's own pieces

Three ways to treat them were put to the liaison. *Add only what is missing*
would keep every present difference with no reason but its existence, which
the operator's requirement for this arc rules out. *Rebuild the watchers in
upstream's idiom,* as shell orders telling through the core pack's
`escalate.sh`, would throw away tested programs and be the largest change
before the release this change gates. *Return the signals and keep the
programs* was chosen: the wake and the watchdog stay, and they read upstream's
own signal wherever one exists and tell in upstream's own form.

| Piece | Verdict |
| --- | --- |
| The wake for a finished build | Stays: upstream tells no one that a build ended. It stays a condition order with its own cursor, which is a kept departure ([The orders at a boot](#the-orders-at-a-boot)). |
| The wake for a crash | Its order retires. The sweep reads what upstream records without announcing: a session in quarantine, held for a rate limit or failing to start, a stranded worker, a stalled step. |
| The sweep's cases for hands | Stay, read from a bead's assignment. The Mayor's charge metadata retires. |
| The sweep's blocked step, down check and owed turn | Stay. A park is the pack's use of upstream's own blocked status. |
| The sweep's case for room on a meter | Stays and widens. |
| The wake's mail for each episode | Returns to upstream's dedup key, one for a condition ([How a watcher tells](#how-a-watcher-tells)). |
| The watchdog's outside check | Stays: upstream has nothing that reports from outside. Its probe of the bridge order returns to `gc doctor`'s check that an order is firing. |
| The channel and its proposals, the capacity meter, the wait for an owner's merge | Stay as WeForge's, each in the ledger with its reason. |
| The capacity hold | Stays as it is, a kept departure ([Holds](#holds)). |

## 4. The design

### The chain

Each link is watched by the one below it, and the bottom link by something
outside the city.

1. **The host's service manager keeps the supervisor,** and restarts one that
   hangs ([The city's heartbeat](#the-citys-heartbeat-and-who-answers-when-it-stops)).
2. **The supervisor keeps the controller, and the controller keeps the
   sessions.** Nothing here is WeForge's.
3. **The core pack's orders** do the mechanical sweeps.
4. **The pack's watchers,** the wake and the watchdog, read what layers 2 and
   3 record and tell the Mayor. They add no judgment.
5. **The Mayor judges and acts.** What it cannot act on becomes a proposal,
   which the liaison brings to the operator.
6. **From outside,** the check the watchdog feeds tells the operator when the
   city, the store or the Mayor has stopped, since none of those can report
   its own stop.

### A session that dies and comes back

The controller starts it again within a patrol, and since native-continuity it
takes its work up from its hook and its notes. No one is told, because no one
has anything to do. The wake's order for a crash retires: the event behind it
is raised only for a pane that outlives its agent process, and the controller
repairs that case too.

### A session that does not come back

These the controller records and announces to no one. The sweep reads them at
each run and mails the Mayor:

- a session in quarantine after repeated deaths;
- a session held for a rate limit, which is also the Mayor's news about
  capacity;
- a session whose start keeps failing;
- a session stopped on a provider's error that will not pass.

### The hands, by their assignment

The sweep finds a hand by upstream's own record of its work. It reads the
beads assigned to a hand's alias and the sessions of the hand agent, and
reports:

- **a hand that has not started:** a bead assigned to it, never claimed, and
  no session once the quiet limit, 15 minutes, has passed;
- **a hand that is gone:** a bead it had claimed, and no open session. This is
  the hand Gas City closed at a boot.

The Mayor starts either again by the charging steps. `weforge.charge.hand` and
`weforge.charge.at` are no longer written or read. The card's count of running
hands and the strategy hook's attribution of a hand's mail read the assignment
too, and the close of a hand has no metadata left to remove. The entry for the
metadata leaves the ledger.

Every hand the Mayor charges has a charge's record. A hand whose record the
sweep cannot read, or that holds no bead, is reported to the Mayor as a fault
of its charging, and is treated as a session a person works in until it is
put right.

### A session waiting on a prompt

The sweep reads the controller's list of waiting sessions and mails at the
run that sees one. The mail names the session and says that a prompt waits;
it carries none of the command, as the wake's mails carry no pane text.

**The bound is the sweep's next completed run,** which is about 6 minutes
when the sweep is on time. It is not always on time: in the six days to
2026-11-20 the gap between two completed runs passed 10 minutes 66 times and
15 minutes 22 times, mostly where one `gc` call timed out and failed the whole
run. The design therefore gives each case of the sweep its own time budget and
its own failure, so that one slow read skips one case and not the run, and the
spike measures the sweep with the new reads
([The parts, in order](#the-parts-in-order)).

Who is told and who answers follows the operator's decisions of 2026-11-20
([What the operator chose](#what-the-operator-chose)).

| The prompt is in | Told | Answers |
| --- | --- | --- |
| a session that works alone: a hand whose record says alone, a pool worker | The Mayor | The Mayor. It reads the command the prompt shows and its real target, approves what it judges harmless and within the work's charge, and declines anything else or brings it to the operator as a proposal. |
| a hand a person works in | The liaison | No one in the person's absence. It waits for them, overnight included, and the liaison brings it to them at their next exchange. In an envoy brainstorm the person is the liaison, which answers it. |
| the Mayor's own session | The liaison | The liaison, as the operator's envoy, by the Mayor's rule: it reads the command and its real target, approves what is harmless and within the work, and brings to the operator anything it cannot judge. |
| the liaison's own session | The Mayor, for its knowledge | No one in the operator's absence. The Mayor does not answer it. |

**How a prompt is read and answered.** Upstream serves the waiting sessions
and takes an answer only at the supervisor's API; it has no command for
either. The pack gains one, `gc weforge-method prompt`, with two forms: one
lists the sessions that wait, with the dialog each prompt shows, and one
answers a session's prompt by approving or declining. The list asks upstream's
API which sessions wait and takes each dialog from the session's pane, by
`gc session peek`, since the API's own field for the command carries the
dialog's description line and not the command (the plan's
[reading 4](../builds/native-watch-plan/readings.md)). The answer goes through
upstream's own call, which chooses the option by its label and is given the
prompt's request ID, so a prompt answered twice, or a later prompt in the same
session, is refused. The sweep, the Mayor and the liaison all use the command;
it is in the ledger as an addition that upstream's own command would retire.

The Mayor's role gains the rule in the operator's terms: it answers a prompt
only in a session that works alone, and never one in a session a person works
in, whatever the command.

The controller reads only the dialog forms its parser knows. The plan's spike
showed that it reads the destructive-command dialog of the city's Claude Code,
2.1.322. Where it misses another, the quiet report below still reaches a hand
that works alone at 15 minutes, without a cause, and the miss is reported to
upstream.

**A prompt Claude Code withdraws itself.** The spike also showed that Claude
Code withdraws its dialog for a destructive removal after about two minutes
unanswered, "to avoid holding up an unattended session", and tells the session
that the command was not run, that only a person may approve such a removal,
and that it should leave the removal to its person. The sweep sees such a
prompt only where a run falls inside those two minutes. A removal of that kind
is never one the Mayor judges harmless, since Claude Code itself reserves it to
a person: the Mayor declines one it sees, or brings it to the operator. What
the watch owes the operator is that the refused removal is not lost, so a hand
that works alone writes in its note on its bead what it was refused and why,
where the Mayor reads it; a hand a person works in tells its person, as Claude
Code says. Whether every kind of prompt carries such a countdown was not
established, and the prompt that held a hand on 2026-11-19 waited 17 minutes,
so the case for a prompt that waits stands.

### A session that is alive and quiet

A hand that works alone and has been quiet past the limit, 15 minutes, is
reported to the Mayor, as today. A hand a person works in is not reported as
quiet, since it waits for its person. Its prompt and its disappearance are
still reported.

For a pool worker, the sweep mails the Mayor for a step upstream reports
stalled, and for a stranded worker whose work the controller has not returned
by the next run.

**Upstream's stall timeouts, weighed.** The liaison's first condition asks
that what upstream ships be used first. Upstream has two, both settings of
the whole city. Each restarts a session that is alive and has shown no
activity for the time given; neither acts on a session that is attached,
waiting on a prompt, just started, on a provider marked unhealthy, or a pinned
named session.

- `claim_holder_stall_timeout` acts on a session that holds work in progress.
  A hand a person works in holds its bead while it waits for the person, and a
  conversation over Remote Control is not an attachment, so every such hand
  would be restarted at each interval. It stays unset.
- `progress_stall_timeout` acts on a session that holds no work. The Mayor and
  the liaison hold none, so unpinned they would be restarted whenever they
  were idle past the interval, whether or not anything was owed; upstream says
  to set it above the longest legitimate idle period, and a Mayor's quiet
  night has no such bound. Pinned, they would be exempt, and the timeout
  would say nothing about a stuck Mayor at all. Pinning also has a cost of its
  own: a pinned named session is not restarted for a changed configuration
  (`cmd/gc/session_reconciler.go:5952-5964`), which is how a delivery reaches
  the standing sessions today.

So neither timeout can watch the Mayor, and the second would have to be bought
with the delivery practice. Both stay unset. What `progress_stall_timeout` is
made for, a worker parked on a provider's error before it claimed anything, is
the pool's, and native-pipeline weighs it there. A timeout that can be set
for one agent is requested of upstream.

### A Mayor that is itself stuck

Under the chosen reading, a Mayor that is stuck is the watch's one blind
spot, and today it is seen only from outside, after 60 minutes.

**The sign is an owed turn:** a mail was sent to the Mayor with a nudge, and
the Mayor's session has shown no activity since. Unread mail alone is not the
sign. The Mayor leaves a mail unread until it has handled it, and a mail it is
still working on, or one that waits on someone else, is unread and no fault.
A Mayor that has been active since the mail was sent has had its prompts, and
the mail was shown at each.

The ladder is the Dog's, run as a program, and each step is upstream's own
command.

1. **At 2 minutes** owed, the sweep nudges it, as today.
2. **At 15 minutes** owed, the sweep restarts it with `gc session reset`. It
   starts fresh, as it does after its own handoff, and reads its stores and
   its mail. The sweep restarts once for an owed mail and not again for the
   same one. It does not restart a Mayor that is attached or waiting on a
   prompt, and it does not restart at all at a run where it cannot read the
   list of waiting sessions.
3. **At 30 minutes** owed, with still no activity since the mail, the watchdog
   fails the outside check, and the operator is told.

The watchdog's present rule, that mail left unread for 60 minutes fails the
outside check whatever the Mayor is doing, stays as it is. So that a standing
condition does not trip it, the Mayor's role says what handled means for a
watcher's mail: read, and its decision recorded. The Mayor marks it read then,
and the repeat is what keeps a condition that still stands in front of it.

A Mayor whose session is not running is the controller's to start. Where the
controller cannot, the watchdog sees it at its second run and fails the
outside check within about 10 minutes, as today.

**The bound.** A Mayor that never takes an owed turn is restarted within
about 20 minutes of the mail, and the operator hears within about 35 where
the restart did not clear it, each counted in the sweep's and the watchdog's
completed runs, as [above](#a-session-waiting-on-a-prompt). The cost is a
Mayor restarted in a turn so long and silent that it shows no activity for 15
minutes; a restart costs it that turn.

The liaison is nudged for an owed turn and never restarted by a program,
since its conversation is the operator's. A proposal it does not deliver
still reaches the operator through the watchdog after 15 minutes, as today.

### How a watcher tells

Every mail a watcher sends goes with `--notify` and one stable dedup key for
the condition: its case and what it concerns, such as a session's alias, a
check's name or a meter, with no episode's time in it. This is upstream's own
form for a watcher that detects the same condition at every run: the send is
suppressed while an earlier mail with that key is still open in the mailbox
(`gc mail send --help`).

The watcher looks at each run, and sends at each run where the condition
holds. An unread mail is therefore never doubled; it is already shown at each
of the recipient's prompts. A mail that has been read is closed by upstream's
mail sweep, which runs in the controller every 5 minutes, once it was sent more
than an hour before; the age counts from the send, not from the reading (the
plan's [reading 1](../builds/native-watch-plan/readings.md)). The next run then
mails again if the condition still stands. **A standing condition comes back
an hour after its last mail was sent where that mail was read within the hour,
and within minutes of its reading where it was read later; never while it is
unread; for as long as it stands, and it stops by itself when it ends.** So the
repeat is tied to the mail having been read, and comes no oftener than hourly.
Today the wake makes a new key for each episode, which is why a standing
condition is mailed once and never again.

The hour is not a cadence upstream names. It follows from two of upstream's
mechanisms, the key and the mail sweep, and relying on it is this design's
choice. Upstream's help leaves a longer cadence to the sender. For three cases
an hour is too often, and for those the wake keeps the time it last sent:
a check that is down, room where every line is held, and room that only the
operator can use are repeated every 6 hours.

The core pack's `escalate.sh` was weighed as the other native form. It keeps
an incident under a key, sends again when a set time has passed, a day by
default, and forgets the incident when told it is resolved; its header states
its use and how a pack overrides it, and upstream's dolt pack calls it. It is
not taken, for one reason of substance: its reminder runs on a clock whether
or not the earlier mail was read, so a condition the Mayor has not yet looked
at would be mailed twice, where the dedup key ties the repeat to the mail
having been read. The watchers also mail two recipients and follow a mail
with a nudge of their own where upstream sent none, which the wake already
does.

What the wake keeps of its own, since no state is not the claim: its cursor
in the event log; the time it last sent each of the three 6-hour cases; the
mail for which it has restarted the Mayor; its count of runs in a row in
which a case could not be read; and the boot it has reported.

A mail still counts as handled only once a nudge has followed it, as today.

### A watcher that cannot watch

Each case of the sweep has its own time budget. Where a case cannot read
what it needs, such as the controller's API, a store or the checks' key, that
case is skipped and the others go on. A run in which a case was skipped
declares itself partial through upstream's outcome file, and one in which
every case was skipped declares itself skipped; neither passes silently, and
neither counts as a completed run for the bounds above. After three runs in a
row in which the same case was skipped, the Mayor is mailed that the case is
not being watched. Today one timed-out read fails the whole run, and a key
that cannot be read is one line on standard error.

### The checks that arrive as mail

The finding asks that the mechanism be read first and then fixed or retired.
It exists and works: the sweep reads the machines' checks with a read-only
key and mails the Mayor when one goes down. Healthchecks stays the detector,
as the operator decided, since a machine that is dead or cut off cannot
report itself. It is fixed, not retired, in the two points above. A check
that stays down is mailed again, every 6 hours, where today it is mailed
once: one check has stood down since 2026-11-19 on a single mail. And a key
that cannot be read is told to the Mayor. The city's own two checks stay
outside this case, since they reach the operator from outside.

### Room on a meter

Upstream has nothing here: it records cost after the fact and reads no
subscription's meter. The meter and the card stay WeForge's. What changes is
who is told. The charge says room wakes no one; in one case it does, since
the sweep mails the Mayor when the longest window reads behind and ready work
is queued, once for the whole episode. The cases where no one is told are the
ones this section adds.

The rule: **room is told to the Mayor whenever there is work the Mayor may
start, and to the liaison when there is none, and it is told again while it
stands.**

| The meter reads behind, and | Who is told | Why that one |
| --- | --- | --- |
| ready work is queued | The Mayor, hourly while it stands | It slings work. Today it is told once. |
| work exists and every line is held or parked | The Mayor, every 6 hours | The parks are the Mayor's to resume, and so are the holds it set. Today no one is told. |
| nothing is queued, held or parked | The liaison, every 6 hours | Only new work can use the room, and what the city builds next is the operator's. The liaison can do nothing with it until the operator speaks, so an hourly mail would spend the meter it reports on. Whether and when it reaches the operator is the liaison's to judge. Today no one is told. |
| the room is on the design model's own meter | The Mayor, hourly, where a change waits for its brainstorm or its plan; the liaison, every 6 hours, where none does | Opening a design phase is the Mayor's call; a new change is the operator's. Today that meter has no pace word, and gains one. |

A hold names whose decision it is ([Holds](#holds)): the Mayor lifts its own,
and brings a hold that rests on a decision of the operator's to the liaison.
The notice of room says which of the held lines are the operator's.

Ready work means more than the card's lines: a fix batch that is accepted and
not started counts, so that capacity is not reported idle to the operator
while accepted work waits.

A meter that has stopped is itself a stop. Readings older than two hours, or
a reader that fails, are told to the Mayor. Today they show only on the card.

### Holds

A capacity hold stays as it is: `weforge.capacity.hold` on a change's epic,
set and lifted by the Mayor, with its reason as its text.

The store's own deferral, `bd defer`, was weighed as its native form, since a
deferral is work set aside for a reason, not blocked by anything, to be taken
up later. It is not taken, because in this city a deferred change already
means something else: its course has changed. The strategy hook reports an
epic that becomes deferred as a change of course
(`src/own_pack/hooks.rs:237`), and the card leaves a deferred epic out of the
pipeline altogether (`src/capacity/pipeline.rs:372-381`). A change held for
room is still on course and still on the card. Deferring it would report a
change of course at every hold and at every lift, drop the line the hold is
meant to explain, and return an epic that was in progress as merely open. The
hold is a kept departure, in [the ledger](#6-the-ledger).

One thing is added to it. A hold's reason opens with whose decision the hold
is, the Mayor's or the operator's. The Mayor lifts its own. A hold of the
operator's is not the Mayor's to lift: it stays until the operator lifts it
through the liaison, and the notice of room names it as theirs.

A park stays as it is. It is upstream's own blocked status, used as Gas Town
uses it for work that waits on a pull request.

### Where native gates fit

The charge asks for native gates where they fit. They fit nowhere in this
design, and each place they were weighed is given with its reason.

- **The wait for an owner's merge** is not a gate, by
  [the gate answer](#2-the-gate-answer).
- **A proposal.** The nearest thing upstream has is a human gate: a bead that
  blocks another until a person closes it, with a mail to its addressee when
  it is made and each hour after. A proposal is not that. It carries options
  and a recommendation, it passes by itself at its deadline unless the
  operator answers, it goes to the liaison first, and it can reach the
  operator's phone when no session can. A gate blocks one bead and mails an
  address inside the city. The proposal stays WeForge's, with no part
  returned.
- **A capacity hold** is not a deferral, for the reason [above](#holds), and
  not a timer gate either: a timer gate blocks a bead until a time passes,
  and a hold waits for room, which has no time.
- **A session's wait on a bead,** upstream's `gc session wait`, was weighed
  for the Mayor waiting on a proposal's answer. It wakes on a bead's close
  alone, and an operator's answer is often a comment. The watchdog's report
  of an answer stays.

The gate sweep keeps running for whatever upstream's own formulas create.

## 5. A restart

These are the items native-continuity's spec left to this change. Since that
change, a restart costs each session the turn it was in and nothing else. What
is designed here is therefore the telling and the checking, and not a way to
save state.

### Before a restart someone planned

The Mayor orchestrates a deploy that restarts the host and a delivery that
restarts the standing sessions, so the Mayor announces it. It asks the liaison
first, as its role already says. It then sends one mail to every running
session with upstream's own broadcast, `gc mail send --all`, saying what
restarts and when, at least 5 minutes ahead. A hand that reads it finishes
its step and writes its note. No session has to answer, and the restart goes
ahead at the time given.

The operator is told by the liaison when a conversation with them is under
way, and otherwise reads it in the briefing after. Nothing is gated on them,
by their standing decision of 2026-11-16 on deploys.

Upstream has no drain of a city, and the design builds none. With every start
a first start, a drain would save one turn. The request for one stays filed
with upstream.

### After any start of the city

Upstream announces a start to no one. It records the controller's start in
the city's event log with nothing beside it, and the supervisor's start, with
whether its previous exit was clean, a crash or unknown, in the supervisor's
own log and not the city's. The city's log therefore cannot say how the last
run ended, and a controller that the supervisor starts again by itself leaves
no new supervisor's start at all.

So the design announces a start with what the city can know, in the report of
the check below: one mail to the Mayor for each start of the controller,
saying when the city started and what the check found. No separate order
announces it. A start the Mayor did not plan is one its own handoff note does
not expect, and the Mayor tells the liaison of it. Where the spike shows that
the supervisor's record of its previous exit can be read reliably beside the
controller's start, the report carries it; the design does not rest on it.

No session is told that it was restarted. A hand does not need to know: it
claims its bead and goes on from its notes.

### The check after a boot, and who runs it

A program first, then the Mayor. The sweep's first run that falls 5 minutes
or more after the controller's start checks:

- that the Mayor and the liaison are running;
- that every hand with an assigned bead has a session;
- that no session is in quarantine or failing to start;
- that `gc doctor`'s checks of the store, the sessions and the orders pass.

It mails the Mayor one report for the start, clean or with the names of what
failed, and records the start as reported. The Mayor closes the loop: it
starts a hand that is gone again and gives the liaison the result. The rule
that no one attaches to a session before the city reports that it has started
stays in the Mayor's role.

### The doctor on a schedule

Upstream runs its doctor only when someone asks, and in Gas Town the Deacon
asks at each patrol. The pack gains an order that runs the doctor's checks
that bear on the watch every 30 minutes and mails the Mayor for a check that
fails, with one key for each check. It replaces the watchdog's own probe of
the bridge order with upstream's check that an order is firing.

What the two checks of orders cover is narrower than their names, and the
design relies on them only that far. The check that an order is firing reads
cooldown and scheduled orders, which is the sweep, the watchdog, the bridge,
the pin and the meter; it does not read a condition order. The check that an
order is healthy flags three failures in a row, and ignores the 10 minutes
after a controller's start. The wake for a finished build is a condition
order, and a check of its own in the doctor's order covers it: that the
wake's cursor is not further behind the log's head than one run should leave
it.

### What a restart cut off, and whose it is to recover

- **A hand recovers itself.** It starts fresh, claims its bead and reads its
  notes. That is native-continuity's, and built.
- **A hand Gas City closed at the boot,** as it may one caught while starting,
  leaves its bead assigned. The sweep reports the hand gone, and the Mayor
  starts it again by the charging steps. Noticing it is this change's.
- **A pool worker Gas City closed at the boot, and its claim, are
  native-pipeline's.** Upstream returns the work itself, by the pool's hook at
  a boot, the controller's release of orphaned routed work and the orphan
  sweep, and a new worker claims it. Whether that return is right for the
  build pipeline, and what becomes of the worker's worktree, is how work flows
  through the workers. This change takes only the report: a stranded worker
  or a stalled step that upstream has not cleared by the next run is told to
  the Mayor.

### The orders at a boot

The two wakes fail once at every start of the controller. Their check asks
the events' watch, which needs the city's API, and upstream dispatches orders
before the city is ready, on purpose. The fix is in the check: where the API
does not answer because the city is still starting, the check says not due,
and the order does not run. Nothing is lost by it, since the wake's own cursor
holds its place and the next tick asks again. The pack's other orders
likewise end as skipped, by upstream's outcome file, where they find the city
not yet ready, so that a failed order at a start means a fault. This is the
difference between a thing that is alive and one that is ready to be used
([Inputs](#inputs)). The request to upstream for an order that can wait for
readiness is this change's to file.

**The wake for a finished build stays a condition order with its own cursor.**
Returning it to upstream's event trigger was weighed, and the design as first
put to the liaison took it. The outside review showed why it cannot be taken.
For an event order the controller writes the cursor at the head of the log
before the order's program runs and passes the program no event
(`cmd/gc/order_dispatch.go:1858-1897`). The program must still read which
build closed, so it needs the events and a cursor of its own all the same; and
a run that fails has already spent its events, so a failed build's mail could
be lost, where today a run that fails is repeated from the wake's cursor. The
core pack's own order on a closed bead does not trust that cursor either: it
reads the last five minutes again and keeps its own state. Event orders also
share the tick's budget, and ADR 0024 records a mail four minutes late for
that reason and judges, as upstream's source does, that a larger budget only
moves the point at which the rotation starves. The city's budget of 8 does
not answer that.

The condition order and the wake's cursor are therefore a departure that is
kept, with its reason in [the ledger](#6-the-ledger) and a request to upstream
that would retire it. The crash wake's order retires, as
[above](#a-session-that-dies-and-comes-back).

### The city's heartbeat, and who answers when it stops

There are two heartbeats, and each has its own answerer.

**The supervisor's** is its finished reconcile of the cities, which it
already signals to systemd (`cmd/gc/cmd_supervisor.go:1652-1664`). The host's
unit restarts the supervisor when it exits with a failure, and cannot see one
that hangs. It becomes a notify unit with a watchdog interval, set above the
longest reconcile the host has shown, 10 minutes to begin with, and systemd
restarts a supervisor that stops signalling. The sessions live through that
restart for the reason they live through a crash of the supervisor: the unit
kills the supervisor's own process and nothing else, and the sessions' panes
are not its children. It is not upstream's preserve path, which runs only
when the supervisor is asked to stop and can answer; the unit sets the
watchdog's signal to the one the supervisor handles, so that a supervisor
that can still answer does stop that way.

The unit upstream's own install writes is a simple unit with no watchdog,
which restarts on any exit (`cmd/gc/cmd_supervisor_lifecycle.go:1688-1714`).
The host's unit is the operator's own, and already differs from it. It
restarts only on a failure, so a supervisor that exits cleanly by mistake
stays down; it returns to upstream's restart on any exit, keeping upstream's
refusal to restart a duplicate that lost the API's port. The watchdog is the
one difference that remains of the watch's, and it is in
[the ledger](#6-the-ledger) with a request to upstream that would retire it.
The plan's spike ran the unit so in a scratch city: the supervisor, stopped
dead, was restarted by the watchdog within its interval, by the preserve path,
and the sessions' panes kept their processes
([reading 7](../builds/native-watch-plan/readings.md)).

**The city's** is the controller's tick. The supervisor's signal does not
cover it: each city's controller runs beside the supervisor's reconcile, so a
controller that hangs leaves the supervisor signalling. What a hung controller
does stop is its orders, the watchdog among them. Its ping stops, and the
outside check tells the operator after its grace, which this design sets at
15 minutes. The same answers a host that is down and a city that will not
come up.

The watchdog also fails the outside check when the sweep has completed no run
for a set time, since a city whose sweep has stopped is not watched. That time
is 60 minutes to begin with: the sweep's longest gap in the six days to
2026-11-20 was 59 minutes, and two gaps passed 30. The plan lowers it from
the spike's measurement, once each case has its own budget.

## 6. The ledger

`docs/upstream/departures.md` gains two parts beside its table of departures,
so that a reader finds in one place everything in which the city differs from
upstream or adds to it.

**Departures kept,** added to the table:

| What departs | Where it lives | Reason | What retires it |
| --- | --- | --- | --- |
| The wait for an owner's merge is a record on the work and a patrol through the pack's forge program, where upstream has a `gh:pr` gate and Gas Town a reconcile for GitHub alone. | the pack | The gate reads GitHub alone, under the controller's own login, and reads nothing an owner writes; the factory reads every forge as itself and by one path. | A gate upstream that reads a forge through a city's own program and reports what is written on a proposal. |
| The supervisor's unit, which is the operator's own and not the one upstream's install writes, is a notify unit with a watchdog interval. Upstream's is a simple unit with none. It uses the signal upstream's supervisor already sends, and restarts on any exit as upstream's does. | the host's configuration | A supervisor that hangs is otherwise never restarted. | Upstream's install writing a notify unit with a watchdog interval. |
| The wake for a finished build is a condition order with its own cursor in the event log, where upstream has an event trigger. | the pack | Upstream's event trigger writes its cursor before the order's program runs and passes the program no event, so a failed run loses its events and the program needs a cursor all the same; and event orders share the tick's budget. | Upstream passing an event order's program the events it fired on and moving the cursor only when the run succeeds. |
| A capacity hold is metadata on a change's epic, where the store has a deferral. | WeForge's city | In this city a deferred change means its course has changed: the strategy hook reports it and the card leaves it out. A change held for room is still on course. | Nothing foreseen; it is a difference of meaning. |

The entry for the Mayor's charge metadata leaves the table. Upstream's dedup
key replaces the wake's mail for each episode, so that never enters it.

**What the city adds where upstream has nothing,** each with what would
retire it:

| Addition | What would retire it |
| --- | --- |
| The watchers' mail to the Mayor for what upstream records and announces to no one: a session in quarantine or failing to start, a prompt that waits, a finished build, a city's start. | Upstream emitting the quarantine event it has registered, an event for a waiting prompt, and a notice of its own. |
| The program that nudges and then restarts a stuck Mayor. | A stall timeout upstream that can be set for one agent. |
| The doctor on a schedule. | Upstream scheduling its own doctor. |
| The command that lists the sessions waiting on a prompt and answers one, over upstream's API. | Upstream's own command for a waiting prompt. |
| The check from outside that the city, its store and its Mayor are alive. | Nothing foreseen: a city cannot report its own death. |
| The operator's channel and its proposals. | An upstream notice to a person that carries options and a default at a deadline. |
| The capacity meter, its card and the notice of room. | Upstream reading a subscription's meter. |
| The machines' checks arriving as mail. | Nothing foreseen; they are WeForge's machines. |

**Upstream's optional layer not taken:** Boot, the Deacon, the Witness and the
Dog, with the reason of [section 3](#3-the-watch-weighed) and where each one's
work lies in this city.

### The record of this decision

The change adds an architecture decision record to weforge-method: the city's
watch is Gas City's, with the controller and programs noticing and the Mayor
judging; the pack's watchers read upstream's signals and tell in upstream's
form; and the city runs no patrol agent. It amends ADR 0024: the crash wake's
order retires, the wake for a finished build keeps its condition order and
its cursor with the reason now in the ledger, and one key for a condition
replaces a key for each episode. It cites ADR 0033 for the ledger.

## What the operator chose

Two choices in this design were the operator's. They decided both on
2026-11-20, and the liaison recorded them on the change's brainstorm bead.

**Who answers a prompt.** The question was who may approve a command the
provider has flagged, in another session. The operator first chose that the
Mayor answers every prompt but its own and the liaison's, and then corrected
the scope:

- A prompt in a session that works alone is the Mayor's to answer. The Mayor
  reads the command and its real target, approves what it judges harmless and
  within the work's charge, and declines anything else or brings it to the
  operator. The operator's reason: such prompts are likely to come overnight;
  one sent to the operator would reach them in the morning, cold, needing them
  to rebuild the context before judging, and the Mayor is already in the flow
  when the prompt comes.
- A prompt in a session a person works in is not the Mayor's. It waits for
  that person, and nothing answers it in their absence, overnight included.
  The operator's reason: a person often leaves a session they work in, such as
  a hand in a brainstorm, overnight, and takes it up in the morning. Its state
  must not change while they are away, since a change they did not make would
  be unexpected.

Declined: the operator answering every prompt, and a narrower rule that kept
the Mayor's approval to a session's own worktree and scratch. The fact put
beside the choice was that every session on the host has passwordless sudo.

**A prompt in the Mayor's own session.** It is the liaison's to answer, as the
operator's envoy, by the Mayor's rule. The liaison first applied the
operator's reason to this case itself and put it to them, and they confirmed
it. The operator's reason: it is a job they want done on their behalf by
their envoy. The context put to them was that a Mayor waiting on a prompt
stops the city's judgment until morning, and that the liaison is less inside
the Mayor's work than the Mayor is, though it can read its screen.

## What the liaison settled as envoy

The brainstorm ran with the liaison in the operator's chair. These answers are
the liaison's own, given from the operator's decisions on record and recorded
on the brainstorm's bead, and the operator can reverse each.

- **The reading of upstream:** Gas City's, with the two conditions of
  [section 3](#which-reading-of-upstream-governs).
- **The approach:** return the signals and keep the programs.
- **A hand with no readable charge's record** is treated as a person's and
  reported to the Mayor as a fault of its charging.
- **Room that only the operator can use** is told to the liaison every 6
  hours, and whether and when it reaches the operator is the liaison's to
  judge.
- **A hold of the operator's** is not the Mayor's to lift.
- **The supervisor unit's watchdog** is a departure and goes in the ledger.
- **owner-merge's plan opens on its spec,** on the gate answer.

## Where this spec corrects its inputs

- **Room on a meter does wake someone, in one case.** The charge says it wakes
  no one. The sweep mails the Mayor when the longest window reads behind and
  ready work is queued, once for the episode. The requirement stands for the
  cases where no one is told.
- **Checks already arrive as mail.** The finding reads as work to do; the
  mechanism was built with the Mayor's change, and is fixed here in two
  points.
- **A crash is not what the crash wake hears.** ADR 0024 relies on
  `session.crashed` for a session that died. Upstream raises it only for a
  pane that outlives its agent process.
- **The restart investigation's recommendation to announce a restart from the
  supervisor's start** is taken in substance from the controller's start,
  which is the event in the city's own log.
- **The poller lock files are Gas City's,** and upstream leaves them on
  purpose.

## What the outside review changed

The spec had one outside review, on 2026-11-20, by a session on another model
that wrote none of it and checked it against upstream's source, the packs,
the pack's own code and the city's log. It returned thirteen findings. Each
was verified before it was taken, and all thirteen were taken. Five of them
change what a section put to the liaison had said, and the liaison's word on
those sections is asked again.

1. **The event trigger is not taken for the wake,** which stays a condition
   order with its own cursor, as a kept departure
   ([The orders at a boot](#the-orders-at-a-boot)). The section as put took
   the trigger and said the controller would keep the cursor.
2. **The start of the city is announced by the boot's report and not by an
   order of its own,** and the report does not claim to know how the last run
   ended ([After any start of the city](#after-any-start-of-the-city)).
3. **The capacity hold stays metadata** and is a kept departure
   ([Holds](#holds)). The section as put returned it to the store's deferral,
   which in this city already means a change of course.
4. **The sign of a stuck Mayor is an owed turn, not unread mail,** and the
   watchdog's 60-minute rule stays beside the new one
   ([A Mayor that is itself stuck](#a-mayor-that-is-itself-stuck)).
5. **The supervisor's heartbeat does not cover a hung controller,** and a
   restart by systemd's watchdog is not upstream's preserve path
   ([The city's heartbeat](#the-citys-heartbeat-and-who-answers-when-it-stops)).

The other eight correct or complete the text without changing a section's
substance: the bounds are stated in the sweep's completed runs, with the
sweep's measured gaps and a budget for each case; the stall timeouts are
weighed with their full exemptions, the pin among them; the doctor's two
checks of orders are given with what they cover; `escalate.sh` is weighed as
the other native form of telling, with the hour's cadence named as this
design's choice and the wake's remaining state listed; the prompt's rule
reaches the Mayor and the liaison in the part that starts the mails; the
command by which a prompt is answered is designed; the texts that name what
retires are listed; and three small facts are put right in the requests and
the inventory.

## What the plan's spike changed

The plan's spike ran the eight readings of
[The parts, in order](#the-parts-in-order) on 2026-11-20, in a scratch city on
the city's own build of Gas City, with Claude Code 2.1.322; its record is
[the plan's readings](../builds/native-watch-plan/readings.md). Five readings
held as written. Three revise this spec, and the planner's charge added a
fourth change:

1. **The repeat counts from the send.** Upstream's mail sweep closes a read
   mail an hour after it was sent, not after it was read
   ([How a watcher tells](#how-a-watcher-tells)).
2. **A prompt Claude Code withdraws itself.** The destructive-removal dialog
   withdraws itself after about two minutes. The Mayor never approves such a
   removal, and a hand that works alone writes in its note what was refused
   ([A session waiting on a prompt](#a-session-waiting-on-a-prompt)).
3. **The command is read from the pane.** The API's field for a prompt's
   command carries the dialog's description line; request 4 gains it
   ([How a prompt is read](#a-session-waiting-on-a-prompt)).
4. **The unit restarts on any exit,** as upstream's does, where the host's
   restarted only on a failure
   ([The city's heartbeat](#the-citys-heartbeat-and-who-answers-when-it-stops)).

The supervisor's record of its previous exit says `clean` after a host's
restart and after the watchdog's, so the boot's report does not carry it, as
[After any start of the city](#after-any-start-of-the-city) allowed.

## Requests to upstream

For the Mayor to file as the alignment reaches each, under the standing
decision on upstream filings.

| # | Request | Retires |
| --- | --- | --- |
| 1 | A readiness gate for orders at a boot. Named by native-continuity. | The orders' own skip when the city is not ready. |
| 2 | A drain of a city. Named by native-continuity. | Nothing of the city's; it would save the turn a restart costs. |
| 3 | Emit `session.quarantined`, which is registered and has no emitter, and an event for a session whose start keeps failing. Today a quarantine shows in an event only when an explicit wake is refused, and one kind of failed start has its own event. | The sweep's reading of session records for them. |
| 4 | An event and a command for a session waiting on a prompt, beside the API; and the command itself in the API's record of a prompt, where Claude Code 2.1.322's dialog puts a description line first and the API reports that line as the command. | The sweep's reading of the API, and the command's reading of the pane. |
| 5 | A stall timeout that can be set for one agent, or that exempts a named session. | The program that restarts a stuck Mayor. |
| 6 | Say why a session was started: `session.woke` carries no reason, and a session whose pane vanished is restarted with no crash event. | Nothing; it would let a watcher tell a restart from a first start. |
| 7 | Remove the nudge pollers' and the session names' lock files at a city's stop. | The one-time removal at a deploy. |
| 8 | Surface a failing read of GitHub in the gate sweep, which hides it today. | Nothing of the city's. |
| 9 | Have the supervisor's install write a notify unit with a watchdog interval, since the supervisor already sends the signal. | The ledger's entry for the unit. |
| 10 | Pass an event order's program the events it fired on, and move its cursor only when the run succeeds. | The wake's condition order and its own cursor. |

## Findings met, and their triage

| Finding | Stage and place |
| --- | --- |
| A session waiting on a permission prompt is seen by nothing in the city. | Accepted, in this change's build: [A session waiting on a prompt](#a-session-waiting-on-a-prompt). |
| Checks arrive as mail in the city. | Accepted, in this change's build: the two fixes of [The checks that arrive as mail](#the-checks-that-arrive-as-mail). It closes with the build. |
| The Mayor's charge metadata is a second record of the assignment. | Accepted, in this change's build: it retires. |
| The city's poller lock files grow without bound. | Accepted. Their owner is Gas City's nudge poller, which never removes its lock files on purpose, since removal could race a poller taking the lock (`cmd/gc/cmd_nudge.go:3452-3457`). The city stopped starting pollers when store-efficiency moved nudge delivery into the controller, so the files no longer grow at the old rate. The existing ones are removed once, by hand, at a stop of the city, when no poller can be taking one; that is a task of this change's deploy. The fix at the owner is request 7. |
| The wake orders fail at each boot. | Accepted, in this change's build: [The orders at a boot](#the-orders-at-a-boot). |
| A pool worker Gas City closes at a boot. | Waiting, for native-pipeline, with this change's report of what upstream does not clear. |
| Whether a dead worker's worktree is salvaged, as Gas Town's Witness does. | Waiting, for native-pipeline. New. |
| The store's escalation of a failed gate, and whether the gate sweep reaches a rig's store, are not established. | Parked: nothing in the city makes a gate. New. |
| Upstream's stall timeouts cannot be set for one agent. | Request 5. New. |

## The parts, in order

The home is weforge-method. The watchers, their orders, the Mayor's role, the
ledger, the inventory and the decision record are the pack's. The supervisor
unit's watchdog is the host's configuration. The city's repository takes the
pin and any setting of an order. Nothing here binds another WeForge
repository's work, so no record in weforge-commons is proposed.

Each part is one delivery, and each leaves the city watched.

0. **The plan's spike,** in a scratch city apart from the live one, before
   any task is written. The spec is revised from its readings, as
   native-continuity's was. It shows:
   1. that a stable dedup key suppresses a send while the earlier mail is
      open, and lets it through once the mail has been read and closed;
   2. how long the sweep's run takes with the new reads and how often a case
      times out, with a budget for each case, measured against the live
      city's rate;
   3. whether the controller's prompt detection matches the
      destructive-command prompt;
   4. how the supervisor's API is reached and what it asks of a caller, for
      the list of waiting sessions from an order and for an answer from a
      session, and what the list carries;
   5. where a session's quarantine, rate-limit hold and start failures can be
      read;
   6. how long `gc doctor`'s chosen checks take;
   7. that the supervisor's unit starts as a notify unit; which signal a
      missed watchdog sends and what the supervisor does with it; and that
      the sessions are alive after the restart;
   8. whether the supervisor's record of its previous exit can be read beside
      a controller's start, across a host's restart.
1. **The telling.** One key for a condition and the repeat of a standing
   one; a budget and a failure for each case of the sweep, and a watcher that
   cannot watch saying so; the wakes' check saying not due while the city
   starts, and the other orders ending as skipped; the crash wake's order
   retired.
2. **Sessions.** The sweep's cases for a session that does not come back, a
   stalled step and a stranded worker; the hands read from their assignment,
   and the charge metadata retired from the sweep, the card, the strategy
   hook, the close and the Mayor's role; the prompt's command and the sweep's
   prompt case, delivered together with the words that say who answers one:
   the Mayor's rule, the liaison's two passages on prompts, and the hand's
   note of a removal Claude Code refused; the Mayor's ladder
   and the watchdog's rules; the doctor's order with the check of the wake's
   cursor, and the bridge probe retired.
3. **Capacity.** Room told to its owner in each case, the design meter's pace
   word, a stopped meter told, and a hold's reason naming its owner in the
   card, the sweep and the Mayor's role.
4. **The words.** The Mayor's role on announcing a restart, on the boot's
   report and on what handled means for a watcher's mail; the hand's prompt
   and the liaison's on a restart's announcement; the ledger's three parts;
   the decision record; and the texts that name what this change retires.
5. **The host.** The unit's watchdog and its restart on any exit, deployed,
   with the one-time removal of the old lock files at that stop.

The Mayor files the requests to upstream as the alignment reaches each.

### The texts that name what retires

The crash wake's order and the charge metadata are named beyond the code, and
each of these changes in the delivery that retires them: `docs/delivery.md`,
which lists the wake's orders to check after a delivery and says what an
order's first run prints; the `README.md`'s account of the wake and of
charging a hand; `docs/roadmap.md`; the Mayor's role, in its line on a crashed
session and its steps for charging a hand; ADR 0024 and ADR 0033, by the new
record that amends them; the ledger; and the tests of the orders and of the
role's text. The plan also checks weforge-commons' texts for the charge
metadata and the wake's mail for a crash.

### The passages that change the liaison's prompt

The liaison approves this spec as envoy, and does not by itself approve a
change to its own prompt, since a session that settles its own rules without
review can drift by steps that each look reasonable. These three passages
were therefore put to the operator. The operator decided on 2026-11-20 that
approving them is the envoy's work: they put a clear intention into words and
involve no value, taste or cost of the operator's, and a person who must take
in every such detail slows the work. The liaison then approved them, having
checked that each renders a decision of the operator's already on record and
adds no rule they have not decided. Where a later rendering of these passages
adds anything to the liaison's rules that the operator has not decided, it
goes to the operator.

1. **A restart's announcement** (part 4). The liaison's prompt says what the
   Mayor's mail before a restart means for it: it makes its note current and
   answers, as it does today before a delivery, and tells the operator when a
   conversation with them is under way.
2. **A prompt it is told of** (part 2). The prompt says that a mail from the
   watch about a prompt in a hand a person works in is brought to that person
   at their next exchange, and that the liaison answers no such prompt
   itself, except in an envoy brainstorm, where it is the person.
3. **A prompt in the Mayor's session** (part 2). The prompt says that the
   liaison answers it as the operator's envoy, by the Mayor's rule, as the
   operator decided on 2026-11-20.

## What fails, and how each failure is seen

| Failure | How it is seen |
| --- | --- |
| A case of the sweep cannot read what it needs. | The case is skipped and the run says partial; after three runs in a row the Mayor is mailed that the case is not watched. |
| A watcher's mail cannot be sent. | Its run fails, and the failure is on record. The doctor's check flags an order after three failures in a row, so the Mayor hears at the doctor's next run after the third. Where mail to the Mayor cannot be sent at all, the doctor's mail fails too, and the next row catches it. |
| The sweep completes no run. | The doctor's check that an order is firing, and the watchdog, which fails the outside check after 60 minutes without a completed run. |
| The wake for a finished build stops running. | The doctor's order, by its check of the wake's cursor against the log's head. |
| The Mayor does not take an owed turn. | The ladder of [A Mayor that is itself stuck](#a-mayor-that-is-itself-stuck), ending at the operator. |
| The restart of a stuck Mayor fails. | The outside check at 30 minutes all the same. |
| The controller's API is down. | The sweep's prompt case is skipped and says so, and the Mayor is not restarted at that run; every other case reads the stores and goes on. |
| The supervisor hangs. | systemd's watchdog restarts it; the sessions live through it. |
| The controller hangs, or the host or the city is down. | The watchdog's ping stops, and the outside check tells the operator after its grace. |
| The outside service is down. | Not seen by the city. It is the one link with nothing beneath it, and the operator's own to notice. |

## What the tests hold

The pack's tests hold each case of the sweep against a stand-in for `gc`, as
the wake's tests do today: who is told for each kind of session with a
prompt, the hands read from their assignment, the ladder's three steps and
its guards, and each owner of room.

Tests in a scratch city hold what rests on Gas City's behaviour: the wakes'
check at a start of the controller, the repeat by dedup key, a prompt seen
and answered end to end with a stand-in that shows the dialog, and the boot's
report.

No test freezes a prompt's or a role's words, by the operator's decision of
2026-11-19. The tests of text check that a section is present and that shared
text has one source.

## Completion

The change is complete when:

- a session waiting on a prompt is told to its owner at the sweep's next
  completed run, and the Mayor has answered one in a session that works
  alone;
- a hand closed under the watch is reported gone, with no charge metadata
  anywhere;
- a Mayor made to sit on an owed turn is nudged, restarted and, held stuck,
  reported outside, at the bounds of
  [A Mayor that is itself stuck](#a-mayor-that-is-itself-stuck);
- a condition that stands is mailed again;
- room in each of the four cases reaches the one named;
- a start of the city leaves no failed order and one report with the Mayor;
- one slow read skips one case of the sweep and not its run;
- a hung supervisor is restarted by systemd;
- the ledger holds its three parts, and the decision record is merged;
- the findings carried in are closed by the build or stand with a stage.

The proof of a host's restart is the next deploy that needs one. No restart
is made for the proof alone.

## Left to the Mayor

- Filing the requests to upstream, in the order the alignment reaches them.
- Gating each part's delivery by asking the liaison first and handing off
  before the pin moves, as native-continuity's practice has it.
- The one-time removal of the old lock files at the deploy's stop.
- Opening each present capacity hold's reason with its owner when part 3
  lands.

## Left to the planner and the builder

- How the prompt's command reaches the supervisor's API and proves itself to
  it, from the spike, and the command's exact forms.
- The budget for each case of the sweep, and the watchdog's time without a
  completed sweep, from the spike's measurement.
- Which of `gc doctor`'s checks the order runs, from the spike's timing.
- Where a session's quarantine, rate-limit hold and start failures are read,
  from the spike.
- The clock for a hand that has not started, taken from the assignment
  itself.
- How the sweep reads who drives from the charge's record, and the exact form
  of a hold's reason that names its owner.
- The pace word for the design model's meter.
- The exact dedup keys, and where the wake keeps the state the design lists.
- The check of the wake's cursor that the doctor's order runs.
- The watchdog interval, from the longest reconcile the spike and the host
  show.
- The prompts' and the role's exact words, and their tests.
- The decision record's number and title.

## Inputs

- The change's charge, as the liaison gave it on 2026-11-20, and the
  operator's standing decisions on upstream as the anchor (2026-11-17), on
  deploys (2026-11-16), on the approval of an envoy brainstorm's spec
  (2026-11-19) and on tests that freeze text (2026-11-19).
- The operator's decision of 2026-11-20 on who answers a prompt, and the
  liaison's answers as envoy, each on the brainstorm's bead.
- [What upstream ships](../../upstream/inventory.md), and the surveys behind
  it: Gas City's source and documents at `v1.5.1`, the core, bd and dolt
  packs and the packs repository at the city's pins, and the bead store's
  gate, defer and wait commands at 1.3.2.
- native-continuity's spec, at commit `34ecf013f2b1` in this repository's
  history, for what it left here and for the restart practice; the ledger of
  departures; ADR 0024, which this design amends; ADR 0023, 0026, 0029 and 0033.
- owner-merge's spec, for the wait the gate answer weighs.
- The restart investigation's report of 2026-11-17.
- The findings carried in: the session waiting on a permission prompt, the
  checks arriving as mail, the poller lock files.
- The pack's wake, watchdog, channel and capacity programs and the city's
  configuration, as they ran on 2026-11-20, and the city's event log.
- The reference library, for one passage, read in full, kept privately in
  `pentaxis93-library: citations/weforge-method/2026-11-20-native-watch-design.md`
  (the record lists no corrections to the catalogue). The need: how to tell a
  thing that should be restarted from a thing that is not yet usable. It
  separates liveness, whether a thing should be restarted, from readiness,
  whether it can yet be used (library record, 1). Two points here rest on that
  distinction: an order that finds the city alive and not ready ends as skipped
  and not failed, and a session that is alive is not thereby working, which the
  controller's liveness check cannot see and the sweep's cases do. The
  catalogue's tables of contents were searched; no other passage covers the
  question.
