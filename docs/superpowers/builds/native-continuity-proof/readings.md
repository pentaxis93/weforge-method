# native-continuity: the proof's readings

Date: 2026-11-18. Task 3.1 of native-continuity's plan, "the proof in a
scratch city", run by a hand in weforge-method from 14:22Z after part 1's
merge. It runs the three behaviours of the spec's "What the build's tests
hold beyond the spike", and beside them what part 1 does there. Each is
given with its reading: as the spec says, or how it differs, with the
evidence. None differs. The scratch city is gone. The spec and the plan are in
this repository's history, at commit `34ecf013f2b1`.

## How it ran

On Babbie, on the city's pins: Gas City 1.5.1+7497, its supervisor's own
`bd` (1.3.2) and Dolt (2.6.2), and the core and bd packs at `2e643dc2`.
The pack is part 1 as merged, weforge-method `main` at `44642831f288`,
imported by its `file://` source at that commit, at the city and in every
rig, as the live city imports it. Its programs were built from the same
commit (`cargo build --release --bins`, the compute pool's client, into
`/var/mnt/scratch/native-continuity/target`).

**Kept apart from the live city, as the spike was.** The scratch city lived
under `/var/mnt/scratch/native-continuity/proof/`, made with `gc init
--template minimal --default-provider claude --skip-provider-readiness
--no-start`, with two rigs, `alpha` and `beta`, bound to plain git
repositories there. Every `gc` call ran under `env -i` with `HOME`,
`GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside the proof's
directory. Its supervisor ran in the foreground with its own `GC_HOME`, on
its own port (18375; Babbie's owns the default), the city registered there
alone, and its tmux socket was its own. Babbie's supervisor registry hashed
the same before and after. Of the live city nothing was read beyond the
process table, the tmux and session lists, and its `city.toml` and routes
file; nothing was touched but the notes the hand writes on its own task.

**What runs first on the path.** A session's `PATH` is not the
supervisor's: Gas City gives a session the login path, whose first entry
after the wrappers is `$HOME/.nix-profile/bin`. In the scratch city that is
inside the proof's home, so the programs that must come first were linked
there, and first on the supervisor's own `PATH` too: the stand-in for
Claude as `claude`, part 1's programs as built, the pinned `gc`, `bd` and
`dolt`, and the pack's test double (`weforge-test-double`) as
`weforge-forge`. The double ran in its answers mode as `tests/support`
uses it, answering `default-branch`, `branches` and `delete-ref` for each
scratch rig: the rig's `main` and its head, and a forge branch of each
slug at that head. The pack's provider ran as merged (`[providers.hand]`,
`command = "weforge-launch"`, `args = ["claude"]`), so every hand started
through the built launcher, which found the stand-in by its name.

**Orders.** No order of WeForge's ran: the city's `[orders] skip` named the
pack's seven, and the push of each scope's database, as the live city
skips it. The pack's liaison agent needs its channel's ping to load; a
patch gave it a scratch path, and no liaison session was declared.

**The harness.** Sessions ran the spike's stand-in for Claude Code. It
records its arguments, environment and directory, and runs the settings
file's hooks as Claude runs them. One line was added to it: a prompt that
holds the hand's first step, "Run `gc hook --claim --json`, before anything
else", has that command run as its first turn, which stands for a model
that obeys the hand's real prompt. A typed line marked as a command ran as
the session would run it. So the proof shows what Gas City and the pack do
and what a session is given; it does not show a model reading its prompt.

## Beside the behaviours: part 1 as it runs

### A hand charged by the three steps: as the plan says

- Two ready beads with no route, one in the city's scope and one in rig
  `alpha`'s, were each given the charge's record (`Charge for
  alpha/weforge-method.charged`, `Works: alone`, `Charge: below`) and the
  charge's metadata (`weforge.charge.hand`, `weforge.charge.at`), then
  assigned to the alias. `gc weforge-method hand alpha charged
  --no-attach` made the worktree and the branch and started the hand
  (14:37:00Z).
- Its first turn, with nothing sent to it, claimed the bead in the city's
  scope (`action work`, `reason ready_assignment`), which went in progress;
  the rig's bead stayed open and assigned.
- It started as `--name 'charged · alpha' --remote-control 'charged ·
  alpha'`, those four arguments first and the rest a plain hand's: the
  permission mode, effort, the settings file, a new conversation id, the
  prompt last. A hand of the slug `idle` in rig `beta` started as `idle ·
  beta`.

### `gc config show`: no agent named `hand` but the hand's own

`gc config show` lists three agents named `hand`, each the pack's (the
hand's description, `provider = "hand"`, `wake_mode = "fresh"`): at the
city, in `alpha` and in `beta`. The provider named `hand` adds no agent;
the only implicit agents are the city's provider's, `claude`, at the city
and in each rig, as in any city. The provider resolves `hand → claude →
builtin:claude`.

## The behaviours

### 1. A released bead assigned again: as the spec says

