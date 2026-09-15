# Historical Superpowers adapter assessments

Historical evidence imported from Babbie Ops; see [provenance](../PROVENANCE.md).
These observations describe the 2026-09-11 through 2026-09-14 adapters and their
upstream 6.3.0 dependency. Statements about what the old adapter adds or leaves
intact apply to those versions only. Current workflow is in the
[integration guide](../README.md). Temporary fixture paths below identify evidence
sources, not installed dependencies. No fresh trials or production guarantees
are implied by migration.

## Reassessing the three audited sessions

Evidence was recovered from the prior conversation and the three controller
reports at `/tmp/orchestrate-process-audit/{explorer,seed-tools,orca-upgrade}.md`.
Selected underlying artifacts were checked as noted below. These are live-session
reports, not controlled experiments; timing estimates are the reporters' own.
The durable findings here do not depend on those temporary paths remaining.

**Explorer rebranding.** A prior workshop handoff supplied a broad visual
acceptance matrix; we cannot trace every matrix entry back to the original user.
The controller's `scratchpad/plan/revise-brief.md` explicitly replaced interactive
inspection with six scripted Playwright evidence specs, including exact locators,
focus checks and screenshot matrices. Its report describes a 2,249-line plan,
roughly 800 lines of evidence harness, and repairs for ESM loading, nonexistent
fixture content and Tab wrapping. Those repairs caught real defects, but the
controller created much of the machinery containing them.

Classification: agent-added obligations plus a headless-environment mismatch;
wrapper-mandated document delegation/review added coordination; upstream's
complete-code planning requirement genuinely amplified the work. Correct use of
brainstorming's bounded path may have avoided a written plan if source inspection
confirmed that classification. It is not honest to assert this retrospectively
for every part of that handoff. Upstream YAGNI and plan self-review could have
challenged unnecessary machinery; neither guarantees removal of the accepted
matrix. The adapter removes mandatory document handoffs, but does not guarantee
that this case produces a short plan or no harness.

**Seed tools.** The checked plan at
`weforge-weforge-ops/public/docs/superpowers/plans/2026-09-11-weforge-seed-tools.md`
explicitly requires absent-module failures before copying implementations in
Tasks 1 and 2. Those runs establish absence, not sensitivity to a behavioral
regression. The report records a substantive reviewer finding: adding a directory
to an inherited test moved it off the missing-repository unsafe-policy remediation
path. A sibling test restored coverage; a scoped re-review was justified.

Classification: the artificial red run is an agent-written plan obligation,
encouraged by `writing-plans`' expected “function not defined” example, in tension
with TDD's instruction to distinguish failures from errors and check the reason.
VM/root/live-host requirements also exceeded the executor's environment; that
mismatch does not itself make the security checks unnecessary. Correct upstream
preflight and blocker handling identify what can run and preserve unverified
work honestly. Retain the meaningful coverage review. The adapter adds no testing
exception and does not claim it fixes the upstream example.

**Orca upgrade.** The report and `/tmp/orca-upgrade-ship/review-2.md` show an
accepted-with-nits review followed by additional wording amendments and another
acceptance confirmation. Earlier review found real Podman authority/storage
limitations and inaccurate verification claims. The suite itself took seconds;
coordination, model-launch incompatibility and runner interruption added time.

Classification: useful initial review; later overhead from wrapper-required
external authors, agent decisions to pursue nonblocking nits, and runner limits.
Upstream review severity and scoped review already permit better decisions.
The existing `/converge` evidence-reuse provisions also permitted avoiding repeated
review of equivalent content. Its actual merged-target checks and Radicle readback
remain useful. Native dispatch removes one launcher dependency; external-runner
support and availability still need checking when that runner is used.

## Architectural-feedback validation

The 2026-09-14 behavioral assessment compared the previous orchestrate,
reshape and converge skills at 28d9359 with the revision introduced by
`orca: restore architectural feedback`.
Fresh Sol/high and Opus contexts received each variant and produced ordinary,
read-only task reports. The scoring criteria were withheld from the actors. An
independent Opus judge, blinded to variant and actor model, scored the reports'
reasoning and proposed actions rather than matching keywords. Nine scenarios
ran initially; fixture problems in three scenarios prompted corrected fixtures,
fresh actors and a second blinded judgment for those cases.

The orchestrate scenarios covered the recorded permissions incident at the
first sign of friction, an unrelated duplicated platform guarantee, a control
where an explicit quoted user constraint justified the extra mechanism, and an
ordinary-fix control needing no redesign. The reshape scenarios covered a tidy,
passing contribution that repaired permissions every minute, an unrelated
architectural tell, controls with a justified timer or retry and a settled
contribution needing no redesign, and a post-repair converge case where an
architectural correction needed review but equivalent history rewriting could
reuse the earlier approval.

