## Findings

1. The authoritative state is stale and contradicts the assessed commit.

Issue and evidence: The record declares itself authoritative, but says Method source work has not started and Tasks 1–3 remain next ([docs/roadmap.md:3](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:3), [docs/roadmap.md:15](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:15), [docs/roadmap.md:59](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:59), [docs/roadmap.md:170](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:170)). The subordinate plan likewise says implementation has not started ([docs/plans/WM-19.md:8](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/plans/WM-19.md:8)). At `4e0e42e`, Tasks 1 and 2 are plainly implemented: `routing.toml` exists and the retirement check verifies the deleted runtime surfaces ([routing.toml:1](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/orchestrate/routing.toml:1), [check.py:94](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/check.py:94)).

Improvement: Reconcile the roadmap’s current summary, WM-19 row, checkpoint, and exact next action, plus the plan status. Record Tasks 1–2 as implemented at `4e0e42e`, this assessment and representative-path limits, and Task 3/repairs as next. Preserve the distinction between implemented, integrated, and shipped; do not claim integration or delivery.

Verification: A fresh `$progress`/`/progress` inspection should derive the same state and next action from Git and the record without knowing this session.

Blocks proceeding: **Yes.** Replication must not begin from an authoritative record that directs already-completed work.

2. The current checks guide still gives runtime-era dispatch instructions, and the passing retirement check cannot detect that defect.

Issue and evidence: “WM-12 prepared-execution cases” is presented as current before the document’s historical boundary, yet tells readers to inspect “dispatch requests” and uses a “run endpoint” ([checks/README.md:35](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/README.md:35), [checks/README.md:57](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/README.md:57), [checks/README.md:64](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/README.md:64)). The historical marker begins only at line 99. The retirement scan omits `checks/README.md` and does not guard dispatch-request/checkpoint vocabulary ([check.py:94](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/check.py:94), [check.py:97](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/check.py:97)). Consequently the maintained check passed despite this residual obligation.

Improvement: Either adapt the still-useful WM-12 scenarios to inspect native calls or CLI prompt/argv/output artifacts, or move them below the historical boundary. Extend the focused retirement guard to cover current verification instructions without rejecting explicitly historical evidence or negative checks such as “no `weforge-run` on PATH.”

Verification: The package check should fail when a current recipe is mutated to require a dispatch request, `--once`, an advance checkpoint, or a runtime receipt, while continuing to permit clearly delimited historical sections.

Blocks proceeding: **Yes.** This directly violates Task 2’s documentation-removal requirement and can send later qualification work down the retired path.

3. The routing check under-validates the launch contract it claims to protect.

Issue and evidence: Delegation requires workspace selection, prompt-on-stdin, JSON event capture, last-message handling, and launch metadata ([routing.md:71](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/weforge-superpowers/references/routing.md:71)). The check asserts only executable name, bypass flag, and the model/effort placeholders ([check.py:84](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/check.py:84)). Removing Codex’s `--cd`, `--json`, `--output-last-message`, output-directory placeholder, or terminal `-` would still pass.

The present configuration is correct, and the representative launch confirms its Codex shape exactly ([launch.txt:1](/tmp/fix1-review.16wS/launch.txt:1)).

Improvement: Add small semantic assertions for the documented launch interface and reject unknown placeholders. Preserve editable tiers, Method-commit configuration, bypass flags, and the absence of a runtime/configuration service; this needs no new executable validator.

Verification: Focused mutation cases removing each essential argument should fail, while the current Codex and Claude entries pass.

Blocks proceeding: **No, independently.** The actual prefix works and was exercised, but the guard should be strengthened during the required repair.

4. Current state and shipping guidance still mandate “receipts.”

Issue and evidence: Durable state correctly says no receipt is required ([durable-state.md:3](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/weforge-superpowers/references/durable-state.md:3)). Current material nevertheless retains “receipt-only updates,” requires delivery facts “as separate receipts,” and tells ship to inspect existing receipts ([docs/roadmap.md:9](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:9), [docs/delivery.md:7](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/delivery.md:7), [docs/delivery.md:52](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/delivery.md:52), [ship/SKILL.md:41](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/ship/SKILL.md:41)). Even without a schema, this preserves receipt terminology as a current obligation.

Improvement: Use “evidence,” “record entries,” or “target readback” in current instructions. Preserve separate source acceptance, consumer integration, placement, qualification, interruption inspection, and historical receipt accounts; do not add replacement receipt artifacts.

Verification: Current skills, roadmap summary, and pre-`# History` delivery procedure should contain no receipt obligation. A shipping walkthrough should recover solely from the authoritative record, Git, target state, and ordinary logs.

Blocks proceeding: **Yes.** “No receipts” is a required outcome, not merely an implementation preference.

5. The retired unified design identifies itself as current.

Issue and evidence: The top-level README correctly calls `docs/designs/weforge-method.md` historical ([README.md:75](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/README.md:75)), but that document calls itself the “architectural specification for the current objective” and its runtime/protocol-v2 design the “current contract” ([weforge-method.md:3](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/designs/weforge-method.md:3), [weforge-method.md:11](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/designs/weforge-method.md:11)).

Improvement: Put an explicit historical/superseded banner at the document’s top, linking to `orchestration-without-runtime.md`. Preserve its body as historical evidence.

Verification: Opening the document directly—not through README—must immediately establish that none of its runner protocol is current procedure.

Blocks proceeding: **Yes.** Historical material is not clearly marked at its own entry point.

## Overall verdict

**REPAIR BEFORE PROCEEDING.**

The core design is otherwise coherent:

- The delegation instructions are sufficient for tier selection, independent effort, native-versus-command choice, argv filling, prompt/output capture, failure without substitution, and Codex plugin-skill resolution.
- The launch-array shape is the simplest sufficient configuration. Fresh output directories are justified by inspectability; the Codex resolver is justified by a documented active defect and has retirement criteria.
- Converge, orchestrate, and ship agree on authority: converge grants integration but not deployment, orchestrate supplies default authority to the established delivery target, and composed ship cannot invent missing permission.
- `durable-state.md` is appropriately declarative rather than replacement machinery.
- The representative Claude path demonstrates in-session continuation, exact Codex CLI routing, independent review, repair, scoped re-review, integration, delivery, and target readback.
- `python3 methodologies/superpowers/checks/check.py` passed all reported validations.

Inspection limits: I assessed `f355b6a..4e0e42e` at exact HEAD `4e0e42e`, the WM-19 decision sections, relevant skills/references/checks/documentation, the supplied event summary, both successful reviewer launch directories, and fixture Git/target state. I did not run new live agents, Babbie’s `tests/run`, Gazette checks, installation/placement, or the remaining Task 3 matrix. The supplied path is one Claude coordinator using Codex CLI reviewers; it does not qualify the Codex-caller, Claude-delegate, native-subagent, long-running, earlier-endpoint, decision, or unavailable-selection cases. No files were edited.