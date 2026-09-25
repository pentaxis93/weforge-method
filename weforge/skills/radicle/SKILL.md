---
name: radicle
description: Use when opening, updating, reading back or merging a Radicle patch, or pushing to a Radicle repository.
---

# Radicle

Resolve `rad` and `git-remote-rad` from the project's toolchain and check
`rad --version` and the relevant `--help`. Installed help takes precedence over
the examples here, which were assessed with Radicle 1.10.2. The
[patch manual](https://github.com/radicle-dev/heartwood/blob/7f5de25223c43ee90365fbbca85fc1bdfb41797f/rad-patch.1.adoc)
explains push refs.

Radicle's authentication decides whether a push is accepted. Report a refusal as
a blocker; never retry it with force. `-o no-sync` avoids waiting for network
replication; no `rad sync` or seed polling is needed.

## Inspect the repository

Inspect `rad self`, `rad inspect --identity`, `git remote -v`,
`rad patch list --all` and, for an existing patch, `rad patch show <patch-id> -v`.
Establish the RID, the canonical default branch and the Radicle remote; the
examples call it `rad`. Match an existing patch by content as well as title
before opening another.

## Open a patch

`BASE` and `HEAD` are full commit IDs and `PATCH` is the full patch ID. Pass
messages from safely quoted variables or files. Open a patch through the magic ref:

```sh
git push -o no-sync -o "patch.base=$BASE" -o "patch.message=$MESSAGE" \
  rad "$HEAD:refs/patches"
```

The push output names the patch ID. `rad patch set "$PATCH"` associates the
current branch with it.

## Update a patch

Publish a new revision of the same patch through its explicit ref. A rewritten
history needs an explicit lease on the head the patch had:

```sh
git push -o no-sync --force-with-lease="refs/heads/patches/$PATCH:$OLD_HEAD" \
  -o "patch.message=$MESSAGE" rad "$HEAD:refs/heads/patches/$PATCH"
```

A fast-forward update needs no lease. Use `rad patch edit` for title and
description changes.

## Merge a patch

Merge by advancing the canonical default branch to the patch head, from wherever
that head is checked out, such as the patch's worktree:

```sh
git push -o no-sync rad "$HEAD:refs/heads/$TARGET"
```

The push must fast-forward; if the target moved, rebase the patch onto it and
publish a new revision first. Never force the target branch. When the target
includes the patch head, Radicle records the patch as merged; confirm with
`rad patch show "$PATCH" -v`.

## Read back

Read back with `rad patch show "$PATCH" -v` and
`rad patch diff "$PATCH" --revision "$REVISION"`, where `REVISION` is the
revision ID Radicle reports, not a Git commit. Report the published revision and
head from this readback, never an assumed latest revision.

## Recover after interruption

Compare the local branch, the patch head, the Radicle target ref and the patch's
merge record before retrying. If the target already contains the patch head,
confirm the merge record rather than pushing again. If the target is published
but the patch is still open, inspect the canonical refs and diagnose the failed
merge recording; do not manufacture another merge or archive the patch.
`rad patch cache` refreshes cached state, not merge evidence. Report a discrepancy
that cannot be reconciled safely.
