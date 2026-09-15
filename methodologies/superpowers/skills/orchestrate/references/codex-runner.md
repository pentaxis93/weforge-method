# External Codex runner

Use only when native dispatch cannot provide the selected OpenAI model.
Check `command -v codex`, `codex login status`, and the installed
`codex exec --help` / `codex exec resume --help`. Authentication is an operator
act. A working CLI does not prove model access; report launch failures faithfully.

Use the applicable Superpowers role template and report contract. Give the worker
its role as a subagent, the worktree path, and the task context the template
requires. Keep briefs and reports in the upstream task workspace or scratch space.
Record the returned session identity wherever the upstream skill tracks workers.

With absolute paths in `worker_worktree`, `worker_brief`, and a fresh existing
`worker_output` directory, and the adapter's `worker_model` and `worker_effort`:

```sh
codex exec -m "$worker_model" \
  -c "model_reasoning_effort=\"$worker_effort\"" \
  -C "$worker_worktree" --json -o "$worker_output/last-message.md" \
  - < "$worker_brief" > "$worker_output/events.jsonl"
```

This uses the launcher's configured permissions. The adapter grants no permission
bypass. A Git worktree isolates source changes, not home directories or external access.
If the launcher's sandbox cannot run here, report that concrete runner limitation;
do not silently broaden permissions.

Read the exit status, event errors and final report. Preserve the session ID
from `thread.started`. When the upstream skill calls for resumption, run from
the same worktree, with a fresh output directory and a fix brief:

```sh
codex exec resume "$worker_session" -m "$worker_model" \
  -c "model_reasoning_effort=\"$worker_effort\"" \
  --json -o "$worker_output/last-message.md" \
  - < "$worker_brief" > "$worker_output/events.jsonl"
```

Use the harness's process lifecycle tools to observe the running command.
Upstream decides fix rounds, escalation and review; this reference translates
launch and resume only. CLI flags were checked against the installed help on
2026-09-11; recheck them when the launcher changes.
