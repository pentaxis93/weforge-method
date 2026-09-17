# Configured stage and worker routing

`weforge-run` exposes one method-independent routing boundary for concrete
stages and delegated workers. The caller reads an operator-owned menu, classifies
the prepared mission by its remaining decision latitude, chooses reasoning effort
separately, records the rationale and dispatches the selection with the brief and
execution constraints. Shared resolution supplies the configured harness/model
assignment and its operator-owned permission profile. Skills do not embed model
assignments, and dispatch grants no authority or separate route override.

## The two selection axes

Tier describes **remaining decision latitude in this mission**, not its role,
file type, importance or assessor status:

| Tier | Remaining latitude |
|---|---|
| `specified` | The material approach and outcome are supplied; only execution choices that do not alter that approach remain. |
| `established` | Choose and adapt known approaches to a concrete problem. |
| `open` | Resolve competing approaches or incomplete framing for this mission's bounded outcome. |
| `foundational` | Establish a reusable framing, abstraction or principle that governs choices in multiple later missions. |

Use `foundational` only when the requested deliverable is itself a reusable
decision framework for distinct later missions. Merely expecting later work to
use a framing decision is not enough: a mission that must work out one bounded
future capability is `open`, even though its answer will guide implementation.
It is `foundational` when it must instead establish the rule or abstraction by
which separately scoped future capabilities will be decided.

Open-ended quality latitude in wording, structure or explanation is an execution
choice, not decision latitude, when every stated rule and outcome remains fixed:
a supplied factual correction with that editorial instruction is therefore
`specified`. It becomes tier latitude only when a choice may set or alter a
rule, approach or required outcome.

[Preparation](preparation.md) can change the tier without changing the underlying
work. For example, an implementation mission may be `open` while its approach is unsettled,
then `specified` after an accepted plan identifies the exact functions and
failure behavior. Classify the actual brief and supplied context at dispatch
time. For a composite brief, split it into assignments when components have
separable outcomes and acceptance and can usefully complete independently;
classify each assignment. If the components must remain one mission, select the
tier of the required component with the most remaining latitude—the component
that must be resolved before the whole brief can meet its acceptance. Do not
average tiers or decide by text volume; record that completion-gating boundary
in `reason`. At an ambiguous boundary, choose the closest tier and record what
remains open in `reason`; do not manufacture confidence or treat the label as a
fact about the worker.

Effort is chosen independently for reasoning depth within the mission's supplied
scope and is exactly `low`, `medium`, `high` or `xhigh`:

| Effort | Needed reasoning depth |
|---|---|
| `low` | Follow one direct line of reasoning with few interactions or comparisons. |
| `medium` | Integrate several ordinary dependencies or make a bounded comparison, then form one coherent synthesis. |
| `high` | Reconcile multiple interacting constraints or explanations that need cross-checking beyond one bounded synthesis. |
| `xhigh` | Repeatedly synthesize a large or tightly coupled uncertainty set after tracing consequences across its parts; use when that depth is necessary and the mission cannot usefully be split. |

Translate the brief's external facts into that shape by identifying its distinct
conclusions or constraints, then asking whether an answer can change another;
do not use counts of files, occurrences or named questions. Repeating one
settled line of reasoning does not create an interaction; count only an
exception or collision that needs its own reconciliation. A bounded synthesis
has a fixed, explicitly enumerated set of one-way or independent dependencies
that one comparison and consistency pass can
settle without reopening an earlier conclusion. A second question is a
dependency when its answer only feeds the first; when either answer can revise
the other, they are interacting constraints. Thus 34 mechanical renames plus
three mutually constrained collisions is `high` because of the collisions, not
the repetition; a rule that must resolve two mutually revisable questions is
also `high`.

Move up only when the required result cannot be reached with the reasoning shape
of the preceding level. The brief, not effort, defines what must be examined or
verified. A supplied approach can therefore be `specified` + `xhigh` when many
stated constraints must be reconciled, while a narrow reusable principle can be
`foundational` + `low`; these combinations do not change either axis.

[Assessment](assessment.md) missions use the same tests. Assessing a source is
not a route: classify the decisions the mission must make. Review has no
privileged tier, and neither tier nor effort claims that one configured model is
a better reviewer.

## Configuration

