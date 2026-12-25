# What upstream ships

WeForge's standing rule is that upstream Gas City is the anchor: where upstream
already has a mechanism, the city uses it, and a rebuild is kept only with its
reason in [the ledger of departures](departures.md). That rule can be applied
only by someone who knows what upstream has. This document is that knowledge in
one place: every mechanism of the `gc` program, every pack and example in Gas
City's repository, and every pack in its packs repository, each with what it
does, how it is switched on, and whether it works today or is only written
down.

It is a reference. Read the first section for the shape, then look up the
mechanism you are about to build or keep. It says what upstream ships and
whether WeForge's city runs it. It does not weigh WeForge's own mechanisms
against upstream's; each design of the upstream-alignment arc does that for its
own subject.

## What was read

For name and path dependencies during a city move, see [the city identity reading](city-identity.md).

| Source | Version | Notes |
| --- | --- | --- |
| Gas City, the `gc` program and its documents | tag `v1.5.1` | The city runs 1.5.1. Paths such as `cmd/gc/city_runtime.go` are in this source. |
| The core, bd and dolt packs | the city's pin, `2e643dc` | Their content is the same as at `v1.5.1`, which adds only tests and build files. |
| The packs repository, `gastownhall/gascity-packs` | the city's pin, `0b0d962` | Paths such as `gastown/formulas/...` are in this repository. A later checkout, `c6f0a9a` of 2026-11-09, was read for what it changes. |
| The bead store, `bd` | 1.3.2, from its help and its behaviour | Its source was not read. |

