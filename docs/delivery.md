# Delivering WeForge Method to Babbie

WeForge Method is delivered to Babbie's Claude Code and Codex controller
profiles. Babbie Ops pins a merged revision through its `vendor/weforge-method`
submodule. The revision contains the skills declared by
`weforge/skills.json`, `harnesses/codex/skills.json` and
`harnesses/claude/skills.json`, and the Superpowers integration's capability
catalog `methodologies/superpowers/agent-types.toml`.

Babbie's installer places the catalog once, in the controller profile at
`.config/weforge/superpowers/agent-types.toml`, and deletes the earlier shared
catalog `.config/weforge/agent-types.toml`. It then places the declared skills in
both harness profiles, removing any skill the revision no longer declares. The
catalog's host path is
`/var/mnt/stores/orca/controller-profile/.config/weforge/superpowers/agent-types.toml`,
which Orca sees as `/var/lib/orca/.config/weforge/superpowers/agent-types.toml`;
both harnesses expand `~/.config/weforge/superpowers/agent-types.toml` to that
file. Other files in `.config/weforge/`, such as `routing.json`, belong to other
tools and stay as they are.

## Prerequisites

Babbie's installer must place the three manifests above and the catalog from
`methodologies/superpowers/agent-types.toml`. At Babbie revision `b221c0d` it
still expects `methodologies/superpowers/skills.json` and rejects a pin without
it; Babbie issue `4fb9daf` covers the change. weforge-gazette reads
`.config/weforge/agent-types.toml`, the catalog delivery deletes. Deliver once
the integrated Babbie revision includes the change and Gazette reads a catalog of
its own.

## Procedure

Delivery follows the merge, as ship's final step, and leaves the controller
running throughout. Babbie's `recipes/orca/README.md`, `AGENTS.md` and
`recipes/orca/SSH.md` describe host access, profile paths, the fields of
`host method` output and operational limits.

1. Confirm that the integrated Babbie revision places the three manifests and
   that its `vendor/weforge-method` gitlink pins the merged Method revision, with
   the submodule checkout clean at that pin. Run `python3 checks/check.py` in the
   merged Method revision and `tests/run` in the Babbie checkout.
2. Record the state that placement must leave unchanged: unrelated skills and
   upstream plugin files in both harness profiles, and the controller's identity
   (the running image ID and start time from `podman inspect orca-controller` on
   the host, and the installed unit bytes).
3. From the Babbie checkout, run `recipes/orca/p93-orca host method --json`
   through the documented host access path and keep the JSON it prints,
   including the catalog path, SHA-256, format version and changed status. It
   places the catalog, then the skills; running it again completes anything an
   interruption left.
4. Compare every declared skill file and its mode in both profiles with the
   pinned source, and confirm that no undeclared WeForge skill remains. Compare
   the catalog's bytes and SHA-256 with the pinned
   `methodologies/superpowers/agent-types.toml`, check its mode 0644 and the
   0700 mode of its `weforge` and `weforge/superpowers` directories, and confirm
   that `.config/weforge/agent-types.toml` is gone. Confirm that `routing.json`
   is unchanged.
5. Run `host method --json` again and expect `changed: false`. Compare the state
   recorded in step 2: unrelated and upstream files and the controller's identity
   are unchanged. A restarted or reactivated controller means the delivery
   failed.
6. Start fresh Claude Code and Codex sessions in a project that selects the
   integration, since running sessions keep the skills they loaded. In each,
   confirm that the declared skills are discovered, then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios).

Delivery is complete when every readback and qualification step succeeds. If a
step fails, inspect what the earlier steps changed on the target before running
anything again.