The dispatcher reads exactly one JSON file. A nonempty
`WEFORGE_ROUTING_CONFIG` selects that file and must be an absolute path.
Otherwise the path is `${XDG_CONFIG_HOME}/weforge/routing.json` when
`XDG_CONFIG_HOME` is a nonempty absolute path, or
`${HOME}/.config/weforge/routing.json` when `HOME` is absolute. There is no
workspace lookup, project override or merge. The command never creates a
configuration. Operators should replace the file atomically so a reader sees
either the old complete bytes or the new complete bytes, limit parent-directory
access appropriately, and run `weforge-run menu --json` before constructing a
request.

Fresh launches require this exact schema-3 top-level shape:

```json
{
  "schema_version": 3,
  "models": {
    "specified": {"harness": "codex", "model": "operator-selected-model"},
    "established": {"harness": "codex", "model": "operator-selected-model"},
    "open": {"harness": "codex", "model": "operator-selected-model"},
    "foundational": {"harness": "codex", "model": "operator-selected-model"}
  },
  "harness_permissions": {
    "codex": {"sandbox": "workspace-write", "approval": "never", "network_access": true}
  }
}
```

This is a shape illustration with one deliberately repeated, non-executable model
placeholder, not a default or recommended assignment. Operators choose every
model and harness mapping. `models` contains
exactly the four tier keys; each assignment contains exactly nonempty `harness`
and `model` strings, and `harness` is exactly `codex` or `claude`. Config contains
no effort assignment. Unknown fields and duplicate JSON keys are invalid.

`harness_permissions` must be a nonempty object keyed only by supported harness.
Every profile must itself be a nonempty object, and every assigned harness must
have a profile. An empty profile is invalid; it does not opt into ambient
settings. The selected profile is passed unchanged to the corresponding adapter.
Unsupported values fail before launch, and no migration or dispatch path relaxes
them. Keep installed operator configuration outside routine method work unless
the supplied authority explicitly includes changing it.

For Codex, `{"sandbox": "workspace-write", "network_access": false}` is valid
for an ordinary or managed worker but invalid for a supplied stage. Worker
launches do not use the coordinator bridge; a stage must return through that
bridge, and executed qualification found that this sandbox setting refuses its
control-socket connection, so no stage result can return. Supply
`network_access: true` with `workspace-write`, or a `danger-full-access` profile
without `network_access`, for a Codex stage.

The adapters validate the exact selected model/effort pair before executable
lookup or process launch. An unknown or unqualified pair fails preflight; there
is no fallback, downgrade, approximation or effort spelling translation. The
four effort values are passed literally. An adapter-local capability table is
launch evidence, not a claim that a model suits the mission or remains available
from its provider.

## Read and classify from the menu

```sh
weforge-run menu --json
```

For schema 3 the command exits 0 and emits exactly these top-level fields:

```json
{
  "schema_version": 3,
  "command": "menu",
  "source": "/absolute/config/root/weforge/routing.json",
  "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "models": {
    "specified": {"harness": "codex", "model": "operator-selected-model"},
    "established": {"harness": "codex", "model": "operator-selected-model"},
    "open": {"harness": "codex", "model": "operator-selected-model"},
    "foundational": {"harness": "codex", "model": "operator-selected-model"}
  },
  "harness_permissions": {
    "codex": {"sandbox": "workspace-write", "approval": "never"}
  }
}
```

`config_sha256` is the lowercase SHA-256 digest of the exact bytes read. The
illustrative `a...a` stands for the real returned digest. Classify the mission
from the tier definitions above, not from the configured model strings. Record
why the selected tier matches the remaining latitude and why the independently
selected effort matches the needed depth. If the configuration changes, reread
the complete menu and classify again.

## Worker dispatch request

Create a strict JSON request and invoke:

```sh
weforge-run dispatch --request /absolute/path/request.json
```

This complete example has the exact schema-2 field set. The paths, digest and
model-independent task are illustrative:

```json
{
  "schema_version": 2,
  "tier": "specified",
  "effort": "high",
  "reason": "The defect and repair locations are supplied; high depth is needed to preserve identical failure semantics across two paths.",
  "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "brief": "Repair the identified paths, preserve the supplied failure contract, run the focused checks, and report the result without expanding authority.",
  "workspace": "/absolute/path/to/workspace",
  "output_dir": "/absolute/path/to/new-dispatch-artifacts",
  "context_files": [
    "/absolute/path/to/workspace/docs/accepted-plan.md"
  ],
  "required_skills": [
    "/absolute/path/to/installed/skill/SKILL.md"
  ],
  "restrictions": {
    "codex": {
      "sandbox": "workspace-write",
      "approval": "never"
    }
  }
}
```