- The charged hand held the city's bead in progress and the rig's bead
  open, both with the charge's metadata. `gc weforge-method close hand
  alpha charged`, run from outside the hand (14:38:45Z), printed `closed:
  session`, `released: bead` for each, `removed: worktree`, `waiting:` for
  Gas City's last write, `removed: branch charged` and `removed:
  forge-branch charged`, and exited 0 (14:42:00Z).
- Both beads were then open and unassigned, with no `weforge.charge.*`
  key, read during the close and again after it. The bead that had
  been in progress kept upstream's claim keys (`gc.claimed_at`,
  `gc.session_id`, `gc.session_name`, `gc.work_dir`), which
  `release-if-current` leaves as the plan reads it; the open one had no
  metadata at all.
- Both were given the record, the metadata and the assignment again, and a
  new hand of the slug was started (14:43:24Z). Its first claim returned
  the rig's bead (`ready_assignment`). The hand closed that bead itself, by a
  typed command;
  43 s later the controller logged `Cycled fresh-mode session ... for bead
  reassign` and started it in a new conversation, whose first claim
  returned the city's bead, the one released from in progress
  (`ready_assignment`). The claim rewrote the session's id and name on it;
  `gc.claimed_at` kept the first claim's time.

### 2. A change of launch settings alone: as the spec says

- A hand of the slug `idle` in rig `beta`, holding no assigned work, had
  claimed `no_work` and was waiting. A patch on the city
  (`[[patches.agent]]`, `dir = "beta"`, `name = "weforge-method.hand"`)
  changed its agent's `args` alone, to `["claude", "--verbose"]`
  (14:52:34Z).
- The controller read drift in `Command` alone and logged `Launch-only
  config change for 'beta/weforge-method.idle', relaunched agent in warm
  box`. The same session was started again in place 45 s after the change
  (14:53:19Z): the same session id, source `startup`, a new conversation,
  `--verbose` among its arguments, and its first claim `no_work` again. It
  was not drained: it was still awake, the same session, more than seven
  minutes later.
- **The agent's `args` replace the provider's.** A first try set the
  agent's `args` to `["--verbose"]` (14:46:46Z). The command became
  `weforge-launch --verbose ...`, with no `claude` in it: Gas City puts an
  agent's `args` in place of its provider's, and the pack's provider holds
  the launcher's program there. The launcher refused (`weforge-launch:
  cannot start --verbose: No such file or directory`), the pane died during
  startup, the controller drained the session for its drift and then reaped
  it as stuck in creating. That run is no reading of the behaviour, since
  the change broke the launch; the patch was removed and the run above made
  with a fresh hand. Neither the live city nor its routes file sets `args`
  on the hand's agent today.

### 3. The wait after a detach: as the spec says

The scratch Mayor is the minimal template's named session, `mode =
"always"`. A tmux client was attached to it on the proof's own socket
(`#{session_attached}` read 1), and a patch on the city changed its
agent's `args` alone.

- **First run.** Attached just before the change, made at 14:54:10Z. The
  controller read drift in `Command` at every tick and did not restart the
  Mayor; it recorded the deferral on the session's bead
  (`attached_config_drift_deferred_at` 14:56:51Z). Detached at 14:58:48Z.
  The controller logged `Launch-only config change for 'mayor', relaunched
  agent in warm box`, and the Mayor started again at 15:01:57Z, 3 min 9 s
  after the detach: the same session, source `startup`, the new argument
  first.
- **Second run, attached past five minutes.** Attached just before the
  change, made at 15:02:46Z, and detached at 15:10:00Z. In those seven
  minutes the Mayor was not restarted, and the deferral's stamp was
  written again every two minutes (15:03:17Z, 15:05:19Z, 15:07:26Z,
  15:09:32Z). After
  the detach it read `attached=0`, and it was started again in place at
  15:14:57Z, 4 min 57 s after the detach.
- Gas City's source at `v1.5.1` gives the rule both runs show
  (`cmd/gc/session_reconciler.go:5877-5918`, `6050-6097`): while a terminal
  is attached, the deferral is stamped again whenever the stamp is two
  minutes old, so the hold lasts as long as the attachment; after a
  detach, the drift waits until five minutes after the last stamp
  (`sessionAttachedConfigDriftFalseNegativeLimit`). The restart therefore
  comes between three and five minutes after the detach, and a tick
  later at most.

## Also seen

- **An agent's `args` replace its provider's.** Behaviour 2's first try
  shows it: an `args` set on the hand's agent takes the place of the pack
  provider's `args = ["claude"]`, so the launcher is handed the first of
  the agent's arguments as its program and the hand cannot start. A city
  that sets `args` on the hand's agent must give `claude` first. Nothing
  in the live city does so today.
- **A session's `PATH` is the login path**, not the supervisor's, so the
  launcher and the `claude` it starts are found on the user's own path in a
  session. In the live city that is the system's path, where part 1's
  programs arrive with the deploy.
- A claim that takes a released bead writes the new session's id and name
  on it and keeps `gc.claimed_at` from the first claim.

## The scratch city

Stopped at 15:15:53Z with `gc stop` in the proof's own environment, which
unregistered the city from the proof's own registry, and its supervisor
then stopped by its process id (`SIGTERM`, `Supervisor stopped.`). Its tmux
server was gone, and no process was left whose command line names the
proof's directory or whose `HOME` or `GC_HOME` is inside it. The proof's
directory was then removed at 15:18:49Z, the city, its rigs, stores, homes,
sockets and the stand-in with it; the Mayor's charge file, which was there
before the proof, was left. The trace, the sessions' logs, the harness and
the double's answers are kept as one archive,
`/var/mnt/scratch/native-continuity/proof-evidence.tar.gz`, and the built
programs stay in `/var/mnt/scratch/native-continuity/target`. Babbie's
supervisor and the live city's store processes were the same processes at
the end as at the start, and its supervisor registry hashed the same. The
live city's tmux sessions were the same, with one more that the live city
started itself at 15:16Z, a hand of its own.
