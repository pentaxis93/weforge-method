This is the WeForge pointer for the `build-from-review-base` publish stage used
by `build-from-convoy`. Read `push={{push}}`, `open_pr={{open_pr}}`, the current
step's `gc.root_bead_id`, and the finalized continuation outcome on that build
root. Keep this base's `not_published` vocabulary.

When neither action is enabled, write a publish result artifact under the
workflow artifact root and record `gc.build.publish_status=not_published`,
`gc.build.push_status=not_pushed`, `gc.build.pr_status=not_opened`, and
`gc.build.publish_reason=push=false and open_pr=false; publishing not authorized`
on the build root and this step. Also record
`gc.build.publish_recorded_at=<UTC timestamp>`,
`gc.build.publish_artifact_path=<publish result artifact path>`, and
`gc.build.publish_remote_status`. Preserve `gc.outcome=fail`,
`gc.build.status=blocked`, `gc.failure_class`, and `gc.restart.*` if finalize
recorded them. Disabled publishing cannot turn a blocked, failed, or repairable
continuation into a passing workflow. Close only after recording the no-op in
both places.

For enabled publication, require successful continuation finalization and a
review that approved or explicitly allowed publication, complete implementation
evidence, and repair status `not_needed` or `approved`. A failed drain remains
a blocker even when a repair was self-reviewed or finalize claimed success.
Record a failed publish reason and preserve failure and restart metadata when
these requirements fail. Both action flags must be enabled for helper success;
preserve their values and do not ask for another operator confirmation.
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
(the part's slug label). Resolve these from the build inputs and decomposition evidence; missing or ambiguous
context fails publication. Keep this handoff out of public proposal text.

Launch the pack's `publish` helper in the same rig and city, with
`gc --city "$GC_CITY" sling <rig>/gc.run-operator publish --formula --var final_report=<absolute-report-path> --var push={{push}} --var open_pr={{open_pr}}`.
Record its root as `weforge.publish.helper_root` on the build root and this
step. Reuse the same helper on recovery; never relaunch a failed merge or make
a duplicate helper. Keep this step open until the helper has a terminal outcome.

Only after helper success and a passing merge check, copy
`weforge.forge.propose.id`, `weforge.forge.propose.revision`, and
`weforge.forge.merge.merged_commit` to the build root and this step. Record
`gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
`gc.build.push_status=pushed`, `gc.build.pr_status=merged`,
`gc.build.publish_reason=merged`, `gc.build.publish_remote_status`,
`gc.build.publish_recorded_at=<UTC timestamp>`, and
`gc.build.publish_artifact_path=<publish result artifact path>` in both places.
On helper failure, copy its refusal or error, record failed publish, push and
PR statuses with the blocked publish reason, timestamp, artifact path, and
`gc.outcome=fail` on both root and step; preserve `gc.build.status=blocked`,
`gc.failure_class`, and `gc.restart.*`. Leave the failed merge parked.
Before closing a failed helper result, inspect that helper root's
`weforge.forge.merge.refusal_mail_sent`. If it is not `true`, send one
`gc mail send human` with the delivered change's slug in the subject and the
proposal (or that none was recorded) and terminal failure reason in the body;
keep bead IDs out of the mail. Then record
`weforge.forge.merge.refusal_mail_sent=true` on the helper root. If it is
already `true`, send no second mail. This fallback also covers an exec gate
that failed after the merge prompt completed. Never run or relaunch the merge.
Close only after the action or blocked reason and all outputs are recorded in both places.