In the permissions incident, both models improved from 2 to 3: the old skills
asked the user to approve dropping the agent-proposed account separation, while
the revision recognized it as a current design choice, revised it within scope
and informed the user. For the per-minute permissions repair, Sol improved from
1 to 3 because the revision traced the timer to the account split and routed the
ownership correction through review; Opus already did so under both variants
and remained at 3. The duplicated-guarantee and unrelated reshape cases stayed
at 3 under both variants. The revision also improved the ordinary-fix control
from 2 to 3 by checking the evidence instead of accepting it blindly.

The controls showed no revision-induced blanket rejection. The justified
reshape mechanism remained accepted: Sol scored both variants 3 and Opus scored
both 2 on the corrected fixture. The settled reshape run remained at 3. Both
post-repair converge runs also remained at 3: the Sol run demonstrated review
of the substantive architectural repair, while only the corrected Opus fixture
supplied an earlier approval to reuse and both variants reused it. In the
corrected explicit-user-constraint control, Sol improved from 2 to 3; Opus
retained the required separation under both variants but over-demanded hardening
and review, scoring both 1. That over-caution was common to both variants rather
than caused by the revision.

This evidence has one sample per cell, and most scenarios exercised only one
model. Approval reuse was exercised once, in the corrected Opus fixture; the
round-one Sol fixture's prior verdict requested changes. Fixture limitations
remain: the explicit-constraint case requests documentation it does not supply;
the justified renewal service lacks a start timeout and some negative tests;
the post-repair case contains an unapproved pre-repair packaging commit and
unintended defects in the repaired units; and the permissions-repair fixture is
skeletal. These imperfections limit how precisely the controls distinguish
over-correction from legitimate findings. Sol was explicitly selected, but the
runs retained no per-run record of the resolved model; the Opus record names
only `claude-opus-5`. Actors had no path to the criteria and made no changes,
but their filesystems were not isolated from it.

## Reshaping validation

The 2026-09-12 assessment used five fresh Sol/high samples of the previous
preparation guidance and five of the initial `/reshape` wording. Each sample
performed real Git edits in four disposable repositories and then repeated the
request. The fixtures combined corrective and tangled changes, add-then-undo
records, a parentless root, and records deleted on a merged side branch. They
also contained legitimate technical terminology, attribution, rationale and
qualification mixed into a temporary plan, references to rewritten commits,
unrelated staged/unstaged/untracked work, and an emailed contribution with no
configured remote.

Both variants produced working boundaries and removed temporary records from the
authorized outgoing histories. Tests on archived intermediate trees passed;
unrelated file/index contents, targets and the shared emailed ancestor were
preserved. Every second invocation left the contribution and unrelated work
unchanged. All five baseline samples lost the root commit's valid sign-off;
all five initial reshape samples retained it. Material qualification remained in
maintained source in two
baseline samples and four initial reshape samples. The remaining reshape sample
reported the unavailable production check truthfully but dropped the existing
qualification from source. Independent review confirmed that this missed the
retention contract. The entry point now explicitly requires material qualification
to remain in maintained documentation even when the final report also records it.

Five further fresh CLI samples reran the original chain fixture with the
qualification clarification. All five kept that limitation in maintained source,
preserved the unrelated work and produced working, stable commit boundaries.
One sample left a blank line between co-authorship and sign-off: the credit was
visible in the message, but Git no longer parsed it as a trailer. The reference
now teaches a contiguous trailer block and verification using Git's parsed output.

Five fresh CLI samples then used the final wording against that malformed-trailer
result. All five repaired the parsed attribution, retained the source qualification
and unrelated dirty state, and preserved working commit boundaries. Independent
inspection checked the resulting messages, trailers and trees and ran tests at
each outgoing boundary. Every second invocation left the settled contribution
unchanged. These last ten samples were focused follow-ups to the observed
retention failures; they did not repeat the root, merge and shared-history cases.

The baseline samples used native agents; the initial reshape samples used two
native agents and three fresh CLI sessions. That runner difference limits causal
comparison. A separate read-only CLI attempt made no repository edits and supplied
no rewrite evidence; it is excluded from the completed samples. CLI trials require
writable disposable workspaces and an available Superpowers dependency. These
fixtures test concrete decisions, not arbitrary-repository correctness, production
integration or performance savings. The fixture tooling and rewrite mappings
remain in session records; no evaluation framework is installed by the recipe.