Required fields are exactly `schema_version`, `tier`, `effort`, `reason`,
`config_sha256`, `brief`, `workspace` and `output_dir`. `schema_version` is the
integer `2`; `context_files` and `required_skills` are optional and default to
empty arrays; `restrictions` is optional. Unknown fields are rejected, including
`category`, `model`, `harness`, `backend`, `permissions`, raw arguments,
`seconds` and `limits`.

`workspace` must be an existing absolute directory. Each context or skill entry
must be an existing readable absolute regular-file path. Required skills name
their `SKILL.md` files; the worker is explicitly told to read each fully. For an
installed Codex plugin skill, the `codex-worker` compatibility resolver can turn
a `(plugin-id, skill)` pair into that absolute path before writing the request.
The brief remains unchanged and should state the task, return condition and
supplied authority without assigning a route by role.

`restrictions` remains keyed by the internal backend names `codex` and `claude`.
For every supplied backend, every key must exist in its configured harness
profile and its value must compare equal exactly. Unknown keys, different values,
missing profiles and restrictions with no representation for the selected
backend fail. This validates supplied restrictions; it does not override,
translate or order permissions. Omitted keys leave all configured profile values
in force. Prose constraints remain binding and never widen permissions.
`output_dir` must be an absolute path that does not exist, so retained evidence
is not overwritten.

Dispatch runs in the foreground until the worker settles. Use a caller that can
yield and observe the process without imposing a work deadline. There is no
`seconds` field, execution deadline, terminating output quota or automatic retry.
If the caller is lost, inspect retained artifacts and ownership before another
attempt; do not infer that the worker produced no effects.

## Supplied stage route

The containing run request and invocation protocol remain version 2. A fresh
stage's nested `route` has exactly this separately versioned shape:

```json
{
  "schema_version": 2,
  "tier": "established",
  "effort": "high",
  "reason": "The accepted plan settles the approach; capability evidence and exact preflight failures still require substantial depth.",
  "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
}
```

Stages and workers use the same schema-3 menu, digest check, tier assignments,
profiles and fresh resolver. Optional stage `restrictions` are backend-keyed and
use the exact matching rule above. Initial run restrictions carry forward even
when a later stage omits them, and managed workers inherit the owning stage's
restrictions. Changing tier or harness never translates those restrictions.

An unversioned `{category, reason, config_sha256}` stage route is accepted only
when validating retained legacy evidence. Supplying it for a new start or resume
cannot resolve a fresh launch.

## Retained route evidence and result

A new resolved route retains exactly these fields:

| Field | Content |
|---|---|
| `schema_version` | Integer `2` |
| `tier` | Requested tier |
| `classification_reason` | Request or stage `reason` |
| `harness` | Harness selected by the tier assignment |
| `model` | Model selected by the tier assignment |
| `effort` | Independently requested effort |
| `permissions` | Selected profile, unchanged |
| `permissions_evidence` | Resolver statement that the configured profile was supplied unchanged |
| `restrictions` | Exact validated backend-keyed restrictions |
| `tier_assignment` | Selected `{harness, model}` object |
| `harness_permissions` | Snapshot of every configured profile |
| `config_path` | Selected absolute configuration path |
| `config_sha256` | Digest of the exact snapshot bytes |
| `config_schema_version` | Integer `3` |

The internal execution object deliberately remains `{backend, model, effort,
permissions}`; the resolver maps `harness` to `backend` at that single internal
boundary. Retained configuration bytes, request, resolved route, launch,
stdout/stderr, observation and result artifacts preserve the selection and its
effects without consulting mutable current configuration.

New dispatch result envelopes use `schema_version: 2` and contain `status`,
`reason`, `next_action`, `response`, `route`, `execution` and `artifacts`.
`completed` and exit 0 mean the worker process settled and returned a response;
they do not accept its substance. Execution evidence records requested route
data and any harness-exposed `reported_model` and `reported_effort`. Missing
telemetry is unknown. An exposed model or effort mismatch is an execution
failure with logs, observation and result retained; absent telemetry is not
treated as confirmation.

