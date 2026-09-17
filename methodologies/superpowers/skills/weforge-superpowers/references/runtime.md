# Runtime coordination

Some checkouts supply `weforge-run`, a method-independent runner that launches a
fresh coordinator per bounded advance, enforces exclusion among participating
executions of one body, keeps finite limits, honours an explicit stop and allows
one bounded recovery after an unsuccessful attempt. This reference is the
documented entry the [policy](../SKILL.md) requires when such a protocol exists.

The runner owns operational facts only — identities, allowances, ownership,
receipts and logs. It never parses the work record and never decides what the
work means. The [advance state contract](advance-state.md) still owns the record,
its checkpoints and the meaning of a return. Its Markdown block is not a wire
schema; in runtime mode the same block additionally carries the runner's
identities, and `runtime_bridge.py` beside this file converts a read-back
checkpoint into the runner's version 1 result.

Exit status and prose never establish that the work succeeded. A returned
disposition does.

## Is this checkout runtime-enabled?

Operational records live outside the work record, under the checkout's own Git
directory. Discover them; never remember a temporary path:

```sh
git rev-parse --absolute-git-dir            # <git-dir>
ls "$(git rev-parse --absolute-git-dir)/weforge/runs"   # bodies with runtime participation
weforge-run inspect --workspace "$PWD" --body BODY --json
```

`inspect` is strictly read-only: it opens committed files and creates no
directory, lock, socket, bytecode or repair state. If no operational records
exist for this body, the checkout has no runtime participation for it and the
explicit sequential path below applies unchanged.

A live or unresolved runtime owner cannot be bypassed by working sequentially in
an enabled checkout. Resolve ownership first. A delegated worker is not such a
bypass: it works under its caller's ownership and does not enter the runtime.

## Entry

| Situation | Entry |
|---|---|
| A new bounded advance | `weforge-run start --request REQUEST.json` |
| Continue after `continue` | `weforge-run resume --workspace PATH --body BODY --run RUN` |
| Supply saved answers | `weforge-run resume … --answers ANSWERS.json` |
| Report state, take no ownership | `weforge-run inspect … --json` |
| End a run explicitly | `weforge-run stop --workspace PATH --body BODY --run RUN` |

`resume` always starts a fresh coordinator; it is never a harness conversation
resume, and it retains consumed allowance, recovery state and objective context.
A stopped run needs an explicit `resume` to clear its stop. An exhausted run
cannot resume on exhausted allowance: inspection gives the exact new-start
command, and a new `start` gives new finite allowance without clearing ownership
barriers or reconciling work on its own.

### Request patterns

While a returned disposition is `continue` and allowance remains, the runner
launches a fresh coordinator from the *same* request bytes. It never narrows the
assignment from a result, and it interprets only the disposition. There is no
next-assignment field, no record parser in the runner and no `next_action`
channel. Two patterns are supported.

