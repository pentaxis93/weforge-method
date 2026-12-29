# Superpowers integration

Gas City's build methodology contract leaves each methodology pack to fill the
slots a convoy-driven build needs: the item formula, the review, and the fix
loop. Superpowers fills them inside `superpowers-build`, upstream's factory, but
no pack builds the entry that runs them from a convoy the Mayor has made, and
Superpowers' check steps point at a directory a rig has only when an agent has
installed the checks there.
This pack supplies both, so that a WeForge city runs Superpowers' implement,
review, and repair on a part's convoy and ends at the WeForge pack's `publish`.

The pack is the Superpowers integration, bound as `weforge-superpowers` beside
the WeForge pack, `weforge-method`. [ADR 0022](../../docs/adr/0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md)
records why a methodology's integration is a pack of its own and not part of the
WeForge pack.

## What it expects

A city imports the pack, `weforge-method`, and Superpowers' own pack, the
`superpowers` pack in gascity-packs, together with the `gc` roles import. It
does so at city scope and in every rig. The pack comes from the same checkout
and commit as `weforge-method`; the [reference](../../docs/reference.md#the-weforge-pack) shows the imports.

The binding name matters. A rig's formula layers are the city's, then the rig's
own imports in the sorted order of their binding names, and a later layer wins.
`weforge-superpowers` sorts after `superpowers`, so this pack's formulas and
assets win over Superpowers' and gascity's where they share a path. A binding that sorted
before `superpowers` would lose to it. Template fragments follow the same order: a
prompt loads every layer's `template-fragments/` in turn, and a later definition of a
name replaces an earlier one, so this pack's fragment replaces gascity's of the same
name; a city's own `template-fragments/`, and a prompt's sibling `shared/` and
per-agent `template-fragments/`, load after every pack and would win over it.
The pack imports nothing, and it never ships a relative asset path that the WeForge
pack ships.

## What it carries

- **`superpowers-build-from-convoy`,** the continuation from a convoy. It runs
  Superpowers' implement, review, and repair stages on the tasks of a convoy the
  Mayor made, and ends at the WeForge pack's `publish`. The city's prompt names
  it, and the Mayor's sling passes the name to `--on`.
- **The check-path shadow.** Superpowers' formulas gate their steps on
  `.gc/scripts/checks/<script>`, relative to the step's work directory, which
  only a copy installed in the rig satisfies. Superpowers' brainstorming setup
  asks its agent to install that copy, but importing the pack does not provide
  one, and a run that starts after brainstorming, as a convoy's does, never
  makes it. Gascity's own formulas use `../assets/scripts/checks/<script>`,
  which resolves through a rig's layers to gascity's script. The pack copies the
  four formulas the continuation reaches that carry such a path,
  `superpowers-development`, `superpowers-development-item`,
  `superpowers-code-review`, and `superpowers-task-review`, with that path as
  the only change.
- **The context-path shadow.** Superpowers' task review stores its review
  context path on the workflow root, as `gc.superpowers.task_review_context_path`,
  and its spec-compliance and code-quality lanes are told only to read that
  key, where upstream's other prompts say "from workflow root metadata". A
  reviewer that looks on its own step finds nothing and iterates until the
  review loop is spent. The pack copies the two prompts,
  `superpowers-task-review/{target}.spec-compliance-review.md` and
  `{target}.code-quality-review.md` under `assets/workflows/`, each with those
  words added after the key. Both also append the parking paragraph below.
- **The earlier-step shadow.** Upstream's task review names what an earlier step
  recorded and not the bead that holds it. The pack's copies of the two apply
  prompts, the code-quality review and the final step `{target}.md` say which
  bead, and give the command that finds it: among the beads under the claim's
  workflow root, those of the claimed step's own round, or the task's loop. A
  dependency tree will not do, since each task is blocked by the one before and
  its tree holds that task's steps of the same names. The three lanes park a
  missing input rather than fail the round, which would run again on the same
  commit.
- **The reviewer-prompt shadow.** The same two lanes tell the reviewer to use
  "the installed" `subagent-driven-development/spec-reviewer-prompt.md` and
  `code-quality-reviewer-prompt.md`, with no path, and Claude workers searched
  the whole filesystem for them. Both files are in the pack's skill, which the
  session's skill directory names `superpowers.subagent-driven-development`.
  The two copies name each file by that path, under
  `${GC_RIG_ROOT:-$GC_DIR}/.claude/skills/` for Claude and
  `${GC_RIG_ROOT:-$GC_DIR}/.agents/skills/` for Codex. The skills are
  materialized in the rig's root, which `$GC_RIG_ROOT` names in a rig's
  session, and not in the task's worktree. `$GC_DIR`, the directory the session
  started in, is the root only in a session in no rig.
- **The root-record shadow.** Three steps of the continuation must record a
  key on the workflow root, where a gate or a later step reads it, and their
  prompts do not say so, while Gas City's worker role lets a worker update only
  the bead it claimed. Superpowers' `implement` and the base's `finalize` are
  gated on an artifact path the check reads from the root, and the base's
  `repair-review` records the repair status that `finalize` and publish read
  there. An implementer that records its summary path on its own step fails
  its gate until its attempts are spent. The pack copies the three prompts,
  `superpowers-development/implement.md`, `build-from-review-base/finalize.md`,
  and `build-from-review-base/repair-review.md` under `assets/workflows/`, each
  naming the workflow root, in upstream's words for such a record, as the only
  change besides `implement.md`'s validator below.
- **The worker-role shadow.** Gas City's worker role, the fragment
  `gc-role-worker` that every gascity and Superpowers role's prompt includes,
  says "Use no bead id except one from immediately preceding claim" and "Update
  or close exactly one explicit claimed bead id", while steps on the
  continuation's path must record on the workflow root or the source anchor, as
  their prompts say: the three above, and the WeForge pack's stacked
  `prepare-worktree`, which records the source anchor's worktree. Superpowers'
  `close-source-anchor` must close the source anchor. A Codex worker keeps to
  the role and refuses the step's record or close, even where its prompt names
  the bead. The pack copies the fragment,
  `template-fragments/gc-role-worker.template.md`, with both rules kept and one
  exception added after the second, naming both: where the claimed bead's
  description or result contract tells the worker to read, update or close
  another bead, such as the workflow root or the source anchor, it does so by
  the id the contract gives or tells it how to find, and closes no
  bead but the claimed one and those the contract tells it to close. After it
  the copy names the one case that closes nothing, since the parking paragraph
  and `prepare-review`'s hold close nothing and write no `gc.outcome` while the
  role's Close and Continue say to close and claim on, and a Codex model
  refuses a step whose prompt and role disagree: where the claimed bead's
  description tells the worker to park or hold it, it makes the update and
  sends the mail given, closes no bead, writes no `gc.outcome`, claims nothing
  more, and runs `gc runtime drain-ack` and exits. Where upstream's role closes
  a bead whose required input is missing, the copy has the worker first do what
  the bead's description says for one, so that a prompt that parks is not
  answered by a role that closes. The copy also tells the worker, at the end of its Claim section, to keep its turn while a command
  runs: Gas City's execution backstop reads a claimed pool session whose
  terminal has been quiet for 90 seconds as one that stopped, reports the step
  stalled, and drains the session, which ends the command. A worker that runs
  its command in the background and ends its turn to wait for it is that quiet
  session. The copy has it run each command in the foreground, and wait in the
  foreground, by bounded commands, for one that outlasts its tool's limit
  ([ADR 0041](../../docs/adr/0041-a-pool-worker-keeps-its-turn-while-a-command-runs-and-the-wake-tells-only-of-unattended-work.md)).
  It also has a worker run heavy builds under the lock that the host's or the
  project's instructions name. The copy reaches every role that includes the
  fragment, the reviewers among them, and no other prompt. Gascity's stable override interface names asset and
  formula shadowing, not fragments, so this copy relies on Gas City's loader
  order above rather than on the gascity pack's promise.
- **The artifact-root shadow.** The convoy review's setup step says an
  artifact root is relative to the rig repository root and that its reports'
  paths are recorded rig-relative, while a build derived by
  `gc weforge-method derive` keeps its artifact root, an absolute path, outside
  the checkout. The pack copies the prompt,
  `superpowers-code-review/{target}.setup-superpowers-code-review.md` under
  `assets/workflows/`, saying that an absolute path stands as given and a
  relative one is relative to the rig repository root, as the only change.
- **The validator shadow.** The convoy review's closing step tells the worker
  to run `.gc/scripts/checks/build-artifact-valid.sh` from the rig root, and
  Superpowers' `implement` says it is gated by that script: a copy that only
  rigs made under an older Gas City hold. The pack copies the closing prompt,
  `superpowers-code-review/{target}.md` under `assets/workflows/`, naming instead
  the script its gate runs, the `gc.check_path` on the validation loop's control
  bead, as the only change; its copy of `superpowers-development/implement.md`
  names the same script, beside the root-record wording.
- **The plan's test contract.** The approved plan decides what a task's test
  is: `superpowers-development/verify-test-fails.md` accepts a missing module
  or symbol that the task creates as a prescribed failure, and
  `write-failing-test.md`, `verify-test-fails.md`, and `verify-test-passes.md`
  let a task the plan makes text-only with no test record that and pass rather
  than failing the convoy at its end.
- **Each task commits its own work.** Both the next worktree and publish
  require a commit from each item. `superpowers-development/verify-test-passes.md`
  commits the task's changes once verification passes, never deferring a commit
  to a later task, and records an empty commit on a clean base only when the
  plan explicitly confines the task to scratch. The task review's
  `{target}.apply-spec-compliance-findings.md` commits its fixes, and
  `{target}.apply-code-quality-findings.md` commits any remaining work of the
  task and sets `done` only when the worktree is committed ahead of its base.
  This leaves the same ancestry check in force for every item, including the
  last.
- **The elegance gate.** Upstream's reviews ask what is wrong or missing. The
  copies of the convoy review's three prompts also hold
  [the gate](../../skills/loop/SKILL.md#the-elegance-gate): the reviewer names
  what goes and the fix lane takes it out. The task review's
  `{target}.code-quality-review.md` asks what can go, as an ordinary finding.
- **The repair-commit shadow.** The convoy review's fix lane repairs the
  findings and says nothing of committing them, while publish proposes the
  head of the convoy's last item and nothing else. The pack copies the prompt,
  `superpowers-code-review/{target}.process-code-review.md` under
  `assets/workflows/`, telling the lane to commit its repairs on the head of
  the convoy's last item that holds the files, to name the commit in its
  summary, and never to rebase onto a moved default branch or rewrite any
  earlier task's commit, since each task's worktree holds its own commit and
  publish does the one rebase. The task review's two apply lanes keep the same
  rule for commits at or before `weforge.worktree.base`.
- **The retry-lane shadow.** On a retry the convoy review's two reviewer
  lanes read the previous fix lane's summary, finding that lane by the step id
  `write-report.process-code-review`, which is Superpowers' standalone review's.
  In the convoy's build the lane is `review.process-code-review`, so a reviewer
  that takes the id as written finds no fix lane and judges the unrepaired
  baseline. The pack copies both prompts,
  `superpowers-code-review/{target}.request-code-review.md` and
  `{target}.gap-analysis-review.md` under `assets/workflows/`, naming the
  loop's own process lane.
- **The attempt copy.** Each attempt of the convoy review's loop writes its
  three lanes' reports, `implementation-review-report.md`,
  `gap-analysis-report.md`, and `review-fix-summary.md`, to the same paths,
  while a fix summary, a later review, and the final report cite an earlier
  attempt's hash, and publish's preflight refuses a hash whose bytes it cannot
  read. Each of the three copies tells its lane to write the same bytes also to
  `<name>.attempt-<attempt>.md` beside the report, against which preflight
  verifies a cited hash when the file at its path has since been rewritten.
- **The parking paragraph.** The ten prompts that run commands—the item
  lane's three, the task review's four, and the convoy review's three—append
  the same paragraph. A failure outside the code parks the step in bd's
  `blocked` status, records `gc.work_outcome=blocked` and `gc.failure_reason`,
  clears its assignee, and sends the Mayor one mail. The lane ends without
  closing the step or recording `gc.outcome`; its dependants wait. The Mayor
  removes the cause and resumes the step in place, keeping the worktree and
  the stages that passed. A reviewer parks a verification failure outside
  the code instead of recording it as a finding.
  [ADR 0023](../../docs/adr/0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md)
  records the rule and the resume.
- **A doctor check,** `weforge-superpowers:formulas-win`. In every rig it reads
  the compiled formulas and reports one whose check paths are not the shadow's,
  or from which `superpowers-build-from-convoy` does not resolve.

When an item fails for the code's reasons, the WeForge pack's stacked
`prepare-worktree` requires its blockers to have passed and fails without
creating a worktree. The dependent item's later steps each fail on the missing
worktree before the item closes failed, at the cost of a short hop per step.
Upstream `main`'s predecessor-failed drain removes those hops; the pin bump that
takes it retires that cost. A parked item holds the chain at its open root and
never reaches this path.

## Staged for upstream

Each piece is written as the contribution it is staged to be, and
[`docs/upstream/`](../../docs/upstream/README.md) holds the document for each.
The continuation is the Superpowers pack's to have, and the check-path fix is a
change of one string per formula. The context-path wording, four words in each
of two prompts and their reviewer prompts' path, the root-record wording of
three more, the convoy review's artifact root, the validator of the convoy
review and of `implement`, and the worker role's exception and park are
upstream's to have as well; by the operator's decision they are not yet
staged, so `docs/upstream/` holds no document for them. Two more pieces are
upstream's to have: the parking paragraph and the convoy review's hold on a
failed drain, supplied by the WeForge pack's `prepare-review`. By the operator's
decision this change prepares no contribution for either. Each retires at the pin
bump that takes upstream's answer. Upstream's prompts describe many
gated artifacts in the root-record shadow's unnamed form; the pack copies only
the three the continuation runs with its separate drain, and the same-session
drain's `implement-item` keeps upstream's sentence. When a pin bump takes
upstream's fix, this pack's copy of that piece retires.

## Keeping the copies in step

`upstream.toml` names the gascity-packs repository and the commit the copies are
taken from, and lists each copy with its upstream path and the SHA-256 of
upstream's file at that commit. Each formula copy's header names the same
commit; a prompt copy carries no header, since a Markdown prompt's `#` line is
a heading, and the fragment copy carries none either, since its first line
must open its definition. Every file under `assets/` and
`template-fragments/` must be in the record. A copy substitutes one string,
appends one paragraph, or both, as its record says. The tests remove the
recorded appended paragraph and undo the recorded substitution where present,
then require the digest to equal the record's, so that a copy holds no
difference nobody chose. The WeForge pack
keeps a record of its own, and a test requires both records to name one commit.

A pin bump of the gascity packs rewrites both records at once. The
[delivery procedure](../../docs/delivery.md) gives the steps.
