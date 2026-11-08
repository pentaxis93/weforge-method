This is `publish` step `open-pr`, which merges the delivered change. Read the
helper root's `weforge.forge.propose.id`, `weforge.publish.tested_commit`,
`weforge.publish.repository`, `weforge.publish.worktree`,
`weforge.publish.branch`, `weforge.publish.caller_root`,
`weforge.publish.part`, and `weforge.publish.slug`. The slug is the delivered change part's label verified
by preflight; public text uses that slug, never a fixed change name or a bead
ID. Delivery runs without waiting for the operator's word.

Use the `weforge-forge` command for every forge operation and set
`--repo` to the rig's repository, `weforge.publish.repository`, which the
exec check reads too. The delivery worktree shares that repository's objects and
remotes, and this step removes it after a confirmed merge, so a recovered
session must still read the forge's state from the rig's repository. A
missing `weforge.publish.repository` is missing evidence: use the terminal
failure handler without a forge operation. Run the project's checks in the
delivery worktree, which holds the exact final tree.

## Recover before considering a merge

Read `weforge.forge.merge.attempted` on the helper root before doing any merge
work. Once recorded, this marker must never be cleared or reset. Its presence
means a merge may already have run, including when no result was recorded.
A recovered session must never run `weforge-forge merge` again when this marker is set.
Instead, read `weforge-forge state <id>` only:

- If it confirms `merged`, a nonempty `merged_commit`, the tested proposal head,
  and CI `pass` or `none`, use that confirmed merge in the success path below.
- Otherwise, including a state error, an open/archived proposal, missing
  evidence, or pending/failed CI, use the terminal failure handler below. Keep
  any earlier refusal or error as evidence. Do not attempt another merge even
  when the earlier session might have died before executing it.

If no attempt marker is present, confirm with `weforge-forge state <id>` that the
proposal still names the tested head and CI is `pass` or `none`. A matching
already merged proposal goes directly to the success path without another
merge. Missing proposal evidence, changed content, a mismatched head, pending
or failed CI, or a state error goes to the terminal failure handler.
Checks from the project's `AGENTS.md` `Checks:` line must pass on the exact
final tree; if it changed since `push`, run them again and require current
review before proceeding. A failed check or missing approval also uses the
terminal failure handler.

## Record the attempt before the single merge

For an eligible proposal with no previous attempt, persist
`weforge.forge.merge.attempted=true` on the helper workflow root before running
`weforge-forge merge <id>`. Read the root back to confirm the marker was saved; if the
write or readback fails, do not run the merge and use the failure handler.
The marker and all later merge records belong on the helper root, not just
this iteration. Never clear the marker on an error or refusal.

Run `weforge-forge merge <id>` once and inspect its exit status:

- On exit 3, read the JSON `refused` reason, record
  `weforge.forge.merge.refused=<reason>`, and use the terminal failure handler.
- On exit 1, any other nonzero exit, invalid output, or a missing
  `merged_commit`, record the error and use the terminal failure handler.
  This includes a successful push whose merge the forge could not confirm.
- On exit 0 with a merged commit, confirm with `weforge-forge state <id>` that status
  is `merged`, its commit agrees, its head is the tested head, and CI is `pass`
  or `none`. A state error or any unconfirmed result uses the failure handler.
  Do not run the merge again to obtain confirmation. Record the result's
  `announced` as `weforge.forge.merge.announced`.

## Every terminal failure notifies once

All terminal failures above use this handler before the iteration closes:
record `gc.build.publish_status=failed`, `gc.build.publish_action=failed`,
`gc.build.publish_reason=<reason>`, and `gc.outcome=fail` on the helper root
and iteration. Preserve any recorded refusal and attempt marker. Inspect
`weforge.forge.merge.refusal_mail_sent` on the helper root. If it is not `true`,
send exactly one `gc mail send mayor --notify` with the delivered change's slug in the
subject and the proposal and failure reason in the body, then record
`weforge.forge.merge.refusal_mail_sent=true` on the helper root. If no proposal
was recorded, say so; keep bead IDs out of the mail. If the marker is already
`true`, send no second mail. This handler applies equally to pre-merge checks,
recovery without a confirmed merge, refused/error exits, and unconfirmed success.

Close the iteration failed and leave the step parked. Stop without another
proposal or push, rebase, force, or merge retry. Even `target-moved` needs a
separate future resolution. The waiting build pointer checks the same mail
marker and notifies only when a terminal helper failure has not been mailed,
including an exec-gate failure after this prompt completed.

## Record confirmed success

After a confirmed merge, including one found during recovery, record
`weforge.forge.merge.merged_commit=<commit>`,
`gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
`gc.build.publish_recorded_at=<UTC timestamp>`,
`gc.build.publish_artifact_path=<publish result artifact path>`, and
`gc.build.publish_reason=merged` on the helper root and iteration. Write the
publish result under the workflow artifact root, including proposal, merged
commit, check evidence, and remote status, for the waiting build pointer.
`weforge-forge merge` announces the merge to the forge's seeds. When
`weforge.forge.merge.announced` is `false`, or absent because the merge was
found during recovery, the merge still stands: record that the seeds may not
yet carry it for the briefing, and treat it as no failure.

Check the repository part's descendants for any task whose status is not closed,
including blocked, deferred, or claimed tasks. Only when none remains, close the
part with reason `Merged as <commit>` using the confirmed merged commit; leave
it open otherwise. On recovery, keep an already closed part closed. Do not close
the change epic or input convoy here.

After recording confirmed merge evidence, leave the delivery worktree, then
remove it and its delivery branch from the rig's repository: the worktree
`weforge.publish.worktree`, `<rig>/worktrees/publish-<helper root id>`, and
the branch `weforge.publish.branch`, `publish-<helper root id>`. Remove the
worktree with ordinary `git worktree remove`, never forced. Delete the branch
only while its tip is the tested commit, so that nothing beyond the merged
work is lost; then use `git branch -D`, since the rig's local default branch
does not advance and the merged-only `git branch -d` may refuse. A branch
whose tip differs stays, recorded for the briefing. Never delete another
worktree or branch. On recovery, already absent resources need no cleanup.
Preserve an unmerged worktree for investigation. If cleanup fails, record it
for the briefing.

Close this iteration with success only after recording the evidence. The exec
check `assets/scripts/checks/merged.sh` independently reads the helper root and
requires a merged proposal whose head equals the recorded tested commit, a
nonempty merged commit, and `pass` or `none` CI. Its
`max_attempts = 1` makes a failed gate terminal; an agent's claimed success alone
cannot close the step as passing.
