---
name: radicle
description: Use when opening, updating, reviewing, reading back, merging or deleting a Radicle patch, pushing to a Radicle repository, or when work needs, starts from or resolves a Radicle issue, including a change requested of another repository.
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
messages from safely quoted variables. Git refuses a push option that contains a
newline, so a message goes as one `patch.message` option per paragraph, each on
a single line: the first is the title and each further one a paragraph of the
description. Open a patch through the magic ref:

```sh
git push -o no-sync -o "patch.base=$BASE" \
  -o "patch.message=$TITLE" -o "patch.message=$PARAGRAPH" \
  rad "$HEAD:refs/patches"
```

The push output names the patch ID. `rad patch set "$PATCH"` associates the
current branch with it.

## Update a patch

Publish a new revision of the same patch through its explicit ref. When the
history was rewritten, lease the update on the head the patch had. The revision
message goes as one `patch.message` option per paragraph, as when opening:

```sh
git push -o no-sync --force-with-lease="refs/heads/patches/$PATCH:$OLD_HEAD" \
  -o "patch.message=$PARAGRAPH" rad "$HEAD:refs/heads/patches/$PATCH"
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

Then resolve each issue the patch description says it resolves: comment on it
with the patch and the merged commit, and mark it solved.

```sh
rad issue comment "$ISSUE" -m "Resolved by patch $PATCH, merged as $HEAD."
rad issue state --solved "$ISSUE"
```

## Patches that will not be merged

A patch has three lasting states that matter here: open, merged and archived.
An archived patch is still stored and listed with `--archived`, so archiving
tidies the list of open patches without removing anything. When the project has
decided against a patch, or its content reached the target branch by another
route, delete it:

```sh
rad patch delete "$PATCH"
git push -o no-sync rad ":refs/heads/patches/$PATCH"
```

The first command removes the running identity's part of the patch: its
revisions and its own reviews and comments. Parts that other identities wrote
stay until they delete them. The second removes the patch's head from the
running identity's refs in storage, which otherwise keeps the discarded commits
there, and the local `rad/patches/$PATCH` tracking ref with it. Delete without
asking; the decision against the patch is the authority.

The patch's local branch and its worktree are discarded with it. Remove the
worktree with `git worktree remove` and delete the branch with `git branch -D`,
without asking. When it is unclear whether something was discarded, such as a
worktree another session may still be using, leave it and report it.

A patch can be what keeps commits retrievable. A fetch from the repository
receives the head of each open patch, and stops receiving it once the patch is
archived or deleted. When another repository pins a commit that only a patch
still reaches, keep that patch open, say so in a comment on it that names the
dependant, and delete it when the dependant has moved.

Merged patches stay merged because the target branch is only ever
fast-forwarded. If the target's history is replaced anyway, Radicle reports
every patch merged into the old history as reverted and open. Delete those
whose content the new history carries, and those the project has decided
against; one that will be merged again stays open.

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

## Issues

An issue asks a repository for a change. `ISSUE` is its ID: `rad issue show`
reports the full ID and `rad issue list` its short form, and either resolves.
`--repo "$RID"` runs an issue command against another repository from anywhere.

Open an issue when work needs a change in another repository first, such as a
delivery that waits on a consumer, or when work is deferred by agreement, such
as part of a plan that a patch leaves for later. Check
`rad issue list --all --repo "$RID"`
for one that already asks for it, then open it with its title and description
in safely quoted variables:

```sh
rad issue open --repo "$RID" -t "$TITLE" -d "$DESCRIPTION"
```

The output names the issue ID. The description states what must change and why,
and names the requesting repository's RID and the commit or patch that needs the
change. Where the requesting repository states the dependency, such as a
delivery prerequisite, it names the issue and its repository's RID;
`rad issue show "$ISSUE" --repo "$RID"` tells whether it is solved, and the
dependency is removed once it is.

Work from an issue by reading it with its comments, `rad issue show "$ISSUE"`,
and name it in the patch description: `Resolves issue <ISSUE>.` Close an issue
left without a change with a comment saying why:

```sh
rad issue comment "$ISSUE" -m "$REASON"
rad issue state --closed "$ISSUE"
```

### Sub-issues

A change that spans repositories has one home repository, which holds its spec,
plan, evidence and home issue. When such a change needs a change in another
repository, the request issue there is a sub-issue. Every change has a slug,
two or three words in kebab case that name it in every tool; the home issue
carries it as a label and as its first body line, `Slug: <slug>`. Read the
slug, `$SLUG`, from the home issue, and open the sub-issue with the
`sub-issue` label and the slug as a second label:

```sh
rad issue open --repo "$RID" -t "$TITLE" -d "$DESCRIPTION" \
  --labels sub-issue --labels "$SLUG"
```

The description's first line names the home issue by its full ID, and its
second line gives the change's slug:

```text
Part of <home repository name> (<home RID>) issue <full home issue ID>.
Slug: <slug>
```

The rest of the description states the local change and its completion in
full, so that someone who cannot read the home can work the part and judge it.
A session that starts on a sub-issue reads the slug from its `Slug:` line and
names its branch and worktree with it, so that the part carries the change's
name in this repository too.

To give an issue that already exists its slug, add the label and insert the
`Slug:` line into its description. `rad issue edit -d` replaces the whole
description, so pass the current description with the line inserted. The
issue object holds the description unwrapped, as the body of the first
comment in its `thread`; `rad issue show` prints it reflowed in a box:

```sh
rad cob show --repo "$RID" --type xyz.radicle.issue --object "$ISSUE" --format json
rad issue label "$ISSUE" --add "$SLUG" --repo "$RID"
rad issue edit "$ISSUE" -d "$DESCRIPTION" --repo "$RID"
```

A sub-issue is worked from its home: read the home issue first and work the
part as it directs. An unattended loop skips it. When the home wants the
repository's own session or loop to take the part, it releases the part by
removing the label:

```sh
rad issue label "$ISSUE" --delete sub-issue --repo "$RID"
```

The "Part of" line stays. Whoever closes the last part checks the home issue's
listed parts and completion condition before closing the home issue.

## Recover after interruption

Compare the local branch, the patch head, the Radicle target ref and the patch's
merge record before retrying. If the target already contains the patch head,
confirm the merge record instead of pushing again, then resolve any issue the
patch resolves that is still open. If the target contains it but the patch is
still open, examine the canonical refs to find why the merge was not recorded;
the patch stays as it is while you do. `rad patch cache` refreshes cached state,
which is not evidence of a merge. Report a discrepancy that cannot be reconciled
safely.
