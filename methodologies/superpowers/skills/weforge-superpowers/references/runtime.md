# Runtime coordination

WeForge Run coordinates a named unit in the invoking session. The runner executes
one caller-selected concrete stage per `start` or `resume` call in a fresh agent
process. It owns identities, supervision, ownership, receipts and logs; the
invoking coordinator chooses practices and interprets results. There is no
internal continuation or recovery loop and no work budget. The accepted
WM-11 amendment supersedes the version-1 repeated-entry and allowance model;
historical qualification does not qualify version 2.

The [advance state contract](advance-state.md) owns the work record, checkpoints
and return meaning. Its Markdown block is not a wire schema. Managed stages adopt
runner identities and use `runtime_bridge.py` beside this file to submit a
read-back checkpoint. Prepared invocations use `protocol_version: 2` and results
use `schema_version: 2`; the socket control envelope still uses version 1.
New dispatch result envelopes use their separately versioned schema 2, while
answer envelopes retain schema 1. Do not change those numbers merely because the
run protocol is version 2.

## Discover runtime participation

Read project instructions and the owning record, then discover by that record:

```sh
weforge-run discover --workspace "$workspace" --record "$record" --json
```

Discovery and `inspect` read committed operational files without taking ownership,
creating registration or probing live processes. Operational records live under
this checkout's Git directory; do not remember a temporary path or invent a body
identifier. First use returns null body/run and `stage_basis` with the record's
SHA-256 and null `run_id`, `receipt`, `checkpoint`. A registered run returns its
contract, latest receipt/checkpoint and current basis. Use
`weforge-run inspect --workspace PATH --body BODY --run RUN --json` to inspect an
explicitly selected historical run. Missing record or ambiguous selection requires correction, not substitution.

Installing the executable alone does not start a Run loop for ordinary direct
practices. They retain their scope and sequential path. Existing live or
unresolved runtime ownership cannot be bypassed by direct writes; resolve it or
compose under the active invocation. Read-only progress takes no ownership.
Delegated workers operate under their caller, without runtime control or bridge
returns of their own.

## Entry

| Situation | Entry |
|---|---|
| Discover by record, take no ownership | `weforge-run discover --workspace PATH --record RECORD --json` |
| Establish a unit contract and execute its first stage | `weforge-run start --request RUN.json` |
| Execute a newly selected stage in that contract | `weforge-run resume --workspace PATH --body BODY --run RUN --stage STAGE.json` |
| Supply saved answers with that stage | `weforge-run resume … --stage STAGE.json --answers ANSWERS.json` |
| Report a specific run | `weforge-run inspect … --json` |
| Stop explicitly | `weforge-run stop --workspace PATH --body BODY --run RUN` |

The [Run skill](../../weforge-run/SKILL.md) owns the named-unit coordination loop.
A new named-unit request defaults to verified shipping unless explicitly narrower;
continuing an unfinished run preserves its endpoint. Completed historical planning
does not narrow a new run. Bare invocation discovers and reports. A stopped run
requires explicit resume; a normal named invocation must not silently clear it.
One `resume` runs one newly supplied stage, never a conversation resume or replay
of the original assignment. Unit and authority are immutable within the run.

### Request patterns

The strict start object has exactly `schema_version`, `workspace`, `record`,
`unit`, `authority` and `stage`. The caller obtains `stage.basis` from discovery
and `stage.route.config_sha256` from `menu --json`. The following illustrates a
planning stage within a shipping run; replace fixture paths and digests
with observed values before use:

```json
{
  "schema_version": 2,
  "workspace": "/srv/checkouts/tally",
  "record": "docs/roadmap.md",
  "unit": "TALLY-1",
  "authority": {
    "request": "weforge-run TALLY-1",
    "endpoint": "TALLY-1 shipped and verified at the established project target",
    "constraints": []
  },
  "stage": {
    "practice": "plan-work",
    "entry": {
      "text": "Load weforge-superpowers and invoke plan-work TALLY-1 directly. Settle the accepted unit plan and return through the runtime bridge.",
      "files": ["/opt/weforge/skills/weforge-superpowers/SKILL.md",
                "/opt/weforge/skills/plan-work/SKILL.md"]
    },
    "assignment": {
      "unit": "TALLY-1",
      "work": "Prepare the actionable implementation plan for accepted TALLY-1.",
      "return_condition": "The plan and evidence are checkpointed, or a decision or blocker prevents completion.",
      "exclusions": ["Implementation during this stage"]
    },
    "context": {"spec": "docs/spec.md"},
    "route": {
      "schema_version": 4,
      "tier": "advanced",
      "effort": "high",
      "reason": "Planning chooses sequence, dependencies and verification, so it requires advanced judgment despite an accepted objective.",
      "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    },
    "basis": {
      "record_sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
      "run_id": null,
      "receipt": null,
      "checkpoint": null
    }
  }
}
```

