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
defines schema-4 tier-to-harness/model assignments and nonempty harness permission
profiles, schema-3 worker/stage selections, independent effort, configuration
digest validation, retained route evidence and explicit legacy handling. Missing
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

Protocol-2 runs that retain the earlier unversioned category route remain
discoverable, inspectable and stoppable, and their schema-2 config snapshots can
still validate without consulting current config. Resume supplies a new nested
`{schema_version: 3, tier, effort, reason, config_sha256}` route against a
schema-4 menu. Historical category bytes and schema-3 old-tier records are never
mapped onto current tiers. Config schemas 1 and 2 remain menu-readable for
migration, schema 3 remains readable historical evidence, and none can launch
fresh work; worker request schemas 1 and 2 are likewise refused. Operators
explicitly assign all four current tiers and preserve intended permission values
exactly when preparing schema-4 configuration; placement never performs that
migration implicitly.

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
