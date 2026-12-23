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
If finalize recorded a failed or blocked build, or any implementation drain
failed, record that no-op and then use the handler below, since a no-op cannot
turn such a build into a passing one. Otherwise close only after the explicit
no-op is recorded in both places.

For enabled publication, require successful finalization and approved review;
a failed drain, missing evidence, or an unapproved repair fails publication.
When these requirements fail, record the blocked publish reason and use the
handler below without launching the helper.
Both actions must be enabled for the propose-and-merge helper to succeed.
Do not ask for another operator confirmation or change a disabled action flag.
Do not perform forge operations in this pointer.

Before launch, read the repository part's own labels. Its one label other
than `member:*` is the delivered feature's slug; fail publication if there are
none or several. Cross-check this slug against a city epic only when one exists;
a mismatch or ambiguous city epic fails publication. A part without a city
epic can publish. Record the slug as `weforge.publish.slug` on the build root
and this step; never substitute a bead ID, the pack name, or a fixed feature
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
publication. The helper's terminal outcome is its root's close: closed with
`gc.outcome=pass` is success, and closed any other way is failure. An open
helper root has no outcome, whatever it records: a parked helper records
`gc.build.publish_status=parked` and `gc.build.publish_action=failed` on its
open root and is resumed in place, so a park is neither success nor failure
here. Keep this step open while the helper root is open, through any park,
and record nothing on the build root for a park.
Wait for the helper root's close in the foreground, as your role's rule on
waiting says, since a claimed worker quiet at its prompt for 90 seconds is
drained: one bounded call at a time, with your command tool's timeout above
it,
`timeout 540 bash -c 'set -o pipefail; while s=$(timeout 60 gc bd show "$0" --json | jq -er ".[0].status"); do test "$s" = closed && exit 0; sleep 30; done; exit 2' <helper root>`.
Exit 0 is the root's close. Exit 124, the call's timeout, means the root is
still open: call it again, through any park, however long it takes. Exit 2
means the root could not be read, which is no outcome of the helper: find
why, and call it again once the root reads.

A helper that succeeds ended in one of two ways, and `gc.build.publish_reason`
on its root says which: `merged`, the factory merged the proposal; or
`proposed`, the city's factory does not merge and the reviewed proposal waits
for its owner. Both are success. On helper success, require its passing merge
check and copy `weforge.forge.propose.id` and `weforge.forge.propose.revision`
to the build root and this step, and, where the helper merged,
`weforge.forge.merge.merged_commit`. Record
`gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
`gc.build.publish_reason=<merged or proposed, as the helper root records>`,
`gc.build.publish_remote_status`,
`gc.build.publish_recorded_at=<UTC timestamp>`, and
`gc.build.publish_artifact_path=<publish result artifact path>` in both places,
using the helper's durable result artifact.

Then, as the last act of the success path, after those records are copied and
before this step closes, run `gc weforge-method close build <build root>` and
record its standard output on the build root as `weforge.close.output` and its
exit status as `weforge.close.status`. A close that fails or exits nonzero is
recorded the same way and never changes this step's passing close. Run the close once: a
recorded `weforge.close.status` means it ran, and this step never runs the close
again. For a helper that ended at `proposed` the command closes nothing: it
writes the wait's record on the part and prints `waits:`, and this step closes
passing as it does after a merge.

On helper failure, its root closed with neither a confirmed merge nor a passing
end at `proposed`, copy its refusal
or error and use the handler below, which also covers an exec gate that failed
after the merge prompt completed. Never run or relaunch the merge. Close only
after the action or failure and required metadata are recorded on both build
root and step.

## Every failure closes this step failed

Use this handler for every outcome of a required or attempted publication that
is neither a confirmed merge nor a proposal that waits for its owner: a blocked, failed, or repairable continuation, with
publication enabled or not; a continuation that passed over a failed drain; a
slug or handoff that cannot be established; a helper whose root closed failed;
and an exec gate that failed after the merge prompt completed. A passing build
whose two actions were both disabled is not such an outcome: its explicit
no-op, recorded in both places, is its passing close. A parked helper, its
root open, has no outcome yet and never takes this handler. The workflow's
outcome is taken from this step's own close, not from the build root's
metadata, so this step must carry the failure.

1. Record `gc.build.publish_reason=<machine-readable reason>`,
   `gc.build.publish_recorded_at=<UTC timestamp>` and
   `gc.build.publish_artifact_path=<publish result artifact path>` on the build
   root and this step. When publication was enabled, record
   `gc.build.publish_status=failed` and `gc.build.publish_action=failed`, with
   the helper's push and merge records when a helper ran; when both actions
   were disabled, keep this base's no-op vocabulary. Preserve
   `gc.build.status=blocked`, `gc.failure_class` and `gc.restart.*` where
   finalize recorded them, and record `gc.outcome=fail` on the build root.
2. Mail once. Read `weforge.forge.merge.refusal_mail_sent` on the helper root
   when a helper was launched, and `weforge.publish.failure_mail_sent` on the
   build root. If either is `true`, send no second mail. Otherwise send exactly
   one `gc mail send mayor --notify --dedup weforge.publish.failed:<build root id>` with
   the delivered feature's slug in the subject, read from the part's labels when
   `weforge.publish.slug` was not yet recorded, or the rig and the artifact
   root when no part can be identified, and in the body the proposal, or that
   none was recorded, and the terminal reason; keep bead IDs out of the mail.
   Then record `weforge.publish.failure_mail_sent=true` on the build root, and
   `weforge.forge.merge.refusal_mail_sent=true` on the helper root when one
   exists.
3. Close this step with `gc.outcome=fail`, after the records above. Never close
   this step with `gc.outcome=pass` unless a confirmed merge, or the helper's
   end at `proposed`, is recorded in both places, or both actions were disabled and finalize recorded a passing
   build with every drain passed, whose explicit no-op is the passing close.
   Leave a failed merge parked; never run or relaunch it.
