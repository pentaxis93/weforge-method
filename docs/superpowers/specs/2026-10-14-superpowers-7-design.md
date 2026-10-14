# Superpowers 7 support: native Superpowers with thin answers

## Intent

Support Superpowers 7 by running it as its maintainers publish it. The caller
wants to use native Superpowers (its approvals, its brainstorming, its
sessions, its specs and plans) and judge later, with more experience, whether
any adjustment is needed. The integration keeps only answers to questions
Superpowers itself leaves open and the facts a WeForge environment has to
supply. The rules that override Superpowers' behaviour are deleted outright,
leaving no note of what they said.

The integration must also show when an upstream update stops supporting an
answer it still gives. Superpowers now updates itself in both harnesses
(obra's `superpowers-marketplace` in Claude Code with auto-update, obra's Git
marketplace in Codex), so the major-version pin no longer protects anything:
it fails on every major release and passes when a minor release breaks an
answer.

## Decisions

Kept, unchanged in substance:

- Partner: the caller.
- Base branch: the repository's default branch.
- Finishing: "Push and create a Pull Request" (on Radicle, a patch), opened
  without stopping to ask.
- Worktrees: an isolated worktree, created at the configured worktrees
  directory when the Workspace section names one.
- Delegation: Superpowers' cheap, standard and most capable models map to the
  tiers in `agent-types.toml`, launched as working.md says today.
- Design research: consult a `library` skill when one is installed.
- Ship's review uses superpowers:requesting-code-review and
  superpowers:receiving-code-review; merging and delivering are routine.

Deleted:

- Approvals: the "present and continue once its reasoning holds" rule, and both
  checkpoint rules. Superpowers' own approval gates apply.
- Sessions: every rule that runs a stage in a fresh session, supervised by the
  brainstorming session, including stage relaunch on questions and the Codex
  launch's resolution of stage skills.
- Execution method: the pre-supplied "subagent-driven" answer. writing-plans
  asks the caller, as it does natively.
- Specs and plans as working files: every rule that keeps
  `docs/superpowers/specs/` and `docs/superpowers/plans/` off the default
  branch, including reshape's removal of them and ship's `Working files:`
  record. From now on they merge like any other file. Nothing already merged
  changes.
- The final-review glue: finishing no longer records subagent-driven
  development's final review on the patch. Ship reviews the reshaped patch
  under its existing general rule (it skips its review only when its own
  identity or a repository delegate has accepted the same change).

Moved:

