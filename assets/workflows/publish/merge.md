This is `publish` step `open-pr`, which merges the delivered feature, or ends
the build at its reviewed proposal where its owner merges. Read the
helper root's `weforge.forge.propose.id`, `weforge.publish.tested_commit`,
`weforge.publish.repository`, `weforge.publish.worktree`,
`weforge.publish.caller_root`, `weforge.publish.part`, and
`weforge.publish.slug`. The slug is the delivered feature part's label verified
by preflight; public text uses that slug, never a fixed feature name or a bead
ID. The merge waits for the operator unless the city's `[autonomy]` sets
`merge = "factory"`; `weforge-forge merge` reads that line itself and refuses
without it.

Use the `weforge-forge` command for every forge operation and set
`--repo` to the rig's repository, `weforge.publish.repository`, which the
exec check reads too. The delivery worktree shares that repository's objects and
remotes, and the build pointer's `close build` removes it after this step, so
a recovered session must still read the forge's state from the rig's
repository. A missing `weforge.publish.repository` is missing evidence: use the park
handler without a forge operation. Run the project's checks in the
delivery worktree, which holds the exact final tree.

## Recover before considering a merge

Where the helper root records `gc.build.publish_reason=proposed`, the build has
already ended at its proposal: leave the helper root's records as they are, run
no merge, and close this iteration with success. The exec check reads the
proposal and the city's line itself.

Otherwise read `weforge.forge.merge.attempted` on the helper root before doing any merge
work. Once recorded, this marker is never cleared or reset. Its presence
means a merge may already have run, including when no result was recorded.
Read `weforge-forge state <id> --wait`, given at least 360 seconds as a
command, before deciding whether another attempt is eligible:

- If it confirms `merged` with a nonempty `merged_commit`, use that confirmed
  merge in the success path below. Neither its head nor its `ci` is read: the
  forge says whether a proposal merged, and an owner may merge it by hand, at
  any head, in any city.
- An open proposal whose current revision's head is
  `weforge.publish.tested_commit` may be merged once more only when the helper
  root's `weforge.publish.resumed_at` is newer than
  `weforge.forge.merge.attempted_at`. Require valid UTC timestamps and all
  checks, review and CI conditions below. A missing or invalid timestamp
  does not authorize a retry. Record the new attempt's time before merging:
  one attempt per resume replaces one attempt ever.
- An open proposal whose head is not the tested commit is a park. Every other
  state, including
  a state error, an archived proposal, missing evidence, no newer resume, or
  pending/failed CI, uses the park handler below. Keep every earlier refusal
  and attempt record. Do not retry within the same resume, even when the
  earlier session might have died before executing the merge.

If no attempt marker is present, read `weforge-forge state <id> --wait`, given
at least 360 seconds as a command. If it confirms `merged` with a nonempty
`merged_commit`, go directly to the success path without another merge; neither
the merged proposal's head nor its `ci` is read. Otherwise confirm
that the proposal still names the tested head and CI is `pass` or `none`.
Missing proposal evidence, changed content, a mismatched head, pending or
failed CI, or a state error goes to the park handler.
Checks from the project's `AGENTS.md` `Checks:` line must pass on the exact
final tree; if it changed since `push`, run them again and require current
review before proceeding. Run each in the foreground and keep your turn
until it ends, as your role's rule on waiting says: start a check that may
outlast your command tool's limit detached from the first, not after a timeout,
and wait for it in bounded foreground calls, never at your prompt, since a
claimed worker quiet at its prompt for 90 seconds is drained and its check ends
with it. A failed check or missing approval also uses the park handler.

## Record the attempt before each eligible merge

For an eligible proposal, initially or after a newer explicit resume, persist
`weforge.forge.merge.attempted=true` and
`weforge.forge.merge.attempted_at=<UTC>` on the helper workflow root before
running `weforge-forge merge <id> --head <tested commit>`. Use the current UTC time, at least as new
as the resume timestamp, so the same resume cannot authorize another attempt.
Read the root back to confirm both records were saved; if the write or
readback fails, do not run the merge and use the park handler. The marker and
all later merge records belong on the helper root, not just this iteration.
Never clear the marker on an error or refusal.

Run `weforge-forge merge <id> --head <tested commit>` once and inspect its
exit status:

- On exit 3, read the JSON `refused` reason and record
  `weforge.forge.merge.refused=<reason>`. Every reason but `operator-merge`,
  which the next item takes, uses the park handler: `ci-pending`, `ci-failed`,
  `head-moved` and `blocked` among them. Record the `message` that comes with
  `blocked` beside it.
- A refusal `outbound-check` says that the project's check refused what was to
  be sent: park, send nothing reworded to find what passes, and say in the
  mail that the Mayor takes it to the project's owner. An error that names the
  sender or the check is the host's to mend.
