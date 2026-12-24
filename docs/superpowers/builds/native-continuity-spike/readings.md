# native-continuity: the spike's readings

Date: 2026-11-18. The spike that native-continuity's spec asks the plan to
run first ("What the plan proves first, in a scratch city"), run by the
planning session from 00:58Z, before any task was written. Each behaviour
below is given with its reading: as the spec says, or how it differs, with
the evidence. Three differ, and the plan stops on them until the spec takes
them in. The scratch city is gone. The spec and the plan are in this
repository's history, at commit `34ecf013f2b1`.

## How it ran

On Babbie, on the city's pins: Gas City 1.5.1+7497, its supervisor's own
`bd` and Dolt, and the core and bd packs at `2e643dc2`. Gas City's source is
read at `v1.5.1`; a citation is a path and line there, and the core pack's
orphan sweep is `orphan-sweep.sh` in the pack's assets.

**Kept apart from the live city.** The scratch city lived under
`/var/mnt/scratch/native-continuity/plan/spike/`, made with `gc init
--template minimal --no-start`, with two rigs, `alpha` and `beta`, bound to
empty git repositories there. Every `gc` call ran under `env -i` with
`HOME`, `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside the
spike, upstream's method for an isolated run ("use GC_HOME for isolated
runs", in `gc start`'s own refusal of a changed `HOME`). The spike's
supervisor ran in the foreground on its own port with its own `GC_HOME`,
the city registered there alone, and its tmux socket was its own. Babbie's
supervisor registry hashed the same before and after; no session, bead or
order of the live city was read beyond the process table and the tmux
session list, and none was touched.

**The pack.** A spike pack named `weforge-method` held only the hand's agent,
the branch's `agent.toml` with a stand-in prompt, so that aliases and
templates have the pack's real form (`<rig>/weforge-method.<slug>`). No
order of WeForge's ran. Hands were started as `gc weforge-method hand`
starts them, without its forge check: the change's worktree, then `gc
session new <rig>/weforge-method.hand --alias <slug> --title <slug>
--no-attach`.

**The harness.** Sessions ran a stand-in for Claude Code as the provider's
command. It records its arguments, environment and directory, and runs the
settings file's hooks as Claude runs them: the start hook only at a
`startup` start, filtered by matcher; the prompt hooks at each line typed
in; the compaction hook on a marker line. A prompt line marked as the first
step runs as the session's first turn, which stands for a model that obeys
its prompt; a marked typed line runs as the session would run a command. So
the spike shows what Gas City does and what a session is given; it does not
show a model reading its prompt, and no Remote Control name was registered.
A real Claude ran for two minutes at the first start, not logged in, before
the provider's command was pointed at the stand-in.

The trace, the stand-in and every session's log were kept with the spike
in scratch; this record holds what they showed.

## The readings

### 1. A fresh manual session whose pane is killed: as the spec says

A hand with `wake_mode = "fresh"` whose tmux session was killed was started
again by the controller, by itself, within a minute: source `startup`, a new
conversation id, the whole prompt as the last argument, and the start hook
run.

### 2. The charge on the hook: as the spec says

- A ready bead in the city's scope, with no route, assigned to a rig hand's
  alias before the hand existed, and a blocked bead assigned to another,
  both stayed assigned through the controller's ticks and a run of the
  orphan sweep.
- The first hand's first turn, with nothing sent to it, claimed its bead
  (`action work`, `reason ready_assignment`), which went in progress. The
  second's claim returned `no_work`, its blocked bead untouched.
- A hand waiting with an empty hook was assigned a bead and was not
  restarted; nudged, it claimed the bead.
- Started again after its pane was killed, a hand's claim returned its own
  bead in progress (`existing_assignment`).
- A suspended hand's bead in progress survived the sweep. The controller
  woke the hand again within a minute, since assigned work wants a session
  awake, and it took its bead up again.
- The start hook's reminder named no work for a rig's hand whose bead is in
  the city's scope.
- The claim wrote the session's id and name, the time and the worktree's
  path on the bead. It wrote no branch in this spike.

### 3. A closed hand's beads: differs from the spec

The spec says the orphan sweep returns a closed hand's bead in progress to
open and unassigned within minutes. It does not.

- Two hands were closed with upstream's `gc session close`: one holding a
  bead in progress, one holding two open beads, one with no route and one
  routed to another agent.
- Within a minute the controller released the routed open bead. The open
  bead with no route stayed assigned. Both are as the spec says.
- The bead in progress stayed in progress and assigned to the closed hand's
  alias. Two runs of the sweep printed `orphan-sweep: reset 0 orphaned
  beads, skipped 1 unverifiable`. The foreign-identity gate vouches for the
  alias (`gc agent is-foreign` answers `local: session_record`); the skip is
  the liveness probe's. It probes each identity the claim recorded with `gc
  bd show <identity>`, and the claim records the session's name,
  `s-<session id>`, which is no bead id. That failed probe counts as
  unverifiable (`session_probe_failure_is_unverifiable`, any candidate other
  than the assignee), and an unverifiable claim is protected
  (`orphan-sweep.sh:273-336`). Every claim by a manual session records such
  a name, so this holds in any city, Babbie's included.
- A new hand of each closed slug took its bead up at its first claim: the
  bead in progress as `existing_assignment`, the open one as
  `ready_assignment`, with no new assignment.

What it changes: a bead in progress that a hand left when Gas City closed it
is not released; it waits, in progress and assigned to the alias, for the
next hand of that slug, which takes it up at once. The passages that say
otherwise are section 1's "What takes an assignment away" and its summary,
section 3's "Closing a hand releases its beads" (its reason) and "A hand
that Gas City closed is started again by the same three steps", section 4's
hand caught while still starting, the ledger's reason for the close step,
and the spike's item 3. The pack's close step, which releases a
deliberately closed hand's beads, rests on nothing the sweep does, and
stands.

### 4. One bead, and no routes: the bead routed to the hand agent differs from the spec

- **A second bead: as the spec says.** A living fresh hand whose first bead
  had closed, holding a second assigned bead, was stopped and started again
  in a new conversation (`Cycled fresh-mode session ... for bead
  reassign`), and its first claim took the second bead. Under the scratch
  store's slow ticks the cycle came about three and a half minutes after
  the close.
- **Other work: as the spec says.** With a ready unassigned bead and a
  ready bead routed to another agent, a hand's claim returned `no_work`.
- **A bead routed to the hand agent: differs.** The spec says such a bead
  "would be taken by whichever hand claimed next, a hand a person works in
  included". No hand's claim returns it: upstream admits a session that is
  not ephemeral to the routed tier only when its alias is the route's
  target (`namedSelfTargetAdmit`, `internal/config/workquery.go:844-869`),
  and a hand's alias never is. Instead the controller reads the route as
  pool demand for the hand agent and starts new sessions of it, with no
  alias and no person, which claim the bead and work it with the hand's
  prompt. The run started two, one of which claimed a rig's bead. The
  invariant stands, and its reason in the spec, the Mayor's role and the
  test changes: a route to the hand agent runs the hand's agent as a pool
  worker, which the old carve-out's first protection was meant to prevent.

### 5. The hooks: as the spec says

Under upstream's settings file, with no exclusion, a hand's compaction ran
`gc handoff --auto "context cycle"` (`restart skipped`); the mail appeared
in the next prompt's mail check, was not shown at the one after, and was
closed. A hand's own `gc handoff "HANDOFF: ..."` restarted it in a new
conversation with the mail unread in the start hook's output; marked read
at once, it was shown at no later prompt.

### 6. The launcher: as the spec says, with one choice the spec does not name

A prototype launcher, named as a provider's command with the program it
starts as its first argument, and a provider in the pack inheriting from
the city's own `claude` (`hand → claude → builtin:claude`):

- Hands of one slug in rig `alpha`, rig `beta` and at the city started as
  `--name 'twin · alpha' --remote-control 'twin · alpha'`, `twin · beta`
  and `twin · city`. Every other argument was a plain hand's, in the same
  order with the prompt last: the permission mode, effort, model, the
  settings file, a new conversation id. The environment was the same, the
  city's provider's own variable included. The start hook ran, and Gas City
  saw each session alive for the rest of the spike.
- The launcher fell back, run directly, for an alias it cannot read (empty,
  `mayor`, an empty slug, a slug with a slash): every argument passed in
  order, the name `hand · slug unread`, one line in its log. In front of
  another program it added nothing. A hand started with no alias is given
  one by Gas City, `<rig>/weforge-method.hand-adhoc-<hex>`, which reads as a
  slug.
- **The provider's name decides whether it brings agents.** Gas City makes
  an implicit pool-worker agent for every provider, at the city and in each
  rig (`InjectImplicitAgents`, `internal/config/config.go:3737-3800`, the
  mechanism of `gc session new claude`), except where an agent of that name
  already exists in that scope. A provider named `weforge-hand` added three
  agents of that name, each running the core pack's pool-worker prompt
  through the launcher; named `hand`, the hand agent's own name, it added
  none.
- Read, not run: that `--name <n> --remote-control <n>` lists a session
  under `<n>` in Remote Control is the city's own practice for the liaison.

### 7. A fresh named session: as the spec says, but for which deliveries restart it

- A killed pane, `gc handoff` and `gc runtime request-restart` each started
  the scratch Mayor (`always`, `fresh`) in a new conversation with its
  prompt on the command line, the handoff mail added by the start hook.
  Its claim found a bead routed to `mayor`, upstream's sling to the Mayor.
- **Which changes alter the launch configuration**, from the controller's
  drift diagnosis:

  | Change | Drift | The Mayor | A hand with assigned work | A hand with none |
  | --- | --- | --- | --- | --- |
  | The Mayor's prompt's text | none | not restarted | not tried | not tried |
  | A skill added to the pack | `FPExtra`: each skill's content hash | restarted in 24 s, a new conversation | held, a blocked bead counting as assigned | drained to asleep, until woken |
  | The agent's `args` | `Command` | held while a terminal was attached; restarted 3 min 52 s after the detach | not tried | not tried |
  | The hand's provider | `Command`, `FPExtra`, `OverlayProviders` | not tried | held | not tried |
  | The city's settings file, by `<city>/.claude/settings.json` | none: `No config changes detected` | not restarted | not restarted | not restarted |

  Read: the model and effort are in the command; an agent's or provider's
  `env` counts only for allow-listed `GC_` and `BEADS_DIR` keys
  (`internal/runtime/fingerprint.go:174-205`); MCP servers, the wake mode
  and each skill's content are in the fingerprint
  (`cmd/gc/skill_integration.go:276`, `cmd/gc/cmd_start.go:1771-1773`). A
  change of the wake mode alone was not read on the Mayor, whose record
  carried a pending reset from the spike's own earlier restart.
- **Differs from the spec:** "Most deliveries restart no standing session,
  since a prompt's text is not part of the launch configuration." A
  delivery that changes any skill a standing session has, the pack's or an
  import's, changes its launch configuration and restarts it within a tick.
  The spec's practice, that the Mayor asks the liaison before such a
  delivery, stands and applies to more deliveries than the spec supposes.
- **Remote Control and attachment.** Attached means a tmux client is
  connected (`#{session_attached}`, `internal/runtime/tmux/tmux.go:1683`).
  Remote Control is the provider's own connection, so a conversation held
  over it counts as not attached: read, and the launcher's sessions read
  `attached=0`.
