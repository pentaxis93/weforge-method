# Configured stage and worker routing

`weforge-run` exposes one method-independent routing boundary for concrete
stages and delegated workers:
callers read an operator-owned menu, select one entry by the task's principal
purpose and dispatch that label with a brief and execution constraints. Shared
resolution supplies the backend, model and effort from the category
and permissions from its operator-owned backend profile. Skills do not embed those
assignments, and dispatch does not grant authority or accept a separate route
override.

## Configuration

The dispatcher reads exactly one JSON file. A nonempty
`WEFORGE_ROUTING_CONFIG` selects that file and must be an absolute path.
Otherwise the path is
`${XDG_CONFIG_HOME}/weforge/routing.json` when `XDG_CONFIG_HOME` is a nonempty
absolute path, or `${HOME}/.config/weforge/routing.json` when `HOME` is absolute.
There is no workspace lookup, project override or merge. The command never
creates a configuration. Operators should replace the file atomically so a
reader sees either the old complete bytes or the new complete bytes. Create the
selected parent directory with access limited to the operator, save the JSON at
the selected path and run `weforge-run menu --json` to validate it before
building a dispatch request.

The exact configuration version 2 shape is:

```json
{
  "schema_version": 2,
  "backend_permissions": {"codex": {"sandbox": "workspace-write", "approval": "never", "network_access": true},
                          "claude": {"permission_mode": "manual"}},
  "categories": [
    {
      "label": "nonempty-operator-label",
      "guidance": "Explain when this entry is the closest match.",
      "backend": "codex",
      "model": "fixture-model-not-installed",
      "effort": "medium"
    }
  ]
}
```

`backend_permissions` is an object keyed by supported backend, with one
permission object for every backend used by categories. These profiles are
operator choices, not package defaults. The selected profile passes unchanged
to its adapter; unsupported settings fail before launch. `{}` explicitly permits
ambient harness settings and is not a restricted execution guarantee. Version-1
configuration is readable for migration but cannot resolve routes. Missing
configuration or profiles is a precise one-time operator setup prerequisite;
report its path and missing fields, without guessed settings or a per-run
questionnaire. Do not modify installed configuration as part of a routine run.

`categories` is a nonempty ordered array. Every entry has exactly the five
shown fields, each a nonempty string; `label` values are unique and `backend`
is exactly `codex` or `claude`. Unknown fields and duplicate JSON keys are
invalid. The selected adapter validates supported effort and permission values
before launch. A model string is passed through exactly, but local validation
cannot establish that the provider makes it available. Configure the exact model
string the backend reports, not a CLI alias such as `sonnet` or `haiku`: when the
harness exposes its served model and it differs, dispatch fails even though the
worker has already run and may have changed files.

The following is sample operator configuration, not a shipped default. Its model
names are deliberately nonexistent fixtures; before dispatching work, an
operator must replace them and confirm each backend and effort assignment. The
labels and guidance illustrate the accepted initial taxonomy and remain editable
operator data, never dispatcher branches or skill labels.

```json
{
  "schema_version": 2,
  "backend_permissions": {"codex": {"sandbox": "workspace-write", "approval": "never", "network_access": true},
                          "claude": {"permission_mode": "manual"}},
  "categories": [
    {
      "label": "mechanical-execution",
      "guidance": "Applying fully specified changes with little judgment.",
      "backend": "codex",
      "model": "fixture-mechanical-model-not-installed",
      "effort": "medium"
    },
    {
      "label": "implementation-and-investigation",
      "guidance": "Solving concrete problems within an established direction.",
      "backend": "codex",
      "model": "fixture-implementation-model-not-installed",
      "effort": "high"
    },
    {
      "label": "conceptual-design",
      "guidance": "Developing abstractions, resolving ambiguity or making architectural choices.",
      "backend": "claude",
      "model": "fixture-conceptual-model-not-installed",
      "effort": "high"
    },
    {
      "label": "review",
      "guidance": "Independently assessing work and identifying defects or weaknesses.",
      "backend": "claude",
      "model": "fixture-review-model-not-installed",
      "effort": "high"
    },
    {
      "label": "communication",
      "guidance": "Producing clear, natural explanations for a reader.",
      "backend": "codex",
      "model": "fixture-communication-model-not-installed",
      "effort": "medium"
    }
  ]
}
```

