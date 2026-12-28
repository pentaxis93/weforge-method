This is `publish` step `push`, which proposes the delivered feature using the forge
contract. Use the `weforge-forge` command for every forge operation.
`weforge-forge default-branch` runs with the rig's repository as `--repo`, since
the rebase target is its result; every later forge operation here
runs with the delivery worktree as `--repo`. Proposing follows the
preflight policy's pass; the merge after it waits for the operator unless the
city's `[autonomy]` sets `merge = "factory"`.

Read `final_report={{final_report}}`, the calling workflow's metadata, and the
implementation convoy's ordered items. Read `weforge.publish.slug` from the
helper root; it is the delivered feature part's slug label, verified by
preflight. Missing or ambiguous slug evidence uses the park handler below.
Read the helper root's `weforge.publish.evidence_path`; an absent, empty or
unreadable evidence path is `evidence_missing` and uses the park handler below.
Require the recorded absolute path outside the checkout and delivery worktree,
under `<city>/.gc/runtime/packs/weforge-method/evidence/`, the pack's evidence
directory, where `write-evidence` writes it.
Run `weforge-evidence-check <evidence_path> --city <city>` before the delivery
worktree is made and before proposing, including on resume; any failure parks
without publication.
Hash the checked file as SHA-256. Compare this evidence hash with the saved
`weforge.publish.evidence_hash`; changed or missing evidence also requires a
rebuilt delivery worktree. A stored hash never substitutes for checking the
current file.

1. Ask `weforge-forge default-branch` for `branch` and `head`, with the rig's
   repository, its checkout at `<rig>`, as `--repo`. The adapter fetches the
   canonical default-branch commit into that repository. Record the rig's
   repository as `weforge.publish.repository`. If `weforge.forge.propose.id`
   is already recorded, reconcile `weforge-forge state <id>` from that
   repository before building. Preserve the existing proposal id, base,
   revision, tested commit and source head for the comparison below.
   A state error or an archived proposal is a park. The state supplies no
   `revision`. The propose result's `revision` is the submitted head SHA, so use
   `state.head` as the proposal revision head. For an open proposal:
   - If `state.head` equals the saved `weforge.forge.propose.revision`, the
     known proposal may be reused or updated after the comparisons below.
     A failed update may leave this at the old head while the checked delivery
     is newer; resume that update rather than creating a new proposal.
   - If `state.head` equals the saved `weforge.publish.tested_commit`, an
     update may have succeeded before its result was recorded. Require that the
     recorded delivery worktree is clean and its HEAD is that tested commit,
     the saved base is an ancestor of that commit, and the saved successful
     check and review evidence names that base and tested commit, and the
     current checked evidence hash equals the saved
     `weforge.publish.evidence_hash`.
     Then record `state.head` as `weforge.forge.propose.revision` on the helper
     root without another propose call. Missing or inconsistent evidence parks.
   - Any other head is a park; never overwrite another revision without its
     approval.
   For local-base decisions, compare the saved `weforge.publish.base` with the
   default-branch `head`; use the recorded delivery worktree, base and check
   records, not the state's `base`. Continue through the chain
   check and the checks below even after reconciling an unrecorded update
   result.
   A confirmed merged proposal at the tested head needs no new delivery
   worktree or proposal: leave it for `open-pr` to confirm and record success.
2. For each convoy item in order, check the chain from the items' records:
   resolve its source anchor and read `work_dir`, `weforge.worktree.base` and
   `weforge.worktree.stacked_on`, stamped by the pack's `prepare-worktree`.
   Validate before making anything:
   - A missing record, empty work_dir or empty base is
     `worktree_record_missing`; an explicitly empty stacked_on is valid for
     the first item, and an absent stacked_on is a missing record.
   - A missing worktree, an unreadable HEAD, or a worktree whose
     `git rev-parse --path-format=absolute --git-common-dir` (run with
     `git -C <work_dir>`) differs from the rig repository's is `worktree_missing`:
     every `work_dir` is a worktree of the rig's repository.
   - Require `git -C <work_dir> merge-base --is-ancestor <base> HEAD` to succeed;
     otherwise the failure is `base_not_ancestor`.
   - The item's own commits are `git -C <work_dir> rev-list --reverse <base>..HEAD`.
     An empty range, including base equal to HEAD, is `empty_range`: the last
     head holds at least one commit for each item.
   - In the chain, each later item's `weforge.worktree.base` is the head of the
     item before it: the HEAD of the previous item's worktree in convoy order. A base that
     differs from that head is `stack_mismatch`.
   - The first item's `stacked_on` is empty, and each later item's
     `stacked_on` names that previous item's source anchor; any other value,
     including an empty `stacked_on` on a later item or a non-empty one on the
     first item, is `stack_mismatch`. Missing records or worktrees retain the
     classes above.
   - The last item's HEAD descends from the first item's base, by
     `git merge-base --is-ancestor`; otherwise the failure is `base_not_ancestor`.
   Set `gc.failure_class` to the applicable reason and use the park handler
   for every failure. Never assume `gc.result_commit` exists for every item.
   Trace entries are no longer read for commits. When the final report carries
   `git:<sha>` entries, each must be among the commits found in the items' ranges; a
   disagreement is `trace_disagrees` and parks this step. The first item's base
   is where the chain starts, and the last item's HEAD is the head to propose.