`stage` requires `practice`, `entry`, `assignment`, `context`, `route`, `basis`; optional
`restrictions` is keyed by backend. `assignment` requires `work` and
`return_condition`, with optional `unit` (must match the run) and `exclusions`.
`entry` requires `text` and optionally `files`. `context` allows `spec`,
`references` and `text`; file references must resolve to readable files.
`authority` requires `request` and `endpoint`, with optional `constraints`,
`decisions` and `references`. Carry accepted decisions and supplied restrictions.

Every fresh stage requires schema-5 configuration and route schema 4. Only
`practice: orchestrate` and `practice: converge` select the configured
`long_running_coordinator` assignment and its fixed effort. Their route contains
exactly `schema_version: 4`, `reason` and `config_sha256`; it must omit tier,
effort and assignment overrides. For example, an implementation stage uses:

```json
{
  "practice": "orchestrate",
  "route": {
    "schema_version": 4,
    "reason": "Coordinate the accepted implementation unit through its assigned boundary.",
    "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  }
}
```

This is the selector portion, not a complete stage; supply entry, assignment,
context and basis as above, with a matching `orchestrate UNIT` invocation.
`converge` uses the same route shape and its own direct entry.

Any other lowercase practice token requires `tier` and `effort` in addition to
those route fields. Runtime uses explicit practice only, never matching words
in text or file paths. Ordinary stages and every delegated worker retain the
[routing interface](routing.md)'s judgment/effort choices and review ceiling.
Worker requests stay schema 3, use config 4/5 and never inherit the coordinator
assignment. Each supplied restriction key/value must equal its profile entry;
missing cross-harness representation fails without translation or relaxation.
Historical stage routes remain readable under their original snapshot semantics
but cannot be freshly launched. No execution override, allowance, deadline,
work-limit or recovery-counter field belongs in this request.

`basis` has exactly `record_sha256`, `run_id`, `receipt`, `checkpoint`. Copy the
complete current `stage_basis`, including nulls; `receipt` is a journal sequence
number, not a path. For resume it names the same run. First start atomically
creates or reuses body registration. Basis validation under ownership, before
process-gate release, rejects stale selections. Rediscover and reassess instead
of replaying stale JSON. A later new run after fulfillment uses the discovered
historical basis, not fabricated first-use nulls.

On resume, `STAGE.json` contains just the stage object. Select scope, planning,
implementation, converge, ship or recovery from reconciled evidence and invoke
that practice directly; implementation may use `orchestrate UNIT`. Do not use
generic `orchestrate --once` to select the workflow again inside the stage.

A stage that completes planning within a shipping run returns `continue`, when
useful authorized work remains. `fulfilled` verifies `authority.endpoint`, not
merely `assignment.return_condition`. A genuinely planning-only run fulfills at
its narrower endpoint. `blocked` and `await-decision` preserve the prerequisite
or saved question. Every disposition returns to the invoking coordinator; none
causes the runner to launch another stage.

### Direct practices and the sequential path

A managed stage verifies its live invocation over the control socket and composes
practices under that ownership. Composed practices never spawn another Run loop.
An ordinary direct practice does not auto-start a run merely because the runtime
is installed. Without active runtime ownership, explicit `orchestrate --once`
remains one manual invocation with method-generated IDs and a prose return.
Honor the shared conflict observations before writing; unresolved runtime owners
remain barriers. The presence of historical operational records alone is not a
requirement to start a new Run for every direct practice.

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
and invocation identities, the selected stage, route evidence, assignment, context, authority,
the owning record, the absolute result path, the control socket and
any pending answers. Read it before acting.

