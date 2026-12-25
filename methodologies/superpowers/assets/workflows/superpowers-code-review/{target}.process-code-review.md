Process Superpowers code-review feedback.

Use the installed `receiving-code-review` skill as guidance for triaging review
and gap-analysis findings. Resolve required findings in this single lane and
preserve traceability to the reviewer, finding id, file anchors, and acceptance
criteria.

Read the code-review context from workflow root metadata
`gc.build.code_review_context_path`, the implementation review report from
`gc.build.code_review_report_path`, and the gap-analysis report from
`gc.build.gap_analysis_report_path`. Write the review fix summary to workflow
root metadata path `gc.build.review_fix_summary_path`, which should be
`<artifact_root>/review-fix-summary.md`.

Use implementation target {{implementation_target}} for any code changes.
Close this lane only after the review-fix artifact records resolved findings,
changed files, tests run, and blockers. If there are no required fixes, record a
no-op review-fix artifact instead of editing code.

If the review-fix artifact includes `gc.build.review.v1` front matter, its
`trace.coverage[].status` values and Markdown coverage table statuses must use
only schema allowed coverage statuses: `covered`, `blocked`, `deferred`,
`not_applicable`, `out_of_scope`, or `superseded`. Use `covered` for resolved
findings; do not use `resolved`, `violated`, `approved`, or `changes_required`
as coverage statuses. Include `rationale: <why this id is not covered>` on
every non-`covered` coverage row. The Markdown coverage table remains ID/status
only; the rationale belongs in YAML front matter.

Keep each attempt's summary, since publish verifies every hash the trail cites
against bytes it can read: write the same bytes also to
`<artifact_root>/review-fix-summary.attempt-<attempt>.md`, where
`<attempt>` is this lane's `gc.attempt`, 1 where it has none. Never change or
remove another attempt's copy. The paths this lane records in metadata stay the
summary's own, never the copy's.

If both review lanes approve, perform a no-op pass, update workflow root
metadata with `gc.build.code_review_status=approved`, and close with
`code_review.verdict=done`.

If either review lane returns `iterate`, process its required findings and
write the repair evidence. Commit the repairs before closing, in the worktree
of the convoy's last item that holds every file they change: in a convoy
whose items stack, the last item, its `work_dir` on its source anchor. Commit
on that worktree's HEAD, with a subject naming what the commit repairs and
no store ID, and name the commit in the review-fix summary. Never rebase onto
a moved default branch, amend, or rewrite any earlier task's commit: each
earlier task's worktree holds its own commit, and publish checks that chain
before doing the one rebase onto the default branch. Publish proposes the
last item's head and nothing else.

Before any other repair, take out what the implementation review's elegance
gate names, but for what the Mayor lets stand in a comment on the claimed bead,
in one commit there, list it in the summary, and drop a finding on what is
gone. Where you hold a cut wrong and no such comment decides it, make the other
cuts, write on that bead what a person would lose by it, and park as this
prompt's end says, with `elegance-gate` in place of its six classes.

Even when the repair and focused tests pass, update
workflow root metadata with `gc.build.code_review_status=draft` and close with
`code_review.verdict=iterate`: the next attempt must independently re-review
the repaired implementation. This lane must not self-approve its own remediation.
Only a later attempt whose reviewer lanes both approve may close
with `code_review.verdict=done`.

An independently invoked review may have no requirements, plan, or
decomposition artifact. When the review context marks those inputs as not
provided and says `implementation_convoy_id: not provided`, record the absence
in the fix summary as non-blocking for this standalone review; it does not make
a required code finding remain open. Set `iterate` only for unresolved findings
in the reviewed implementation, a required artifact that is missing or invalid,
or a claimed resolution that cannot be verified.

Always close with `gc.outcome=pass`, `code_review.verdict=done|iterate`,
`code_review.report_path=<review fix summary path>`, and
`code_review.output_path=<review fix summary path>`.

Use the exact claimed bead id when updating metadata. Do not pass freeform notes
or additional positional arguments to `gc bd update`; unquoted words can resolve to
unrelated beads. Use this command shape:

```bash
gc bd update "$CLAIMED_BEAD_ID" \
  --set-metadata 'gc.outcome=pass' \
  --set-metadata 'code_review.verdict=done' \
  --set-metadata 'code_review.report_path=<review fix summary path>' \
  --set-metadata 'code_review.output_path=<review fix summary path>'
gc bd close "$CLAIMED_BEAD_ID" --reason 'Code-review feedback processed and approved.'
```

Do not invoke provider-native subagents. This graph lane is the delegation
mechanism.

Run each command in the foreground and keep your turn until it ends, as your role's rule on waiting says: start one that may outlast your command tool's limit detached from the first, and wait for it in bounded foreground calls, never at your prompt. A claimed worker quiet at its prompt for 90 seconds is drained, and the commands it started end with it.

When a command fails, ask: can this be changed by editing the repository? A failure outside the code would also fail on a correct tree: a tool or command missing (`tool-missing`), no space (`no-space`), a host or service unreachable such as the compute client, store, forge or registry (`host-unreachable`), permission denied (`permission-denied`), a resource exhausted (`resource-exhausted`), or an infrastructure timeout (`infrastructure-timeout`). A compile error, failing test, lint finding or flaky test is the code's, and you keep working it. Run every command in the task's worktree: a copy elsewhere, such as a scratch reproduction, loses the repository's own files, its `rust-toolchain.toml` among them, and its failure is the copy's, never the environment's, so run it again in the worktree before you park. Never work around the environment by editing the repository: do not change build routing, Nix or Cargo configuration, test runners or environment scripts to get past such a failure. A missing command or permission error introduced by the worktree's own changes (`weforge.worktree.base..HEAD`, such as a script path, binary name or mode bit) is the code's and must be fixed. A reviewer whose verification fails outside the code parks instead of recording it as a finding. To park, read the feature slug from the task bead's label and the claimed step's previous `weforge.park.count` (zero if absent), then let `<n>` be that count plus one. Run `gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" --set-metadata 'gc.work_outcome=blocked' --set-metadata "gc.failure_reason=<class>: <first line of the error>" --set-metadata "weforge.park.count=<n>"`, choosing one of the six classes above, then send one mail: `gc mail send mayor --notify --dedup weforge.parked:<step bead id>:<n> -s "<slug>: parked <step> in <rig>" -m "<rig>, <task title>, <step>, <reason>"`. The subject carries the slug; the body names the rig, task title, step and reason without store identifiers or credentials. This park overrides any instruction above it to close the step or record `gc.outcome`; after parking, close nothing, write no `gc.outcome`, and end.
