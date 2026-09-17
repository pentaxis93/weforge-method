# weforge-run

A small, method-independent runner for bounded advances of one *body* of work in
one checkout. It launches a fresh coordinator per attempt, enforces exclusion
among participating executions, keeps finite limits, honours an explicit stop and
applies one bounded recovery after an unsuccessful attempt.

The runner owns operational facts only: identities, allowances, ownership,
receipts and logs. It never parses or writes the work record, never interprets
Markdown and never decides what the work means — the method does that and returns
one disposition per attempt. Exit codes and prose never establish that the work
succeeded.

Python 3.11+ standard library only. `bin/weforge-run` resolves `runtime/` from its
own distribution root, never from the caller's directory.

## Commands

```text
weforge-run menu    --json
weforge-run dispatch --request REQUEST.json [--invocation INVOCATION.json]
weforge-run start   --request REQUEST.json
weforge-run resume  --workspace PATH --body BODY --run RUN [--answers ANSWERS.json]
                    [--execution EXECUTION.json]
weforge-run inspect --workspace PATH --body BODY [--run RUN] --json
weforge-run stop    --workspace PATH --body BODY --run RUN
weforge-run worker  launch   --invocation INVOCATION.json --request WORKER.json
weforge-run worker  register --invocation INVOCATION.json --handle HANDLE.json
weforge-run worker  settle   --invocation INVOCATION.json --worker ID --evidence FILE
```