The stage uses the bridge to make managed checkpoints: `prepared` before
assignment effects, `in-progress` at consequential progress, then `returned`.
It supplies the current record digest, semantic single-line notes, and phase;
the bridge preserves the last complete block under history, atomically replaces
the current block, and reads it back. It detects cooperating-writer stale edits,
but does not claim to intercept arbitrary shell writes. `submit` remains read-only.

The prepared stage instruction requires this sequence; it is not optional prose
for the coordinator to infer. Set `INVOCATION_JSON` to the absolute prepared path
named in that instruction, calculate the digest from the current owning record,
and use the bridge for each phase. Resolve `BRIDGE` from the installed
`weforge-superpowers` skill directory named by the stage entry: its real path is
`.../weforge-superpowers/references/runtime_bridge.py`, not a sibling
`.../runtime_bridge.py`. Read `python3 "$BRIDGE" checkpoint --help` before the
first call; it prints the exact phases and strict inline `--notes` schema. For
example, before any assignment effect:

```sh
BRIDGE=/absolute/installed/weforge-superpowers/references/runtime_bridge.py
python3 "$BRIDGE" checkpoint \
  --invocation "$INVOCATION_JSON" --phase prepared \
  --expected-sha256 "$RECORD_SHA256" \
  --notes '{"observation":["record reconciled"],"execution":[],"decisions":[],"evidence":[],"continuation":[]}'
```

Repeat with `--phase in-progress` when progress becomes consequential and with
`--phase returned` before returning. `--notes` is one strict object with exactly
those five keys; every value is an array of semantic, single-line strings.
Read each generated checkpoint back and refresh the expected digest between
calls. The runner does not generate these method-owned checkpoint contents for
the stage.

After the returned checkpoint is written **and read back**, its owning-record
change is stage-owned work. Make and verify the necessary scoped commits with
`git status` before submitting, even when code was committed earlier. This is an
agent responsibility, not an automatic Git commit or a new cleanliness guard.
Then submit the result:

```sh
python3 "$BRIDGE" submit \
  --invocation "$INVOCATION_JSON" \
  --disposition continue|await-decision|blocked|fulfilled \
  --reason "…" --next-action "…" \
  [--checkpoint CHECKPOINT-ID] [--evidence PATH]… [--questions QUESTIONS.json]
```

The bridge verifies the invocation is still the live one, reads the record back,
validates the block and hashes the exact record bytes. It submits a result whose
version matches the prepared invocation (version 2 for new runs), inside a
version-1 control envelope. The supervisor stores the result atomically; the
stage agent needs no write access to Git metadata.

- `verify` confirms this invocation is live without returning anything.
- `preflight` probes that the configured harness permissions actually read the
  entry and context files, read the owning record and reach the control socket.
  An unreadable input or a permission-refused socket connect exits 2 as an
  explicit unsupported configuration to report — never a reason to broaden
  permissions.

### Saved questions

For `resume … --stage STAGE.json --answers ANSWERS.json`, the answer file has
exactly `schema_version: 1` and an `answers` nonempty array. Each answer requires
`id`, `answer`, `source`, with optional `rationale`; all are nonempty strings.
IDs must be unique and match saved questions. Partial answers are allowed;
unanswered dependent work stays pending. The same prepared stage carries pending
answers until a valid checkpoint acknowledges them as described below.

`--questions QUESTIONS.json` carries the questions an `await-decision` return
saves. The file holds a list of question objects, or an object with a
`questions` list. The question schema accepts exactly these fields, and the
bridge refuses any other locally — naming the offending field — before `submit` verifies the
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

`submit` never writes the owning record. A refused return leaves the last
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

The run's immutable objective is its unit plus `authority.request`, endpoint,
constraints and carried decisions. Stage assignments and return conditions change
within that contract. The runner preserves these authority bytes and unit identity;
it does not semantically judge whether free-text stage work is authorized. That
judgment belongs to the invoking coordinator and the selected practice. Put durable
scope exclusions in authority constraints; stage exclusions apply to that practice.
Supplied initial execution restrictions remain binding across stages even when a
later stage omits them, and managed workers inherit their stage's restrictions.
A route to a different backend needs an explicit representation of those restrictions;
there is no guessed cross-backend translation.

## Caller-selected recovery

A failed stage or missing/malformed result returns evidence to the invoking
coordinator. No internal recovery agent starts. Inspect the prior invocation,
logs, checkpoint, target receipts and process barriers, then select a concrete
recovery assignment with its own return condition. Inspect uncertain publication
targets before repetition. Repeated attempts without a useful changed action or
new evidence become a blocker, without a numerical retry policy.

