Finalize the Superpowers per-task review fanout.

Verify the latest task review loop approved the implementation and wrote a task
review summary path: `code_review.verdict=done` and `code_review.report_path` on
the bead with the highest numeric `gc.attempt` among those whose `gc.step_id`
ends in `.apply-code-quality-findings` in what this lists, `<root>` being your
claimed bead's `gc.root_bead_id`:

```bash
gc bd list --all -n 0 --metadata-field gc.root_bead_id=<root> \
  --metadata-field gc.scope_role=member --json
```

Record that path in the task's implementation summary, the file that
`gc.implementation.summary_path` names on the workflow root,
so the following record-item-result step can commit only after spec compliance
and code quality have both passed.

Close this expansion target with `gc.outcome=pass`.

Do not invoke provider-native subagents or upstream plugin runtime commands.