**Reusable objective request.** `entry.text` loads the installed policy and
invokes `orchestrate --once`; `entry.files` names readable installed context.
`assignment.work` means: advance the accepted objective by one useful unfinished
step within the supplied scope. `return_condition` means: one such bounded
advance is checkpointed, or an earlier decision, blocker or the endpoint is
reached. These request-level bounds, with `authority`, stay fixed for the whole
run. Each fresh invocation first reconciles the latest owning record. It then
chooses the concrete advance: selected unit, practice and local return condition.
It records that choice in its checkpoint. The choice narrows work within the
request, never its authority. Such an invocation returns one of the
[advance state dispositions](advance-state.md#questions-and-return):

- `continue` only when its advance changed durable state toward authorized
  unfinished objective work and a further useful advance is available now;
- `blocked` or `await-decision` when nothing authorized can advance until an
  external event or decision, never `continue`, which would relaunch the same
  stalled request until the invocation limit;
- `fulfilled` only when evidence verifies `authority.endpoint`.

For example (fields as `protocol.validate_request` accepts them; paths are
illustrative and must be readable at `start`):

```json
{
  "schema_version": 1,
  "workspace": "/srv/checkouts/tally",
  "body": "TALLY",
  "record": "public/docs/work.md",
  "entry": {
    "text": "Load the weforge-superpowers policy and run orchestrate --once for body TALLY. Reconcile the owning record first, advance the objective by one useful unfinished step, and return through the runtime bridge.",
    "files": ["/opt/weforge/skills/weforge-superpowers/SKILL.md",
              "/opt/weforge/skills/orchestrate/SKILL.md"]
  },
  "assignment": {
    "work": "Advance the accepted TALLY objective by one useful unfinished step within the supplied scope.",
    "return_condition": "One such bounded advance is checkpointed, or an earlier saved decision, blocker or the endpoint is reached.",
    "exclusions": ["Publication and delivery"]
  },
  "context": {"spec": "public/docs/spec.md"},
  "authority": {
    "request": "Implement the selected TALLY units through verified local integration.",
    "endpoint": "Every selected TALLY unit implemented, reviewed and integrated locally with passing checks; nothing published.",
    "constraints": ["No publication or delivery"]
  },
  "execution": {"backend": "codex", "model": "gpt-5.6-sol", "effort": "high",
                "permissions": {"sandbox": "danger-full-access", "approval": "never"}},
  "limits": {"max_invocations": 4}
}
```

**Fixed direct assignment.** `work` names one concrete stage, such as planning
TALLY-1 or a direct practice, and `return_condition` names that stage's end.
Its endpoint is that assignment, so it returns `fulfilled` when the condition is
met. That includes a fresh invocation that finds it already met, rather than a
repeated `continue`. A planning-only or direct entry keeps its narrower endpoint.
The next stage needs a new request. WM-6 qualification observed why: three
successive advances of one fixed request each reported the condition already
met. The run spent its allowance without new work. The runner itself still
repeats request bytes, so that repetition stays bounded by `max_invocations`.

Under either pattern, a `reconcile` attempt (`attempt_kind: reconcile`) follows
the runner's recovery template below. No entry text overrides it or repeats the
failed assignment. Saved questions and blockers stop the run normally. Where the
body has no runtime records, the explicit sequential path below applies.

### Direct practices in an enabled checkout

A direct practice uses the same start surface with one invocation and the
requested practice as the `entry` text. It does not invent a separate mechanism.

- An existing interactive coordinator that does **not** hold the active
  invocation hands off to that managed entry before it writes. It never takes a
  lock with a short-lived helper and then continues unlocked.
- A managed coordinator verifies its live invocation over the control socket and
  then composes practices under that one ownership. Composed practices reuse the
  active ownership and never spawn a recursive coordinator.
- Read-only progress takes no ownership and needs no invocation.

### The explicit sequential path

Where a body has no runtime participation, `orchestrate --once` remains one
manual invocation exactly as the [advance state contract](advance-state.md)
describes: method-generated invocation IDs, a prose return and WM-5's bounded
observation limits. First use in a checkout with no runtime records needs no
prior process inventory and no runner records. Runtime mode changes only two
things: the runner issues the identities, and the return is submitted through the
bridge instead of being reported as prose.

## The current-advance block in runtime mode

Every rule of the shared contract still applies: a prepared checkpoint before
assignment effects, in-progress checkpoints at consequential progress, the
replacement and readback sequence, and retention of review and check evidence
before a checkpoint is replaced. Operational logs are not the durable work
record.

In runtime mode the block additionally names the runner's identities, so the
returned checkpoint can be associated with exactly one invocation:

| Field | Content |
|---|---|
| `Run` | The runner-issued run ID from the prepared invocation |
| `Invocation` | The runner-issued invocation ID; runtime mode adopts it instead of generating one |
| `Checkpoint` | This checkpoint's ID, repeated verbatim in the block's final completion marker |
| `Phase` | `returned` only when the advance is returning |

The block ends at its own matching `Checkpoint complete: <checkpoint-id>` line,
and at the next ATX heading of any level. A marker or a field line in a later
section therefore never completes or overrides this block. Fenced code spans
inside the block (opened by three backticks or three tildes) are literal content:
a heading-like comment, a field-like line or a quoted marker inside a fence is
never mistaken for structure, so a checkpoint may quote command output safely.
Outside a fence the block must contain no example marker line. Each field label
may appear only once: a repeated label is refused rather than resolved last-wins.

## The bridge

The coordinator's prompt names an absolute `invocation.json`. It carries the run
and invocation identities, the assignment, context, authority, remaining
allowance, the owning record, the absolute result path, the control socket and
any pending answers. Read it before acting.

After the returned checkpoint is written **and read back**, submit the result:

```sh
python3 <this directory>/runtime_bridge.py submit \
  --invocation "$INVOCATION_JSON" \
  --disposition continue|await-decision|blocked|fulfilled \
  --reason "…" --next-action "…" \
  [--checkpoint CHECKPOINT-ID] [--evidence PATH]… [--questions QUESTIONS.json]
```

The bridge verifies the invocation is still the live one, reads the record back,
validates the block, hashes the exact record bytes and submits one version 1
result over the control socket, which the supervisor stores atomically. The
coordinator needs no write access to Git metadata.

- `verify` confirms this invocation is live without returning anything.
- `preflight` probes that the configured harness permissions actually read the
  entry and context files, read the owning record and reach the control socket.
  An unreadable input or a permission-refused socket connect exits 2 as an
  explicit unsupported configuration to report — never a reason to broaden
  permissions.

### Saved questions

`--questions QUESTIONS.json` carries the questions an `await-decision` return
saves. The file holds a list of question objects, or an object with a
`questions` list. Version 1 accepts exactly these fields, and the bridge refuses
any other locally — naming the offending field — before `submit` verifies the
invocation, reads the record or exchanges a result with the supervisor. The
coordinator has already written its checkpoint; the bridge never writes the
record:

| Field | Required | Content |
|---|---|---|
| `id` | yes | Short identifier (letters, digits, `.`, `_`, `-`); the ID an answer is later supplied by, and unique within the file |
| `text` | yes | The question itself |
| `blocked_work` | yes | The work that cannot proceed until it is answered |
| `context` | no | What leaves it unsettled |
| `options` | no | A nonempty list of candidate answers |

The [advance state contract](advance-state.md) names some of these differently
in the record: its `question` is `text` here, `why_unsettled` is `context`, and
`dependent_work`, `independent_work` and `independent_work_permitted` are
described in `blocked_work`. Use the names above in the submitted file; the
record keeps the contract's own vocabulary.

| Exit | Meaning |
|---|---|
| 0 | The supervisor accepted and stored the result |
| 2 | Invalid input, an unusable prepared invocation, an unsupported or inaccessible configuration (including harness permissions that refuse `connect()` to the control socket with `EPERM` or `EACCES`), or a request the supervisor rejected as malformed |
| 3 | The record or its current-advance block cannot produce a valid result |
| 4 | The supervisor refused the association: a stale or no longer active invocation |
| 5 | The control socket is unreachable (for example `ECONNREFUSED` or `ENOENT`), the exchange failed, or the supervisor reported an internal error |

A configuration problem is always 2 and a checkpoint problem always 3, so an
inaccessible tool surface is never mistaken for a checkpoint to reconcile.

The bridge never writes the owning record. A refused return leaves the last
complete checkpoint and its linked evidence exactly as the method wrote them;
reconcile from observed facts rather than from any candidate file. These cannot
produce a valid result:

- an incomplete block, or a completion marker that belongs to another section;
- a marker that does not match the block's own checkpoint ID;
- a field label repeated inside the block;
- a phase other than `returned`;
- a block naming another invocation or run than the prepared one;
- an abandoned replacement candidate standing in for the authoritative record;
- a returned checkpoint that does not acknowledge every supplied answer.

Supplied answers are preserved until a valid associated checkpoint acknowledges
them. Acknowledgement is checked in the block's `Decisions` (or `Answers`) field,
where **exactly one line — or one bullet item — must carry all three** of: the
question ID as a whole token, the answer's own text, and its supplied source.
Write each acknowledgement on its own single line:

    Decisions: Q1 answered: keep the existing plain output format (source: caller)

or as one bullet item per question:

    Decisions:
      - Q1 answered: keep the existing plain output format (source: caller)
      - Q2 answered: defer the table layout (source: operator)

Lines are never joined for this check, so an acknowledgement wrapped or split
across two lines is refused rather than accepted. Keep each one on a single line,
even a long one. Spreading the ID, answer and source across separate decisions
does not count, because one decision must not borrow another's wording. Neither
does re-stating the still-open question, nor naming the ID and source without the
answer. Once the runner
accepts a result it clears that run's pending answers, and it parses no Markdown,
so this checkpoint field is the only place the answer is durably recorded: a
failed process must never silently consume one. `await-decision` carries its
saved questions in both the record and the submitted result.

Submitting is association, not authentication, and it is not success: the runner
re-validates the result after the process group ends. A record changed after the
return, a nonzero coordinator exit or a surviving process group all make an
otherwise well-formed result unusable, and recovery follows.

## Recovery, stop and limits

Read `unresolved_attempt` and `next_command` from `inspect --json` rather than
`execution_status` alone. `attempts[].reconciles` marks a spent reconciliation;
`status_stale` with `recorded_execution_status` describes a status the cold path
has not repaired yet, not a live invocation.

A failed advance receives at most one reconciliation, never recursively. Its
assignment is the runner's fixed template: inspect the previous invocation, its
logs, checkpoint and effect evidence, then repair or record the observed state
through the method and return — without retrying the original assignment and
without new development or publication. When an external effect has no observable
receipt or readback, return `blocked` naming the observation needed; never assume
it failed and repeat it. Stop and exhausted limits outrank recovery.

Live or unresolved workers block a handoff until bounded observation resolves
them. A native handle the harness started outside the recorded process group
cannot be queried or terminated by the runner: it needs handle-specific terminal
evidence. Parent exit, elapsed time, a clean checkout or a bare "done" never
settle it.

## Harness support and its limits

Both backends coordinate the whole local lifecycle. Supplied model, effort and
permission settings are passed exactly: no substitution, no fallback model, no
implicit broadening, and an outer coordinator is always a fresh session.

**Codex returns need a sandbox that permits the control connection.** Two
supplied Codex settings have completed the bridge return:

- `danger-full-access` with approval `never`;
- `workspace-write` with approval `never` and `network_access: true`. The
  coordinator only connects to the runner-bound socket, so read-only Git metadata
  does not matter.

Plain `workspace-write` refuses that AF_UNIX connect with `EPERM` (executed
probe). The Codex adapter refuses an explicit `network_access: false` in
preflight, before anything is reserved. An omitted key is accepted because
ambient Codex configuration may enable network access; without it, the
coordinator's bridge `preflight` exits 2, an unsupported configuration, never a
lost supervisor or a checkpoint problem, and no result reaches the runner. That
classification is covered by a bridge test, not by a runner trial under plain
`workspace-write`. The caller supplies any different setting.

**Reported-model verification differs by backend.** Claude's stream-JSON `init`
event exposes the session model, so a mismatch between the served and the
requested model stops continuation for caller resolution. `codex exec` exposes no
model anywhere in its event stream, so that guard is inoperative for Codex: a
Codex run cannot detect that the harness served a different model than requested.
No substitute signal exists — do not infer one from tool output or prose. Record
the requested Codex model as supplied but unverified, and keep that an explicit
unavailable observation in the checkpoint's execution observations.

**Ambient harness configuration is a supplied execution setting, not a default.**
A probed Claude session still loaded ambient MCP servers and ran ambient hooks
even though the supplied tool settings were narrow: `--tools` restricts built-in
tools only. Narrowing that surface is possible — `restricted`, `strict_mcp_config`
and `setting_sources` are explicit permission settings a request can carry — but
the method never adds one on the caller's behalf, because that would silently
change a supplied configuration, and never removes one, because that would
broaden access. Therefore:

- A request that needs a bounded tool surface states those settings explicitly
  and carries the consequence of each.
- A request that does not narrow them runs with the harness's ambient
  configuration. Ambient hooks and MCP servers can then act during the advance
  outside the recorded assignment, so the advance's effects are **not** bounded
  by the supplied permissions alone. Record that as an explicit uncertainty in
  the checkpoint's execution observations rather than assuming it away.

A permission denial, an authentication or model failure, or an incompatible CLI
capability is a visible failure to report exactly. Never resolve one by expanding
access or substituting a backend.

## What this protocol does not give you

Enforcement covers participating executions of one body in one checkout; it is
not a claim of global control. Processes that leave their recorded group and
external writers that never registered are outside it. There is no kill-proof
watchdog: after the supervisor is killed, a released coordinator runs until it
exits or its deadline passes. Only Linux with a readable `/proc` and a local
filesystem is supported; elsewhere preflight fails without launching and the
explicit sequential path stays available. There is no token or cost budget.
