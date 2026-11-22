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

**State:** awaiting its reproduction and patch (gc-main-lane's plan, Task
3.3), then its cold review. Whether it is offered upstream as the city's own
pull request, or as a contribution to #6693 with its author, is settled when
it is ready: the comment above promises neither.

**What it will hold**, in [the README's](README.md) form:

- **Its base.** #6693's change to `UpdatedAt`, taken with credit, with the
  value truncated to seconds as `toBead` does, so that the two agree.
- **The failure, on upstream's scaffolding.** A conformance case in
  `internal/beads/beadstest/` beside `conformance.go` and
  `ready_parity_conformance.go`, which reads one set of issue rows through
  both stores and compares the whole `Bead`, over a bead at each priority, a
  molecule root with steps, a wisp, a closed bead with its reason, a deferred
  bead and a message whose sender is only in its metadata; it fails on main.
  `IsBlocked` is compared after the caching store's enrichment, since the
  conversion cannot set it alone, which the case says. The test file is
  listed in `internal/beads/BUILD.bazel` by `make bazel-sync`.
- **P2's representation.** `priority: 2` from both, which is what bd 1.3.2's
  JSON carries and BdStore returns; the upstream tests that assert the native
  path's nil are changed, each named in the pull request.
- **The fix.** The pack's `nix/gascity-native-reads.patch`, as one commit with
  the subject `beads: return the same Bead from native and bd reads (#9385)`.
- **The pull request's text,** written by Task 3.3 from the test's output and
  the patch.
- **Its review,** by a session that wrote none of it.

## Filing

The Mayor posts the comment, and later the pull request once its own review
has passed, under [the README's rule](README.md#filing): one contribution open
at a time to Gas City, the next waiting for the first's response.
