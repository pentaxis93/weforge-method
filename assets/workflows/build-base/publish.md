This is the WeForge pointer for the `build-base` publish stage used by
`superpowers-build`. Keep this base's publish output contract. Read the current
step's `gc.root_bead_id`, the build root, its final report path, and publishing
intent `push={{push}}`, `open_pr={{open_pr}}`.

When both actions are disabled, write a publish result artifact under the
workflow artifact root, record `gc.build.publish_status=noop`,
`gc.build.publish_action=noop`, and
`gc.build.publish_reason=push=false_open_pr=false` on the build root and this
step. Record `gc.build.publish_remote_status`,
`gc.build.publish_recorded_at=<UTC timestamp>`, and
`gc.build.publish_artifact_path=<publish result artifact path>` there too.
Close only after the explicit no-op is recorded in both places. Preserve a
failed or blocked finalization; a no-op cannot turn it into a passing build.

For enabled publication, require successful finalization and approved review;
a failed drain, missing evidence, or an unapproved repair fails publication.
Both actions must be enabled for the propose-and-merge helper to succeed.
Do not ask for another operator confirmation or change a disabled action flag.
Do not perform forge operations in this pointer.

Before launch, read the repository part's own labels. Its one label other
than `member:*` is the delivered change's slug; fail publication if there are
none or several. Cross-check this slug against a city epic only when one exists;
a mismatch or ambiguous city epic fails publication. A part without a city
epic can publish. Record the slug as `weforge.publish.slug` on the build root
and this step; never substitute a bead ID, the pack name, or a fixed change
name. Write a private JSON handoff beside the resolved final report at `<final_report>.publish-context.json`, containing
`caller_root` (this build
root), `part` (the repository part), `convoy` (its ordered implementation
convoy), `artifact_root` (the durable build artifact directory), and `slug`
(the part's slug label). Obtain the part and convoy from the build's input and decomposition evidence; fail if they
cannot be identified. This handoff gives the targetless helper its context
without adding formula variables. Keep it out of public proposal text.

Launch the pack's `publish` helper in the same rig and city, with
`gc --city "$GC_CITY" sling <rig>/gc.run-operator publish --formula --var final_report=<absolute-report-path> --var push={{push}} --var open_pr={{open_pr}}`.
Record its root as `weforge.publish.helper_root` on the build root and this
step. Reuse that helper on recovery; never launch a second copy or relaunch a
failed merge. Wait for the helper's terminal outcome; launching it is not
publication. Keep this step open while the helper is running.

On helper success, require its passing merge check and copy
`weforge.forge.propose.id`, `weforge.forge.propose.revision`, and
`weforge.forge.merge.merged_commit` to the build root and this step. Record
`gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
`gc.build.publish_reason=merged`, `gc.build.publish_remote_status`,
`gc.build.publish_recorded_at=<UTC timestamp>`, and
`gc.build.publish_artifact_path=<publish result artifact path>` in both places,
using the helper's durable result artifact. On helper failure, copy its refusal
or error and record `gc.build.publish_status=failed`,
`gc.build.publish_action=failed`, a machine-readable `gc.build.publish_reason`,
timestamp, artifact path, and `gc.outcome=fail` in both places; leave the merge
parked. Before closing a failed helper result, inspect that helper root's
`weforge.forge.merge.refusal_mail_sent`. If it is not `true`, send one
`gc mail send human` with the delivered change's slug in the subject and the
proposal (or that none was recorded) and terminal failure reason in the body;
keep bead IDs out of the mail. Then record
`weforge.forge.merge.refusal_mail_sent=true` on the helper root. If it is
already `true`, send no second mail. This fallback also covers an exec gate
that failed after the merge prompt completed. Never run or relaunch the merge.
Close only after the action or failure and required metadata are recorded on both build root and step.
