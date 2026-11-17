# Native continuity: a session carries its work across its own end the way Gas City designs it

Date: 2026-11-17. Status: derived from upstream's source by a session working
alone, by the operator's decision of 2026-11-17, and reviewed once from outside
against that source; it awaits the operator's approval.
Home: weforge-method, with one part in the city's repository.
Slug: `native-continuity`. The first change of the arc upstream-alignment, and
a gate of the factory release.

## Intent

A session in the city can end at any moment: the host restarts, a process
crashes, a context fills, or someone asks for a fresh start. The operator
decided on 2026-11-17 that the city's sessions keep their continuity the way
upstream Gas City designs it, so that whatever session starts next takes up the
work from the stores:

- the work is carried on the hook;
- a session leaves a handoff mail to itself;
- every start of a session primes it;
- a session starts fresh, and does not depend on a resumed conversation.

The scope is the hands first, then the Mayor and the liaison.

The operator's constraint is that a departure from upstream's fundamental
architecture is not accepted easily. Where an old carve-out protected something
real, the design finds that protection inside upstream's architecture, since
the need may have been right and the method less than the best. The operator's
reason: these departures cripple Gas City's architecture in ways the city would
pay for dearly later, and fixing them will never be cheaper than now. The
standing decision that upstream is the anchor also holds: native is the
default, and each revert is reviewed first, since a rebuild can hold a part
upstream lacks.

