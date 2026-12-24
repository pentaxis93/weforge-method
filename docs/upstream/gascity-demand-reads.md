# Gas City: a demand snapshot reads the stores side by side and looks a closed blocker up once

For gastownhall/gascity. **Not ready to post**: the patch is written and tested
against v1.5.1, and has not been rebased, compiled or run on `main`; its filing
text has had no cold review.

## What happens

On every patrol tick the controller reads each store's ready frontier for the
demand snapshot's reuse fingerprint (`readyDemandSnapshotFingerprint`), and on a
rebuild reads it again for assigned work and for the default scale demand
(`defaultScaleCheckCountsAndDemand`). The fingerprint and the scale demand read
the stores one after another. Each `BdStore.Ready` also looks up the closed
blockers of its rows (`filterReadyByWorkOutcome`), so one tick looks the same
blockers up up to three times.

With one city and six rigs on `bd` in proxied-server mode, the demand snapshot
was 39% of the tick, a mean of 19 s when rebuilt. Read at `main` `53a7596e`
(2026-12-22), both passes are still serial and the lookup has no memo.

With the pack's build on a copy of the city's stores (2026-12-23), loading the
demand snapshot took a mean of 9.2 and 6.4 s a tick in two runs without the
pack's tick patches, and 2.9 and 2.8 s in two runs with three of them: this one,
order dispatch off the tick, and a batched retention delete since withdrawn. The
build timed kept every closed blocker's outcome, `blocked` among them. The host
was busy with other work, and the figures do not isolate this patch.

## Reproduction

The pack's patch carries the cases: stores whose `Ready` waits until the other
stores' reads are in flight, which the serial passes never satisfy
(`TestDemandFingerprintReadsStoresSideBySide`,
`TestDefaultScaleDemandReadsStoresSideBySide`), and a scripted `bd` that counts
`bd show` calls across reads (`TestBdStoreReadyBlockerMemoLooksAClosedBlockerUpOnce`,
`TestBdStoreReadyBlockerMemoLooksABlockedBlockerUpEveryRead`).

## The fix

[`nix/gascity-demand-reads.patch`](../../nix/gascity-demand-reads.patch):

- the fingerprint's legs and the scale demand's store groups are read on a
  goroutine each, hashed and tallied in the order they were before, and a panic
  in a read is raised on the tick;
- `ReadyQuery.Blockers` carries, per store, the closed blockers that satisfy
  their dependents, and the controller holds it for one snapshot load. A blocker
  closed as `blocked`, the only outcome that removes a row, is looked up at every
  read, as is an open or missing one. So the memo can keep a row one load longer
  than a fresh lookup would and never removes one: a false zero would drain a
  pool worker that has not claimed yet, and demand returning does not cancel that
  drain.

On `main` it meets the demand-read census (`recordDemandStoreRead`), which times
each read and has to keep doing so from the goroutines.

## The issue text

> **controller: a demand snapshot reads the stores serially and re-reads the same closed blockers**
>
> `readyDemandSnapshotFingerprint` and `defaultScaleCheckCountsAndDemand` issue
> one ready read per store, one after another, and each `BdStore.Ready` looks up
> its closed blockers again. On a city with seven bd stores the demand snapshot
> was 39% of the tick. A blocker closed a moment ago with an outcome other than
> `blocked` does not need a second lookup within one snapshot. We carry a patch
> against v1.5.1 that reads the stores concurrently and shares a per-snapshot
> memo of those outcomes through `ReadyQuery`. Stores read at once are sampled
> in no fixed order, so work moved between them during a load can be missed until
> the next; we accept that. We can rebase the patch onto `main` if the shape
> suits you.
