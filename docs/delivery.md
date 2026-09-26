# Delivering WeForge Method to Babbie

The current delivery target is Babbie's Claude Code and Codex controller profiles.
A release is the selected accepted Git revision, consumed through Babbie Ops'
`vendor/weforge-method` submodule. A release contains the skills declared by
`weforge/skills.json`, `harnesses/codex/skills.json` and
`harnesses/claude/skills.json`, and the Superpowers integration's
`methodologies/superpowers/agent-types.toml` catalog. Babbie places the catalog
once in the controller profile at `.config/weforge/superpowers/agent-types.toml`
and deletes `.config/weforge/agent-types.toml`, then places the declared skills
in both harness profiles and removes skills this repository no longer declares.
No runtime or command is installed; unrelated `.config/weforge/routing.json` stays
untouched.

The host destination is
`/var/mnt/stores/orca/controller-profile/.config/weforge/superpowers/agent-types.toml`, visible
inside Orca as `/var/lib/orca/.config/weforge/superpowers/agent-types.toml`. Both harnesses
expand `~/.config/weforge/superpowers/agent-types.toml` to that same controller-home file.
The catalog is not a skill and belongs in neither skill-name manifest.

Delivery of this revision onward requires a Babbie revision that places the
skills declared by `weforge/skills.json`, `harnesses/codex/skills.json` and
`harnesses/claude/skills.json`. This prerequisite is tracked as an issue in
Babbie. Its current installer requires `methodologies/superpowers/skills.json`
and rejects a pin without it. The same Babbie revision places the catalog from
`methodologies/superpowers/agent-types.toml`. weforge-gazette reads
`.config/weforge/agent-types.toml`, which delivery deletes; delivery waits until
Gazette reads a catalog of its own.

## Delivery procedure

Delivery runs once the change is merged, through ship. It never activates or
rebuilds the controller. Babbie's `recipes/orca/README.md`, `AGENTS.md` and
`recipes/orca/SSH.md` own host access, profile paths, `host method` result fields
and operational limitations.

1. Verify that the integrated Babbie revision supports these three manifests and
   its `vendor/weforge-method` gitlink pins the merged Method revision. Confirm
   the initialized submodule checkout is clean at that pin. Run
   `python3 checks/check.py` from the merged Method worktree and `tests/run` from
   the Babbie checkout.
2. Before placement, fingerprint the state that must not change: unrelated
   skills and upstream plugin files in both harness profiles, and controller
   identity (the running image ID and start time from `podman inspect
   orca-controller` on the host, and the installed unit bytes). Save them.
3. From the Babbie checkout, run `recipes/orca/p93-orca host method --json`
   through the documented host access path and save the emitted JSON, including
   catalog path, SHA-256, format version and changed status. It places the
   catalog first, then skills. A rerun completes anything an interruption left.
4. Compare every declared skill file and mode in both harnesses with the pinned
   source, and confirm that no skill this repository no longer declares remains.
   Compare exact catalog bytes and SHA-256 with the pinned
   `methodologies/superpowers/agent-types.toml`; verify catalog mode 0644, its
   owned `weforge` and `weforge/superpowers` directories mode 0700, and that
   `.config/weforge/agent-types.toml` is absent. Confirm unrelated `routing.json`
   is unchanged.
5. Repeat `host method --json`: expect `changed: false`. Repeat the step 2
   fingerprints and confirm unrelated and upstream files and controller identity
   are unchanged. A restart or activation is a failure of this procedure, not a
   remedy.
6. Start fresh Claude Code and Codex sessions in a project selecting the
   integration, not the source checkout. In each, confirm discovery of the
   declared skills, then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios).
   Already running sessions are not evidence.

A failed readback or qualification leaves delivery incomplete even when the
change is merged. Inspect uncertain target effects before any retry.

Other consumers define their own delivery procedures and revision mechanism.
They install the home-relative catalog if they use it; delegation never falls
back to a source checkout. Host paths and access mechanics remain consumer-owned.
