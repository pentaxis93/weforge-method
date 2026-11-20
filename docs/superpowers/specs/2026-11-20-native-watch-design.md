# Native watch: the city notices a stop, announces a restart and recovers what a stop cut off, the way Gas City designs it

Date: 2026-11-20. Status: written in an envoy brainstorm, with the liaison in
the operator's chair, each section taken by the liaison before the next. It
awaits its outside review, and then the liaison's approval as envoy under the
operator's standing decision of 2026-11-19. That approval does not cover
[three passages that change the liaison's own prompt](#the-passages-that-change-the-liaisons-prompt),
which are the operator's to approve.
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

Five facts from the inventory shape the design.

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
  and says to set them "above the longest legitimate alive-idle period for
  the city" (`internal/config/config.go:1609-1622`).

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
`escalate.sh`, would throw away tested programs, lean on a script inside
another pack that upstream does not document as an interface, and be the
largest change before the release this change gates. *Return the signals and
keep the programs* was chosen: the wake and the watchdog stay, and they read
upstream's own signal wherever one exists and tell in upstream's own form.

| Piece | Verdict |
| --- | --- |
| The wake for a finished build | Stays: upstream tells no one that a build ended. Its trigger returns to upstream's event trigger. |
| The wake for a crash | Its order retires. The sweep reads what upstream records without announcing: a session in quarantine, held for a rate limit or failing to start, a stranded worker, a stalled step. |
| The sweep's cases for hands | Stay, read from a bead's assignment. The Mayor's charge metadata retires. |
| The sweep's blocked step, down check and owed turn | Stay. A park is the pack's use of upstream's own blocked status. |
| The sweep's case for room on a meter | Stays and widens. |
| The wake's episodes and cursors | Return to upstream's dedup key and the controller's cursor. |
| The watchdog's outside check | Stays: upstream has nothing that reports from outside. Its probe of the bridge order returns to `gc doctor`'s check that an order is firing. |
| The channel and its proposals, the capacity meter, the wait for an owner's merge | Stay as WeForge's, each in the ledger with its reason. |
| The capacity hold | Returns to the store's own deferral. |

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

The sweep reads the controller's list of waiting sessions and mails within
one run, so a prompt is seen within about 6 minutes. The mail names the
session and says that a prompt waits; it carries none of the command, as the
wake's mails carry no pane text.

Who is told and who answers follows the operator's decision of 2026-11-20
([What the operator chose](#what-the-operator-chose)).

| The prompt is in | Told | Answers |
| --- | --- | --- |
| a session that works alone: a hand whose record says alone, a pool worker | The Mayor | The Mayor. It reads the command the prompt shows and its real target, approves what it judges harmless and within the work's charge, and declines anything else or brings it to the operator as a proposal. |
| a hand a person works in | The liaison | No one in the person's absence. It waits for them, overnight included, and the liaison brings it to them at their next exchange. In an envoy brainstorm the person is the liaison, which answers it. |
| the Mayor's own session | The liaison | The liaison, by the Mayor's rule: it reads the command and its real target, approves what it judges harmless and within the work, and declines or brings to the operator what it cannot judge. This row awaits the operator's confirmation ([The passages that change the liaison's prompt](#the-passages-that-change-the-liaisons-prompt)). |
| the liaison's own session | The Mayor, for its knowledge | No one in the operator's absence. The Mayor does not answer it. |

The answer goes through the controller's own call, which chooses the option
by its label and checks that the prompt was consumed. The Mayor's role gains
the rule in the operator's terms: it answers a prompt only in a session that
works alone, and never one in a session a person works in, whatever the
command.

The controller reads only the dialog forms its parser knows, and the plan's
spike tests it against the destructive-command prompt that stopped the hand
on 2026-11-19. Where it misses one, the quiet report below still reaches a
hand that works alone at 15 minutes, without a cause, and the miss is
reported to upstream.

### A session that is alive and quiet

A hand that works alone and has been quiet past the limit, 15 minutes, is
reported to the Mayor, as today. A hand a person works in is not reported as
quiet, since it waits for its person. Its prompt and its disappearance are
still reported.

For a pool worker, the sweep mails the Mayor for a step upstream reports
stalled, and for a stranded worker whose work the controller has not returned
by the next run.

Upstream's stall timeouts were weighed, as the liaison's first condition asks,
and are not used. They are settings of the whole city, and this city has no
longest legitimate idle period: a Mayor waits through a quiet night, and a
hand a person works in waits for the person while it holds its bead, and each
would be restarted at every interval. They exempt an attached session and one
waiting on a prompt, and a conversation over Remote Control is neither. A
timeout for one agent is requested of upstream.

### A Mayor that is itself stuck

Under the chosen reading, a Mayor that is stuck is the watch's one blind
spot, and today it is seen only from outside, after 60 minutes. The sign is
mail to the Mayor that stays unread while its session sits idle. The ladder
is the Dog's, run as a program, and each step is upstream's own command.

1. **At 2 idle minutes** the sweep nudges it, as today.
2. **At 15 minutes** with the mail still unread, the session idle for 5
   minutes or more, not attached and not waiting on a prompt, the sweep
   restarts it with `gc session reset`, once for the episode. It starts fresh,
   as it does after its own handoff, and reads its stores and its mail.
3. **At 30 minutes** with the mail still unread, the watchdog fails the
   outside check, and the operator is told.

A Mayor whose session is not running is the controller's to start. Where the
controller cannot, the watchdog sees it at its second run and fails the
outside check within about 10 minutes, as today.

**The bound.** A stuck Mayor is restarted within about 20 minutes, and the
operator hears within about 35 where the restart did not clear it. The cost is
a Mayor restarted in the middle of a long silent turn; the 5 idle minutes
guard against that, and a restart costs it one turn.

The liaison is nudged for an owed turn and never restarted by a program,
since its conversation is the operator's. A proposal it does not deliver
still reaches the operator through the watchdog after 15 minutes, as today.

### How a watcher tells

Every mail a watcher sends goes with `--notify` and one stable dedup key for
the condition: its case and what it concerns, such as a session's alias, a
check's name or a meter, with no episode's time in it. This is upstream's own
form for a watcher that detects the same condition at every run: the send is
suppressed while the earlier mail is still live in the mailbox.

The watcher looks at each run, and sends at each run where the condition
holds. An unread mail is therefore never doubled; it is already shown at each
of the recipient's prompts. A mail that has been read is closed by upstream's
own mail sweep once it is an hour old, and the next run then mails again if
the condition still stands. **A standing condition is repeated about hourly
for as long as it stands, and stops by itself when it ends.** Today the wake
makes a new key for each episode and keeps its own record of episodes, which
is why a standing condition is mailed once and never again. That record goes.

For three cases an hour is too often, and for those the wake keeps one time
for each key, which upstream's help names as the sender's part. They are
repeated every 6 hours: a check that is down; room where every line is held;
and room that only the operator can use.

A mail still counts as handled only once a nudge has followed it, as today.

### A watcher that cannot watch

Where a run cannot read what it needs, such as the controller's API, a store
or the checks' key, it ends as skipped, declared through upstream's outcome
file, and not as failed or silently passed. After three such runs in a row
the Mayor is mailed that the case is not being watched. Today such a failure
is one line on standard error.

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

A hold with a date is not counted before its date, since the date is a
considered answer; a hold without one is counted. A hold names whose decision
it is ([Holds](#holds)): the Mayor lifts its own, and brings a hold that
rests on a decision of the operator's to the liaison.

Ready work means more than the card's lines: a fix batch that is accepted and
not started counts, so that capacity is not reported idle to the operator
while accepted work waits.

A meter that has stopped is itself a stop. Readings older than two hours, or
a reader that fails, are told to the Mayor. Today they show only on the card.

### Holds

A capacity hold returns to the store's own deferral. A hold is work set aside
for a reason, not blocked by anything, to be taken up later, which is what
`bd defer` is: it takes a reason and an optional date, the deferred work
leaves the ready list, and with a date it comes back by itself. The city
already defers dated items this way.

The Mayor defers a change's epic where today it writes
`weforge.capacity.hold`. The card shows a deferred line as held with its
reason, and the sweep's room case reads the same status. A hold then has what
it lacks today: a date at which it lifts by itself.

A hold's reason opens with whose decision the hold is, the Mayor's or the
operator's. The Mayor gives a date to its own holds as it judges. It sets no
date on a hold of the operator's unless the operator gave one, since a dated
deferral lifts by itself and lifting a hold of theirs is not the Mayor's: such
a hold stays deferred until the operator lifts it through the liaison. The
notice of room names an operator's hold as theirs, and the Mayor brings it to
the liaison.

A park stays as it is. It is upstream's own blocked status, used as Gas Town
uses it for work that waits on a pull request.

### Where native gates fit

The charge asks for native gates where they fit. They fit nowhere as gates,
and the one native form that does fit is the deferral above.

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

Upstream announces a start to no one, and it emits two events: the
controller's start, and the supervisor's start with whether the previous exit
was clean, a crash or unknown. The pack gains an order on the controller's
start, by upstream's event trigger, that mails the Mayor that the city has
started and how the last run ended. Upstream dispatches orders before it
starts sessions at a boot, so the mail is waiting when the Mayor's fresh start
reads its mail.

A restart nobody planned is thereby announced. The Mayor learns of it at its
first turn, and tells the liaison where the exit was a crash or unknown. No
session is told that it was restarted. A hand does not need to know: it claims
its bead and goes on from its notes.

### The check after a boot, and who runs it

A program first, then the Mayor. The sweep's first run that falls 5 minutes or
more after the controller's start checks:

- that the Mayor and the liaison are running;
- that every hand with an assigned bead has a session;
- that no session is in quarantine or failing to start;
- that `gc doctor`'s checks of the store, the sessions and the orders pass.

It mails the Mayor one report for the boot, clean or with the names of what
failed. The Mayor closes the loop: it starts a hand that is gone again and
gives the liaison the result. The rule that no one attaches to a session
before the city reports that it has started stays in the Mayor's role.

### The doctor on a schedule

Upstream runs its doctor only when someone asks, and in Gas Town the Deacon
asks at each patrol. The pack gains an order that runs the doctor's checks
that bear on the watch every 30 minutes and mails the Mayor for a check that
fails, with one key for each check. It replaces the watchdog's own probe of
the bridge order with upstream's check that an order is firing, and it covers
every other order the same way, the wake's own among them.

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

The two wakes that fail at every boot fail because their check asks the
events' watch, which needs the city's API, and orders are dispatched before
the city is ready. As orders with upstream's event trigger they ask nothing of
the API: the controller keeps their cursor. They were made condition orders
because event orders shared a budget of 4 a tick; the city now allows 8.

The pack's other orders end as skipped, by upstream's outcome file, where they
find the city not yet ready, so that a failed order at a boot means a fault.
This is the difference between a thing that is alive and one that is ready to
be used ([Inputs](#inputs)). The request to upstream for an order that can
wait for readiness is this change's to file.

### The city's heartbeat, and who answers when it stops

The heartbeat is the supervisor's finished reconcile, which it already signals
to systemd (`cmd/gc/cmd_supervisor.go:1663`). The host's unit restarts the
supervisor when it exits with a failure, and cannot see one that hangs. It
becomes a notify unit with a watchdog interval, set above the longest
reconcile the host has shown, 10 minutes to begin with, and systemd restarts
a supervisor that stops signalling. That restart takes upstream's preserve
path, so the sessions live through it.

The unit that upstream's own install writes is a simple unit with no watchdog
(`cmd/gc/cmd_supervisor_lifecycle.go:1692`). The city's unit therefore departs
from it, though it uses upstream's own signal, and the departure is in
[the ledger](#6-the-ledger) with a request to upstream that would retire it.

A host that is down, or a city that will not come up, is answered from
outside: the watchdog's ping stops, and the outside check tells the operator
after its grace, which this design sets at 15 minutes.

## 6. The ledger

`docs/upstream/departures.md` gains two parts beside its table of departures,
so that a reader finds in one place everything in which the city differs from
upstream or adds to it.

**Departures kept,** added to the table:

| What departs | Where it lives | Reason | What retires it |
| --- | --- | --- | --- |
| The wait for an owner's merge is a record on the work and a patrol through the pack's forge program, where upstream has a `gh:pr` gate and Gas Town a reconcile for GitHub alone. | the pack | The gate reads GitHub alone, under the controller's own login, and reads nothing an owner writes; the factory reads every forge as itself and by one path. | A gate upstream that reads a forge through a city's own program and reports what is written on a proposal. |
| The supervisor's unit is a notify unit with a watchdog interval, where the unit upstream's install writes is a simple one with none. It uses the signal upstream's supervisor already sends. | the host's configuration | A supervisor that hangs is otherwise never restarted. | Upstream's install writing a notify unit with a watchdog interval. |

The entry for the Mayor's charge metadata leaves the table. Upstream's event
trigger and dedup key replace the wake's own cursors and episodes, so those
never enter it.

**What the city adds where upstream has nothing,** each with what would
retire it:

| Addition | What would retire it |
| --- | --- |
| The watchers' mail to the Mayor for what upstream records and announces to no one: a session in quarantine or failing to start, a prompt that waits, a finished build, a city's start. | Upstream emitting the quarantine event it has registered, an event for a waiting prompt, and a notice of its own. |
| The program that nudges and then restarts a stuck Mayor. | A stall timeout upstream that can be set for one agent. |
| The doctor on a schedule. | Upstream scheduling its own doctor. |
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
form; and the city runs no patrol agent. It amends ADR 0024, whose two event
orders and whose record of episodes it replaces, and cites ADR 0033 for the
ledger.

## What the operator chose

One choice in this design was the operator's. They decided it on 2026-11-20,
and the liaison recorded it on the change's brainstorm bead.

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

## What the liaison settled as envoy

The brainstorm ran with the liaison in the operator's chair. These answers are
the liaison's own, given from the operator's decisions on record and recorded
on the brainstorm's bead, and the operator can reverse each.

- **The reading of upstream:** Gas City's, with the two conditions of
  [section 3](#which-reading-of-upstream-governs).
- **The approach:** return the signals and keep the programs.
- **A prompt in the Mayor's own session** is answered by the liaison, by the
  Mayor's rule. This applies the operator's reason, that a session that works
  alone is answered by an agent in the flow, to the one such session the
  Mayor cannot answer. The liaison told the operator of it.
- **A hand with no readable charge's record** is treated as a person's and
  reported to the Mayor as a fault of its charging.
- **Room that only the operator can use** is told to the liaison every 6
  hours, and whether and when it reaches the operator is the liaison's to
  judge.
- **A hold of the operator's** is not the Mayor's to lift or to date.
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

## Requests to upstream

For the Mayor to file as the alignment reaches each, under the standing
decision on upstream filings.

| # | Request | Retires |
| --- | --- | --- |
| 1 | A readiness gate for orders at a boot. Named by native-continuity. | The orders' own skip when the city is not ready. |
| 2 | A drain of a city. Named by native-continuity. | Nothing of the city's; it would save the turn a restart costs. |
| 3 | Emit `session.quarantined`, which is registered and has no emitter, and an event for a session whose start keeps failing. | The sweep's reading of session records for them. |
| 4 | An event and a command for a session waiting on a prompt, beside the API; and, if the spike shows it, the destructive-command prompt the parser misses. | The sweep's reading of the API. |
| 5 | A stall timeout that can be set for one agent, or that exempts a named session. | The program that restarts a stuck Mayor. |
| 6 | Say why a session was started: `session.woke` carries no reason, and a session whose pane vanished is restarted with no crash event. | Nothing; it would let a watcher tell a restart from a first start. |
| 7 | Remove the nudge pollers' and the session names' lock files at a city's stop. | The one-time removal at a deploy. |
| 8 | Surface a failing read of GitHub in the gate sweep, which hides it today. | Nothing of the city's. |
| 9 | Have the supervisor's install write a notify unit with a watchdog interval, since the supervisor already sends the signal. | The ledger's entry for the unit. |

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
repository's work, so no record in weforge-commons is proposed; the plan
checks whether any of its texts describes the Mayor's charge metadata or the
wake's mail for a crash, and changes them in the same delivery.

Each part is one delivery, and each leaves the city watched.

0. **The plan's spike,** in a scratch city apart from the live one, before
   any task is written. The spec is revised from its readings, as
   native-continuity's was. It shows:
   1. that a stable dedup key suppresses a send while the earlier mail is
      live, and lets it through once the mail has aged out;
   2. that an order with the event trigger keeps its cursor across a restart
      of the controller, and what it does at its first run;
   3. whether the controller's prompt detection matches the
      destructive-command prompt;
   4. that deferring an epic leaves its children's readiness alone, and that
      the reason reads back;
   5. where a session's quarantine, rate-limit hold and start failures can be
      read;
   6. how long `gc doctor`'s chosen checks take;
   7. that the supervisor's unit starts as a notify unit, and that a
      supervisor that stops signalling is restarted on the preserve path,
      with its sessions alive after.
1. **The telling and the triggers.** Stable keys, the repeat of a standing
   condition, and a watcher that cannot watch saying so; the wake for a
   finished build on the event trigger; the new order on the controller's
   start; the crash wake's order retired.
2. **Sessions.** The sweep's cases for a session that does not come back, a
   prompt, a stalled step and a stranded worker; the hands read from their
   assignment, and the charge metadata retired from the sweep, the card, the
   strategy hook, the close and the Mayor's role; the Mayor's ladder and the
   watchdog's limit of 30 minutes; the doctor's order, and the bridge probe
   retired.
3. **Capacity.** Room told to its owner in each case, the design meter's pace
   word, a stopped meter told, and the hold as a deferral in the card, the
   sweep and the Mayor's role.
4. **The words.** The Mayor's role on announcing a restart, on the boot's
   report, on a prompt it may answer and on whose a hold is; the hand's
   prompt on a restart's announcement; the ledger's three parts; the decision
   record; the README. And the liaison's prompt, in the three passages marked
   below.
5. **The host.** The unit's watchdog, deployed, with the one-time removal of
   the old lock files at that stop.

The Mayor files the requests to upstream as the alignment reaches each.

### The passages that change the liaison's prompt

The liaison approves this spec as envoy, and never approves a change to its
own prompt, since a session that settles its own rules without review can
drift by steps that each look reasonable. These three passages of part 4 are
therefore the operator's to approve, with the finished spec:

1. **A restart's announcement.** The liaison's prompt says what the Mayor's
   mail before a restart means for it: it makes its note current and answers,
   as it does today before a delivery, and tells the operator when a
   conversation with them is under way.
2. **A prompt it is told of.** The prompt says that a mail from the watch
   about a prompt in a hand a person works in is brought to that person at
   their next exchange, and that the liaison answers no such prompt itself,
   except in an envoy brainstorm, where it is the person.
3. **A prompt in the Mayor's session.** The prompt says that the liaison
   answers it by the Mayor's rule. Whether the liaison answers such a prompt
   at all is with the operator: it is the liaison's application of their
   decision on who answers a prompt, put to them and not yet confirmed. If
   they decline it, a prompt in the Mayor's session waits for the operator,
   to whom the liaison brings it, and the table of
   [A session waiting on a prompt](#a-session-waiting-on-a-prompt) changes in
   that one row.

## What fails, and how each failure is seen

| Failure | How it is seen |
| --- | --- |
| A watcher cannot read what it needs. | Its run ends as skipped; after three in a row the Mayor is mailed that the case is not watched. |
| A watcher's mail cannot be sent. | Its run fails, so that the order's failure is on record, and the doctor's check of failing orders tells the Mayor at its next run. |
| The sweep itself stops running. | The doctor's check that an order is firing, and the watchdog, which fails the outside check when the sweep has not finished a run in 15 minutes. |
| The Mayor does not act on what it is told. | The ladder of [A Mayor that is itself stuck](#a-mayor-that-is-itself-stuck), ending at the operator. |
| The restart of a stuck Mayor fails. | The outside check at 30 minutes all the same. |
| The controller's API is down. | The sweep's prompt case is skipped and says so; every other case reads the stores and goes on. |
| The supervisor hangs. | systemd's watchdog restarts it; the sessions live through it. |
| The host or the city is down. | The outside check, after its grace. |
| The outside service is down. | Not seen by the city. It is the one link with nothing beneath it, and the operator's own to notice. |

## What the tests hold

The pack's tests hold each case of the sweep against a stand-in for `gc`, as
the wake's tests do today: who is told for each kind of session with a
prompt, the hands read from their assignment, the ladder's three steps and
its guards, and each owner of room.

Tests in a scratch city hold what rests on Gas City's behaviour: the event
orders across a restart, the repeat by dedup key, a prompt seen end to end
with a stand-in that shows the dialog, and the boot's report.

No test freezes a prompt's or a role's words, by the operator's decision of
2026-11-19. The tests of text check that a section is present and that shared
text has one source.

## Completion

The change is complete when:

- a session waiting on a prompt is told to its owner within one run, and the
  Mayor has answered one in a session that works alone;
- a hand closed under the watch is reported gone, with no charge metadata
  anywhere;
- a Mayor made to sit on unread mail is nudged, restarted and, held stuck,
  reported outside, at the bounds of
  [A Mayor that is itself stuck](#a-mayor-that-is-itself-stuck);
- a condition that stands is mailed again;
- room in each of the four cases reaches the one named;
- a boot of the city leaves no failed order and one report with the Mayor;
- a hung supervisor is restarted by systemd;
- the ledger holds its three parts, and the decision record is merged;
- the findings carried in are closed by the build or stand with a stage.

The proof of a host's restart is the next deploy that needs one. No restart
is made for the proof alone.

## Left to the Mayor

- Filing the requests to upstream, in the order the alignment reaches them.
- Gating each part's delivery by asking the liaison first and handing off
  before the pin moves, as native-continuity's practice has it.
- Carrying the three passages that change the liaison's prompt to the
  operator's approval, through the liaison.
- The one-time removal of the old lock files at the deploy's stop.
- Moving each present capacity hold to a deferral when part 3 lands, with its
  owner in its reason.

## Left to the planner and the builder

- How the sweep reaches the supervisor's API and proves itself to it.
- Which of `gc doctor`'s checks the order runs, from the spike's timing.
- Where a session's quarantine, rate-limit hold and start failures are read,
  from the spike.
- The clock for a hand that has not started, taken from the assignment
  itself.
- How the sweep reads who drives from the charge's record, and the exact form
  of a hold's reason that names its owner.
- The pace word for the design model's meter.
- The exact dedup keys, and where the wake keeps its one time for each of the
  three 6-hour cases.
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
- native-continuity's spec, for what it left here and for the restart
  practice; the ledger of departures; ADR 0024, which this design amends; ADR
  0023, 0026, 0029 and 0033.
- owner-merge's spec, for the wait the gate answer weighs.
- The restart investigation's report of 2026-11-17.
- The findings carried in: the session waiting on a permission prompt, the
  checks arriving as mail, the poller lock files.
- The pack's wake, watchdog, channel and capacity programs and the city's
  configuration, as they ran on 2026-11-20, and the city's event log.
- The reference library, for one passage, read in full: the section Health
  Checks of *Designing Distributed Systems*, second edition, by Brendan Burns
  (2024; `designingdistributedsystems2ndedition.epub`, SHA-256 `512c3444b379`,
  `OEBPS/ch02.html#id18`). It separates liveness, whether a thing should be
  restarted, from readiness, whether it can yet be used. Two points here rest
  on that distinction: an order that finds the city alive and not ready ends
  as skipped and not failed, and a session that is alive is not thereby
  working, which the controller's liveness check cannot see and the sweep's
  cases do. The catalogue's tables of contents were searched for heartbeat,
  watchdog, liveness, health check, supervision and alert fatigue; no other
  passage covers the question.
