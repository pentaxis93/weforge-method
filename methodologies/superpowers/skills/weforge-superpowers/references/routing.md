# Configured stage and worker routing

`weforge-run` exposes one method-independent boundary for concrete stages and
delegated workers. A caller reads the operator-owned menu, chooses the judgment
the prepared mission requires and the effort it needs independently, records
both rationales, then dispatches with the brief and supplied restrictions. The
operator configuration resolves that semantic tier to a harness/model and its
permission profile. Skills do not embed model assignments, and routing neither
widens authority nor creates a route override.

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

Fresh launches require this schema-4 shape, with exactly the four current keys:

```json
{
  "schema_version": 4,
  "models": {
    "mechanical": {"harness": "codex", "model": "operator-selected-model"},
    "focused": {"harness": "codex", "model": "operator-selected-model"},
    "general": {"harness": "codex", "model": "operator-selected-model"},
    "advanced": {"harness": "codex", "model": "operator-selected-model"}
  },
  "harness_permissions": {
    "codex": {"sandbox": "workspace-write", "approval": "never", "network_access": true}
  }
}
```

This is a shape illustration, not a default, recommendation, availability
claim, or provider-quality claim. Each assignment has exactly nonempty
`harness` and `model`; harness is `codex` or `claude`. Every assigned harness
has a nonempty profile. Unknown fields, duplicate JSON keys, old/mixed/missing
tier keys, empty profiles, and unsupported harnesses fail before launch. The
selected profile reaches the adapter unchanged; no migration or dispatch path
relaxes it. Capability tables only establish supported launch pairs, not model
suitability or provider availability.

Run `weforge-run menu --json`, retain the exact `config_sha256`, and classify
from the semantic rules above rather than configured model strings. If the
configuration changes, reread the whole menu and classify again. A current menu
returns its original schema, source, digest, models, and profiles; it does not
translate historical bytes.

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

The run protocol remains schema 2. A fresh nested `stage.route` has schema 3
with exactly `schema_version`, `tier`, `effort`, `reason`, and `config_sha256`.
Fresh worker requests, stages, and resolved route evidence therefore share the
same current vocabulary while the outer protocol, control, answer, observation,
and dispatch-result envelope versions remain unchanged.

A fresh resolved route has schema 3 and preserves its requested tier, rationale,
harness/model assignment, independent effort, selected profile, restrictions,
all profile snapshots, config path/digest, and `config_schema_version: 4`.
The internal execution object remains `{backend, model, effort, permissions}`;
the resolver maps harness to backend once. Route artifacts preserve the exact
config/request/route/launch/observation/result bytes. A stale digest, unsupported
model or effort, mismatched restriction, missing cross-harness representation,
or ownership failure is explicit and never falls back.

## History and migration boundary

Historical artifacts remain readable under the semantics they recorded. They
are validation-only; no live config, capability table, provider, or migration
translator reconstructs them. Mixed pairs and tampered digest, route, execution,
permissions, or snapshots fail rather than being repaired or rewritten.

| Retained representation | Historical treatment | Fresh behavior |
|---|---|---|
| Config 1/2 category data | `menu` returns original shape; config 2 can validate matching category evidence and config 1 keeps its missing-profile limit. | Cannot launch. |
| Config 3 old tiers with route/request schema 2 | Matching old `specified`, `established`, `open`, or `foundational` snapshot evidence reconstructs only from its retained bytes. | Cannot launch or be translated. |
| Config 4 with route/request schema 3 | Matching current `mechanical`, `focused`, `general`, or `advanced` evidence reconstructs from retained bytes. | Current fresh form, subject to current digest and ownership. |
| Protocol-2 runs and invocations | Inspect, discover, explicit stop, and recovery parse their recorded route version even if a live config is unavailable or different. | An old run can receive one newly selected schema-3 route after ownership/basis checks; it never replays its old selection. |

Old category request schema 1 and old-tier request schema 2 remain inspectable
evidence but are refused on a fresh dispatch path. Old config 3 used for a fresh
worker or stage names the selected path and observed version, requires a schema-4
file with explicit current assignments and preserved profiles, and tells the
caller to reread the menu and classify again. The error never mutates that file.
Schema-4 old keys, schema-3 new keys, unknown/noninteger/boolean versions,
duplicate/unknown fields, and every mixed selection/config pair are rejected.

Separately authorized operator migration chooses each new harness/model mapping
explicitly and preserves intended profile key/value pairs. It does not infer an
old-to-new tier equivalence. Coordinate executable/config replacement between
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
