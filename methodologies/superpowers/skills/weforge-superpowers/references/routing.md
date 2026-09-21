# Configured stage and worker routing

`weforge-run` exposes one method-independent boundary for concrete stages and
delegated workers. For ordinary stages and all workers, a caller reads the
operator-owned menu, chooses the judgment the prepared mission requires and
the effort it needs independently, records
both rationales, then dispatches with the brief and supplied restrictions. The
operator configuration resolves that semantic tier to a harness/model and its
permission profile. Skills do not embed model assignments, and routing neither
widens authority nor creates a route override.

Run's explicit `orchestrate` and `converge` stages use the separate
`long_running_coordinator` assignment with fixed effort. All their delegates,
including independent reviewers, select ordinary tiers and effort. The selector
is the declared practice, never words in an entry or brief. Direct practices
outside Run are unchanged.

## Current selection contract

Tier describes the judgment needed to complete the mission, not the worker's
role, the size of a diff, a detailed brief, an accepted plan, or the configured
model. Start at `general` for substantive implementation, ordinary diagnosis,
and review requiring broader understanding or reconciliation.

| Tier | Select when the mission requires |
|---|---|
| `mechanical` | An explicit transformation, direct execution, or verification with little interpretation and directly checkable results. |
| `focused` | Routine contextual execution, or localized review against a clear contract with limited interactions. |
| `general` | The substantive default: implementation, ordinary diagnosis, or review that must understand or reconcile interacting parts. |
| `advanced` | Design, most planning, deeper reasoning, or substantive prose authoring/editing, including skills and practice definitions. |

Moving below `general` requires a concrete reason why the remaining work is
mechanical, routine, or a sufficiently focused review. A precise brief, small
diff, fixed requirements, or settled plan does not by itself justify a lower
tier. If the downgrade remains unclear, keep `general` and explain the judgment
that remains. A supplied typo correction or transcription can be mechanical;
meaningful documentation, skill, or product prose revision can be advanced.

Review is a semantic boundary, not a runtime keyword. All review stays at
`general` or below, including review of design, plans, and prose authored at
`advanced`. Use `focused` only for the localized-contract case; use `general`
when interactions or coherence must be judged. Reviewing substantive skill or
practice prose against reader needs and governing policy normally needs that
`general` coherence judgment: it compares the text, its intended use, and the
policy rather than merely checking one local rule. It is `focused` only when the
reviewer can demonstrate that those interactions are confined to one explicit
contract and nearby evidence. Keep independently commissioned review separate
from authoring and repair. Where components must remain together, choose enough
capability for the substantive component; split independently useful mechanical
work only when that is useful.

Effort is independent and exactly `low`, `medium`, `high`, or `xhigh`:

| Effort | Needed depth |
|---|---|
| `low` | One direct line of reasoning with few interactions. |
| `medium` | A bounded synthesis across ordinary dependencies. |
| `high` | Reconciliation of several interacting constraints or explanations. |
| `xhigh` | Repeated synthesis across a large or tightly coupled uncertainty set that cannot usefully be split. |

Advanced prose can use low or medium effort. A demanding general review can use
high or xhigh effort. Effort never justifies lowering capability. Assessment,
implementer, reviewer, planner, coordinator, and repair roles have no default
tier; classify the actual prepared mission.

## Current configuration and menu

The dispatcher reads exactly one JSON file. A nonempty absolute
`WEFORGE_ROUTING_CONFIG` selects it; otherwise it uses an absolute
`XDG_CONFIG_HOME/weforge/routing.json` or `HOME/.config/weforge/routing.json`.
There is no workspace merge, auto-created configuration, or method default.
`menu --json` is read-only. Operators replace a file atomically and preserve
every intended permission value; method placement never edits it.

Fresh stages require this schema-5 shape. Ordinary workers accept schema 4
(the same shape without `long_running_coordinator`) or schema 5:

```json
{
  "schema_version": 5,
  "models": {
    "mechanical": {"harness": "codex", "model": "operator-selected-model"},
    "focused": {"harness": "codex", "model": "operator-selected-model"},
    "general": {"harness": "codex", "model": "operator-selected-model"},
    "advanced": {"harness": "codex", "model": "operator-selected-model"}
  },
  "long_running_coordinator": {
    "harness": "claude", "model": "claude-opus-5[1m]", "effort": "high"
  },
  "harness_permissions": {
    "codex": {"sandbox": "workspace-write", "approval": "never", "network_access": true},
    "claude": {"permission_mode": "plan"}
  }
}
```

The tier models and profiles illustrate shape, not defaults. Schema 5 freezes
exactly `claude` / `claude-opus-5[1m]` / `high` for the singleton: aliases, the
unextended model and other efforts are rejected. A different coordinator pair
needs separate qualification and a new config schema. The Claude profile is
required even when all tiers use Codex. This carries the accepted coordinator
requirement, not a comparative quality or provider-availability claim. Each tier
assignment has exactly nonempty
`harness` and `model`; harness is `codex` or `claude`. Every assigned harness
has a nonempty profile. Unknown fields, duplicate JSON keys, old/mixed/missing
tier keys, empty profiles, and unsupported harnesses fail before launch. The
selected profile reaches the adapter unchanged; no migration or dispatch path
relaxes it. Capability tables only establish supported launch pairs, not model
suitability or provider availability.

Run `weforge-run menu --json`, retain the exact `config_sha256`, and classify
from the semantic rules above rather than configured model strings. If the
configuration changes, reread the whole menu and classify again. A current menu
returns its original schema, source, digest, models, singleton when present, and
profiles; it does not translate historical bytes.

