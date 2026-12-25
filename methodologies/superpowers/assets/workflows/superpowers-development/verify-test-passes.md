Verify the Superpowers task change.

Run the focused command from the failing-test step and confirm it passes, when
the approved plan prescribes a test; when the plan makes this task text-only
with no test, note that in the summary. Then
run the smallest relevant broader verification command from the approved plan or
repository conventions. If either command fails, return to the implementation
change in this same task context until the task evidence is clean.

In a stacked convoy each task commits its own work, because the next task's
worktree starts from that commit. Once verification passes, commit this
task's changes in its worktree with a concise subject that names the change
and carries no store ID, leaving HEAD ahead of the source anchor's recorded
`weforge.worktree.base` and `git status --porcelain --untracked-files=all`
empty; if HEAD already holds the task's commit and the tree is clean, reuse
it. Never defer a task's commit to a later task. Make an empty commit only
after verification passes and only if the approved task explicitly requires
no repository changes, for example when it writes only to scratch: when HEAD
equals `weforge.worktree.base` and `git status --porcelain --untracked-files=all`
prints nothing, run `git commit --allow-empty -m "<what the task verified>"`
with no store ID in the subject. Never use an empty commit for a missing or
deferred change, a dirty tree or an unclear brief. Leave scratch files out of
the repository, and record the commit hash in the summary.

In the task summary, record each command, its result and any remaining risk. Do
not claim verification from memory or from an unrecorded command.

Do not invoke provider-native subagents or upstream plugin runtime commands.

Run each command in the foreground and keep your turn until it ends, as your role's rule on waiting says: start one that may outlast your command tool's limit detached from the first, and wait for it in bounded foreground calls, never at your prompt. A claimed worker quiet at its prompt for 90 seconds is drained, and the commands it started end with it.

When a command fails, ask: can this be changed by editing the repository? A failure outside the code would also fail on a correct tree: a tool or command missing (`tool-missing`), no space (`no-space`), a host or service unreachable such as the compute client, store, forge or registry (`host-unreachable`), permission denied (`permission-denied`), a resource exhausted (`resource-exhausted`), or an infrastructure timeout (`infrastructure-timeout`). A compile error, failing test, lint finding or flaky test is the code's, and you keep working it. Run every command in the task's worktree: a copy elsewhere, such as a scratch reproduction, loses the repository's own files, its `rust-toolchain.toml` among them, and its failure is the copy's, never the environment's, so run it again in the worktree before you park. Never work around the environment by editing the repository: do not change build routing, Nix or Cargo configuration, test runners or environment scripts to get past such a failure. A missing command or permission error introduced by the worktree's own changes (`weforge.worktree.base..HEAD`, such as a script path, binary name or mode bit) is the code's and must be fixed. A reviewer whose verification fails outside the code parks instead of recording it as a finding. To park, read the feature slug from the task bead's label and the claimed step's previous `weforge.park.count` (zero if absent), then let `<n>` be that count plus one. Run `gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" --set-metadata 'gc.work_outcome=blocked' --set-metadata "gc.failure_reason=<class>: <first line of the error>" --set-metadata "weforge.park.count=<n>"`, choosing one of the six classes above, then send one mail: `gc mail send mayor --notify --dedup weforge.parked:<step bead id>:<n> -s "<slug>: parked <step> in <rig>" -m "<rig>, <task title>, <step>, <reason>"`. The subject carries the slug; the body names the rig, task title, step and reason without store identifiers or credentials. This park overrides any instruction above it to close the step or record `gc.outcome`; after parking, close nothing, write no `gc.outcome`, and end.