Coordinator disappearance leaves its active stage supervised. A fresh named
invocation discovers that stage's receipt and continues; no replacement
coordinator starts automatically. After supervisor loss, live or uncertain
processes remain barriers until observed settled or explicitly stopped. Cold
recovery may record observed settlement; it never selects or executes recovery
work. Elapsed time alone permits neither termination nor another writer.

Live or unresolved workers block handoff. A registered native handle outside the
recorded process group needs handle-specific terminal evidence. Parent exit,
clean Git or a bare "done" never settles it. Retain pending questions and answers
across failure until a valid associated checkpoint acknowledges the answers.

Inspect and explicitly stop version-1 runs, but refuse version-1 execution with
migration guidance. Preserve old records and installed revisions. Reconcile
previous ownership and uncertain effects before version-2 continuation; a
migration refusal must be resolved without rewriting historical evidence.

Historical protocol-2 category and old-tier runs remain discoverable,
inspectable, stoppable and eligible for cold recovery when their version-matched
routing snapshots and evidence still validate. A category record retains its
own category snapshot; config-3 old-tier evidence retains route schema 2;
config-4 stage evidence retains route schema 3; config-5 stage evidence uses
route schema 4 with explicit practice. Worker route 3 accepts config 4/5, but
a stored route-3/config-5 stage is invalid. Resume an old run only with a newly
selected practice, schema-4 nested route and current schema-5 menu digest. Preserve
original bytes and meanings; never map an old category or tier retroactively to
a current tier. The routing reference's compatibility table distinguishes config,
dispatch-request and run representations and the operator action for each.

For a new v2 start over an unfinished v1 run, add optional top-level `migration`:
`{"run_id": "OLD-RUN-UUID", "summary": "Observed reconciliation of prior effects", "evidence": ["docs/reconciliation.md"]}`.
The old current run must be explicitly stopped and its ownership settled.
Evidence files must be readable; the immutable new request retains their paths and
SHA-256 digests. The coordinator judges what the evidence establishes; the runner
does not infer external success from a summary or digest. Pending supplied answers
are carried into the new run until its returned checkpoint acknowledges them.
Historical request and receipt bytes are preserved. A fulfilled v1 run still needs
explicit stop, but a new objective needs no migration attestation.


## Harness support and its limits

Both adapters execute selected stages across the local lifecycle. Configured
model, requested effort and harness permission profiles are passed exactly: no substitution, no fallback model, no
implicit broadening, and each stage agent is a fresh session.

**Historical harness observations, 2026-09-16 through 2026-09-17 (not current
model suitability qualification).**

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
`workspace-write`. Any different setting requires an operator profile within supplied authority.

**Served-setting verification follows exposed telemetry.** Both adapters retain
model and effort when their event streams expose them. Any exposed mismatch with
the requested model or effort makes the execution fail after retaining its
observation. Missing telemetry is unknown, not confirmation, and does not itself
fail execution. In the 2026-09-16 Codex 0.154.0 probe, `codex exec` exposed no
served model; preserve that as a dated observation rather than a permanent
backend guarantee. Claude's retained probe exposed its session model. Do not
infer either setting from tool output or prose when the harness event omits it.

**Ambient harness configuration is a supplied execution setting, not a default.**
A probed Claude session still loaded ambient MCP servers and ran ambient hooks
even though the supplied tool settings were narrow: `--tools` restricts built-in
tools only. Narrowing that surface is possible — `restricted`, `strict_mcp_config`
and `setting_sources` are explicit permission settings an operator harness profile can carry — but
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
watchdog: after the supervisor is killed, a released stage can remain live until it exits or is explicitly stopped.
Its unresolved ownership blocks another writer. Only Linux with a readable `/proc` and a local
filesystem is supported; elsewhere preflight fails without launching and the
explicit sequential path stays available subject to unresolved ownership. There
are no execution deadlines, total-duration limits, invocation quotas,
terminating output quotas or retry-count limits. Bounded lock acquisition and
termination cleanup remain technical controls. Logs stream to files and event
observations are parsed incrementally; capture failures must be reported rather
than silently losing evidence. There is no token or cost budget.
