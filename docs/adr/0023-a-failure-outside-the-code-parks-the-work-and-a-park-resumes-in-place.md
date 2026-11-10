# 23. A failure outside the code parks the work in Gas City's own vocabulary, and a park resumes in place

Date: 2026-11-09

## Status

Proposed

Amends ADR [20](0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md).

## Context

The Superpowers integration's pilot ran a build in a city whose host could not
build. A failure outside the code sent one task through six review rounds, and
nobody was told. The other gaps the pilot and the runs after it showed were of a
piece: the drain ran on past a failed item into its dependants; a failed item
had no retry, so the only way on was a second run that re-ran every stage that
had passed; closing a build's root left its item workflows and their sessions
alive; the convoy review iterated on a failed drain, where it had nothing to
review; and the publish helper refused a build that was valid, and when a merge
was refused as moved there was no way back to it. Each cost a stage's tokens or
a person's attention, and each began as a failure that no edit to the repository
could have answered.

The arc this record belongs to rests on two principles. A distribution supplies
the minimum glue, so every piece added is first sought in Gas City's own
vocabulary. Users adapt to the system, so upstream's defaults run as shipped and
nothing is changed before it has run.

The spike that came before this record found the vocabulary already there. In a
city whose store is bd, a step closed failed holds nothing: the drain counts the
item finished, and the steps behind it become ready or fail one after another.
bd's `blocked` status holds a step and everything behind it. A blocked step is
neither ready nor closed, so no worker is offered it or its dependants, every
loop, scope check and finalizer above it waits, and nothing in gc (the orphan
sweep, the reaper, the release of a dead session's work, a lease) closes, resets
or reopens it. Gas City's own `mol-do-work` writes `gc.work_outcome=blocked` for
work it could not complete and mails its escalation target. A blocked step set
back to `open` is offered again to the role its `gc.routed_to` names.

## Decision

A failure is outside the code when the same command would fail on a correct
tree: a tool or command missing, no space, a host or service unreachable, a
permission denied, a resource exhausted, an infrastructure timeout. The test a
lane applies is one sentence: can this be changed by editing the repository? A
compile error, a failing test, a lint finding or a flaky test can, and the lane
keeps working it. Two clauses keep the test honest in both directions. A lane
never works around the environment by editing the repository, in build routing,
Nix or Cargo configuration, test runners or environment scripts, to get past an
unreachable host, a missing system tool or an exhausted resource; such a failure
parks. And a missing command or a permission error that the worktree's own
changes introduced is the code's, and the lane fixes it.

A lane that meets a failure outside the code parks. It sets its step's status to
`blocked`, records `gc.work_outcome=blocked` and `gc.failure_reason=<class>: <the
command's first line of error>`, clears the step's assignee, sends the Mayor one
mail whose subject carries the change's slug and whose body names the rig, the
task's title, the step and the reason, and ends without closing the step or
writing `gc.outcome`. The classes are `tool-missing`, `no-space`,
`host-unreachable`, `permission-denied`, `resource-exhausted` and
`infrastructure-timeout`. The park count `weforge.park.count` rises by one at
each park, and the mail's dedup key carries it, so that a second park of the
same step mails again.

A park resumes in place. The Mayor removes the cause, or sends the operator a
proposal when the documents do not allow it, and then makes one update: the
parked step's status back to `open`, its assignee empty, `gc.work_outcome` and
`gc.failure_reason` unset. The count stays. The step is offered again to its
role, and nothing that passed before it runs again.

The same rule governs the item lane's steps that run commands, the task and
convoy reviews' lanes, and the publish helper. A reviewer whose verification
command fails outside the code parks the lane instead of recording the failure
as a finding, which would send the item back through the loop the rule exists
to stop. The helper parks a refused merge with `gc.build.publish_status=parked`
on its root, which its pointer, waiting for a terminal outcome, reads as none,
and resumes after a recorded `weforge.publish.resumed_at`. The convoy review's
`prepare-review` holds on a failed drain in the same status, but its way back is
the fallback below, since the drain and the failed item's root are already
closed and setting the step open would only hold it again.

A retry of a parked task starts from the base and keeps what the first attempt
left at `refs/weforge/parked/<source anchor>/<time>`, so that no work is lost.

The fallback for a build that cannot resume in place is `weforge-stop` and a
re-sling of the same convoy. `gc weforge-method stop <build root>` closes the
build's root, its publish helper and its item workflows, releases the tasks the
drain reserved, and prints what it closed, what it left and which sessions held
claims. The tasks and the convoy stay, so the re-sling's drain skips what passed.

## Consequences

A park has no time limit, and nothing sweeps it: the build stands at the exact
step, its worktree and every commit made so far in place, until the Mayor
resumes it or stops it. Nothing re-runs a stage that passed.

A failed item for the code's reasons still fails its dependants through the
stacked worktree, whose first step requires every blocker closed with a passing
outcome. Since `needs` orders and does not gate, each later step of the
dependant fails on the missing worktree in turn before it closes failed, a short
failing hop per step, with no review. A parked item never reaches this path,
since its root stays open. The drain's `on_item_failure = "skip_remaining"` is
not used: the Gas City the city pins reads the policy in the shared drain alone,
and a pin bump (`docs/delivery.md`) is where a change in that is found.

On a failed drain, `finalize` never writes upstream's blocked final report with
its restart metadata. Those entrypoints are upstream's resume, which the city
does not use; ours is the re-sling of the convoy.

Claims are released by gc's orphan sweep and lease recovery alone. The bridge
therefore publishes and touches no claim, and ADR 0020 says so; a claim that
neither mechanism releases is a finding for the Mayor to file when it is seen.

`weforge-stop` retires at the pin bump that brings upstream's #7944, whose
run-cancel walks the item workflows and whose claim gate closes any step under a
settled root. The `prepare-review` hold retires with upstream's
predecessor-failed fix for the drain. The parking paragraph is upstream's to
have; this record is the pack's account of it until then.
