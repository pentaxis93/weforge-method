---
name: weforge-run
description: Use when a caller wants to coordinate a named unit through its endpoint, or discover, inspect, resume, answer or stop a WeForge runtime run from Codex or Claude.
---

# WeForge Run

Act as the invoking coordinator. Read project instructions, the authoritative
record, [policy](../weforge-superpowers/SKILL.md) and the version-2
[request patterns](../weforge-superpowers/references/runtime.md#request-patterns).
You select concrete stages and assess their results; the runner executes exactly
one supplied stage per call and owns operational identities, supervision and
receipts. A delegated worker reports to its caller and must not enter this loop,
control a run, dispatch further workers or submit runtime checkpoints/results.

## Discover the request and run

`$weforge-run UNIT` (Codex) or `/weforge-run UNIT` (Claude) requests coordination
of that named unit through verified shipping to the established target, unless
the request supplies a narrower endpoint. Discover the accepted unit, requirements,
plan, decisions, evidence and target through the record named by project
instructions; do not make the caller author runtime JSON. A completed historical
planning assignment does not narrow a new named-unit run. An unfinished run keeps
its immutable unit, authority and endpoint, including a narrower active endpoint.
If the unit, target or authority is unsettled, save the specific decision before
dependent work. Never invent a body ID or reuse another objective's run.

Discover by the actual owning record and canonical workspace:

```sh
weforge-run discover --workspace "$workspace" --record "$record" --json
```

Use the returned body/run and `stage_basis`. On first use body and run are null;
`stage_basis.record_sha256` is real, while its run, receipt and checkpoint are
null. First `start` atomically creates or reuses registration. For a registered
run, inspect the latest receipt, checkpoint, contract, pending answers, stop,
unsettled attempts and ownership barriers. Inspection reads committed records;
it does not establish process liveness.

A bare `$weforge-run` or `/weforge-run` only discovers and reports observed state,
limits of observation and one concrete next action. Explicit inspection is also
read-only. Neither starts work. A stopped run requires an explicit caller request
to resume; a plain named invocation reports that prerequisite and keeps the stop.
A fulfilled run stays fulfilled; a new authorized endpoint needs a new contract.

## Coordinate one stage at a time

For a named unit or explicitly resumed run, repeat this caller-owned loop:

1. Reconcile the record, source, Git, checks, review, integration and delivery
   evidence with discovery. Preserve valid completed work and pending answers.
   Live or uncertain owners remain barriers: inspect or explicitly stop them;
   elapsed time or parent exit alone cannot authorize another writer.
2. Select the first unfinished practice within the unit: scope, plan-work,
   implementation, converge, ship or concrete recovery. Use the accepted plan
   when actionable. Make implementation choices within accepted authority;
   refer unsettled intent, constraints, endpoint or authority to the appropriate
   decision participant, regardless of whether that participant is an agent.
3. Read `weforge-run menu --json` and retain its configuration digest. Fresh
   stages require schema 5. Name the selected practice explicitly: only
   `orchestrate` and `converge` select `long_running_coordinator`, whose model
   and fixed effort come from the operator assignment. For those two practices,
   record the coordination rationale and omit tier/effort overrides. This is
   neither a fifth judgment tier nor an inherited route for their delegates.
   Every other stage selects judgment and effort independently: start substantive
   work at `general`, justify `mechanical` or `focused`, use `advanced` for
   design/planning/deeper reasoning or substantive prose authoring, and cap
   independent review at `general`. Choose effort for the needed depth and retain
   both rationales. All workers, including the two coordinators' independent
   assessors, use ordinary worker routing with their own tier and effort.
   Commission [assessment](../weforge-superpowers/references/assessment.md)
   when independent judgment is required. Your own session's model cannot be
   changed by routing. Missing assignments/profiles or unavailable launch pairs
   are explicit prerequisites: do not substitute a tier, modify operator
   configuration or broaden permissions.
4. Prepare a concrete stage with top-level `practice`, `entry`, `assignment`
   (including its return condition), `context`, `route` and the latest
   `stage_basis` as `basis`. Use a lowercase letters/digits/hyphens practice
   token and a matching direct invocation in `entry.text`; runtime does not
   infer identity from prose or skill paths. Nested route schema 4 carries
   `reason` and `config_sha256`, plus `tier` and `effort` only for ordinary
   practices. Do not supply an `assignment` selector in the route.
   Carry supplied backend-keyed `restrictions` when applicable; every supplied
   key and value must match its configured profile exactly or fail, including
   an explicit representation for the selected harness. Include readable
   skill/context files. Implementation uses `practice: orchestrate` with
   `orchestrate UNIT`; convergence uses `practice: converge` with `converge UNIT`.
   State the stage boundary in its return condition and exclusions, including
   later practices that remain for the caller to select. Broad run authority
   does not assign those later practices to this stage.
   Do not wrap stages in generic `orchestrate --once` that reselects the workflow.
5. Write strict JSON in a task-owned private directory (`mktemp -d`). For first
   start use `{schema_version: 2, workspace, record, unit, authority, stage}`;
   for continuation write just the newly selected stage. Execute one call:

   ```sh
   weforge-run start --request "$request_file" --progress
   # Later stages within the same run:
   weforge-run resume --workspace "$workspace" --body "$body" --run "$run" \
     --stage "$stage_file" --progress
   ```

6. `--progress` is opt-in, writes only concise status/log observations to stderr,
   and never changes supervision; stdout remains one final JSON result. Wait for
   the selected stage's durable receipt before assessing completion.
   A background tool launch, progress log, commit or delivery artifact is not a
   returned stage. Keep the coordinating turn active while that stage is running;
   do not report completion from partial evidence or cancel its background task.
   Capture the command result and inspect its receipt, read-back checkpoint,
   route and evidence before selecting again. A stale basis or changed menu
   requires fresh discovery/classification, not replay. `continue` returns
   control here; it never launches another stage inside the runner. `fulfilled`
   requires evidence for the run endpoint, not just the stage return condition.
   Continue useful authorized work until that endpoint, a real blocker, an
   unresolved decision or explicit stop. Clean up only owned temporary files
   after capturing the result; the runner retains requests and receipts.

There are no execution deadlines, total-duration limits, invocation quotas,
terminating output quotas or retry-count budgets. Technical lock/cleanup bounds
remain. Keep long-running calls supervised and inspect their retained logs; do
not impose a calling-tool timeout that becomes an execution deadline.

## Decisions, recovery and stop

For `await-decision`, inspect the saved question and dependent work. Resolve
implementation choices within your authority; relay supplied decisions faithfully
by stable ID, answer, source and optional rationale. Keep unsettled requirements
pending. Supply the answer file with the next concrete stage:

```sh
weforge-run resume --workspace "$workspace" --body "$body" --run "$run" \
  --stage "$stage_file" --answers "$answers_file"
```

Failures return evidence to you. Choose recovery from actual observations and
inspect uncertain publication targets before repetition. Neither failure nor
`continue` triggers automatic recovery or continuation. Repetition without a
useful changed action or new evidence becomes a blocker, without numerical retry
policy. Coordinator disappearance leaves the active stage supervised; a fresh
named invocation discovers its result and continues without an automatically
started replacement coordinator. After supervisor loss, unresolved processes
remain barriers until observed settled or explicitly stopped.

Stop only the explicit run and inspect the result:

```sh
weforge-run stop --workspace "$workspace" --body "$body" --run "$run"
weforge-run inspect --workspace "$workspace" --body "$body" --run "$run" --json
```

Version-1 runs support inspection and explicit stop, not execution. Preserve their
records and installed revisions; reconcile prior ownership and uncertain effects
before version-2 continuation. Report migration refusals as prerequisites, never
rewrite historical records to force a start. Report endpoint evidence, remaining
work, decisions/blockers, exact next action and any unresolved observations.