Three words give a mechanism's state. **Works** means the source does it.
**Inert** means the configuration is accepted and nothing acts on it.
**Written only** means a document describes it and the source does not do it.
Where a document and the source disagree, the source is followed, and
[the last section but one](#where-upstreams-documents-and-its-source-disagree)
lists the disagreements a reader is most likely to meet.

## The shape: three layers

Upstream watches a city in three layers, and only the first two are part of
every city.

1. **The controller.** One process for each city, hosted by a supervisor for
   the machine, runs a reconcile tick every 30 seconds. It starts sessions
   that should be running, notices the ones that died, restarts them, holds
   back the ones that keep dying, returns the work of dead pool workers, and
   dispatches orders. Upstream states this as an invariant: "All Health Patrol
   operations ... function with only the controller running. No
   user-configured agent role is required." (`engdocs/architecture/health-patrol.md`.)
2. **The core pack's orders.** Fifteen orders, all plain programs with no
   model, run inside the controller: they return orphaned work, close gates,
   mail a person about a gate that waits for them, clean up, and export the
   store. Every city imports the core pack.
3. **A pack's roles, where a city wants them.** Gas Town adds four roles that
   judge with a model: Boot, the Deacon, the Witness and the Dog. Upstream's
   guide for people coming from Gas Town calls them optional: the Deacon is
   "Orchestrator health patrol + config thresholds; optionally a configured
   agent. You tune thresholds, not run a role", and the Witness is "optional
   pack behavior" (`docs/getting-started/coming-from-gastown.md`). No name of
   a role appears in the program's source.

What none of the three layers does is in
[What upstream does not have](#what-upstream-does-not-have).

## The controller and the supervisor

### The supervisor, and who restarts it

| Mechanism | What it does | State |
| --- | --- | --- |
| The supervisor | One process for the machine hosts a controller for each registered city. `gc supervisor status`, `logs`, `reload`, `stop`, `install`, `uninstall`. | Works |
| The service unit `gc supervisor install` writes | For systemd: `Restart=always`, `RestartSec=5s`, `KillMode=process`, and the preserve setting below. It sets no watchdog interval. (`cmd/gc/cmd_supervisor_lifecycle.go:1688-1714`.) | Works |
| A unit the operator writes | With `GC_SUPERVISOR_SYSTEMD_UNIT` set, `gc` writes no unit and goes through `systemctl`; the operator's unit owns the restart policy. WeForge's city runs this way. | Works |
| systemd notifications | The supervisor sends `READY=1` once it serves, `WATCHDOG=1` after each completed reconcile of the cities, and `STOPPING=1`. A city's controller runs beside that reconcile, so the signal does not cover a controller that hangs. They are used only by a unit that sets `Type=notify` and a watchdog interval, which upstream's own unit does not. (`cmd/gc/cmd_supervisor.go:1325-1332`, `internal/sdnotify/sdnotify.go`.) | Works, unused by upstream's unit |
| The previous exit | Each start emits `supervisor.started` with `previous_exit` of `clean`, `crash` or `unknown`, read from a token the last clean stop left. `supervisor.shutdown_requested` records who asked and in which mode. Both go to the supervisor's own event log in its runtime directory, not to a city's (`cmd/gc/cmd_supervisor.go:1433-1437`, `internal/supervisor/restartcause.go`). | Works |
| A city's runtime that panics | The supervisor stops that city's sessions, waits from 10 seconds doubling to 5 minutes, and starts it again. No event marks it. | Works |
| Binary drift | A supervisor older than the installed `gc` is restarted only when someone runs `gc start`. Nothing watches for it. | Works |

### The tick, and the order of a boot

The tick runs every `[daemon] patrol_interval`, 30 seconds by default, and
sooner when a sling, a drain acknowledgement or a kill pokes it. Within a tick
the order is: orders are dispatched, then sessions are reconciled
(`cmd/gc/city_runtime.go:1128-1530`). On the tmux provider a dead session is
therefore noticed within one interval.

A boot runs in this order (`cmd/gc/city_runtime.go:618-760`):

1. The adoption barrier gives a session record to every session still running.
2. **Orders are dispatched**, before any session is reconciled. The source
   says why: a cold start's reconcile can take minutes, and due orders should
   not wait behind it. Nothing lets an order wait for the city to be ready.
3. Work that lost its route is routed again.
4. Sessions are reconciled: dead ones are cleaned up, and the ones that should
   run are started.
5. Convergence loops a crash interrupted are recovered.
6. The city reports that it has started.

Before the run loop, each pool's `on_boot` hook returns work its dead workers
held ([below](#recovering-what-a-stop-cut-off)). The controller's trackers of
idleness, drains and order dispatch are in memory and are lost at a restart;
quarantine counters and the pacing of nudges are on the session's record and
survive.

### Sessions

| Mechanism | What it does | State |
| --- | --- | --- |
| A named session | A pack declares it by name. `mode = "always"` keeps it running; `on_demand` starts it for work. An always-on named session is exempt from `idle_timeout` and `max_session_age`. | Works |
| A manual session | `gc session new <template>`. Kept until closed. | Works |
| A pool session | An agent with `min_active_sessions` and `max_active_sessions`; the controller starts and stops sessions to meet demand counted by `scale_check`. | Works |
| The wake mode | `resume`, the default, starts the provider in the same conversation. `fresh` starts a new one at every start. `[agent_defaults] wake_mode` is parsed and never applied. | Works; the default key is inert |
| The awake set | Each tick computes which sessions should run, from named sessions, demand, assigned work, an attached terminal, a pending prompt, a ready wait and a pin, and then applies idle sleep, holds and quarantine (`cmd/gc/compute_awake_set.go`). A session with open assigned work is wanted awake. | Works |
| Idle sleep | `[session_sleep]` classes and an agent's `sleep_after_idle` drain an idle session to sleep, to be woken later. | Works |
| `idle_timeout` | Stops and restarts a session with no activity for the time given. Held off by a pending prompt, by assigned work and by a hold. | Works |
| `max_session_age` | Restarts a session older than the age given, once it is idle. | Works |
| `gc runtime heartbeat` | A session holds off its own idle and age timers for 45 minutes. It is not a sign of life to the controller. | Works |
| Pin, suspend, wake, reset, kill, close | `gc session pin|unpin|suspend|wake|reset|kill|close`. `reset` and `gc runtime request-restart` start the session again in a new conversation. `close` releases the session's work, by its id and names and not by its alias. | Works |
| Suspension of a city, a rig or an agent | `gc suspend`, `gc rig suspend`, `gc agent suspend`. A suspended identity is drained, and orders for a suspended city or rig are skipped. It does not wait for running work. | Works |

### Noticing a stopped session

| Mechanism | What it does | State |
| --- | --- | --- |
| The liveness check | Each tick compares the session records with what the provider reports running. No PID files. | Works |
| A crash | A session whose pane lives while its agent process is dead is a zombie: the controller captures the pane's last lines and emits `session.crashed` once for the episode. That is the event's only emitter (`cmd/gc/session_reconciler.go:2692-2727`). A session whose pane is gone altogether is marked `runtime-missing` and started again, and no `session.crashed` is emitted for it. | Works |
| Quarantine of a crash loop | A session that dies within 30 seconds of its start, five times, is held for 5 minutes. Three deaths between 30 seconds and 5 minutes do the same. The counts are on the session's record. **No event is emitted**; `session.quarantined` is registered and has no emitter. It shows only in the session's metadata and in `gc doctor`. (`cmd/gc/session_reconcile.go:483-880`.) | Works, silent |
| A rate-limit screen | A dead session whose pane shows the provider's rate-limit screen is held for 30 minutes and no crash is counted. | Works |
| A provider's terminal error | A dead session whose pane shows an error that will not pass is marked and left out of pool sizing. | Works |
| Start failures | Consecutive failures to start are counted on a record that `gc doctor` shows. Nothing is sent. | Works, silent |
| The circuit breaker for a named session | Off by default. With `[daemon] session_circuit_breaker`, a named session restarted too often without progress is not started again until a reset. It logs one line and emits no event. | Works, opt-in |
| `[daemon] max_restarts` and `restart_window` | Documented as the crash-loop quarantine. In the source they bound the retries of startup steps and feed the breaker's defaults; the quarantine is the mechanism two rows up. | Written only, as quarantine |
| Sweeps of leftovers | Each tick removes records of dead runtimes, stops runtimes whose record is closed, and kills agent processes that belong to no record. | Works |

### Alive but not working

| Mechanism | What it does | State |
| --- | --- | --- |
| **A session waiting on a prompt** | The tmux provider reads the last 40 lines of a pane for Claude Code's approval dialog: a question of the form `Do you want to ...?` or `Approve edits?` above a numbered menu. The controller keeps such a session awake and holds every destructive action off it: the drain for changed configuration, the idle and age timers, and the stall timeouts. A nudge is queued and not typed into the prompt. The supervisor's API lists the waiting sessions of a city (`GET /v0/city/{city}/pending`) and answers one by its option's label (`POST .../session/{id}/respond`). **Nothing is told**: no event, no mail, no command, no time limit. Only Claude's dialog is read, and the source notes that its layout can drift. (`internal/runtime/tmux/interaction.go`.) | Works, silent |
| The stall timeouts | `[session] progress_stall_timeout` restarts a session that holds no work and has been silent for the time given, and `claim_holder_stall_timeout` one that holds work in progress. Both are settings of the whole city, off unless set, and at least 5 minutes. Neither acts on a session that is attached, waiting on a prompt, just started or on a provider marked unhealthy, nor on a pinned named session, which is protected from every restart it did not ask for (`cmd/gc/session_reconciler.go:3080-3096`). A pinned named session is also not restarted for a changed configuration. | Works, opt-in |
| A claimed step that never runs | A pool worker that holds a step and sits idle is nudged again, a bounded number of times; then the controller emits `execution.step_stalled` and drains it. | Works |
| Work nobody claimed | A pool worker given work it has not claimed is nudged again after 90 seconds, three times at most. | Works |
| A drain nobody acknowledged | The session is reminded every 10 minutes, three times, and then stopped by force, with `session.drain_stop_escalated`. | Works |
| The provider's health | A pack may write `.gc/cache/provider-health.json`; the controller then starts nothing on a provider marked red and emits one alert for the episode. Nothing upstream ships writes the file. | Works, with no writer |

### Recovering what a stop cut off

Work lives in the store, and a session finds its own at its start: the first
tier of the default work query is work in progress that is assigned to it,
which upstream calls crash recovery.

| Mechanism | What it does | State |
| --- | --- | --- |
| A pool's `on_death` hook | When a pool session that ran at the last tick is gone, its work in progress is returned to open and unassigned. | Works |
| A pool's `on_boot` hook | At the controller's start, work in progress that is routed to the pool and unassigned is returned to open. | Works |
| The release of orphaned assignments | Each tick, work that carries a route and whose assignee is no open session is returned to open; `bead.dead_assignee_reopened`. It leaves alone work with no route, whatever its state. | Works |
| A stranded worker | A pool session whose runtime is gone while it holds work emits `session.stranded`, and after 2 minutes the controller returns the work and closes the session. | Works |
| Route recovery | Work that lost its route gets it back from what the work itself records, at each tick for changed work and in an hourly scan. A bead that fails twice is quarantined, which `gc doctor` shows. | Works |
| Stale claims | With `auto_reclaim_stale_claims` on an agent, a claim blocked by a stale assignee is reclaimed. | Works, opt-in |
| The core pack's orphan sweep | [Below](#the-core-pack). | Works |

Two limits bear on a city with standing sessions and manual ones. The releases
above act on pool work: work held by a named or a manual session that stopped
is not returned by them, and the session's close releases work by its id and
names and not by its alias. And no timer acts on a bead that has been in
progress too long while its session is alive and active.

### Stops, restarts and drains

| Mechanism | What it does | State |
| --- | --- | --- |
| The preserve path | A signal to the supervisor under upstream's unit stops it without touching a session or the store's server, so that a restart of the service finds the panes again. A host restart kills the panes with the host. | Works |
| The destructive path | `gc stop`, `gc restart` and a stop over the supervisor's socket mark each active session `city-stop`, interrupt it, wait `[daemon] shutdown_timeout` (5 seconds), kill what is left, and stop the store's server. Pool sessions are stopped at once. Nothing is sent to a session first. | Works |
| A drain | `gc runtime drain <session>` asks one session to stop; the session must look for the request itself, and `drain-ack` releases its claims. **There is no drain of a city, a rig or a template.** A design for one, `gc session drain-all`, is in upstream's archive and was not built. | Works for one session |
| `gc reload` | The controller reads its configuration again. A session whose launch configuration changed is drained and started again, unless `--soft`. | Works |
| `gc rig restart` | Kills one rig's sessions; the controller starts them again. | Works |
| What a restarted session is told | Its prompt, a line with the city, the agent and a time, its handoff mail if it left one, and its unread mail. **Nothing says that it was restarted, why, or what was cut off.** | Works |
| What anyone else is told | Nothing is mailed or nudged when a session crashes, is quarantined or is restarted, or when the supervisor or a controller restarts. The events below and the supervisor's log are the whole of it. | By design |

No hook upstream installs runs when a session ends, for any provider. A stop
is seen only by the controller.

### Events

Every event is a line in `.gc/events.jsonl`, read with `gc events` (`--watch`,
`--seq`, `--type`, `--after`), over the API as a stream, and by orders that
trigger on an event. `gc events --watch` needs the city's API, so it fails
while a city is still starting. The log rotates at 256 MiB.
`docs/reference/events.md` has the complete list. These are the ones a watch
would read:

| Event | Emitted when |
| --- | --- |
| `session.woke`, `session.stopped`, `session.draining`, `session.undrained` | A session is started, stopped, asked to drain or released from a drain. `session.woke` carries no reason. |
| `session.crashed` | A zombie is found: the pane lives, the agent process is dead. |
| `session.stranded` | A pool session's runtime is gone while it holds work in progress. |
| `session.idle_killed`, `session.max_age_killed` | The idle or the age timer stopped a session. |
| `session.cold_start_timeout`, `session.reset_stalled`, `session.wake_refused`, `session.unknown_state` | A pool session's start ran past its deadline, a reset's start is overdue, a wake someone asked for was refused by a hold or a quarantine, or a session record holds a state the controller does not know. |
| `session.drain_acked_with_assigned_work`, `session.drain_stop_escalated`, `session.pool_slot_retired_at_drain_deadline` | A session acknowledged a drain while it still held work, or a drain had to be forced. Upstream's comment on the first: "pack-level subscribers own the recovery policy". |
| `session.work_query_failed` | A session's search for work failed or timed out. |
| `execution.step_stalled`, `execution.claim_window_expired` | A claimed step never ran, or a claim arrived after its window. |
| `bead.dead_assignee_reopened`, `bead.claim_rejected`, `bead.claim_released` | Orphaned routed work was returned, or a claim was lost or undone. |
| `bead.created`, `bead.updated`, `bead.closed` | The store's changes. The core pack's event orders run on them. |
| `order.fired`, `order.completed`, `order.failed`, `order.skipped`, `order.suppressed` | An order's run. For a formula order, `completed` means its work was created, not finished. |
| `control.stalled`, `provider.health_gate_alert` | The control dispatcher is stuck, or a provider was marked red. |
| `supervisor.started`, `supervisor.shutdown_requested`, `controller.started` | The supervisor's and a city's starts. The first two are in the supervisor's own log. `controller.started` is in the city's and carries nothing beside the fact. A supervised city emits no `controller.stopped`. |
| `city.suspended`, `city.resumed`, `convoy.closed`, `mail.*`, `events.rotated` | As named. |
| `session.quarantined`, `session.suspended` | **Never**: both are registered and have no emitter. |

### Orders

An order is a file in a pack's `orders/` that the controller runs by a
trigger. An `exec` order runs a program inside the controller; a `formula`
order creates work for a pool.

| Mechanism | What it does | State |
| --- | --- | --- |
| `cooldown` | Due when the interval has passed since the last run's start, failed runs included. | Works |
| `cron` | Five fields, with ranges, steps and a time zone; a missed occurrence is caught up once. | Works |
| `condition` | Due when a shell check exits 0. Checks run eight at a time, each within `check_timeout`, 10 seconds by default. | Works |
| `event` | Due when an event of the named type follows the order's cursor. For a program the controller writes the cursor at the head of the whole log before the program runs, and passes it no event: the program learns that something happened and not what, and a run that fails has spent its events (`cmd/gc/order_dispatch.go:1858-1897`). With no earlier run the cursor is 0, so a first run fires on the log's whole history. The core pack's own event orders read the recent events again and keep their own state. | Works |
| `manual` | Run only by `gc order run`. | Works |
| `webhook` | Run by the supervisor's webhook receiver. | Works |
| The budget for a tick | At most `max_dispatches_per_tick`, 4 by default, of the cooldown, cron and event orders fire in a tick, in rotation. **Due condition orders are outside the budget.** | Works |
| The single-run gates | An order does not fire while its last run's tracking record or work is still open. | Works |
| A failure | Recorded as `order.failed` with the end of the output. **A failed order is not retried**; it waits for its next trigger. An order can declare itself skipped or partial through `GC_ORDER_OUTCOME_FILE`. | Works |
| Timeouts | 300 seconds for a program and 30 for a formula's creation, bounded by `[orders] max_timeout`. | Works |
| `reserved_dispatch` | Declares an order eligible for a reserved lane. Nothing reads it. | Inert |
| The order commands | `gc order list|show|run|check|history|sweep-tracking|sweep-nudge-mail`. | Works |

### Waits and gates

| Mechanism | What it does | State |
| --- | --- | --- |
| A session's wait | `gc session wait <session> --on-beads <ids> [--any] [--note <text>] [--sleep]` records that a session waits for beads to close. The controller checks each tick, wakes the session and queues it a nudge carrying the note. `--sleep` lets the session sleep meanwhile. `gc wait list|inspect|cancel|ready`. Only the closing of beads can be waited for: there is no wait on a time or an event. | Works |
| A gate in the store | `bd gate create --blocks <bead> --type human|timer|gh:run|gh:pr`. A gate is a bead that blocks another until it closes. `bd gate check` closes a timer gate when its time has passed, a `gh:run` gate when the workflow run succeeded, and a `gh:pr` gate when `gh pr view` reports the pull request merged; it escalates a failed run and a pull request closed unmerged. The repository is in the gate's metadata. It reads GitHub through the `gh` program's own login. | Works |
| The gate sweep | The core pack's order runs the check for timer and GitHub gates. Its GitHub line ends in `|| true`, so a failing read of GitHub is hidden. Gates of type `bead` are skipped. | Works |
| A human gate | Nothing evaluates it; a person closes it. The core pack mails whoever it is addressed to when it is made, and again each hour while it stays open. | Works |
| A gate in a formula | `[steps.gate]` makes a gate bead that blocks its step. Its `type` is not validated, the program records no gate type on the bead, and upstream's specification lists the types under "Accepted But Inert": "no bundled watcher acts on them. Zero bundled formulas use `gate`" (`docs/reference/specs/formula-spec-v2.md`, section 4). | Inert as to type |
| Deferral | `bd defer <bead> [--until <time>] [--reason <text>]` sets work aside: it leaves the ready list and, with a time, returns by itself. | Works |
| A convergence gate | `gc converge create --gate manual|condition|hybrid`: a loop that waits for approval or a script. For version 1 formulas only. | Works |

No pack upstream ships makes a `gh:pr` gate. How Gas Town waits for a pull
request's merge is under [gastown](#gastown) below.

### Work

| Mechanism | What it does | State |
| --- | --- | --- |
| The hook and the claim | `gc hook` lists a session's work; `gc hook --claim` takes one bead: its own work in progress first, then ready work assigned to it, then unassigned work routed to its agent. | Works |
| The sling and the route | `gc sling <target> <bead or formula>` routes work to an agent by `gc.routed_to`. Its target is an agent, not one session. | Works |
| Pools | Demand counted by `scale_check` starts sessions up to the agent's maximum; excess sessions are drained. | Works |
| Convoys | `gc convoy create|list|status|add|close|check|stranded|land|delete|control`. A convoy whose children are all closed is closed by the controller. `gc convoy stranded` lists ready work with no worker, on request only. | Works |
| Molecules and wisps | A formula's run is a molecule; a wisp is an ephemeral one. Version 2 formulas compile to a graph of beads with control beads for retries, checks, fan-out and drains. | Works |
| The control dispatcher | The core pack's one agent, a program and not a model, works the control beads of version 2 formulas. The controller restarts it out of turn. | Works |
| Retries and checks | `[steps.retry]` runs a failed attempt again when its failure is classed transient. It acts on an attempt that closed, not on a session that died holding one. `[steps.check]` runs a script after each attempt. | Works |
| Wisp cleanup | Off unless both `[daemon] wisp_gc_interval` and `wisp_ttl` are set; closing abandoned roots is a dry run unless an environment switch is set. | Works, opt-in |
| Review quorum | The library `internal/reviewquorum` has no caller; the core formula `mol-review-quorum` runs two reviewers and a synthesis by prompt. | Library only |

### Mail, nudges, handoff and priming

| Mechanism | What it does | State |
| --- | --- | --- |
| Mail | A message is a bead. `gc mail send|inbox|read|peek|reply|mark-read|archive|thread|count|check`. `--notify` asks for a turn in the recipient and can wake a sleeping one; `--all` sends to every live session; `--dedup <key>` suppresses a repeat while the first is unarchived. Mail to `human` goes to an inbox with no session behind it. | Works |
| What a mail's life is | Unread until read; a read mail is closed after `[mail] retention_ttl`, 60 minutes by default, and then appears in no listing. | Works |
| Nudges | `gc session nudge <session> <text>` types text into a session, at once, at its next idle moment, or from a queue. The queue is leased, retried five times and then dead-lettered. | Works |
| The nudge poller | One detached process for each session delivers its queued nudges. `[daemon] nudge_dispatcher = "supervisor"` moves delivery into the controller. | Works |
| The handoff | `gc handoff` mails the session itself and asks for its restart in a new conversation. `--auto` only mails, for the hook before a compaction. `--target` mails another session and kills it so that it starts with the mail waiting. | Works |
| Priming and the hooks | Upstream installs hooks for the providers it supports, Claude and Codex among them, that run `gc prime --hook` at a start, `gc handoff --auto` before a compaction, and `gc nudge drain --inject` with `gc mail check --inject` at each prompt. The last two deliver queued nudges, a clock line, advice at 60 and 80 percent of the context, and up to three unread mails. | Works |
| Escalation | There is no `gc escalate`. The core pack's `escalate.sh` mails `GC_ESCALATION_RECIPIENT`, `human` unless a city sets it. Given an incident's key it sends again only when the incident changes or a day has passed, and forgets the incident when told it is resolved. Its header states its use and how a pack overrides it, and the dolt pack calls it. | Works, as a script |
| External messaging | The API carries messages to and from chat services through adapters that the Slack and Discord packs supply. | Works, with a pack |

### Storage

| Mechanism | What it does | State |
| --- | --- | --- |
| The store's providers | `bd` on Dolt by default, a file store, or a script. A city has one scope and each rig its own. | Works |
| Storage classes | `[storage]` can move sessions, messages, orders and nudges out of the work store into another binding. | Works |
| The store's health | `gc beads health`, run by the core pack every 30 seconds, checks the provider and tries to recover it. | Works |
| Export and backup | The core pack exports each scope to a git archive every 15 minutes. `bd` writes its own backups and never prunes them; `gc doctor` warns at 5 GB. | Works; no retention |
| The maintenance loop | `[maintenance.dolt]` is meant to snapshot and collect the store weekly and mail on failure. In 1.5.1 it starts in an observe-only mode and does neither. | Inert |

### The API, the dashboard, usage and logs

| Mechanism | What it does | State |
| --- | --- | --- |
| The supervisor's API | 127 routes: health and readiness, sessions (list, transcript, stream, wake, stop, kill, respond), pending prompts, events, orders, mail, waits, usage, external messaging. Nudges have no route. | Works |
| The dashboard | A web application embedded in `gc`, served by the supervisor. | Works |
| Usage | Tokens, estimated cost and running time are appended to `.gc/usage.jsonl`; `gc costs` sums them by run. Nothing reads a subscription's meter or reports unused capacity. | Works |
| Telemetry | Metrics and logs over OTLP when an endpoint is set, among them counts of starts, crashes, quarantines and idle kills. | Works, opt-in |
| Traces and logs | `gc trace` for the reconciler, pruned at 7 days and 1 GiB. The supervisor's log is archived at a start once it passes 64 MiB. | Works |

### `gc doctor`

`gc doctor` runs on request or at `gc start`; the controller does not schedule
it. Its checks include: the controller and the supervisor's API, sessions that
should run and do not, zombie and orphan sessions, start failures, orders that
have stopped firing (`order-firing-current`) or that fail repeatedly
(`order-outcome-healthy`), the events log's size, unconfirmed nudges, the
store, backups and Dolt, each rig's checkout, and route-recovery quarantine. A
pack adds checks under `doctor/`. Every check reports; few repair.

### Files under `.gc` that only grow

| File | Whose | Removed by |
| --- | --- | --- |
| `.gc/nudges/pollers/<session>.pid.lock` | The nudge poller's lock, one for each session or agent key ever polled. | **Never, on purpose**: the source says removal would race a process acquiring the lock (`cmd/gc/cmd_nudge.go:3452-3457`). |
| `.gc/nudges/pollers/<session>.pid` | A poller's PID. | The poller at a clean exit, a reap when a nudge is next queued for a running session, and every stop of the city. |
| `.gc/session-name-locks/<hash>.lock` | A lock for each session name or alias ever reserved. | Nothing. |
| `.gc/sessions/<session>/` | A session's start and nudge diagnostics. | Nothing. |
| `.gc/usage.jsonl` | Usage facts. | Nothing. |
| `.gc/events.jsonl.archive-*.gz` | Rotated events. | Only when `[events.rotation] archive_retain_age` is set. |
| `.gc/nudges/state.json` | The nudge queue; its counters of skipped dispatches never reset. | Entries are pruned in the file. |

## The packs in Gas City's repository

### The core pack

`internal/bootstrap/packs/core`. Every city imports it, and WeForge's city
does. It ships no role: its one agent is the control dispatcher.

| Order | Trigger | What it does | Whom it tells |
| --- | --- | --- | --- |
| `beads-health` | every 30 s | Checks the store's provider and tries to recover it. | No one |
| `gate-sweep` | every 30 s | Closes timer and GitHub gates that are met. | Whatever the store's escalation does |
| `orphan-sweep` | every 5 min | Returns work in progress to open when its assignee is no agent and no open session, after asking whether the holder is another city's. It salvages no worktree, and keeps as unverifiable a bead whose claim it cannot check. | Mails `GC_ESCALATION_TARGET`, by default `human`, when it has released something |
| `spawn-storm-detect` | every 5 min | Flags a bead that keeps returning to the pool. | Mails the same target once |
| `reaper` | every 30 min | Closes stale wisps and abandoned workflow roots, purges old closed wisps, closes old issues in the city's scope, prunes drained sessions. | One incident through `escalate.sh` |
| `wisp-compact` | every hour | Deletes expired ephemeral beads; one that is still open past its time is made permanent. | No one |
| `cross-rig-deps` | every 5 min | Turns a satisfied block across rigs into a plain relation. | No one |
| `notify-on-human-gate-creation` | `bead.created` | Mails the addressee of a new human gate. | The gate's assignee, else `human` |
| `renudge-stale-human-gates` | every 5 min | Mails again for a human gate open longer than an hour, once an hour. | The same |
| `nudge-on-route` | `bead.updated` | Nudges the agent a bead was just routed to. | The target, by nudge |
| `cascade-nudge-on-blocker-close` | `bead.closed` | Nudges the assignee of each bead a closed bead was blocking. | The assignee, by nudge |
| `nudge-mail-sweep` | every 5 min | Closes delivered nudges and read mail past their time. | No one |
| `order-tracking-sweep` | every minute | Closes tracking records of orders that never finished, and deletes every closed one past its age beyond each order's last ten, with no batch limit. | No one |
| `jsonl-export` | every 15 min | Exports each scope to a git archive; halts when the count of records jumps. | `escalate.sh` on a jump or three failed pushes |
| `prune-branches` | every 6 h | Deletes merged `gc/*` branches in each rig. | No one |

The pack also ships the pool worker's prompt and the graph worker's, seven
formulas (`mol-do-work`, `mol-polecat-base`, `mol-polecat-commit`,
`mol-polecat-report`, `mol-scoped-work`, `mol-review-quorum`,
`mol-prompt-synth`), the seven `gc-*` skills, the claim protocol's fragment,
hook overlays for eleven providers, `escalate.sh`, and a doctor check for the
programs it needs. Its formulas mail `human` when a worker is blocked.

WeForge's city sets the recipients of their escalations to the Mayor, and
changes the intervals of `beads-health`, `gate-sweep` and
`order-tracking-sweep` and the reaper's age for issues as
[the ledger of departures](departures.md) says.

### The bd and dolt packs

`examples/bd` and `examples/bd/dolt`. The city imports both. `bd` supplies the
store's provider script and a doctor check. `dolt` supplies the `gc dolt`
commands (`health`, `status`, `sync`, `compact`, `cleanup`, `recover`,
`restart`, `rollback`, `logs`, `sql` and others), a pool agent named `dog` for
its one formula order, and these orders:

| Order | Trigger | What it does | Whom it tells |
| --- | --- | --- | --- |
| `dolt-health` | every 30 s | Fails when the store's data plane is in a critical state. WeForge's city runs it every 2 minutes ([the ledger](departures.md)). | No one |
| `dolt-remotes-patrol` | every 15 min | Pushes each database to its configured remotes; a proxied store's only with [#7866](https://github.com/gastownhall/gascity/pull/7866), which is on `main` and in no release up to `v1.5.3`. | No one |
| `mol-dog-backup` | every 6 h | Backs up each scope and copies the backup offsite. | `escalate.sh` |
| `mol-dog-compactor` | every 2 h | Flattens the store's history. | Mails `mayor` when a database is quarantined |
| `mol-dog-doctor` | every 5 min | Probes the server: connections, latency, disk, orphan databases, the backup's age. | `escalate.sh`, critical when the server is unreachable |
| `mol-dog-phantom-db` | every hour | Finds database directories that cannot be served. | `escalate.sh` |
| `mol-dog-stale-db` | cron, every 4 h | A dog removes orphaned test databases, within a limit. | Mails the escalation recipient |

At `v1.5.1`, on a city whose Dolt servers `bd` runs (`dolt_mode`
`proxied-server`, as in WeForge's), `dolt-health`, `dolt-remotes-patrol`,
`mol-dog-compactor`, `mol-dog-doctor` and `mol-dog-phantom-db` do nothing and
exit 0.

### The examples

| Example | What it is |
| --- | --- |
| `examples/gastown` | A city that imports the core, bd and gastown packs. At `v1.5.1` the gastown pack itself is in the packs repository; the example adds a `max_session_age` of 6 hours to its Mayor, Deacon and Boot. |
| `examples/swarm` | A flat pack: a Mayor, a Deacon, coders and one committer, with no formula and no order. Its Deacon's whole prompt is to check that sessions exist and to mail the Mayor about a stall. |
| `examples/lifecycle` | A scripted demonstration with no model: a polecat and a refinery run from YAML scripts. |
| `examples/hyperscale` | One pool of up to 100 scripted workers on Kubernetes. |
| `examples/storage` | A `city.toml` that shows the storage classes. No agent. |
| `examples/t3bridge-gastown` | Two small packs that exercise the T3 session provider. Its `gastown` is another pack of the same name. |
| `contrib/` | Kubernetes images and manifests with a small pack, provider scripts for beads, events, mail and sessions, a chat interface for a Mayor, and bridges to iMessage and Telegram. Upstream supports them less than `gc`. |

None of the examples is imported by WeForge's city.

## The packs in the packs repository

Sixteen packs are in the repository's registry. WeForge's city imports
`gascity`, `gascity/roles` and `superpowers`.

### gastown

Gas Town is upstream's worked example of a coding city, and the only pack with
roles that watch. Its agents all start fresh. Its mechanical housekeeping is
the core pack's: the pack's own text says so.

| Role | Kind | What it watches | How it is woken | What it does on a problem | What it never does |
| --- | --- | --- | --- | --- | --- |
| **Boot** | a named session of the city, always on | Only the Deacon: its pane, the age of its patrol's record, its unread mail. It judges, with no fixed thresholds. | The controller keeps it; it ends its turn after each look, and an idle timeout of 15 minutes cycles it. | Nudges the Deacon once; at the next look, files a warrant for the Dogs. | Kill or restart the Deacon, start a dead one, watch anyone else, or mail anyone. |
| **The Deacon** | a named session of the city, always on | Witnesses, by a mechanical heartbeat check and by judgment; refineries; Dogs; any session with open work assigned and no change for about 30 minutes; leaked agent processes; the store; `gc doctor`. | The controller keeps it; each patrol creates the next and ends its turn. | Nudges, then files a warrant. Kills leaked processes itself. Mails the Mayor only for a systemic problem: the store unreachable, a finding of the doctor it cannot settle, stuck agents across rigs. | Start, stop or restart an agent, recover a rig's beads, kill an agent, write code. |
| **The Witness** | a named session of each rig, always on | Beads whose worker is gone; the refinery's queue; polecats that are alive and not progressing; mail asking for help. | The same loop; a `max_session_age` of 5 hours. | Recovers an orphaned bead: pushes work that was not pushed, closes a bead whose branch already merged, returns the rest to the pool. Files a warrant for a stuck polecat. Wakes the refinery when a pull request is due a check. Mails the Mayor about what it did not expect. | Write code, kill or start an agent, discard work that was not pushed. |
| **The Dog** | a pool of the city, none to three | Nothing of its own: it carries out warrants. | A warrant routed to the pool. | The shutdown dance: nudges the target three times over seven minutes, pardons it if it answers or shows progress, otherwise `gc session kill`, after which the controller starts the session again. Nudges whoever asked with the outcome. | Mail, except to the Mayor when a kill fails. |

A warrant is a bead labelled `warrant` that names its target, the reason and
who asked, routed to the Dogs. It is the roles' one contract, and "No agent
kills anything directly" (`gastown/formulas/mol-shutdown-dance.toml`). The
Mayor receives every escalation by mail and is the top of the pack's chain.
Crew, the workers a person works with, are declared by the city and are
watched by no one, as the crew prompt says.

Three things in the pack's own record show what the shape costs. The Deacon's
prompt lists duties, closing gates among them, that its patrol does not do and
the core pack's orders do. The Witness's patrol loop has died while its
session stayed healthy, for 14 to 63 hours, with no alert; the pack added
`gc gastown witness-heartbeat-check`, a program, for the Deacon to run. And an
earlier Boot that exited after each look was started again about 500 times an
hour.

**How Gas Town waits for a pull request's merge.** The refinery opens the pull
request and records it on the work with `gc gastown pr-merge-reconcile
record`; the work goes to `blocked`. A blocked bead is no demand, so the
Witness wakes the refinery whenever a check is more than 10 minutes old. The
refinery then runs `gc gastown pr-merge-reconcile`, which reads the pull
request with `gh pr view` and closes the work only when GitHub reports the
merge and the merge commit is on the target branch. A pull request closed
unmerged, or merged with a head it did not validate, stays blocked and is
mailed to the Mayor. It reads GitHub with the `gh` program's login or a token
from the environment, supports no other forge, and does not read what is
written on a pull request.

The pack also ships the refinery, the polecat and the Mayor with their
prompts and patrols, the formulas `mol-idea-to-plan`, `mol-review-leg` and
`mol-digest-generate`, one order (a daily digest for the Mayor, which counts
starts, crashes and warrants), the commands `status` and
`task-artifact-cleanup`, tmux themes, and its tests.

### gascity and gascity/roles

`gascity` is the base for running a build: the `build-base` contract and its
default `build-basic`, the `build-from-*` entry points, `implement`,
`publish`, review and gap-analysis formulas, GitHub adapters for issues and
pull-request review, the command `gc gc claim`, and the `gc.mayor` skill.
`gascity/roles` is the fourteen worker agents its formulas route to, each of
whose prompts is one shared fragment: claim, work, close with an outcome,
drain. Neither pack has an order, a doctor check, or anything that watches,
restarts, recovers or meters. Their human gates park a session with
`gc session wait --sleep --on-beads` and mail `human` once.

### The methodology packs

`superpowers`, `bmad`, `compound-engineering` and `gstack` each import
`gascity`, carry an upstream methodology's skills, declare worker agents, and
supply a build formula that extends `build-base`. None has an order or a
watcher.

### The packs that reach GitHub or a person

| Pack | What it ships | What bears on a watch |
| --- | --- | --- |
| `github` | A webhook receiver and a GitHub App's identity: it mints short-lived installation tokens and passes them to its orders as `GH_TOKEN`. Two orders every 5 minutes sweep recent comments and refresh the App. Commands to comment, push and open a pull request as the App. | It acts on comments addressed to the city. It does not wait for a merge; a city could write a rule for a pull request's close. It needs a public endpoint. |
| `oversight-rig` | A `project-lead` in each rig, always on, that triages its rig and writes rollup beads. An order nudges the leads every 15 minutes. A condition order delivers each rollup marked `severity:escalate` to a person once, through the city's Slack adapter. | Upstream's worked example of escalating to a person by a program: a bead, a label, a condition order and an outbound message. |
| `pr-review` | Formulas to adopt, iterate on, revert and diagnose a pull request. | It waits on a pull request's checks with `gh pr checks --watch`, and its human gate is a step a person closes. The Mayor merges. |
| `pr-pipeline` | Six formulas for the author's side of a pull request. | It opens a pull request and waits for nothing. |
| `slack-mini`, `slack-channel`, `slack-full`, `discord` | Chat adapters in three tiers for Slack and one for Discord: from a mention that reaches the Mayor up to rooms, identities and slash commands. | The road by which upstream reaches a person outside a session. |

### The rest

| Pack | What it ships |
| --- | --- |
| `cass` | A prompt fragment and a skill for searching past sessions with the `cass` program. |
| `profiler` | Commands and formulas that measure a finished run: tokens, time and cost, after the fact. |
| `contributing-to-gascity` | Skills and thin formulas for contributing to Gas City itself. |
| `runtime-cloudflare` | A session runtime on Cloudflare, speaking the runtime provider protocol. |
| `runtime-herdr-core` | In the later checkout only: a runtime for herdr-core, not released. |

The later checkout otherwise changes the role workers' shared prompt (how to
class a store error, and how to rerun failed CI jobs) and stops a closed
session from displacing a live one in the Witness's and the Dog's liveness
checks.

## What upstream does not have

Each of these was looked for and not found, or is stated by upstream.

- **No word to anyone when something stops.** A crash, a quarantine, a
  restart by the controller and a restart of the supervisor produce events and
  log lines, and no mail or nudge. A quarantine produces no event either.
- **No notice of a session waiting on a prompt.** It is detected and served
  at the API, and nothing reads the API for it.
- **No announcement of a restart, before or after.** A session is not told a
  stop is coming, and a restarted session is not told it was restarted.
- **No drain of a city.** A drain is for one session.
- **No readiness for orders.** Orders are dispatched before sessions at a
  boot and at every tick, and an order cannot ask to wait.
- **No retry of a failed order.**
- **No scheduled doctor.** `gc doctor` runs when someone runs it. In Gas Town
  the Deacon runs it.
- **No watcher of the controller from inside.** A hung supervisor is seen
  only by a service unit that uses the watchdog notifications, and a dead
  host by nothing in the city.
- **No timer on work in progress** whose session is alive and active.
- **No return of work held by a stopped named or manual session.**
- **No procedure for a host's restart.** Upstream's one passage on a reboot
  is about credentials.
- **No capacity.** Nothing reads a subscription's meter, and nothing reports
  capacity left unused.
- **No gate for a forge other than GitHub**, and none that reads what is
  written on a proposal.
- **No rotation** of the poller and session-name lock files, the session
  diagnostics, the usage file or the store's backups.

## Where upstream's documents and its source disagree

| The document says | The source does |
| --- | --- |
| `[daemon] max_restarts` within `restart_window` is the crash-loop quarantine, kept in memory (`engdocs/architecture/health-patrol.md`). | The quarantine is five failed wakes, then 5 minutes, kept on the session's record. |
| Orders are dispatched after sessions are reconciled (`engdocs/architecture/orders.md`). | Before. |
| An exec order's default timeout is 60 seconds; cron takes no ranges or steps; there are five triggers (the same document). | 300 seconds; it takes both; there are six, with `webhook`. |
| Events are never rotated (`engdocs/architecture/event-bus.md`). | They rotate at 256 MiB. |
| A nudge is not persisted and is lost if its session is not running (`engdocs/architecture/messaging.md`). | Nudges are queued, leased, retried and dead-lettered. |
| The core pack ships no agents (`docs/reference/system-packs.md`). | It ships the control dispatcher. |
| The spawn-storm order counts `bead.updated` events (its own comment). | Its script counts the sweeps in which it finds a flagged bead open and unassigned. |
| An idle timeout and a session age do nothing for Gas Town's always-on roles (`docs/guides/gastown-config-recipes.md`). | The pack's own files call Boot's idle timeout its pacing. Which holds was not established. |
| `examples/gastown/FUTURE.md` lists commands still to build. | Most exist. It is history. |

## Not established

- What the store's escalation of a failed gate does, and whom it tells.
- Whether the gate sweep checks gates in a rig's store or only the city's.
- Whether the controller's prompt detection matches every prompt Claude Code
  raises. The parser was read; it was not run against the destructive-command
  prompt that stopped a hand on 2026-11-19.
- How an idle timeout paces an always-on named session, as the last table
  says.
- Whether the oversight-rig's nudge order works against the current shape of
  `gc session list --json`.
- The Slack and Discord adapters' source, read only at the level of files
  and commands.
