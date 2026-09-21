# WeForge Run runtime

The invoking session coordinates a named unit. The runner executes one supplied
stage per `start` or `resume`, supervising its process group and registered workers.
It returns a receipt; it never chooses a practice, repeats an assignment or launches
recovery automatically. The caller assesses evidence and selects the next stage.

Use the [WeForge Run skill](../methodologies/superpowers/skills/weforge-run/SKILL.md)
for named-unit entry and the [protocol reference](../methodologies/superpowers/skills/weforge-superpowers/references/runtime.md)
for request examples, ownership, decisions and migration. A named new run defaults
to verified shipping unless an explicitly narrower endpoint applies. Existing runs
keep their immutable endpoint. Direct practices remain available independently.

## Commands

- `discover --workspace PATH --record RECORD --json` reads registrations and the
  current run without creating state. Its `stage_basis` binds a selection to the
  record digest, run, latest receipt and checkpoint.
- `start --request RUN.json [--progress]` accepts protocol version 2 with workspace, record,
  unit, authority and a concrete first stage. Registration is atomic by record.
- `resume --workspace PATH --body BODY --run RUN --stage STAGE.json [--progress]` executes one
  newly selected stage. Optional `--answers ANSWERS.json` carries saved decisions.
- `inspect --workspace PATH --body BODY [--run RUN] --json` reads durable evidence.
- `stop --workspace PATH --body BODY --run RUN` durably prevents new gates and
  requests identity-checked process cleanup. Only explicit resume clears stop.
- `menu --json` reads the operator-owned routing configuration. `dispatch --request
  TASK.json [--invocation INVOCATION.json]` executes a routed ordinary worker.

`--progress` is opt-in. It writes concise prepared/status observations and log
locations to stderr while stdout remains the one final JSON result; a broken
progress sink cannot change supervision. A stage inherits its absolute prepared
invocation through `WEFORGE_INVOCATION` and `WEFORGE_ROLE=stage`. A managed
worker is always reset to `WEFORGE_ROLE=worker`, cannot recursively dispatch or
control the run, and a standalone worker keeps that worker role while receiving
no `WEFORGE_INVOCATION`.

Inspection guidance is state-specific: a running, unsettled, or ownership-barred
record calls for inspection or waiting, not a resume suggestion; `await-decision`
requires the saved answer; a failed receipt needs effect inspection and a concrete
recovery stage; `continue` needs receipt assessment and a newly selected stage;
and `fulfilled` has no next stage. Recorded activity never proves a process live.

The [routing reference](../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
defines schema-5 configuration with four tier assignments, the exact
`claude-opus-5[1m]`/high `long_running_coordinator` assignment and nonempty harness
profiles. Fresh stages use explicit `practice` and route schema 4: only
`orchestrate` and `converge` select that assignment. Other stages and all workers
choose ordinary tiers and effort; worker request/route 3 accepts config 4 or 5.
Configuration digests, retained evidence and historical pairing remain checked. Missing
or legacy configuration is an operator setup/migration prerequisite for a fresh
launch. No model, effort or permission fallback exists.

## Guarantees and limits

Participating writers share permanent per-body ownership locks. Before a stage's
process gate is released, the supervisor validates its selected record/receipt and
routing configuration under ownership. A lost coordinating session leaves the
stage supervised; a fresh session discovers its result. No replacement coordinator
is created. A lost supervisor leaves live or uncertain process groups as ownership
barriers until observed settled or explicitly stopped. Elapsed time alone never
permits termination or another writer.

Stages and workers have no execution deadline, duration, invocation quota, output
quota or numerical retry limit. Technical lock/socket setup and cleanup waits are
bounded. Logs stream to files; observation parsing is incremental. Capture failures
are explicit failures. Checkpoint submission/readback and post-exit association,
worker registration, group cleanup and process identity checks remain required.

Version-1 records remain inspectable and stoppable. Version-1 execution is refused.
To migrate an unfinished stopped run after reconciling effects and ownership, a new
version-2 request supplies `migration` with its `run_id`, a nonempty `summary` and
nonempty `evidence` paths. Evidence digests are retained; the caller is responsible
for the meaning of the reconciliation. Pending supplied answers are carried into
the new run and acknowledged through its checkpoint. Historical request and receipt
bytes remain unchanged. A fulfilled old run still needs explicit stop but no migration attestation for a
new objective.

Protocol-2 historical category, route-2 and route-3 stages remain discoverable,
inspectable and stoppable under their original config-2, config-3 and config-4
snapshots respectively. Config 1 retains its missing-profile inspection limit.
Current route-4 stages reconstruct only with config 5 and explicit practice.
Reads use retained bytes without a live menu or mutable capability lookup; they
never add practice to old evidence or reinterpret old tiers. Resume supplies a
new practice/route-4 stage against config 5 and current basis. Config 4 still
supports ordinary workers, but a stored route-3/config-5 stage is invalid.

Operators separately upgrade config 4 to 5 by preserving every tier assignment
and permission profile and adding the exact coordinator singleton. Placement
never edits that file. Missing configuration, unsupported pair or immutable
restrictions without a Claude representation block the new stage; no fallback
or inferred permission translation is permitted.

This is local Linux process ownership, not global writer control. Unregistered
external writers and escaped native handles remain observation limits. Adapters
retain any harness-exposed served model and effort. An exposed mismatch fails;
missing telemetry remains unknown rather than confirming the requested setting.

## Checks

From this checkout, use isolated fixture routing via `WEFORGE_ROUTING_CONFIG`:

```sh
python3 methodologies/superpowers/checks/check.py
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
```

Mechanical tests do not qualify the named-unit workflow. WM-11 additionally requires
fresh Codex and Claude sessions receiving only `weforge-run UNIT`, progressing from
first registration through verified fixture delivery without request-authoring help.
Retain source acceptance, integration, installation and workflow qualification as
separate evidence in the [work record](../docs/roadmap.md).
