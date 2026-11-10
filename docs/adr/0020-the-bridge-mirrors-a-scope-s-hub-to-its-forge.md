# 20. The bridge mirrors a scope's hub to its forge

Date: 2026-11-04

## Status

Proposed

Amended 2026-11-09 by [ADR 0023](0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md): the bridge publishes and touches no claim.

## Context

The bridge publishes each scope's Dolt history to a hub of its own and, for the
scopes a city names, pushes the hub's `refs/dolt/data` to the scope's forge
through `weforge-forge push-ref`. Dolt's git remote does not keep one chain on
that ref. It bounds the commits it keeps reachable, so that git can prune old
objects, and when it removes obsolete table files it writes a commit with no
parent. The hub's new head then does not descend from what the forge holds, and
Radicle refuses the plain push as `target-moved`. Every later run is refused the
same way until someone replaces the forge's ref by hand, although the new head's
Dolt history holds every commit the forge's copy had.

Dolt's settings could keep one chain, by keeping every commit reachable and
never resetting the history when it prunes, but the hub and the forge would then
keep every table file Dolt ever wrote. Replacing the ref without checks would
let the bridge overwrite a ref someone else wrote, or publish a history that
lost what the forge held. Reading the hub's new head through a Dolt clone would
check the published bytes themselves, at the cost of a clone at every cut; the
scope's own Dolt server already knows whether its history holds a commit.

git cannot lease the forge's ref: Radicle's remote helper does not list
`refs/dolt/data`, so git's own lease reports stale info. Radicle's storage holds
the ref in the namespace of the node that pushes it.

## Decision

After every push the forge accepts, the bridge records in the scope
repository's git directory the git commit it published and the Dolt commit that
commit carries, which Dolt's `dolt_remote_branches` names after the push to the
hub.

When the forge refuses a push as `target-moved`, the bridge mirrors the hub. It
asks the scope's Dolt server whether the Dolt commit just pushed to the hub has
the recorded one in its history, and if it has, calls
`weforge-forge push-ref --lease <recorded commit>`. The forge contract's lease
replaces a ref with a forced push only after reading from the forge's own
storage that it holds the leased commit, and then reads the ref back. It
refuses a lease on a branch, which only a merge moves, and refuses a stale
lease with the commit it found. A replace the forge accepts is recorded like
any other push.

A refusal the bridge does not resolve fails the scope and mails the Mayor
once: no record yet, a history that does not hold the recorded commit, a stale
lease, or any other refusal. The mail's dedup key names the scope, the commit
the forge holds and the first commit of the hub's chain, which stay the same
while the refusal lasts. Other failures fail the scope, are declared in the
order's outcome, and the same failure on three consecutive runs mails the Mayor
once.

## Consequences

The forge's copy of a scope follows its hub across Dolt's history cuts without a
person. Besides `propose`'s update of a rewritten patch revision, which git
leases on the patch's previous head, the lease is the pack's only forced write.
It never moves a branch, and it replaces a ref only after the forge's storage
shows the commit the bridge last published there. Each pushed scope
keeps one small record, and any scope that keeps failing keeps its error
there until it succeeds, so that the third run can be counted. A refusal before the first
record exists needs one replace by hand, through the same lease, and the next
accepted push writes the record. The history check relies on Dolt's push
sending the history it reports.

The bridge publishes scopes and touches no claim: it runs no `bd reclaim`, and
Gas City's orphan sweep and lease recovery alone release a claim.
