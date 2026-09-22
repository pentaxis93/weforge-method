# Delivering WeForge Method to Babbie

The current delivery target is Babbie's Claude Code and Codex controller profiles.
A release is the selected accepted Git revision, consumed through Babbie Ops'
`vendor/weforge-method` submodule. No new tag/version scheme is required.
Current coordinated state belongs to this repository's `main:docs/roadmap.md`
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). A vendored roadmap is a snapshot. Receipt-only
record updates after delivery do not require repinning or reinstalling identical
skill definitions; record source pin, consumer integration and delivery separately.
From WM-19 a release is skills only: Babbie places the declared skills, whose
orchestrate skill carries `routing.toml`, and retires every installed WeForge Run
payload. No runtime, command or operator routing file is installed.

## Skills delivery procedure

Delivery runs only after the source and consumer contributions are independently
accepted and integrated, and only within supplied delivery authority. It never
activates or rebuilds the controller. Babbie's `recipes/orca/README.md`,
`AGENTS.md` and `recipes/orca/SSH.md` own host access, profile paths, `host
method` result fields and operational limitations.

1. Verify the selected source on the integrated WeForge Method target with
   `python3 methodologies/superpowers/checks/check.py`, and the integrated Babbie
   target at the pinned revision with its `tests/run`; confirm its initialized
   `vendor/weforge-method` checkout is clean at that pin.
2. Before placement, fingerprint the state that must not change: unrelated
   skills and upstream plugin files in both harness profiles, and controller
   identity (the running image ID and start time from `podman inspect
   orca-controller` on the host, and the installed unit bytes). Save them.
3. From the integrated Babbie checkout, run
   `recipes/orca/p93-orca host method --json` through the documented host access
   path and save the emitted JSON. Its preflight refuses an unparseable pinned
   `routing.toml` or any runtime retirement entry it cannot prove it owns, before
   changing anything. A failure names its stopping step with a readback; inspect
   that profile state before any rerun, which completes a partial placement or
   retirement.
4. Compare every declared skill file and mode in both harnesses with the pinned
   source, including `orchestrate/routing.toml`. Confirm the `weforge-run`
   command link and every `weforge-method` revision directory are absent.
5. Repeat `host method --json`: expect `changed: false`. Repeat the step 2
   fingerprints and confirm unrelated and upstream files and controller identity
   are unchanged. A restart or activation is a failure of this procedure, not a
   remedy.
