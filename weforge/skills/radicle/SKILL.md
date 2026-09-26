---
name: radicle
description: Use when opening, updating, reviewing, reading back or merging a Radicle patch, or pushing to a Radicle repository.
---

# Radicle

Resolve `rad` and `git-remote-rad` from the project's toolchain and check
`rad --version` and the relevant `--help`; the installed help is authoritative,
and the examples here match Radicle 1.10.2. The
[patch manual](https://github.com/radicle-dev/heartwood/blob/7f5de25223c43ee90365fbbca85fc1bdfb41797f/rad-patch.1.adoc)
explains the push refs.

`-o no-sync` pushes without waiting for network replication. A refused push is a
blocker to report. Patch updates that rewrite history use an explicit lease; the
target branch is only ever fast-forwarded.

## Inspect the repository

Inspect `rad self`, `rad inspect --identity`, `git remote -v`,
`rad patch list --all` and, for an existing patch, `rad patch show <patch-id> -v`.
Establish the RID, the canonical default branch and the Radicle remote; the
examples call it `rad`. Before opening a patch, check that an existing one does
not already carry the same content.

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

Publish a new revision of the same patch through its explicit ref. When the
history was rewritten, lease the update on the head the patch had:

```sh
git push -o no-sync --force-with-lease="refs/heads/patches/$PATCH:$OLD_HEAD" \
  -o "patch.message=$MESSAGE" rad "$HEAD:refs/heads/patches/$PATCH"
```

A fast-forward update needs no lease. `rad patch edit` changes the title and
description.

## Merge a patch

Merge by fast-forwarding the canonical default branch to the patch head, from
wherever that head is checked out, such as the patch's worktree:

```sh
git push -o no-sync rad "$HEAD:refs/heads/$TARGET"
```

If the target has moved, rebase the patch onto it and publish a new revision
first. Once the target contains the patch head, Radicle records the patch as
merged; confirm with `rad patch show "$PATCH" -v`.

## Read back

Read back with `rad patch show "$PATCH" -v` and
`rad patch diff "$PATCH" --revision "$REVISION"`, where `REVISION` is the
revision ID Radicle reports rather than a Git commit. Report the revision and
head the readback shows.

## Record a review

Record a review of one revision with its verdict and a message:

```sh
rad patch review "$PATCH" --revision "$REVISION" --accept -m "$MESSAGE"
```

`REVISION` is the revision ID Radicle reports; `--reject` records the opposite
verdict. Radicle keeps one review per author and revision. `rad patch show
"$PATCH" -v` lists each revision with its range, `BASE..HEAD`, and the verdicts
recorded on it. For each review's author DID, verdict and message, read the
patch object:

```sh
rad cob show --repo "$RID" --type xyz.radicle.patch --object "$PATCH"
```

Its `revisions` map gives each revision's `reviews`, keyed by the author's key
without the `did:key:` prefix; each review's `author.id` is the full DID, with
its `verdict` and its message in `summary`. `rad self` names the running
identity's DID and `rad inspect --delegates` the repository's delegates.

## Recover after interruption

Compare the local branch, the patch head, the Radicle target ref and the patch's
merge record before retrying. If the target already contains the patch head,
confirm the merge record instead of pushing again. If the target contains it but
the patch is still open, examine the canonical refs to find why the merge was not
recorded; the patch stays as it is while you do. `rad patch cache` refreshes
cached state, which is not evidence of a merge. Report a discrepancy that cannot
be reconciled safely.