- Discarded work is deleted, not archived. The paragraph leaves working.md.
  The WeForge skills already state the rule where they discard something
  (reshape's temporary copies, radicle's patches that will not be merged,
  ship's worktree after delivery). weforge:radicle's "Patches that will not be
  merged" section gains the two cases only working.md covered: deleting the
  abandoned patch's branch and worktree, and leaving and reporting something
  that another session may still be using. ADR 0011 remains the rationale.

Added:

- An upstream contract, `methodologies/superpowers/contract.toml`, listing the
  upstream instructions the kept answers depend on, by skill:

  | Skill | Must contain | Answer that depends on it |
  |---|---|---|
  | subagent-driven-development | `fast, cheap model`, `standard model`, `most capable available model` | Delegation |
  | using-git-worktrees | `declared worktree directory preference` | Worktrees |
  | finishing-a-development-branch | `Push and create a Pull Request` | Finishing |
  | brainstorming | (the skill exists) | Design research |
  | writing-plans | (the skill exists) | Design research |
  | requesting-code-review | (the skill exists) | Review in ship |
  | receiving-code-review | (the skill exists) | Review in ship |

- The route checks the contract in every session of a connected project. It
  reads the Superpowers copy that the harness running the route has enabled,
  not other versions left in the plugin cache. A missing Superpowers
  installation, a missing skill or a missing phrase produces a notice naming
  each failed entry and the answer it supports, which the session reports to
  its caller before doing any work, as with the route's other notices. A
  methodology without a contract file is not checked.
- The installation check drops `SUPERPOWERS_MAJOR` and checks the contract
  against each harness's enabled Superpowers in its place.

## Changes by file

Integration (`methodologies/superpowers/`):

- `working.md`: keep Partner, Delegation, Worktrees and Base branch; delete
  Approvals and Discarded work; drop "(major version 6)".
- `brainstorming.md`: keep Design research only, carrying citations into the
  spec; delete Checkpoints, Specs and Sessions.
- `planning.md`: keep Design research only; delete Planning checkpoint, Plans,
  Execution method and Sessions.
- `execution.md`: delete the file and its line in `routes.toml`.
- `finishing.md`: keep the finishing choice and "Opening the patch"; delete the
  rulings-and-review recording and Sessions.
- `ship.md`: keep Review in ship and Merging and delivering; delete Specs and
  plans and Sessions.
- `contract.toml`: new, as above.
- `README.md`: describe the thinner integration; replace "supports major
  version 6" with the contract; delete the Workflow section's session and
  checkpoint text and the qualification scenarios that test deleted rules
  (Architectural work's stage launches, Review after reshape, Stage question,
  Checkpoint correction, and the working-file and recorded-review parts of
  the others); add a scenario where a contract phrase is missing and the
  session reports the notice.
- `checks/check.py`: assert only the answers that remain, and validate
  `contract.toml`.

WeForge package (`weforge/`):

- `skills/reshape/SKILL.md` and `references/editing.md`: delete the removal of
  a methodology's working files and its `Working files:` handling.
- `skills/ship/SKILL.md`: delete the `Working files:` record and the
  no-working-file confirmation; keep the review rule.
- `skills/radicle/SKILL.md`: add the abandoned branch and worktree, and the
  leave-and-report case, to "Patches that will not be merged".
- `skills/documentation/SKILL.md`: drop the design and execution plan from the
  working files it says are deleted.

Loader and checks:

- `loader/skills/method/route`: read the selected integration's
  `contract.toml` when present and print the notice described above.
- `loader/checks/check.py`: cover a satisfied contract, a missing phrase, a
  missing skill, a missing Superpowers installation and a methodology without
  a contract.
- `checks/check.py`: drop the rule that skips and forbids links to
  `docs/superpowers/specs` and `docs/superpowers/plans`.
- `checks/installation.py` and `checks/check_installation.py`: replace the
  major-version checks with the contract check.

Decisions and direction (edited in place to state the decisions as they now
stand, since all are Proposed):

- ADR 0004: an integration states the upstream instructions it depends on in
  a contract that the route checks; delete the working-files statement.
- ADR 0009: the integration answers Superpowers' open questions through files
  read at the moment each applies; delete the approvals, checkpoints, sessions
  and recorded-review decisions and the context that argued for them.
- ADR 0011: delete the specs-and-plans sentence; name the skills that carry
  the rule.
- ADR 0013: the installation check verifies the contract, not a major version.
- `docs/roadmap.md`: current capabilities without stage sessions or
  working-file removal; the contract check among them.

## Verification

- `python3 checks/check.py` passes.
- `python3 checks/installation.py` passes on Babbie with Superpowers 7.0.0
  enabled in both harnesses.
- In a connected project, a fresh session's route prints no contract notice
  with Superpowers 7.0.0, and prints one naming the entry when a fixture copy
  of Superpowers lacks a contract phrase.
- `git grep -n -E '[Cc]heckpoint|supervising|supervises|Working files|reasoning holds|SUPERPOWERS_MAJOR'`
  finds nothing outside this spec and its plan.

## Out of scope

- Behaviour evals (`claude plugin eval`): revisit after the caller has used
  native Superpowers.
- `weforge-commons/.claude/settings.json`, which still enables
  `superpowers@claude-plugins-official`: a separate change in that repository.
- Projects that commit `.weforge/method.toml` without the pointer: unchanged.
