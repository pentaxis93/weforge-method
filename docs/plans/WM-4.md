# WM-4: Codex harness compatibility and transient workaround

## Selected outcome

Methodologies request worker capabilities through a stable `codex-worker`
adapter. The adapter selects native subagents when they support the requested
model and otherwise launches external `codex exec`, including an evidence-backed
temporary workaround for noninteractive plugin-skill injection.

## Implementation

- Add `harnesses/codex/` with its own README, manifest, checks, workaround record
  and `codex-worker` skill. Install that skill into both Claude and Codex profiles.
- Define worker inputs as model, effort, worktree, brief, output directory and
  required plugin skills. Keep launching, resumption, event capture, plugin
  resolution and Codex defects in the harness adapter.
- Resolve required skills from `codex plugin list --json`, the versioned cache and
  validated plugin manifest. Reject missing/disabled plugins, malformed metadata,
  unsafe names, cache escapes and missing payloads before worker launch.
- While the workaround is active, prepend external briefs with an instruction to
  read every resolved `SKILL.md` completely. Preserve normal skill invocation for
  interactive sessions and native subagents.
- Make Superpowers depend on `codex-worker`; keep its model, role, workflow and
  review policy in `orchestrate`. Remove its superseded local runner reference.
- Extend Babbie's `host skills` transaction to validate the union of the
  Superpowers and Codex harness manifests before either profile changes. Preserve
  unrelated entries, file modes and idempotence.
- Record Codex 0.154.0 probe evidence and upstream issues 37143 and 41842. The
  workaround stays active by observed probe result, not a predicted version
  range, and is retired only after a fresh direct `codex exec` probe works without
  explicit filesystem loading.

## Acceptance

Method checks cover both packages, links, definitions, executable resolver and
workaround lifecycle fields. Resolver tests cover plugin-list parsing,
missing/disabled plugins, manifests, unsafe paths, cache containment and success.
Babbie tests cover pre-mutation validation, cross-package collisions, nine-skill
placement in both profiles, unrelated-file preservation, mode repair and repeat
placement. Run method checks and Babbie `tests/run`; deliver only after accepted
method revision, then verify `host skills` changes once and reports
`changed: false` on repeat without changing the controller PID or activation
timestamp.

## Exclusions

This is one Codex adapter, not a universal dispatcher. Upstream Superpowers stays
independently installed and unchanged. Explicit loading is a temporary
compatibility path, not native plugin injection. Babbie continues to own host
paths, credentials, access and installation mechanics.
