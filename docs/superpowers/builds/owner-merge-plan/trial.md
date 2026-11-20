# owner-merge's trial, in the plan phase

Run on 2026-11-20 by the plan's hand, working alone, for what the spec leaves
to the planner ("Left to the planner and the builder"), with facts 20 to 22
added that day for the plan's revision for the Radicle-only release. The
plan cites each item as "fact <n>". The forges' answers that the doubles read are reduced
under `captures/` beside this file. Nothing of the live city was read or
changed, beyond the plan's own bead.

No scratch city was made. Every question the spec leaves open is a forge's or
the code's, and none needs a city to answer it.

## GitHub

Run 00:47Z to 00:51Z from Babbie, through `gh` under the operator's own
login, on the private scratch repository `pentaxis93/weforge-adapter-trial`
that github-adapter's trial made: pull requests #6, #7 and #8. The factory's
App does not exist yet (github-adapter's parts 3a and 3b), so one account
played both the factory and the owner. What needs the two apart is fact 19.

1. **An author's own verdict.** On a pull request the account opened, a
   review that approves and one that requests changes are each refused with
   422 (`Can not approve your own pull request`, `Can not request changes on
   your own pull request`), and one that only comments is taken
   (`captures/github/review-*-own.refusal.json`). The owner's verdicts
   therefore need the factory's App to be the author, as the spec has it.
2. **A comment** (`issues/<n>/comments`) carries `id`, `user` (`login`, `id`,
   `type`), `author_association`, `created_at` and `updated_at`. An edit
   moved `updated_at` from 00:48:26 to 00:48:41 and left `created_at`
   (`captures/github/issue-comments.json`).
3. **A comment on code** (`pulls/<n>/comments`) carries `path`, `line`,
   `side`, `commit_id`, `pull_request_review_id`, `in_reply_to_id`,
   `created_at` and `updated_at`, and an edit moves `updated_at`. A comment on
   code written alone also makes a review of its own, `COMMENTED` with an
   empty body (`captures/github/review-comments.json`, `reviews.json`).
4. **A review** (`pulls/<n>/reviews`) carries `id`, `user`, `state`, `body`,
   `commit_id` and `submitted_at`, and no time of change. An edit of its body
   changed `body` and left `submitted_at` as it was. GraphQL gives a review's
   and a comment's `lastEditedAt` (`captures/github/graphql-edit-times.json`),
   which the REST calls do not.
5. **A bot.** A comment written by a workflow's token reads `user.login`
   `github-actions[bot]`, `user.type` `Bot`, `author_association` `NONE` and
   `performed_via_github_app` `{id, slug}`; its collaborator permission reads
   `none` (`captures/github/bot-permission.json`). The owner's reads `admin`.
   `GET users/<login>` gives the account's numeric `id`.
6. **Merges.** The forge's `head.sha` after a merge is the pull request's last
   head, however it merged; `merge_commit_sha` is the commit GitHub wrote;
   `merged_by` names the account (`captures/github/pull-*.json`).
   - A squash of the factory's head on an unmoved target (#6): the merge
     commit's one parent is the old target, its tree is the head's tree, and
     the head is not an ancestor of the default branch. (The owner's commit
     was meant to go on #6 first; its push failed, so #6 is a squash of the
     factory's head alone, and #7 carries the owner's commit.)
   - A rebase after an owner's commit and a moved target (#7): `head.sha` is
     the owner's commit, which descends from the factory's head; the merge
     commit is the rebased copy of it; neither the factory's head nor the
     owner's commit is an ancestor of the default branch, and the merged tree
     differs from the head's.
   - A merge commit after a moved target (#8): its parents are the target and
     the factory's head, the head is an ancestor of the default branch, and
     the trees differ.
   - The repository leaves the branch after a merge (`delete_branch_on_merge`
     false).
7. **Closed unmerged** (#7, before its merge): `state` `closed`, `merged`
   false, and a `merge_commit_sha` present all the same, GitHub's test merge;
   so a merge is read from `merged`, never from that field. A closed pull
   request takes and lists comments, and reopened it reads `open` with
   `closed_at` null (`captures/github/pull-closed-unmerged.json`).
8. **The merged head after its branch is gone.** With #6's branch deleted,
   `git fetch origin refs/pull/6/head` still brought its head.

## Radicle

Run 00:52Z to 01:16Z with Radicle 1.10.3 and `weforge-forge` at 03dfbf9,
under four Radicle homes of the trial's own in
`/var/mnt/scratch/owner-merge/plan/rad/`, each a node listening on the
loopback alone with static peers and no outside seed: the factory's node, the
owner's first device (a delegate), the owner's second device (not a
delegate) and a seed. The repository was public on that isolated network.

9. **The delegates.** The factory's node made the repository and added the
   owner's first device as a delegate with a threshold of 1, by `rad id
   update --delegate --threshold 1`, alone.
10. **Comments and reviews in `rad cob show`.** The first revision's id is
    the patch's id, and a comment names a revision. A revision's
    `discussion.comments` is keyed by the comment's id; each has `author`
    (the node's ID), `location` (null for a plain comment) and `edits`, a list
    of `{timestamp, body}` in milliseconds; an edit adds an entry with a new
    timestamp. A revision's `reviews` is keyed by the author's node ID: `id`,
    `verdict` (`accept` or `reject`), `summary` (edits, as a comment's),
    `comments` (on code) and `timestamp`. An author has one review of a
    revision: a second `rad patch review` printed `accepted` and changed
    nothing, and `--delete` removes only a draft, so a published verdict
    cannot be changed from the command line at 1.10.3
    (`captures/radicle/patch-comments-reviews-edits.json`).
11. **What reaches whom.** A comment from the owner's second device, not a
    delegate, reached the factory's node and the seed, each seeding the
    repository with scope `all`; with the seed's scope `followed`, a later
    one did not reach it. The factory's node's comment written after it left
    the delegates reached the owner's node and the seed (scope `all`). The
    trial measured a seed's scope and not the factory's node's, and did not
    measure a follow of the device; that a node seeding `followed` holds a
    followed device's entries is inferred from Radicle's scope, and the
    drill measures it.
12. **An owner's revision.** A push from the owner's node of
    `HEAD:refs/heads/patches/<id>` adds a revision authored by the owner; a
    push to `refs/patches/<id>` adds none.
13. **A merge of an owner's revision, by a merge commit, after the target
    moved.** The patch read merged. Its object's state names the owner's
    revision and that revision's commit, and `merges` is keyed by the
    delegate who merged. `weforge-forge state` read `head` as the factory's
    revision and `merged_commit` as the owner's revision's commit. The merge
    commit on the default branch is named nowhere in the patch
    (`captures/radicle/patch-merged-at-an-owner-revision.json`).
14. **Rebase and squash.** A rebase pushed to the default branch with no
    revision left the patch open. A rebase pushed first as the owner's
    revision, then to the default branch, merged it at that revision. A
    squash with no revision left it open, and pushing that squash, already on
    the default branch, as a revision afterwards made the patch merged at it
    at once. A squash pushed as a revision first, then to the default branch,
    merged it (`captures/radicle/patch-squash-*.json`).
15. **The canonical default branch, threshold 1.**
    - With the factory's copy behind the owner's (an ancestor of it), the
      canonical branch was the owner's.
    - With the two diverged, every push printed `could not determine target
      commit for canonical reference 'refs/heads/main', found diverging
      commits ... threshold 1`, and the canonical branch stayed at the last
      commit both agreed on: the owner's later pushes on their own line did
      not move it.
    - In a second run the factory's diverging push came first, and it
      descended from the canonical branch, which moved to it. The owner then
      merged a patch by a fast-forward on their own line: the push printed
      `Patch ... merged`, and `state` read it merged, while the canonical
      branch stayed on the factory's copy, which does not hold that merge.
    - While the copies diverged, the owner's identity update was refused
      with the same error.
    - The owner restored agreement alone, by merging the factory's copy into
      their own and pushing; the canonical branch moved to that merge.
16. **An identity change.** With the factory's node and one owner device as
    delegates and a threshold of 1, a revision of the identity signed by the
    owner's device alone read `Quorum no` until the factory's node accepted
    it. How Radicle counts that quorum was not measured further.
17. **A delegate's push merges.** A push from the factory's node that moved
    its own copy of the default branch to a patch's head, meant to restore
    agreement, recorded that patch as merged by the factory. A delegate's
    push to the default branch is a merge, whichever delegate makes it, as
    the spec's "Who can merge" says.

## The code

18. **What a running build reads of the rig's checkout.** A task's worktree
    is made detached at the forge's head, which `weforge-forge default-branch`
    fetches into `refs/weforge/default-branch/<branch>`, or at a blocker's
    head read from the blocker's worktree
    (`assets/workflows/do-work/prepare-stacked-worktree.md`); publish's `push`
    reads the same default-branch answer and its own detached delivery
    worktree (`assets/workflows/publish/propose.md`). No step reads the
    checkout's branch or working tree after the build starts. A close that
    brings the checkout level while another build runs moves nothing those
    steps read. Only the pack's own prompts were read: the steps the formulas
    inherit from upstream, and where Gas City starts a step's session, were
    not, so the drill observes a close during another build.

## Not measured here

19. **What needs the factory's App.** Whether an owner watches, and is
    notified of pull requests in, a repository the App created; how an
    owner's approving review and their review that requests changes read
    beside the App's comments; and how GitHub marks the App's own bot. Each
    needs the App and its owner as two accounts, so each is measured by
    github-adapter's App trial (its part 3b) or, failing that, by a hand
    with the App before the plan's part 8 is slung (its Task 9.1). Until
    the plan's revision for the Radicle-only release, that was part 4 and
    Task 7.2.

## Added for the Radicle-only release

Run on 2026-11-20 at about 05:40Z by the hand that revised the plan for the
Radicle-only release, working alone, because github-adapter's fixtures for
Radicle's reviews and delegates no longer come before this change. One
Radicle home of the revision's own, under
`/var/mnt/scratch/owner-merge/revision/`, with Radicle 1.10.3 and no node
running, so that nothing left the host: it made a repository, added a second
identity of its own as a delegate with a threshold of 1, and opened a patch.
The home was removed once its captures were taken. Nothing of the live city
or the operator's node was read or changed.

20. **A review that carries the review's record.** `rad patch review
    <patch> --revision <revision> --accept -m <message>`, with the review's
    record of github-adapter's plan (its Decision "The review's record") as
    one message of three paragraphs, keeps the message whole as the body of
    the review's `summary`, and prints `✓ Patch <short id> accepted`. A second
    review by the same author prints the same and changes nothing, as fact 10
    found (`captures/radicle/patch-review-record-and-comments.json`,
    `patch-review-again.txt`).
21. **A comment's identifier.** `rad patch comment <revision> -m <first> -m
    <second>` joins the two with a blank line and prints a box that holds a
    short identifier only. With `-q` it prints the comment's full identifier
    alone, on the first line (`patch-comment-quiet.txt`). With no node
    running each write also prints `✗ Hint: Node is stopped. ...` on
    standard output and exits 0.
22. **The delegates, the identity, the seeding and the follows.** `rad
    inspect --delegates` prints one DID a line, followed by ` (<alias>)`
    where the node knows an alias for it (`inspect-delegates.txt`). `rad
    inspect --identity` gives the delegates and the threshold as JSON
    (`inspect-identity.json`). `rad inspect --policy` names the repository's
    seeding scope in one line, `all` or `followed`, or says that the
    repository is not seeded (`inspect-policy-all.txt`,
    `inspect-policy-followed.txt`, `inspect-policy-none.txt`). `rad follow`
    and `rad seed` print boxed tables and have no JSON form, so a follow is
    read from a row's `did:key:` value (`follow-list.txt`, `seed-list.txt`).
    `rad self --did` prints the running DID (`self-did.txt`).