## Session, stage and worker selection

Two selections are separate. The caller chooses the invoking session's backend,
model and effort when launching it, using that harness's existing controls;
dispatch cannot change a running session's model. An economical coordinating
session is the intended default for routine coordination. Every stage and worker
the session commissions is then selected from this menu by principal purpose:
a Run implementation stage may coordinate workers through `orchestrate`, and both
stages and workers share the same categories and profiles, with no second routing
channel.

The [preparation](preparation.md) and [assessment](assessment.md) practices need
distinguishable guidance for:

- discovery and preparation of context and assignments;
- prepared implementation within settled decisions using ordinary judgment, which
  is not transcription of prewritten code;
- economical stage coordination; and
- strong assessment of consequential approaches and coherent results.

Operators express these by refining guidance or adding categories in their
configuration; labels are not fixed and existing routes are not silently
repurposed. When no current entry suits a required role, report that exact
configuration need before the dependent work instead of choosing the nearest
unsuitable route.

These entries describe capabilities, not a ranking or one difficulty scale.
Choose the closest entry from the task's main demand and record a short reason.
For mixed work, select the principal demand rather than splitting work solely to
change routes. File types do not determine the choice. For example, defining
agent behavior is conceptual design, wording polish against settled behavior is
communication, fixing a concrete skill defect is implementation and
investigation, assessment is review, and a fully prescribed rename is
mechanical execution.

## Read the menu

```sh
weforge-run menu --json
```

The command only reads and validates the configuration. On success it exits 0
and emits this exact document shape:

```json
{
  "schema_version": 2,
  "command": "menu",
  "backend_permissions": {"codex": {"sandbox": "workspace-write", "approval": "never", "network_access": true}},
  "source": "/absolute/config/root/weforge/routing.json",
  "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "categories": [
    {
      "label": "implementation-and-investigation",
      "guidance": "Solving concrete problems within an established direction.",
      "backend": "codex",
      "model": "fixture-implementation-model-not-installed",
      "effort": "high"
    }
  ]
}
```

`config_sha256` is the lowercase SHA-256 digest of the exact bytes read. The
illustrative `a...a` value above stands for the command's real digest; copy the
actual returned value into the request. Keep the returned backend/model/effort
as menu evidence, but select by label and guidance rather than by constructing
a vendor command.

## Dispatch request

Create a strict JSON request and invoke:

```sh
weforge-run dispatch --request /absolute/path/request.json
```

Dispatch runs in the foreground until the worker settles. Use a calling tool
that can yield and observe the ongoing process without imposing a work deadline.
There is no `seconds` field, inherited execution cap, terminating output quota
or retry-count policy. Technical lock and termination-cleanup bounds remain.
If the calling process is lost, inspect retained artifacts and ownership before
another attempt; do not infer that the worker did nothing.

This complete standalone example shows the exact version 1 fields. All shown
paths are illustrative absolute paths and must satisfy the rules below.

```json
{
  "schema_version": 1,
  "category": "implementation-and-investigation",
  "reason": "The task solves a concrete defect within an accepted design.",
  "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "brief": "Fix the selected defect, run the focused checks, and report the result without expanding authority.",
  "workspace": "/absolute/path/to/workspace",
  "restrictions": {
    "codex": {
      "sandbox": "workspace-write",
      "approval": "never"
    }
  },
  "context_files": [
    "/absolute/path/to/workspace/docs/accepted-design.md"
  ],
  "required_skills": [
    "/absolute/path/to/installed/skill/SKILL.md"
  ],
  "output_dir": "/absolute/path/to/new-dispatch-artifacts"
}
```

