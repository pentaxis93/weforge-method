---
name: ship
description: Use when the caller requests publication or deployment of a release to a specified or established project delivery target.
---

# Ship

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the project's
delivery instructions before acting. Invocation authorizes publishing or deploying
the selected release to the specified or established target through that procedure.
Existing decisions and authorization carry forward; do not ask again for an already authorized delivery step.

Claude uses `/ship <release or target>`; Codex uses `$ship <release or target>`.
When composed under orchestrate, work within its assignment and endpoint and
return the delivery result to the coordinator. Standalone ship keeps to its
selected release and target; no methodology tracking record is required.

## Establish release and target

Resolve the requested release/target, included changes, integrated source
revisions, required artifacts and the actual project procedure. Check current
Git, publication and target state against available results. Passing implementation
tests or a merged branch is not delivery evidence. If changes still need integration,
explain that prerequisite and use converge only within existing authority.

Use the project's established procedure for tags/packages/deployment/consumer
installation as applicable. Do not invent a release platform, version convention,
matrix or production target. Ask a specific question when neither request nor
maintained project material settles the target or delivery decision. Within the
assignment, finish independent authorized local release
preparation: necessary repairs, artifacts, checks, documentation and commits.
Name the exact dependent action and missing authority, decision, failed check or
concrete conflict before returning. A composed ship practice inherits authority;
it cannot supply missing publication permission. Honor earlier endpoints,
including planning-only, and keep unrelated deliveries outside the request.

## Deliver and verify

Before retrying after interruption, inspect the target and existing evidence to
find what already succeeded. Reuse valid build/release evidence bound to the same
source and target. Do not blindly republish immutable artifacts, recreate tags
or repeat a deployment whose result is already present.

Run the project procedure with its prerequisites and failure/rollback boundaries.
Verify the actual published/deployed identity and the relevant target behavior,
using the project's acceptance checks. A successful command alone is insufficient.
For multiple participating repositories, verify the participating revisions and
their target results without requiring a central release ledger.

On failure or unavailable readback, preserve recoverable artifacts, distinguish
partial publication from verified delivery, and report the blocker and useful
resume action. Do not claim shipment or repeatedly mutate the target to obtain
certainty.
Use recovery/rollback only under the project's procedure and existing authority.

## Report the release

Report what the release makes better for the product, then its identity, source
revisions, target, publication links, delivery verification and remaining blockers.
Name any product-level evidence still owed separately from delivery evidence:
verified arrival at the target establishes delivery, while product judgment depends on what
the result does for those it serves. Use existing release or review discussion.
Claim shipment after target verification and report each target separately. For
skill distributions, distinguish source checks, consumer integration, installed
payloads and qualification through actual use.

If delivery is unfinished, explain what remains and what is needed to resume.
Under orchestrate, return the result to the coordinator; do not start another
release. No record update, stable unit ID or saved next command is required.
