Finalize the Superpowers per-task review fanout.

Verify the latest task review loop approved the implementation and wrote a task
review summary path: `code_review.verdict=done` and `code_review.report_path` on
your own task's loop bead. This command prints that bead's `code_review.*` keys,
from under your claim's `root_bead_id`; take them from nowhere else, since
earlier tasks have loops of the same name.

```bash
gc bd list --all --limit 0 --metadata-field "gc.root_bead_id=${CLAIMED_ROOT_BEAD_ID:?}" --metadata-field gc.kind=ralph --json |
  jq '.[].metadata
    | select(.["gc.step_id"] // "" | endswith(".superpowers-task-review-loop"))
    | with_entries(select(.key | startswith("code_review.")))'
```

Record that path in the task's implementation summary, the file that
`gc.implementation.summary_path` names on the workflow root, your claim's
`root_bead_id` (fallbacks `gc.build.implementation_summary_path`, then
`gc.var.summary_path`),
so the following record-item-result step can commit only after spec compliance
and code quality have both passed.

Close this expansion target with `gc.outcome=pass`.

Do not invoke provider-native subagents or upstream plugin runtime commands.
