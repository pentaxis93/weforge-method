# WM-3: Shipping

## Selected outcome

An explicit ship entry point follows the project's delivery procedure, verifies
its established or specified target and records a release separately from
implementation and integration. WM-2 supplies the work record and stage handoffs.

## Implementation

- Add `skills/ship/SKILL.md` and manifest entry. Read policy and authoritative
  state; identify release scope, integrated source and actual target/procedure.
- Carry existing authorization forward; invocation authorizes delivery to the
  specified or established target. Resolve missing or conflicting targets before
  mutation. Do not infer a production target or add a deployment framework.
- Read back prior delivery before retrying after interruption. Execute the project
  procedure, verify the target/version and relevant behavior; record successful
  and partial/failed outcomes distinctly with evidence and the next action.
- Document this repository's current consumer delivery: accepted methodology
  revision, Babbie submodule pin, required checks, `host skills`, exact placement
  comparison in both harnesses and fresh-session discovery. Host execution details
  stay in Babbie. No tag convention, matrix or unrelated product release added.

## Acceptance

Fresh-context cases cover a known target, delivery already observed after an
interruption, failed readback, unknown target, and an integrated-but-unshipped
small change. Validate definitions/links; review authorization and recovery.
For this delivery, run Babbie `tests/run`, install an accepted pin through
`host skills`, compare both harness trees, repeat for changed=false and verify
fresh-session skill discovery without restarting the controller.
