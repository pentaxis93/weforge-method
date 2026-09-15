# Delivering WeForge Method to Babbie

The current delivery target is Babbie's Claude Code and Codex skill profiles.
A release is the selected accepted Git revision, consumed through Babbie Ops'
`vendor/weforge-method` submodule. No new tag/version scheme is required.
Current coordinated state belongs to this repository's `main:docs/roadmap.md`
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). A vendored roadmap is a snapshot. Receipt-only
record updates after delivery do not require repinning or reinstalling identical
skill definitions; record source pin, consumer integration and delivery separately.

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