- A refusal `operator-merge` says that the city does not let the factory merge.
  On a Radicle project, the default where the delivery worktree's
  `.weforge/config.toml` names no forge, it is the one refusal that does not
  park: the reviewed proposal waits for its owner, and waiting is not a failure.
  Take [End the build at its proposal](#end-the-build-at-its-proposal). Where
  that file names `github` the wait is not built yet, since the GitHub adapter
  has no `reviews` or `comments`, so the refusal takes the park handler as every
  other does, and keeps `weforge.forge.merge.refused=operator-merge` on the
  helper root. Its mail's subject says that the proposal of `<slug>` waits for
  the operator's merge, with the proposal in the body. After the operator's
  merge, a resume finds the merged proposal through the recovery path above, as
  for any merge.
- On exit 1, any other nonzero exit, invalid output, or a missing
  `merged_commit`, record the error and use the park handler.
  This includes a merge the forge could not confirm.
- On exit 0 with a merged commit, confirm with `weforge-forge state <id>` that status
  is `merged`, its commit agrees and its head is the tested head; `ci` is no
  longer read. A state error or any unconfirmed result uses the park handler.
  Do not run the merge again to obtain confirmation. Record the result's
  `announced` as `weforge.forge.merge.announced`.

## End the build at its proposal

In one `gc bd update` of the helper workflow root, so that no reader finds half
of it, record `weforge.forge.merge.refused=operator-merge`,
`gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
`gc.build.publish_reason=proposed`,
`gc.build.publish_recorded_at=<UTC timestamp>` and
`gc.build.publish_artifact_path=<publish result artifact path>`, and record the
same on the iteration. Write the publish result under the workflow artifact
root, including the proposal, the tested commit, the check evidence and that
the proposal waits for the operator's merge, for the waiting build pointer.

Then close this iteration with success. Set no step `blocked`, count no park and
send no mail: the wake reports a waiting proposal once, from the root that
closes. The exec check passes this end only where the city's `weforge.toml`
sets no `merge = "factory"`, the proposal reads open at the tested commit with
`ci` `pass` or `none`, and a review that counts accepts that commit.

## Every terminal failure parks and notifies once

All terminal failures above use this handler: record
`gc.build.publish_status=parked`, `gc.build.publish_action=failed`, and
`gc.build.publish_reason=<reason>` on the helper root. Preserve every refusal,
error, proposal record and attempt marker. Set this iteration's failure class,
increment its previous park count (absent means zero), and use the Decisions'
command form on the claimed iteration itself:

```sh
gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" \
  --set-metadata 'gc.work_outcome=blocked' \
  --set-metadata "gc.failure_reason=<class>: <first line of the error>" \
  --set-metadata "weforge.park.count=<n>"
```

While parking, never close this iteration or the helper root; never write
`gc.outcome=fail` on the iteration and never write `gc.outcome` while parking.
The blocked iteration holds its scope check, `open-pr` gate and helper
finalizer. It spends no failed attempt of the gate whose `max_attempts = 1`;
the waiting build pointer keeps waiting for the helper's terminal outcome.

Send one
`gc mail send mayor --notify --dedup weforge.publish.parked:<helper root id>:<resumed_at, or none>`
with the slug in the subject and the rig, task title, step, proposal (or that
none was recorded), reason and resume route in the body. For `blocked`, say
that the repository's rules hold the merge, and that once its owner has merged,
a resume of this step finds the merge and finishes the part. Substitute the
helper root's `weforge.publish.resumed_at` or `none` and quote the entire dedup key.
After successful mail, retain `weforge.forge.merge.refusal_mail_sent=true` on
the helper root as notification evidence for the waiting pointer. Do not use
that older marker to suppress another resume's deduplicated mail. Keep bead IDs
out of public text. This handler covers pre-merge checks, recovery without a
confirmed merge, refused/error exits and unconfirmed success. Stop after the
park and notification, preserving the unmerged worktree.

The Mayor reads forge state and records `weforge.publish.resumed_at=<UTC>` on
the helper root. A transient refusal resumes `open-pr` alone with one update
of this iteration: status open, assignee cleared, `gc.work_outcome` and
`gc.failure_reason` unset. For a moved target or changed tree, resume `push`
then `open-pr`: reopen a previously passing `push` with `gc bd reopen`, let it
rebuild, check and update the same proposal and close passing, then resume
this iteration. Do not force, rebase or create a second helper or proposal.

## Record confirmed success

After a confirmed merge, including one found during recovery, record
`weforge.forge.merge.merged_commit=<commit>`,
`gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
`gc.build.publish_recorded_at=<UTC timestamp>`,
`gc.build.publish_artifact_path=<publish result artifact path>`, and
`gc.build.publish_reason=merged` on the helper root and iteration. Write the
publish result under the workflow artifact root, including proposal, merged
commit, check evidence, and remote status, for the waiting build pointer.
A merge advances the target, and its `announced` says whether the forge took
the write. When
`weforge.forge.merge.announced` is `false`, or absent because the merge was
found during recovery, the merge still stands: record that the forge may not
yet carry it for the briefing, and treat it as no failure.

This step confirms and records the merge and does nothing more with it: the
build pointer's `close build` closes the build. Do not close the feature epic or
input convoy here.

Close this iteration with success only after recording the evidence. The exec
check `assets/scripts/checks/merged.sh` independently reads the helper root and
requires a recorded proposal and tested commit, and either the proposal merged
with a nonempty merged commit, whatever head it merged at, or the end at
`proposed` as above. Its
`max_attempts = 1` makes a failed gate terminal; an agent's claimed success alone
cannot close the step as passing.
