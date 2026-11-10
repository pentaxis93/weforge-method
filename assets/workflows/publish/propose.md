This is `publish` step `push`, which proposes the delivered change using the forge
contract. Use the `weforge-forge` command for every forge operation.
`weforge-forge default-branch` runs with the rig's repository as `--repo`, since the
delivery worktree is made from its result; every later forge operation here
runs with the delivery worktree as `--repo`. Delivery is autonomous after the
preflight policy passes. Do not ask for the operator's word.

Read `final_report={{final_report}}`, the calling workflow's metadata, and the
implementation convoy's ordered items. Read `weforge.publish.slug` from the
helper root; it is the delivered change part's slug label, verified by
preflight. Missing or ambiguous slug evidence uses the park handler below.
The qualified `one-proposal` value is `assemble`:

1. Ask `weforge-forge default-branch` for `branch` and `head`, with the rig's
   repository, its checkout at `<rig>`, as `--repo`. The adapter fetches the
   canonical default-branch commit into that repository. Record the rig's
   repository as `weforge.publish.repository`. If `weforge.forge.propose.id`
   is already recorded, reconcile `weforge-forge state <id>` from that
   repository before assembly. Preserve the existing proposal id, base,
   revision, tested commit and item-commit record for the comparison below.
   A state error or an archived proposal is a park. The state supplies neither
   `revision` nor `base`: it returns `status`, `head`, `merged_commit` and `ci`.
   The propose result's `revision` is the submitted head SHA, so use
   `state.head` as the proposal revision head. For an open proposal:
   - If `state.head` equals the saved `weforge.forge.propose.revision`, the
     known proposal may be reused or updated after the comparisons below.
     A failed update may leave this at the old head while the checked assembly
     is newer; resume that update rather than creating a new proposal.
   - If `state.head` equals the saved `weforge.publish.tested_commit`, an
     update may have succeeded before its result was recorded. Require that the
     preserved assembly's worktree is clean and its HEAD is that tested commit,
     the saved base is an ancestor of that commit, and the saved successful
     check and review evidence names that base, tested commit and item-commit list.
     Then record `state.head` as `weforge.forge.propose.revision` on the helper
     root without another propose call. Missing or inconsistent evidence parks.
   - Any other head is a park; never overwrite another revision without its
     approval.
   For local-base decisions, compare the saved `weforge.publish.base` with the
   default-branch `head`; use the preserved assembly, base and check records,
   not an unavailable forge-state base. Continue through the item comparison
   and checks below even after reconciling an unrecorded update result.
   A confirmed merged proposal at the tested head needs no new assembly or
   proposal: leave it for `open-pr` to confirm and record success.
2. For each convoy item in order, resolve its source anchor and read `work_dir`,
   `weforge.worktree.base` and `weforge.worktree.stacked_on`, stamped by the
   pack's `prepare-worktree`. The item's own commits are
   `git -C <work_dir> rev-list --reverse <base>..HEAD`, in that order.
   Validate before assembling:
   - A missing record, empty work_dir or empty base is
     `worktree_record_missing`; an explicitly empty stacked_on is valid for
     an item without a blocker, but an absent stacked_on is a missing record.
   - A missing worktree, an unreadable HEAD, or a worktree whose
     `git rev-parse --path-format=absolute --git-common-dir` (run with
     `git -C <work_dir>`) differs from the rig repository's is `worktree_missing`.
   - Require `git -C <work_dir> merge-base --is-ancestor <base> HEAD` to succeed;
     otherwise the failure is `base_not_ancestor`.
   - An empty range, including base equal to HEAD, is `empty_range`.
   - When `weforge.worktree.stacked_on` names an anchor, read that anchor's
     work_dir and HEAD, validating its worktree in the same repository too.
     Require this item's base to equal that HEAD; a difference is
     `stack_mismatch`. Missing records or worktrees retain the classes above.
   Set `gc.failure_class` to the applicable reason and use the park handler
   for every failure. Never assume `gc.result_commit` exists for every item.
   Trace entries are no longer read for commits. When the final report carries
   `git:<sha>` entries, each must be among the commits found; a disagreement
   is `trace_disagrees` and parks this step. Keep an ordered list of each
   item's commits for comparison with the recorded assembly's
   `weforge.publish.item_commits` on the helper root.