This spec gives the four outputs the change's brief asks for, in its order:
what Gas City does at each end and start of a session; the city's departures
and what each protected; the design that brings the city into line; and the
restart practice that follows. Three choices are the operator's, and they are
gathered in [The operator's choices](#the-operators-choices).

## Terms

**Upstream** is Gas City at the version the city runs, 1.5.1, read in its
source at the tag `v1.5.1`. A citation such as `cmd/gc/cmd_handoff.go:393` is
a path and line in that source. **Gas Town** is upstream's own example pack,
`gastown` in the gascity-packs repository, at the commit the city pins.

**A manual session** is upstream's name for a session someone creates with
`gc session new`. Upstream keeps it running until it is closed. Every hand is
one.

**A named session** is a session a pack declares by name. In `always` mode
upstream keeps it running. The Mayor and the liaison are named sessions in
`always` mode.

**The wake mode** of an agent says what a start after a stop reuses.
`resume`, the default, starts the provider again in the same conversation.
`fresh` starts a new conversation at every start.

**The hook** is where a session's work hangs: the beads assigned to the
session. `gc hook` lists them, and `gc hook --claim` takes the first one.

**A handoff mail** is a mail a session sends to itself for the session that
starts in its place.

**Priming** is giving a session its prompt and the context Gas City adds to
it at a start.

**A hand's alias** is the name its mail and its beads use:
`<rig>/weforge-method.<slug>` in a rig and `weforge-method.<slug>` at the city.

## 1. What Gas City does at each end and start of a session

The city runs four kinds of session. Upstream sees two.

| The city's session | What upstream sees | Wake mode today |
| --- | --- | --- |
| A hand charged by mail | a manual session of the pack's `hand` agent | `resume`, by default |
| A hand a person works in | the same | `resume`, by default |
| The Mayor | a named session, `always` | `resume`, by default |
| The liaison | a named session, `always` | `resume`, by default |

The two kinds of hand are one kind of session to upstream. They differ in who
drives the work after the start, which no mechanism of upstream's reads.

### The mechanisms

**Where the prompt comes from.** At a first start, Gas City renders the agent's
prompt and passes it to the provider as a command-line argument, with a new
conversation id (`cmd/gc/prompt_delivery.go:151-197`,
`cmd/gc/session_reconciler.go:7144-7158`). At a start that resumes a
conversation, it passes no prompt on the command line and types the whole
prompt into the pane in front of the start nudge
(`cmd/gc/session_lifecycle_parallel.go:1202-1213` and `:1806-1811`). Upstream's
documentation states this as intended behaviour: Gas City puts the prompt at
the front of the nudge "on a start that resumes an existing conversation"
(`docs/reference/exec-session-provider.md:238-246`).

**The three hooks.** Gas City gives every Claude session one settings file with
three hooks (`internal/hooks/config/claude.json`):

- *At a session's start,* `gc prime --hook`. The hook is bound to the provider's
  `startup` source alone, and upstream rewrites an empty matcher to `startup`
  on purpose (`internal/hooks/hooks.go:1539-1546`). It does not print the
  prompt again when the prompt was already delivered
  (`cmd/gc/cmd_prime.go:613-621`). It adds the session's current work, when a
  bead in progress is assigned to the session; any handoff mail a compaction
  left; and the session's other unread mail, which it leaves unread
  (`cmd/gc/prime_auto_handoff_inject.go:25-46`). It also starts the session's
  nudge poller.
- *Before a compaction,* `gc handoff --auto "context cycle"`. It sends the
  session a mail titled `context cycle` and restarts nothing
  (`cmd/gc/cmd_handoff.go:324-338`). The mail is delivered into the session's
  next prompt and archived as it is delivered.
- *At each prompt,* `gc nudge drain --inject` and `gc mail check --inject`. The
  first delivers the nudges queued for the session, a clock line, the context
  advisory, and the same reminder of the session's current work
  (`cmd/gc/cmd_nudge.go:730-733`). The second shows up to three unread mails
  and leaves ordinary mail unread, so it shows them again until the session
  marks them read.

**The work on the hook.** A session's default work query has three tiers, in
this order: work in progress that is assigned to the session, ready work that
is assigned to it, and unassigned work routed to its agent
(`docs/reference/config.md:115`). Upstream names the first tier crash recovery.
The query matches the session's id, its session name and its alias, so a bead
assigned to a hand's alias is found by any later session with that alias.
`gc hook --claim` takes up a bead already in progress and assigned to the
session before anything else, then a ready bead assigned to it, then routed
work. A session in a rig searches the rig's store first and the city's store
after it (`cmd/gc/hook_cross_store.go:85-124`).

Assigned work also holds a session in place. A session with open assigned work
is wanted awake (`cmd/gc/compute_awake_set.go:316-368`), is not put to sleep
for idleness, and is not restarted for a configuration change while that work
is open. Closing a session releases its work: the assignee is cleared and a
bead in progress returns to open. The core pack's orphan sweep resets a bead
in progress only when its assignee matches no session that is still open, and
a sleeping session is still open
(`internal/bootstrap/packs/core/assets/scripts/orphan-sweep.sh:145-195`).

**The handoff.** `gc handoff "<subject>" "<body>"` sends the session a mail
and, for a session the controller keeps running, asks for a restart
(`cmd/gc/cmd_handoff.go:265-321`). A manual session and a named session in
`always` mode are both restarted, and the restart is always a new conversation
whatever the wake mode, because the request also resets the conversation. A
named session in `on_demand` mode is the one kind upstream calls user-attended:
it gets the mail and no restart. `gc runtime request-restart` is the same
restart without the mail.

**A stop of the city.** Upstream has two ways to stop.

- *The preserve path.* Upstream's own generated systemd unit stops the
  supervisor with a signal to its main process alone and sets preserve mode
  (`cmd/gc/cmd_supervisor_lifecycle.go:1697-1709`). In that mode the supervisor
  exits without marking, interrupting or stopping any session, and it leaves
  the store's server running (`cmd/gc/city_runtime.go:4161-4178`). The mode is
  made for restarts of the service, after which the panes are found again. On a
  host restart the panes die with the host.
- *The destructive path.* `gc stop`, and a stop asked for over the supervisor's
  socket, mark each active session `city-stop`, send it an interrupt, wait
  `shutdown_timeout`, five seconds by default, kill what is left, and stop the
  store's server (`cmd/gc/cmd_stop.go:475-500`, `cmd/gc/controller.go:1057-1103`).
  Nothing is sent to a session beforehand to let it save anything.

**A session whose process is gone.** When the controller finds a session
without its process and without a deliberate reason, it marks the session
`runtime-missing`. For every session except a named session in `always` mode
it also clears the conversation id, so that the next start is a new
conversation (`cmd/gc/session_reconcile.go:1018-1033`). After a `city-stop`
nothing is cleared (`internal/session/lifecycle_projection.go:851-866`).

**A fresh wake.** With `wake_mode = "fresh"`, every start clears the
conversation id first (`cmd/gc/session_wake.go:64`,
`internal/session/lifecycle_transition.go:239-242`). The start is then shaped
exactly as a first start: a new conversation id, the whole prompt on the
command line, and the start hook.

### What happens, by kind of end and start

The first two columns are the city as it runs today. The third is any session
whose agent sets `wake_mode = "fresh"`.

| End or start | A hand (manual, resume) | The Mayor or the liaison (named, always, resume) | Any session, fresh |
| --- | --- | --- | --- |
| First start | New conversation. The prompt is a command-line argument. The start hook adds current work and unread mail. | The same. | The same. |
| A start that resumes | The old conversation, with the whole prompt typed in again as a turn. No start hook, since the provider's source is `resume`. | The same. | Never happens. |
| Compaction | Upstream mails `context cycle` and restarts nothing. The city's settings exclude hands from this hook, so a hand gets no mail. | The mail arrives in the next prompt. The prompt is not given again. | As the session's hooks say; the wake mode changes nothing. |
| The provider's own clear | Nothing runs: the start hook is bound to `startup`, and the prompt, which was the first message, is gone. | The same. | The same. |
| The controller restarts, panes alive | The panes are adopted as they are. Nothing is delivered. | The same. | The same. |
| A destructive stop, then a start | Started again by itself, resuming, with the prompt typed in again. | The same. | A new conversation, shaped as a first start. |
| The host restarts (the preserve path) | Started again by itself in a new conversation, shaped as a first start. | Started again resuming the old conversation, with the prompt typed in again. | A new conversation, shaped as a first start. |
| The provider's process dies | As a host restart. | As a host restart, unless it died between 30 seconds and 5 minutes after its last start, which clears the conversation. | A new conversation. |
| `gc handoff`, or `gc runtime request-restart` | A new conversation, with the handoff mail unread at the start. | The same. | The same. |
| The agent's launch configuration changes | Restarted when not attached, not waiting on an interaction, and holding no open assigned work; it resumes, with the prompt typed in again. | Restarted when also quiet for 2 minutes; it resumes, with the prompt typed in again. | The same conditions; a new conversation. |
| Idle | Never slept: the city sets no idle policy, and upstream's default is none. | Never slept. | The same. |

Four facts in this table matter most to the design.

1. **A hand already starts fresh after a host restart or a crash.** Upstream
   resets a manual session's conversation whenever its process vanishes. The
   city saw it on 2026-11-16, when five hands came back in new conversations
   saying they were waiting for a charge. Their work was lost to them only
   because the charge lived in the conversation that was gone.
2. **Upstream tells a session its work, when the work is assigned to it.** The
   start hook and the prompt hook both name the bead in progress, and
   `gc hook --claim` returns it. Nothing tells a restarted hand which bead is
   its own today, because no bead is assigned to a hand.
3. **A resumed conversation is given its whole prompt again as a turn.** This
   is upstream's documented behaviour for `resume`. It is the cause of the
   re-sent start prompt that the liaison took for the operator on 2026-11-17.
   A fresh wake never takes that path.
4. **After a clear, nothing restores the prompt.** Gas Town's prompts open with
   a line telling the agent to run `gc prime` "after compaction, clear, or new
   session". After a clear that line is gone with the rest. A clear is
   therefore not a way to begin again; a handoff or a requested restart is.

### What Gas Town does with these mechanisms

Gas Town is upstream's own worked example of continuity, and the design below
follows it. All seven of its agents set `wake_mode = "fresh"`, its Mayor
included. Each prompt opens with the recovery line quoted above. Its Mayor and
its crew, the workers a person works with, begin every start the same way: run
`gc hook --claim --json`, execute what it returns, read the inbox, and
otherwise wait for the person. They end a long context with `gc handoff`. Its
crew's prompt states the division this design adopts: the work on the hook is
what the session is doing and survives a restart, and the handoff mail is the
session's notes to itself.

## 2. The city's departures, and what each protected

Each entry gives the departure, what it protected according to the record of
the change that made it, and where that protection lives in upstream. The
hands' carve-outs came from workers-hands, the second change of the city
upgrade, whose design record is in the private member and is described here in
general terms.

**The hands are excluded from the compaction handoff.** The city's settings
file skips `gc handoff --auto` for the hand's template. The record's reason
was that this hook mails and restarts the session before a compaction, while a
person's session should compact in place. The reading was mistaken for this
version: with `--auto` the command restarts nothing. The restart it feared was
an earlier defect of upstream's, which upstream fixed and patches out of old
settings files (`internal/hooks/hooks.go:1676-1682`). The protection, a hand
that is not restarted under a person at a compaction, is upstream's own
behaviour. The carve-out's cost is that a hand is never told its context was
compacted.

**The hands are excluded from the nudge drain.** The settings file also skips
`gc nudge drain --inject` for hands. The record called this hook a drain
nudge, and reasoned that a person's session is never nudged to drain. The
command does something else: it drains the session's queue of nudges into the
prompt, and adds the clock, the context advisory and the reminder of the
session's current work. It asks no session to drain. Nothing was protected.
The cost is that a hand's queued nudges reach it only when the poller types
them into the pane, and that a hand gets no context advisory and no reminder
of its work.

**The hand's prompt forbids the hook and waits for a first message.** The
prompt tells a hand to do nothing until its charge arrives as its first
message, to claim nothing, never to run `gc hook`, and never to acknowledge a
drain or request a restart. The record gives two protections, and both are
real.

- A person's session must not become a pool worker, which claims routed work
  and drains. In upstream this protection needs no prohibition. `gc hook
  --claim` gives a session only what is assigned to it or routed to its own
  agent, and nothing is routed to the hand agent. A session drains only when
  it acknowledges a drain, which the claim does only when asked with
  `--drain-ack`.
- A hand must start lean. The spike for workers-hands saw a new session act on
  the names in its skill listing before its charge arrived. In upstream this
  protection is the start protocol itself: a session that is told to do one
  thing first, claim its hook, does that one thing. Gas Town's crew starts
  this way.

The cost of the prohibition is the first fact of the table above: the charge
lives in the conversation, so a hand that starts again has nothing.

**The Mayor records a charge as metadata, not as an assignment.** Before
mailing a hand its charge, the Mayor writes the hand's alias and the time on
the bead as `weforge.charge.hand` and `weforge.charge.at`, and the wake's
sweep reads them to report a hand that has not started, is quiet or is gone.
This is a second record of what upstream records as the bead's assignee. It
protected the Mayor's knowledge of which hand holds which work. That knowledge
is native-watch's subject, so this change adds the assignment and leaves the
metadata for that review.

**The Mayor and the liaison resume their conversations.** Neither agent sets a
wake mode, so both resume. This is upstream's default and not a departure from
Gas City. It is a departure from Gas Town's practice and from the direction
the operator decided. What it protected is the conversation itself across a
restart. The restart investigation advised keeping it for that reason. Read
against each session's own rules, less depends on it than that advice
supposed:

- The Mayor's rule is to keep no state of its own about a change's position
  and to begin every start from the stores and its handoff note. It already
  hands off to a new conversation about twice a day. Nothing it needs is in
  the resumed conversation.
- The liaison's rule is that nothing that matters lives only in its
  conversation. Decisions go on their beads when they are made, and what it
  learns goes in the notebook in the turn it learns it. One thing is kept only
  by an act the operator calls: the threads in motion, which the leave-note
  carries.

**The Mayor's prompt carries two Mayors.** The city's prompt for the Mayor is
a copy of the prompt `gc init` scaffolds, with the city's section and the
pack's role appended, and the copy is made again at every pin bump. The copy
tells the Mayor to add agents and sling beads in Gas City's general way, and
describes a handoff of its own, beside a role that says otherwise. Copying
protected nothing upstream asks for: the scaffolded prompt belongs to the city
from the moment it is written, and upstream never updates it.

**The settings file was changed in place.** The two exclusions were written
into `.gc/settings.json`, a file Gas City generates and the city's repository
ignores. A repair by `gc doctor` could drop them, and only a note in the
city's README would restore them. Upstream's place for a city's own Claude
settings is `<city>/.claude/settings.json`, which it merges into the generated
file (`internal/hooks/hooks.go:447-460`).

Three things in the record are not departures, and are listed so that they are
not taken for ones.

- *Priming only at the `startup` source.* The city's matcher is upstream's own
  for Claude. Priming at every start, in upstream, means that every start is a
  first start, which the fresh wake mode gives.
- *The hand declares no idle timeout.* Upstream keeps a manual session until
  it is closed, and sleeps none by default.
- *The liaison's note is a plain mail and its fresh start is a separate
  command.* These are the two halves upstream's `gc handoff` joins, kept apart
  for a reason given in the ledger below.

## 3. The design

One sentence governs it: **every start of every session is a first start, and
what a session needs at a start is in the stores.** Work is on the hook, notes
are in mail, the prompt is given whole, and no session is started by resuming.

### The hands

**Every hand starts fresh.** The hand's agent sets `wake_mode = "fresh"`. A
hand already starts in a new conversation after a host restart, a crash or a
handoff; the setting makes the remaining cases the same, which are a
destructive stop, a restart for changed configuration and a killed session. A
hand is then never given its prompt as a typed turn.

**A hand runs upstream's three hooks unchanged.** The two exclusions leave the
city's settings file, which then holds what Gas City generates and nothing of
the city's. A hand is told of a compaction by the `context cycle` mail, gets
its queued nudges and the context advisory in its prompts, and is reminded of
its work.

**The charge is on the hook.** Whoever charges a hand does two things before
the hand is told anything:

1. writes the charge's record on the bead the work belongs to, as a comment:
   where the charge is, as a path or as its text, and whether the hand works
   alone or a person works with it;
2. assigns the bead to the hand's alias, with `gc bd update <bead> --assignee
   <alias>` in the bead's scope.

The bead is the one the work already has: a phase bead for a brainstorm or a
plan, the task for a quick fix or a deploy. Upstream's `gc sling` cannot do
the second step, because its target is an agent and not one session; the
assignment by `bd update` is the form its work query reads. For a hand that
works alone, the Mayor then mails it with `--notify` as today, and the mail
only opens the hand's turn. For a hand a person works in, no mail is sent.

**Every start of a hand is the same.** The hand's prompt replaces waiting for
a first message with upstream's start protocol:

1. Run `gc hook --claim --json`. It does nothing else first: it loads no
   skill, lists nothing and reads nothing.
2. If the claim returns a bead, read the bead and its comments whole. They
   name the charge and hold the notes of whatever session worked before.
   - Where the charge's record says the hand works alone, read what the charge
     names, whole, and work on from the last note.
   - Where it says a person works with the hand, say in one line what the hand
     holds and wait for the person. The person chooses the model and the
     moment, and the reading waits for them.
3. If the claim returns no work, answer in one line that the hand is waiting
   for its charge. A charge that then arrives as a message and names a bead is
   put on the hook by the hand itself, with the same assignment, before the
   work starts. A charge that names no bead carries nothing across an end, and
   the hand says so once.

The claim sets the bead in progress, so the prompt's separate instruction to
do that goes. The hand still leaves the bead's close to whoever the loop names.

**What a hand keeps, and where.** The prompt keeps its rule that a hand writes
on its bead where the work stands at each step it finishes. That rule is the
whole of a hand's continuity across an end nobody called: the next session
claims the same bead and begins from those notes. Two things are added from
upstream's practice.

- *After a compaction.* When a mail titled `context cycle` arrives, the hand
  runs `gc prime` to read its prompt again, and reads its bead's notes again.
- *A fresh start on purpose.* When a context is long, or the person asks for a
  fresh start, the hand writes its note on the bead and runs `gc handoff
  "HANDOFF: <where it stands>"`. The next hand starts with the bead on its
  hook and the mail unread. The prompt's prohibition on requesting a restart
  goes; the prohibitions on acknowledging a drain, on running a formula and on
  mailing `human` stay.

A hand never uses the provider's own clear, since a cleared conversation keeps
nothing of the prompt and no hook restores it.

**The work holds the hand in place.** With its bead assigned, a hand is wanted
awake by upstream for as long as the work is open, and is not restarted for a
configuration change in the middle of it. Closing a hand releases the bead, so
`gc weforge-method close hand` needs no step of its own for that.

**Every hand starts named and in Remote Control by its slug.** A hand the
operator works in is reached today only from a terminal, or after the Mayor
types the command into its pane, and that would have to be done again at
every fresh start. Gas City passes an agent the same arguments for every
session, so a name that differs by session cannot be an argument in the
agent's manifest. The design uses the form upstream documents for this, a
launcher named as the agent's start command
(`docs/guides/configuring-an-agent.md:68-82`). The pack gains one small
launcher that starts the provider with `--name` and `--remote-control` set to
the slug it reads from the session's alias, and passes everything else
through. The Mayor's and the liaison's fixed names stay as arguments, as they
are. With the charge on the hook, the operator needs no line to paste: they
open the session by its slug on the phone, switch the model if they wish, and
speak.

### The Mayor

**The Mayor starts fresh.** The Mayor's agent in the city sets `wake_mode =
"fresh"`. After a host restart or a crash the Mayor then starts as it does
after its own handoff: its whole prompt on the command line, and its unread
mail, a handoff note included, added by the start hook. It is not given its
prompt as a pasted turn.

**Its start and its handoff are upstream's.** The Mayor's role already says
that every start is the same: read the stores, read the note, give the
briefing. One step is added at the front, as upstream's Mayor has it: run `gc
hook --claim --json`, so that work someone slings to the Mayor in upstream's
way is found. The role's handoff stays `gc handoff`, taken at a seam, with
whatever is not yet a record made one first. The line about the `context
cycle` mail is added as for a hand.

**The Mayor charges a hand through the hook.** The role's passage on hands
gains the two steps of [The charge is on the hook](#the-hands). The charge's
metadata stays as it is until native-watch's review.

**The city's prompt for the Mayor is one Mayor.** The city's prompt keeps its
charter line, a short frame, the city's own section and the pack's role. Of
the scaffolded copy it keeps the command reference the role does not give:
the skills that hold the command reference, and the warnings against inventing
commands. It drops the scaffold's general way of working and its handoff
passage, which the role states for this city. It stops being copied again at a
pin bump. It says in one sentence that the `gc.mayor` skill describes Gas
City's own planning flow, that this city plans by the role, and that the Mayor
does not load the skill. Whether the city should plan by that skill's flow
instead is native-pipeline's review, and a finding carries it there.

### The liaison

**The liaison starts fresh.** The liaison's agent in the pack sets `wake_mode
= "fresh"`. A liaison that starts after a host restart begins as one does
after the operator's fresh start: its whole prompt, then the notebook's index,
then its unread mail from itself, then it waits for the operator.

**Its continuity is already upstream's shape.** The leave-note is a handoff
mail to self. The fresh start is `gc runtime request-restart`. The three
standing duties put decisions and learning in the stores when they happen. The
prompt already tells the liaison what a `context cycle` mail means. Two
sentences of its prompt change: the one that says a conversation ends at a
fresh start or a crash gains the host's restart and a changed configuration,
and the start's passage says that every start is a first start. The
operator's two commands and the notebook do not change.

**What a restart now costs the operator.** A liaison's conversation ends
whenever its session is restarted, where today it is resumed. That happens at
a host restart, at a crash, and when a delivery changes the liaison's launch
configuration while the liaison has been quiet for 2 minutes. The new liaison
has the stores, the notebook, and the last note the operator called for. It
does not have the threads that were in motion since that note. This is the
cost of the decided direction, and the first of the operator's choices below
puts it to them plainly.

### What the Mayor's and the liaison's sessions do not use

Neither standing session carries work on a hook of its own in WeForge's way of
working: the Mayor reads every change's position from the stores, and the
liaison files no work. Their continuity is the stores, the note in mail and
priming. The Mayor's hook check costs one command at a start and makes
upstream's `gc sling mayor` work as an upstream user expects.

### The ledger of departures

Clean City asks for one place that lists every departure from upstream the
city keeps, each with its recorded reason. This design starts it as
`docs/upstream/departures.md` in weforge-method, beside the contributions
prepared for upstream, since a departure often leaves when upstream takes the
matching request. Each entry says what departs, where it lives (the pack or
WeForge's city), the reason, and what would retire it. The first entries:

| Departure kept | Reason | What retires it |
| --- | --- | --- |
| A hand a person works in claims its hook and then waits for the person, where Gas Town's rule is to execute what the hook holds at once. | The person chooses the model and the moment, and a brainstorm is the person's conversation. A hand that works alone follows Gas Town's rule. | Nothing foreseen; it is a difference of role. |
| The liaison's note is a plain mail sent with `gc mail send`, and its fresh start is a separate command, where upstream's `gc handoff` does both at once. | When a conversation is left and when it ends are the operator's to choose, apart. `gc handoff` would end the conversation as the note is written, and the mail its `--auto` form sends is archived at its first delivery, so it would not stand for a later start. | An upstream handoff that writes a standing note without a restart. |
| The hand's launcher, a start command that names the session by its slug and starts Remote Control. | Gas City gives an agent one argument list for all its sessions. | Upstream expanding an agent's arguments for each session. |
| The Mayor's record of a charge as bead metadata, beside the assignment. | The wake's sweep reads it. | native-watch's review, which keeps or retires it. |

The other three designs of the arc add to the same file.

### The record of this decision

The change adds an architecture decision record to weforge-method: a
session's continuity is Gas City's, with work on the hook, a note in mail,
priming at every start and fresh starts, and a departure is listed in the
ledger with its reason. It supersedes nothing; it amends the sentence of the
record on the hand that says the charge arrives as the first message.

## 4. The restart practice

**No socket stop is needed, and the held test is not run.** The restart
investigation proposed that a deploy stop the city over the supervisor's
socket before the host restarts, so that sessions are marked `city-stop` and
resume their conversations at boot. Under this design no session resumes, so
the mark has nothing to give. For a session with `wake_mode = "fresh"`, a
`city-stop` end and a `runtime-missing` end lead to the same start: a new
conversation, the prompt on the command line, and the start hook. The
differences that remain are bookkeeping inside Gas City and reach no session.
The destructive path would also interrupt every session's turn, stop the
store's server, and take the supervisor out of the service manager's hands,
which the investigation itself left as an open risk for the next boot. The
test the operator held, which was to show that a hand keeps its conversation
after a socket stop, would answer a question the city no longer asks.

**The deploy practice stays as it is.** A deploy that restarts the host runs
from a workstation and lets the host shut down. The supervisor's unit is
upstream's own and takes upstream's preserve path.

**What a restart costs after this design.** Each session loses the turn it was
in. A hand that works alone starts again by itself, claims its bead and goes
on from its last note, so the loss is bounded by one step. A hand a person
works in starts again, says what it holds and waits. The Mayor starts from the
stores, gives its briefing, and has its handoff note if it wrote one. The
liaison starts from the notebook and its last note.

**Before a restart.** Nothing has to be done for continuity. A quiet moment is
still better than a busy one, because a turn in flight is lost. The Mayor,
which orchestrates the restart and ends in it, hands off first, as its role
already says. Announcing a restart to the sessions and to the operator is
native-watch's.

**After a restart.** No one attaches to a session until the city reports that
it has started. A pane started by an attach before the controller's start wave
is started outside the controller: it gets no prompt and the wake mode is not
applied, as the city saw at 17:35Z on 2026-11-17. The check after boot, and
whoever runs it, are native-watch's.

**What this practice does not cover.** Three matters met here belong
elsewhere, and each is filed as a finding. Gas City closes a pool worker's
session at boot and starts a new one for its work, which is native-pipeline's
and native-watch's. The wake orders fail at boot because orders are dispatched
before sessions are reconciled, which is native-watch's. The store's server is
killed at a host's shutdown under upstream's unit; it came back clean at all
three of the day's boots, and the finding is parked with that evidence.

## The operator's choices

Each choice is given as positions with their trade-offs and a recommendation.
Everything else in this spec was settled by the session that wrote it, with
the reason beside it.

### 1. Does the liaison start fresh, as decided, now that the cost is plain?

The decision of 2026-11-17 listed the standing sessions' resumed conversations
among the city's departures from upstream. By the source, resuming is Gas
City's default and what its tutorial's always-on Mayor does; starting fresh is
Gas Town's practice for every agent. Both are native. The Mayor's case is not
in doubt, since it already begins every start from the stores. The liaison's
case has a cost only the operator can weigh.

- **Fresh, as decided.** One start path for every session, which is exercised
  at every start and so is known to work. No re-sent prompt. The liaison's
  conversation ends at each host restart, crash, and delivery that changes its
  launch configuration, and the threads in motion since the last leave-note
  are not carried. The pack ships this liaison to other people's cities, where
  the same holds.
- **Resume, for the liaison alone.** The conversation survives a host restart
  and a delivery. The prompt is typed in again at each such start, so the
  prompt must say that a prompt arriving mid-conversation is the city's and
  not the operator's. Two start paths exist, and the fresh one is exercised
  only by the operator's own command and by a crash, so a gap in what the
  stores carry stays hidden until the day the resume fails.

Recommendation: **fresh, as decided.** A session whose stores carry everything
loses little at a restart, and a session that is resumed never proves that
they do. The cost is real but bounded, and the operator already has the
command that bounds it, the leave-note.

### 2. Does every hand appear in Remote Control, or only a hand a person works in?

- **Every hand.** One rule and one launcher. The operator's phone lists each
  running hand by its slug, those working alone included, and the operator
  can look in on any of them.
- **Only a hand a person works in.** The phone lists only the sessions the
  operator is meant to talk with. The hand command gains a flag, the launcher
  must be told of it, and Gas City has no per-session setting to carry it, so
  it costs a second piece of glue.

Recommendation: **every hand.** It is the smaller mechanism, and a hand that
works alone is few and short-lived.

### 3. Is the restart investigation closed with its test unrun?

The operator decided on 2026-11-17 to test the socket stop first and then
adopt it, and later the same day held the test until this design said whether
a socket stop is needed. This design says it is not.

- **Close it unrun.** The host is not restarted to answer a question the city
  has dropped. The investigation's other recommendations go where this spec
  places them.
- **Run it anyway.** The city learns whether upstream's destructive stop
  leaves the unit able to boot, which no one needs unless the city later
  adopts that stop.

Recommendation: **close it unrun.**

## Where this spec corrects its inputs

The brief asked for dissent where a decision or the handover has an objective
problem. Four points, each with its evidence in the sections above.

- **Priming only at the first start is not a city departure.** The decision's
  record and the handover list it as one. The matcher is upstream's own for
  Claude, and upstream enforces it.
- **Resuming is not a departure from Gas City.** It is the default. The
  direction to start fresh stands on its own merits and on Gas Town's
  practice, and this spec follows it.
- **The two kinds of hand are not two kinds of session.** The handover
  proposed that a hand a person works in may fit upstream's user-attended
  case. That case is a named session in `on_demand` mode, which a pack
  declares by name; a hand is made for each change and cannot be one. Both
  hands are manual sessions, both fit the hook, and they differ only in the
  line of the charge's record that says who drives.
- **The two hook exclusions protected nothing in this version.** Both rested
  on a reading of the hooks' names. The needs behind them were real and are
  met by upstream as it is.

The handover's two other proposals hold: the shutdown path that saves nothing
is enough, and the boundary with native-watch is as it drew it. This change is
how a session carries itself across an end and takes its work up again;
native-watch is who notices a stop, announces a restart and recovers what a
stop cut off.

## Requests to upstream

For the Mayor to file as the alignment reaches each, under the standing
decision on upstream filings. The restart investigation named five; their
state under this design comes first.

| Request | State |
| --- | --- |
| Take the destructive path on a system shutdown. | Withdrawn. This design does not need it. |
| Tell a host restart from a crash when a vanished session's conversation is reset. | Withdrawn. No session of the city's resumes. |
| On a start that resumes, do not type the whole prompt in again, or mark it as the city's. The code sends it, the documentation says so, and a test's comment says it is not sent (`cmd/gc/session_reconciler_relaunch_preparedstart_test.go:58-66`). | To file, at low priority: the city no longer resumes, and other cities do. |
| A readiness gate for orders at boot. | native-watch's. |
| A city-wide drain. | native-watch's. |
| After the provider's clear or a compaction, give the session its prompt again. The start hook is bound to `startup`, so nothing restores a prompt the provider discarded, and the recovery line in Gas Town's prompts cannot survive a clear. | To file. |
| An attach to a session that is not running starts it by the resume path, with no prompt and without the agent's wake mode (`internal/session/chat.go:533-670`). | To file, with the observation of 2026-11-17. |
| Let `gc sling` take one session, by its alias, as its target, assigning the bead and nudging the session. Today an assignment to a manual session takes `bd update`. | To file. |
| Expand an agent's arguments for each session, as `work_dir` is expanded, so that a session's name needs no launcher. | To file. Retires the hand's launcher. |
| The pool worker's prompt says `gc runtime request-restart` blocks until the restart; the command's help says it returns at once. | To file, as a correction to the text. |

## Findings met, and their triage

Each is filed in its scope with a stage.

| Finding | Scope | Stage and place |
| --- | --- | --- |
| The Mayor's prompt carries two Mayors. | the city | Accepted, in this change's build: the prompt half. |
| The `gc.mayor` skill and the pack's role are two planning flows, and the review of which is upstream's has not been made. | the city | Waiting, for native-pipeline. New. |
| A resumed standing session gets its start prompt again. | weforge-method | Accepted, in this change's build: fresh starts remove it. |
| A hand the operator works in starts without Remote Control. | weforge-method | Accepted, in this change's build. |
| The restart investigation and its held test. | the city | Waiting on the operator's third choice. |
| The Mayor's charge metadata is a second record of the assignment. | weforge-method | Waiting, for native-watch. New. |
| No agent of the city sets a wake mode, the pool's workers included, where every Gas Town agent starts fresh. | the city | Waiting, for native-pipeline. New. |
| The hand command makes the worktree that upstream's `pre_start` could make. | weforge-method | Waiting, for native-pipeline's review of whether it is a rebuild. New. |
| The store's server is killed at a host's shutdown under upstream's unit. | the city | Parked: it came back clean at all three boots of 2026-11-17. New. |

## Parts, in order

The hands come first, then the standing sessions, as the operator ordered the
scope.

1. **weforge-method, the hands.** The hand's manifest, with the fresh wake
   mode and the launcher as its start command; the launcher and its tests; the
   hand's prompt and its tests; the Mayor's role on charging a hand through
   the hook; the handover skill, which no longer gives a line to paste; the
   ledger; the decision record; and the pack's documents that describe how a
   hand gets its charge.
2. **weforge-method, the standing sessions.** The liaison's manifest and the
   two sentences of its prompt; the Mayor's role on its start and on the
   `context cycle` mail.
3. **The city.** The Mayor's wake mode; the Mayor's prompt as one Mayor; the
   two exclusions removed from the settings file, and the README's record of
   them removed; the Sessions section of the city's instructions; the pin.
   Any step that touches the Mayor's or the liaison's running session is a
   task the Mayor orchestrates at a seam, since the change of wake mode is
   itself a change of launch configuration and restarts both.

A deploy, where one is needed, is a task of its own.

### What the plan proves first, in a scratch city

The design rests on the source, and five behaviours were read and not run.
The plan opens with a spike in a scratch city that runs each, and a behaviour
that differs returns to this spec before any part is built.

1. A manual session with `wake_mode = "fresh"` whose pane is killed starts
   again by itself in a new conversation with its prompt on the command line.
2. A bead in the city's scope, assigned to a rig hand's alias, is returned by
   `gc hook --claim --json` in that hand; a sleeping hand's bead survives the
   orphan sweep; and closing the hand releases the bead.
3. A hand under the unchanged hooks gets the `context cycle` mail at a
   compaction and is not restarted.
4. The launcher as a start command receives Gas City's own arguments and the
   prompt, sees the session's alias, and the session appears in Remote Control
   under its slug.
5. A named session in `always` mode with `wake_mode = "fresh"` starts in a new
   conversation after a killed pane, a requested restart and a changed launch
   configuration, with its prompt on the command line and its handoff mail
   added at the start. The spike also records which of a delivery's changes
   alter a standing session's launch configuration.

## Completion

The change is complete when:

- a hand charged through the hook, whose pane is then killed, starts again by
  itself, claims its bead and goes on from its last note, with no one telling
  it anything;
- a hand a person works in appears in Remote Control under its slug at its
  start and again after a restart, says what it holds, and waits;
- the city's settings file is what Gas City generates, with no exclusion;
- after a restart of the host, the Mayor and the liaison each begin in a new
  conversation with the whole prompt, neither is given its prompt as a turn,
  the Mayor gives its briefing, and the liaison takes up its note;
- the Mayor's prompt in the city states one Mayor;
- the ledger exists with its first entries, and the decision record is merged;
- the folded findings are closed by the build, and the new ones stand in
  their scopes with their stages.

The proof of the host's restart is the next deploy that needs one. No restart
is made for the proof alone.

## Left to the Mayor

- When the standing sessions change over, and the seam for it.
- Filing the requests to upstream, in the order the alignment reaches them.
- Whether the charge's mail to a hand that works alone stays a mail or becomes
  a nudge, once the charge is on the bead.

## Left to the planner and the builder

- The prompts' exact words, within the start protocol above, and their tests.
- The launcher's form, and how it finds the slug in the alias.
- Whether the Mayor's wake mode is set in an agent manifest in the city or as
  a patch in `city.toml`.
- The decision record's number and title, and the ledger's exact columns.
- Which of weforge-commons' texts describe a hand's charge as a first message,
  and their change in the same delivery.

## Inputs

- The change's brief and the liaison's handover of 2026-11-17, and the
  operator's decisions of that day on the release's record and on the restart
  investigation.
- The restart investigation's report of 2026-11-17.
- Gas City's source at `v1.5.1`: the hooks, `gc prime`, `gc handoff`, `gc
  hook`, the session reconciler, the stop paths, and its documentation.
- The Gas Town pack and the core pack at the commits the city pins.
- The record of workers-hands, the change that made the hands' carve-outs,
  and the specs of loop-in-city and liaison-agent, which hold the Mayor's and
  the liaison's handoffs.
- The city's settings file, its pack and city manifests, and its prompts, as
  they ran on 2026-11-17.
