# Native continuity: a session carries its work across its own end the way Gas City designs it

Date: 2026-11-17, revised 2026-11-18. Status: approved by the operator on
2026-11-18, subject to revisions that this text holds, after the liaison's
check of it against the brainstorming skill's design method and an outside
review the operator brought. The liaison checked this text against the list
of revisions and approved it as the operator's on 2026-11-18 at 00:43Z. The
liaison checks this text against the plan's spike's readings as the
operator's. The spec was derived from upstream's source by a session working
alone, a method the operator has since retired.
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
restart practice that follows. Three choices were the operator's, and
[What the operator chose](#what-the-operator-chose) records the answers.

## Non-goals

- **Noticing a stop, announcing a restart, and recovering what a stop cut
  off.** They are native-watch's, with the check after a boot and the
  readiness of orders at a boot.
- **The pool's workers,** whose sessions Gas City closes at a boot and whose
  wake mode the city does not set. They are native-pipeline's.
- **Which planning flow the city follows,** the `gc.mayor` skill's or the
  pack's role. It is native-pipeline's review.
- **The Mayor's record of a charge as metadata,** beyond its removal at a
  hand's close. Whether it stays is native-watch's review.
- **The store's server killed at a host's shutdown.** It is parked with its
  evidence.
- **A restart of the host made for this change's proof alone.**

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

**The charge's record** is the comment on a bead that tells a hand what it is
charged with and whether it works alone. [The design](#the-hands) fixes its
form.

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
  (`cmd/gc/cmd_prime.go:613-621`). It adds a reminder of the session's current
  work; any handoff mail a compaction left; and the session's other unread
  mail, which it leaves unread (`cmd/gc/prime_auto_handoff_inject.go:25-46`).
  It also starts the session's nudge poller. The reminder reads one store, the
  rig's for a session in a rig and the city's otherwise, and outside a formula
  it names only a bead that is in progress and has a description
  (`cmd/gc/wisp_step_inject.go:20-63` and `:333-349`). A rig's session whose
  bead is in the city's scope gets no reminder, and finds the bead by the
  claim alone.
- *Before a compaction,* `gc handoff --auto "context cycle"`. It sends the
  session a mail titled `context cycle` and restarts nothing
  (`cmd/gc/cmd_handoff.go:324-338`). The mail is delivered into the session's
  next prompt and archived as it is delivered.
- *At each prompt,* `gc nudge drain --inject` and `gc mail check --inject`. The
  first delivers the nudges queued for the session, a clock line, the context
  advisory, and the same reminder of the session's current work
  (`cmd/gc/cmd_nudge.go:730-733`). The second shows up to three unread mails,
  the oldest first, and leaves ordinary mail unread
  (`cmd/gc/cmd_mail.go:734-764` and `:804-827`). An unread mail is therefore
  shown again at every prompt until the session marks it read, and three old
  ones keep a newer one out of the prompt.

**The work on the hook.** A session's default work query has three tiers, in
this order: work in progress that is assigned to the session, ready work that
is assigned to it, and unassigned work routed to its agent
(`docs/reference/config.md:115`). Upstream names the first tier crash recovery.
The query matches the session's id, its session name and its alias, so a bead
assigned to a hand's alias is found by any later session with that alias.
`gc hook --claim` takes up a bead already in progress and assigned to the
session before anything else, then a ready bead assigned to it, which it sets
in progress, then routed work (`cmd/gc/cmd_hook_claim.go:683-790`). The third
tier is pool demand, and a session that is not ephemeral, as a manual or a
named session is, reaches it only when its alias is the route's target
(`internal/config/workquery.go:844-869`). The Mayor's alias is `mayor`, so a
bead routed to `mayor` is the Mayor's to claim. A hand's alias names its
slug and is no route's target, so a hand's claim returns no routed work at
all. A session in a rig searches the rig's store and the city's store as
well (`cmd/gc/hook_cross_store.go:85-124`). A claim writes on the bead the
session's id and name, the time, and, where the bead records no checkout, the
session's working directory, and its branch where one can be read from that
directory (`cmd/gc/cmd_hook_claim.go:1653-1722`).
When nothing can be claimed, the command prints a result whose action is
`drain` with the reason `no_work`, and exits with status 1; it acknowledges a
drain only when called with `--drain-ack`.

Assigned work also holds a session in place. A session with open assigned work
is wanted awake (`cmd/gc/compute_awake_set.go:316-368`) and is not put to
sleep for idleness.

**What takes an assignment away.** Three things release assigned work, and
they treat a hand's alias differently. The sweep's path below is
`internal/bootstrap/packs/core/assets/scripts/orphan-sweep.sh`.

- *The close of a session* releases the work assigned to its id, its session
  name and its configured name, and not the work assigned to its alias
  (`cmd/gc/session_beads.go:920-926` and `:1161`). The claim, though, records
  a session that has an alias under that alias.
- *The core pack's orphan sweep,* an order that runs every five minutes, reads
  each bead in progress whose assignee is no configured agent and no session
  still open (`orphan-sweep.sh:362-411`). A sleeping session is still open,
  and its bead is not read. For a closed session's bead, the sweep first asks
  whether the city's own record of the session, open or closed, vouches that
  the holder was the city's (`:414-431`), and a closed hand's alias passes.
  It then probes each identity the claim recorded on the bead with `gc bd
  show`, and releases the bead, returning it to open and unassigned, only
  when no probe finds a live session and none fails in a way it counts as
  unverifiable (`:273-336`, `:339-357` and `:613-645`). A claim by a manual
  session records the session's name, which is no bead id, so that probe
  fails, and a failed probe of any identity other than the assignee counts
  as unverifiable. The sweep keeps an unverifiable bead as it is and counts
  it in its summary. So it releases no bead that a hand claimed, in any city.
  When it does release one, it writes a note of the reset on the bead and
  mails a summary to `human`, unless the city names another address (`:36`
  and `:689-700`).
- *The controller's own release of orphaned assignments* reads only work that
  carries a route to an agent, in `gc.routed_to` or as a workflow's target
  (`cmd/gc/pool_session_name.go:291-309`). Such a bead it releases whether
  open or in progress, once no open session answers to the assignee and the
  city's own record vouches for it (`:320-344`). It leaves a bead with no
  route alone, whatever its status.

So what a closed hand leaves depends on its bead, whoever closed the hand, Gas
City included. A bead that carries no route and is assigned to the hand's
alias stays assigned, open or in progress, and a later hand with the same
alias takes it up at its first claim: a bead in progress as its existing
assignment, an open one as ready work. A bead that carries a route, open or
in progress, does not stay: the controller releases it within a minute of
the close. A released bead is on no hook until someone assigns it again.

**One bead, one conversation.** For a session that starts fresh, upstream
treats a newly assigned bead as a reason for a new conversation. When a live
session whose bead has closed is assigned another that it did not claim
itself, the controller stops it and starts it again on the new bead
(`cmd/gc/session_reconciler.go:4262-4291`). A session that has held no bead is
not restarted by its first assignment (`cmd/gc/compute_awake_set.go:437-441`).

**A change of launch configuration.** The controller compares a fingerprint
of each session's launch configuration at each tick. It holds the agent's
command with its arguments, which carry the model and the effort; the
provider; the wake mode; the MCP servers; the content of each skill the
session has, the pack's and an import's alike; and, of the environment, only
the `GC_` keys on an allow-list and `BEADS_DIR`
(`internal/runtime/fingerprint.go:174-205` and `:214-253`,
`cmd/gc/skill_integration.go:268-280`, `cmd/gc/cmd_start.go:1771-1773`). It
holds neither a prompt's text nor the settings file's content, so a session
runs the hooks it started with until its next start. A session whose
fingerprint differs from its agent's is stopped, though not while it is
attached, which means a tmux client is connected to its pane
(`internal/runtime/tmux/tmux.go:1683`,
`cmd/gc/session_reconciler.go:6099-6126`), and not while it waits on an
interaction. After a detach the restart can wait up to five minutes more
(`:5903`); the spike saw the Mayor restarted 3 minutes 52 seconds after one,
and the bound itself is read from the source and held by the build's tests.
A conversation held over Remote Control is the provider's own connection and
leaves the pane unattached, so it holds nothing off. Beyond that the two
kinds differ. A manual session is not stopped while it holds open assigned
work, a blocked bead included (`:3489-3502`). A manual session with none is
treated by which half of the fingerprint changed
(`internal/runtime/fingerprint_partition.go:28-31`, `:3360-3366` and
`:3503-3540`). A change to the session's provision, which is its skills, its
wake mode, its provider and its environment, drains it, and it stays asleep
until something wakes it. A change to the launch alone, which is its command,
its arguments, the model, the effort and the MCP servers, starts it again in
place; the spike did not run that on a hand, and the build's tests hold it. A
named session is restarted at once, whatever work it holds, and its being
active does little to delay it: output in the last 2 minutes holds the restart
off for 30 seconds at most, counted from the first tick that saw the change
(`:5875-5876`, `:5968-6020`). The spike saw the Mayor restarted 24 seconds
after a skill was added to the pack.

**How long a mail lasts.** An unread mail stays until it is read. A read mail
is closed by the controller once it is 60 minutes old, by default
(`cmd/gc/nudge_mail_sweep.go:21-23` and `:137-150`), and a closed mail is in
no listing: the inbox, a thread and the dry run of `gc mail archive` show
open mail alone (`internal/mail/beadmail/beadmail.go:448-451` and
`:738-742`). A mail closed
that way can still be read by its id (`:744-761`), until a purge that runs
only in a city that sets a retention time
(`internal/config/config.go:1814-1837`). A mail someone archived cannot.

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
| The provider's own clear | The start hook does not run, since it is bound to `startup`, and the prompt, which was the first message, is gone. The hooks at each prompt still run. | The same. | The same. |
| The controller restarts, panes alive | The panes are adopted as they are. Nothing is delivered. | The same. | The same. |
| A destructive stop, then a start | Started again by itself, resuming, with the prompt typed in again. | The same. | A new conversation, shaped as a first start. |
| The host restarts (the preserve path) | Started again by itself in a new conversation, shaped as a first start. | Started again resuming the old conversation, with the prompt typed in again. | A new conversation, shaped as a first start. |
| The provider's process dies | As a host restart. | As a host restart, unless it died between 30 seconds and 5 minutes after its last start, which clears the conversation. | A new conversation. |
| `gc handoff`, or `gc runtime request-restart` | A new conversation, with the handoff mail unread at the start. | The same. | The same. |
| The agent's launch configuration changes, as any change to a skill it has does | When not attached, not waiting on an interaction, and holding no open assigned work: a change to its skills, wake mode, provider or environment stops it and leaves it asleep until something wakes it; a change to its command, arguments, model, effort or MCP servers alone starts it again in place. Either start resumes, with the prompt typed in again. | Restarted when not attached and not waiting on an interaction, whatever work it holds, and within about 30 seconds even while it is active; it resumes, with the prompt typed in again. | The same conditions; the start that follows is a new conversation. |
| Idle | Never slept: the city sets no idle policy, and upstream's default is none. | Never slept. | The same. |

Four facts in this table matter most to the design.

1. **A hand already starts fresh after a host restart or a crash.** Upstream
   resets a manual session's conversation whenever its process vanishes. The
   city saw it on 2026-11-16, when five hands came back in new conversations
   saying they were waiting for a charge. Their work was lost to them only
   because the charge lived in the conversation that was gone.
2. **Upstream gives a session its work, when the work is assigned to it.**
   `gc hook --claim` returns the bead, from the session's own scope or the
   city's, and the two hooks name a bead in progress in the session's own
   scope. Nothing tells a restarted hand which bead is its own today, because
   no bead is assigned to a hand.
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
included. Each prompt opens with the recovery line quoted above. Its Mayor
begins every start the same way: run `gc hook --claim --json`, execute what it
returns, read the inbox, and otherwise wait for the person. It ends a long
context with `gc handoff`.

Gas Town also ships a prompt for crew, the workers a person works with. Crew
is not one of the pack's agents: a city declares each crew member itself, as
a named session, and chooses its wake mode. The crew prompt begins a start
with the same claim and inbox, then waits for an assignment. It ends a
context by mailing itself a handoff note and exiting. It states the division
this design adopts: the work on the hook is what the session is doing and
survives a restart, and the handoff mail is the session's notes to itself.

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
  --claim` gives a hand only what is assigned to it, since a manual session
  reaches routed work only when its alias is the route's target, and a hand's
  never is. A session drains only when it acknowledges a drain, which the
  claim does only when asked with `--drain-ack`. A route to the hand agent
  would still make a pool worker of the hand's agent: the controller reads it
  as pool demand and starts new sessions of the agent, with no alias and no
  person, which claim the bead and work it under the hand's prompt. The
  protection therefore rests on one condition, that nothing is ever routed to
  the hand agent, and the design states it as an invariant.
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
Mayor's use of the metadata for that review. It changes one thing about it:
the close of a hand removes it, as the Mayor's role already asks the Mayor to
do by hand.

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

**The liaison's note is a plain mail, and its fresh start is a separate
command.** Upstream's `gc handoff` writes a session's note and asks for its
restart in one act, and Gas Town's Mayor ends a context that way. The liaison
writes its note with `gc mail send` and is restarted by `gc runtime
request-restart`, each when the operator calls for it. This protected the
operator's choice of two moments, when a conversation is left and when it
ends. Upstream has no one command that gives that: a note written by `gc
handoff` ends the conversation as it is written, and the mail its `--auto`
form sends is archived at its first delivery, so it does not stand for a later
start. The departure is kept, and the design changes when the note is written.

**The Mayor's prompt carries two Mayors.** The city's prompt for the Mayor is
a copy of the prompt `gc init` scaffolds, with the city's section and the
pack's role appended, and the copy is made again at every pin bump. The copy
tells the Mayor to add agents and sling beads in Gas City's general way, and
describes a handoff of its own, beside a role that says otherwise. Copying
protected nothing upstream asks for: the scaffolded prompt belongs to the city
from the moment it is written, and upstream never updates it.

**The settings file was changed in place.** The two exclusions were written
into `.gc/settings.json`, a file Gas City generates and the city's repository
ignores. The change's own plan feared that a regeneration of the file would
drop them, and kept a note in the city's README to restore them from.
Upstream's place for a city's own Claude
settings is `<city>/.claude/settings.json`, which it merges into the generated
file (`internal/hooks/hooks.go:447-460`).

Two things in the record are not departures, and are listed so that they are
not taken for ones.

- *Priming only at the `startup` source.* The city's matcher is upstream's own
  for Claude. Priming at every start, in upstream, means that every start is a
  first start, which the fresh wake mode gives.
- *The hand declares no idle timeout.* Upstream keeps a manual session until
  it is closed, and sleeps none by default.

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
the city's. A hand is told of a compaction by the `context cycle` mail, and
gets its queued nudges and the context advisory in its prompts. A hand whose
bead is in its own scope is also reminded of it at each prompt.

**The charge is on the hook before the hand starts.** Whoever charges a hand
does three things, in this order:

1. writes the charge's record on the bead the work belongs to, and, where the
   Mayor charges a hand that works alone, the Mayor's own metadata of the
   charge with it;
2. assigns the bead to the hand's alias, with `gc bd update <bead> --assignee
   <alias>` in the bead's scope;
3. starts the hand, with `gc weforge-method hand`.

The bead is the one the work already has: a phase bead for a brainstorm or a
plan, the task for a quick fix or a deploy. Upstream's `gc sling` cannot do
the second step, because its target is an agent and not one session; the
assignment by `bd update` is the form its work query reads.

Two conditions on the bead make the steps hold. It is ready, since a claim
takes an open bead only when nothing blocks it, and a hand given a blocked
bead would report an empty hook. And it carries no route, since the
controller releases a routed bead whose assignee has no session it knows. An
assignment of such a bead, made before the session exists, stands until the
hand claims it: the orphan sweep reads only beads in progress, and the
controller's release reads only routed work.

**No mail carries the charge.** A fresh start opens a hand's first turn with
its prompt, the prompt's first step is the claim, and the claim returns the
bead. A hand that works alone therefore begins its work in that turn, with
nothing sent to it. A hand that is already running with an empty hook when it
is given a bead is woken by a nudge, since nothing else opens a turn in it,
and upstream does not restart a hand for the first bead it is given. A hand
that is asleep, as one is after a change of configuration drained it, is
started by the controller once a bead is assigned to it, since assigned work
wants a session awake, and claims the bead at that start.

**The charge's record is the interface between whoever charges a hand and the
hand.** Both sides rely on it, and the hand reads it with no one to ask, so
its place and its form are fixed. It is a comment on the bead in this form:

```text
Charge for <alias>
Works: alone | with a person
Charge: at <path> | below | with the person
```

The first line is fixed so that a reader finds the record among the notes a
bead collects, and the second says who drives in one of two fixed phrases.
The third says where the charge is, in one of three. `at <path>` names a file
on the city's host. `below` means the charge's text follows, from the next
line to the comment's end. `with the person` means the charge is held where
public text cannot point, as a handover written in the operator's own record
is, and the person who works in the hand brings it. The comment is public
text on a bead and holds nothing private. The newest comment that opens with
`Charge for` and the hand's own alias governs. A hand that finds no such comment, or one it cannot read by this
form, does not guess: it says so in one line and waits, as it does with an
empty hook. The pack states the form in one place, and the Mayor's role, the
handover skill and the hand's prompt each give it as that statement does; a
test holds them equal.

A bead offers three places for the record, and the comment is chosen over the
other two.

- *The description* says what the work is and belongs to whoever filed the
  bead. It holds one text, so a charge written there would replace it, and a
  second charge of the same bead, when one hand is closed and another
  started, would replace the first.
- *The metadata* holds short values under fixed keys, which suits a program,
  and it is where the Mayor's own record of a charge lives. It cannot hold a
  charge given as text, it keeps no history, and using it would grow the
  second record of an assignment that native-watch is to review.
- *A comment* holds text of any length, carries its author and its time, and
  leaves each earlier charge in place beneath the newest. Its one weakness is
  that it sits among other comments, which the fixed first line answers.

**Every start of a hand is the same.** The hand's prompt replaces waiting for
a first message with upstream's start protocol:

1. Run `gc hook --claim --json`. It does nothing else first: it loads no
   skill, lists nothing and reads nothing.
2. If the claim returns a bead, read the bead whole with its comments, with
   `gc bd show`. They hold the charge's record and the notes of whatever
   session worked before. Read any mail an earlier session of this hand left,
   a `HANDOFF` mail among them, and mark each read once it is read, since an
   unread mail is shown again at every prompt and three of them keep newer
   mail out.
   - Where the charge's record says the hand works alone, read what the charge
     names, whole, and work on from the last note.
   - Where it says a person works with the hand, say in one line what charge
     the hand holds and wait for the person. At a start that follows earlier
     work, as after a handoff, a crash or a restart, the line also says where
     the last note left off. The person chooses the model and the moment, and
     the reading of what the charge names waits for them.
3. If the claim returns no work, answer in one line that the hand is waiting
   for its charge. Upstream prints that result with the action `drain`; for a
   hand it means only that the hook is empty, and the hand drains nothing and
   stays. A hand so waiting claims again when a nudge or a message arrives. A
   person may also speak a charge that names a bead: the hand then writes the
   charge's record itself, assigns the bead to its own alias and claims it,
   before the work starts. A charge that names no bead carries nothing across
   an end, and the hand says so once.

The claim sets the bead in progress, so the prompt's separate instruction to
do that goes. The hand still leaves the bead's close to whoever the loop
names. The claim also writes the hand's session, the time, and the hand's
worktree on the bead, with its branch where one can be read. These are
public on a bead in the city's scope and hold nothing private: the
worktree's path carries the slug.

**Nothing is routed to the hand agent.** No hand's claim takes routed work,
since a hand's alias is no route's target. A bead routed to the hand agent is
therefore taken by no hand: the controller reads the route as demand for the
agent's pool and starts new sessions of the hand agent for it, with no alias
and no person, which claim the bead and work it under the hand's prompt, as
the spike saw. That is the hand's agent run as a pool worker, which the
first protection of section 2 forbids. Work reaches a hand by assignment to
its alias and in no other way, so it is an invariant of the design that
nothing is routed to the hand agent: the Mayor's role states it beside the
charging steps, and a test of the pack holds that none of its formulas,
orders or routes names the hand agent as a target. Upstream also has a form
that stops an agent's pool from starting sessions, a cap of zero on its
active sessions (`docs/reference/config.md:108`). The design does not use
it: the cap counts every session of the agent, so it would bear on the hands
themselves, and nothing has run it.

**A hand holds one bead.** By upstream's rule, a bead newly assigned to a
living hand whose first bead has closed starts the hand again in a new
conversation. The design takes the rule as it is: a second piece of work is a
new start, and the notes on the first bead and what the hand wrote carry
over. Whoever assigns the second bead chooses the moment as they would choose
a restart, and does not assign one to a hand while a person is working in it.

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

**A clear is not a way to begin again.** A hand never uses the provider's own
clear, since a cleared conversation keeps nothing of the prompt and no hook
restores it. A person working in a hand can clear it themselves, and the hand
cannot prevent that, so the prompt has the hand tell them. At each start with
a person the hand adds, after its one line, that a fresh start is asked of the
hand, which hands off, and that the provider's clear would leave it without
its instructions. A hand asked to clear, or to begin again, offers the handoff
or a requested restart in its place. A person who has cleared a hand anyway
recovers it by telling it to run `gc prime`, which gives it its prompt again.

**The work holds the hand in place.** With its bead assigned, a hand is wanted
awake by upstream for as long as the work is open, and is not restarted for a
configuration change in the middle of it. The assignment also brings a hand
the core pack's own nudge when a bead that blocked its bead closes.

**Closing a hand releases its beads.** Upstream's close leaves every bead
that carries no route assigned to a closed session's alias, open or in
progress, and the orphan sweep keeps a bead in progress that a hand claimed.
That suits a hand Gas City closed, whose next hand takes the bead up, and
not a deliberate close, after which a bead would stay assigned to a hand that
no longer exists. So `gc weforge-method close hand` gains one step. For every
unclosed bead assigned to the hand's alias, open or in progress, in the
hand's scope and the city's, it:

- returns a bead in progress to open;
- clears the assignment;
- removes the charge's metadata, `weforge.charge.hand` and
  `weforge.charge.at`. With it left in place, the wake's sweep would find a
  charge that names a hand with no session and report a hand closed on
  purpose as gone, and the bead would go on naming a hand that does not hold
  it. The Mayor's role asks the Mayor to drop it by hand today; the command
  now does.

The release also bears on the bead's close. `bd` refuses to close a bead in
progress that is assigned to another actor, and asks for a reclaim or
`--force`. So the Mayor's role says, beside a hand's close, that a bead a
hand holds is closed by the hand, or after the hand's close has released it,
and never with `--force`, which would override a claim that may still be
live. The operator decided this on 2026-11-18
([What the operator chose](#4-a-bead-a-hand-holds-is-closed-by-its-owner)).

**A hand that Gas City closed is started again by the same three steps.** Gas
City can close a hand itself, as it may one caught while still starting at a
boot. The pack's command has then not run. The hand's bead stays assigned to
its alias, whether open or in progress, as section 1 says. Where the Mayor
recorded the charge's metadata, it is still on the bead, so the wake's sweep
reports the hand gone, which is the signal wanted. Whoever starts a hand
again for that slug follows the charging steps: the charge's record is still
on the bead from the first charge, the assignment already stands, and the
hand is started. The new hand takes the bead up at its first claim. The
assignment is made again all the same, as a check that changes nothing
today, so that the steps hold for a bead someone released in the meantime.

**Every hand starts named and in Remote Control.** A hand the operator works
in is reached today only from a terminal, or after the Mayor types the command
into its pane, and that would have to be done again at every fresh start. Gas
City passes an agent the same arguments for every session, so a name that
differs by session cannot be an argument in the agent's manifest. The design
uses the form upstream documents for this: a provider that inherits from
another and names a launcher as its command
(`docs/guides/configuring-an-agent.md:55-82`). The pack declares one such
provider, which inherits from Claude's, and the hand's agent names it. Which
base it names is the planner's, within one condition the spike held: a hand
still gets the model, effort and environment the city gives its Claude
sessions. A base named `claude` resolves to the city's own provider of that
name where the city declares one, and to the built-in one otherwise
(`internal/config/provider.go:66-73`). The provider is named `hand`, the hand
agent's own name. Gas City makes an implicit pool-worker agent of every
provider's name, at the city and in each rig, except where an agent of that
name already exists in that scope (`internal/config/config.go:3737-3800`),
which is how `gc session new claude` works. Under any other name the pack's
provider would add a pool worker at the city and in every rig, running the
core pack's pool-worker prompt through the launcher; the spike saw three
appear. Under the hand agent's name it adds none, since the pack declares the
hand at the city and in every rig. An agent's `start_command` is not the
form: it replaces the provider whole, and a session started by it gets no
settings file and so no hooks (`internal/config/resolve.go:35-62`).

The launcher meets four conditions. Its tests hold each, and the spike held
each with a prototype.

- *Gas City still sees and feeds the session.* The launcher replaces itself
  with the provider's program, so the process Gas City checks for liveness is
  the provider's own. It passes on every argument in the order given, the
  prompt last, so the permission mode, the settings file with the three
  hooks, the conversation id and the prompt arrive as they do without it. It
  writes nothing to the terminal. Upstream's guide asks the same of any
  wrapper.
- *Claude's flags go only to Claude.* `--name` and `--remote-control` are
  Claude's own. The launcher is told which program it starts, and adds the
  two flags only when that program is Claude's; in front of any other program
  it adds nothing, which covers a city that points the pack's provider at
  another base. A city that runs its hands on another provider by setting the
  hand agent's provider has no launcher in front of them, and its hands start
  with their hooks and without Remote Control, which that provider does not
  have.
- *A name is unique in the city.* A change with parts in two rigs has a hand
  of the same slug in each. The name therefore carries the rig as well as the
  slug, the slug first so that a phone's list reads by change, and a hand at
  the city says that it is the city's.
- *A slug it cannot read stops nothing.* If the launcher cannot read a rig and
  a slug from the session's alias, it starts the provider with everything Gas
  City passed, so the hand has its hooks and its prompt. The failure shows
  where the name would have shown: the session appears under a name that says
  its slug could not be read, and the reason is written where the pack's
  commands log. A hand started with no alias is not such a case: Gas City
  gives it one, `<rig>/weforge-method.hand-adhoc-<hex>`, which reads as a
  slug, and the hand is named by it.

The Mayor's and the liaison's fixed names stay as arguments, as they are.
With the charge on the hook, the operator needs no line to paste: they open
the session by its name on the phone, switch the model if they wish, and
speak.

### The Mayor

**The Mayor starts fresh.** The Mayor's agent in the city sets `wake_mode =
"fresh"`. After a host restart or a crash the Mayor then starts as it does
after its own handoff: its whole prompt on the command line, and its unread
mail, a handoff note included, added by the start hook. It is not given its
prompt as a pasted turn. Gas City warns, when it loads a named session in
`always` mode whose agent starts fresh, that the pairing is for a session
meant to restart at each cycle (`internal/config/config.go:4251-4258`). Every
`gc` command that loads the city prints the warning on standard error, in
every session, hook and order, so with both standing sessions fresh it is two
lines on each command. A hook's standard error reaches no session's context;
a command a session runs shows the lines to it. The warning stops nothing,
even in strict mode, Gas Town's own Mayor raises it, and the city accepts it
for the Mayor and the liaison.

**Its start and its handoff are upstream's.** The Mayor's role already says
that every start is the same: read the stores, read the note, give the
briefing. One step is added at the front, as upstream's Mayor has it: run `gc
hook --claim --json`, so that work someone slings to the Mayor in upstream's
way is found. The role's handoff stays `gc handoff`, taken at a seam, with
whatever is not yet a record made one first. The line about the `context
cycle` mail is added as for a hand.

**The Mayor charges a hand through the hook.** The role's passage on hands
takes the three charging steps of [The hands](#the-hands) in place of the
charge's mail: the record, the assignment, then the start, and a nudge for a
hand that was already waiting. It states the invariant that nothing is routed
to the hand agent. It says that a hand reported gone is started again by the
same steps. The Mayor writes the charge's metadata as it does today, with the
record in the first step, and native-watch reviews whether it stays.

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

**The pack's Mayor carries both, whichever change lands second.** The Mayor's
prompt is the city's today. factory-definition's plan moves the Mayor into
the pack by copying the city's prompt (its Task 4.1), so that change and this
one edit the same text, and either may land first. Whichever lands second
carries the other's result: the pack's Mayor sets `wake_mode = "fresh"` and
has the one-Mayor prompt, and the prompt keeps the four `templateFirst` slots
personal-pack names for it, `mayor-charter`, `strategy-tool`, `city-facts` and
`weforge-methodology`, and Gas City's `mayor-slash-note` blocks. This change
edits the prompt where it is when its build runs. It builds no pack template
for a Mayor that the pack does not yet have.

The two changes disagree on one point, which the Mayor reconciles when it
amends the later plan. factory-definition's plan and personal-pack's spec
treat the pack's prompt as a copy of upstream's scaffolded prompt, made again
at each bump of Gas City's pin and checked against upstream's source. The
one-Mayor prompt keeps part of that copy and drops the rest. So the record of
the copy, and its test, cover the part that is kept.

### The liaison

**The liaison starts fresh.** The liaison's agent in the pack sets `wake_mode
= "fresh"`. A liaison that starts after a host restart begins as one does
after the operator's fresh start: its whole prompt, then the notebook's
index, then its newest note, then it waits for the operator.

**The liaison keeps its own note at each natural pause.** A note holds what
is in motion and where its record is: the threads open with the operator,
each with the bead or mail that holds it, what the liaison promised to bring
back, and mail awaiting the Mayor's answer. Today the liaison writes one only
when the operator calls `/weforge-method.leave-note`. Under this design it
writes one by itself at each natural pause, which is the end of a turn in
which what is in motion changed: a thread with the operator opened, moved or
closed, or something went to the Mayor or came back. A session that ends
without warning then leaves a note that is current as of its last finished
turn. The operator chose this over a note that waits on their command, for
two reasons: a bound that waits on someone calling a command is weak, and the
pack ships this liaison to other cities, whose owners may never call one.

The note stays a plain mail from the liaison to itself. Two conditions shape
how it is kept, and upstream's handling of read mail decides the form.

- *A note is not shown again at every turn.* The check at each prompt shows
  unread mail again until it is marked read, and shows three at most. A note
  left unread would repeat in every prompt of the conversation that wrote it,
  and could keep newer mail out. So the liaison marks its note read as it
  sends it.
- *A start finds the newest note whether or not it was read.* The start hook
  shows only unread mail, and the controller closes a read mail after 60
  minutes, after which no listing shows it. A start therefore cannot find a
  read note by looking through its mail. It can read one by its id, which
  survives that close. So the liaison keeps the id of its newest note in one
  line in its working directory, as it already keeps one line there naming
  its notebook's place. At each pause it sends the note, marks it read, and
  writes the id. At a start it reads the line and then the note by that id.

The liaison archives no note of its own. An archived mail cannot be read by
its id, and the controller closes each replaced note in its turn. In a city
that sets a retention time for mail, a note older than that time is purged;
a start that finds the line and no mail says that the note it names is gone.

The note could be a file beside that line, with no mail at all, and that
would be the simpler mechanism. It stays a mail because the direction the
operator decided is that a session's note to itself is a mail, and a change
of that direction is the operator's to make.

**A start says what it begins from.** Every start reads the notebook's index,
then the newest note, and takes up what the note points at. Its first act
after that is to write the new session's first note, which carries forward
what is still in motion and says that it was written at a start. A start that
finds such a note as the newest knows that the session before it wrote none
of its own: nothing is newer than that session's own beginning. It says so in
its first line to the operator, with the time of the note it holds. A start
that finds no line, or no note, says that. The planner may reach the same
result by another means; what binds is that the liaison tells the operator
when the last session left it nothing.

The liaison recovers nothing from the harness's transcript. Its notebook's
skill rules that out for the notebook's own pass, since a transcript would
bind the liaison to one harness's format, and this design holds the note to
the same rule.

**The operator's two commands stay.** `/weforge-method.leave-note` is for the
unexpected and the longer goodbye. Its first three steps are still acts only
it performs: it makes a record of whatever is not yet one, runs the
notebook's pass, and marks handled mail read. Its fourth step writes the note
as the liaison now writes it at any pause. `/weforge-method.fresh-start` is
`gc runtime request-restart`, as it is. The three standing duties, which put
decisions and learning in the stores when they happen, do not change, and the
prompt already tells the liaison what a `context cycle` mail means. The
prompt's sentence that a conversation ends at a fresh start or a crash gains
the host's restart and a changed configuration, and its passage on the start
says that every start is a first start.

**What a restart costs the operator.** A liaison's conversation ends whenever
its session is restarted, where today it is resumed. That happens at a host
restart, at a crash, and when a delivery changes the liaison's launch
configuration, as any delivery that changes a skill it has does. The new
liaison has the stores, the notebook, and a note that is current as of the
last finished turn. What is lost is the turn in flight, and the
conversation's own words, which nothing in the city carries for any session.

### A delivery that restarts a standing session

A delivery that changes a standing session's launch configuration restarts
that session within about 30 seconds even while it is active, unless a
terminal is attached to it; once the terminal detaches, the restart can wait
up to about five minutes. A conversation over Remote Control holds nothing
off. The Mayor, which orchestrates a delivery, cannot see whether the
operator is in the middle of a conversation with the liaison. The liaison
can. So before such a delivery the Mayor asks the liaison by mail, and goes
ahead when the liaison answers that its note is current. The liaison answers
once its own note is current, which it is at every natural pause, and asks
the operator first only when a conversation with them is under way; it does
not wait for the operator to call the leave-note. The Mayor takes its own
restart at a seam, after its own handoff, as its role already says, and the
restart comes within a tick of the pin's move.

Which deliveries those are follows from the fingerprint of section 1. A
delivery that changes any skill a standing session has, the pack's or an
import's, restarts it, and both standing sessions have every skill of the
pack's, so most of the pack's deliveries restart both. So does a change to an
agent's command, arguments, provider, model, effort or wake mode, or to its
MCP servers. A delivery that changes only a prompt's text, or the city's
settings file, restarts none; a session takes a new settings file at its
next start. The practice of asking the liaison is the same for each, and is
right because nothing the controller reads tells it that a conversation is
over.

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
| The liaison keeps its note as a plain mail to itself, written at each natural pause and marked read as it is sent, and keeps the newest note's id in one line in its working directory, by which its start reads the note. Its fresh start is a separate command. Upstream's `gc handoff` writes the note and restarts in one act, and its start hook shows a note only while the note is unread. | An end nobody called must cost at most the turn in flight, in any city, without the owner calling a command; and when a conversation ends is the operator's to choose. `gc handoff` would end the conversation as each note is written, the mail its `--auto` form sends is archived at its first delivery, a note left unread is shown again at every prompt, and a read one leaves every listing after 60 minutes. | An upstream note to self that stands across starts without a restart, and is shown at a start and not at each prompt. |
| The hand's launcher, the command of a provider the pack declares, which names the session by its slug and rig and starts Remote Control. | Gas City gives an agent one argument list for all its sessions. | Upstream expanding an agent's arguments for each session. |
| The hand command's close releases every unclosed bead assigned to the hand's alias, and removes the charge's metadata. | Upstream's close releases work by a session's id and names, and not by its alias, and its orphan sweep keeps a bead in progress that a manual session claimed. | Upstream's close releasing work assigned to a manual session's alias. |
| The Mayor's record of a charge as bead metadata, beside the assignment. | The wake's sweep reads it. | native-watch's review, which keeps or retires it. |

The other three designs of the arc add to the same file.

### The record of this decision

The change adds an architecture decision record to weforge-method: a
session's continuity is Gas City's, with work on the hook, a note in mail,
priming at every start and fresh starts, and a departure is listed in the
ledger with its reason. It supersedes no record. The pack's `AGENTS.md` and
`README.md`, which say that a hand waits for its charge in its first message,
change with it.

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
works in starts again, says what it holds and where its last note left off,
and waits. The Mayor starts from the stores, gives its briefing, and has its
handoff note if it wrote one. The liaison starts from the notebook and its
newest note, which is current as of its last finished turn.

A hand caught while it was still starting may be closed by Gas City at the
boot (`cmd/gc/session_beads.go:2898-2981`). What it leaves follows the rule
of section 1: its bead stays assigned to its alias, open or in progress.
Whoever starts the hand again for that slug follows the charging steps, and
the new hand takes the bead up at its first claim.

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

## What the operator chose

Three choices in this design were the operator's. The operator answered them
on 2026-11-18, and the liaison recorded the answers on the change's
brainstorm bead. The plan's spike then brought two more, and a reading that
bore on the first choice; the operator decided them the same day at about
04:12Z, taking the liaison's recommendation on each, and the liaison recorded
them on the plan's phase bead. Everything else in this spec was settled by
the session that wrote it, with the reason beside it.

### 1. The liaison starts fresh, and keeps its own note

The decision of 2026-11-17 listed the standing sessions' resumed conversations
among the city's departures from upstream. By the source, resuming is Gas
City's default and what its tutorial's always-on Mayor does; starting fresh is
Gas Town's practice for every agent. Both are native. The Mayor's case was
not in doubt, since it already begins every start from the stores. The
liaison's had a cost only the operator could weigh: a liaison that starts
fresh loses its conversation at each host restart, crash and delivery that
changes its launch configuration.

The other position was to resume, for the liaison alone. The conversation
would survive a host restart and a delivery. The prompt would be typed in
again at each such start, and the fresh path would be exercised only by the
operator's own command and by a crash, so a gap in what the stores carry
would stay hidden until the day a resume failed.

The operator chose fresh, as decided, and bounded its cost differently from
the spec put to them. The liaison keeps its own note of what is in motion at
each natural pause, so that a restart costs at most the turn in flight, and
the leave-note stays for the unexpected. The reasons are the operator's: a
bound that waits on the operator calling a leave-note is weak, and a liaison
that keeps its own note is what ships to other cities, whose owners may never
call one. [The liaison](#the-liaison) holds the design.

The spike showed that a fresh liaison loses its conversation at most of the
pack's deliveries, since every delivery that changes a skill the liaison has
restarts it. The operator confirmed the choice on that reading, and declined
going back to resuming. Their reasons: under the fifth choice each such
restart comes at a pause the liaison and the operator choose, and what is in
motion lives in the note, the beads and the notebook, not in the
conversation; and restarts are frequent now because of the current arc, and
the operator expects fewer over time.

### 2. Every hand appears in Remote Control

The other position was to show only a hand a person works in, so that the
phone lists only the sessions the operator is meant to talk with. The
launcher sees a session's names and nothing of who works in it, so that
position needed a flag and a second agent or provider to carry it. The
operator chose every hand: one rule and one launcher, with each running hand
listed under its own name, those working alone included.

### 3. The restart investigation closes with its test unrun

The operator decided on 2026-11-17 to test the socket stop first and then
adopt it, and later the same day held the test until this design said whether
a socket stop is needed. This design says it is not, and the operator chose
to close the investigation without restarting the host to answer a question
the city has dropped. Its other recommendations go where this spec places
them.

### 4. A bead a hand holds is closed by its owner

`bd` refuses to close a bead in progress that is assigned to another actor,
as the spike saw. The operator decided that the Mayor's role says, in part
1, beside a hand's close, that a bead a hand holds is closed by the hand, or
after the hand's close has released it. They declined closing with
`--force`. Their reason: it keeps the rule that a bead is closed by its
owner, and `--force` would override a claim that may still be live.

### 5. Part 1's delivery is gated like any other

Part 1 changes a skill, so its delivery restarts the Mayor and the liaison,
before part 2 writes the practice of asking the liaison into the Mayor's
role. The operator decided that the Mayor gates part 1's delivery by the
practice all the same: it asks the liaison by mail before the pin moves, and
hands off first. The liaison answers once its own note is current, which it
keeps at every natural pause, and asks the operator only when a conversation
with them is under way. The operator declined a liaison that answers only
once the operator has called the leave-note or said none is needed, because
that would hold every delivery while the operator is away, for no gain,
since the note is already current. They declined moving part 2's text into
part 1.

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

The list of revisions of 2026-11-18 has two statements the source does not
bear out, and the spec follows the source in both.

- **A named session's activity does not hold a restart off for 2 minutes.**
  Two minutes is how recent output must be to count as activity. Activity
  then delays a restart for a changed launch configuration by 30 seconds at
  most. The practice the revision asked for, that the Mayor asks the liaison
  first, matters more for it.
- **The wake's sweep reports a hand gone once, not at every tick.** It mails
  once for each time a charged hand is found without a session
  (`src/wake.rs:337-414` in the pack). The close still removes the charge's
  metadata, for the reason the design gives.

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
| On a start that resumes, do not type the whole prompt in again, or mark it as the city's. The code sends it in the nudge and the documentation says so, while a test's comment describes the full prompt as not delivered again (`cmd/gc/session_reconciler_relaunch_preparedstart_test.go:58-66`). | To file, at low priority: the city no longer resumes, and other cities do. |
| A readiness gate for orders at boot. | native-watch's. |
| A city-wide drain. | native-watch's. |
| After the provider's clear or a compaction, give the session its prompt again. The start hook is bound to `startup`, so nothing restores a prompt the provider discarded, and the recovery line in Gas Town's prompts cannot survive a clear. | To file. |
| An attach to a session that is not running starts it by the resume path, with no prompt and without the agent's wake mode (`internal/session/chat.go:533-670`). | To file, with the observation of 2026-11-17. |
| Let `gc sling` take one session, by its alias, as its target, assigning the bead and nudging the session. Today an assignment to a manual session takes `bd update`. | To file. |
| Expand an agent's arguments for each session, as `work_dir` is expanded, so that a session's name needs no launcher. | To file. Retires the hand's launcher. |
| Closing a manual session releases the work assigned to its id and names and not to its alias, though a claim records such a session under its alias. | To file. Retires the close step the hand command gains. |
| The orphan sweep's liveness probe asks `gc bd show` for the session name a claim records, which is no bead id, so it keeps every bead a manual session claimed as unverifiable, and its summary counts each at every run. | To file, as a report. The design holds whether the sweep keeps such a bead or releases it, since a hand started again is assigned its bead again. |
| A note to self that stands across starts: shown at a start, not shown again at each prompt, and found by a later start without an id kept elsewhere. Today an unread mail is shown at every prompt, and a read one leaves every listing after 60 minutes. | To file. Retires the liaison's way of keeping its note. |
| The pool worker's prompt says `gc runtime request-restart` blocks until the restart; the command's help says it returns at once. | To file, as a correction to the text. |

## Findings met, and their triage

Each is filed in its scope with a stage.

| Finding | Scope | Stage and place |
| --- | --- | --- |
| The Mayor's prompt carries two Mayors. | the city | Accepted, in this change's build: the prompt half. |
| The `gc.mayor` skill and the pack's role are two planning flows, and the review of which is upstream's has not been made. | the city | Waiting, for native-pipeline. New. |
| A resumed standing session gets its start prompt again. | weforge-method | Accepted, in this change's build: fresh starts remove it. |
| A hand the operator works in starts without Remote Control. | weforge-method | Accepted, in this change's build. |
| The restart investigation and its held test. | the city | To be closed with its test unrun, by the operator's third choice. The close is the Mayor's. |
| The Mayor's charge metadata is a second record of the assignment. | weforge-method | Waiting, for native-watch. New. |
| No agent of the city sets a wake mode, the pool's workers included, where every Gas Town agent starts fresh. | the city | Waiting, for native-pipeline. New. |
| The hand command makes the worktree that upstream's `pre_start` could make. | weforge-method | Waiting, for native-pipeline's review of whether it is a rebuild. New. |
| The store's server is killed at a host's shutdown under upstream's unit. | the city | Parked: it came back clean at all three boots of 2026-11-17. New. |

## Parts, in order

The hands come first, then the standing sessions, as the operator ordered the
scope.

1. **weforge-method, the hands.** The hand's manifest, with the fresh wake
   mode and the pack's provider; the launcher and its tests; the hand's prompt
   and its tests; the one statement of the charge's record and the test that
   holds its three users equal; the close's release of the alias's beads; the
   Mayor's role on charging a hand through the hook, on the invariant, and on
   closing a bead a hand holds only by the hand or after the hand's close;
   the test that nothing of the pack's routes to the hand agent; the handover
   skill, which no longer gives a line to paste; the ledger; the decision
   record; and the pack's documents that describe how a hand gets its charge.

   This part's delivery changes every hand's launch configuration, since the
   wake mode, the provider and the command are all part of it. No hand has
   assigned work today, and a hand with none is drained when the pin moves
   and sleeps until something wakes it; it then starts fresh, and a charge
   that lives in its conversation is lost. So before the pin moves, each
   running hand's bead carries its charge's record and is assigned to it, and
   a hand with no bead to hold it is closed first or left to sleep where
   nothing is lost by it.

   A hand whose bead is assigned is not stopped by the pin move, as section 1
   says. It keeps running as it was launched: its old prompt in its
   conversation, the old wake mode, and no launcher. It changes over at a
   seam, which the Mayor picks with whoever works in the hand. The hand
   writes its note on the bead, and a restart is requested for it from
   outside with `gc session reset <alias>`, since the old prompt forbids the
   hand to request one itself. It comes up fresh, through the launcher, on
   its bead. Until then it is a hand of the old kind, and a host restart would
   start it fresh on its bead all the same. Both the assignment and the
   change-over are tasks of the part, which the Mayor orchestrates.

   The delivery also changes the handover skill, which both standing sessions
   have, so it restarts the Mayor and the liaison as well, each resuming its
   conversation with its prompt typed in again, since part 1 leaves their wake
   mode as it is. The texts by which the Mayor asks the liaison first come in
   part 2, and the Mayor gates part 1's delivery by the practice all the
   same, as the operator decided
   ([What the operator chose](#5-part-1s-delivery-is-gated-like-any-other)):
   it hands off, asks the liaison by mail before the pin moves, and moves the
   pin when the liaison answers.
2. **weforge-method, the standing sessions.** The liaison's manifest; its
   prompt, on the note at each pause, the start and what ends a conversation;
   the leave-note skill's fourth step and the fresh-start skill's account of a
   start; the Mayor's role on its start, on the `context cycle` mail, and on
   asking the liaison before a delivery that restarts a standing session.
3. **The city.** The Mayor's wake mode; the Mayor's prompt as one Mayor, in
   the pack if factory-definition has moved it there by then; the two
   exclusions removed from the settings file, and the README's record of them
   removed; the Sessions section of the city's instructions; the pin. Parts 2
   and 3 each change a standing session's wake mode, and part 2 changes
   skills, so each restarts a standing session. Before either delivery the
   Mayor asks the liaison and waits for its answer that its note is current,
   and takes its own restart at a seam. The settings file's change restarts
   nothing: each session runs the hooks it started with until its next start,
   so a hand of the old kind keeps the exclusions until it changes over.

A deploy, where one is needed, is a task of its own.

### What the plan's spike showed, in a scratch city

The design was read from the source. The plan opened with a spike that ran
each behaviour it rests on in a scratch city apart from the live one, on the
city's pins, before any task was written. Its readings, with their evidence,
are in `docs/superpowers/builds/native-continuity-spike/readings.md`, and this
spec states each behaviour as the spike ran it. The sessions ran a stand-in
for Claude that runs the settings file's hooks as Claude does, so the spike
shows what Gas City does and what a session is given. It does not show a
model obeying its prompt, nor a name listed in Remote Control; the
completion below proves those in the city.

1. **A fresh manual session.** A manual session with `wake_mode = "fresh"`
   whose pane was killed was started again by the controller within a
   minute, in a new conversation, with its prompt on the command line and
   the start hook run.
2. **The charge on the hook.** A ready bead in the city's scope with no
   route, assigned to a rig hand's alias before the hand existed, stayed
   assigned through the controller's ticks and a run of the orphan sweep. A
   blocked bead so assigned was not returned by the hand's claim. The hand,
   once started, claimed its bead in its first turn with nothing sent to it,
   and the claim set it in progress. A hand waiting with an empty hook was not
   restarted when it was given its first bead, and claimed the bead when
   nudged. A hand started again found its bead in progress. A suspended
   hand's bead survived the sweep, and the controller woke the hand for it.
3. **A closed hand's beads.** Of two hands closed with upstream's close, the
   one holding a bead in progress left it in progress and assigned to its
   alias through two runs of the orphan sweep, which counted it unverifiable.
   The other's open bead with no route stayed assigned, and its open bead
   routed to another agent was released by the controller within a minute. A
   new hand of each slug took up the bead left to it at its first claim, with
   no new assignment.
4. **One bead, and no routes.** A second bead assigned to a living fresh
   hand whose first had closed started the hand again in a new conversation,
   whose claim took the second bead. A hand's claim returned nothing that was
   unassigned or routed to another agent. A bead routed to the hand agent was
   claimed by no hand, and the controller started sessions of the hand agent
   with no alias for it, one of which claimed it, which is why the invariant
   stands.
5. **The hooks.** A hand under the unchanged hooks got the `context cycle`
   mail at a compaction and was not restarted. A hand's own `gc handoff`
   restarted it in a new conversation with the mail unread at its start, and
   the mail, marked read there, was shown at no later prompt.
6. **The launcher.** A prototype launcher, as the command of a provider that
   inherits from the city's own `claude`, gave its sessions every argument a
   plain hand's session gets, in the same order with the prompt last, and the
   same environment, and Gas City saw them alive. Hands of one slug in two
   rigs and at the city started under three names. A session whose alias it
   could not read started with every argument, under a name that says its
   slug could not be read. A provider of another name than the hand agent's
   added a pool worker at the city and in each rig; named `hand`, it added
   none.
7. **A fresh named session.** A named session in `always` mode with
   `wake_mode = "fresh"` started in a new conversation after a killed pane, a
   handoff and a requested restart, with its prompt on the command line and
   its handoff mail added at the start, and its claim found a bead routed to
   it. A skill added to the pack restarted it within 24 seconds; a change to
   its arguments did once no terminal was attached; a change to its prompt's
   text or to the city's settings file did not. A change of the wake mode
   alone was not run on it: that it restarts a named session, as parts 2 and
   3 rely on, rests on the source (`cmd/gc/cmd_start.go:1771-1773`).
8. **The liaison's note.** A mail to self marked read as it was sent was
   shown neither at the next prompt nor by the start hook. After the
   controller closed it, about an hour on, a fresh start read it whole by the
   id kept in its working directory.
9. **The cut-over.** A running manual session holding assigned work was not
   stopped when its agent's wake mode and then its provider changed. `gc
   session reset <alias>`, run from outside it, started it fresh through the
   launcher, and its first claim took its bead.

The scratch city was stopped and removed when the spike ended, and the live
city was untouched.

### What the build's tests hold beyond the spike

Three behaviours the design states rest on the source and were not run in
the spike. The plan's tests hold each, in a scratch city kept apart from the
live one as the spike's was, before part 1's pin moves.

1. **A released bead assigned again.** A bead released from a closed hand's
   alias, as the close step releases it, and then assigned again to that
   alias, is returned by the claim of a new hand of the same slug. This holds
   the assignment that the charging steps make again when a hand is started
   again.
2. **A change of launch settings alone.** A manual session holding no
   assigned work, whose agent's command or arguments alone change, is
   started again in place and not drained.
3. **The wait after a detach.** A restart for a changed launch configuration,
   held off while a terminal is attached, comes within about five minutes of
   the terminal's detach.

## Completion

The change is complete when:

- a hand whose bead is assigned before it starts begins its work in its first
  turn with no mail sent to it, and, when its pane is then killed, starts
  again by itself, claims its bead and goes on from its last note;
- a hand a person works in appears in Remote Control under its own name at
  its start and again after a restart, says what charge it holds and where
  its last note left off, and waits;
- a hand closed by the pack's command leaves no unclosed bead assigned to it
  and no charge's metadata naming it;
- nothing in the pack routes work to the hand agent, and a test holds it;
- the city's settings file is what Gas City generates, with no exclusion;
- after a restart of the host, the Mayor and the liaison each begin in a new
  conversation with the whole prompt, neither is given its prompt as a turn,
  the Mayor gives its briefing, and the liaison takes up a note that is
  current as of its last finished turn, or says that the last session left
  none;
- the liaison's note is shown in no prompt after the turn that wrote it;
- the Mayor's prompt in the city states one Mayor;
- the ledger exists with its first entries, and the decision record is merged;
- the folded findings are closed by the build, and the new ones stand in
  their scopes with their stages.

The proof of the host's restart is the next deploy that needs one. No restart
is made for the proof alone.

## Left to the Mayor

- When the standing sessions change over, and the seam for it, after the
  liaison's answer that its note is current.
- The amendment of whichever of this change's plan and factory-definition's
  lands second, so that the pack's Mayor carries both.
- Each running hand's assignment before part 1's delivery, and its
  change-over at a seam after it.
- Gating each part's delivery, part 1's included, by asking the liaison
  first and handing off before the pin moves.
- Filing the requests to upstream, in the order the alignment reaches them.
- Closing the restart investigation with its test unrun.

## Left to the planner and the builder

- The prompts' exact words, within the start protocol above, and their tests.
- The exact words of the charge's record, within its fixed first line and its
  three facts, and where the pack states them once.
- The launcher's form: how it is told which program it starts, how it reads
  the rig and the slug from the alias, the name's exact shape, and where it
  logs a failure. The provider's declaration, within the conditions above.
- The commands by which the liaison sends, marks and reads its note, the
  name of the line that holds its id, and the means by which a start knows
  the last session left none.
- What the launcher starts in a city whose own `claude` provider names a
  command of its own.
- Whether any of the pack's programs reads a `gc` command's standard error as
  part of its result, where the warning that fresh standing sessions raise
  would reach it.
- Where among the close's steps the release of the hand's beads sits.
- Whether the Mayor's wake mode is set in an agent manifest in the city or as
  a patch in `city.toml`.
- The decision record's number and title, and the ledger's exact columns.
- Which of weforge-commons' texts describe a hand's charge as a first message,
  and their change in the same delivery.

## Inputs

- The change's brief and the liaison's handover of 2026-11-17, and the
  operator's decisions of that day on the release's record and on the restart
  investigation.
- The operator's answers of 2026-11-18 and the list of revisions that came
  with them, from the liaison's check and an outside review the operator
  brought.
- The plan's spike of 2026-11-18 and its readings,
  `docs/superpowers/builds/native-continuity-spike/readings.md`.
- The specs and plans of personal-pack and factory-definition, for the
  Mayor's prompt's slots and its move into the pack.
- The restart investigation's report of 2026-11-17.
- Gas City's source at `v1.5.1`: the hooks, `gc prime`, `gc handoff`, `gc
  hook`, the session reconciler, the stop paths, and its documentation.
- The Gas Town pack and the core pack at the commits the city pins.
- The record of workers-hands, the change that made the hands' carve-outs,
  and the specs of loop-in-city and liaison-agent, which hold the Mayor's and
  the liaison's handoffs.
- The city's settings file, its pack and city manifests, and its prompts, as
  they ran on 2026-11-17.
