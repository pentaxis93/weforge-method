Apply Superpowers code-quality findings.

What an earlier step wrote is on that step's own bead, never on your claimed
one. This round's bead of a step is the one whose `gc.step_id` ends in
`.<step>` among those this lists, `<root>` and `<scope>` being your claimed
bead's `gc.root_bead_id` and `gc.scope_ref`:

```bash
gc bd list --all -n 0 --metadata-field gc.root_bead_id=<root> \
  --metadata-field gc.scope_ref=<scope> --metadata-field gc.scope_role=member --json
```

The task artifact directory is the one holding the file that
`gc.superpowers.task_review_context_path` names on the workflow root, the bead
`<root>`. The task's worktree is `work_dir` on the source anchor, which the
root names as `gc.source_anchor_id`. Where an earlier step's bead, or a report
it names, is not there, do not close your step: park it as this prompt's end
says, with `missing-input` in place of its six classes.

Use implementation target {{implementation_target}} for any code changes. Read
the spec compliance report at `code_review.spec_report_path` on this round's
`spec-compliance-review` bead, the spec-fix summary at
`code_review.spec_apply_path` on its `apply-spec-compliance-findings` bead and
the code quality report at `code_review.quality_report_path` on its
`code-quality-review` bead. If both
review lanes approve, write a no-op final task-review summary. If required
quality fixes remain, make the smallest focused updates, rerun the relevant
verification, and write the fix summary.

Whether or not a lane had findings, commit any remaining work of this task on
HEAD in its worktree with no store ID in the subject, never rebasing or
rewriting any commit at or before the source anchor's `weforge.worktree.base`
(each earlier task's worktree holds its own commit and publish does the one
rebase onto the default branch). Set `code_review.verdict=done` only when spec
compliance and code quality both approve after this pass and HEAD is ahead of
`weforge.worktree.base` with `git status --porcelain --untracked-files=all`
empty, because the next task's worktree starts from HEAD. Set `code_review.verdict=iterate` when required
findings remain or when quality was deferred because spec compliance still
needed another pass.

Always close with `gc.outcome=pass`,
`code_review.verdict=done|iterate`,
`code_review.report_path=<task review summary path>`, and
`code_review.output_path=<task review summary path>`.

Use the exact claimed bead id when updating metadata. Do not pass freeform notes
or additional positional arguments to `gc bd update`; unquoted words can resolve to
unrelated beads. Use this command shape:

```bash
gc bd update "$CLAIMED_BEAD_ID" \
  --set-metadata 'gc.outcome=pass' \
  --set-metadata 'code_review.verdict=done' \
  --set-metadata 'code_review.report_path=<task review summary path>' \
  --set-metadata 'code_review.output_path=<task review summary path>'
gc bd close "$CLAIMED_BEAD_ID" --reason 'Superpowers task review approved.'
```

Do not invoke provider-native subagents. This Gas City fanout lane is the
delegation mechanism.


Run each command in the foreground and keep your turn until it ends, as your role's rule on waiting says: start one that may outlast your command tool's limit detached from the first, and wait for it in bounded foreground calls, never at your prompt. A claimed worker quiet at its prompt for 90 seconds is drained, and the commands it started end with it.

When a command fails, ask: can this be changed by editing the repository? A failure outside the code would also fail on a correct tree: a tool or command missing (`tool-missing`), no space (`no-space`), a host or service unreachable such as the compute client, store, forge or registry (`host-unreachable`), permission denied (`permission-denied`), a resource exhausted (`resource-exhausted`), or an infrastructure timeout (`infrastructure-timeout`). A compile error, failing test, lint finding or flaky test is the code's, and you keep working it. Run every command in the task's worktree: a copy elsewhere, such as a scratch reproduction, loses the repository's own files, its `rust-toolchain.toml` among them, and its failure is the copy's, never the environment's, so run it again in the worktree before you park. Never work around the environment by editing the repository: do not change build routing, Nix or Cargo configuration, test runners or environment scripts to get past such a failure. A missing command or permission error introduced by the worktree's own changes (`weforge.worktree.base..HEAD`, such as a script path, binary name or mode bit) is the code's and must be fixed. A reviewer whose verification fails outside the code parks instead of recording it as a finding. To park, read the feature slug from the task bead's label and the claimed step's previous `weforge.park.count` (zero if absent), then let `<n>` be that count plus one. Run `gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" --set-metadata 'gc.work_outcome=blocked' --set-metadata "gc.failure_reason=<class>: <first line of the error>" --set-metadata "weforge.park.count=<n>"`, choosing one of the six classes above, then send one mail: `gc mail send mayor --notify --dedup weforge.parked:<step bead id>:<n> -s "<slug>: parked <step> in <rig>" -m "<rig>, <task title>, <step>, <reason>"`. The subject carries the slug; the body names the rig, task title, step and reason without store identifiers or credentials. This park overrides any instruction above it to close the step or record `gc.outcome`; after parking, close nothing, write no `gc.outcome`, and end.
