# Gas City: native reads return the same Bead as BdStore's (#9385)

The city posted upstream issue gastownhall/gascity#9385 on 2026-11-21: through
the proxied-native lane, `beadFromNativeIssue` drops the update time, reads P2
as no priority and misses a sender kept in metadata. Reading the conversion
again against BdStore's for gc-main-lane's design found two more differences
by the code, and a cold review found an earlier draft pull request upstream,
#6693, that sets `UpdatedAt` in the same conversion. The pack carries the fix
as the patch `native-reads` (gc-main-lane's plan, Task 3.3). This document
holds what goes upstream: a comment on #9385 now, and the pull request once
the patch and its reproduction exist.

## 1. The comment on #9385

**State:** drafted on 2026-11-22; its cold review ran the same day, and its
changes are applied. Ready for the Mayor to post.

**Its evidence.** Read in upstream's source at `9ba0ebde1`, the trial's build,
and unchanged on main at `87293a2e6`. The comment reports what the source
shows and makes no claim it did not test.

**Its text.**

> Beside the three fields above, read at `9ba0ebde1` and unchanged on main at
> `87293a2e6`, `beadFromNativeIssue`
> (`internal/beads/native_dolt_store.go:3384`) differs from BdStore's
> `toBead` (`internal/beads/bdstore.go:1251`) in two more ways, by the code:
>
> - it does not truncate `CreatedAt` to seconds; `toBead` truncates both
>   `CreatedAt` and `UpdatedAt`. #6693 sets `UpdatedAt` at full precision, so
>   the two would still differ there.
> - it sets no `IsBlocked`. `NativeDoltStore.enrichReadyProjectionForCache`
>   (`internal/beads/native_dolt_store_ready_projection.go:67`) fills it for a
>   caching store, and demand's stale-stamp check
>   (`cmd/gc/build_desired_state.go:4710`) and the awake bridge
>   (`cmd/gc/compute_awake_bridge.go:202`) read nil as not blocked. We have not
>   checked whether any read reaches them uncached.
>
> A correction to the issue: `bdstore.go:1258` there is our probe build's
> line; on main the `metadata["from"]` fallback is at `:1254`.
>
> A test reading the same rows through both stores and comparing the whole
> `Bead` would hold these together.

## 2. The pull request

**State:** drafted on 2026-11-23, with its reproduction, its patch and its
text; its cold review ran the same day, and the verdict is approve, with no
change to the draft required (see its review below). Ready for the Mayor to
post, once the comment above has had its response. Whether it is offered
upstream as the city's own pull request, or as a contribution to #6693 with its
author, is settled when it is posted: the comment above promises neither.

**Its base.** Upstream main at `ffd9f6b0c`, the pack's pinned main. #6693's
change to `UpdatedAt`, taken with credit, with the value truncated to seconds
as `toBead` does, so that the two agree.

**The failure, on upstream's scaffolding.** A conformance case,
`RunNativeReadParityConformance` in
`internal/beads/beadstest/native_read_parity_conformance.go`, beside
`conformance.go` and `ready_parity_conformance.go`, with the test
`TestNativeReadParityConformance` in `internal/beads/`. It reads one set of
stored rows through a `NativeDoltStore` and through a `BdStore` and compares the
whole `Bead` per id. The rows are a bead at each priority from 0 to 4, a
molecule root with two steps, a wisp, a closed bead with its reason, a deferred
bead, a message whose sender is only in its metadata, a message with its sender
column, a bead with no history, and an open blocker with a blocked bead and its
child.

On the base, from the checkout:

```text
CGO_ENABLED=0 go test -count=1 ./internal/beads/ -run TestNativeReadParityConformance
```

fails on the base in `NativeReadParity/Fixtures` on all 17 rows, naming
exactly `CreatedAt` (native unrounded, bd truncated to seconds), `UpdatedAt`
(native zero, bd set), `Priority` (native nil, bd `&2`, on every priority-2
row) and, for the metadata-sender message, `From` (native empty, bd set). No
other field differs. `go vet` passes, so the failure is the contract's and not
a compile error. The case's other subtests:

- `IsBlockedAfterEnrichment` compares `IsBlocked` after the caching store's
  enrichment, since the conversion cannot set it alone, and tells true from
  false or nil. It reads the blocked column of the same rows through both
  doors, and checks that a true value reaches the `Bead`. On the base it
  fails on the same four fields.
- `EveryFieldIsExercised` fails on any exported `Bead` field that every
  fixture leaves zero through both stores, unless the case names it with a
  reason (`Ref`, `Needs` and `ClaimFence`), so that the comparison cannot pass
  by comparing zero values. Every row carries a nonzero revision, in both of
  the forms bd's decoder accepts, and dropping it in either conversion fails
  the case. On the base it fails because `UpdatedAt` is zero in every native
  row.
- `SeesAFieldNoFixtureSets` shows the comparison sees a field no fixture sets:
  it changes `Ref` and `Needs` on a read bead and requires the comparison to
  report exactly that field, and requires it to tell a true `IsBlocked` from a
  false or nil one and a false from a nil one not at all. It passes on the
  base.

Both new files are listed in their `BUILD.bazel`.

**The fix.** The [archived trial](../adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md)
carries `nix/gascity-main/gascity-native-reads.patch`, one commit with the subject `beads: return the same Bead from native and bd reads
(#9385)`, whose message credits #6693. In `beadFromNativeIssue`,
`CreatedAt` and `UpdatedAt` are set truncated to the second, and `From` reads
`metadata["from"]` when the sender column is empty, the column taking
precedence; `nativePriorityFromIssue` returns the stored priority, P2 included.
Every read on main funnels through `beadFromNativeIssue`, through
`beadFromNativeIssueRow` and `beadFromNativeIssueDetails`, so the fix is one
function.

**P2's representation.** `priority: 2` from both stores, which is what bd
1.3.2's JSON carries and BdStore returns. Two upstream tests assert the old
contract and change with it, each named in the pull request:
`TestNativeDoltStoreConvertsDefaultPriorityAsUnset`, renamed
`TestNativeDoltStoreConvertsDefaultPriorityAsP2` and now expecting P2, and
`TestNativeDoltCreatedFormFollowsTheStore`, now expecting P2 and `CreatedAt`
truncated to the second. `NativeDoltStore.CreatedForm`'s comment says the same.

**The pull request's text.**

> beads: return the same Bead from native and bd reads (#9385)
>
> `beadFromNativeIssue` returns a different `Bead` from BdStore's `toBead` for
> the same stored row: it sets no `UpdatedAt`, keeps `CreatedAt` at full
> precision where `toBead` truncates both times to the second, reads the
> default priority P2 as no priority where bd's JSON carries 2 and BdStore
> returns `&2`, and takes the sender from its column alone where `toBead` falls
> back to `metadata["from"]`. `IsBlocked` is set only by
> `enrichReadyProjectionForCache`, for a caching store.
>
> This sets `UpdatedAt` (the change in #6693, truncated to the second as
> `toBead` does), truncates `CreatedAt` the same way, returns the stored
> priority, and reads the sender from metadata when its column is empty.
>
> `RunNativeReadParityConformance` reads one set of rows through both stores and
> compares the whole `Bead` per id, over a bead at each priority, a molecule
> with steps, a wisp, a closed bead with its reason, a deferred bead, and
> messages with their sender in the column and only in metadata. It fails on
> main in `CreatedAt`, `UpdatedAt`, `Priority` and `From` and passes with this
> change. `IsBlocked` is compared after a caching store's enrichment. A second
> case fails on any `Bead` field every fixture leaves zero, so a field added
> later has to be exercised through both stores.
>
> Two tests assert the old contract and change with it:
> `TestNativeDoltStoreConvertsDefaultPriorityAsUnset` (renamed
> `...AsP2`, expecting P2) and `TestNativeDoltCreatedFormFollowsTheStore`
> (expecting P2 and a `CreatedAt` truncated to the second).
>
> Checked: `go test ./internal/beads/...` passes. We have not run the rest of
> the suite against a live proxied-native city.

**Its review.** Ran on 2026-11-23, by a session that wrote none of this
document, the patch or the implementation, in gc-main-lane's review of Task 3.3.
Verdict: approve. It read section 2 at the pack's commit `d6ca5281` against the
conversion functions, the conformance case, the fixture adapter, the commit
message, the exported patch and the preserved verification logs, and found that
the section describes the actual patch: the same-row mismatch, the base, the
reproduction command, the named differences, the whole-`Bead` comparison, the
corpus, `IsBlocked` after enrichment, the unexercised-field exceptions and the
two changed upstream tests. The #6693 credit and the truncation qualification
are in both the draft and the commit, and nothing in it claims the pull request
has been posted.

Its limits, which the Mayor should know before posting:

- The reproduction on the base is observed evidence recorded in the build's
  notes; the review read that record and did not run the base again. The final
  green behavior is supported by two preserved runs of the main line, the Nix
  build's check phase and the routine's test.
- The review did not consult upstream, so it does not know whether #9385,
  #6693 or the code has changed since the draft was prepared. Check the base
  against upstream main before posting.
- Both new files are listed in their `BUILD.bazel` by hand, because
  `make bazel-sync` could not run on the build host (Bazel's Go standard
  library action found no `cc`). Upstream's generator and CI have not
  validated the registrations; do not describe them as a successful sync.
- Only `./internal/beads/...` and the routine's main-line tests were run. The
  patch has not run against a live proxied-native city.

## Filing

The Mayor posts the comment, and later the pull request once its own review
has passed, under [the README's rule](README.md#filing): one contribution open
at a time to Gas City, the next waiting for the first's response.
