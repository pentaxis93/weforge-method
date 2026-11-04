This is `publish` step `push`, which proposes the delivered change using the forge
contract. Use the `weforge-forge` command for every forge operation.
`weforge-forge default-branch` runs with the rig's repository as `--repo`, since the
delivery worktree is made from its result; every later forge operation here
runs with the delivery worktree as `--repo`. Delivery is autonomous after the
preflight policy passes. Do not ask for the operator's word.

Read `final_report={{final_report}}`, the calling workflow's metadata, and the
implementation convoy's ordered items. Read `weforge.publish.slug` from the
helper root; it is the delivered change part's slug label, verified by
preflight. Missing or ambiguous slug evidence blocks publication.
The qualified `one-proposal` value is `assemble`:

1. Ask `weforge-forge default-branch` for `branch` and `head`, with the rig's
   repository, its checkout at `<rig>`, as `--repo`. The adapter fetches the
   canonical default-branch commit into that repository. Make a fresh Git
   worktree of the rig's repository from the returned `head`, on a new
   delivery branch `publish-<helper root id>`, at
   `<rig>/worktrees/publish-<helper root id>` under the rig's `worktrees`
   link. Record the rig's repository as `weforge.publish.repository`, the
   branch as `weforge.publish.branch`, and this base commit as
   `weforge.publish.base`; use the base for the proposal.
2. Read the final report's `trace.upstream` entries whose `path` is
   `git:<sha>`. Identify each item's own commits from that trace and its item
   evidence, preserving the convoy's item order and the order within each item.
   Cherry-pick each own commit once, without replaying the ancestor history of
   an item's head. When an item's source anchor records
   `weforge.worktree.base`, its own commits are those its traced commits hold
   beyond that base (`git rev-list --reverse <base>..<traced head>`), since a
   blocked item's worktree starts at its blocker's head. An item without that
   record is assembled from its traced commits alone, as before.
   Never assume `gc.result_commit` exists for every item.
   Ambiguous ownership, missing objects, conflicts, or a missing item are
   blockers: record failure instead of guessing or repairing the history.
3. A future `one-proposal=same-session` path would use the drain's shared
   worktree head. The pilot did not qualify that path: it made no worktree and
   implemented nothing. Use `assemble` here.
4. Check that finalization and review remain valid for the assembled tree.
   Do not accept a failed drain merely because its repair was self-reviewed.
   Inspect the final diff for only the intended change, then run the project's
   `AGENTS.md` `Checks:` commands on this final tree. Record commands and
   results on the helper root, with `weforge.publish.worktree`,
   `weforge.publish.base`, and `weforge.publish.tested_commit` naming the
   worktree, base, and full head.
   A failed check or content needing a new review fails this step without publication.
5. Write a sanitized title and body from the final report. Name the change by
   its part's slug label from `weforge.publish.slug`, with tests, remaining
   risk, and rollback notes where relevant. Include that slug in the title (for example, `<slug>: <summary>`);
   keep planning-store identifiers out of public text. Run
   `weforge-forge propose --head <full-head> --base <base-head> --title <title>
   --body-file <body-file>` with the delivery worktree as `--repo`. The body
   argument is a real file path; quote all arguments safely.

Record the returned `id` and `revision` on the helper workflow root as
`weforge.forge.propose.id` and `weforge.forge.propose.revision`, and record the
rig's repository, assembly worktree, delivery branch and tested commit for
`open-pr`. If an id is already recorded, use `weforge-forge state` to reconcile it and
reuse the same proposal when its head matches the tested assembly; do not
create a duplicate or silently update a different revision. Any refusal or
error fails the iteration with its reason.
Proposing alone is not terminal publication: only the merged check can certify
`gc.build.publish_status=published` and `gc.build.publish_action=push_pr`.

The pack's `do-work` starts a blocked item's worktree at its blocker's head, so
that item's head holds its blockers' commits; take only its own. This helper
does not bless a finalization that passed over a failed drain.