The required fields are `schema_version` (exactly `1`), `category`, `reason`,
`config_sha256`, `brief`, `workspace` and `output_dir`.
`context_files` and `required_skills` default to empty arrays; `restrictions` is
optional. Unknown fields are rejected, including `seconds`, `limits`, old
`permissions`, `model`, `backend`, `effort` and raw argument overrides.

`workspace` must be an existing absolute directory. Each context or skill entry
must be an existing readable absolute regular-file path. Required skills name
their `SKILL.md` files; the worker is explicitly told to read each one fully.
For an installed Codex plugin skill, the `codex-worker` compatibility resolver
can turn a `(plugin-id, skill)` pair into that absolute path before the request
is written. The brief stays unchanged and should state role, task, return
condition and supplied authority.

`restrictions` is keyed by backend. For every supplied backend, each supplied
permission key must exist in its configured profile and its value must match
exactly. Missing profiles, unknown keys and different values fail explicitly,
including restrictions for a backend other than the selected route. This is
validation, not an override, a permission ordering or a translation between
backends. Omitted keys leave configured profile values in force. Prose constraints
remain binding and never widen permissions. `output_dir` must be an absolute
path that does not exist, so retained evidence is never overwritten.

Run stages use the same resolver with `route: {category, reason, config_sha256}`
and optional backend-keyed `restrictions`. The invoking session's model remains
externally chosen; stages and ordinary workers share category assignments,
configuration digest validation and retained route/profile snapshots. A resolved
route cannot substitute backend/model/effort or broaden supplied restrictions.

## Result envelope

Dispatch emits one JSON envelope on stdout. This completed standalone example
shows the common execution and artifact fields; route evidence also retains
category assignment, all backend profiles, restrictions and config schema
version. Values and observations vary by backend and run. It is
a schema illustration using fixture values, not a claim that a live worker ran.

```json
{
  "schema_version": 1,
  "status": "completed",
  "reason": "worker execution completed and returned a response",
  "next_action": "Evaluate the worker response against the task's return condition",
  "response": "Worker response text.",
  "route": {
    "category": "implementation-and-investigation",
    "classification_reason": "The task solves a concrete defect within an accepted design.",
    "backend": "codex",
    "model": "fixture-implementation-model-not-installed",
    "effort": "high",
    "permissions": {
      "sandbox": "workspace-write",
      "approval": "never"
    },
    "permissions_evidence": "operator-configured backend permission profile supplied unchanged to the selected backend adapter",
    "restrictions": {},
    "category_assignment": {"label": "implementation-and-investigation", "guidance": "Solving concrete problems within an established direction.", "backend": "codex", "model": "fixture-implementation-model-not-installed", "effort": "high"},
    "backend_permissions": {"codex": {"sandbox": "workspace-write", "approval": "never"}},
    "config_schema_version": 2,
    "config_path": "/absolute/config/root/weforge/routing.json",
    "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  },
  "execution": {
    "mode": "standalone",
    "exit_code": 0,
    "ending": "exited",
    "group_state": "exited",
    "group_detail": "terminal process-group observation",
    "group_members": [],
    "signals": [],
    "overflow": false,
    "overflow_stream": null,
    "stdout_bytes": 123,
    "stderr_bytes": 0,
    "session_id": "fixture-session-id",
    "reported_model": null,
    "observation_limits": [
      "served model is known only when the harness exposes it",
      "SIGKILL or power loss cannot run standalone in-process cleanup"
    ],
    "harness_errors": [],
    "interrupt_signal": null,
    "run_id": null,
    "invocation_id": null,
    "worker_id": null
  },
  "artifacts": {
    "output_dir": "/absolute/path/to/new-dispatch-artifacts",
    "config": "/absolute/path/to/new-dispatch-artifacts/routing-config.json",
    "request": "/absolute/path/to/new-dispatch-artifacts/request.json",
    "route": "/absolute/path/to/new-dispatch-artifacts/route.json",
    "launch": "/absolute/path/to/new-dispatch-artifacts/launch.json",
    "stdout": "/absolute/path/to/new-dispatch-artifacts/stdout.log",
    "stderr": "/absolute/path/to/new-dispatch-artifacts/stderr.log",
    "observation": "/absolute/path/to/new-dispatch-artifacts/observation.json",
    "result": "/absolute/path/to/new-dispatch-artifacts/result.json"
  }
}
```

