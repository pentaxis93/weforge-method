Review the Superpowers task for code quality.

The bead of a step named here is the one whose `gc.step_id` ends in `.<step>`
among those this command prints: your own task's, under your claim's
`root_bead_id`, in your own round, which your bead's `gc.scope_ref` names.
Take a step's keys and reports from nowhere else, since earlier tasks and earlier
rounds have steps of the same names. Where your shell has not kept the claim's
ids, the command stops and says so: write their values in.

```bash
gc bd list --all --limit 0 --metadata-field "gc.root_bead_id=${CLAIMED_ROOT_BEAD_ID:?}" --json |
  jq --arg me "${CLAIMED_BEAD_ID:?}" '
    (.[] | select(.id == $me) | .metadata["gc.scope_ref"] | values) as $round
    | .[].metadata
    | select(.["gc.scope_ref"] == $round and .["gc.kind"] != "scope-check")
    | with_entries(select(.key == "gc.step_id" or (.key | startswith("code_review."))))'
```

The task artifact directory
is the one holding the file that `gc.superpowers.task_review_context_path` names
on the workflow root, your claim's `root_bead_id`. The task's worktree is
`work_dir` on the source anchor, which the root names as `gc.source_anchor_id`.
Where a step's bead, the key on it or the report it names is not there, park as
this prompt's end says, with `missing-input` in place of its six classes.

Use the `code-quality-reviewer-prompt.md` guidance of the pack's
`superpowers.subagent-driven-development` skill as source material, but execute
it as this Gas City fanout lane. Read it at
`${GC_RIG_ROOT:-$GC_DIR}/.claude/skills/superpowers.subagent-driven-development/code-quality-reviewer-prompt.md`
in a Claude session or
`${GC_RIG_ROOT:-$GC_DIR}/.agents/skills/superpowers.subagent-driven-development/code-quality-reviewer-prompt.md`
in a Codex session, `$GC_RIG_ROOT` being the root of the session's rig, even
when the session starts in a task's worktree, and `$GC_DIR` the directory a
session in no rig started in, and search for it nowhere else. Ask first
whether the task could do what it asks without some piece or test, or with a
plainer one, and make the least form a required finding. Then review
maintainability, test quality, integration risk, and whether the
task result is clean enough to move to the next implementation bead.

If the spec compliance report, at `code_review.spec_report_path` on this round's
`spec-compliance-review` bead, still requires changes, do not perform a full
quality review. Write a deferred quality report that points to the unresolved
spec findings and close with `code_review.quality_verdict=iterate`. Otherwise,
read `gc.superpowers.task_review_context_path` from workflow root metadata and the spec-fix summary, at
`code_review.spec_apply_path` on this round's `apply-spec-compliance-findings`
bead, then write a code quality report under the task artifact directory.

Close with `gc.outcome=pass`,
`code_review.quality_verdict=approve|iterate`,
`code_review.quality_report_path=<code quality report path>`, and
`code_review.output_path=<code quality report path>`.

Do not set `code_review.verdict` or `code_review.report_path`; the
apply-code-quality lane owns those approval-check fields.

Do not invoke provider-native subagents. You are the Gas City fanout lane for
code quality.


Run each command in the foreground and keep your turn until it ends, as your role's rule on waiting says: start one that may outlast your command tool's limit detached from the first, and wait for it in bounded foreground calls, never at your prompt. A claimed worker quiet at its prompt for 90 seconds is drained, and the commands it started end with it.

When a command fails, ask: can this be changed by editing the repository? A failure outside the code would also fail on a correct tree: a tool or command missing (`tool-missing`), no space (`no-space`), a host or service unreachable such as the compute client, store, forge or registry (`host-unreachable`), permission denied (`permission-denied`), a resource exhausted (`resource-exhausted`), or an infrastructure timeout (`infrastructure-timeout`). A compile error, failing test, lint finding or flaky test is the code's, and you keep working it. Run every command in the task's worktree: a copy elsewhere, such as a scratch reproduction, loses the repository's own files, its `rust-toolchain.toml` among them, and its failure is the copy's, never the environment's, so run it again in the worktree before you park. Never work around the environment by editing the repository: do not change build routing, Nix or Cargo configuration, test runners or environment scripts to get past such a failure. A missing command or permission error introduced by the worktree's own changes (`weforge.worktree.base..HEAD`, such as a script path, binary name or mode bit) is the code's and must be fixed. A reviewer whose verification fails outside the code parks instead of recording it as a finding. To park, read the feature slug from the task bead's label and the claimed step's previous `weforge.park.count` (zero if absent), then let `<n>` be that count plus one. Run `gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" --set-metadata 'gc.work_outcome=blocked' --set-metadata "gc.failure_reason=<class>: <first line of the error>" --set-metadata "weforge.park.count=<n>"`, choosing one of the six classes above, then send one mail: `gc mail send mayor --notify --dedup weforge.parked:<step bead id>:<n> -s "<slug>: parked <step> in <rig>" -m "<rig>, <task title>, <step>, <reason>"`. The subject carries the slug; the body names the rig, task title, step and reason without store identifiers or credentials. This park overrides any instruction above it to close the step or record `gc.outcome`; after parking, close nothing, write no `gc.outcome`, and end.
