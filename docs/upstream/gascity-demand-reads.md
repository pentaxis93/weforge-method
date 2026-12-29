# Gas City demand snapshot reads

**Do not file.** Checked against Gas City `main` at
`67a0c21ba0ca19de2e1cfdff4febe2906351aa60` on 2026-12-29.

The legacy reconciler still reads stores serially for the demand snapshot's
reuse fingerprint and the default scale demand. Each `BdStore.Ready` can
look up the same closed blockers again. Default v2 selection requires both
session and graph stores to use SQLite bindings and is subject to config and
startup checks. Explicit selection has different admission rules. Cities
with the legacy reconciler, including cities that fall back during startup,
still use the legacy snapshot.

The v2 allocator skips that snapshot. Its external reads lane reads sources
concurrently off the tick. Its repair step can read the same stores again.
When either read goes through a bd work store, it can still look up closed
blockers. The store fan-out in the old patch helps only the legacy snapshot.
A blocker memo could also help v2, but the release patch does not fit its
reads. We have no isolated measurement on current `main` to justify a new
memo or the legacy port.

## Pack copy

The [release-line patch](../../nix/gascity-demand-reads.patch) builds on the
pack's backport for targeted blocker lookups and does not apply to plain
v1.5.1. The pack's release line still uses the legacy reconciler. The patch
reads the fingerprint legs and scale demand stores concurrently and retains
the original order for hashing and totals. One snapshot load shares the
outcomes of blockers found closed and satisfying their dependents. It
rereads blockers that are open, missing, or closed with outcome `blocked`.
Changing a satisfied blocker's outcome during the load can therefore keep
its dependents ready until the next load.

The release controller gives each load a fresh session snapshot and replaces
that snapshot before refreshing desired state. The memo stays with that
load. Both demand cache reads already used `TierBoth` before the patch,
so adding the memo does not newly bypass the generic store cache on those
paths. The fan-out serves the pack's own release deployment. A proposal
for general use would need to account for load on shared store servers.
