# Radicle commands

Resolve `rad` and `git-remote-rad` using the project's declared toolchain.
Check `rad --version` and relevant `--help`; host paths and installation belong
to the consuming environment. These examples were assessed with Radicle 1.10.2.
The [patch manual](https://github.com/radicle-dev/heartwood/blob/7f5de25223c43ee90365fbbca85fc1bdfb41797f/rad-patch.1.adoc)
explains push refs; installed help takes precedence for command flags.

Inspect `rad self`, `rad inspect --identity`, `git remote -v`,
`rad patch list --all` and `rad patch show <patch-id> -v`. Establish the RID,
signing identity, delegate authority and canonical default branch. Resolve
the actual Radicle remote; examples below call it `rad`. If the intended
target or available authority cannot produce a recognized merge, report that
prerequisite before integration; do not silently choose another target.

## Publish and bind evidence

`BASE` and `HEAD` below are verified full commit IDs, `PATCH` the full patch ID,
and `REVISION` the collaboration revision ID read back from Radicle, not a Git
commit. Supply messages from safely quoted variables or files, not interpolated
shell code. Opening a patch uses a magic ref:

```sh
git push -o no-sync -o "patch.base=$BASE" -o "patch.message=$MESSAGE" \
  rad "$HEAD:refs/patches"
```

For the same continuing patch, update its explicit ref instead of opening again:

```sh
git push -o no-sync -o "patch.base=$BASE" -o "patch.message=$MESSAGE" \
  rad "$HEAD:refs/heads/patches/$PATCH"
```

`rad patch set "$PATCH"` can associate the current branch with that patch.
Inspect its upstream before relying on a plain push. Preserve published commits
by default; if a selected history rewrite requires a non-fast-forward patch
update, first verify the remote ref still names the expected previous head and
use an explicit lease for that ref. Never force the target branch.

Read back with `rad patch show "$PATCH" -v` and
`rad patch diff "$PATCH" --revision "$REVISION"`. Record acceptance only after
matching the published range to reviewed content:

```sh
rad patch review "$PATCH" --revision "$REVISION" --accept --message "$EVIDENCE"
```

Evidence names the independent reviewer, reviewed base/head and target, purpose
and verification verdicts, and any explanation connecting review to published content.
The signing identity records the agent's review evidence; do not portray it as a separate human review. Always specify
`--revision`: 1.10.2 help says omission reviews the initial revision. Use
`rad patch edit` for title/description changes, with its installed help; a
metadata edit alone is not new content to review.

## Integration and recovery

Merge or fast-forward the accepted head into the established target using Git.
Establish verification under the policy's
[verification rules](../../weforge-superpowers/SKILL.md#verification), then push
that target explicitly:

```sh
git push -o no-sync rad "$TARGET:refs/heads/$TARGET"
rad patch show "$PATCH" -v
```

Radicle's remote helper records recognized merges when the canonical default
branch advances to include the patch head. Confirm the patch's merged status
and merged commit against target ancestry. `no-sync` avoids waiting for network
replication; no seed polling or explicit `rad sync` is required.

On interruption, compare local target, Radicle target ref, patch head and merge
record before retrying. If Git already contains the patch, establish any outstanding
verification under the policy and push only the missing target update. If the
target is already published but the patch remains open, inspect authority/canonical refs and diagnose the
failed merge recording; do not manufacture another merge or archive the patch
to claim success. `rad patch cache` refreshes cached state, not merge evidence.
Stop with the concrete remaining discrepancy if it cannot be reconciled safely.