3. A moved target (the saved `weforge.publish.base` no longer equals the
   forge's default-branch `head`), changed evidence hash, or a changed tree
   (the last item's HEAD differs from the saved `weforge.publish.source_head`)
   requires a rebuilt delivery worktree. With an existing open proposal and
   unchanged base, evidence hash, revision, tested head and source head, reuse
   the recorded delivery worktree only if it is clean and still at that tested
   commit; otherwise rebuild it.
   For a new or rebuilt delivery worktree, make a fresh Git worktree of the
   rig's repository, detached at the last item's head, with no branch, at
   `<rig>/worktrees/publish-<helper root id>` under the rig's `worktrees`
   link, and record it as `weforge.publish.worktree`. Lock it to the part in
   the act that makes it, `git worktree add --lock --reason "piece <part>"
   --detach`, with `weforge.publish.part`. Before making it,
   remove any worktree of the rig's repository already at that path with `git
   worktree remove --force --force` from the rig's repository, whether it is the
   recorded one of a rebuild or one an earlier `push` made and did not record.
   The old worktree is never renamed or kept, since the items' worktrees hold
   the work and stay the source a rebuild starts from. Record the last item's HEAD as
   `weforge.publish.source_head` and the first item's base as
   `weforge.publish.base`, and in the same write unset
   `weforge.publish.tested_commit`, which belonged to the delivery this one
   replaces.
   Only when the forge's default branch is no longer the first item's base,
   rebase inside the delivery worktree onto the returned `head`:
   `git rebase --onto <new head> <first base>`, and record the new head as
   `weforge.publish.base`. No item's worktree is rewritten. A conflict parks
   with its reason, after `git rebase --abort`; do not guess or repair the
   history.
   Then commit the file at
   `weforge.publish.evidence_path` as the proposal's last commit, with subject
   `Record <slug>'s evidence`. Its path is
   `docs/evidence/<YYYY-MM>-<slug>.md`. Use the month of the build's sling in
   UTC: read the calling build root named by `weforge.publish.caller_root`
   and convert its `created_at` timestamp to UTC, never the helper's start or
   the current month. Missing or unreadable sling time uses the park handler.
   Require the slug to be one safe filename component. If the path exists on
   the delivery base, choose the least `<YYYY-MM>-<slug>-<k>.md`, k ≥ 2, absent
   from that base. Check the delivery base, not an earlier delivery containing
   this build's own evidence commit. Refuse to overwrite any differing file
   introduced by an item. Before committing it, run
   `weforge-evidence-check <evidence_path> --city <city> --tree <delivery worktree>`,
   which also reports each relative link that does not resolve from the
   delivery worktree's `docs/evidence/`; on a report, set `gc.failure_class`
   to `evidence_link_missing` and park, so the Mayor can name those files as
   text in the evidence and resume. Copy the checked text byte for byte; stage only this
   path and commit it after the last item's commit and before the final-tree checks.
   Record the evidence hash as `weforge.publish.evidence_hash` with the
   completed delivery's tested commit. A moved target or changed evidence
   rebuilds this last commit from the checked file in a rebuilt delivery
   worktree, selecting the path again against the new delivery base. Never
   reuse the old evidence commit or add a second copy to an unchanged
   delivery. Before proposing, require the evidence hash and the delivery's
   evidence file to match the checked input; a change during the build parks
   for a fresh run.
4. Check that finalization and review remain valid for the delivered tree.
   Do not accept a failed drain merely because its repair was self-reviewed.
   Inspect the final diff for only the intended change, then run the project's
   `AGENTS.md` `Checks:` commands in the delivery worktree, on this final tree,
   including every rebuilt delivery. Run each in the foreground and keep your
   turn until it ends, as your role's rule on waiting says: start a check that
   may outlast your command tool's limit detached from the first, not after a
   timeout, and wait for it in bounded foreground calls, never at your prompt,
   since a claimed worker quiet at its prompt for 90 seconds is drained and its
   check ends with it. Record commands and results on the helper
   root, with `weforge.publish.worktree`, `weforge.publish.base`, and
   `weforge.publish.tested_commit` naming the worktree, base, and full head.
   A failed check or content needing a new review parks without publication.
   Then, where `github-mirrors` is on `PATH`, scan the same final tree for
   secrets before it can merge, on every run of this step, whether its delivery
   worktree was assembled, rebuilt or reused:
   `github-mirrors scan --worktree <weforge.publish.worktree> --base
   <weforge.publish.base> --head <weforge.publish.tested_commit>`. Record the
   command, its exit status and its output, which names locations only, beside
   the checks' with the tested commit.
   Exit 0 passes: the range is clean, or the repository is not mirrored.
   Exit 10 parks without publication, as `scan_finding`: a finding is a
   secret, which must not merge, or a false positive, whose allowance must
   land in the scanner's configuration first. Any other exit parks without
   publication as a scanner failure, `scan_failed`. Where `github-mirrors` is
   not on `PATH`, record the scan as skipped.
5. Write a sanitized title and body from the final report. Name the feature by
   its part's slug label from `weforge.publish.slug`, with tests, remaining
   risk, and rollback notes where relevant. Include that slug in the title
   (for example, `<slug>: <summary>`); keep planning-store identifiers out of
   public text. Give the body a paragraph that says who reviewed the build and
   with what result, from the report's review. Write both in ASCII, with no
   double quote or backslash:
   `weforge-forge propose` folds a double quote to `'`, a backslash to `/`,
   and any other character git would quote to its ASCII form or `?`. Every
   proposal, new or updated, passes `--branch <slug>`, the slug from
   `weforge.publish.slug`, and this step waits for no check. With no
   recorded proposal, run
   `weforge-forge propose --head <full-head> --base <base-head> --title <title>
   --body-file <body-file> --branch <slug>` with the delivery worktree as
   `--repo`. With an existing proposal that needs updating after a rebuilt
   delivery worktree, use
   `weforge-forge propose --id <id> --head <full-head> --base <base-head>
   --title <title> --body-file <body-file> --branch <slug>`,
   updating that same proposal, never a second proposal.
   Where the rebuilt delivery worktree rewrote the history of the saved head,
   add `--lease <the saved weforge.forge.propose.revision>`; a head that
   descends from the proposal's head passes no lease. A refusal
   `proposal-moved` is a park, reporting the head it names.
   Reconcile and reuse an unchanged proposal; do not create a duplicate.
   The body argument is a real file path; quote all arguments safely.

Record the returned `id` and `revision` on the helper workflow root as
`weforge.forge.propose.id` and `weforge.forge.propose.revision`, and record the
rig's repository, delivery worktree, new base and tested commit for `open-pr`.
Proposing alone is not terminal publication: only the merged check can certify
`gc.build.publish_status=published` and `gc.build.publish_action=push_pr`.

## Record the build's review on the proposal

The proposal is what its owner reads before merging, so in every city it
carries the factory's review itself, and not only a description of it. Where
the delivery worktree's `.weforge/config.toml` names `github`, record none and
go on: the GitHub adapter has no `review` or `reviews` yet, and a call would
park every publish there. On a Radicle project, record it after each `propose`,
new or with `--id`:

1. Write the review's summary into a body file: the review section of the
   checked evidence file at `weforge.publish.evidence_path`, saying who reviewed
   the build and with what result, with no planning-store identifier.
2. Read `weforge-forge state <id>` and require its `head` to be the tested
   commit. Fingerprint the change over the `base..head` it reports, as `ship`
   does, so that a later reader computes the same value:
   `git diff -U0 --no-color --no-ext-diff --no-textconv --binary <base> <head> | grep -v -e '^@@' -e '^index ' | sha256sum | cut -c1-64`,
   run in the delivery worktree.
3. Run `weforge-forge review <id> --head <tested commit> --verdict accept
   --fingerprint <fingerprint> --body-file <summary-file>` with the delivery
   worktree as `--repo`.

Where a known proposal is reused with no `propose` call, a review written before
may already be there, and a review cannot be changed once written: run
`weforge-forge reviews <id>` first, and record one only where no review that
counts accepts the tested commit. A refusal or an error of `review` or
`reviews` parks this step, as a refused `propose` does.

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

`{"refused": "outbound-check"}` means the project's check refused what was to
be sent. Park as above and stop that delivery, send nothing reworded to find
what passes, and say in the mail that the Mayor takes it to the project's
owner. An error that names the sender or the check is the host's to mend.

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
the last item's head holds every earlier item's commits, in order; the part's
tasks form one chain, and this step proposes that head. This helper does not
bless a finalization that passed over a failed drain.
