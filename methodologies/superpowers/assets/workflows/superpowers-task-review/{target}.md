Finalize the Superpowers per-task review fanout.

Verify the latest task review loop approved the implementation and wrote a task
review summary path: `code_review.verdict=done` and `code_review.report_path` on
the loop's bead, the one that `gc bd dep tree "$CLAIMED_BEAD_ID" --json` lists
whose `gc.step_id` ends in `.superpowers-task-review-loop` and whose `gc.kind`
is `ralph`. Record that path in the task's implementation summary, the file that
`gc.implementation.summary_path` names on the workflow root, your claim's
`root_bead_id` (fallbacks `gc.build.implementation_summary_path`, then
`gc.var.summary_path`),
so the following record-item-result step can commit only after spec compliance
and code quality have both passed.

Close this expansion target with `gc.outcome=pass`.

Do not invoke provider-native subagents or upstream plugin runtime commands.
