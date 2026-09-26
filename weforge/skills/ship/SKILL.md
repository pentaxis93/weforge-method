---
name: ship
description: Use when an open patch needs to be carried through reshape, review, merge and delivery, such as after finishing a development branch opens it, or when an integrated release needs delivering.
---

# Ship

`/ship <patch>` in Claude Code or `$ship <patch>` in Codex carries an open patch
to verified delivery: reshape, review where needed, merge on the forge, and
delivery through the project's procedure. For a release already on the target
branch, `/ship <release>` starts at delivery. A request can set an earlier
endpoint, such as "merged, no delivery".

The project's instructions name the practice that reviews a change and the
practice that handles review findings. On Radicle, forge operations follow the
[radicle](../radicle/SKILL.md) skill.

Work in the patch's worktree. The main checkout is shared with other sessions:
leave it exactly as it is, and report any commit or change found there, including
one this run made, with its commit ID if committed, rather than touching it. When
resuming after an interruption, first inspect the patch, the target branch and the delivery
target, and continue from what already succeeded.

## 1. Reshape

Read back the patch's base on the target branch (`BASE`) and its head (`HEAD`)
from the forge, and fingerprint the change as opened: its exact added and removed
lines, without line numbers, context or blob IDs.

```sh
git diff -U0 --no-color --no-ext-diff "$BASE" "$HEAD" | grep -v -e '^@@' -e '^index ' | sha256sum
```

Invoke [reshape](../reshape/SKILL.md) on the patch's range, on the current target
branch, and publish any rewrite as a new revision of the same patch.

## 2. Review

Read back the base and head again after reshape and any rebase, and recompute the
fingerprint. A clean rebase, reordering or rewording leaves it unchanged; edited
content changes it. Reviews count when they come from the running identity or a
repository delegate. Review the change with the project's review practice unless
the patch records a counting accepting review of a revision whose fingerprint,
computed from the range the patch reports for that revision, equals the current
one, and no counting rejecting review of such a revision. A rebase that needed
conflict resolution is new content and is always reviewed, as is work that
arrives without an accepting review, such as a bounded change or a patch opened
outside a reviewing workflow. Handle findings with the receiving practice and
publish fixes as a further revision. Then record an accepting review of the
revision now published, its message summarising the review and the fixes.

## 3. Merge

Run the project's checks on the final tree, and read the final diff against the
target: it holds the patch's work and nothing else, such as a methodology's
ignored working files. Merge by fast-forwarding the target branch to the patch
head on the forge, pushing from the patch's worktree. If the target has moved,
rebase the patch onto it, publish the revision and apply step 2 again. Confirm
that the forge records the patch as merged. A refused push is a blocker: report
it and stop before delivery.

## 4. Deliver

Follow the delivery procedure named in the project's instructions; when they name
none, the run ends at the merge, and the report says so. Run the procedure from
the merged commit in the patch's worktree, with its prerequisites, and verify the
delivered identity and behavior at the target. A delivery result already present
at the target is confirmed rather than repeated: never republish an immutable
artifact, recreate a tag or redeploy.

Once delivery is verified, or the run has ended at the merge, remove a worktree
created under `.worktrees/` or `worktrees/`; a worktree the harness created
belongs to the harness.

## Report

Report the patch, whether review ran and why, naming the recorded review it
relied on or recorded, the merged commit, and the delivery verified at its
target, keeping merged and delivered distinct. When something stops the run,
report what completed and what remains.
