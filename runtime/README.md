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
- `start --request RUN.json` accepts protocol version 2 with workspace, record,
  unit, authority and a concrete first stage. Registration is atomic by record.
- `resume --workspace PATH --body BODY --run RUN --stage STAGE.json` executes one
  newly selected stage. Optional `--answers ANSWERS.json` carries saved decisions.
- `inspect --workspace PATH --body BODY [--run RUN] --json` reads durable evidence.
- `stop --workspace PATH --body BODY --run RUN` durably prevents new gates and
  requests identity-checked process cleanup. Only explicit resume clears stop.
- `menu --json` reads the operator-owned routing configuration. `dispatch --request
  TASK.json [--invocation INVOCATION.json]` executes a routed ordinary worker.

The [routing reference](../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
defines configuration version 2, category assignments, backend permission profiles,
configuration digest validation and retained route evidence. Missing configuration
is a one-time operator setup prerequisite. No model or permission fallback exists.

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

This is local Linux process ownership, not global writer control. Unregistered
external writers and escaped native handles remain observation limits. Codex does
not expose a served-model identity; reported Claude model mismatches are failures.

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
