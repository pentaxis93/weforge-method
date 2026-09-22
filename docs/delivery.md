# Delivering WeForge Method to Babbie

The current delivery target is Babbie's Claude Code and Codex controller profiles.
A release is the selected accepted Git revision, consumed through Babbie Ops'
`vendor/weforge-method` submodule. No new tag/version scheme is required.
A release contains only skills: Babbie places the declared skills, whose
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
   path and save the emitted JSON. It places the skills, then deletes the retired
   `weforge-run` link and `.local/share/weforge-method` tree. A rerun completes
   anything an interruption left.
4. Compare every declared skill file and mode in both harnesses with the pinned
   source, including `orchestrate/routing.toml`. Confirm the `weforge-run`
   command link and the `.local/share/weforge-method` tree are absent.
5. Repeat `host method --json`: expect `changed: false`. Repeat the step 2
   fingerprints and confirm unrelated and upstream files and controller identity
   are unchanged. A restart or activation is a failure of this procedure, not a
   remedy.
6. Start fresh Claude Code and Codex sessions in a project selecting this
   integration, not the source checkout. In each, confirm discovery of the
   declared skills and that `weforge-run` is not on `PATH`, load the project
   policy and an upstream skill, and qualify orchestration against a fixture
   project as the [checks guide](../methodologies/superpowers/checks/README.md#in-session-orchestration-cases)
   describes. Record requested models and effort as supplied and served values
   only where the harness exposes them. Already running sessions are not
   evidence.

A failed readback or qualification leaves delivery incomplete even when both
contributions are integrated. Inspect uncertain target effects before any retry.

Other consumers define their own delivery procedures and revision-pin mechanism.
Host paths and access mechanics remain consumer-owned.
