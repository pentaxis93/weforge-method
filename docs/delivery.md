# Delivering WeForge Method to Babbie

The current delivery target is Babbie's Claude Code and Codex skill profiles.
A release is the selected accepted Git revision, consumed through Babbie Ops'
`vendor/weforge-method` submodule. No new tag/version scheme is required.
Current coordinated state belongs to this repository's `main:docs/roadmap.md`
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). A vendored roadmap is a snapshot. Receipt-only
record updates after delivery do not require repinning or reinstalling identical
skill definitions; record source pin, consumer integration and delivery separately.

## Staged upgrade

The accepted order, recorded on 2026-09-16, is **WM-6 integrated → implement and
deliver WM-8's revised skills → proceed with WM-7**. The
[roadmap](roadmap.md) owns current prerequisites and release evidence; the
[WM-8 plan](plans/WM-8.md) owns the completed intermediate skills work.
The [WM-7 selection](roadmap.md#selected-unit-wm-7--installed-objective-lifecycle)
owns the remaining installed lifecycle; its [implementation plan](plans/WM-7.md)
is ready. Next is `$orchestrate WM-7` or `/orchestrate WM-7`. Planning performed
no installation, consumer pin update or runtime change.

- **WM-6:** the source-local runner, adapters and method boundary are integrated
  at `8d8c3a7` through Radicle patch `55b4694`, with their documented qualifications.
  WM-8's implementation prerequisite is satisfied. WM-6 is not installed or
  delivered.
- **WM-8:** delivered on 2026-09-16, with source `8de3df2` and Babbie `5fb057c`;
  the roadmap records target readback and qualification limits. Delivery used
  the existing procedure below for both Babbie skill profiles. The selected
  source pin includes integrated WM-6, but this release places skills and their
  supporting references only; it does not install `bin/weforge-run`, `runtime/`
  or the lifecycle adapters. Preserve the bridge's existing payload and interface,
  the sequential path and independently installed upstream Superpowers. Verify
  source/consumer acceptance, payload readback, idempotence, preservation and
  fresh-session skill discovery before recording WM-8 shipped.
- **WM-7:** planning ready after WM-8 delivery; implementation remains. Extend
  Babbie's installation mechanics and this procedure for
  the executable and both adapters, qualify their permission/capability limits,
  and demonstrate a multi-unit journey through verified shipping with fresh
  contexts, model replacement and a same-checkout handoff between harnesses.
  WM-8's skill placement receipts cannot satisfy that lifecycle acceptance.

Runtime permission support, assignment progression and the deferred WM-6 runtime
findings stay with the later runtime selection; see the
[WM-6 checkpoint](roadmap.md#wm-6-implementation-checkpoint-2026-09-16).
Do not silently expand permissions or claim automatic multi-stage progression
from the current fixed-assignment runner.

## Existing skill-profile procedure

Use this procedure for WM-8 after accepted source integration. Delivery executes
under the supplied release/target authority; a planning document alone does not
launch it. If a prerequisite or target readback fails, record the exact stopping
condition and complete independent authorized local preparation before handoff.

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

Other consumers define their own delivery procedures and revision-pin mechanism.
Host paths and access mechanics remain consumer-owned.
