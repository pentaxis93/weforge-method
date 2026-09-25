---
name: ship
description: Use when an open patch needs to be carried through reshape, review, merge and delivery, such as after finishing a development branch opens it, or when an integrated release needs delivering.
---

# Ship

`/ship <patch>` in Claude Code or `$ship <patch>` in Codex carries an open patch
to verified delivery: reshape, review where needed, merge on the forge, and
delivery through the project's procedure. On a release already on the target
branch, `/ship <release>` starts at delivery. A request can name an earlier
endpoint, such as "merged, no delivery".

Ship names no methodology. The project's instructions name the practice that
reviews a change and the practice that handles review findings. Work in the
patch's worktree. On Radicle, forge operations follow the
[radicle](../radicle/SKILL.md) skill. Before retrying after an interruption,
inspect the patch, the target branch and the delivery target to find what already
succeeded.

## 1. Reshape

Fingerprint the patch as opened, before reshape. Read back `BASE`, its base on
the target branch, and `HEAD`, its head, from the forge as the
[radicle](../radicle/SKILL.md) skill describes. Preserve the exact added and
removed lines, ignoring line numbers, context and blob IDs:

```sh
git diff -U0 --no-color --no-ext-diff "$BASE" "$HEAD" | grep -v -e '^@@' -e '^index ' | sha256sum
```

Invoke [reshape](../reshape/SKILL.md) on the patch's range, on the current target
branch. Publish any rewrite as a new revision of the same patch.

## 2. Review

Review the change before merge with the project's review practice, and handle
findings with its receiving practice, publishing fixes as a further revision.
Read back the final base and head after reshape and any rebase, recompute the
fingerprint with those values, and compare it with the fingerprint taken before
reshape. Skip review only when this session knows an upstream final review
covered the patch as opened and the fingerprint is unchanged. Reordering,
rewording and a clean rebase keep the fingerprint. Content edits and a rebase
that needed conflict resolution require review whatever the fingerprint says.
Work that arrives without such a review, such as bounded work or a patch from
another session, is reviewed.

## 3. Merge

Run the project's checks on the final tree, and read the final diff from the
target: it holds the patch's work and nothing else, such as a methodology's
ignored working files. Merge by fast-forwarding the target branch to the patch
head on the forge, pushing from the patch's worktree. The main checkout, which
other sessions share, stays as it is: never check out or advance the target
branch there. Report any commit or change found in the main checkout, even one
this run made, with its commit ID if committed, and leave it in place. Ship never
resets, checks out or otherwise moves the main checkout.
If the target moved, rebase the patch onto it, publish the revision
and apply step 2 again. Confirm that the forge records the patch as merged. A
refused push is a blocker: report it and stop before delivery.

## 4. Deliver

Follow the delivery procedure named in the project's instructions. When they name
none, the run ends at the merge; say so. Run the procedure from the merged commit
in the patch's worktree, with its prerequisites, then verify the delivered
identity and behavior at the target; a successful command alone is not delivery.
Do not republish immutable artifacts, recreate tags or repeat a deployment whose
result is already present.

Once delivery is verified, or the run ends at the merge, remove a worktree
created under `.worktrees/` or `worktrees/`; leave any other to the harness that
manages it.

## Report

Report the patch, whether review ran and why, the merged commit, and the delivery
verified at its target, keeping merged and delivered distinct. When something
stops the run, report what completed and what remains.
