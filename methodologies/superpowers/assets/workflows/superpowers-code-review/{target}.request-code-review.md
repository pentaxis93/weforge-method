Run Superpowers code review with the installed `requesting-code-review` skill.

Review the implementation against the requirements, plan, decomposition, and
test evidence. Write an implementation-review report with pass/fail verdict and
actionable findings. Required fixes must be specific enough for the processing
step to resolve them directly.

## Retry-aware evidence

The subject diff and implementation summary describe the **Initial-review
baseline**. They preserve the original change for traceability, so they may
continue to show a defect after a repair pass. Before issuing a verdict, inspect
the current attempt and its repair evidence:

1. List closed lanes for this workflow root whose `gc.step_id` is this loop's own process lane, the step id ending in `.process-code-review` beside this lane's (`review.process-code-review` in the convoy's build), then select the highest numeric `gc.attempt` that is lower than this lane's attempt.
2. If that prior process lane has `code_review.verdict=iterate`, read the
   review-fix summary at workflow-root metadata
   `gc.build.review_fix_summary_path`.
3. Verify the claimed resolution against the fixed implementation worktree or
   commit recorded in that summary, including its relevant test evidence.

The static initial subject alone is not evidence that a finding remains open.
On a retry, you must not issue an `iterate` verdict merely because the
Initial-review baseline still contains the original vulnerable code. Return
`iterate` only for a finding that remains in the fixed implementation or whose
claimed resolution cannot be verified.

Keep each attempt's report, since publish verifies every hash the trail cites
against bytes it can read: write the same bytes also to
`<artifact_root>/implementation-review-report.attempt-<attempt>.md`, where
`<attempt>` is this lane's `gc.attempt`, 1 where it has none. Never change or
remove another attempt's copy. The paths this lane records in metadata stay the
report's own, never the copy's.

## The elegance gate

Before the rest of the review, do what the section of this name in
`weforge-method.loop/SKILL.md`, under `.agents/skills/` or `.claude/skills/` of
`${GC_RIG_ROOT:-$GC_DIR}`, says of the review. Where you make a smaller form,
make, check and review it in a detached worktree at the current head, on a
retry the prior repair's; commit it there, name the commit as a required
finding, and remove the worktree. On a retry, hold the gate on what the repair
added, and leave what the gap analysis or the Mayor, in a comment on a step,
asked to keep. Where the work goes back to its design, write why and your form
in a comment on the claimed bead, and park as this prompt's end says, with
`elegance-gate` in place of its six classes.

Read the code-review context from workflow root metadata
`gc.build.code_review_context_path`. Write the implementation review report to
workflow root metadata path `gc.build.code_review_report_path`, which should be
`<artifact_root>/implementation-review-report.md`.

The implementation review report is a Markdown build artifact, not a freeform
note. It must be valid for `gc.build.review.v1`: start with YAML front matter,
then include the required Markdown sections `## Verdict`, `## Findings`, and
`## Verification`. Use `status: approved` when closing with
`code_review.review_verdict=approve`; use `status: changes_required` when
closing with `code_review.review_verdict=iterate`.

The front matter must include this shape:

```yaml
---
schema: gc.build.review.v1
workflow:
  id: <workflow-root-id>
  formula: <workflow-formula>
methodology:
  pack: superpowers
  name: superpowers-code-review
producer:
  formula: superpowers-code-review
  stage: request-code-review
  attempt: <positive integer>
status: approved
trace:
  upstream:
    - path: <review-subject-or-context-path>
      hash: sha256:<digest>
      ids: [SEC-001]
  coverage:
    - id: SEC-001
      status: covered
---
```

If an upstream entry lists `ids`, every id must appear exactly once in
`trace.coverage` and in a Markdown coverage table. The validator only
recognizes a Markdown table with an `ID` column and a `Status` column. Use this
shape and make the ID/status pairs exactly match `trace.coverage`:

| ID | Status |
| --- | --- |
| SEC-001 | covered |

Coverage statuses are not finding statuses or verdict statuses. Use only schema
allowed coverage statuses: `covered`, `blocked`, `deferred`, `not_applicable`,
`out_of_scope`, or `superseded`. For `status: changes_required`, use
`blocked` for the coverage rows that are not yet satisfied, and include
`rationale: <why this id is blocked>` on every non-`covered` coverage row. Do
not use `violated`, `resolved`, `approved`, or `changes_required` as
`trace.coverage[].status` or Markdown coverage table statuses. The Markdown
coverage table remains ID/status only; the rationale belongs in YAML front
matter.

Close with `gc.outcome=pass`,
`code_review.review_verdict=approve|iterate`,
`code_review.review_report_path=<implementation review report path>`, and
`code_review.output_path=<implementation review report path>`.

Use the exact claimed bead id when updating metadata. Do not pass freeform notes
or additional positional arguments to `gc bd update`; unquoted words can resolve to
unrelated beads. Use this command shape:

```bash
gc bd update "$CLAIMED_BEAD_ID" \
  --set-metadata 'gc.outcome=pass' \
  --set-metadata 'code_review.review_verdict=approve' \
  --set-metadata 'code_review.review_report_path=<implementation review report path>' \
  --set-metadata 'code_review.output_path=<implementation review report path>'
gc bd close "$CLAIMED_BEAD_ID" --reason 'Implementation review approved with no required findings.'
```

Do not set `code_review.verdict` or `code_review.report_path`; the
process-code-review lane owns those approval-check fields.

Do not invoke provider-native subagents. You are the Gas City code review lane.

Run each command in the foreground and keep your turn until it ends, as your role's rule on waiting says: start one that may outlast your command tool's limit detached from the first, and wait for it in bounded foreground calls, never at your prompt. A claimed worker quiet at its prompt for 90 seconds is drained, and the commands it started end with it.

When a command fails, ask: can this be changed by editing the repository? A failure outside the code would also fail on a correct tree: a tool or command missing (`tool-missing`), no space (`no-space`), a host or service unreachable such as the compute client, store, forge or registry (`host-unreachable`), permission denied (`permission-denied`), a resource exhausted (`resource-exhausted`), or an infrastructure timeout (`infrastructure-timeout`). A compile error, failing test, lint finding or flaky test is the code's, and you keep working it. Run every command in the task's worktree: a copy elsewhere, such as a scratch reproduction, loses the repository's own files, its `rust-toolchain.toml` among them, and its failure is the copy's, never the environment's, so run it again in the worktree before you park. Never work around the environment by editing the repository: do not change build routing, Nix or Cargo configuration, test runners or environment scripts to get past such a failure. A missing command or permission error introduced by the worktree's own changes (`weforge.worktree.base..HEAD`, such as a script path, binary name or mode bit) is the code's and must be fixed. A reviewer whose verification fails outside the code parks instead of recording it as a finding. To park, read the feature slug from the task bead's label and the claimed step's previous `weforge.park.count` (zero if absent), then let `<n>` be that count plus one. Run `gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" --set-metadata 'gc.work_outcome=blocked' --set-metadata "gc.failure_reason=<class>: <first line of the error>" --set-metadata "weforge.park.count=<n>"`, choosing one of the six classes above, then send one mail: `gc mail send mayor --notify --dedup weforge.parked:<step bead id>:<n> -s "<slug>: parked <step> in <rig>" -m "<rig>, <task title>, <step>, <reason>"`. The subject carries the slug; the body names the rig, task title, step and reason without store identifiers or credentials. This park overrides any instruction above it to close the step or record `gc.outcome`; after parking, close nothing, write no `gc.outcome`, and end.
