# native-watch: the proof's readings

Date: 2026-11-30 to 2026-12-01. This is Task 6.2 of native-watch's plan, "the
proof in a scratch city", run by a hand in weforge-method from 23:14Z to
00:38Z. Part 2 was already delivered, so the proof reads the behaviour the live
city already runs. Each of the task's four items is given with its reading: as
the spec says, or how it differs, with the evidence.

Item 4 differs, and the task's stop for it was taken. The sweep's nudge counts
as the Mayor's activity, so the ladder cannot see a stuck Mayor. That reading
went to the Mayor before anything else was read. The Mayor answered at 00:03Z
that it stands as found, and the hand then finished the other items. Items 2
and 3 are as the spec says. Item 1 is as the spec says before the city is
ready, but the build wake failed after readiness under the host's load.
The scratch city is stopped.

## How it ran

On Babbie, on the city's build of Gas City, 1.5.1+7497, with its supervisor's
own `bd` and Dolt. Gas City's source was read at `v1.5.1`, and a citation is a
path and line there. The pack was weforge-method `main` at `3c49b33c`, which
holds part 4. It was imported by its `file://` source at that commit, as the
live city imports the pack. Its programs were built from the same commit
(`cargo build --release --bins` through the compute pool's client) and put
first on the scratch city's `PATH`. `weforge-wake --version` gave `3c49b33c`.

**Kept apart from the live city, as the spike was.** The scratch city lived
under `/var/mnt/scratch/native-watch/proof/`. It was made with `gc init
--template minimal --default-provider claude --skip-provider-readiness
--no-start`, and every `gc` call ran under `env -i` with `HOME`, `GC_HOME`,
`XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside the proof's directory
(the plan's [readings](../native-watch-plan/readings.md), "How it ran"). Its
supervisor ran in the foreground on its own port, 18394, with the city
registered there alone and its own tmux socket. The live city's supervisor
registry hashed the same before and after. Of the live city the proof read
only its `city.toml` and its event log, and wrote nothing there.
main-call-cost's scratch pair and its directories were not touched.

**The settings that bear on a nudge are the live city's:** `[daemon]
nudge_dispatcher = "supervisor"` and `patrol_interval = "60s"`, `[session]
nudge_poll_interval = "30s"`, `max_dispatches_per_tick = 8`, and the Mayor's
`wake_mode = "fresh"`. From 23:49Z the city also had the live city's intervals
for Gas City's health orders. `[mail] retention_ttl` was 3 minutes, so that
item 2 took minutes and not an hour. The named sessions were the Mayor and
the liaison, whose channel ping was patched to a scratch file. The pack's
orders that reach outside the city were skipped: `bridge`, `pin`, `watchdog`
and `capacity-meter`, and also the push of each scope's database.
`wake-sweep`, `wake-closed`, `wake-doctor`, `benchmark` (off, as on the live
city) and `policy-audit` ran.

**The harness.** Every session ran one stand-in, named `claude`. It is bash
run through a link of that name, so that its pane's process is `claude`, as
Gas City expects of a live Claude Code. It draws the harness's ready prompt
and then shows nothing but what the terminal echoes. It logs its start and
every line typed into it. A session whose alias names a prompt draws instead
the destructive-command dialog that the spike captured from Claude Code
2.1.322, and logs each key, as the spike's `prompter` did. `weforge-wake` ran
through a wrapper that logs each call, its exit status, its output and its
times, so that a check that says not due, which leaves no event, can be read.
A stub `weforge-forge` refused every call, so that the scratch city could
reach no forge. The hand for item 3 was started by the pack's own `gc
weforge-method hand city prompt-hand --repo <scratch repository>
--no-attach`. Its bead was assigned to it and carried a charge record that
says `Works: alone`.

**The host was loaded.** Babbie had restarted at 22:57Z. Until 00:10Z its load
average stood at 31 to 45 on 10 CPUs, and from 00:10Z to 00:32Z at 18 to 29.
The load came from the live city after its boot, main-call-cost's scratch pair
and this city, which took about a third of one CPU. A `gc` call in the scratch
city took tens of seconds, and its controller ticked every few minutes
instead of every minute. Until 00:06Z every run of the sweep skipped the cases
that read the session list, on that read's bound of 30 seconds. Each reading
below says where the load bears on it.

## The readings

### 1. A start of the controller: the wake's check says not due before readiness, and the boot's report reaches the Mayor once; the build wake failed after readiness under load

The scratch city's first start was its setup's, with an instrument whose
interpreter line NixOS does not have. So the reading is of a second start: the
supervisor was stopped, its sessions with it, and started again at 23:32:01Z,
as a host's restart starts the city.

- **The build wake's check said not due while the city started.** The
  controller started at 23:32:20Z and dispatched its startup orders at
  23:32:42Z. `weforge-wake closed --due` ran at 23:32:24Z, took 47 ms and
  exited 1, not due, without reading the event log. The city was ready at
  23:34:45Z, 2 minutes 24 seconds after the supervisor's start.
- **After readiness, the build wake failed.** Its first check after
  readiness, at 23:35:09Z, could not read the events after its cursor within
  its bound and passed the run on. The run failed at 23:36:23Z with "cannot
  read the events after 273: no event arrived within 20s". It failed the same
  way at 23:45, 23:49 and 23:55, and on a 30-second `gc` call at 00:24. In
  between it completed, and from 00:02Z it mostly completed. Its cursor stood
  100 or more events behind the head, and `gc events --follow --after 273`,
  run by hand at 23:37Z, took 18 seconds to give its first event. The fault is
  the read's cost under the load, not the city's start: the readiness check
  did its work, and the failures went on as long as the load did.
- **Other orders of the pack.** `wake-doctor` failed once, at 00:00Z, on a
  60-second `gc` call. `policy-audit` failed once, at 00:28Z, because the
  scratch city has no `capacity.toml`. Its order's comment says it does
  nothing in a city whose table has no policy, but a city with no table at
  all fails it. The live city has a table. No order of the pack failed on the
  city not being ready.
- **The boot's report reached the scratch Mayor once,** at 00:13:41Z: "the
  city started, and the check after the start is clean", for the controller's
  start at 23:32:20Z. It was 41 minutes late. Each run before it skipped the
  boot's case, because the session list or the doctor's checks timed out under
  the load. The sweep's state then recorded the start as reported, and the
  runs at 00:17, 00:24 and 00:30 sent no second report.
- **The live city's own start, read from its event log.** Its controller
  started at 2026-11-30T22:57:57Z. From then to 23:26Z, no order of the pack
  failed except `pin`, which failed on the live checkout's own changes. The
  two failures just before the start, `bridge` and `order-tracking-sweep` at
  22:56:41Z, were the stop's `context canceled`.

### 2. A standing condition's mail comes back once it was read and closed, and not while it is open: as the spec says

The condition was a dated check: an open bead in the scratch city's store
with a due date of 00:05:00Z.

| When | What |
| --- | --- |
| 00:08:09Z | The sweep's run of 00:06 mails the Mayor "a dated check came due", key `weforge.wake.check-due.<digest>`. |
| 00:11:54Z to 00:15:24Z | A run reads the dated case with that mail open and unread, and sends no second mail. |
| 00:18:05Z | The mail is read, as the Mayor. It stays open, with the `read` label. |
| 00:18:27Z | The controller's mail sweep closes it, the retention of 3 minutes from its send having passed. |
| 00:17:22Z to 00:18:44Z | A run that read the case before the close sends nothing. |
| 00:24:32Z | A run skips the dated case: the rig list timed out. |
| 00:31:12Z | The run of 00:30 mails the same condition again. |

So the mail comes back at the first run that reads the case after the close,
and never while the mail is open, read or not, as the plan's reading 1 found
and the spec says.

### 3. A prompt seen by the sweep, mailed to its owner, listed with its dialog and answered: as the spec says

- The hand `weforge-method.prompt-hand` drew the dialog at 00:07:53Z. At
  00:08:22Z the supervisor's `/v0/city/city/pending` listed it, as `kind:
  "approval"`, with a request ID. The session's own pending read gave the
  options `Yes` and `No` and the dialog's description line as the command, as
  the plan's reading 4 found.
- The sweep's run of 00:11:54Z mailed the Mayor at 00:13:28Z: "a prompt waits
  in weforge-method.prompt-hand", with no pane text. The Mayor is the owner of
  a prompt in a hand that works alone. The run of 00:06:20Z had read the list
  before the hand had started.
- `gc weforge-method prompt list` showed the session as `hand-alone`, with its
  request ID, `options: Yes, No`, and the pane with the command itself, `rm
  -rf /nonexistent-native-watch-spike-dir`, and the check's reason.
- `gc weforge-method prompt answer weforge-method.prompt-hand deny --request
  <id>`, by the Mayor's rule for a destructive removal, was accepted at
  00:17:45Z. The stand-in received `2`, the key for "No", at 00:17:51Z, and the
  supervisor's list was empty after. The same answer sent again at 00:17:52Z
  was refused: "the session has no prompt with request <id>", 409.

### 4. The sweep's nudge moves the Mayor's `last_active`: differs, and the ladder cannot see a stuck Mayor

**The sweep's call, made by hand.** The scratch Mayor's stand-in had shown
nothing since its start. At 23:50:39Z `gc session list --json`, the row the
sweep reads, gave its `last_active` as 23:34:47Z, its start, equal to tmux's
`window_activity`. At 23:51:10Z the sweep's own call was run against it: `gc
--city <city> session nudge mayor "You have 1 unread mail. Read it with gc
mail inbox."`, with the default delivery, `wait-idle`, as `src/wake.rs` makes
it. Under the load it returned at 23:53:40Z, with "submit Enter delivered to
tmux but not confirmed (busy state never observed)". The stand-in logged the
text at 23:53:34Z, wrapped in Gas City's deferred-reminder block, and the Enter
keys at 23:53:37Z and 23:53:38Z.

| Read at | `last_active` | tmux `window_activity` |
| --- | --- | --- |
| 23:50:39Z | 23:34:47Z | 23:34:47Z |
| 23:53:40Z | 23:53:38Z | 23:53:38Z |
| 23:54:08Z | 23:53:38Z | 23:53:38Z |
| 23:54:27Z | 23:53:38Z | 23:53:38Z |
| 23:54:54Z | 23:53:38Z | 23:53:38Z |
| 23:56:21Z | 23:53:38Z | 23:53:38Z |

So the nudge's own echo is the Mayor's activity, and it still stood 2 minutes
43 seconds after the nudge. That is far past upstream's echo window of 3
seconds and its grace of 15 (`internal/runtime/tmux/tmux.go:391,395`).

**Through the sweep's own runs,** once they read the session list:

- The run of 00:11:54Z mailed the Mayor the prompt (00:13:28Z) and the boot's
  report (00:13:41Z), then nudged it. At 00:15:51Z the Mayor's `last_active`
  was 00:14:59Z, the nudge, after both mails.
- The runs that followed nudged it again: `last_active` read 00:27:25Z at
  00:28:36Z, and 00:32:02Z at 00:32:34Z. The stand-in received nothing else.
- By 00:32Z the Mayor had held unread mail from others since 00:07:52Z, 24
  minutes, with nothing in its pane but the nudges. The sweep's state held no
  owed mail and no restart. The stand-in's one start was 23:34:46Z: the
  15-minute `gc session reset` never came.

**Why.** Upstream discounts its own keystrokes with a record of each poke,
kept in a map of the `Tmux` value in the process that sent the keys
(`tmux.go:3501-3523`, `3548-3565`). The sweep's nudge is sent by a `gc` CLI
process that exits as soon as the keys are delivered, and that process holds
the only record. The process that answers the session list holds none, so it
reports the raw window activity, which is the echo.

**What follows.** `standing::owed` counts a mail as owed only when it was
created after `last_active`. The ladder's first step, the nudge at 2 minutes,
therefore leaves no mail owed. The second step, `gc session reset` at 15
minutes, never comes. The watchdog's 30-minute condition reads the same
`standing::owed` (`src/watchdog.rs:452-463`), so it never fails either. A mail
that the sweep itself sends is followed by the same nudge, so it is never
owed at all. What still sees a stuck Mayor is the watchdog's older rule: mail
left unread for 60 minutes fails the outside check, as it did before
native-watch.

**Beside it: a nudge to a Mayor that never turns busy fails.** At the runs of
00:06, 00:11 and 00:17, `gc session nudge` exited 1, "not confirmed (busy
state never observed)", having delivered the keys. The sweep took each as a
failed nudge. It skipped every case that had mailed the Mayor at that run, and
it nudged the Mayor again at the next run. Counted with the earlier skips
under the load, these made three runs in a row for the sessions, dated and
boot cases. Between 00:14Z and 00:19Z the sweep mailed the Mayor that each of
the three was not being watched. A stuck Mayor is the session
whose nudges are never confirmed, so it is told, at each run, that the
watcher meant to see it is not watching.

