---
name: ship
description: Use when an open patch needs to be carried through reshape, review, merge and delivery, such as after finishing a development branch opens it, or when an integrated release needs delivering.
---

# Ship

`/weforge:ship <patch>` in Claude Code or `$weforge:ship <patch>` in Codex
carries an open patch to verified delivery: reshape, review where needed, merge
on the forge, and delivery through the project's procedure. For a release
already on the target branch, `/weforge:ship <release>` starts at delivery. A
request can set an earlier endpoint, such as "merged, no delivery".

The project's instructions name the practice that reviews a change and the
practice that handles review findings. On Radicle, forge operations follow the
[weforge:radicle](../radicle/SKILL.md) skill.

Work in the patch's worktree. Work is done in worktrees, so the main checkout,
shared with other sessions, holds no work in progress; after the merge, ship
brings it up to the merged commit so that work starting there begins from the
current target. When resuming after an interruption, first inspect the patch,
the target branch, the main checkout and the delivery target, and continue from
what already succeeded.

## 1. Reshape

When the patch adds a methodology's working files, which the project's
instructions name, such as Superpowers' specs and plans under
`docs/superpowers/`, record them on the forge before anything is rewritten.
When the patch description already holds a `Working files:` record, keep it and
add no second one. Otherwise compare each file's blob ID at the head of the
patch's latest revision, from `rad patch show "$PATCH" -v`, with its blob ID at
the worktree's head: `git rev-parse "$REVISION_HEAD:$PATH"` and
`git rev-parse "HEAD:$PATH"`. A file that merely exists in the revision is not
enough, since the revision may hold an earlier version. When any blob differs,
publish the head as a new revision and compare again. Then add a paragraph to
the patch description with `rad patch edit`, keeping its title and the rest of
its text, that begins `Working files:` and names that revision's ID, each
file's path and how to retrieve them:

```sh
rad patch checkout "$PATCH" --revision "$REVISION" --name "$BRANCH"
```

Every later edit of the description keeps this record. A session that resumes
ship takes the working files from the record, since a reshaped patch no longer
adds them. Working in the patch's worktree, it reads them in place with
`git show "$REVISION_HEAD:$PATH"`, where `REVISION_HEAD` is the recorded
revision's head, rather than checking out the revision: `rad patch checkout`
switches the branch of the worktree it runs in.

Read back the patch's base on the target branch (`BASE`) and its head (`HEAD`)
from the forge, and fingerprint the change as opened: its exact added and
removed lines, without line numbers, context or blob IDs. Leave the working
files the record names out of this and every later fingerprint, including a
recorded review's, with one `':(exclude)PATH'` for each: reshape removes them,
and a review of the change covers what remains.

```sh
git diff -U0 --no-color --no-ext-diff "$BASE" "$HEAD" -- . ':(exclude)PATH' | grep -v -e '^@@' -e '^index ' | sha256sum
```

Without working files, the pathspec after `"$HEAD"` is left out.

Invoke [weforge:reshape](../reshape/SKILL.md) on the patch's range, on the
current target branch. Add each removed file's disposition to the record, then
publish any rewrite as a new revision of the same patch, so that a rewrite on
the forge always comes with a complete record. When the worktree's head no
longer holds the files the record names, reshape has run: derive each
disposition the record lacks from the files at the recorded revision and the
reshaped change, add them, then publish. When reshape reports a requirement
within the agreed scope that the patch does not meet, stop and report it: the
patch merges once the requirement is implemented or the caller removes it from
scope. A reviewer or a resuming session reads the working files from the
recorded revision. A correction that review asks for is made on the reshaped
patch and never takes them back, and a change of scope approved in review goes
into the patch description beside the dispositions, with a decision in it going
into an ADR.

## 2. Review

Read back the base and head again after reshape and any rebase, and recompute the
fingerprint. A clean rebase, reordering or rewording leaves it unchanged; edited
content changes it. Reviews count when they come from the running identity or a
repository delegate. Review the change with the project's review practice unless
the patch records a counting accepting review of a revision whose fingerprint,
computed from the range the patch reports for that revision, equals the current
one, and no counting rejecting review of such a revision. A rebase that needed
conflict resolution is new content and is always reviewed, as is work that
arrives without an accepting review, such as a bounded change or a patch opened
outside a reviewing workflow. Handle findings with the receiving practice and
publish fixes as a further revision. Then record an accepting review of the
revision now published, its message summarising the review and the fixes.

## 3. Merge

Run the project's checks on the final tree, and read the final diff against the
target: it holds the patch's work and nothing else, such as a methodology's
ignored working files. Confirm that the patch introduces no working file, in
any commit or in the result. With the working-file locations the project's
instructions name as `LOCATIONS`, both of these print nothing:

```sh
git log -m --diff-filter=AMR --full-history --name-only --format= "$BASE..$HEAD" -- LOCATIONS
git diff --diff-filter=AMR --name-only "$BASE" "$HEAD" -- LOCATIONS
```

`-m` reads each merge commit against its parents, since a merge can add a file
that no other commit shows; `--full-history` keeps Git from skipping a merged
branch whose changes cancel out. A working file already on the target branch
may be removed by the patch; its earlier history is not the patch's. A file the
target branch added or changed, reported through a merge of the target, is not
the patch's either and stays.

Merge by fast-forwarding the target branch to the patch head on the forge,
pushing from the patch's worktree. If the target has moved, rebase the patch
onto it, publish the revision and apply step 2 again. Confirm that the forge
records the patch as merged. A refused push is a blocker: report it and stop
before delivery.

Once the forge records the patch as merged, bring the main checkout, the first
entry of `git worktree list`, up to the merged commit: with the target branch
checked out there, run `git merge --ff-only "$HEAD"` in it. Git refuses when the
checkout holds local changes to, or untracked files at, paths the merge touches,
or when its branch holds commits the merged commit lacks; leave the checkout as
it is then, and report what blocked it, with the files or commit IDs found there.
A main checkout on another branch or a detached HEAD is reported and left as it
is. Report any local changes that remain there after a fast-forward too. Delivery
runs from the patch's worktree, so a refused fast-forward does not hold it up.

## 4. Deliver

Follow the delivery procedure named in the project's instructions; when they name
none, the run ends at the merge, and the report says so. Run the procedure from
the merged commit in the patch's worktree, with its prerequisites, and verify the
delivered identity and behavior at the target. A delivery result already present
at the target is confirmed rather than repeated: never republish an immutable
artifact, recreate a tag or redeploy.

Once delivery is verified, or the run has ended at the merge, remove a worktree
created under `.worktrees/` or `worktrees/`; a worktree the harness created
belongs to the harness.

## Report

Report the patch, whether review ran and why, naming the recorded review it
relied on or recorded, the merged commit, whether the main checkout reached it,
and the delivery verified at its target, keeping merged and delivered distinct.
When something stops the run, report what completed and what remains.