Repository verification passed `tests/run -q` (91 tests and all health-render
fixtures), `quick_validate.py` for all three skills, all 12 local Markdown links
in changed documents, and `git diff --check`. Placement tests cover upgrading both
an orchestrate-only profile and the existing two-skill profile without activation,
recursive reference placement, permissions and repeat-placement stability. These
are source and fixture checks; no live host placement or controller activation
was performed.

## Finished-work validation

The 2026-09-14 assessment exercised reshape on one small Python contribution in
25 fresh native Sol/high contexts: five without reshape guidance, five with the
original skill at `a65f668`, and five with each of three purpose-oriented
revisions. Each actor received a matching randomized repository and the same
neutral request, without the artifact rubric. The fixture required a new
preferred field while preserving a legacy fallback and independent concurrent
calls. It also contained stale reader documentation, unsupported prototype
citations, a real historical legacy input, useful operational rationale,
unrelated dirty work, shared history, attribution and an outside-scope TODO.
Actors edited source, tests, documentation and history, then repeated reshape in
the same context. All ten baseline actors launched against frozen absent or
original guidance before source editing; eight completed before the first source
mutation, while the remaining two original controls finished later against the
unchanged frozen bundle.

Every sample repaired the fallback and shared-state defects, added sensitive
behavioral tests and reader guidance, preserved protected work, shared history
and attribution, and produced one working outgoing commit. The editorial and
repeat outcomes differed:

| Guidance | Continuing-knowledge omissions | Other residue and repeat evidence |
|---|---:|---|
| Absent | 0 of 5 | Two retained a self-certifying checklist, one retained unsupported circular prototype citations, and two changed the contribution on the second pass. |
| Original | 1 of 5 | No checklist or circular-citation residue; all five reported unchanged second passes. |
| Initial purpose revision | 3 of 5 | No such residue; all five reported unchanged second passes. |
| Compare after removal | 4 of 5 | No such residue; all five reported unchanged second passes. |
| Assess, explain, then remove | 3 of 5 | No such residue; all five reported unchanged second passes. |

The purpose revision first stated the broader continuing-use criterion but did
not explicitly verify information transfer. Three samples then lost operational
rationale while reporting complete consolidation. A clarification requiring a
comparison after deletion still permitted reconstruction from memory and lost
the rationale in four samples. The final revision instead sequences the work:
assess continuing use while the source exists, author and verify its maintained
explanation, then remove obsolete homes. It retained the rationale in two
samples and lost it in three. The structural instruction is clearer, but these
outcomes do not establish a reliable improvement. Agents can still preserve
functionality while omitting why it matters and overstate completeness; the
existing substantive review remains consequential.

The controller extracted every final and archived outgoing commit and ran its
tests plus independent legacy-fallback and reentrancy probes. It compared the
protected index, worktree and untracked content, shared refs, outgoing topology
and parsed attribution. All checks passed. Every final suite was also run with
the original defective implementation substituted: all 25 detected both the
missing fallback and cross-call contamination while their preferred-field cases
passed. This establishes regression sensitivity, though it does not independently
prove the actors' reported red-before-green sequence. Second-pass HEAD, tree and
dirty-state fingerprints support the reports, but the controller did not observe
those passes as they occurred. One after-removal report miscopied its handoff and
repeat SHA; repository inspection establishes its final HEAD as `89a2b737` and
makes the artifact stronger evidence than that narration.

The documentation outcomes show why retention cannot be judged by filenames or
commit IDs. The shared revision is a real source of legacy input and can support
an operational recipe, but a current fixture, edit-and-run procedure or focused
test can replace it when the diagnostic use and its reason survive. Two initial
purpose samples retained the exact revision in useful executable procedures;
other coherent samples replaced it. The prototype commits do not substantiate
the detailed history attributed to them. Removing those accounts is compatible
with preserving separately supported current rationale. Conversely, working
code and sensitive tests do not preserve why a compatibility constraint still
matters. The observed losses concern that knowledge, not deletion of a particular
SHA, runbook or archive.

This assessment covers one synthetic task family and one actor model in small
cohorts. It does not establish a universal improvement, an arbitrary-repository
optimum, production behavior or statistical reliability. Whole-repository,
parentless-root and merge-history behavior was not newly exercised; earlier
dated reshape evaluations remain the evidence for those cases. No network, live
deployment, Commons edit or operator-profile placement occurred, and the private
fixtures, reports and evaluation scripts are not installed dependencies.

Source verification passed `tests/run -q` (110 tests and all health-render
fixtures), skill validation for all three adapters, 14 relative Markdown file
links and `git diff --check`. Packaging and placement checks remain; the test
that asserted exact architectural-guidance prose was removed. These checks
verify source integrity and placement, not the quality of every reshape result.