**For upstream, among the spec's requests.** The discount of gc's own
keystroke echo should hold across processes, for example by keeping the poke
record with the session rather than in one process's memory, so that a nudge
sent by one `gc` process is discounted by whichever process reads the
session's activity. Without it, a pack-side ladder needs a sign of an owed
turn other than `last_active`.

## What the readings ask of the plan's later tasks

- **The ladder (part 2, as delivered).** Its second and third steps cannot
  fire while `last_active` follows the sweep's nudge. A Mayor stuck at its
  prompt is seen only by the 60-minute rule for unread mail. A fix is the
  Mayor's to route. Either the request above lands upstream, or the pack takes
  another sign of an owed turn. The latter could be the time of the last nudge
  the sweep sent, which it already keeps, set against activity that comes
  later than the echo window. Task 6.6's reading of "the first owed turn the
  sweep nudges and the first reset it makes" will find nudges and no reset.
- **A failed nudge confirmation.** The sweep reads "not confirmed" as a failed
  nudge and skips the case. For a Mayor that does not turn busy, that turns
  every run partial and mails "not being watched" to the same Mayor. Whether a
  delivered but unconfirmed nudge should count as sent is the Mayor's to
  route, with the ladder.
- **The build wake's read after a start, under load.** The read pages from the
  head down, so its cost grows with the gap. A start lets the gap grow while
  the check waits not due. On a host this loaded, the first runs after
  readiness exceed the read's bound of 20 seconds. The live city's own start
  showed no such failure, so this is a matter of the load, not a defect of the
  start. It belongs with the request to upstream for an order that can wait
  for readiness, and with reading 2's bounds.
- **`policy-audit` in a city with no `capacity.toml`** fails where its comment
  says it does nothing. It matters only in a city without the table, as
  scratch cities are.

## The scratch city

It was stopped at 00:37Z: its supervisor, its Dolt servers, its sessions and
its tmux server. Nothing of it runs, and nothing of it was registered with the
live supervisor. The evidence is kept under
`/var/mnt/scratch/native-watch/proof/`:

- `ev/`: the supervisor's output, item 4's reads, items 2 and 3's logs, the
  prompt's list and answer, the Mayor's inbox, and the sweep's final state.
- `log/`: each stand-in's start and input, and `wake-calls.log`.
- The wrapper, the stand-in and the scripts that ran it, beside them.
