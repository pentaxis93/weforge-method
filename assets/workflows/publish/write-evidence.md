Write the delivered feature's evidence before `push` can make or update a proposal.
Resolve this helper's workflow root from the step's `gc.root_bead_id`; keep it
distinct from the calling build. Read `final_report={{final_report}}`, the final
report the helper was launched with, and the helper root's
`weforge.publish.slug`, recorded by preflight. Missing or ambiguous input
refuses the attempt naming the missing key; never invent a report or slug.

Write
`<city>/.gc/runtime/packs/weforge-method/evidence/<slug>/publish-<helper root id>/evidence.md`,
where `<city>` is the city's root, `$GC_CITY`, making the directory when it is
absent, as the final report's text with its YAML front matter and its trace
removed, including any trace section in the body.
Keep the report's substantive account, verification, risks and rollback notes.
Name the feature by its slug. Remove every store ID: the build root, convoy,
part, tasks, beads and sessions are named by what they are, never by their IDs.
Do not replace a store ID with another store ID, and do not copy private handoff
context or credentials into the text.

`push` commits this text at `docs/evidence/<YYYY-MM>-<slug>.md` and commits
none of the build's own files. Keep a relative link only when its target,
read from `docs/evidence/`, is a file of the delivered tree, such as a record
the feature adds or one already on the default branch. Write every other
relative link as its target in a code span, with no link: a link to the
build's `requirements.md`, plan, `tasks.md` or a report becomes that file's
name in a code span. Links with a URL stay as they are.

The destination never derives from `weforge.publish.artifact_root`: a part
made by `gc weforge-method derive` may carry an artifact root in the rig's
checkout. Never write the evidence into the artifact root, the delivery
worktree or the checkout. Record
`weforge.publish.evidence_path=<that absolute path>` on this helper root.
The exec gate runs `weforge-evidence-check --bead <step>`: it refuses a path
that is not absolute or not under
`<city>/.gc/runtime/packs/weforge-method/evidence/`, and reports every
remaining store ID with its line number; it discovers prefixes from every
scope of this city, including the city itself.

On a repair attempt (`gc.attempt` above 1), read the check errors in
`gc.attempt_log` on this loop's control bead, the dependent of the iteration.
Read the recorded evidence file and repair each named ID in place, retaining
its substantive report text. Do not rewrite from the original report and
reintroduce a removed ID. Keep the evidence path recorded on the helper root.
Close the attempt with its runtime outcome after recording the path; the gate
must pass before `push` is eligible. The formula allows three bounded attempts.
