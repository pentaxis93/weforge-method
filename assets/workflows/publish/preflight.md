This is the WeForge `publish` helper's preflight for the delivered change. The merge
waits for the operator unless the city's `[autonomy]` sets `merge = "factory"`.
Preserve the helper's
inputs `final_report={{final_report}}`, `push={{push}}`, and
`open_pr={{open_pr}}`. The build pointer preserves both action flags.
A helper invoked with either flag disabled must fail closed
with an explicit reason; it cannot pass its merge gate as a no-op.

Resolve the helper's own workflow root using this step's `gc.root_bead_id`.
Read the private JSON handoff at `<final_report>.publish-context.json`; require
`caller_root`, `part`, `convoy`, `artifact_root`, and `slug`. Record them on
the helper root as `weforge.publish.caller_root`, `weforge.publish.part`,
`weforge.publish.convoy`, `weforge.publish.artifact_root`, and
`weforge.publish.slug`. Verify `slug` from the part's own labels: its
one label other than `member:*` is the slug; fail preflight if there are none
or several, or if the handoff slug differs. Cross-check against a city epic
only when one exists; a mismatch or ambiguous city epic fails preflight. A
part without a city epic can publish and need not have a local parent.
Missing or ambiguous handoff context fails preflight. Read the final report and the
calling build's workflow-root metadata. Keep the helper root and calling
build root distinct. All proposal and merge records belong on the helper root; the caller copies them back only after helper success.

Require a successful finalization, approved review, complete implementation
and trace evidence, and repair status `not_needed` or `approved`. Any failed
implementation drain is a refusal, even if a later repair or final report claims
success. A blocked, failed, or repairable continuation stays failed: preserve
`gc.outcome=fail`, `gc.build.status=blocked`, `gc.failure_class`, and `gc.restart.*`.
Missing or contradictory evidence fails preflight; do not manufacture approval.
Trace evidence is complete when each hash the trail cites matches bytes
preflight reads: the file at the cited path, or, where the convoy review
rewrote that file at a later attempt, one of the attempt copies its lanes keep
beside it, `<name>.attempt-<attempt>.md` in the same directory as a cited
`<name>.md`. A cited hash that matches neither is `trace_evidence_missing` and
fails preflight; a hash is never taken as verified unread.

Every forge operation uses the `weforge-forge` command, with `--repo`
pointing at the repository being delivered. Use `weforge-forge default-branch` to learn
the target, and validate repository identity, credentials, branch policy,
collisions, and sanitized title/body before publication. Public text names the
delivered change by its part's slug label, carried as `weforge.publish.slug`;
store identifiers stay in internal metadata. Never substitute a fixed change
name, the pack name, or a bead ID for that slug.
Never publish implementation work directly to the default branch. Only the
later `weforge-forge merge` may advance that target, by fast-forwarding a proposal.
A refused forge operation is a blocker, never permission to bypass the contract.

The final tree must pass the project's checks from its `AGENTS.md`
`Checks:` line, with their commands, results, and exact commit recorded. Run
these checks after `push` builds the delivery worktree, before
`weforge-forge propose`; rerun them in `open-pr` if the tree changed. Missing checks, a failure, an unresolved rebase
conflict, or a diff containing unrelated work refuses delivery. Read the final
diff against the default branch and verify it contains only this change.
Preflight validates context and policy; it does not change source files.
