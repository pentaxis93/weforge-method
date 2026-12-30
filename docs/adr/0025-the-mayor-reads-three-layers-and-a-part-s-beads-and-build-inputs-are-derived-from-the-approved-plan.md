# 25. The Mayor reads three layers, and a part's beads and build inputs are derived from the approved plan

Date: 2026-11-11

## Status

Proposed

Amends ADR [22](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md).

Amended by
[ADR 0078](0078-the-proposal-holds-the-delivery-s-report-and-its-text-names-no-store-id.md):
publish commits no report file.

## Context

The Mayor reads Gas City's template, upstream's Mayor skill and the WeForge
fragment. They repeat one another where they agree and contradict one another
on making beads, approvals and slinging a build. The city's facts share the
prompt with these instructions. A change to an upstream procedure can leave
the pack teaching the old procedure beside the new one.

A build's requirements, implementation plan and decomposition have also been
composed by hand from an approved spec and plan, then committed beside them
with store IDs. That gives the same task two homes and puts internal identifiers
in public text that should name the change by its slug. The approved plan
already contains the part's requirements and each task's whole brief; composing
them again adds a chance to change their meaning.

The principles in ADR 22 govern this boundary: a distribution supplies the
minimum glue, and users adapt to the system. Upstream's procedures run as
shipped before a default is changed. The change loop-in-city adds a third
principle: the command re-arranges and never composes. The missing connection
is from the approved plan's part to the files upstream's skill reads, not a
second planning procedure.

The Mayor's context also grows while the change's durable position is already
in the stores. A replacement session needs those records and an account of
what is in motion. Relying on a long conversation to carry decisions makes
both the briefing and the next session depend on unwritten state.

## Decision

The Mayor's instructions separate upstream coordination, the city's settings
and the pack's duties. The prompt and skill have these four places:

| Layer | Holds | Whose |
| --- | --- | --- |
| The top of the city's prompt | Gas City's Mayor template, verbatim, copied again at a pin bump | upstream's |
| The `gc.mayor` skill | Making beads and convoys from `tasks.md`, discovering formulas and slinging them | upstream's, as shipped |
| "This city" in the city's prompt | The city's facts and settings | the city's |
| The pack's fragment | What upstream has no notion of | the pack's |

The city's section names its rigs, continuation formula, working-file location
and autonomous posture, and gives specific city and pack instructions precedence
where upstream speaks generally. It owns its role settings and context advisory.
The fragment carries the shared WeForge duties: scopes and slugs, forge flags,
one blocking chain per part, parks and recovery, hands, wake responses, route
audits, escalation, briefing, mail, handoff and record first. Bead and convoy
command forms, the sling's variables, store-read commands, artifact contracts
and Gas City's claim recovery are removed from the fragment. The loop's shape
belongs to weforge-commons' CONTRIBUTING, not another copy in the fragment.

`gc weforge-method derive <plan> --part <n>`, run by `weforge-derive`, reads the
spec named by the plan and the selected part. It re-arranges their text into
the Mayor skill's `requirements.md`, `implementation-plan.md` and `tasks.md`,
outside the checkout under the rig's worktrees directory, at
`weforge-build.<slug>.<part number>/`. It finds or makes the part's epic, runs
upstream's `create_beads_from_tasks.py` unmodified, first as a dry run, and puts
the resulting tasks beneath the part. It prints the part, convoy and variables
for the skill's sling through the city's continuation. A hand uses the same
derivation without a sling.

Derive refuses a closed part before reading its saved task keys, since an
amended plan may reuse the numbers of superseded tasks. On a rerun of a
live part, derive carries the script's Created Beads record into the rewritten
file so upstream reuses its task keys. It rewrites a changed brief only while
the task is open and unassigned, and names removed tasks for the Mayor to
resolve. It refuses a section it cannot read and a part whose repository is
not a rig. It guesses no brief and changes no upstream default.

Nothing derived is committed: the build's inputs, store IDs and working reports
stay in its working directory. Publish rewrites the final report as the change's
evidence, retaining the substantive account, verification and risks but removing
trace and store IDs. `weforge-evidence-check` gates that text against every scope's
prefix, including the city's; a failed check is repaired within the step's
bounded attempts before a proposal is made. Publish adds the checked evidence
as the proposal's last commit at `docs/evidence/<YYYY-MM>-<slug>.md`, using the
least free numbered suffix from 2 when the delivery base already holds that
name. The change is named by slug throughout its public evidence.

The Mayor hands off at a seam: nothing is in its own hands for any change.
A running build is not in its hands because its state is in the store. The
city's first advisory makes a handoff due at the next seam; the second makes
it overdue at the next point where nothing of its own is half-done. The Mayor
does not interrupt an exchange with the operator, and no advisory forces a
handoff. Before handing off it records anything still unwritten. The stores
hold position, claims, proposals and decisions; `gc handoff` holds only what
is in motion and where its record is; memory holds lessons and standing rules.
Every start reads the stores and note, then gives the briefing.

Record first binds the fragment's three duties. Nothing enters the briefing
before it is a record. The operator's decisions go on the bead they concern,
each with its reason, before the Mayor acts, including an answer to a proposal
before its close. The Mayor records its own decision and reason on the change's
epic when made. A private rig's record stays in that scope, and the city
scope names only its slug, rig and state. The cross-repository record-first
rule is weforge-commons' ADR 0018, in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`;
the fragment applies it to the Mayor rather than defining a separate rule.

## Consequences

The plan's part is the one place a build's needs are written. A revision is
derived again, and the command's fixed rendering makes no planning decision.
Upstream's skill and script remain dependencies that can move without a second
copy of their procedure in the fragment.

Plans approved before this change run with their committed inputs. Existing
`docs/superpowers/builds/` directories stay as history. If a derived build shows
that the skill's file form does not run through upstream's continuation, the
fallback is the known working form of the earlier hand-written inputs, rendered
by the command; the disagreement is recorded as upstream's finding.

Clean close can distinguish a build's working directory by `weforge-build.`
from item and hand worktrees. Upstream's bead script reaching rigs alone remains
upstream's gap: a non-rig part is charged to a hand through CONTRIBUTING's
planning moment. This change neither edits upstream nor prepares a contribution.

The city's prompt must take the template verbatim and keep its settings in its
own section. The fragment and derive supply the pack's side of that separation;
loop-in-city's city part brings the city into line. The change's commons part
owns the phase-bead loop record and CONTRIBUTING update. The handoff's advisory
settings remain the city's, informed by observations rather than frozen here.
