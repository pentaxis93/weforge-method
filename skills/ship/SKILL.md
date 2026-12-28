---
name: ship
description: Use when an open proposal, a patch or a pull request, needs to be carried through reshape, review, merge and delivery, such as after finishing a development branch opens it, or when an integrated release needs delivering.
---

# Ship

`/weforge-method.ship <id>` in a city's session carries an open proposal to
verified delivery: reshape, review where needed, merge on the forge, and
delivery through the project's procedure. A proposal is the forge's patch or
pull request, named by the `<id>` the forge gives it. For a release already on
the default branch, `/weforge-method.ship <release>` starts at delivery. A
request can set an earlier endpoint, such as "merged, no delivery".

The project's instructions name the practice that reviews a change and the
practice that handles review findings. Every act on the forge goes through
`weforge-forge`, as the [weforge-method.forge](../forge/SKILL.md) skill teaches,
and reads the same on either forge. A Radicle project adds the
[weforge-method.radicle](../radicle/SKILL.md) skill, whose "Words from outside"
applies before anything of a patch is checked out or run.

Work in the proposal's worktree. Work is done in worktrees, so the main
checkout, shared with other sessions, holds no work in progress; after the
merge, ship brings it up to the merged commit so that work starting there begins
from the current default branch. When resuming after an interruption, first
read the proposal (`state`), the default branch (`default-branch`), the main
checkout and the delivery target, and continue from what already succeeded.

## 1. Reshape

Read the proposal, which brings its head into the worktree and gives the range
of the change, from `base` (`BASE`) to `head` (`HEAD`):

```sh
weforge-forge --repo <worktree> state <id> --fetch
```

Fingerprint the change as opened: its exact added and removed lines, without
line numbers, context or blob IDs.

```sh
git diff -U0 --no-color --no-ext-diff --no-textconv --binary "$BASE" "$HEAD" | grep -v -e '^@@' -e '^index ' | sha256sum | cut -c1-64
```

Invoke [weforge-method.reshape](../reshape/SKILL.md) on that range, on the
current default branch, which `default-branch` gives, then publish any rewrite
as a new revision of the same proposal. Pass the title and description that
`state` gave, unless the update means to change them. `<base>` is the commit of
the default branch that the new head is built on:

```sh
weforge-forge --repo <worktree> propose --id <id> --head <head> --base <base> \
  --title <title> --body-file <file> --branch <slug> --lease <the head last proposed>
```

When reshape returns findings it left unresolved or that would change the
intended outcome, such as a requirement within the agreed scope that the
proposal does not meet, stop and report them: the proposal merges once each is
resolved or the caller removes it from scope. A change of scope approved in
review goes into its description.

## 2. Review

Read the base and head again after reshape and any rebase, recompute the
fingerprint, and read what is recorded. A clean rebase, reordering or rewording
leaves the fingerprint unchanged; edited content changes it.

```sh
weforge-forge --repo <worktree> reviews <id>
```

