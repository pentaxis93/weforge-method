# Gas City demand snapshot reads

**Do not file.** Checked against Gas City `main` at
`67a0c21ba0ca19de2e1cfdff4febe2906351aa60` on 2026-12-29.

The legacy reconciler still reads stores serially for the demand snapshot's
reuse fingerprint and the default scale demand. Each `BdStore.Ready` can
look up the same closed blockers again. Cities whose session and graph
stores use the `work` binding still default to the legacy reconciler.

Where the v2 reconciler is admissible and selected, it skips the legacy
session phases, including the demand snapshot. Its external reads lane
starts the source reads concurrently, away from the tick. It records
`ReadyAll` once per demand source in a lane pass, and the allocator uses that
recording or an exact local cache for demand. The old proposal would optimize
the fallback path. We have no isolated measurement on current `main` to
justify carrying a second implementation for that path.

## Pack copy

The [release-line patch](../../nix/gascity-demand-reads.patch) builds on the
pack's backport for targeted blocker lookups and does not apply to plain
v1.5.1. The pack's release line still uses the legacy reconciler. The patch
reads the fingerprint legs and scale demand stores concurrently and retains
the original order for hashing and totals. One snapshot load shares the
outcomes of blockers found closed and satisfying their dependents. It
rereads blockers that are open, missing, or closed with outcome `blocked`.
Changing a satisfied blocker's outcome during the load can therefore keep
one dependent ready until the next load.

The release controller gives each load a fresh session snapshot and replaces
that snapshot before refreshing desired state. The memo stays with that
load. Both demand cache reads already used `TierBoth` before the patch,
so adding the memo does not newly bypass the generic store cache on those
paths. The fan-out serves the pack's own release deployment. A proposal
for general use would need to account for load on shared store servers.
