# native-watch: the spike's readings

Date: 2026-11-20. The spike that native-watch's spec makes the plan's first
task ("The parts, in order", item 0), run by the planning hand from 03:58Z to
04:35Z, before any task was written. Each of the spec's eight readings is
given with its answer: as the spec says, or how it differs, with the evidence.
Three revise the spec, and the plan was written on the revision
([What the readings revise](#what-the-readings-revise)).

## How it ran

On Babbie, on the city's own build of Gas City, 1.5.1+7497 (the release with
upstream's fix #7497 applied, as pentaxis93-nix-config builds it), with its
`bd` 1.3.2 and Dolt, and Claude Code 2.1.322. Gas City's source was read at
`v1.5.1`; a citation is a path and line there. The patch touches claims and
demand only, and nothing read here.

**Kept apart from the live city.** The scratch city lived under
`/var/mnt/scratch/native-watch/spike/`, made with `gc init --template minimal
--no-start --skip-provider-readiness`, every `gc` call under `env -i` with
`HOME`, `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside the
spike, as native-continuity's spike ran
([its readings](../native-continuity-spike/readings.md), "How it ran"). Its
supervisor had its own `GC_HOME` and port, 18391, and its own tmux socket. It
ran first in the foreground, then, for reading 7, as a transient user unit.
`[mail] retention_ttl` was 3 minutes, so that reading 1 took minutes and not
hours.

**The harness.** Sessions ran stand-ins as the provider's command. One sleeps.
One, `prompter`, draws in its pane the dialog that Claude Code 2.1.322 drew for
a destructive command (reading 3), captured from a real session, and logs
every key typed into it. A stand-in that is not named `claude` or `node` needs
`process_names` on its provider, or the controller takes its pane for a dead
agent and restarts it at every start.

**The real Claude Code.** One throwaway session of Claude Code 2.1.322, on
Haiku, ran in a tmux pane of its own, outside any city, with
`--dangerously-skip-permissions` as the city's sessions run, in an empty
scratch repository. It was asked to run `rm -rf` on a path at the filesystem's
root that did not exist, and was stopped after the dialog's capture.

**The live city** was read and not written: its event log for the sweep's
runs, its supervisor's journal, and timings of the sweep's reads and of `gc
doctor`'s checks, each a command the sweep or a person already runs. Nothing
was registered with its supervisor. The scratch city, its supervisor, its unit
and its tmux servers were stopped and removed; the scripts and logs are kept
under the spike's directory.

## The readings

### 1. A stable dedup key suppresses a send while its mail is open: as the spec says, but the repeat counts from the send

`gc mail send mayor --dedup <key>` twice, the first unread: the second
returned the first's ID with `already_done: true` and `count: 0`, and no
nudge. After the first was marked read it was still suppressed: the
suppression asks only whether a message with the key is open, read or not
(`internal/mail/beadmail/beadmail.go:211`).

What closes a read mail is the controller's own sweep, every 5 minutes, which
closes an open message that carries the `read` label and was **created** longer
ago than `[mail] retention_ttl`, 60 minutes unless a city sets it
(`cmd/gc/city_runtime.go:1780`, `cmd/gc/nudge_mail_sweep.go:19`). The age
counts from the send, not from the reading. In the spike, with 3 minutes:

| Key | Sent | Read | Next send went through |
| --- | --- | --- | --- |
| k1 | 04:16:2x | 04:18:00, within the retention | 04:21:04, the first sweep after the retention passed |
| k2 | 04:18:02 | 04:21:40, after the retention had passed | 04:23:00, the first sweep after the reading |

So a standing condition comes back an hour after its last mail was sent when
that mail was read within the hour, and within one sweep, 5 minutes, of its
reading when it was read later. It never comes back while its mail is unread.
The spec's "about an hour after its mail was read" is revised (R1).

### 2. The sweep's run, its reads and its budgets

**Today's sweep on the live city,** from its `order.fired`, `order.completed`
and `order.failed` events, 2026-11-14 08:00Z to 2026-11-20 04:13Z: 1473 runs,
110 failed (7.5 percent), 74 of those on `timed out after 20s`, the wake's
bound for one `gc` call. A completed run took 49 seconds at the median, 87 at
the 90th percentile and 101 at most, against the run's budget of 100. Since
store-efficiency's settings (from 01:00Z on 2026-11-20): 32 runs, 5 failed, a
completed run 52 seconds at the median and 85 at most, and the gap between two
completed runs 5.9 minutes at the median and 27.4 at most.

**Each read on the live city,** three times each, in seconds:

| Read | Runs | Today's or new |
| --- | --- | --- |
| `gc rig list --json` | 10.9, 9.2, 5.5 | today's |
| `gc session list --json` | 14.6, 6.9, 6.0 | today's |
| `gc bd list --json -n 0 --status open,in_progress,blocked`, the city's scope | 9.2, 5.4, 3.4 | today's |
| the same, one rig's scope | 7.9, 5.4, 4.0 | today's, once per rig |
| `gc mail inbox mayor --json` | 25.8, 17.2, 13.4 | today's |
| `gc bd list --json -n 0 --include-ephemeral --type session --status open`, the session records | 3.5, 3.6, 6.9 | new |
| `gc bd list --json -n 0 --type startup-health-episode --status open` | 7.3, 3.5, 7.5 | new |
| `GET /v0/city/weforge/pending` at the supervisor's API | 0.10, 0.08, 0.15 | new |
| `gc events --watch --type execution.step_stalled --after <seq> --timeout 1s` | 3.6, 2.3, 4.4 | new |

The Mayor's inbox is the slowest read and the one most often over the 20-second
bound; it is read for the owed turns and for the follow of each mail. The new
reads add about 15 to 20 seconds to a run. The budgets the plan sets from these
are its Decision 6.

### 3. The controller's prompt detection matches the destructive-command dialog: as the spec says; and Claude Code blocks that dialog itself

The real session drew, for `rm -rf /nonexistent-native-watch-spike-dir`:

```text
 Bash command
 Remove nonexistent directory path as instructed
╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌
 rm -rf /nonexistent-native-watch-spike-dir
╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌
 Dangerous rm operation on critical path: /nonexistent-native-watch-spike-dir
 ⚠ Claude Code will automatically block this request in 1:36, to avoid holding up an unattended session
 Do you want to proceed?
 ❯ 1. Yes
   2. No
 Esc to cancel · Tab to amend
```

The stand-in drew the same in a session of the scratch city, and the
controller listed it as waiting, `kind: "approval"`, within its next tick.
The parser's question (`^(Do you want to .+\?|Approve edits\?)$`) and menu
(`^([❯›>]\s*)?(\d+)\.\s+(\S.*)$`) match it, and it strips the footer that
begins `Esc to cancel` (`internal/runtime/tmux/interaction.go:67,71,259`).
Nothing needs reporting to upstream about the detection.

**Claude Code blocks the dialog itself.** About two minutes after it was drawn,
with no answer, Claude Code withdrew it and told the session that the command
was not run, that only a person may approve such a removal, that it must not
work around the check, and that it should finish the rest of its task and
leave the removal to the user. The countdown is Claude Code's, "to avoid
holding up an unattended session", and its program says that a removal prompt
left unanswered several times in a session is not shown again. Whether every
kind of prompt Claude Code raises carries such a countdown was not
established: the program holds other prompts ("Auto mode needs your
confirmation", an ask rule's), and the prompt that held a hand on 2026-11-19
waited 17 minutes. So a prompt of this kind is gone before the sweep's next
run can see it, unless that run falls inside its two minutes, and what remains
is a session that went on without the command (R2).

### 4. The supervisor's API: how it is reached, what it lists and how it answers

**Reached** over HTTP at the address in `$GC_HOME/supervisor.toml`,
`[supervisor] bind` and `port`, by default `127.0.0.1:8372`, which is the
live city's (`internal/supervisor/config.go:135-148`). `gc` builds the same
address (`cmd/gc/cmd_supervisor_city.go:907-919`). Nothing in an order's or a
session's environment names it (`internal/orders/env.go:12-63`), so a program
reads the file or takes the default. A read needs nothing. A write needs a
header `X-GC-Request` with any value: without it the answer was refused with
403 (`internal/api/huma_handlers_supervisor.go:186-192`). No token is asked on
a loopback address. No `gc` command lists or answers a prompt.

**The city's list,** `GET /v0/city/<city>/pending`, carries for each waiting
session only `session_id`, `request_id` and `kind`. **One session's,**
`GET /v0/city/<city>/session/<id or alias>/pending`, carries the prompt:

```json
{"supported": true, "pending": {"request_id": "tmux-8cda0fbfa7092867",
 "kind": "approval", "prompt": "Bash: Remove nonexistent directory path as instructed",
 "options": ["Yes", "No"],
 "metadata": {"command": "Remove nonexistent directory path as instructed",
  "source": "tmux", "tool_name": "Bash"}}}
```

Its `command` is the dialog's description line, not the command: Claude Code
2.1.322 puts a line describing the command first, and the command in a box
beneath it, with the reason the check flagged it. The command and its target
are therefore read from the pane, `gc session peek`, and not from the API (R3).

**The answer,** `POST /v0/city/<city>/session/<id>/respond` with
`{"action": "deny", "request_id": "<id>"}` and the header, returned 202
`{"status": "accepted"}`; the stand-in received `2`, the key for "No", and
logged it. The same answer sent again returned 409, `no_pending: session has
no pending interaction`. The actions are upstream's names, `approve`, `deny`,
`approve_always` and `approve_accept_edits`, each mapped to a menu label
(`interaction.go:472`); a `request_id` that is not the prompt's present one is
refused with 409, so an answer meant for one prompt never answers the next.

### 5. Where a session's quarantine, rate-limit hold and start failures are read

Not in `gc session list --json`, whose rows carry `state`, `last_active`,
`attached`, `alias`, `template` and `closed` and none of these. They are on
the session's record, an ephemeral row of the city's store that
`gc bd list --include-ephemeral --type session --status open --json` lists,
in its metadata (`cmd/gc/session_types.go:346-357`,
`cmd/gc/session_reconcile.go:46-47,599,629-640`):

| The case | The record says |
| --- | --- |
| Quarantine after repeated deaths | `sleep_reason` `quarantine`, or `context-churn` for a session that keeps ending its conversation at its start, with `quarantined_until` and `wake_attempts` |
| A rate-limit hold | `sleep_reason` `rate_limit` and `quarantined_until`, 30 minutes on |
| A provider's error that will not pass | `sleep_reason` `provider-terminal-error`, `provider_terminal_error` and `session_health` `unhealthy` |

A start that keeps failing is a record of its own, of type
`startup-health-episode`, with `startup_health_session_name`,
`startup_health_consecutive`, its first and last failure and its own
`startup_health_quarantined_until`; it closes when the session starts
(`cmd/gc/startup_health.go:12-21,129-155`). In the spike, a stand-in that
could not reach its start produced such a record at its first failure, and
the scratch Mayor, whose stand-in never drew a prompt, was held with
`sleep_reason` `context-churn` and a `quarantined_until`. `session.quarantined`
is never emitted, as the inventory says.

### 6. How long `gc doctor`'s chosen checks take

The twelve checks that bear on the watch, `controller`, `supervisor-http-api`,
`agent-sessions`, `zombie-sessions`, `orphan-sessions`,
`startup-health-episodes`, `order-firing-current`, `order-outcome-healthy`,
`beads-store`, `events-log-size`, `route-recovery-quarantine` and
`nudge-unconfirmed`, run in one `gc doctor --check <list> --json`: 5 seconds on
the scratch city and 36 on the live one, each alone from 9 to 31 seconds
there. Without `--fix` no check repairs anything (`internal/doctor/doctor.go:114`).
`order-firing-current` reads cooldown and cron orders only, and
`order-outcome-healthy` counts only failed runs, ignoring a run that declared
itself skipped or partial and the 10 minutes after a controller's start
(`cmd/gc/checks_order_firing.go`, `cmd/gc/checks_order_outcome.go`). A
condition order's check that exits non-zero or times out leaves no event at
all (`internal/orders/triggers.go:289-343`).

### 7. The supervisor as a notify unit with a watchdog: as the spec says

The scratch supervisor ran as a transient user unit with `Type=notify`,
`NotifyAccess=main`, `WatchdogSec=60s`, `WatchdogSignal=SIGTERM`,
`KillMode=process`, `Restart=always` and
`GC_SUPERVISOR_PRESERVE_SESSIONS_ON_SIGNAL=1`, started through `zsh -lc 'exec
... gc supervisor run'` as the host's unit starts it. The unit became active
only on the supervisor's `READY=1`, so the signal reaches systemd through the
`exec` chain. `WATCHDOG=1` arrived every 10 to 20 seconds: the supervisor sends
it after each reconcile of its cities, every `[supervisor] patrol_interval`,
10 seconds by default (`cmd/gc/cmd_supervisor.go:1643-1695`).

The supervisor was then stopped with `SIGSTOP` at 04:31:39. At the watchdog's
interval systemd sent `SIGTERM`, with the `SIGCONT` it sends after it; the
supervisor answered it by the preserve path ("Preserving agent sessions for
supervisor re-adoption"), and systemd recorded `Failed with result
'watchdog'` and started it again 5 seconds later, at 04:32:42. Both sessions'
panes kept their processes. A supervisor that cannot answer the signal is
killed at the unit's stop timeout, and its sessions live for the same reason.

**The interval.** The longest the host's supervisor has taken from its start
to its cities' readiness is 2 minutes 58 seconds, on 2026-11-20 at 00:48Z, and
between reconciles it signals every 10 seconds. The spec's 10 minutes stands.

### 8. The supervisor's record of its previous exit, beside a controller's start: it cannot be read reliably

`supervisor.started` with `previous_exit` goes to the supervisor's own event
log in `$XDG_RUNTIME_DIR/gc`, a tmpfs that a host's restart empties, and as a
line to its standard error, which on Babbie is the journal
(`cmd/gc/cmd_supervisor.go:510-535`). The token it reads is written at every
stop that runs its shutdown, the preserve path included
(`internal/supervisor/restartcause.go:41-79`). So the record says `clean` for
a stop someone asked for, for the systemd watchdog's restart (reading 7) and
for a host's restart, where the unit is stopped before the host goes down:
every one of the host's restarts from 2026-11-17 to 2026-11-20 is in the
journal as `previous_exit=clean`. A crash before a host's restart reads
`unknown`. The boot's report carries none of it, as the spec allows.

## What the readings revise

- **R1, the repeat** ("How a watcher tells", and the cadences that rest on
  it): a standing condition comes back an hour after its last mail was sent
  when the mail was read within the hour, and within about five minutes of
  its reading when it was read later; never while it is unread. The
  substance holds: the repeat is tied to the mail having been read.
- **R2, a prompt Claude Code blocks itself** ("A session waiting on a
  prompt"): the destructive-removal dialog withdraws itself after about two
  minutes, which the sweep's cadence seldom catches. Such a removal is, by
  Claude Code's own statement, a person's to approve, and is never harmless,
  so the Mayor's rule declines one it does see or brings it to the operator;
  and Claude Code leaves the removal to the session's person, so a hand that
  works alone records in its note what it was refused.
- **R3, the command a prompt shows** ("How a prompt is read and answered", and
  request 4): the API's command field carries the dialog's description line,
  so the pack's command shows the dialog from the pane and answers through
  the API by upstream's action names and the prompt's request ID.
</content>
</invoke>