- **The warning.** `always` with `fresh` is a load warning, printed on
  standard error by every `gc` command that loads the city, in every
  session, hook and order; the hooks' standard error reaches no session's
  context, and a command run in a session shows it. In the live city, with
  both standing sessions fresh, it is two lines on each command. It is not
  fatal, even in strict mode.

### 8. The liaison's note: as the spec says

A named session sent itself a mail at 01:53:40Z, marked it read as it was
sent, and kept its id in one line in its working directory. The note was
shown neither at the next prompt nor by the start hook after `gc runtime
request-restart`. The controller closed it at 02:55:28Z (`mail gc-swept:
read mail bead past gc retention window`), after which the inbox showed
nothing. A fresh start at 02:56:38Z, whose start hook showed no mail, read
the line and then the note whole by its id with `gc mail read <id>`.

### 9. The cut-over: as the spec says

- A hand started under today's agent, holding an open bead assigned to its
  alias, was not restarted when its agent's wake mode changed, nor when its
  provider changed to the launcher's: at every tick `Skipping config-drift
  drain ...: live assigned work found`, its conversation unchanged.
- After it wrote a note on its bead, `gc session reset <alias>`, run from
  outside it, stopped it and started it fresh through the launcher (`cutover
  · alpha`), and its first claim took its bead. A request from outside is
  the form the old hand's prompt needs, since it forbids the hand to request
  a restart.

## Also seen

- `bd` refuses to close a bead in progress that is assigned to another
  actor (`cannot close ...: assignee is "<alias>", actor is "<actor>";
  reclaim or use --force`). A phase bead a hand holds is closed by whoever
  the loop names after the hand's close has released it, or by the hand.
- A hand with no assigned work is drained by a change of its launch
  configuration and stays asleep until something wakes it; it is stopped,
  not restarted.
- The settings file's content is not in the fingerprint: a session runs the
  hooks it started with until its next start.

## The scratch city

Stopped at 02:58Z with `gc stop` and `gc supervisor stop` in the spike's own
environment, which unregistered it from the spike's own registry; no process
naming the spike's tree was left, and its tmux server was gone. The spike's
directory was then removed, the city, its rigs, stores, homes and sockets
with it. The trace and the sessions' logs are kept as one archive beside the
spike's log in scratch. Babbie's supervisor and the live city's five stores
were the same processes at the end as at the start, its tmux sessions the
same, and its supervisor registry hashed the same.