Review the change with the project's review practice unless a review that
counts accepts it with a fingerprint equal to the current one, and no review
that counts rejects that change. A review without a fingerprint is not relied
on. The reported base may be its publisher's choice, so a revision published
from outside, or one whose base is not on the default
branch (`git merge-base --is-ancestor "$BASE" <default head>`), is always
reviewed. A rebase that needed conflict resolution is new content and is always
reviewed, as is work that arrives without an accepting review. Where review
runs, first hold [the elegance gate](../loop/SKILL.md#the-elegance-gate),
unless this change has had it. Work sent back to its design stops here: report
it. Otherwise publish what is left as a further revision, and review that with
its list. Handle findings with the receiving practice and publish fixes as a
further revision. Then record an accepting review of the revision now
published:

```sh
weforge-forge --repo <worktree> review <id> --head <head> --verdict accept \
  --fingerprint <fingerprint> --body-file <record>
```

`<record>` names each model that read it, gives the gate's verdict and
summarizes the review and the fixes.

## 3. Merge

Run the project's checks on the final tree, and read the final diff against the
default branch: it holds the proposal's work, with the straightening of our own
code on its task's path and the removal of what it made unnecessary, and nothing
else, such as a methodology's ignored working files.

Where `github-mirrors` is on `PATH`, scan for secrets before the merge the
commit the merge will name, the reviewed head, against the default branch's
head, which `weforge-forge --repo <worktree> default-branch` reads just before:
`github-mirrors scan --worktree <worktree> --base <default head> --head
<reviewed head>`. Where the default branch has moved off the proposal, rebase
and publish as above first, since the scan refuses a base its head does not
contain. Its output names locations only and may be recorded. Exit 0 passes: the
range is clean, or the repository is not mirrored. Exit 10 is a blocker: a
finding is a secret, which must not merge, or a false positive, whose allowance
must land in the scanner's configuration first. Any other exit is a blocker too,
a scanner failure. Report a blocker and stop before the merge. Where
`github-mirrors` is not on `PATH`, say in the report that the scan was skipped.

Wait for the checks, and while the proposal's head is the reviewed one, merge
it:

```sh
weforge-forge --repo <worktree> state <id> --wait
weforge-forge --repo <worktree> merge <id> --head <reviewed head>
```

Give the wait a time limit of at least 360 seconds. `merge` refuses
`head-moved` where the head has moved since. If the default branch has moved
(`target-moved`), rebase onto it, propose the revision and apply step 2 again to
what changed. A refusal `operator-merge` ends the run at the proposal: report it
as waiting for the operator's merge, and leave the main checkout, delivery and
the hand's clearing undone. `blocked` means the repository's rules withhold the
merge: stop and report its message. Any other refusal or an error is a blocker:
read `state`, report it and stop before delivery.

Once `state` reads `merged`, take its `merged_commit`, which on GitHub may
differ from the head that was tested. Run `weforge-forge --repo <worktree>
default-branch`, which brings that commit into the repository. Then bring the
main checkout, the first entry of `git worktree list`, up to it: with the
default branch checked out there, run `git merge --ff-only <merged_commit>` in
it. Where Git refuses, or the checkout is on another branch or a detached HEAD,
leave it as it is and report what blocked it, with the files or commit IDs found
there. Report any local changes that remain after a fast-forward too. Check the
merged commit out in the proposal's worktree, `git checkout --detach
<merged_commit>`; delivery runs there, so a refused fast-forward does not hold
it up.

Close each issue the merge answers: every one in `state`'s `resolves`, and every
one the proposal's beads name as an external reference, with `--in` for one in
another repository:

```sh
weforge-forge --repo <worktree> close-issue <issue> --solved --slug <slug> --proposal <id>
```

## 4. Deliver

Follow the delivery procedure named in the project's instructions; when they
name none, the run ends at the merge, and the report says so. Run the
procedure from the merged commit in the proposal's worktree, with its
prerequisites, and verify the delivered identity and behavior at the target. A
delivery result already present at the target is confirmed rather than
repeated: never republish an immutable artifact, recreate a tag or redeploy. A
delivery's tag is made from the merged commit and published with `push-ref`:

```sh
weforge-forge --repo <worktree> push-ref refs/tags/<tag>
```

Once delivery is verified, or the run has ended at the merge, a hand that
shipped its own work clears its piece: `gc weforge-method clear --done "<what
landed and was delivered>" --proposal <id>`. The proposal is what proves the
work landed where the merge wrote new commits. A hand mails its outcome first,
since the command ends the session it runs in; the mail is its report, and the
clear goes on in a unit whose log is
`<city>/.gc/runtime/packs/weforge-method/clear-<bead or alias>.log`. Run it
without asking; what it leaves it names on the bead, with the reason, and hands
to the Mayor. The Mayor clears a hand that another's merge finished, with
`gc weforge-method clear <bead or alias> --done "<what>" --proposal <id>`, and
`--session <id>` where its session still runs.

## Report

Report the proposal, whether review ran and why, naming the recorded review it
relied on or recorded, the merged commit, whether the main checkout reached it,
the issues closed, and the delivery verified at its target, keeping merged and
delivered distinct.
When something stops the run, report what completed and what remains.
