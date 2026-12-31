# 41. A pool worker keeps its turn while a command runs, and the wake tells only of unattended work

Date: 2026-12-11

## Status

Proposed

Amends [ADR 0049](0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md)
on when the sweep tells of a stalled step and a stranded worker.

Amended 2026-12-24 by [ADR 0068](0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md): the sweep reads no events, and tells of pool work that two runs find unattended.

Amended 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): the watcher tells of pool work that no worker runs, and of a session that has been in one turn for 12 hours.

## Context

From 2026-11-28 the wake's sweep mailed the Mayor for each
`execution.step_stalled` event whose step was still in progress at the next
run, and for each `session.stranded` event whose worker was still listed open.
Most of those mails named a worker that was working. By 2026-12-03 the Mayor
had seen Gas City kill such workers in the middle of a command: a verify step
waiting on a full test run, a publisher waiting on its sibling step, a reviewer
whose check took minutes under load. Each was started again on the same step, and the
command it was waiting on was lost.

The cause is Gas City's execution backstop. It is not the claim's lease. A
pool session that holds an in-progress claim is read as stalled once its
runtime reports no activity for 90 seconds, which for a tmux session is the
pane's last output. The backstop marks the claim then, and once a further 90
seconds have passed with the pane still quiet, it sends the agent's configured
claim nudge, up to three times, three minutes apart. An agent with no nudge,
which is the case for every pool agent the city runs, gets no nudge: it goes
straight to the terminal action, a `step_stalled` event and a request to drain
the session, about three minutes after its pane went quiet; the drain then
stops it. Activity holds the backstop but does not clear its mark, and neither
the mark nor the nudge count starts over while the session holds the same
claim, so a later quiet spell of 90 seconds leads to the next nudge or the
drain as soon as the grace or the backoff since the mark has run, which by
then it usually has.

A Claude Code worker running a command in the foreground keeps its pane active,
since the harness's spinner redraws it every second or two; through a silent
wait of 110 seconds the pane's last activity stayed within a second of the
clock. A Codex worker keeps its turn while a command it started runs, polling
it, and redraws its timer the same way: within five seconds through a silent
command of two minutes. The pane goes
quiet when the worker ends its turn to wait for a background command, its
notice or a monitor. The harness pushes a worker toward that: it refuses a
plain `sleep` in the foreground, points to its background tasks and monitors,
and bounds how long a foreground command may run. The reviewer killed on
2026-12-11 had started its flake check in the background, armed a monitor and
ended its turn. Its pane was quiet from 02:48, the step was reported stalled at
02:53, and the session was drained at 02:56 with the check still running.

`session.stranded` is recorded when a pool session's runtime is not alive
while work is assigned to it. A worker that closes one step and claims the next
is in that state for seconds. Gas City clears its marker once the session is
seen alive, and it repairs a stranding that lasts two minutes itself.

Upstream knows the failure. Its issue #6748, "execution backstop drains a
working pool session mid-turn", is open, with reports from other cities on the
same release whose pool agents have no nudge and are killed waiting on a
detached command. Upstream's form for a worker to declare a quiet wait is
`gc runtime heartbeat`, which stamps a hold on the session's bead that
suspends the idle and age timers. On main the execution backstop honours that
hold as well (#9024), and an open pull request lets an answered nudge restart
the backstop's window (#7119). The release the city runs has the command, but
its backstop ignores the hold. A new request upstream would add nothing to
#6748.

Until the city's Gas City honours the hold, the pack has two places of its
own. The worker's role, which the Superpowers integration already copies, can
keep a worker's pane active while it waits. The wake's sweep can tell a live
worker from one that is not.

Three other fixes were considered and not taken. Carrying #9024 as a patch on
the release line would still need every worker to call `gc runtime heartbeat`,
and would need a rebuild of Gas City and a restart of the city for a fix the
prompt gives without one. A longer lease does nothing, because the backstop
does not read the lease.

A claim nudge on every pool agent was weighed as a net for a worker that slips.
The backstop sends it only after 90 seconds of quiet, so it never interrupts a
wait in the foreground, and a worker that answers it by going back to such a
wait keeps its claim. But the count of nudges does not start over while the
session holds the claim, so the net catches three lapses at most, and only
the rule holds a wait of an hour, such as a queue on a shared lock. And the
nudge the backstop sends is the agent's `nudge`, the same text Gas City types
as the startup nudge into the turn the worker's prompt has already started.
Without upstream's fix to the nudge's input check (#8597), a nudge typed into
that turn made every start of the Dolt pack's maintenance dog fail, which the
city runs without its nudge for that reason, and a pool worker starts the same
way. The net is worth taking up once the city's Gas City
carries that fix.

## Decision

A pool worker keeps its turn while a command runs. The Superpowers
integration's copy of Gas City's worker role, `gc-role-worker`, has the worker
run each command in the foreground with a timeout that covers it. A command
that may outlast the command tool's limit is started detached, with its
output and exit status written to files, and the worker waits for it in
the foreground, one bounded command at a time, until it ends. It never ends
its turn while a command its step needs is running, and so never uses its
command tool's own background option or a monitor for one, whose notice comes
only after the turn ends. A command waiting its turn at a lock or a queue is
running: the worker waits for it the same way, gives it no timeout of its own,
and never parks because what it waits on is busy. The steps that run a
project's commands, the Superpowers integration's ten that park and the
publish steps that run the checks, and the publish steps that wait for the
publish helper say the same where the worker reads them.

The wake's sweep tells the Mayor of a stalled step or a stranded worker only
when the work is unattended: no open session that runs holds it, and the
claim's lease has run out. The sweep tells it only once two runs in a row have
found it so, both after the run that read the event. A step is held for these
checks while its bead is in progress. A worker is held while it is listed
open, and it is unattended where it does not run and some bead assigned to it,
open or in progress, has no current lease: a step it claimed, or a continuation
pinned to it, which is Gas City's own count of a worker's work. A worker
assigned nothing is not stranded. A session runs when Gas City lists it active
or awake, or in a state the wake does not know. Asleep, stopped or gone, it
does not.

## Consequences

A worker waiting on a command keeps its claim. The Mayor is no longer told of
a worker that is working. A real stall, a worker gone or asleep with its lease
run out, is still told, a run later than before: the second run after the one
that read the event, about ten minutes after the event at the sweep's
five-minute interval. A worker that a drain restarts, or that passes between
two steps, is found unattended at one run at most, and is not told.

A worker that Gas City lists active or awake always counts as attending its
work, so one wedged at its prompt while it is listed so is not told. Gas
City's backstop drains such a worker itself, and it asks for the drain again if
the first is lost, so the city recovers it without the Mayor.

The waiting rule reaches only the roles that include `gc-role-worker`: the
gascity and Superpowers roles of a rig that imports the integration. The core
pack's own pool workers, `claude` and `codex` started at the city or in a rig,
do not get it.

The copy now differs from upstream's fragment in two places, so a copy's
record in `upstream.toml` may give its substitution as two arrays, pair by
pair.

The rule and the sweep's reading are departures from upstream, kept in [the
ledger](../upstream/departures.md). The rule retires when the city's Gas City
honours a heartbeat hold in the execution backstop, a release that carries
#9024: the role then tells a worker to run `gc runtime heartbeat` before a
quiet wait, which is upstream's own form, in place of waiting in the
foreground. The sweep's reading retires with upstream's fix for #6748, once
Gas City reports a step stalled only for a worker that has stopped.
