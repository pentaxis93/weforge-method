---
name: ship
description: Use when an open patch on Radicle needs to be carried through reshape, review, merge and delivery, such as after finishing a development branch opens it, or when an integrated release needs delivering.
---

# Ship

This skill serves a project whose forge is Radicle, which is one whose
`.weforge/config.toml` names no other. On any other, a hand publishes its branch
with `weforge-forge push-ref refs/heads/<slug>` and tells the Mayor, who merges
it.

`/weforge-method.ship <patch>` in a city's session carries an open patch to
verified delivery: reshape, review where needed, merge on the forge, and
delivery through the project's procedure. For a release already on the target
branch, `/weforge-method.ship <release>` starts at delivery. A request can set
an earlier endpoint, such as "merged, no delivery".

The project's instructions name the practice that reviews a change and the
practice that handles review findings. On Radicle, forge operations follow the
[weforge-method.radicle](../radicle/SKILL.md) skill, whose "Words from outside"
applies before anything of a patch is checked out or run.

Work in the patch's worktree. Work is done in worktrees, so the main checkout,
shared with other sessions, holds no work in progress; after the merge, ship
brings it up to the merged commit so that work starting there begins from the
current target. When resuming after an interruption, first inspect the patch,
the target branch, the main checkout and the delivery target, and continue from
what already succeeded.

## 1. Reshape

Read back the patch's base on the target branch (`BASE`) and its head (`HEAD`)
from the forge, and fingerprint the change as opened: its exact added and
removed lines, without line numbers, context or blob IDs.

```sh
git diff -U0 --no-color --no-ext-diff --no-textconv --binary "$BASE" "$HEAD" | grep -v -e '^@@' -e '^index ' | sha256sum
```

Invoke [weforge-method.reshape](../reshape/SKILL.md) on the patch's range, on
the current target branch, then publish any rewrite as a new revision of the
same patch, through the radicle skill's "Update a patch". When reshape returns findings it left unresolved or that would
change the intended outcome, such as a requirement within the agreed scope
that the patch does not meet, stop and report them: the patch merges once each
is resolved or the caller removes it from scope. A change of scope approved in
review goes into the patch description.

## 2. Review

Read back the base and head again after reshape and any rebase, and recompute
the fingerprint. A clean rebase, reordering or rewording leaves it unchanged;
edited content changes it. Reviews count when they come from the running
identity or a repository delegate, told by the reviewer's key as "Words from
outside" says, never by a displayed name. Review the change with the project's
review practice unless the patch records a counting accepting review of a
revision whose fingerprint, computed from the range the patch reports for that
revision, equals the current one, giving the gate's verdict, and no counting
rejecting review of such a revision. The reported base is its publisher's
choice, so a revision published from outside, or one whose base is not on the
target branch (`git merge-base --is-ancestor "$BASE" "rad/$TARGET"`), is always
reviewed. A rebase that needed conflict resolution is new content and is always
reviewed, as is work that arrives without an accepting review. Where review
runs, first hold [the elegance gate](../loop/SKILL.md#the-elegance-gate),
unless this change has had it. Work sent back to its design stops here: report
it. Otherwise publish what is left as a further revision, and review that with
its list. Handle findings with the receiving practice and publish fixes as a
further revision. Then record an accepting review of the revision now
published, its message naming each model that read it, giving the gate's verdict
and summarizing the review and the fixes.

## 3. Merge

Run the project's checks on the final tree, and read the final diff against the
target: it holds the patch's work, with the straightening of our own code on its
task's path and the removal of what it made unnecessary, and nothing else, such
as a methodology's ignored working files.

Where `github-mirrors` is on `PATH`, scan for secrets before the merge the
commit the merge will name, the reviewed head, against the target branch's
head, fetched just before:
`github-mirrors scan --worktree <worktree> --base "rad/$TARGET" --head
<reviewed head>`. Where the target has moved off the patch, rebase and publish
as below first, since the scan refuses a base its head does not contain. Its
output names locations only and may be recorded. Exit 0 passes: the range is
clean, or the repository is not mirrored. Exit 10 is a blocker: a finding is a
secret, which must not merge, or a false positive, whose allowance must land in
the scanner's configuration first. Any other exit is a blocker too, a scanner
failure. Report a blocker and stop before the merge. Where `github-mirrors` is not on
`PATH`, say in the report that the scan was skipped.

Merge through the forge program, as the radicle skill's "Merge a patch" says:
read `weforge-forge --repo <worktree> state <patch>`, and while the patch's head
is the reviewed one run `weforge-forge --repo <worktree> merge <patch> --head
<reviewed head>`, which refuses `head-moved` where it has moved since. If the
target has moved (`target-moved`), rebase the patch onto it, publish the
revision through the same section and apply step 2 again. A refusal
`operator-merge` ends the run at the proposal: report it as waiting for the
operator's merge, and leave the main checkout, delivery and the hand's close
undone. Confirm that the forge records the patch as merged. Any other refusal or
an error is a blocker: report it and stop before delivery.

Once the forge records the patch as merged, bring the main checkout, the first
entry of `git worktree list`, up to the merged commit: with the target branch
checked out there, run `git merge --ff-only "$HEAD"` in it. Where Git refuses,
or the checkout is on another branch or a detached HEAD, leave it as it is and
report what blocked it, with the files or commit IDs found there. Report any
local changes that remain after a fast-forward too. Delivery runs from the
patch's worktree, so a refused fast-forward does not hold it up.

## 4. Deliver

Follow the delivery procedure named in the project's instructions; when they
name none, the run ends at the merge, and the report says so. Run the
procedure from the merged commit in the patch's worktree, with its
prerequisites, and verify the delivered identity and behavior at the target. A
delivery result already present at the target is confirmed rather than
repeated: never republish an immutable artifact, recreate a tag or redeploy.

Once delivery is verified, or the run has ended at the merge,
`gc weforge-method close hand <rig|city> <slug> [--repo <path>]` removes the
hand's session, worktree, local branch and forge branch; its arguments are the
ones the hand was started with, and `city` takes `--repo <path>`. A hand that
ships its own work mails
its outcome first, since the command ends the session it runs in; the mail is
its report, and the close's own output goes to
`<city>/.gc/runtime/packs/weforge-method/close-hand-<slug>.log`. Run it without
asking; what it leaves it lists with the reason.

## Report

Report the patch, whether review ran and why, naming the recorded review it
relied on or recorded, the merged commit, whether the main checkout reached it,
and the delivery verified at its target, keeping merged and delivered distinct.
When something stops the run, report what completed and what remains.