`menu` reads the operator-owned worker routing configuration without launching
or writing. `dispatch` selects no model of its own: it validates a request tied
to that menu's digest and runs the configured route either standalone or through
the supplied active invocation's existing worker ownership. The installed
[configured-routing reference](../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
defines configuration precedence, the request/result JSON, required-skill paths,
recovery and both execution modes. The initial taxonomy shown there is sample
operator data, not runtime defaults.

`start` is foreground, but its run segment is supervised by a detached process in
its own session: killing the front-end neither releases ownership nor stops the
live invocation. From just before that fork until its result is emitted (and, for
`bin/weforge-run`, until it exits) the front-end owns SIGINT: an interrupt before
the supervisor's outcome arrives detaches it with exit 5, outcome `detached` and the
exact `stop` command; later or repeated interrupts only let the result being emitted
finish. None escapes as a traceback. `resume` always starts fresh coordinators (never a harness
conversation resume) and retains consumed allowance, recovery state and context.
A stopped run needs an explicit `resume` to clear its stop. An exhausted run
cannot resume; inspection gives the exact new-start command. `inspect` is
read-only: it opens committed files and creates no directory, lock, socket,
bytecode or repair state, and it does not probe processes or supervisor liveness.

Exit codes: `0` a usable returned disposition, a completed inspection or a
recorded stop/worker action; `2` invalid input or preflight; `3` ownership
blocked; `4` stop or limit; `5` unresolved execution failure or unreadable state.
Every machine-readable outcome carries a reason and a next action, and usually the
exact `next_command`.

## Documents (version 1)

All input and output is strict JSON: unknown fields, duplicate keys, non-finite
numbers and non-positive limits are rejected before anything is launched.

- **REQUEST.json** — `schema_version`, `workspace` (canonical checkout),
  `body` (stable ID), `record` (owning record path in the checkout), `entry`
  (text plus readable context files), `assignment` (`work`, `return_condition`,
  optional `unit` and `exclusions`), `context`, `authority` (request, endpoint,
  constraints, decisions), `execution` (backend, exact model, effort, explicit
  permissions, optional plugin skills) and optional `limits`.
- **Prepared invocation** (`invocation.json`, written by the runner) — the fields
  above plus runner-issued `run_id`/`invocation_id`, `attempt_kind`
  (`advance` or `reconcile`), absolute `operational_dir`, `run_dir`,
  `invocation_dir`, `result_path` and `control_socket`, the remaining
  `allowance`, `prior` (`receipt`, `invocation`, `checkpoint` of the attempt this
  one follows) and any pending `answers`. Callers cannot choose the result path.
- **result.json** — one `disposition` (`continue`, `await-decision`, `blocked`,
  `fulfilled`), the run/invocation identities, a `checkpoint`
  (`id`, `phase: returned`, `record`, `sha256` of the exact record bytes),
  `reason`, `next_action`, `evidence` and `questions`. It is submitted over the
  control socket and stored by the supervisor.
- **ANSWERS.json** — answers by saved question ID; unknown or duplicate IDs are
  rejected. Answers are preserved until a valid associated result acknowledges
  them; a failed attempt never consumes them.
- **WORKER.json** `{schema_version, argv[], cwd?, stdin?, seconds?, env?}`;
  **HANDLE.json** reserves (`harness`) then attaches (`worker`, `handle`);
  **EVIDENCE.json** settles a native handle with a harness-observed
  `terminal_status`, `observed_by` and `observation`.

## Operational records and cold discovery

Everything operational lives outside the work record, under the checkout's own Git
directory, in private directories (0700) and files (0600):

```text
<git-dir>/weforge/registry.json            record <-> body registration
<git-dir>/weforge/runs/<body-key>/body.lock, barriers/<id>.json
<git-dir>/weforge/runs/<body-key>/<run>/   request.json, status.json, journal/NNNNNNNN.json,
                                           control.lock, stop.json, answers.json,
                                           execution.json, supervisor.log, control.sock
<git-dir>/weforge/runs/<body-key>/<run>/invocations/<id>/
                                           invocation.json, result.json, observation.json,
                                           stdout.log, stderr.log, record.snapshot, workers/
```

After any interruption, find them with `git rev-parse --absolute-git-dir` and read
them with `inspect --json`; no temporary path has to be remembered. The journal is
append-only (`reservation`, `charge`, `receipt`, `carry`); status and pointers are
replaced atomically with fsync of the file and its directory. A new run is staged
in a `.tmp.run.<run>` sibling and published by one rename once its request, status
and any `carry` entry are committed; only then does it become current. Incomplete
temporaries (`.tmp.` prefix, including an unpublished staged run) are retained for
diagnosis and never read as state.

## Limits and accounting

Defaults: 900 s per invocation, 3600 s total execution, 8 invocations, 5 s
termination grace, 10 MiB captured per output stream. Positive finite overrides
are recorded in the run's request. Every launch is reserved durably before the
spawn, including a reconciliation and a spawn that then fails. Each attempt has
exactly one receipt and one final attributed charge; supervision and worker
draining are charged too. Segment setup (control-socket startup, adapter preparation,
reservation and spawn) is part of the elapsed time charged exactly once, including
when socket startup fails. The remaining total is re-assessed with that time under
launch serialization before reserving and again before releasing the gate; setup is
taken from the invocation's window, never added to it, and a launch whose window has
closed is declined (before reservation nothing is recorded; after it the unreleased
attempt gets a failed receipt and its charge). When a crash leaves an attempt's elapsed time
unknowable, it stays charged at its reserved maximum — time is never recovered by
clock rollback. Termination grace permits cleanup only, never another invocation.
There is no token or cost budget.

## Transitions

| Observation | Action |
|---|---|
| Valid `continue`, all workers settled, allowance left | fresh advance, unchanged scope |
| Valid `await-decision` | stop; expose saved questions; answers only by ID on explicit resume |
| Valid `blocked` | stop with the prerequisite and next action |
| Valid `fulfilled` | stop; preserve the method's verdict |
| Failed process, or no usable associated result | preserve outputs and the prior checkpoint, settle ownership, then one reconciliation |
| Reconciliation returns a valid result | apply its disposition; a further advance may follow within limits |
| Reconciliation has no usable result | stop unresolved (exit 5); never reconcile recursively |
| Stop, invocation timeout, total or count exhaustion | terminate supported handles; launch nothing further |
| Live or unresolved worker, uncertain owner | no handoff until bounded observation resolves it |

A result is usable only when the coordinator exited by itself with status 0, its
whole recorded process group is gone and the result still validates against the
current record bytes.

**What automatic continuation does and does not do.** A `continue` result
launches a fresh coordinator from the same request. The assignment's `work` and
`return_condition` are reused verbatim, and the runner never narrows them from a
result: there is no next-assignment field, record parser or `next_action` channel.
Progress across advances therefore depends on how the request is written. The
method's [runtime reference](../methodologies/superpowers/skills/weforge-superpowers/references/runtime.md#request-patterns)
documents two supported patterns:

- **A reusable objective request.** It asks for one useful unfinished step toward
  the endpoint. Each fresh coordinator reconciles the owning record and records
  the concrete advance it chose. It returns `continue` while authorized work
  remains and `fulfilled` only at the endpoint.
- **A fixed direct assignment.** It names one stage and returns `fulfilled` once
  that stage is met. A new request carries the next stage.

A fixed assignment that keeps returning `continue` repeats. Qualification
observed three successive advances that each reported the condition already met,
spending the allowance without new work. Continuation stays finite either way,
so bound each run with `max_invocations`.

**The single reconciliation.** A failed advance gets at most one fresh
`reconcile` invocation. Its reservation names the attempt it reconciles and is the
durable recovery-used flag: committed under the run's control lock, after the stop
check and before any gate is released, so it survives restarts and a failed spawn
still consumes it. Its assignment is a fixed, method-independent template —
inspect the previous invocation, its logs, checkpoint and effect evidence; repair
or record the observed state through the method; return without retrying the
original assignment and without new development or publication; return `blocked`
with the observation needed when an effect has no observable receipt or readback,
never assuming it failed and never repeating it. The template carries the original
exclusions, unit and authority and cannot expand the endpoint; for an attempt carried
from an earlier run it carries the union of that run's exclusions and the new request's,
because both bound the work. Only a later
independently successful advance restores the single reconciliation for a later
failure. Stop and exhausted limits outrank recovery; an explicit new `start`
carries an unresolved attempt (a `carry` entry committed before the new run
becomes current) into a reconciliation-only first attempt under its own new finite
allowance.

## Enforced guarantees

Tested with real processes, on Linux with a local filesystem:

- **Exclusion.** One supervisor per body per checkout holds the body lock for the
  whole segment. Symlinked record aliases map to the same body; an alternate body
  ID for a registered record, and one body ID for two records, are rejected.
  Registration is serialized by a checkout-level lock, and `flock` semantics are
  proven by a two-process contention probe before every segment.
- **Gated launch.** A child never executes before its identity (boot ID, pid,
  start time, process group, session) is durable. If the supervisor dies before
  the gate opens, the child exits without assignment effects.
- **Barriers.** Ownership is recorded before a launch and cleared only by a
  definite observation or handle-specific terminal evidence. A free kernel lock,
  a lost registry or a journal gap never authorizes another coordinator.
  Unexpected observation errors are `unknown`, never `exited`.
- **Termination.** The whole recorded group, including members that survive the
  leader, is terminated (TERM, then KILL within the grace) before settlement.
  Identity is compared before signalling, so pid reuse is never targeted. On the
  cold path an orphaned group past its recorded deadline plus grace is terminated
  through per-process pidfds verified after opening; before that deadline it
  blocks. This is local observation and needs no model invocation.
- **Stop.** Durable, serialized with the launch path by the control lock, and
  recordable without a live supervisor. No gate opens after an acknowledged stop;
  only an explicit resume clears it.
- **Limits.** Count and total-time exhaustion, invocation timeout and output
  overflow launch nothing further and keep the captured bytes.
- **Cold restart.** After a supervisor dies at any point, the next command settles what
  is definitely over, records an orphaned attempt as failed at its reserved maximum and
  repairs a status left stale at `running` from the records. Inspection reports such a
  status as stale, with the status the records imply, instead of presenting it as live.
- **Recovery.** At most one reconciliation per failure, persisted before launch;
  never recursive; never a blind retry of the original assignment.

## Harness adapters

Two adapters implement the coordinator interface — `preflight(execution)`,
`prepare(invocation)` and `observe(events, returncode)` — plus the routed-worker
interface `prepare_worker(...)` and `worker_response(...)`. The CLI holds them in
a fixed mapping (`codex`, `claude`); there is no discovery or plugin loader. The
runner and dispatcher own supervision, limits and ownership, while an adapter
only describes one launch and reports what the harness exposed.

- [`harnesses/codex/lifecycle.py`](../harnesses/codex/README.md) — a fresh
  `codex exec` with JSONL events and a last-message file.
- [`harnesses/claude/lifecycle.py`](../harnesses/claude/README.md) — a fresh
  `claude --print` session with stream-JSON output and an explicit session ID.

Both preserve the supplied model, effort and permission settings exactly: no
substitution, no fallback model, no implicit broadening, and no outer `--resume`
or `--continue` — an outer coordinator is always fresh. A runner-controlled flag
conflict, an unsupported setting, a missing CLI, an authentication or permission
failure and an unavailable model are visible failures: preflight refuses them
with a reason and nothing is launched. Each adapter's README records the probed
CLI version, the exact argv and the observations that stay unresolved.

## Unsupported, and observations with limits

- Only Linux with a readable `/proc` and a local filesystem is supported; other
  platforms and filesystems fail preflight without launching, and the explicit
  sequential path (no runtime records) stays available in checkouts without
  runtime participation.
- Processes that leave their recorded group (`setsid`/`setpgid`) and external
  writers that never registered are outside this protocol. Enforcement among
  participants is not a claim of global control.
- A native worker handle's lifecycle is known only through supplied harness
  evidence; the runner cannot query or terminate it. Parent exit, elapsed time, a
  clean checkout or a bare "done" never settle it.
- A leader that is gone while group members remain is `unknown`: those members
  cannot be verified, so they are never signalled and they keep blocking.
- There is no kill-proof watchdog. After a SIGKILL of the supervisor a released
  coordinator runs unsupervised until it exits or its deadline passes; its barrier
  blocks other writers meanwhile, and its attempt stays charged at its reserved
  maximum.
- Between a live supervisor's own status write and its next reservation, inspection
  cannot tell it from one that has just died: both read as running. The next command's
  cold path repairs the difference, and a live supervisor still holds the body lock, so a
  competing start or resume is refused meanwhile.
- Result submission is association, not authentication: any process of the same
  user that reaches the control socket and knows the active invocation ID can
  submit. The runner re-validates every result after the group ends.
- Hard links to the owning record are not aliases of it: an atomic record
  replacement breaks them, so they are separate records.
- An adapter never widens what it was given: a runner-controlled flag conflict,
  a blanket bypass request or an unsupported setting fails preflight instead.
  `codex exec` exposes no model in its event stream, so a Codex reported-model
  mismatch cannot be observed; Claude's stream-JSON `init` event does expose one.
  Neither adapter can observe or terminate a native handle its CLI starts outside
  the recorded process group. There is no plugin loader, and tests inject their
  own adapter explicitly.

## Installed distribution

[`distribution.json`](distribution.json) is the complete list of regular files a
consumer installs to run `weforge-run` away from a source checkout: the entry
script, the production `runtime/` modules (including the one package
initializer the imports need), both harness lifecycle adapters, the Codex
plugin-skill resolver the Codex adapter loads by its relative path, this README
and the manifest itself. Tests, fixtures and qualification records stay in
source. The harness directories are namespace packages and need no initializer.

A consumer copies each listed path, with its Git executable bit, to the same
relative path under one directory per source revision, then exposes
`bin/weforge-run` on `PATH` (a symlink is fine: the entry resolves its real path).
The method skills that an active run names in its entry and context are
installed from their own `skills.json` manifests; a consumer that keeps them
beside the runtime under the same revision directory gives those paths the same
lifetime. Upstream Superpowers is never part of this payload. Keep earlier
revision directories while runs prepared from them may still read them.

The packaging check (`methodologies/superpowers/checks/check.py`) verifies the
manifest is sorted, tracked, regular and complete; the runtime suite runs the
read-only commands and loads both adapters and the resolver from a copy made
from the manifest alone.

## Checks

```sh
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
```

That suite proves the mechanics with real processes and fake adapters. What a
real coordinator actually does with the contract is a separate question, and
[checks/qualification.md](checks/qualification.md) records how the complete
lifecycle was qualified against the real Codex and Claude CLIs: the method, the
supplied execution settings and their consequences, and the index of every
trial's artifacts. Trials against live models are not reproducible in the strict
sense; the suite above is the reproducible part.