6. Start fresh Claude Code and Codex sessions in a project selecting this
   integration, not the source checkout. In each, confirm discovery of the
   declared skills and that `weforge-run` is not on `PATH`, load the project
   policy and an upstream skill, and qualify orchestration against a fixture
   project as the [checks guide](../methodologies/superpowers/checks/README.md#wm-19-in-session-orchestration-cases)
   describes. Record requested models and effort as supplied and served values
   only where the harness exposes them. Already running sessions are not
   evidence.
7. Record source acceptance, consumer pin and integration, placement readback
   and fresh-session qualification as separate receipts in `docs/roadmap.md`,
   with remaining limits. A failed readback or qualification leaves delivery
   incomplete even when both contributions are integrated. Inspect uncertain
   target effects before any retry.

Other consumers define their own delivery procedures and revision-pin mechanism.
Host paths and access mechanics remain consumer-owned.

## WM-19 joint cutover

WM-19 retires the runtime that Gazette's trial configurations still name, so its
first delivery is ordered across Method, Gazette and Babbie as the
[WM-19 plan](plans/WM-19.md#task-6--joint-release-gate-ordered-cutover-and-verification)
specifies: joint gate, Gazette's new configuration preflighted first, then
Method skills placement with runtime retirement, then development and Gazette
verification and confirmation that no runtime or active dependency remains. The
cutover is not atomic; each step's recovery is in the plan. Later skills-only
releases use the procedure above.

# History

The sections below record earlier delivery procedures. The runtime they install
and qualify was retired in WM-19; they are not current procedure.

## Staged upgrade

The accepted order, recorded on 2026-09-16, is **WM-6 integrated → implement and
deliver WM-8's revised skills → proceed with WM-7**. The
[roadmap](roadmap.md) owns current prerequisites and release evidence; the
[WM-8 plan](plans/WM-8.md) owns the completed intermediate skills work.
The [WM-7 selection](roadmap.md#selected-unit-wm-7--installed-objective-lifecycle)
owns the installed lifecycle and its [implementation plan](plans/WM-7.md) the
tasks; the roadmap records their current checkpoint.

- **WM-6:** the source-local runner, adapters and method boundary are integrated
  at `8d8c3a7` through Radicle patch `55b4694`, with their documented qualifications.
  WM-8's implementation prerequisite is satisfied. WM-6 is not installed or
  delivered by itself; its installation belongs to WM-7.
- **WM-8:** delivered on 2026-09-16, with source `8de3df2` and Babbie `5fb057c`;
  the roadmap records target readback and qualification limits. Delivery used
  the [skill-profile procedure](#existing-skill-profile-procedure) for both Babbie
  profiles. That release placed skills and their supporting references only; it
  did not install `bin/weforge-run`, `runtime/` or the lifecycle adapters.
- **WM-7:** delivered on 2026-09-16. Source `49843e5` (patch `e77a3b3`)
  declares the runtime distribution (`runtime/distribution.json` before WM-19); Babbie
  `824bf02` (patch `7c9dc6e`) pins it and `host method` placed it with the skills
  in the controller profile. The roadmap records the separate source, consumer,
  installed distribution and fixture shipping receipts and the
  [installed qualification](evidence/runtime-qualification.md#installed-lifecycle-qualification-wm-7)
  limits. WM-8's skill placement receipts did not substitute for that evidence.

The staged history above predates WM-11. Its accepted repair supersedes the
version-1 continuation and budget contract with supplied version-2 stages;
preserve historical records and installed revisions for inspection and explicit
stop. Preserve independently installed upstream Superpowers and supplied
permissions. The invoking session selects stages; the runner never selects or
continues workflow automatically. Current acceptance and delivery evidence belong
to the [WM-11 checkpoint](roadmap.md#wm-11-source-implementation-checkpoint-2026-09-17).

## Existing skill-profile procedure

This procedure places skills only. It delivered WM-8 and remains valid for a
skills-only placement through `host skills`, but a pin change to a revision that
declares the runtime distribution is delivered with the
[runtime delivery procedure](#runtime-delivery-procedure) so the profile's
`weforge-run` matches its skills. Delivery executes under the supplied
release/target authority; a planning document alone does not launch it. If a
prerequisite or target readback fails, record the exact stopping condition and
complete independent authorized local preparation before handoff.

1. Verify the methodology definitions, references and relevant workflow scenarios;
   review and integrate the selected source revision in this repository.
2. Update Babbie's submodule pin to that accepted revision. Run Babbie's required
   `tests/run`, review and integrate the consumer change. Preserve unrelated work.
3. From the integrated Babbie checkout, initialize the pinned submodule and run
   its `recipes/orca/p93-orca host skills --json` through the documented host
   access path. See Babbie's `recipes/orca/README.md`, `AGENTS.md` and
   `recipes/orca/SSH.md` for paths, credentials and operational limitations.
   This placement requires neither controller activation nor an image rebuild.
4. Compare all declared skill files and supporting references in both harnesses
   against the selected source. Repeat `host skills`: expect `changed: false`.
   Confirm unrelated skills and upstream plugins were preserved.
5. Start fresh Claude Code and Codex sessions in a project selecting this
   integration. Check discovery of the declared skills and that direct upstream
   brainstorming loads the project policy first. Already running sessions are
   not evidence of new-skill discovery.
6. Record source revision, Babbie consumer integration, target placement/readback,
   fresh-session observations and remaining qualifications in `docs/roadmap.md`.
   A failed installation/readback leaves delivery incomplete even if both source
   contributions are already integrated. Reconcile profile contents before retry.

## Runtime delivery procedure

This procedure places the skills and the runtime distribution together. It runs
only after the source and consumer contributions are independently accepted and
integrated, and only within supplied delivery authority. It never activates or
rebuilds the controller. Babbie's `recipes/orca/README.md`, `AGENTS.md` and
`recipes/orca/SSH.md` own host access, profile paths, `host method` result
fields and operational limitations.

1. Verify the selected source on the integrated WeForge Method target: its
   `python3 methodologies/superpowers/checks/check.py` and the runtime suite
   (`python3 -m unittest discover -s runtime/checks -p 'test_*.py'`). Verify the
   integrated Babbie target at the pinned revision with its `tests/run`, and
   confirm its initialized `vendor/weforge-method` checkout is clean at that pin.
2. Before placement, fingerprint the state that must not change: unrelated
   skills and upstream plugin files in both harness profiles, any earlier
   `weforge-method` revision directories, and controller identity: the running
   image ID and start time from `podman inspect orca-controller` on the host,
   which Babbie's host code also reads, and the installed unit bytes. Save the
   fingerprints as evidence.
3. From the integrated Babbie checkout, run
   `recipes/orca/p93-orca host method --json` through the documented host access
   path. Save the emitted JSON. A failure names its stopping step with a
   readback; inspect that profile state before any rerun.
4. Read back the installed result against the pinned source: every distribution
   file's bytes and mode under the reported `distribution` directory, the
   reported `commandTarget`, and that the command's real path is the revision's
   `bin/weforge-run`. Compare every declared skill file and mode in both
   harnesses and confirm they are the skills the reported revision declares.
5. Repeat `host method --json`: expect `changed: false`. Repeat the step 2
   fingerprints and confirm unrelated/upstream files, earlier revisions and
   controller identity are unchanged. A restart or activation is a failure of
   this procedure, not a remedy.
6. Start fresh Claude Code and Codex sessions in a project selecting this
   integration, not the source checkout. In each, confirm discovery of the
   declared skills and of `weforge-run` on `PATH`, load the project policy and
   an upstream skill through that harness's supported native or explicit
   resolver path, and run the installed command (for example `inspect`) with no
   source checkout on the load path. Record requested models as supplied and
   requested effort separately, and record served models/effort only where the
   harness exposes them. Already running sessions
   are not evidence. From a revision containing configured routing, also run
   `weforge-run menu --json` in each. Fresh stages require operator-owned
   schema-5 configuration with all four tier assignments, the exact coordinator
   singleton and nonempty harness permission profiles. Ordinary workers accept
   schema 4 or 5. Placement neither creates nor edits that file. Separately
   authorized migration preserves intended assignments and every permission
   key/value; it never infers old-tier equivalence or relaxes a profile.
   Byte placement can succeed without a usable menu, but record routed
   qualification as blocked. WM-18 delivery remains incomplete until its
   [installed coordinator demonstration](#wm-18-coordinator-routing-qualification)
   passes with schema 5; placement alone cannot establish that result.
7. Qualify the current named-unit lifecycle using the
   [WM-11 qualification contract](evidence/runtime-qualification.md#wm-11-qualification-status):
   fresh invoking sessions select supplied stages, inspect durable receipts and
   reach verified fixture shipping through the installed runtime. Reuse valid
   source behavior evidence bound to identical installed bytes; record installed
   discovery, remaining-practice selection and shipping readback separately.
   The earlier WM-7 procedure is historical evidence for version 1, not a request
   to restore finite allowances or automatic continuation.
8. Record source acceptance, consumer pin/integration, installed distribution
   readback and fixture shipping as separate receipts in `docs/roadmap.md`, with
   remaining qualifications. A failed readback, fresh-session check or lifecycle
   demonstration leaves delivery incomplete even when both contributions are
   integrated. Inspect uncertain target effects before any retry.

Other consumers define their own delivery procedures and revision-pin mechanism.
Host paths and access mechanics remain consumer-owned.

## WM-18 coordinator routing qualification

After separately accepted Method and Babbie integration, qualify the installed
selector boundary from fresh Codex and Claude caller sessions. Prepare the
operator's schema-5 configuration under the applicable operator authority:
preserve all four tier assignments and every permission profile exactly, add
`long_running_coordinator` with `harness: claude`, `model: claude-opus-5[1m]`,
`effort: high`, validate it and replace atomically between settled invocations.
Placement itself must not mutate operator configuration. A missing usable menu
blocks this routed demonstration even when installed bytes match.

Have each caller select both `orchestrate` and `converge` explicitly, an unrelated
stage, and ordinary delegates including independent review at or below `general`.
Retain selected practice, classification and depth rationale, config digest/raw
snapshot, request/route, exact adapter argv, observations and terminal receipts.
Verify fixed high effort and the literal context suffix for both coordinators,
and independent tier/effort/profile selection for their workers and reviewers.
Record any absent served-effort or context telemetry as unknown; the planning
probe does not establish installed lifecycle behavior or sustained capacity.

Run Babbie's `tests/run` at the accepted pin and perform the byte/mode readback,
idempotence, unrelated/upstream preservation and controller identity checks above.
Record source integration, consumer integration, placement and routed installed
qualification separately in the roadmap. WM-18 source fixtures establish none
of those delivery milestones by themselves.