`status: completed` and exit 0 mean the worker process settled and returned a
response; they do not accept its substance. A failure can retain a partial
`response`. The route records the resolved assignment and exact configuration
digest. Artifacts contain the exact configuration bytes, validated request,
route, launch evidence, streamed logs, observation and atomically written final
result. Codex currently exposes no served-model value; `null` is unknown, not a
confirmation. Managed results use `mode: managed` and retain the runner's
`run_id`, `invocation_id` and `worker_id` when available.

Exit meanings are: 0 completed execution; 2 invalid input or preflight; 3
managed launch refusal by the supervisor, including ownership, an already
requested stop or a refused spawn; 4 stop or interruption during execution; 5 execution failure or unresolved
state.

## Standalone and managed use

Standalone dispatch needs no outer objective run, coordinator record or Git
checkout. After reading the menu and writing the request, omit `--invocation`:

```sh
weforge-run dispatch --request /absolute/path/request.json
```

It supervises one local worker and settles its process group. SIGKILL or power
loss cannot run its in-process cleanup, so preserve and inspect the artifact
directory and local process state after an abrupt loss.

When the caller is already inside a `weforge-run` invocation, use that prepared
invocation and do not start an independent worker:

```sh
weforge-run dispatch --request /absolute/path/request.json \
  --invocation /absolute/path/to/invocation.json
```

Managed dispatch uses the active runner's existing worker ownership, stop
handling, logs and process-group observation. Logs stream to files; observations
are parsed incrementally without terminating quotas. Capture failures are
explicit. An invalid, stale,
stopped or unreachable invocation never falls back to standalone execution and
is never retried automatically.

## Recovery

- **No usable configuration:** when `menu --json` cannot read or validate the
  file, stage/worker launch is blocked until the operator supplies it and backend profiles once. Report that
  prerequisite with the selected path and error; work directly only where the
  practice permits. Do not create a configuration or fall back to another
  launcher.
- **Configuration changed:** a digest mismatch exits 2 before launch. Reread
  `menu --json`, classify against the new guidance, copy its new digest into a
  fresh request and use a new `output_dir`. Do not retry with the stale digest.
- **Unknown label:** exit 2 means the label is absent from the validated menu.
  Reread the menu and select the closest current entry; do not add an override
  to the request.
- **Missing profiles or mismatched restrictions:** exit 2 occurs before launch.
  Report the exact profile/key prerequisite for operator configuration within
  supplied authority. Do not translate
  settings from another backend or treat `{}` as a sandbox guarantee.
- **Preflight, authentication, unavailable model or launch failure:** correct
  the reported backend/configuration problem. There is no model substitution or
  routing retry. If artifacts exist, inspect them and choose a new output
  directory for any later explicit attempt.
- **Managed ownership refusal or lost response:** inspect the named run,
  invocation, worker barriers and retained paths. Never fall back to standalone;
  a lost response leaves launch state uncertain and must be reconciled before
  another attempt.
- **Dispatcher killed before its envelope:** a missing `result.json` means the
  outcome is unknown. Inspect the artifact directory, local processes and, for
  managed dispatch, the invocation's worker barriers before any new attempt.
- **Stop, capture failure or unsettled group:** inspect retained
  logs and process evidence. Adjust only settings and authority the caller is
  allowed to change; do not infer success from a response or parent exit.


Stage execution retains the exact configuration bytes with their digest in the
prepared invocation. Initial run restrictions carry forward even if a later stage
omits them; managed workers inherit the owning stage's restrictions. When supplied
restrictions have no representation for a newly selected backend, resolution fails
explicitly instead of ignoring them or translating permissions across backends.