Exit meanings are: 0 completed execution; 2 invalid input or preflight; 3 a
managed launch/ownership refusal; 4 stop or interruption during execution; and
5 execution failure or unresolved state.

## Compatibility and migration

Migration prepares operator configuration and future placement; this reference
does not authorize changing installed configuration. Preserve every historical
artifact byte. Never retroactively translate an old category into a tier.

| Existing representation | Still readable | Fresh launch behavior | Operator/caller action |
|---|---|---|---|
| Config schema 1 | `menu --json` exposes its original `categories`; it has no permission profiles and therefore cannot reconstruct retained route evidence | Refused because fresh resolution requires schema 3 | Create a separate schema-3 config by explicitly assigning all four tiers and nonempty profiles; do not infer assignments from categories |
| Config schema 2 | `menu --json` exposes original `categories` and `backend_permissions`; its exact snapshot can validate matching legacy category evidence | Refused because fresh resolution requires schema 3 | Explicitly assign each tier. Copy intended profile keys and values exactly into `harness_permissions`; do not relax a value or map a category automatically |
| Dispatch request schema 1 | Existing artifact bytes remain inspectable in their retained directory | Refused with the selected config path and schema-3/fresh-classification diagnostic | Read the current schema-3 menu, classify the actual mission afresh and write a new schema-2 request with a new output directory |
| Historical protocol-2 run/invocation with an unversioned category route and schema-2 snapshot | Original snapshot, route, execution and restrictions are validated together; discover, inspect, explicit stop and cold recovery remain available | The old selection cannot launch; a resume resolves only a newly supplied schema-2 nested tier/effort route | Keep run ID, endpoint, restrictions and old records; settle live ownership, then supply a fresh stage classification and current menu digest |
| Historical protocol-1 run | Existing inspection and explicit stop remain available; request and receipt bytes stay unchanged | Version-1 execution is refused | Explicitly stop and reconcile ownership/effects; when continuing unfinished work, start a version-2 request with the documented migration evidence |
| New schema-2 selection/evidence | Snapshot digest, selection, resolved route and execution are validated together without current config | Mixed legacy/new shapes, unknown versions and any disagreement are rejected | Correct the fresh request or preserve failed evidence; never rewrite history to make it validate |

For schema-2 profile migration, “copy” means preserve the JSON values exactly;
it does not mean that documentation or placement may edit a live profile. The
operator separately chooses which harnesses and models each tier uses. A live
old supervisor must settle or undergo explicit stop/recovery before an upgrade;
a fresh selection does not bypass ownership barriers. Managed workers preserve
their invocation restrictions even when the owning invocation is historical.

Historical schema-1 dispatch result envelopes remain historical data. Historical
schema-2 category route evidence retains its original `category`,
`category_assignment`, `backend_permissions` and related fields; validation
reconstructs that meaning from the retained snapshot and never reinterprets it
through current tiers or capability tables.

## Standalone, managed and recovery

Standalone dispatch needs no outer objective run. Omit `--invocation`; the
dispatcher supervises one local worker and settles its process group. SIGKILL or
power loss cannot run in-process cleanup, so inspect the artifact directory and
local process state after abrupt loss.

Inside an active `weforge-run` invocation, pass its prepared invocation:

```sh
weforge-run dispatch --request /absolute/path/request.json \
  --invocation /absolute/path/to/invocation.json
```

Managed dispatch uses that runner's ownership, stop handling, logs and process
group observation. An invalid, stale, stopped or unreachable invocation never
falls back to standalone and is not retried automatically.

- If config or request validation fails, correct the named fields, reread the
  current menu and use a fresh request/output directory. Do not add overrides.
- If tier classification is ambiguous, retain the chosen boundary rationale;
  do not change labels merely to reach a particular configured model.
- If a model/effort pair is unqualified or unavailable, report the exact pair and
  capability prerequisite. Never substitute another pair.
- If restrictions do not match, preserve every supplied value and report the
  missing profile/key representation. Never weaken or translate permissions.
- If ownership, process state or a result is uncertain, inspect the named run,
  invocation, barriers and artifacts before retrying. Never fall back to a new
  standalone worker.
- If logs, capture or served-setting observations report failure, retain them and
  correct only settings or authority the caller is allowed to change. A partial
  response is not substantive completion.