## Fresh worker and stage requests

A fresh worker dispatch request has schema 3 and the exact current tier:

```json
{
  "schema_version": 3,
  "tier": "general",
  "effort": "high",
  "reason": "Implementation from a detailed plan still requires substantive judgment across interacting runtime paths.",
  "config_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "brief": "Complete the bounded task and return with its evidence.",
  "workspace": "/absolute/workspace",
  "output_dir": "/absolute/new-dispatch-artifacts"
}
```

Required fields are exactly `schema_version`, `tier`, `effort`, `reason`,
`config_sha256`, `brief`, `workspace`, and `output_dir`. Optional
`context_files`, `required_skills`, and backend-keyed `restrictions` must use
readable absolute files and exact matching permission values. `output_dir` must
not already exist. Invoke it with:

```sh
weforge-run dispatch --request /absolute/path/request.json
```

Within an active invocation, also pass its prepared file. Managed dispatch
retains the owning runner's stop handling, logs, and process observation; it
never falls back to standalone on a stale, stopped, invalid, or unreachable
invocation.

```sh
weforge-run dispatch --request /absolute/path/request.json \
  --invocation /absolute/path/invocation.json
```

Worker requests reject `practice` and assignment selectors; their resolved route
stays schema 3 with its own tier, effort and actual config version (4 or 5).

The run protocol remains schema 2. Every fresh stage supplies top-level
`practice`, a nonempty lowercase letters/digits/hyphens token, and nested route
schema 4. The caller names a truthful practice with its matching entry; runtime
does not authenticate natural-language intent or inspect entry text/files.

| Practice | Exact `stage.route` fields |
|---|---|
| `orchestrate` or `converge` | `schema_version: 4`, `reason`, `config_sha256` |
| Any other token, such as `plan-work` or `ship` | The same fields plus `tier` and `effort` |

Both alternatives require config 5. Coordinator tier/effort overrides and any
caller-supplied assignment selector fail. The resolved coordinator evidence names
`assignment: long_running_coordinator` and retains `coordinator_assignment`;
ordinary evidence retains `tier` and `tier_assignment`. Both retain `practice`,
rationale, harness/model, effective effort, selected profile, restrictions, all
profiles and config path/digest/version. The complete raw snapshot governs
reconstruction; coordinator effort comes from that snapshot's assignment.

Internal execution remains `{backend, model, effort, permissions}`. Generic
`entry` stays text/files; protocol/result remain 2 and control/answer/observation
remain 1. Route artifacts preserve exact config/request/route/launch/observation/
result bytes. A stale digest, unsupported model/effort, mismatched restriction,
missing cross-harness representation or ownership failure is explicit and never
falls back. The literal `[1m]` model suffix reaches the adapter unchanged.

## History and migration boundary

Historical artifacts remain readable under the semantics they recorded. They
are validation-only; no live config, capability table, provider, or migration
translator reconstructs them. Mixed pairs and tampered digest, route, execution,
permissions, or snapshots fail rather than being repaired or rewritten.

| Retained representation | Historical treatment | Fresh behavior |
|---|---|---|
| Config 1/2 category data | Original menu shape; config 2 reconstructs category stages, config 1 retains its missing-profile limit. | Cannot launch. |
| Config 3 / stage route 2 | Original old-tier evidence reconstructs solely from retained bytes. | Cannot launch. |
| Config 4 / stage route 3 | Original current-tier evidence remains readable without practice. | Cannot launch a fresh stage; ordinary worker request/route 3 remains supported. |
| Config 4 or 5 / worker request and route 3 | Retains independent current-tier meaning. | Current worker form. |
| Config 5 / stage route 4 | Requires explicit practice and the corresponding ordinary or coordinator shape. | Current stage form. |
| Protocol-2 runs and invocations | Inspect, discover, explicit stop and recovery use their recorded versions without a live menu or capability lookup. | Resume requires a newly selected practice, route 4 and config 5 with current ownership/basis. |

A stored stage with route 3/config 5 is invalid even though a worker may use that
pair. No old record acquires a fabricated practice. Immutable run restrictions
survive resume; a new Claude stage without their explicit Claude representation
fails instead of translating them. Mixed shapes/versions, tampered snapshots,
digests, practice, assignment, execution or profiles fail without repair.

Old worker request schemas 1/2 are retained evidence only. Fresh workers require
request 3 and config 4/5; fresh stages require route 4 and config 5. Diagnostics
name the unmet version or field rather than migrating a file. Unknown, duplicate,
noninteger/boolean versions and mixed old/current tier vocabularies are refused.

Separately authorized operator migration chooses each new harness/model mapping
explicitly and preserves intended profile key/value pairs. Upgrading config 4
to 5 preserves all four assignments and profiles and adds the exact singleton.
It does not infer an old-to-new tier equivalence. Coordinate executable/config replacement between
settled invocations; a live owner is resolved by normal inspection, stop, or
recovery rules rather than automatic migration. Historical evidence is never
retroactively edited.

## Failure and ownership behavior

The dispatcher preserves result-envelope and exit-code behavior: 0 completed
worker execution, 2 invalid input/preflight, 3 managed launch or ownership
refusal, 4 stop/interruption, and 5 execution failure or unresolved state.
Completion means the process settled and returned a response, not that its work
is accepted. Harness-exposed model/effort mismatch is a failure; unavailable
telemetry is unknown. No automatic classification, retry, fallback, permission
translation, run creation, or ownership bypass exists at this boundary.