3. A moved target (the recorded proposal base no longer equals the forge's
   head) or a changed tree (step 2's ordered item commits differ from the
   recorded assembly's list) requires fresh assembly. Missing assembly
   evidence also requires rebuilding; never infer the commits from traces.
   With an existing open proposal and unchanged base, commits, revision and
   tested head, reuse the recorded assembly only if its worktree is clean
   and still at that tested commit; otherwise rebuild it.
   For a new or rebuilt assembly, make a fresh Git worktree of the rig's
   repository from the returned `head`, on a new delivery branch
   `publish-<helper root id>`, at `<rig>/worktrees/publish-<helper root id>`
   under the rig's `worktrees` link. If a previous assembly occupies those
   names, preserve it by moving its worktree and renaming its branch to
   unused timestamp-suffixed names first; never reset or discard its work.
   Record retained resources for the briefing. Record the current worktree as
   `weforge.publish.worktree`, the branch as `weforge.publish.branch`, and
   this base commit as `weforge.publish.base`. Cherry-pick each own commit
   once, in convoy order and each item's commit order, skipping a commit
   already taken; never replay an item's ancestor history. Missing objects,
   conflicts, ambiguous ownership or a missing item park with their reason;
   do not guess or repair the history. Record the ordered item-commit list
   as `weforge.publish.item_commits` with the completed assembly's tested
   commit, so a later `push` can detect changed inputs.
   A future `one-proposal=same-session` path would use the drain's shared
   worktree head. The pilot did not qualify that path: it made no worktree and
   implemented nothing. Use `assemble` here.
4. Check that finalization and review remain valid for the assembled tree.
   Do not accept a failed drain merely because its repair was self-reviewed.
   Inspect the final diff for only the intended change, then run the project's
   `AGENTS.md` `Checks:` commands on this final tree, including every rebuilt
   assembly. Record commands and results on the helper root, with
   `weforge.publish.worktree`, `weforge.publish.base`, and
   `weforge.publish.tested_commit` naming the worktree, base, and full head.
   A failed check or content needing a new review parks without publication.
5. Write a sanitized title and body from the final report. Name the change by
   its part's slug label from `weforge.publish.slug`, with tests, remaining
   risk, and rollback notes where relevant. Include that slug in the title
   (for example, `<slug>: <summary>`); keep planning-store identifiers out of
   public text. With no recorded proposal, run
   `weforge-forge propose --head <full-head> --base <base-head> --title <title>
   --body-file <body-file>` with the delivery worktree as `--repo`. With an
   existing proposal that needs updating after fresh assembly, use
   `weforge-forge propose --id <id>` with the same head, base, title and
   body-file arguments, updating that same proposal, never a second proposal.
   Reconcile and reuse an unchanged proposal; do not create a duplicate.
   The body argument is a real file path; quote all arguments safely.

Record the returned `id` and `revision` on the helper workflow root as
`weforge.forge.propose.id` and `weforge.forge.propose.revision`, and record the
rig's repository, assembly worktree, delivery branch, new base, ordered item
commits and tested commit for `open-pr`. Proposing alone is not terminal
publication: only the merged check can certify
`gc.build.publish_status=published` and `gc.build.publish_action=push_pr`.

## Every refusal or error parks this step

On any refusal or error above, record `gc.build.publish_status=parked`,
`gc.build.publish_action=failed`, and `gc.build.publish_reason=<reason>` on
the helper root. Preserve every proposal, refusal, attempt marker and error
record. Record the failure class on this step; increment its previous park
count (absent means zero) and use the Decisions' command form:

```sh
gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" \
  --set-metadata 'gc.work_outcome=blocked' \
  --set-metadata "gc.failure_reason=<class>: <first line of the error>" \
  --set-metadata "weforge.park.count=<n>"
```

This holds `push` itself: never write `gc.outcome=fail` on it, never write
`gc.outcome` while parking, and never close the step or helper root. Preserve
its worktree for investigation. Send one
`gc mail send mayor --notify --dedup weforge.publish.parked:<helper root id>:<resumed_at, or none>`
with the slug in the subject and the rig, task title, step, proposal (or that
none was recorded), reason and resume route in the body. Substitute the
helper root's `weforge.publish.resumed_at` or `none` into the dedup key and
quote the complete key. After successful mail, retain
`weforge.forge.merge.refusal_mail_sent=true` on the helper root as evidence;
that older marker does not suppress a new resume's deduplicated notification.
Keep bead IDs out of public text. Stop after the park and notification.

The Mayor records `weforge.publish.resumed_at=<UTC>` on the helper root before
resuming. A transient merge refusal resumes `open-pr` alone; a moved target
or changed tree resumes `push` then `open-pr`, leaving `push` to close passing
before resuming the parked merge iteration. Reopen a previously passing `push`
with `gc bd reopen`; resume a blocked step with one update setting status
open, clearing the assignee and unsetting `gc.work_outcome` and
`gc.failure_reason`. A transient error in this `push` resumes this step first.
The parked step and its gate stay open, so the helper serves the same build
throughout and the waiting build pointer sees no terminal outcome.

The pack's `do-work` starts a blocked item's worktree at its blocker's head, so
that item's head holds its blockers' commits; take only its own. This helper
does not bless a finalization that passed over a failed drain.
