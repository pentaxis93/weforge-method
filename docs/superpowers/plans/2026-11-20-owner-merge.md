# Owner merge: implementation plan

Date: 2026-11-20. Status: planned by a hand the Mayor charged on 2026-11-20,
working alone, from the approved spec as revised on 2026-11-18, after a trial
of the forges in the plan phase that revised the spec's Radicle passages on
2026-11-20 where the spec left them to it, and after one outside review,
taken in under The review's round. Revised the same day for the operator's
decision that the factory release is Radicle-only, by a hand the Mayor
charged, working alone, under The two halves and The revision's round.
Slug: `owner-merge`. Home: weforge-method, with one part in weforge-commons.

**Spec:** `docs/superpowers/specs/2026-11-17-owner-merge-design.md`
(weforge-method).

> **For agentic workers:** parts 2 to 6 and part 8 are weforge-method rig
> parts, built by the dispatched path (`superpowers-build-from-convoy` over one
> convoy each, slung by the Mayor) from the build inputs `gc weforge-method
> derive` makes from this plan. A task's brief is what its bead carries, with
> this plan's Global Constraints and Decisions. Part 1 is a hand's, in
> weforge-commons. Parts 7 and 9 are the Mayor's, with a hand for each drill.
> Parts 1 to 7 are the factory release's; parts 8 and 9 are the next
> release's (The two halves). Steps use checkbox (`- [ ]`) syntax.

**Goal:** in a city whose owner merges, a build ends in success at its
reviewed proposal, and the work waits under a record on its part that holds no
session and no rig. A patrol of the wake reads each waiting proposal from its
forge: a merge the forge records, of any shape, closes the part and removes
what the build left with no hand; a close unmerged is reported as declined;
what the owner writes on the proposal reaches the Mayor, who answers there
under the factory's own identity and starts a round only at the owner's word.
The card shows the wait as a stage of its own, `merge`. A hand's proposal and a
branch the Mayor proposes wait and are noticed the same way. The factory
release builds and proves it on Radicle; the next release adds GitHub.

**Architecture:** a new module, `src/wait.rs`, alone reads and writes the
wait's record, and a new program, `weforge-wait`, gives it its commands: `gc
weforge-method wait` (part 2), `gc weforge-method answer` and the doctor's
check (part 5). Part 2 splits the merged rule in two (whether a proposal
merged, whether a commit is proven merged) and teaches `close build` the wait
and the close at an owner's merge, and `close sweep` to leave a waiting part.
Part 3 gives the card its `merge` stage, `route proved` its proof at a
proposal, and the wake's sweep its rule for a hand whose proposal waits. Part
4 gives `weforge-forge` on Radicle what the wait reads and writes: `state`'s
head of a merged or owner-touched patch and a fetch of it, a `propose --id`
that replaces no commit the factory did not make, the owner's DIDs,
`comments` and `comment`, the owner's reading on `default-branch`, the
close's fetch of the merged head, and `review` and `reviews`, which
github-adapter's part would have built. Part 5 ends a build at `proposed` when
the merge is refused for the owner, records publish's review on the proposal,
reports the end through `wake-closed`, adds the patrol, `wake-waits`, and the
`answer` command and the doctor's check. Part 6 writes the words that teach
it and the records. Part 7 delivers each part and drills the whole on Radicle
in a scratch city. In the next release, part 8 gives the GitHub adapter the
same reads and writes, with `branches` and `delete-ref` there, and the words
for GitHub; part 9 measures what needs the factory's App and drills the whole
on GitHub.

**Tech Stack:** Rust 1.98.1 in the pack's crate with its existing dependencies
and no new one (weforge-commons ADR 0014); the pack's test double
(`src/bin/test_double.rs`) and its fixtures; Gas City 1.5.1+7497 and its
orders and doctor checks; bd 1.3.2; Radicle 1.10.3; Nix flakes. Part 8, in
the next release, adds GitHub's REST API through `gh api` and git over
HTTPS, as github-adapter's adapter drives them.

## The two halves

The operator decided on 2026-11-20, at about 03:32Z, that the factory release
is Radicle-only, and that GitHub support moves to the next release, first in
it: the GitHub adapter, GitHub issues, the factory's App, owner-merge's
GitHub half and the work that rests on the App. The approved GitHub specs
stand, as the next release's first work. Their reasons: WeForge loses none of
its identity by shipping on Radicle alone; the Radicle path works end to end,
and the city proves it by shipping on Radicle every day; the GitHub side is
new machinery, an App never built among it; and before the factory ships
GitHub with confidence, it has to ship on GitHub every day itself.
owner-merge stays a gate of the factory release in its Radicle form, and
nothing designed for GitHub is thrown away.

So the plan is in two halves.

- **The factory release: parts 1 to 7.** None of them needs anything of
  github-adapter, the factory's App or fact 19. Together they build the wait
  on Radicle and prove it there end to end (Task 7.2). Every forge-neutral
  piece of the spec is in them: the record, the close, the card, the route's
  proof, the sweep, publish's end at `proposed` and its review, the patrol,
  `answer`, the doctor's check, the words and the records.
- **The next release: parts 8 and 9.** Part 8 builds the GitHub adapter's
  half of every verb part 4 builds on Radicle, and the words for GitHub; part
  9 measures what needs the App (fact 19) and drills the whole on GitHub. They
  follow github-adapter's part 4, which is itself the next release's.

**The Decisions keep both forges.** Where a Decision gives a clause for
GitHub, the clause is part 8's, and nothing of this release builds it. Every
other clause is this release's. A builder of parts 2 to 6 reads a GitHub
clause only to keep the forge-neutral code open to it.

**What this release builds in place of github-adapter's part 4.** Six
things that the plan took from that part are now this plan's to build or to
leave:

- **`review` and `reviews` on Radicle,** which publish's review (Decision 19)
  and the merged check's proposed case (Decision 21) need. Task 4.7 builds
  them, with the review's record, as github-adapter's plan decides them
  (Decision 26). In the next release github-adapter's Task 4.6 builds GitHub's
  half and finds Radicle's built (Left to the Mayor).
- **The forge's seam.** Part 4 is written against `src/forge.rs` and
  `src/bin/forge.rs` as they stand, with the Radicle adapter alone; in the
  next release github-adapter's Task 4.1 moves them behind its seam, with
  what this change added.
- **The forge skill.** It does not exist in this release. Task 6.2 teaches the
  verbs this change adds in the `radicle` skill, where a session learns the
  forge today; in the next release github-adapter's Task 4.7 moves them into
  the forge skill with the rest.
- **The route of `ship`'s update.** `ship` publishes a rewrite with git, as
  the `radicle` skill's "Update a patch" teaches, so a round's push would not
  pass `propose --id`'s refusal. Task 4.3 moves that update onto `weforge-forge
  propose --id` with its lease, as factory-definition's part 3 moves the
  skills' merge onto `weforge-forge merge`.
- **The round's review.** `ship` records its review with `rad patch review`
  and a message of its own, as the `radicle` skill's "Record a review"
  teaches, so a round's review would not carry the review's record the spec's
  "A round" asks. Task 6.2 moves both onto `weforge-forge review`, which Task
  4.7 builds.
- **The Mayor's form for a hand's branch and a branch it proposes.** The
  fragment today names only that the form ends with `gc weforge-method close
  hand`; github-adapter's Task 4.7 would have written the form through the
  verbs. Task 6.1 writes it for Radicle: `weforge-forge default-branch`,
  `propose`, `state` and `merge`, and at the refusal `operator-merge`, `gc
  weforge-method wait`.

The `radicle` skill's other writes (opening a patch, deleting one that will
not be merged) stay as they are until github-adapter's Task 4.7 moves them;
merging moves with factory-definition's Task 3.5.

github-adapter's test that there is one path to the forge is not in this
release; the rule it tests is a Global Constraint all the same, and each
part's review reads it.

## The order

The spec's build is one part with one chain. This plan cuts it into five
weforge-method parts in this release, so that what needs nothing outside it
builds now, and each part needs only what is merged before it. The charge
asked it, the parts are each a coherent piece of the pack, and the spec's
whole is unchanged. This release's one outside dependency is
factory-definition's part 3, the settings file and the factory's autonomy,
which holds `operator-merge`; it is not merged on 2026-11-20, and it waits on
native-watch. The next release's half also needs github-adapter's part 4, the
adapter and the review verbs on GitHub, and its App and minter.

| Part | Release | Needs factory-definition's part 3 | Needs github-adapter | Needs of this plan |
| --- | --- | --- | --- | --- |
| 1, weforge-commons: the record | this | no | no | this plan merged |
| 2, the wait's record and the close at an owner's merge | this | no | no | this plan merged |
| 3, the card, the route's proof and the sweep's hand | this | no | no | part 2 |
| 4, the forge's reads and writes on Radicle | this | no | no | part 2 |
| 5, the build's end at its proposal, the patrol and the answer | this | yes | no | parts 3 and 4 |
| 6, the words and the records | this | yes | no | parts 1 and 5 |
| 7, the delivery and the drill on Radicle | this | yes, delivered | no | parts 2 to 6 |
| 8, the forge's reads and writes on GitHub, and its words | next | delivered | its part 4, and the App measured (Task 9.1) | parts 2 to 6 |
| 9, what needs the App, the drill on GitHub | next | delivered | delivered, with the App and its minter | part 8, and part 7's drill done |

**Parts 1 and 2 go first,** side by side, the day this plan merges. **Part 3**
follows part 2. **Part 4** follows part 2, in either order with part 3.
**Part 5** follows parts 3 and 4 and factory-definition's part 3. **Part 6**
follows part 5 and part 1. Each weforge-method part is delivered to Babbie
after its merge (Task 7.1). **Part 8** follows github-adapter's part 4 and
Task 9.1 in the next release, and **part 9's drill** follows part 8's
delivery.

**Parts 2 to 4 change nothing in WeForge's city.** Its city sets the merge
line, so no build there ends at `proposed` and no wait's record is written.
What parts 2 and 4 change on that path is held to what today does: a factory's
merge is of the tested commit, so the merged head is the tested commit, the
close proves it as before and closes the part, and `propose --id` on a
reshaped head leases on the head the caller last proposed, which is the head
the forge holds (Review Focus 2). `review` and `reviews` are new verbs that
nothing calls until part 5. Part 5 brings the two changes the spec's Goals
name: publish records its review on the proposal, and a merge the owner makes
by hand is accepted as any owner's.

**Overlaps with work in flight.** factory-definition's part 3 writes the
`operator-merge` park into `assets/workflows/publish/merge.md` and the
fragment, and its Tasks 3.1 and 3.3 change `src/wake.rs`, `tests/wake.rs` and
`src/bin/forge.rs`, which Tasks 3.3, 5.3 and part 4 also change; its Task 3.5
changes `skills/ship/SKILL.md` and `skills/radicle/SKILL.md`, which Tasks 4.3
and 6.2 also change. Part 5 replaces that park with the end at `proposed`, on
the text as it finds it, and whichever of the others lands second rebases on
the first. In the next release github-adapter's part 4 moves `src/forge.rs`
to `src/forge/` and rewrites the callers, carrying what part 4 of this plan
added; part 8 is written against its plan and applies to the code as it finds
it. model-policy's part 4 changes
`src/capacity/routes.rs` and the card's routes line; Task 3.2 changes `route
proved` and Task 3.1 the card's stages, and whichever lands second rebases on
the other. native-watch's parts 1 to 4, planned on 2026-11-20, change
`src/wake.rs`, `src/bin/wake.rs` and the wake's orders, removing
`wake-crashed` and adding `wake-doctor`, and re-pour the Mayor's fragment,
which Tasks 3.3, 5.3, 5.4 and 6.1 also change; whichever lands second
rebases on the other, and Task 6.4's amendment of ADR 0024 counts the wake's
orders as `main` then holds them. factory-definition's part 5 (the upgrade) reads
`weforge.forge.merge.refused=operator-merge` on an open helper root to know a
build stopped at its proposal; with this change no such root exists, and the
Mayor has that exception left out of part 5's brief, or removed after it
(Left to the Mayor).

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The patrol"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact. The trial's record is
  `docs/superpowers/builds/owner-merge-plan/trial.md`, cited as "fact <n>", and
  the forges' answers that the doubles read are under
  `docs/superpowers/builds/owner-merge-plan/captures/`.
- **No test freezes approved text** (the operator's decision of 2026-11-19).
  No new or changed test compares prose with a stored copy or asserts a
  sentence, a phrase or a heading of a help file, the README, a record, a
  fragment, a skill, a prompt or a mail. A test of the machinery that carries
  text is wanted: that a program's output carries a fact as a field or a
  line's prefix, that a mail is sent once with its key, that a mail carries no
  store ID and none of a fixture's entry text, that a help file exists for
  each command form a program parses, that each `gc weforge-method <command>`
  a text names is a command of the pack. A test that today pins the words of
  a passage a task rewrites (in `tests/publish.rs`, `tests/fragment.rs`,
  `tests/skills.rs`, `tests/hand.rs` and `tests/pack.rs`) is turned into a
  machinery test or removed in the task that rewrites the passage, never
  given the new words.
- **One path to the forge.** Every read and write of a forge goes through
  `weforge-forge` (the spec's Anti-goals). The pack's other programs run
  `git` only on local repositories: a descent test, a tree read, a ref under
  `refs/weforge/`. What this change gives a verb (a patch's update, a
  review, a comment) the skills do through that verb, and name no `rad` or
  `git` command for it. github-adapter's part 4 adds a
  test that there is one path in the next release; until then each task's
  review reads its diff for the rule, and from then the test passes after
  every task of part 8.
- **One record.** No code outside `src/wait.rs` names a `weforge.wait.*` key
  or parses its value; the close, the card, the sweep, the patrol and the
  commands call it.
- **The live city is untouched by parts 2 to 6 and part 8.** No test, step or
  verification runs `gc`, `bd`, `rad` or `gh` against the city on Babbie, its
  stores, the operator's Radicle node or a GitHub repository. Tests use the
  test double, temporary directories and the trial's captures.
- **Nothing private, no store IDs.** Every commit message, text, fixture,
  bead comment and mail is public: it names the change by its slug,
  `owner-merge`, never by a store ID, names no host path of the operator's
  home, and holds nothing of the operator's own record. No mail carries the
  text of an owner's entry.
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's declarations and this plan's, and nothing beyond them.
- Tests follow the style of the file they join: `tests/close_build.rs` and
  `tests/close_sweep.rs` (real `git` in temporary repositories, `gc` and
  `weforge-forge` from the double), `tests/wake.rs` (`WakeTest`, `SweepTest`,
  `WEFORGE_NOW`), `tests/forge.rs` (answers mode, fixtures built from
  captured shapes), and in part 8 `tests/forge_github.rs`, which
  github-adapter's part 4 adds. A new or changed test is seen failing
  before its code changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`. This change writes one, Task 6.4's.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/owner-merge/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached (`setsid -f
  nohup nix flake check < /dev/null >
  /var/mnt/scratch/owner-merge/<task>-check.log 2>&1`) and read from the log's
  end. One Nix command at a time; `free -m` first, and stop below 1 GiB
  available.
- Each task ends with `cargo test` for its named tests, `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check` passing; a part's last
  task runs `nix flake check`, weforge-method's `Checks:` line.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **The forge decides a merge, and nothing else does.** Whether a proposal
   merged reads `state`'s `status` and `merged_commit` alone: no head, no
   checks, no shape. Nothing refuses, re-opens or leaves unclosed a merge the
   forge records because of how it was made (Tasks 2.2, 2.4).
2. **The factory's own merge is unchanged.** In a city with the merge line,
   the close's output for a merged build, the part's close reason, the
   levelling and the removals are what they were, and `propose --id` on a
   reshaped head still publishes it (Tasks 2.4, 4.3).
3. **Nothing is removed that is not proven, or that a session works in.** The
   close keeps by a ref what the merge does not hold, removes nothing an open
   session or task names, and leaves a part open where a round's work is not
   in the merge (Task 2.4).
4. **No entry of the owner's goes unmailed.** The patrol mails before it
   writes what would stop it mailing, looks at nothing of the factory's, and
   each way a write can be lost errs toward a second mail (Tasks 5.4, 5.5,
   5.6).
5. **No commit the factory did not make is replaced.** `propose --id` refuses
   a head that does not descend from the proposal's present head unless the
   caller's lease names that head (Task 4.3).
6. **The factory's words are told from its owner's by their authors.** No
   mark is written or read for it; `factory`, `counts` and `owner` come from
   the identities alone (Task 4.4).
7. **A wait is never a failure.** Nothing of a wait is `blocked`, parked,
   counted as running or mailed as a failure (Tasks 3.1, 5.1, 5.3).
8. **A review claims no more than it shows.** `reviews` counts a review only
   where its author is the running node or a delegate, and reads a head and
   a fingerprint only from the record's own first line; a review without the
   record is reported with no fingerprint (Task 4.7).
9. **The factory release stands alone.** Nothing of parts 1 to 7 reads
   GitHub's settings, calls an adapter or a verb this release does not
   build, names the forge skill or waits on fact 19; a GitHub clause of a
   Decision is left for part 8 (The two halves).

---

## What the trial established

The trial ran on 2026-11-20, on the scratch GitHub repository github-adapter's
trial made and on four isolated Radicle nodes of its own (the trial's record,
facts 1 to 19), and the plan's revision for the Radicle-only release added
facts 20 to 22 from an isolated Radicle home of its own. Where it settles a
point the spec left open, the Decisions below carry it. The GitHub facts are
part 8's and part 9's. In short:

- **GitHub.** A comment and a comment on code each carry `updated_at`, which an
  edit moves; a review carries no time of change in the REST calls, so its
  version is a digest (facts 2 to 4). A comment on code written alone makes an
  empty `COMMENTED` review of its own (fact 3). A bot reads `user.type` `Bot`
  and its permission `none` (fact 5). After every shape of merge `head.sha`
  is the pull request's last head, and a squash or a rebase leaves the tested
  commit off the default branch, so the proof reads descent from the merged
  head (fact 6). A closed pull request still shows a `merge_commit_sha`, so a
  merge is read from `merged` (fact 7). `refs/pull/<n>/head` outlives the
  branch (fact 8).
- **Radicle.** A merged patch names its merged revision and that revision's
  commit, and no merge commit; today's `state` reports the factory's revision
  as `head` even where the owner's revision merged (fact 13). A squash already
  on the default branch is recorded by pushing it as a revision (fact 14).
  Where the delegates' copies diverge, the canonical branch stops following
  the owner: it stays at the last agreed commit, or on the factory's copy
  where that copy moved it first, and in both cases the owner's merges stop
  reaching it; the owner restores agreement alone by merging the factory's
  copy (fact 15). A non-delegate device's entries reached a seed with the
  scope `all` and not one with `followed` (fact 11); that a follow of the
  device would do the same is inferred, and the drill measures it.
  A review cannot be changed once published, from the command line at 1.10.3
  (fact 10). A review keeps a message of several paragraphs whole, so it can
  carry the review's record (fact 20). A comment's full identifier is printed
  only with `-q` (fact 21). The delegates and the threshold are read as JSON
  from `rad inspect --identity`, the seeding scope from `rad inspect
  --policy`, and the follows from `rad follow`'s table (fact 22).
- **The code.** The pack's own steps read nothing of the rig's checkout after
  a build's start (fact 18), so the close may bring the checkout level while
  another build runs; upstream's inherited steps were not read, and the drill
  observes it.
- **Not measured.** What needs the factory's App (fact 19): Task 9.1, in the
  next release.

The spec was revised from facts 11, 13, 14, 15 and 17 (its The revision of
2026-11-20). No fact contradicts a decision of the operator's.

## Decisions this plan makes

Taken out before the change landed, as more than the factory needs: the mail at an answer that cannot be written (Decision 24), the doctor's reading of a rig only to learn whether the owner's list holds the factory (Decision 25), and the close's mail at its third failing run, which is mailed at its first (Decision 23).

Within the spec and its "Left to the planner and the builder", settled here so
that every brief can carry them.

### The wait's record

1. **The keys and their layout** (the spec's "The wait's record"). `src/wait.rs`
   names them and alone reads and writes them, each one key of the bead's
   metadata:

   | Key | Value |
   | --- | --- |
   | `weforge.wait.proposal` | the forge contract's identifier |
   | `weforge.wait.repository` | an absolute path |
   | `weforge.wait.since` | UTC, `YYYY-MM-DDTHH:MM:SSZ` |
   | `weforge.wait.build` | the build root's identifier |
   | `weforge.wait.heads` | full commits separated by single spaces, oldest first, none repeated |
   | `weforge.wait.declined` | UTC, as `since` |
   | `weforge.wait.read` | entries separated by single spaces, each `<kind>:<id>@<version>`, a set |
   | `weforge.wait.merged` | a full commit |
   | `weforge.wait.reported` | cases separated by single spaces, each `<case>@<UTC>`, one per case: `unreadable`, `cannot-merge`, `owner-unnamed`, `owner-is-factory`, `close-failed`, and `merged` for a hand's or the Mayor's wait whose merge was mailed |
   | `weforge.wait.unanswered` | one line, `<reason>: <message>` |

   `<kind>` is `comment`, `review` or `code`, and `<version>` is the
   `version` `comments` gives (Decision 15), neither holding a space or an
   `@`. A writer of a set adds what is missing and keeps the rest; a reader
   asks membership alone. A malformed value is read as absent and reported
   once on standard error, so that a hand-edited key costs a mail and never
   hides an entry.

2. **`gc weforge-method wait <bead> --proposal <id> --head <commit> [--repo
   <path>] [--city <path>]`** runs `weforge-wait record` with the same
   arguments. It reads the bead with `gc bd show`, from whichever scope the
   working directory's `gc bd` reaches, or the city's with `--city`. Where the
   bead holds no `weforge.wait.proposal`, it writes the proposal, the
   repository and `since` (now); it adds the head to `heads` where it is
   absent; it changes nothing else. `--repo` defaults to the main checkout of
   the repository the working directory is in (the parent of `git rev-parse
   --path-format=absolute --git-common-dir`), since a hand's worktree does not
   stay. A bead whose record names another proposal is refused (exit 2) and
   nothing is written. It prints one line per key it wrote, `recorded: <key>`,
   and `level: <bead>` where it wrote nothing. A head that is not a full
   commit, or a proposal that is blank, is refused before any write.

### The merged rule

3. **Two halves** (the spec's "What counts as the owner's merge").
   `merged::merged(&state) -> Option<Merged>` is `Some` when `status` is
   `merged` and `merged_commit` is a full commit, with `Merged { commit, head
   }` taking `merged_commit` and `head` from the answer; it asks nothing else.
   `merged::holds(env, repo, holder, commit) -> bool` is `holder == commit` or
   `git merge-base --is-ancestor <commit> <holder>` exits 0 in `repo`; an
   object absent from `repo` is not held. `merged::proven(env, repo, merged,
   default_head, commit)` is `holds(merged.head, commit) || holds(default_head,
   commit)`. Today's `merged_commit(state, tested)` goes, and its callers take
   these.

4. **The merged check** (`weforge-merged-check`) passes where `merged` is
   `Some` (part 2), or in the proposed case (part 5, Decision 21), and in no
   other.

### The close

5. **`close build` for a build that proposed.** Where the helper root records
   `gc.build.publish_reason=proposed`, the close first writes the wait's
   record on the part (`weforge.publish.part`), from the helper's values alone
   and before it reads the forge: `proposal`, `repository` (the helper's
   `weforge.publish.repository`, or the rig's path), `since`, `build` (the
   build root) and the tested commit as the first of `heads`, each only where
   absent; under `--discard` it writes nothing, so that a record the Mayor
   removed before a discard does not return. It then reads `state`. Open, it prints `waits: part <part>:
   proposal <id>`, removes nothing and exits 0. Merged (an owner who merged
   before the build's own close), it goes on to the close at a merge
   (Decision 6), and the record stays for the patrol, which mails the merge
   and removes it. Unreadable, it fails as today, and the record stands, so
   that the patrol reads the wait and mails `unreadable`. Run again, it writes
   nothing more. A build that did not record `proposed` writes no record, and
   an open proposal there is refused as today.

6. **`close build` at a merge.** Its steps, each skipping what is done, in
   today's order where today has the step (the checkout is levelled first, as
   today):
   1. `weforge-forge state <id>` reads `merged` (Decision 3), and
      `weforge-forge default-branch` fetches the default branch. **The
      checkout** is brought level with `merged_commit` by a fast-forward, as
      today (`checkout_target`, `Level::Merged`), except where the default
      branch does not hold `merged_commit` (`unread`, below), where it is left
      with `left: checkout <path>: the default branch does not hold the
      merge`, so that it never moves past the forge's default branch.
   2. The factory's heads are `weforge.wait.heads` where the part holds them,
      otherwise the tested commit alone; the newest is the last. The merged
      head is `merged.head`.
   3. **Proof.** Where neither the tested commit nor the newest head is
      proven, the close writes the ref `refs/weforge/replaced/<part>` at the
      newest head in the repository (`git update-ref`, where absent), records
      `weforge.close.replaced=refs/weforge/replaced/<part>` on the part, and
      prints `kept: ref refs/weforge/replaced/<part>`, before it removes
      anything.
   4. **The record of the merge** on the part: `weforge.close.merged_commit`
      and `weforge.close.merged_at` as today; `weforge.close.merged_head`, the
      merged head; and `weforge.close.as_tested`, which is `yes`, `pushed`,
      `moved` or `unread`. The merge's commit is the oldest commit on the
      default branch's first-parent line that holds `merged_commit`, which on
      GitHub is `merged_commit` itself and on Radicle the commit that brought
      the revision in (fact 13). `pushed` where the merged head is none of the
      factory's heads; otherwise `moved` where the merge's commit's tree is
      not the merged head's, and `yes` where it is; `unread` where the default
      branch does not hold `merged_commit`.
   5. **The guard.** Open sessions' `work_dir` and `worker_dir` (`gc session
      list --json`) and open beads' `work_dir` in the rig's scope and the
      city's guard their paths, by `close sweep`'s rule; a guarded worktree or
      working directory is left with `left: <path>: an open session names it`
      or `an open task names it`. The session the close runs in
      (`GC_SESSION_ID`, or `GC_ALIAS`), and the build's own beads (its root,
      its helper root, their steps and the convoy's members), guard nothing,
      so that the pointer's own close removes what it removes today. The
      sweep's `Guard` moves to `src/close.rs` and both use it.
   6. **Removals** as today: the delivery worktree and branch, the members'
      worktrees and parked refs, the working directory, the convoy.
   7. **The part.** It closes, with `Merged as <merged_commit>`, where no task
      beneath it is open and the merged head holds the newest of the
      factory's heads, or holds none of them (the ref keeps the work). Where a
      task is open beneath it, or the merged head holds an earlier head of the
      factory's and not the newest, the close records the merge and leaves
      the part open, printing `recorded: part <part> weforge.close.merged_commit`
      as today.
   8. **The proposal's branch on GitHub** (part 8, Task 8.6, in the next
      release): where `state` names a `branch` and `branches` lists it,
      `weforge-forge delete-ref refs/heads/<branch> --lease <merged head>`;
      on Radicle nothing, since a patch's branch is the patch's, so in this
      release the step does nothing. github-adapter's part 4 builds neither
      `branches` nor `delete-ref` on GitHub, so Task 8.6 builds both.

   In a city whose factory merges, the merged head is the tested commit, so
   step 3 keeps nothing, step 4 records `yes`, step 7 closes the part as
   today, and the output is today's, in today's order, with the new keys on
   the part.

7. **`close hand`'s proof** is today's (the tip held by the default branch's
   head), or `--proposal` reads `merged` and `holds(merged.head, tip)`. A tip
   the merged head does not hold is refused as today, so a hand whose commits
   an owner replaced keeps its worktree and closes with `--discard` on a
   recorded decision.

8. **`close sweep` and a waiting part.** It closes no part that carries
   `weforge.wait.proposal`, and leaves every ref under
   `refs/weforge/replaced/`. Every other step is as today: a waiting part's
   tasks' worktrees are not removed, since the part records no merge.

### The card, the proof and the sweep

9. **The card's stage `merge`,** after `build` (the spec's "The card"). A line
   is in it when its current phase's bead carries `weforge.wait.proposal`, or
   a part of it does and has no open task beneath it, and no build of the line
   runs; a line whose waiting part records `weforge.wait.declined` is in it
   whatever its tasks. Its note says what waits, `plan` or `part <repository>`
   (the part's `member:` label), and `waits for the operator's merge since
   <since>`, or `declined`. Notes beside it, each from the record:
   `merged; a round's work is unsettled` (`weforge.wait.merged`), `cannot be
   watched` (`reported` holds `unreadable` or `cannot-merge`), `the operator's
   word is not read here` (`owner-unnamed` or `owner-is-factory`) and `an
   answer could not be written` (`unanswered`). A line in `build` with a
   waiting part carries `a proposal waits for the operator's merge`. A line
   in `merge` is not `parked`, `held` or `idle`, and is not counted under
   Running. `--json` gives each line's `wait`: `{"what", "since",
   "declined", "notes"}`, where `notes` holds stable codes and not the
   printed words: `part-waits`, `merged-unsettled`, `merged` (a hand's or
   the Mayor's wait whose merge was mailed), `unwatchable`, `word-unread`
   and `unanswered`; the printed card turns each code into its
   words, and tests read the codes. `merged-unsettled` is read only on a
   part, since only a part's record is marked `merged` (Decision 23). An
   empty `merge` stage prints as an empty `build` stage does.

10. **`route proved <task> --proposal <id>`,** beside `--merge <commit>` and
    `--run`, exactly one of them. It records
    `weforge.capacity.proof.proposal=<id>` and closes the task with `Proved by
    the proposal <id>`. A standing proof is one with a valid `proof.merge`,
    `proof.run` (the janitor city) or a non-blank `proof.proposal`; `route
    show` prints `proven by proposal <id>` for the last, the whole identifier
    and never cut to twelve characters as a merge's commit is (a GitHub
    proposal is a short number), and `route set` and the card accept it as
    proven. A proposal is never stored in `proof.merge`.

11. **The sweep's hand.** A charged bead carrying `weforge.wait.proposal` is
    neither quiet, gone nor not started; the sweep passes over it and keeps no
    episode for it. A charged bead with no record is read as today.

### The forge

Each Decision here gives Radicle's reading, which part 4 builds, and then
GitHub's, which part 8 builds in the next release.

12. **`state`.** On Radicle, an open patch's `head` is the newest revision,
    in the timeline's order, whose author is the running node or one of the
    owner's listed DIDs (Decision 16), every author compared as a `did:key:`
    value (a comment's author is a bare node ID, a review's and a revision's
    `{"id": "did:key:..."}`); a merged patch's `head` is the merged
    revision's commit (the object's `state.commit`, the commit of the
    revision `state.revision` names), which is also its `merged_commit`
    (fact 13). Where neither the node nor a listed DID wrote a revision, as
    on a patch another node opened, `head` is the patch author's newest
    revision, today's rule. Where `radicle.toml` cannot be read, `state` takes
    today's rule too, says so once on standard error and does not fail, so
    that a bad file parks no publish. `merge` keeps merging the head `state`
    names; in a city with the merge line, publish's `open-pr` checks that head
    against the tested commit before it merges and after (`merge.md`), and
    `ship` reviews the head it reads, so an owner's revision is never merged
    untested. `state <id> --fetch`
    also brings the head into the repository as
    `refs/weforge/proposals/<id>/head`, from the revision's author's patch
    branch in the node's storage; the answer gains `"fetched":
    "refs/weforge/proposals/<id>/head"`, and a fetch that fails is an error.
    On GitHub (part 8) `head` is `head.sha` as github-adapter's adapter reads
    it, the answer gains `branch`, `head.ref`, and `--fetch` brings the head
    from `refs/pull/<n>/head` (fact 8).

13. **`propose --id <id> [--lease <commit>]`.** It reads `state` first. A head
    that descends from the present head (`merge-base --is-ancestor`) is pushed
    as today, with no lease. Any other head is pushed only with `--lease`
    naming the present head, and then under a lease on it; without `--lease`,
    or with one that names another commit, it is refused `{"refused":
    "proposal-moved", "head": "<present head>"}`, exit 3, before any push.
    On Radicle the factory pushes to its own namespace's
    `refs/heads/patches/<id>`, which never holds an owner's revision, so the
    two are kept apart: the check that `--lease` names the present head, and
    a git lease on the factory's own last revision of the patch, the tip of
    that ref, added whenever the head does not descend from that tip,
    whatever the caller passes. So a round's head that descends from an
    owner's revision, and so from the present head, is pushed with no
    caller's lease but under the git lease on the factory's own ref, which a
    plain push would not move. Radicle does not refuse a stale push, so on
    Radicle the check holds as of the `state` read just before the push, and
    a revision written in between is not seen.
    On GitHub (part 8) the push's git lease is on the present head, which is
    the branch's head. publish's `push` passes `--lease
    <weforge.forge.propose.revision>` where it proposes again with `--id`.
    `ship` publishes a rewrite through the `radicle` skill's "Update a
    patch", which becomes `weforge-forge propose --id` passing the head it
    last proposed as `--lease` (Task 4.3); a round's hand passes none, since
    it only adds commits.

14. **`default-branch --owner`, the owner reading.** Only with `--owner`,
    which the patrol and the doctor alone pass, so that publish, the close,
    the sweep and `ship` read the default branch as today. The answer gains
    `"owner": {"merge": "ok" | <case>, "word": "ok" | <case>}`, and a
    reading that fails is the case `unread` in the answer, never a failure of
    the verb. `merge` on Radicle: `owner-not-delegate` where no listed DID is
    a delegate, `threshold` where the listed DIDs among the delegates are
    fewer than the threshold (both read from `rad inspect --identity`, fact
    22), `diverged` where the node's own copy of the default branch
    (`refs/namespaces/<node>/refs/heads/<branch>` in its storage) and a
    listed delegate's copy are not on one line, either not holding the other
    (fact 15, both its runs), otherwise `ok`. `word`: `owner-unnamed` where
    the forge's list is empty, `owner-is-factory` where it holds the
    factory's identity, on Radicle `device-not-held` where a listed DID that
    is not a delegate is neither followed by the node (a row of `rad
    follow`) nor read by a seeding scope of `all` (`rad inspect --policy`;
    facts 11, partly inferred, and 22), and `factory-not-delegate` where the
    running node is not a delegate, since then the network may not carry its
    answers (the spec's "The owner's word"), otherwise `ok`. The owner can
    still merge in both of the last two, so both are the doctor's alone and
    the patrol mails neither. `merge` on GitHub (part 8): `ok` where the
    owner's account has `admin` or `write` on the repository, read by the
    login that `GET user/<owner_id>` gives now, so that a rename does not
    make it false (Decision 16), otherwise `cannot-merge`.

15. **`comments <id>`** answers `{"entries": [...]}`, oldest first by `at`,
    each `{"kind", "id", "author", "at", "version", "text", "verdict",
    "path", "line", "factory", "counts", "owner"}`; `verdict`, `path` and
    `line` are null where they do not apply. It reads a closed proposal as it
    reads an open one.
    - Radicle: each revision's comments (`code` where `location` is set,
      otherwise `comment`), its reviews (`review`) and their comments on code
      (`code`). `author` is the DID; `version` is the last edit's timestamp,
      UTC with milliseconds; `text` the last edit's body; `verdict` `accept`
      or `reject` (fact 10). `factory`: the author is the running node.
      `counts`: the factory's identity or a delegate, `reviews`' own rule
      (Decision 26). `owner`: the author is one of the owner's listed DIDs
      (Decision 16). Every author, the running node's and the delegates', is
      compared as a `did:key:` value, whichever form the object gives.
    - GitHub (part 8): the pull request's comments (`kind` `comment`), its
      comments on code (`code`) and its reviews (`review`), every page. A
      review `PENDING` is left out, and so is a `COMMENTED` review with an
      empty body, which only carries comments on code (fact 3). `author` is
      `user.login`; `version` is `updated_at` for a comment and a comment on
      code, and `sha256:` with the first 16 hex digits of the digest of
      `<state>\n<body>` for a review (fact 4); `verdict` is `approve`,
      `request-changes`, `comment` or `dismissed`. `factory`: `user.id` is
      the settings' `bot_id`. `counts`: the factory's identity, or an account
      that is not `Bot` whose permission is `admin` or `write`, `reviews`'
      own rule (one read per author per call); `factory` is settled before
      `counts` reads `Bot`. `owner`: `user.id` is the owner's (Decision 16).

16. **The owner's identities.** On Radicle `owner_dids`, a list of
    `did:key:` values, in the factory's settings for Radicle, `radicle.toml`,
    found where every program of the pack finds it: the file that
    `WEFORGE_RADICLE_SETTINGS` names, an absolute path, where it is set,
    which a scratch city's environment alone does, so that a drill beside the
    live city reads a list of its own and the live city's file is never
    written for it; otherwise `/etc/weforge/radicle.toml` where it exists,
    otherwise `.config/weforge/radicle.toml` under the home that the running
    account's passwd entry names, never `HOME` or `XDG_CONFIG_HOME`, which a
    session's environment may replace. An absent file is an empty list, and
    an unknown key is an error. `src/radicle_settings.rs` reads it. The factory's identity is `rad
    self --did`. On GitHub (part 8) the account that registered the App:
    `owner_id`, with `owner_login` for the mails, from the factory's settings
    for GitHub, `github.toml`, which github-adapter's registration writes and
    which is found the same way; that list has one entry, and the factory's
    identity is `bot_id`.

17. **`comment <id> --body-file <file>`.** Radicle: `rad patch comment <the
    newest revision> -q -m <paragraph> ...`, each paragraph a `-m`, the
    comment's identifier read from the first line of its output (fact 21),
    then announced as the adapter's other writes are. The answer is `{"id",
    "announced"}`; a refusal is `gone` where the forge no longer holds the
    proposal. GitHub (part 8): one comment on the pull request, as written,
    and the refusal also github-adapter's `not-installed`.

### The build's end and the patrol

18. **`open-pr` at the refusal `operator-merge`** records on the helper root
    `gc.build.publish_status=published`, `gc.build.publish_action=push_pr`,
    `gc.build.publish_reason=proposed`, `gc.build.publish_recorded_at` and
    `gc.build.publish_artifact_path`, and finishes, so that the merged check
    passes it (Decision 21). It parks on any other refusal, and on a `ci` of
    `fail` or `pending`, as today. On Radicle it reads plain `state`, whose
    `ci` is `none`; `state --wait` is github-adapter's, and joins in the
    next release with the GitHub adapter. Its recovery
    path, which today accepts an already merged proposal only at the tested
    head with `ci` `pass` or `none` and parks on any other head, accepts a
    proposal that reads merged by the first half of the merged rule (Decision
    3), any head and any `ci`, in both of its branches, the one after an
    attempt marker and the one with none (around line 39 of `merge.md`), so
    that an owner's merge by hand in a city
    with the merge line is accepted as any owner's (the spec's Goals). The
    confirmation after the factory's own `merge` keeps today's checks, since
    that merge names the head it expects.

19. **`push` records the build's review** after each `propose`, new or with
    `--id`: `weforge-forge review <id> --head <tested commit> --verdict accept
    --fingerprint <fingerprint> --body-file <the review's summary>`, the
    fingerprint by `ship`'s command over the proposal's `base..head`, the
    summary the build's evidence file's review section. A refused review
    parks, as a refused propose does. `review` on Radicle is Task 4.7's
    (Decision 26).

20. **The pointer's two outcomes.** On a helper that records `merged`, as
    today. On one that records `proposed`, it copies `propose.id` and
    `propose.revision`, records published, push_pr and `proposed` on the build
    root, runs `gc weforge-method close build <build root>`, which prints
    `waits:`, and closes the build root passing.

21. **The merged check's proposed case.** The helper root records
    `gc.build.publish_reason=proposed`; the city's settings, loaded by
    factory-definition's `settings` module, which `weforge-forge merge`
    reads, hold no `merge = "factory"`; `state` reads `open`, `head` the
    tested commit, `ci` `pass` or `none`; and `reviews` (Decision 26) holds a
    review that counts, `accept`, at the tested commit. Anything else fails
    it.

22. **`wake-closed`'s case `proposed`.** A helper root or a build root that
    closes with `gc.outcome=pass` and `gc.build.publish_reason=proposed`:
    the wake runs `gc weforge-method close build <build root>` (the helper's
    `weforge.publish.caller_root`, or the root itself), then mails the Mayor
    once under `weforge.wake.closed.proposed.<first 12 hex of the digest of
    the proposal>`, so that whichever root it reads first mails and the other
    folds. Where the close found the proposal already merged (Decision 5), the
    mail says so, and the patrol's mail of the merge follows. A helper root
    that records `proposed` is no longer left to its build.

23. **The patrol, `weforge-wake waits`,** run by `orders/wake-waits.toml`
    every five minutes (cooldown), city scope, `no_work_gate = true`, with a
    timeout of four minutes; it starts no new wait after 150 seconds of its
    run, which leaves one close its time. It lists, in the city's scope and
    each rig's, every bead carrying `weforge.wait.proposal`, closed beads
    among them, and reads them least recently read first by
    `<city>/.gc/runtime/packs/weforge-method/wake-waits.json`, `{"read": {<bead>:
    <UTC>}}`, written by a rename and kept under a lock as the wake's other
    files are; a lost file loses only the order. For each wait, by the
    spec's table of states:
    - `default-branch --owner` once per repository per run, `state <id>`,
      and `comments <id>` where the owner's word is read.
    - **Merged, a build's wait** not yet marked `weforge.wait.merged`: the
      patrol runs `gc weforge-method close build <build>` and decides by its
      exit status and its lines, never by the part's status alone. A close
      that failed or was cut short (a nonzero exit) is mailed nothing and
      written nothing, and the next run runs it again, since each of its
      steps skips what is done. The part's line decides, matched whole:
      `closed: part <part>`, or `gone: part <part>` with nothing after it, is
      the part closed, mailed `merged` whatever the exit status (a later step
      that failed does not hide the merge), and then the record is removed;
      `recorded: part <part> weforge.close.merged_commit`, or `gone: part
      <part> weforge.close.merged_commit` on a rerun over a part already left
      open, is the part left open for a round's work, mailed
      `merged-unsettled`, and then the record is marked `merged`. A close
      with no part's line and a nonzero exit is the failure above; where it
      fails at three runs in a row, the case `close-failed` is mailed once
      by `reported`'s rule. A record marked `merged` gets no more merge mails; its
      entries are still read, so that the owner's answer to the Mayor's
      question on the merged proposal is mailed.
    - **Merged, a hand's or the Mayor's wait** (no `build`): the patrol runs
      no close, mails `merged`, and then adds the case `merged` to
      `reported`, so that the merge is mailed once; the Mayor removes the
      record when it has closed the hand (the spec's "The wait's record"), and
      the card shows the line's note `merged` in place of its time.
    - **Archived**: where `declined` is absent, mails `declined`, then writes
      it. **Open** where `declined` is present: removes it, and mails
      nothing.
    - **An entry** of `comments` that is not the factory's, that counts or is
      the owner's, and whose key is not in `read`: mails `written`, then adds
      every such entry's key to `read`.
    - **A case that stops it reading:** `unreadable` (`state` failed, or the
      repository is gone), `cannot-merge` (the owner reading's `merge` is
      neither `ok` nor `unread`; an `unread` reading mails nothing and is
      read again next run), `owner-unnamed` and `owner-is-factory` (its `word`; under the
      second, `comments` is not read). Each is mailed only where `reported`
      lacks it, then added; a case that no longer holds is removed, so that
      its return mails again. `device-not-held` is the doctor's, not mailed.
    Every mail is the wake's (`send` and `follow`): to the Mayor with
    `--notify`, a dedup key `weforge.wake.waits.<case>.<first 12 hex of the
    digest of the proposal, the case and the verdict or the sorted entry
    keys>`, and a nudge; its subject names the slug, the rig and the case,
    and its body names how to read the line (`gc --city <city> bd ... list
    --label <slug>`), and no store ID and no entry's text. It prints one line
    per act: `read:`, `closed:`, `mailed:`, `recorded:`, `removed:`,
    `stopped: limit`.

24. **`gc weforge-method answer <bead> --body-file <file> --entries
    <key>[,<key>...]`** runs `weforge-wait answer`. It reads the record's
    proposal and repository; runs `weforge-forge --repo <repository> comment
    <id> --body-file <file>`; where the forge took it, adds the entries to
    `read` and removes `unanswered`, and prints `answered: <comment id>`;
    where it refused or failed, adds nothing, writes `unanswered` as
    `<reason>: <first line of the message>`, mails the Mayor where the bead
    held no `unanswered` before (key `weforge.wait.unanswered.<digest of the
    bead and the reason>`), and exits 2 for a refusal and 1 for a failure. A
    key in `--entries` that is malformed refuses the command before the
    comment.

25. **The doctor's check `waits-watchable`** runs `weforge-wait check --city
    "$GC_CITY_PATH"` in `doctor/formulas-win/run.sh`'s manner: exit 2, an
    error, where an owner's list holds the factory's identity; exit 1, a
    warning, naming with its case each repository whose owner reading is not
    `ok`, read for every repository where a proposal waits and, in a city
    whose settings hold no `merge = "factory"`, for every rig's repository
    whether or not a proposal waits there (the spec's "Who can merge": the
    requirement is on every repository on Radicle), and naming a forge whose
    list is empty where a proposal waits; exit 0 otherwise. A repository
    whose factory's node is no longer a delegate is `factory-not-delegate`.

### The review verbs on Radicle

26. **`review` and `reviews` on Radicle** (weforge-commons' ADR 0023, whose
    two verbs ADR 0020 already counts). github-adapter's plan decides both
    verbs for both forges, in its Decision "The review's record" and its
    Task 4.6; that part is the next release's, so Task 4.7 builds their
    Radicle half here, as that plan decides it, and github-adapter's Task 4.6
    then builds GitHub's beside it.
    - Parser: `review <id> --head <commit> --verdict accept|reject
      --fingerprint <64 hex> --body-file <file>` and `reviews <id>`.
    - **The review's record,** the same text on both forges:

      ```text
      Review: <accept|reject>, at <40-hex head>, fingerprint sha256:<64-hex>.

      This is the factory's own review, made by a separate session of the factory, and not a second person's approval.

      <the body file, as written>
      ```

      `forge::review_record` writes it, and `forge::read_review_record` reads
      the first line (`^Review: (accept|reject), at ([0-9a-f]{40}),
      fingerprint sha256:([0-9a-f]{64})\.$`) and requires the second
      paragraph exactly; only the record's own first line is read, so a body
      that itself begins with a review line changes nothing. `--fingerprint`
      is the 64 hex digits alone.
    - `review`: `state` first; a proposal that is not open is refused with
      its status, and a `--head` other than `state`'s `head` is refused
      `head-moved`, so that a review is never written on a head an owner has
      replaced; then `rad patch review <patch> --revision <the revision whose
      oid is the head> --accept|--reject -m <record>` (fact 20), and
      `{"announced": <bool>}` as the adapter's other writes give it.
    - `reviews`: `rad self --did`, `rad inspect --delegates` (the DID before
      any alias, fact 22), and for each revision in the timeline's order each
      entry of its `reviews` map: `author.id`, `verdict` and the last body of
      `summary`. A summary that reads as a record gives its verdict, head and
      fingerprint; any other is reported with Radicle's verdict, the
      revision's `oid` and `"fingerprint": null`. A review counts when its
      author is the running DID or a delegate. The answer is `{"reviews":
      [{"verdict", "head", "fingerprint", "author", "counts"}]}` in the
      forge's order, the author a DID.

## Parts, in order

### Part 1: weforge-commons, the record

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`. A hand's, charged by the Mayor, any time after this
plan merges. The part is done when the record and its three amendments are on
weforge-commons' `main`, its number the next free at its merge.

**Requirements**

1. One record decides what the spec's "The records" gives: a build ends at its
   reviewed proposal where the owner merges, and the work waits under a record;
   the forge is the record of the owner's verdict, and a merge is what the
   forge says, with its difference from what was tested recorded and never a
   gate; the step that confirms an owner's merge is the patrol; the factory
   answers its owner on the proposal, under its own identity, by dissent first
   and by refusing only what it can show to be broken. It cites ADR 0033 for
   the two identities and amends no mark.
2. It amends ADR 0020 (the contract has thirteen verbs, `comments` and
   `comment` among them), ADR 0031 (its consequence on the time before this
   feature has ended) and ADR 0032 (the proof at an owner's merge is the
   merged head's descent, and what it does not hold is kept by a ref).

#### Task 1.1: the record and its amendments

**Covers:** 1, 2

The hand writes the record in weforge-commons' form, from the spec's "The
records", "Principles this feature applies" and "For the operator", with the
operator's decisions as the spec states them and the reasons it gives. It
lands before the contract it describes is built, and cites ADRs 0031 and 0033,
which are still Proposed, so its status is Proposed, and it is accepted with
them at the feature's completion, by weforge-commons' own way of accepting a
record (Left to the Mayor). It adds the amendments' lines to ADRs 0020, 0031
and 0032 as those records' own
"Amended by" convention has them, and the index. It carries the change through
`ship` in weforge-commons, whose city sets the merge line.

Verify: weforge-commons' checks pass, and the record and the three amended
records are on its `main`.

### Part 2: weforge-method, the wait's record and the close at an owner's merge

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 2.1 to 2.5 in order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge. It adds a program, `weforge-wait`, so its
delivery is the programs' on Babbie (Task 7.1). It needs neither
factory-definition's part 3 nor github-adapter's part 4. The part is done
when the wait's record and `gc weforge-method wait`, the merged rule's two
halves, `close build` on an open proposal and at an owner's merge, `close
hand`'s proof and `close sweep`'s leaving of a waiting part, with their help,
are on `main`.

**Requirements**

1. One module holds the wait's record, and `gc weforge-method wait` writes it
   for a hand's or the Mayor's proposal, idempotently.
2. Whether a proposal merged is what its forge says; whether a commit is
   proven merged is the merged head's descent or the default branch's; the
   merged check and `close hand` judge by them.
3. `close build` for a build that ended at `proposed` writes the wait's
   record before it reads the forge, and removes nothing while the proposal
   is open.
4. `close build` at a merge proves what it removes, keeps by a ref what the
   merge does not hold, records how the merge differs from what was tested,
   removes nothing a session works in, and leaves the part open where a
   round's work is not in the merge.
5. `close sweep` closes no waiting part and leaves the refs of replaced
   history.

#### Task 2.1: the wait's record and `gc weforge-method wait`

**Covers:** 1

**Files:**
- Create: `src/wait.rs`, `src/bin/wait.rs` (the binary `weforge-wait`), `commands/wait/{help.md,run.sh}`, `tests/wait.rs`
- Modify: `src/lib.rs`, `Cargo.toml` (the binary), `tests/version.rs` (its program list), `flake.nix` where it lists the programs, `docs/delivery.md` and `README.md` (the program list and the command list)

**Brief:**

The record and its first writer (the spec's "The wait's record"; Decisions 1
and 2). `src/wait.rs`: the key constants; `Record` read from a bead's
metadata JSON, each key's value parsed by Decision 1's layout, a malformed one
read as absent with one line on standard error; and the writes as `gc bd
update <bead> --set-metadata <key>=<value>` and `--unset-metadata <key>`
arguments, each set written whole from the set read and the members added.
`src/bin/wait.rs` is `weforge-wait` with the verb `record` (the verbs `answer`
and `check` are Tasks 5.6 and 5.7's). `commands/wait/run.sh` runs `exec
weforge-wait record "$@"`; its help gives the form, what it writes, that a
second run writes nothing, and who runs it (`ship` and the Mayor's form for a
hand's branch at the refusal, a round's hand before each `propose`).

Tests in `tests/wait.rs`, the double as `gc`: `a_bead_with_no_record_takes_the_proposal_the_repository_the_time_and_the_head`;
`a_second_head_is_added_and_nothing_else_changes`;
`a_second_run_writes_nothing`; `the_repository_defaults_to_the_main_checkout_from_a_worktree`;
`a_record_of_another_proposal_is_refused_and_nothing_is_written`;
`a_short_head_or_a_blank_proposal_is_refused_before_any_write`; and unit
tests of the layout: `a_set_is_written_whole_with_its_new_members`,
`a_malformed_value_reads_as_absent`, `an_entry_key_round_trips`.

Verify: `cargo test --test wait --test version --test pack`, clippy and fmt.

Commit: subject `Add the wait's record and gc weforge-method wait, which records a proposal that waits for its owner`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the module, the program and the command.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.2: the merged rule's two halves, the merged check and `close hand`'s proof

**Covers:** 2

**Files:**
- Modify: `src/merged.rs`, `src/close/build.rs` (its call of the old rule, kept behaving as today until Task 2.4), `src/close/hand.rs`, `commands/close/help.md` (`close hand`'s proof), `tests/merged.rs`, `tests/close_hand.rs`

**Brief:**

Whether a proposal merged, and whether a commit is proven merged (the spec's
"What counts as the owner's merge"; Decisions 3, 4 and 7). `merged::merged`,
`merged::holds` and `merged::proven` replace `merged_commit`. The merged check
passes on `merged` alone: a proposal merged at another head than the tested
commit, or with a `ci` other than `pass` or `none`, passes. `close build`
calls `merged` and then requires, until Task 2.4, that the merged head is the
tested commit, so that its behaviour does not change in this task. `close
hand` proves the tip by the default branch's head as today, or by `--proposal`
reading `merged` and the merged head holding the tip.

Tests in `tests/merged.rs`: `a_proposal_merged_at_another_head_passes`;
`a_proposal_merged_with_failing_checks_passes`; `an_open_or_archived_proposal_fails`;
`a_merged_answer_without_a_merged_commit_fails`; unit tests of `holds`
(`the_same_commit_is_held`, `a_descendant_holds_its_ancestor`,
`an_absent_object_is_not_held`). The existing
`merged_fails_when_the_proposal_head_is_not_the_tested_commit` and
`merged_fails_when_ci_failed_or_is_pending` assert the old rule and are
reversed into the first two above. In `tests/close_hand.rs`:
`a_tip_the_merged_head_descends_from_is_proven`;
`a_tip_the_merged_head_does_not_hold_is_refused`;
`discard_without_proposal_leaves_an_open_proposal_and_its_branch` (the
spec's Checks).

Verify: `cargo test --test merged --test close_hand --test close_build`, clippy and fmt.

Commit: subject `Judge a merge by what the forge says, and prove a commit by the merged head's descent`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rule and change its callers.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.3: `close build` for a build that proposed

**Covers:** 3

**Files:**
- Modify: `src/close/build.rs`, `src/close.rs` (the `waits:` prefix), `commands/close/help.md`, `tests/close_build.rs`

**Brief:**

The close's end for a build that proposed (the spec's "The build ends at its
proposal", its fourth paragraph; Decision 5). Where the helper root records
`gc.build.publish_reason=proposed`, the close writes the wait's record
through `src/wait.rs` from the helper's values, before it reads the forge and
never under `--discard`; then an open proposal stops it with exit 0, a merged
one goes on to the close at a merge (Task 2.4), and an unreadable forge fails
it as today with the record left standing. The help says that a build whose
proposal waits for its owner leaves a record and nothing else.

Tests: `an_open_proposed_build_writes_the_record_and_removes_nothing` (every
worktree, branch and directory still there; the part and convoy open; `heads`
the tested commit); `run_again_it_writes_nothing_and_says_the_same`;
`a_proposal_merged_before_the_close_keeps_its_record_and_closes`;
`an_unreadable_forge_still_leaves_the_record`;
`an_open_proposal_not_proposed_is_refused_as_today`;
`a_part_with_a_record_keeps_its_other_keys` (a record a hand wrote first keeps
its `since`); `a_discard_writes_no_record`.

Verify: `cargo test --test close_build`, clippy and fmt.

Commit: subject `Leave a waiting proposal's record on its part whenever close build closes a build that proposed`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the case.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.4: `close build` at an owner's merge

**Covers:** 4

**Files:**
- Modify: `src/close/build.rs`, `src/close/sweep.rs` (its `Guard` moved), `src/close.rs` (the `Guard`, the `kept:` prefix), `commands/close/help.md`, `tests/close_build.rs`

**Brief:**

The close the patrol runs at an owner's merge, which is the close the factory's
merge runs (the spec's "The close at an owner's merge"; Decision 6, steps 1 to
7; step 8 is GitHub's, part 8's in the next release). The heads, the proof and the ref, the record of the
merge, the guard, the part left open, and the levelling. The help states the
proof, the ref and its deletion by the Mayor, the guard, and the part left
open where a round's work is not in the merge.

Tests, each in a temporary repository whose bare `forge.git` stands for the
forge: `a_merge_of_the_tested_commit_closes_as_today` (the output's lines as
before, `as_tested` `yes`); `a_squash_of_the_tested_commit_is_proven_by_the_head`
(the tested commit off the default branch, fact 6);
`a_merge_at_an_owner_commit_records_pushed` (the merged head descends from
the tested commit and is none of the heads);
`a_merge_after_the_target_moved_records_moved`;
`a_radicle_merge_commit_is_found_on_the_default_branch` (`merged_commit` the
revision's commit, the tree read from the first-parent commit that holds it,
fact 13); `a_default_branch_that_lacks_the_merge_records_unread`;
`replaced_history_is_kept_by_a_ref_before_anything_is_removed` (the merged
head holds none of the heads; the ref at the newest; the part closes);
`a_merge_of_an_earlier_head_leaves_the_part_open` (heads of two; the merged
head holds the first only); `a_round_s_open_task_leaves_the_part_open`;
`a_merge_of_the_newest_head_closes_the_part` (heads of two);
`a_worktree_an_open_session_names_is_left`; `a_worktree_an_open_task_names_is_left`;
`the_pointer_s_own_session_and_beads_guard_nothing` (the close run inside the
build's session, its own root and steps open: everything removed as today);
`the_checkout_is_levelled_with_the_merged_commit_as_today`;
`a_default_branch_that_lacks_the_merge_leaves_the_checkout`;
`another_build_s_worktrees_and_its_base_are_untouched` (a second build's
convoy in the same rig, its worktrees and the commit it started from as they
were, fact 18).

Verify: `cargo test --test close_build --test close_sweep`, clippy and fmt.

Commit: subject `Close a build at any merge its forge records, keeping by a ref what the merge does not hold and leaving a round's work to be settled`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: move the guard; write the heads, the proof, the ref, the record, the part's rule and the levelling.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.5: `close sweep` and a waiting part

**Covers:** 5

**Files:**
- Modify: `src/close/sweep.rs`, `commands/close/help.md`, `tests/close_sweep.rs`

**Brief:**

The sweep leaves a wait to its patrol (the spec's "The close at an owner's
merge", its second rule; Decision 8). In its convoys-and-parts step a part
that carries `weforge.wait.proposal` is not closed, whatever it records; no
step deletes a ref under `refs/weforge/replaced/`. The help says both.

Tests: `a_waiting_part_is_not_closed`;
`a_waiting_part_s_tasks_worktrees_and_record_are_left`;
`a_part_whose_record_is_gone_is_taken_up_as_usual`;
`a_replaced_ref_is_left`.

Verify: `cargo test --test close_sweep --test close_build`, clippy and fmt;
then `nix flake check`, detached, read from its log.

Commit: subject `Leave a waiting part and the refs of replaced history to their owners in close sweep`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rules.**
- [ ] **Step 3: test, clippy, fmt and the flake's check**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: weforge-method, the card, the route's proof and the sweep's hand

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 3.1 to 3.3 in order, slung after part
2's merge. It needs neither factory-definition's part 3 nor github-adapter's
part 4. The part is done when the card's `merge` stage and notes, `route
proved --proposal` and the sweep's rule for a hand whose proposal waits, with
their help, are on `main`.

**Requirements**

1. The card shows every proposal that waits for its owner: in the `merge`
   stage, with what waits and since when, or as a note on a line in `build`;
   a waiting line is neither parked, idle nor running.
2. A route's proof passes at `proposed`, naming the proposal, and is standing.
3. The wake's sweep reports a hand whose proposal waits neither quiet nor gone.

#### Task 3.1: the card's `merge` stage and its notes

**Covers:** 1

**Files:**
- Modify: `src/capacity/pipeline.rs`, `src/capacity/card.rs`, `commands/capacity/help.md` (the stages and the JSON), `tests/capacity_pipeline.rs`, `tests/capacity_card.rs`

**Brief:**

The wait as a stage (the spec's "The card"; Decision 9). `Stage` gains
`Merge` after `Build`. The pipeline reads the record through `src/wait.rs` on
the line's current phase bead and on its parts, the part's repository from its
`member:` label. The notes, the JSON's `wait` and the exclusions are Decision
9's.

Tests: `a_waiting_plan_is_in_merge_named_plan`;
`a_waiting_part_is_in_merge_named_by_its_repository`;
`a_declined_line_with_a_round_s_task_open_is_in_merge`;
`a_line_building_one_part_while_another_waits_is_in_build_with_the_note`;
`a_merged_line_with_its_round_open_is_in_build_with_the_unsettled_note`;
`a_waiting_line_is_not_parked_idle_or_running`;
`the_record_s_cases_each_give_their_note`; in `tests/capacity_card.rs`,
`the_json_carries_the_stage_what_waits_and_the_time`. Each asserts the stage,
the `what` and the notes' codes (Decision 9) as fields of the JSON, never the
words of the printed card.

Verify: `cargo test --test capacity_pipeline --test capacity_card`, clippy and fmt.

Commit: subject `Show every proposal that waits for its owner on the card, in a merge stage of its own`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the stage, the notes and the JSON.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.2: `route proved` at `proposed`

**Covers:** 2

**Files:**
- Modify: `src/capacity/routes.rs`, `commands/route/help.md`, `tests/capacity_route.rs`

**Brief:**

A proof that does not wait for an owner (the spec's "The card", its last
paragraph; Decision 10). `Proved` takes `--proposal <id>` in a group with
`--merge` and `--run`, exactly one required; a janitor city's proof still
requires `--run`. `finish` records the proposal and closes the task;
`standing` accepts it; `show` prints it.

Tests: `a_proof_passes_at_a_proposal`;
`a_proof_at_a_proposal_is_standing_and_shown_as_proven`;
`route_set_accepts_a_pair_proven_at_a_proposal`;
`exactly_one_of_merge_run_and_proposal_is_taken`;
`a_blank_proposal_is_refused_before_anything_is_written`.

Verify: `cargo test --test capacity_route`, clippy and fmt.

Commit: subject `Pass a route's proof at the build's reviewed proposal, so that a proof never waits for an owner's merge`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the flag, the record and the reads.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: the sweep's rule for a hand whose proposal waits

**Covers:** 3

**Files:**
- Modify: `src/wake.rs`, `tests/wake.rs`

**Brief:**

A waiting hand holds nothing and is not reported (the spec's "A hand's
proposal, and a branch the Mayor proposes"; Decision 11). In the sweep's
hands, a charged bead whose metadata carries `weforge.wait.proposal`, read
through `src/wait.rs`, is passed over before its session is read.

Tests: `a_charged_bead_with_a_record_is_neither_quiet_nor_gone` (its session
closed, its charge old); `a_charged_bead_with_no_record_whose_hand_is_quiet_is_reported_quiet`;
`a_record_removed_returns_the_bead_to_the_sweep`.

Verify: `cargo test --test wake`, clippy and fmt; then `nix flake check`,
detached, read from its log.

Commit: subject `Report no hand whose charged bead records a proposal waiting for its owner`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rule.**
- [ ] **Step 3: test, clippy, fmt and the flake's check**; expected: pass.
- [ ] **Step 4: commit.**

### Part 4: weforge-method, the forge's reads and writes on Radicle

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 4.1 to 4.7 in order, slung after this
plan's part 2 has merged, in either order with part 3. It needs nothing of
github-adapter: it is written against `src/forge.rs` and `src/bin/forge.rs`
as they stand, with the Radicle adapter alone, and its fixtures are the
trial's Radicle captures (facts 10, 13, 14 and 20 to 22). What it builds on
GitHub is part 8's, in the next release. The part is done when the owner's
DIDs, `state`'s merged head and fetch, `propose --id`'s refusal and the
update of a patch through it, `comments` and `comment`, `default-branch`'s
owner reading, the close's use of the fetch, and `review` and `reviews` are
on `main`, on Radicle.

**Requirements**

1. The owner's DIDs are read from the factory's settings for Radicle.
2. `state` reports the head the owner merged or last pushed to, and brings
   it into the repository on request.
3. `propose --id` replaces no commit the factory did not make, and a patch's
   update in the skills goes through it.
4. The contract gains `comments` and `comment`, which tell the factory's
   entries, those that count and the owner's apart by their authors alone.
5. `default-branch` says whether the owner can merge and whether the owner's
   word can be read there.
6. The close fetches the merged head before its proof.
7. `review` records the factory's review on a patch under the review's
   record, and `reviews` reads the reviews back with whether each counts.

#### Task 4.1: the owner's DIDs

**Covers:** 1

**Files:**
- Create: `src/radicle_settings.rs`, `tests/radicle_settings.rs`
- Modify: `src/lib.rs`, `src/forge.rs` (a function that gives the owner's list and the factory's identity)

**Brief:**

The owner's identities on Radicle, from the factory's settings (the spec's
"The owner's word", the two identities; Decision 16, its Radicle half).
`src/radicle_settings.rs` reads `radicle.toml` where Decision 16 places it. A
function in `src/forge.rs` gives the owner's list, the factory's identity
(`rad self --did`, fact 22) and whether the list holds it. It comes first
because `state` (Task 4.2) reads the list.

Tests, each with a passwd entry and a root given to the reader, as
`Radicle::with_passwd` takes them, so that no test reads or writes the
account's own file: `an_absent_radicle_toml_is_an_empty_list`;
`owner_dids_are_read_from_the_file_where_it_is_found` (the passwd home, not
`HOME`); `the_variable_names_the_file_in_their_place`;
`an_unknown_key_is_an_error`; `a_list_that_holds_the_factory_s_identity_is_named`.

Verify: `cargo test --test radicle_settings --test forge`, clippy and fmt.

Commit: subject `Read the owner's DIDs from the factory's settings for Radicle`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the settings and the function.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.2: `state`'s head of a merged or owner-touched patch, and `--fetch`

**Covers:** 2

**Files:**
- Modify: `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`
- Create: `tests/fixtures/radicle/` entries from `docs/superpowers/builds/owner-merge-plan/captures/radicle/`

**Brief:**

The head the owner merged, and the head a round starts from (the spec's "What
counts as the owner's merge", On Radicle; "A round", its first paragraph;
Decision 12, its Radicle half). The revision rule, the merged revision, and
`--fetch` from the revision's author's patch branch. The fixtures take the
trial's captured patch objects (facts 10, 13, 14).

Tests in `tests/forge.rs`: `a_merged_patch_s_head_is_the_merged_revision_s`
(the owner's revision merged, fact 13); `an_open_patch_s_head_is_the_newest_revision_of_the_factory_or_its_owner`;
`a_stranger_s_revision_is_not_the_head`; `fetch_brings_the_head_into_the_repository`;
`a_squash_or_rebase_recorded_by_a_revision_reads_merged_at_it` (the two
captured squash patches, fact 14); `an_unreadable_radicle_toml_takes_today_s_rule`.

Verify: `cargo test --test forge`, clippy and fmt.

Commit: subject `Report the head an owner merged or pushed in state, and fetch it on request`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the reads and the fetch.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.3: `propose --id` replaces no commit it did not make

**Covers:** 3

**Files:**
- Modify: `src/forge.rs`, `src/bin/forge.rs`, `assets/workflows/publish/propose.md` (the `--lease` it passes), `skills/radicle/SKILL.md` ("Update a patch"), `skills/ship/SKILL.md` where it names the update, `tests/forge.rs`, `tests/skills.rs`

**Brief:**

The factory's push to a patch its owner may have touched (the spec's "A
round", "The factory replaces no commit it did not make"; Decision 13, its
Radicle half). The rule, the refusal `proposal-moved`, and the callers'
leases. The descent is read locally, after `state --fetch` brings the present
head in. The `radicle` skill's "Update a patch" becomes `weforge-forge --repo
<worktree> propose --id <patch> --head <head> --base <base> --title <title>
--body-file <file>`, with `--lease <the head it last proposed>` where the
history was rewritten, and a refusal `proposal-moved` stops the update and is
reported with the head it names; a fast-forward update passes no lease, as
today. Since `propose --id` also sets the patch's title and description
(`rad patch edit`), the skill passes the patch's present ones, read with `rad
patch show`, unless the update means to change them. `ship` publishes a
rewrite through that section. No `git push` to a patch's ref remains in
either skill for an update; opening a patch stays as it is.

Tests in `tests/forge.rs`: `a_head_that_descends_is_pushed_with_no_lease`;
`a_round_on_an_owner_s_revision_is_pushed_under_the_factory_s_own_lease`
(an owner's rewrite, a round's head on top of it, no caller's lease: the
push carries the git lease on the factory's own ref and succeeds);
`a_rewrite_is_pushed_under_the_lease_it_names`;
`a_rewrite_without_a_lease_is_refused_proposal_moved`;
`a_lease_on_another_commit_is_refused_before_any_push` (the owner's newer
revision on the patch; no push in the double's log; the owner's revision
stays). In `tests/skills.rs`, `the_skills_update_a_patch_through_the_forge_program`:
neither the `radicle` skill nor `ship` holds a `git push` of a head to a
patch's `refs/heads/patches/` ref (the deletion in "Patches that will not be
merged" stays), and each `weforge-forge` verb they name exists, a test of the
route and not of the words.

Verify: `cargo test --test forge --test publish --test skills`, clippy and fmt.

Commit: subject `Refuse a push to a patch that would replace a commit the factory did not make, and update a patch only through that push`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rule, the own-ref lease, the callers' leases and the skills' update.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.4: `comments` and `comment`

**Covers:** 4

**Files:**
- Modify: `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`
- Create: `tests/fixtures/radicle/` entries from the trial's captures

**Brief:**

What is written on a patch, and the factory's answer there (the spec's "The
owner's word", the two verbs, the authors, who counts; Decisions 15 and 17,
their Radicle halves). The parser gains the two verbs. The fixtures are the
captured patch objects (facts 10 and 20) with a second owner device that is
not a delegate, and the quiet comment's output (fact 21).

Tests: `radicle_comments_reads_revisions_reviews_and_code`;
`a_radicle_edit_changes_the_version`; `the_running_node_s_entries_are_the_factory_s`;
`both_owner_devices_are_marked_owner_and_only_the_delegate_counts`;
`a_stranger_s_comment_neither_counts_nor_is_the_owner_s`;
`a_comment_that_quotes_a_review_record_is_not_the_factory_s`;
`comments_reads_an_archived_patch`;
`radicle_comment_writes_on_the_newest_revision_and_answers_its_id`;
`comment_on_a_patch_the_node_no_longer_holds_is_refused_gone`.

Verify: `cargo test --test forge`, clippy and fmt.

Commit: subject `Read what is written on a patch and write the factory's answer there, through the forge contract`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the two verbs.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.5: `default-branch --owner`, the owner reading

**Covers:** 5

**Files:**
- Modify: `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`
- Create: `tests/fixtures/radicle/` entries for the identity, the policy and the follows (fact 22)

**Brief:**

Whether the owner can merge there, and whether their word is read there (the
spec's "Who can merge" and "The owner's word", as revised from the trial;
Decision 14, its Radicle half). The identity's delegates and threshold (`rad
inspect --identity`), the node's own copy of the default branch against each
listed delegate's copy in its storage, the node's follows (`rad follow`'s
rows) and the repository's seeding scope (`rad inspect --policy`), each read
only. Only `--owner` reads any of it, and a reading that fails is the case
`unread`.

Tests: `without_owner_the_answer_is_today_s` (no owner call in the double's
log); `an_owner_delegate_meeting_the_threshold_can_merge`;
`no_owner_among_the_delegates_cannot_merge`; `a_threshold_the_owners_cannot_meet_cannot_merge`;
`a_factory_node_no_longer_a_delegate_is_named`;
`a_diverged_factory_copy_behind_canonical_cannot_merge` and
`a_diverged_factory_copy_that_is_canonical_cannot_merge` (fact 15's two
runs); `a_factory_copy_behind_the_owner_s_can_merge`;
`an_empty_list_is_owner_unnamed`; `a_list_with_the_factory_is_owner_is_factory`;
`a_non_delegate_device_under_followed_scope_is_not_held` (fact 11);
`a_followed_non_delegate_device_is_held`; `a_non_delegate_device_under_scope_all_is_held`;
`a_failed_reading_is_unread_and_the_verb_succeeds`.

Verify: `cargo test --test forge`, clippy and fmt.

Commit: subject `Say in default-branch whether the owner can merge and whether their word can be read there`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the reading.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.6: the close fetches the merged head

**Covers:** 6

**Files:**
- Modify: `src/close/build.rs`, `src/close/hand.rs`, `commands/close/help.md`, `tests/close_build.rs`, `tests/close_hand.rs`

**Brief:**

The proof with the merged head present (the spec's "The close at an owner's
merge", its first paragraph). `close build` and `close hand` read `state
--fetch` where they read `state` today, so that an owner's revision is in the
repository before `holds`. On Radicle no branch is deleted at a merge
(Decision 6, step 8); GitHub's deletion is part 8's.

Tests: `an_owner_s_pushed_head_is_fetched_and_proves_the_tested_commit`;
`a_hand_whose_owner_pushed_on_top_is_proven`; `on_radicle_no_branch_is_deleted`.

Verify: `cargo test --test close_build --test close_hand --test close_sweep`,
clippy and fmt.

Commit: subject `Fetch the merged head before the close's proof`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the fetch.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.7: `review` and `reviews`

**Covers:** 7

**Files:**
- Modify: `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`
- Create: `tests/fixtures/radicle/` entries for a review that carries the record and one that does not (facts 10 and 20)

**Brief:**

The contract's two review verbs on Radicle, which github-adapter's part would
have built (weforge-commons' ADR 0023; Decision 26). The record's form and
its reading, with unit tests; `review` on the revision at the head; `reviews`
with each review's verdict, head, fingerprint, author and whether it counts.
Nothing calls them until part 5.

Tests: unit tests `the_record_carries_its_fixed_part_and_the_body` and
`only_the_record_s_own_first_line_is_read` (a body that itself begins with a
review line); in `tests/forge.rs`,
`radicle_review_records_on_the_revision_at_the_head`;
`radicle_review_refuses_a_moved_head` (an owner's newer revision);
`a_review_of_a_patch_not_open_is_refused_with_its_status`;
`radicle_reviews_report_verdict_head_fingerprint_and_author`;
`a_radicle_review_before_the_record_has_no_fingerprint`;
`a_delegate_s_review_counts_and_another_s_does_not`.

Verify: `cargo test --test forge`, clippy and fmt; then `nix flake check`,
detached, read from its log.

Commit: subject `Record and read reviews through the forge contract on Radicle, each naming itself as the factory's own`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the record's form and the two verbs.**
- [ ] **Step 3: test, clippy, fmt and the flake's check**; expected: pass.
- [ ] **Step 4: commit.**

### Part 5: weforge-method, the build's end at its proposal, the patrol and the answer

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 5.1 to 5.7 in order, slung after this
plan's parts 3 and 4 and factory-definition's part 3 have merged. It needs
factory-definition's `src/settings.rs` and the refusal `operator-merge`, and
part 4's `review` and `reviews` on Radicle, and nothing of github-adapter.
Its own build runs on the pack as installed before its delivery, so the first
proposal in WeForge's city that carries publish's review is the first build
after part 5's delivery (Task 7.3). The part is done when the end at
`proposed`, publish's review on the proposal, the pointer's two outcomes,
`wake-closed`'s case, the patrol and its order, `gc weforge-method answer`
and the doctor's check are on `main`.

**Requirements**

1. A build whose merge is refused for its owner ends in success at its
   reviewed proposal, and the merged check passes it only in a city without
   the merge line and at a review that counts.
2. Publish records its review on the proposal after each propose, and the
   pointer closes the build passing at either end.
3. `wake-closed` writes a wait's record its pointer did not, and mails once
   that a proposal waits.
4. The patrol reads every wait's state, closes at a merge with no hand,
   reports a decline, and mails once each case that stops it reading.
5. The patrol mails every entry of the owner's, and of others who count,
   that the record has not taken notice of.
6. `gc weforge-method answer` writes the factory's answer and only then the
   entries it covers, and records a failure.
7. `gc doctor` reports what keeps a wait from being watched.

#### Task 5.1: the end at `proposed` and the merged check's case

**Covers:** 1

**Files:**
- Modify: `assets/workflows/publish/merge.md`, `src/merged.rs`, `tests/merged.rs`, `tests/publish.rs` (its pins of the park on `operator-merge`, removed)

**Brief:**

A wait begins only on a proposal the factory would itself have merged (the
spec's "The build ends at its proposal", its first three paragraphs;
Decisions 18 and 21). `merge.md`'s handling of exit 3 with
`operator-merge`; its recovery path, which leaves a helper root that recorded
`proposed` as it is and accepts an already merged proposal by the first half
of the merged rule (Decision 18); and the merged check's proposed case. The
recovery path is a prompt's text; its machinery is the merged check, which
Task 2.2 made pass on any merge, and no test asserts the prompt's words.

Tests in `tests/merged.rs`: `a_proposed_build_passes_in_a_city_without_the_line`;
`a_proposed_build_fails_in_a_city_with_the_line`;
`a_proposed_build_fails_with_no_review_that_counts`;
`a_proposed_build_fails_at_another_head_or_failing_checks`;
`an_invalid_settings_file_fails_the_proposed_case`.

Verify: `cargo test --test merged --test publish`, clippy and fmt.

Commit: subject `End a build at its reviewed proposal when the merge is its owner's, and pass the merged check there alone`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the step's case and the check's.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.2: publish's review on the proposal, and the pointer's two outcomes

**Covers:** 2

**Files:**
- Modify: `assets/workflows/publish/propose.md`, `assets/workflows/build-base/publish.md`, `assets/workflows/build-from-review-base/publish.md`, `tests/publish.rs`

**Brief:**

The proposal carries the factory's review, and the pointer ends at either
outcome (the spec's "The build ends at its proposal", its fourth and fifth
paragraphs; Decisions 19 and 20). The step prompts are text; their tests are
the formula's machinery: that `push` and `open-pr` are the steps they were,
with `open-pr`'s check the merged check, and that each prompt over Gas City's
inline limit is read from its file (the second spike's point 4 in
factory-definition's plan).

Tests: `the_publish_formula_keeps_its_steps_and_checks`;
`the_pointer_prompts_are_the_pack_s` (asset layering, as `doctor
formulas-win` reads it). No test asserts a prompt's sentence. The spec's
check that `push` records the build's review after each `propose` is a
prompt's act, and its evidence is the review on the proposal of the first
build after part 5's delivery (Task 7.3) and of the drill's builds (Task 7.2).

Verify: `cargo test --test publish`, clippy and fmt.

Commit: subject `Record the build's review on every proposal publish makes, and close a build passing at its proposal or its merge`.

- [ ] **Step 1: write the tests**; expected: fail where they test something new.
- [ ] **Step 2: write the three prompts.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.3: `wake-closed`'s case `proposed`

**Covers:** 3

**Files:**
- Modify: `src/wake.rs`, `tests/wake.rs`, `tests/fixtures/wake/` (a helper root and a build root closing at `proposed`)

**Brief:**

No proposal waits unwatched (the spec's "The build ends at its proposal", its
fifth paragraph; Decision 22). `closed_case` gains `Proposed`; the incident
runs the close and mails once.

Tests: `a_proposed_build_runs_the_close_and_mails_once` (the helper root and
then the build root closing: one mail, the second folds);
`a_pointer_that_died_still_leaves_a_record` (the helper root alone closes;
the close's call is in the double's log); `a_proposed_end_is_not_mailed_as_a_failure`;
`the_mail_carries_no_store_id`.

Verify: `cargo test --test wake`, clippy and fmt.

Commit: subject `Report a build that ended at its proposal, and write its record where its pointer did not`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the case.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.4: the patrol's verdicts

**Covers:** 4

**Files:**
- Create: `src/waits.rs` (the patrol), `orders/wake-waits.toml`, `tests/wake_waits.rs`
- Modify: `src/bin/wake.rs` (the verb `waits`), `src/wake.rs` (`send` and `follow` shared), `src/lib.rs`, `tests/order.rs`

**Brief:**

The forge read on a patrol (the spec's "The patrol" and "A proposal's states";
Decision 23, all but the entries, which are Task 5.5's). The listing, the
order of reading and its state file, the time limit, the verdicts, the cases
that stop it reading, and the mails' rules.

Tests in `tests/wake_waits.rs`, one per row of the states' table and of the
round's: `an_open_quiet_proposal_mails_no_one`; `a_merge_runs_the_close_then_mails_then_removes_the_record`;
`a_merge_that_leaves_the_part_open_mails_unsettled_and_marks_merged`;
`a_failed_close_is_retried_and_not_mailed_unsettled`;
`a_rerun_over_a_part_left_open_mails_unsettled` (the close's `gone: part
<part> weforge.close.merged_commit`); `a_part_closed_by_a_close_that_failed_later_is_mailed_merged`;
`a_close_that_keeps_failing_is_mailed_once`; `a_hand_s_merge_is_mailed_once`;
`a_merge_before_the_build_s_close_is_mailed` (the record written by Decision
5 on a proposal that already read merged);
`a_merged_record_gets_no_second_merge_mail`; `a_hand_s_merge_mails_and_runs_no_close`;
`a_decline_mails_once_and_removes_nothing`; `a_reopened_proposal_waits_again`;
`an_unreadable_proposal_mails_once_however_often_the_mail_is_closed`;
`a_case_mails_again_when_it_returns`; `a_repository_whose_owner_cannot_merge_mails_once`
(a Radicle repository whose delegates hold no owner's DID);
`a_diverged_copy_mails_cannot_merge`; `a_run_cut_short_after_the_close_still_mails`
(the part closed, the record still there); `the_least_recently_read_goes_first_and_the_limit_stops_the_run`;
`a_lost_state_file_loses_only_the_order`; `with_the_line_set_while_a_proposal_waits_nothing_is_merged_and_the_part_closes_at_its_merge`;
`no_mail_carries_a_store_id`. In `tests/order.rs`, the order's file.

Verify: `cargo test --test wake_waits --test wake --test order`, clippy and fmt.

Commit: subject `Patrol every waiting proposal on its forge, closing the part at its owner's merge with no hand`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the patrol and its order.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.5: the patrol and the owner's word

**Covers:** 5

**Files:**
- Modify: `src/waits.rs`, `tests/wake_waits.rs`, `tests/fixtures/` (comments' answers the double gives)

**Brief:**

The patrol notices, and the Mayor reads (the spec's "The owner's word", the
patrol's part, and "The checks"; Decision 23, its entries and its cases
`owner-unnamed` and `owner-is-factory`).

Tests: `an_owner_s_entry_mails_then_is_recorded`;
`a_delegate_s_entry_is_mailed` (one that counts and is not the owner's);
`a_stranger_s_entry_mails_no_one`; `a_proposal_with_only_publish_s_review_wakes_no_one`;
`a_reply_quoting_a_review_record_is_mailed`; `an_entry_written_during_a_round_is_mailed_though_the_round_s_review_came_after`;
`an_entry_the_mayor_answered_is_not_mailed`; `an_edited_entry_is_mailed_again`
(a review's text among them); `two_entries_in_one_second_are_both_mailed`;
`a_burst_between_two_runs_mails_once`; `a_run_cut_short_between_the_mail_and_the_record_mails_once_while_the_first_is_open`;
`a_lost_write_costs_no_entry` (the Mayor's write dropped, or the patrol's
after its mail: the next run mails the entry again, and the test fails where
any entry of the owner's is in no mail); `an_owner_unnamed_reads_and_mails_and_says_so_once`;
`a_list_with_the_factory_reads_no_comments_and_says_so_once`;
`the_owner_s_answer_on_a_merged_proposal_is_mailed` (a record marked
`merged`);
`a_second_owner_device_not_a_delegate_is_mailed`;
`no_mail_carries_an_entry_s_text`.

Verify: `cargo test --test wake_waits`, clippy and fmt.

Commit: subject `Mail the Mayor every entry on a waiting proposal that its record has not taken notice of`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the reading of the entries.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.6: `gc weforge-method answer`

**Covers:** 6

**Files:**
- Create: `commands/answer/{help.md,run.sh}`, `tests/answer.rs`
- Modify: `src/bin/wait.rs` (the verb `answer`), `src/wait.rs`, `README.md` (the command list)

**Brief:**

The Mayor's answer, written before the entries it covers (the spec's "The
owner's word", its paragraphs on `answer`; Decision 24). `commands/answer/run.sh`
runs `exec weforge-wait answer "$@"`; its help gives the form, the order of
the two writes and the failure's record.

Tests: `the_entries_are_added_only_once_the_comment_is_written`;
`a_refusal_gone_adds_nothing_records_unanswered_and_mails`;
`a_failure_of_the_forge_s_write_does_the_same` (the double's `comment` exits
1, as a node whose key cannot be read would); `a_second_failure_of_the_same_kind_mails_nothing_more`;
`a_success_removes_unanswered`; `a_malformed_entry_key_refuses_before_the_comment`;
`the_mail_carries_no_store_id`.

Verify: `cargo test --test answer --test wait --test pack`, clippy and fmt.

Commit: subject `Add gc weforge-method answer, which writes the factory's answer on a proposal before the entries it covers`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the verb and the command.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.7: the doctor's check `waits-watchable`

**Covers:** 7

**Files:**
- Create: `doctor/waits-watchable/{doctor.toml,run.sh,help.md}`
- Modify: `src/bin/wait.rs` (the verb `check`), `src/wait.rs`, `tests/doctor.rs`

**Brief:**

No wait is silent for want of a setting (the spec's "Who can merge" and "The
owner's word", the settings' check; Decision 25). The verb lists the waits as
the patrol does, reads each repository's owner reading once, and the
settings' lists.

Tests in `tests/doctor.rs`: `waits_watchable_refuses_a_list_holding_the_factory`;
`waits_watchable_warns_of_an_empty_list_where_a_proposal_waits`;
`waits_watchable_names_a_repository_whose_owner_cannot_merge`;
`waits_watchable_names_a_listed_device_the_node_would_not_hold`;
`waits_watchable_reads_every_rig_where_the_owner_merges` (a Radicle rig with
no wait whose delegates hold no owner's DID);
`waits_watchable_names_a_factory_node_no_longer_a_delegate`;
`waits_watchable_passes_a_city_with_no_wait`.

Verify: `cargo test --test doctor --test wait`, clippy and fmt; then `nix
flake check`, detached, read from its log.

Commit: subject `Add the doctor's check that every waiting proposal can be watched and its owner's word read`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the verb and the check.**
- [ ] **Step 3: test, clippy, fmt and the flake's check**; expected: pass.
- [ ] **Step 4: commit.**

### Part 6: weforge-method, the words and the records

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 6.1 to 6.4 in order, slung after part
5 and part 1 have merged. It writes the words for Radicle and for every
forge alike; the words that only GitHub needs are part 8's (Task 8.7). The
part is done when the Mayor's fragment, `ship`, the `radicle` skill, the
hand's prompt, the README, the roadmap and the records say what the wait is
and who does what in it, on `main`.

**Requirements**

1. The Mayor's fragment holds the wait and the Mayor's part in it, as the
   spec's "What the instructions say" lists them.
2. `ship`, the `radicle` skill and the hand's prompt say what a hand does at
   the refusal and how a round is carried, and the `radicle` skill teaches
   the verbs this change adds; the loop's skill says that a part's proposal
   waits where the owner merges.
3. The README tells an owner on Radicle what to expect.
4. The pack's record of the build's end at `proposed` and the wait, with its
   amendments, and the roadmap.

#### Task 6.1: the Mayor's fragment

**Covers:** 1

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

Everything the spec's "What the instructions say", **The Mayor's fragment**,
lists, in the sections it joins: "The change and its phase beads" (a part
that waits, the record and who writes it; the form for merging a hand's
branch and for a branch the Mayor proposes, which github-adapter's Task 4.7
would have written and this release writes for Radicle (The two halves):
with the branch's worktree as `--repo`, `weforge-forge default-branch` for
the base, `propose --head <head> --base <base> --title "<slug>: <summary>"
--body-file <file>`, `state <id>` and `merge <id>`; at the refusal
`operator-merge`, `gc weforge-method wait <bead> --proposal <id> --head
<head>`, and the form stops there; after a merge, `close hand` as today),
"From the approved plan
to a build" (later parts wait for a merge), "Hands and work that stops" (each
mail of the patrol's and of `wake-closed`, and the response; a park's passage
true of both kinds of city; the round: its task beneath the part, its hand at
the proposal's present head by the city's capacity, its settling at a merge,
the table of what an owner may do while it runs, a round held whole; the
ref of replaced history named in the briefing and deleted on a recorded
decision), "Standing proofs" (`route proved --proposal`), "The briefing" (a
waiting proposal among what waits on whom), and a section of its own for the
owner's word: reading with `comments`, answering with `answer`, an entry
that does not count is not the owner's word, only the owner's word starts a
round, the two decisions on a request with the three kinds of objective
problem and their evidence, the dissent's comment, the record on the epic,
and the mail to the liaison for a dissent, an objective problem or a decline
that says nothing of what its owner wants. The fragment's sentence that
whoever closes the last task of a part left open closes the part with `Merged
as <commit>` gains its exception: a part that carries a wait's record is
closed only once its round's work is settled and the record removed. The
fragment names no forge's command. Its tests are the machinery's: it renders (`doctor mayor-prompt`'s
reading), and every `gc weforge-method <command>` it names is a command of
the pack (`commands/<command>/` exists) and every `weforge-forge` verb it
names is one the program parses; the pins of the park's words that
factory-definition's part 3 wrote are removed.

Verify: `cargo test --test fragment --test pack`, clippy and fmt.

Commit: subject `Teach the Mayor the wait for an owner's merge, the owner's word and the round`.

- [ ] **Step 1: write the tests**; expected: fail where they test something new.
- [ ] **Step 2: write the fragment's passages, with the documentation skill.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 6.2: `ship`, the `radicle` skill, the hand's prompt and the loop's skill

**Covers:** 2

**Files:**
- Modify: `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `agents/hand/prompt.template.md`, `skills/loop/SKILL.md` where it is on `main`, `tests/skills.rs`, `tests/hand.rs`

**Brief:**

The spec's "What the instructions say", **`ship`, the forge skill and the
hand's prompt** and **The loop's skill**, for Radicle. The forge skill is
github-adapter's and does not exist in this release (The two halves), so what
the spec gives it is taught in the `radicle` skill, which teaches the forge
today. `ship`: at the refusal
`operator-merge`, `gc weforge-method wait <bead> --proposal <id> --head
<head>`, the note on the bead, the mail to the Mayor that the proposal waits,
and the end of the turn without `close hand`; a round's carrying: its gates
before its push, each head recorded with `wait` before its `propose --id`,
the proposal's `state` read before every push, the stop on `ci` that fails,
and its review recorded with `weforge-forge review <id> --head <head>
--verdict accept --fingerprint <hex> --body-file <summary>` (Task 4.7), so
that it carries the review's record, in place of `rad patch review`; the
`radicle` skill's "Record a review" names the verb in the same way, and
reading the reviews back may use `reviews`. The `radicle` skill teaches
`weforge-forge comments`, `comment`,
`state --fetch`, `propose --id`'s refusal `proposal-moved` (beside its
update of a patch, Task 4.3) and `default-branch`'s owner reading; that an
owner's merge on Radicle is what the patch records; and how a squash or a
rebase already on the default branch is recorded. The hand's prompt: a hand whose proposal waits holds nothing, may
be closed, and is started again in its worktree for an answer or a round. The
loop's skill, `weforge-method.loop`: where the owner merges, a part's proposal
waits and the part closes at their merge; where the skill is not yet on
`main`, the sentence goes to factory-definition's part 6 (Left to the Mayor).
Tests are the machinery's: every `gc weforge-method <command>` and every
`weforge-forge` verb a skill names exists, and neither `ship` nor the
`radicle` skill holds a `rad patch review`; pins of words this task rewrites
are removed.

Verify: `cargo test --test skills --test hand --test pack`, clippy and fmt.

Commit: subject `Teach ship, the radicle skill and the hand what a proposal that waits for its owner asks of them`.

- [ ] **Step 1: write the tests**; expected: fail where they test something new.
- [ ] **Step 2: write the passages, with the documentation skill.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 6.3: the README

**Covers:** 3

**Files:**
- Modify: `README.md`, `tests/pack.rs` where it pins a passage this task rewrites

**Brief:**

The spec's "What the instructions say", **The README**, every item that
holds on Radicle, with the trial's two additions as the spec's revision of
2026-11-20 has them: a squash or a rebase already on the default branch is
recorded on Radicle by pushing it as a revision, and a diverged copy on the
factory's node stops the owner's merges until they merge it in. The factory
answers under its node's name; the items that name GitHub or its App are
Task 8.7's, in the next release, and the README says nothing of GitHub that
this release does not do. The close's passage and the wake's passage name
the wait, and the doctor's list names `waits-watchable`.

Verify: `cargo test --test pack`, clippy and fmt.

Commit: subject `Tell an owner what to expect of a factory that waits for their merge`.

- [ ] **Step 1: write the passages, with the documentation skill.**
- [ ] **Step 2: test, clippy and fmt**; expected: pass.
- [ ] **Step 3: commit.**

#### Task 6.4: the record, its amendments and the roadmap

**Covers:** 4

**Files:**
- Create: `docs/adr/<next>-a-build-ends-at-its-proposal-where-its-owner-merges.md`
- Modify: `docs/adr/0023-*.md`, `docs/adr/0024-*.md`, `docs/adr/0027-*.md`, `docs/adr/0030-*.md`, `docs/adr/README.md` where an index is kept, `docs/roadmap.md`

**Brief:**

The spec's "The records", its second paragraph. The new record decides the
build's end at `proposed` and the wait's record, citing part 1's record in
weforge-commons by its number. It amends ADR 0023 (a refusal `operator-merge`
is not a park), ADR 0024 (the wake's order for the patrol, and
`wake-closed`'s case), ADR 0027 (a proof that ends at `proposed`) and ADR 0030
(the close's proof by the merged head, its guard, its ref and the part it
leaves open for a round's work). The roadmap's capabilities gain the wait.
The ledger of departures is native-watch's to write, and this task does not
touch it.

Verify: `cargo test --test pack`, clippy and fmt; then `nix flake check`,
detached, read from its log.

Commit: subject `Record that a build ends at its reviewed proposal where its owner merges, and that the work waits on the forge`.

- [ ] **Step 1: write the record and the amendments, with the documentation skill.**
- [ ] **Step 2: test, clippy, fmt and the flake's check**; expected: pass.
- [ ] **Step 3: commit.**

### Part 7: weforge, the city: the delivery and the drill on Radicle

The Mayor's, with a hand for the drill. Not derived: the Mayor makes its beads
in the city's scope (The beads). The part is done when each of parts 2 to 6
is delivered, the drill has met every condition of the spec's Completion for
the factory release, on Radicle, and the drill's scratch city and Radicle
homes are removed.

**Requirements**

1. Each weforge-method part is delivered to Babbie after its merge.
2. The drill meets the spec's Completion for the factory release in a scratch
   city with no merge line, on Radicle.
3. WeForge's city merges a dispatched part as before, its proposal carrying
   the build's review.

#### Task 7.1: each part's delivery (the Mayor)

**Covers:** 1

On each of parts 2 to 6's merge, the Mayor delivers it by
`docs/delivery.md`'s procedure. Part 2 adds the program `weforge-wait`, so its
delivery installs it on Babbie before the city's pin moves. Part 5 adds the
order `wake-waits`, which runs in WeForge's city from the pin's move; with the
merge line set there it finds no wait and mails nothing, which the Mayor reads
in its first runs' output.

Verify: after each delivery, `weforge-forge --version` and `weforge-wait
--version` (from part 2) name the merged commit, and the city's pin is level
(`gc doctor`, `pin-level`).

#### Task 7.2: the drill on Radicle (the Mayor, with a hand)

**Covers:** 2

In a scratch city made from the template with no merge line, beside the live
one. Its Radicle network is the drill's own, isolated as the trial's was:
each node a Radicle home of the drill's under the scratch area, listening on
the loopback alone with static peers and no outside seed. The scratch city's
programs are given the factory's home as `RAD_HOME`, which the Radicle adapter
honours, so that the operator's node holds nothing of the drill. The nodes:
the factory's; the owner's device; the owner's second device, which is not a
delegate; a second delegate that is not the owner's, which counts; and a
stranger's node, which neither counts nor is the owner's. A scratch
repository whose delegates are the factory's node, the owner's device and the
second delegate, with a threshold of one, seeded by the factory's node with
the scope `all`, so that the stranger's and the second device's entries
reach it and their conditions test what they say. `owner_dids` naming the
owner's two devices is in a settings file of the drill's own, which the
scratch city's environment names with `WEFORGE_RADICLE_SETTINGS` (Decision
16), so that the live city's file is not written; before the first build, the
scratch city's `weforge-forge default-branch --owner` is read to show that
the drill's list is the one read. The Mayor of the scratch city runs it; a hand acts for the owner
and the others through their nodes, which are the drill's own keys, so the
drill on Radicle needs no account and no leave of the operator's. Each
condition of the spec's Completion for the factory release in turn, and also:
a squash pushed to the default branch without a revision leaves the part
waiting until the owner pushes it as a revision; a diverged copy on the
factory's node is mailed once as `cannot-merge`; the second device's entries
reach the factory's node under the node's scope `all` for the repository,
and, with the scope set to `followed` for that one condition, under a follow
of that device alone (fact 11, whose follow case was inferred); and a close that levels the rig's checkout while another build
runs in the rig leaves that build's work as it was (fact 18, which read the
pack's own prompts and not upstream's inherited steps).

Verify: each condition's evidence recorded on this part's bead, as the
spec's completion, mapped, below names it.

#### Task 7.3: WeForge's own city (the Mayor)

**Covers:** 3

The first dispatched part after part 5's delivery merges through the loop in
WeForge's city with no hand between its sling and its part's close, and its
proposal carries the build's review.

Verify: the part's close and the review on its patch, recorded on this part's
bead.

#### Task 7.4: the completion and the teardown (the Mayor)

**Covers:** 2, 3

The scratch city stopped and removed with its homes, and the drill's Radicle
homes, repository and settings file removed. The trial's Radicle homes and
the revision's were removed when they had served. The factory release's half of the change
is complete when the completion's table below is filled for it (Left to the
Mayor, on what then stays open for the next release).

Verify: nothing of the drill runs, and the completion's table below is
filled for the factory release.

### Part 8: weforge-method, the forge's reads and writes on GitHub, and the words for GitHub (the next release)

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 8.1 to 8.7 in order, slung in the next
release after github-adapter's part 4 has merged and fact 19 is measured
(Task 9.1), so that `comments` is built on the App's answers and not on
stand-ins. Parts 2 to 6 are on `main` by then. It needs github-adapter's
adapters behind their seam (`src/forge/mod.rs`, `src/forge/radicle.rs`,
`src/forge/github.rs`), which by then carry what part 4 added on Radicle; its
factory's settings for GitHub (`src/github_settings.rs`); its `review` and
`reviews` on GitHub; its forge skill; and its test that there is one path. It
builds the GitHub clauses of Decisions 6 (step 8) and 12 to 17, which this
release left. The part is done when they and the words for GitHub are on
`main`.

**Requirements**

1. `state` on GitHub reports the head the owner merged or last pushed to and
   the proposal's branch, and brings the head into the repository on request.
2. `propose --id` on GitHub replaces no commit the factory did not make.
3. The owner's identity on GitHub is read from the factory's settings for
   GitHub.
4. `comments` and `comment` on GitHub tell the factory's entries, those that
   count and the owner's apart by their authors alone.
5. `default-branch --owner` on GitHub says whether the owner can merge.
6. The close deletes the branch an owner's merge on GitHub leaves, through
   `branches` and `delete-ref`, which the GitHub adapter gains.
7. The forge skill, the README and the commands' help say what this half
   adds on GitHub.

#### Task 8.1: `state` on GitHub

**Covers:** 1

**Files:**
- Modify: `src/forge/github.rs`, `src/forge/mod.rs`, `tests/forge_github.rs`
- Create: `tests/fixtures/github/` entries from `docs/superpowers/builds/owner-merge-plan/captures/github/`

**Brief:**

The head the owner merged on GitHub, and the branch (Decision 12, its GitHub
clause). The fixtures take the trial's merged pull requests (facts 6 to 8).

Tests: `state_names_the_branch`; `state_reads_each_shape_of_merge` (the three
captured pull requests, fact 6: `merged`, the merge commit, the pull
request's head); `fetch_reads_the_pull_request_s_head_ref` (the call is
`refs/pull/<n>/head`); `a_closed_pull_request_with_a_test_merge_commit_reads_archived`
(fact 7).

Verify: `cargo test --test forge_github`, clippy and fmt.

Commit: subject `Report the head an owner merged or pushed on GitHub in state, with its branch, and fetch it on request`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the reads and the fetch.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.2: `propose --id` on GitHub

**Covers:** 2

**Files:**
- Modify: `src/forge/github.rs`, `tests/forge_github.rs`

**Brief:**

The rule of Decision 13 on GitHub, its git lease on the present head, which
is the branch's head. The callers' leases are part 4's and carry over.

Tests: `a_head_that_descends_is_pushed_with_no_lease`;
`a_rewrite_is_pushed_under_the_lease_it_names`;
`a_rewrite_without_a_lease_is_refused_proposal_moved`;
`a_lease_on_another_commit_is_refused_before_any_push` (the owner's newer
commit on the pull request; no push in the double's log), each on GitHub.

Verify: `cargo test --test forge_github`, clippy and fmt.

Commit: subject `Refuse a push to a pull request that would replace a commit the factory did not make`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rule.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.3: the owner's identity on GitHub

**Covers:** 3

**Files:**
- Modify: `src/github_settings.rs` (the owner's list it gives), `src/forge/mod.rs` (the function of Task 4.1, for GitHub), `tests/forge_github.rs`

**Brief:**

Decision 16, its GitHub clause: the owner's list is `[owner_id]` with
`owner_login`, and the factory's identity is `bot_id`.

Tests: `the_github_owner_is_the_registering_account_s_id`;
`a_github_list_that_holds_the_app_is_named`.

Verify: `cargo test --test forge_github --test radicle_settings`, clippy and fmt.

Commit: subject `Read the owner's identity on GitHub from the factory's settings`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the list.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.4: `comments` and `comment` on GitHub

**Covers:** 4

**Files:**
- Modify: `src/forge/github.rs`, `tests/forge_github.rs`, `tests/wake_waits.rs`, `tests/answer.rs`
- Create: `tests/fixtures/github/` entries from the trial's captures and Task 9.1's

**Brief:**

Decisions 15 and 17, their GitHub clauses. The fixtures are the trial's
reduced captures (facts 2 to 5) with the factory's App's comment and the
owner's reviews as Task 9.1 or github-adapter's App trial captured them; a
second page; an owner whose login changed and whose `id` did not.

Tests: `comments_reads_comments_code_and_reviews_oldest_first`;
`an_empty_commented_review_is_left_out`; `a_pending_review_is_left_out`;
`an_edit_changes_a_comment_s_version`; `a_review_s_version_is_a_digest_that_an_edit_changes`;
`the_factory_s_entries_are_marked_factory_and_nothing_else_is`;
`a_bot_does_not_count`; `an_account_without_write_access_does_not_count`;
`the_owner_is_marked_by_account_id_after_a_rename`;
`a_reply_that_quotes_a_review_record_is_not_the_factory_s`;
`comments_reads_every_page`; `comments_reads_a_closed_pull_request`;
`comment_writes_one_comment_as_written`; `comment_outside_the_installation_is_refused_not_installed`.
In `tests/wake_waits.rs`, over GitHub's shapes of entry:
`a_bot_s_entry_mails_no_one`; `a_collaborator_s_entry_is_mailed`. In
`tests/answer.rs`: `a_refusal_not_installed_adds_nothing_records_unanswered_and_mails`;
`a_revoked_token_s_failure_does_the_same`.

Verify: `cargo test --test forge_github --test wake_waits --test answer`, the
test that there is one path, clippy and fmt.

Commit: subject `Read what is written on a pull request and write the factory's answer there, through the forge contract`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the two verbs.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.5: `default-branch --owner` on GitHub

**Covers:** 5

**Files:**
- Modify: `src/forge/github.rs`, `tests/forge_github.rs`, `tests/doctor.rs`

**Brief:**

Decision 14, its GitHub clause: the owner's permission, by the login the
owner's account ID gives now.

Tests: `a_github_owner_with_write_can_merge` and `without_it_cannot`;
`a_renamed_github_owner_is_read_by_account_id`;
`a_github_settings_file_with_no_owner_is_owner_unnamed`;
`an_owner_id_that_is_the_app_s_is_owner_is_factory`;
`a_failed_github_reading_is_unread_and_the_verb_succeeds`; in
`tests/doctor.rs`, `waits_watchable_reads_a_github_repository`.

Verify: `cargo test --test forge_github --test doctor`, clippy and fmt.

Commit: subject `Say in default-branch on GitHub whether the owner can merge`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the reading.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.6: `branches` and `delete-ref` on GitHub, and the close's deletion of the branch

**Covers:** 6

**Files:**
- Modify: `src/close/build.rs`, `commands/close/help.md`, `src/forge/github.rs`, `src/forge/mod.rs`, `tests/close_build.rs`, `tests/close_sweep.rs`, `tests/forge_github.rs`

**Brief:**

The branch an owner's merge leaves (Decision 6, step 8). At a merge on GitHub,
`close build` deletes the proposal's branch under a lease on the merged head
where `branches` lists it. github-adapter's part 4 builds neither `branches`
nor `delete-ref` on GitHub (its spec's verbs), so this task builds both on
the GitHub adapter, with the Radicle adapter's answers: `branches` lists only
the branches the factory made, as Radicle's lists only the node's own
namespace: each head branch of a pull request whose author is the factory's
App (`GET repos/<o>/<r>/pulls?state=all`, every page) that `GET
repos/<o>/<r>/branches` still holds, so that `close sweep`, which deletes
every listed branch on the default branch, never deletes one of the owner's;
`delete-ref refs/heads/<b> --lease <commit>` as `DELETE
repos/<o>/<r>/git/refs/heads/<b>` after a read of the ref that must name the
lease, refused `stale-lease` with what it holds otherwise, and refusing the
default branch. `close hand` and `close sweep` reach GitHub's branches
through the same two verbs, which closes the same gap there.

Tests: in `tests/forge_github.rs`, `branches_lists_only_the_factory_s` (an
owner's branch on the default line is not listed), `branches_reads_every_page`,
`delete_ref_deletes_under_its_lease`, `a_stale_lease_is_refused_with_what_it_holds`,
`the_default_branch_is_refused`; in `tests/close_build.rs`,
`the_github_branch_is_deleted_under_a_lease_on_the_merged_head` and
`a_branch_already_gone_is_not_deleted`; in `tests/close_sweep.rs`,
`an_owner_s_github_branch_on_the_default_line_is_left`.

Verify: `cargo test --test close_build --test close_hand --test close_sweep
--test forge_github`, the test that there is one path, clippy and fmt.

Commit: subject `Delete the branch an owner's merge on GitHub leaves, through branches and delete-ref on GitHub`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the two verbs and the deletion.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.7: the words for GitHub

**Covers:** 7

**Files:**
- Modify: `skills/forge/SKILL.md`, `README.md`, `commands/close/help.md`, `template-fragments/weforge-method-mayor.template.md` where it says a thing of Radicle alone that GitHub now shares, `tests/skills.rs`, `tests/pack.rs` where it pins a passage this task rewrites

**Brief:**

The spec's "What the instructions say" for GitHub, written with the
documentation skill. The forge skill, which github-adapter's Task 4.7 made
and into which it moved the `radicle` skill's teaching of the verbs that part
6 wrote, gains what holds on GitHub: `comment`'s refusal `not-installed`, the
owner's permission in `default-branch --owner`, and `state`'s `branch`. The
README gains the items part 6 left: on GitHub the factory answers under its
App's name, a merge of any shape GitHub records finishes the part, the
proposal's branch an owner's merge leaves is deleted, and the owner's account
is the one that registered the App. The close's help names the branch's
deletion on GitHub. Tests are the machinery's: every `weforge-forge` verb a
skill names exists; pins of words this task rewrites are removed.

Verify: `cargo test --test skills --test pack`, the test that there is one
path, clippy and fmt; then `nix flake check`, detached, read from its log.

Commit: subject `Tell an owner and the skills what a factory that waits for their merge does on GitHub`.

- [ ] **Step 1: write the passages, with the documentation skill.**
- [ ] **Step 2: test, clippy, fmt and the flake's check**; expected: pass.
- [ ] **Step 3: commit.**

### Part 9: weforge, the city: what needs the App, and the drill on GitHub (the next release)

The Mayor's, with a hand for the measurement and one for the drill. Not
derived: the Mayor makes its beads in the city's scope when the next release
opens (The beads). The part is done when what needs the App is measured, part
8 is delivered, the drill has met every condition of the spec's Completion
for GitHub, and the scratch city is removed.

**Requirements**

1. What the trial could not measure is measured with the factory's App
   before part 8's sling, and its answers are on `main` for part 8's
   fixtures.
2. Part 8 is delivered to Babbie after its merge.
3. The drill meets the spec's Completion for GitHub in a scratch city with
   no merge line.

#### Task 9.1: what needs the App (a hand, with the operator)

**Covers:** 1

Before part 8's sling. github-adapter's App trial (its part 3b) runs before
github-adapter's part 4, so the App exists by then, and the Mayor asks that
trial to take these points (Left to the Mayor). Where it has not, a hand
measures fact 19's three points on a scratch GitHub repository the factory's
App created and is installed on: whether the operator is notified of the
App's pull request there, unwatched and watched; an approving review and a
review that requests changes by the operator on the App's pull request, read
by the REST calls Decision 15 names under the App's token, since `comments`
is what part 8 builds; and the App's comment read by the same calls, its
`user.id` the settings' `bot_id` and its `user.type`. The hand reduces the
answers into `docs/superpowers/builds/owner-merge-plan/captures/github-app/`
and carries them to weforge-method's `main` through `ship` before part 8 is
derived; where github-adapter's App trial takes them, its captures under
`tests/fixtures/github/` serve, and nothing more is committed. Where an answer
contradicts the spec or Decision 15, the spec or the plan is revised before
part 8's sling, through the liaison where it changes what the operator
approved.

Verify: the three answers recorded on this part's bead, and their captures
on `main`.

#### Task 9.2: part 8's delivery (the Mayor)

**Covers:** 2

On part 8's merge, the Mayor delivers it by `docs/delivery.md`'s procedure,
as Task 7.1 delivers this release's parts.

Verify: `weforge-forge --version` names the merged commit, and the city's
pin is level.

#### Task 9.3: the drill on GitHub (the Mayor, with a hand)

**Covers:** 3

In a scratch city made from the template with no merge line, beside the live
one, on the scratch GitHub repository the factory's App is installed on. The
Mayor of the scratch city runs it, a hand acting for the owner where the
owner's acts are needed, by the operator's leave, through their own GitHub
login, and two other GitHub accounts, one with write access and one without,
which only the operator can give (Left to the Mayor). Each condition of the
spec's Completion for GitHub in turn.

Verify: each condition's evidence recorded on this part's bead, as the
spec's completion, mapped, below names it.

#### Task 9.4: the completion and the teardown (the Mayor)

**Covers:** 3

The scratch city stopped and removed with its homes; the scratch GitHub
repository left for the operator to delete, since the App cannot delete one.
The change's build closed on its merged parts.

Verify: nothing of the drill runs, and the completion's table below is
filled for GitHub.

## What each part needs before the sling

| Part | On the repository's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1 | this plan's branch merged | none: a hand's |
| 2 | this plan's branch merged: the spec's revisions, this plan and the trial's record | what `gc weforge-method derive` prints for part 2 |
| 3 | part 2 merged | what derive prints for part 3 |
| 4 | part 2 merged; the trial's Radicle captures, on `main` with this plan | what derive prints for part 4 |
| 5 | parts 3 and 4, and factory-definition's part 3, merged | what derive prints for part 5 |
| 6 | parts 5 and 1 merged | what derive prints for part 6 |
| 7 | each of parts 2 to 6 delivered | none: the Mayor's |
| 8 (next release) | parts 2 to 6 and github-adapter's part 4 merged; fact 19's answers in the captures | what derive prints for part 8 |
| 9 (next release) | Task 9.1 before part 8's sling; part 8 and github-adapter's App and minter delivered for the drill | none: the Mayor's |

## The beads

The Mayor makes the parts' beads at each sling: parts 2 to 6 and part 8 with
`gc weforge-method derive docs/superpowers/plans/2026-11-20-owner-merge.md
--part <n> --city ~/cities/weforge` in weforge-method's scope, each an epic
labelled `owner-merge` and `member:weforge-method` at the change's priority,
its tasks chained in plan order. Part 8 is derived in the next release, and
until then carries what the Mayor gives the next release's work. Part 1 is a
hand's in weforge-commons, charged through CONTRIBUTING's planning moment.
Parts 7 and 9 are the Mayor's in the city's scope, children of the change's
epic labelled `owner-merge`, their tasks as children chained in plan order,
Tasks 7.1 and 9.2 also labelled `deploy`. This planning session makes none of
them, by its charge.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | this plan merged |
| 3 | part 2 merged |
| 4 | part 2 merged |
| 5 | parts 3 and 4 and factory-definition's part 3 merged |
| 6 | parts 1 and 5 merged |
| 7 | Task 7.1 on each part's merge; Task 7.2 on Task 7.1 for parts 2 to 6; Task 7.3 on part 5's delivery; Task 7.4 on Tasks 7.2 and 7.3 |
| 8 | the next release; parts 2 to 6 and github-adapter's part 4 merged, and fact 19 measured (Task 9.1 or github-adapter's App trial) |
| 9 | the next release; Task 9.1 on github-adapter's App, before part 8's sling; Task 9.2 on part 8's merge; Task 9.3 on Task 9.2, github-adapter's delivery and Task 7.4; Task 9.4 on Task 9.3 |

## The spec's completion, mapped

The spec's Completion is in two halves since its revision for the
Radicle-only release.

**The factory release, on Radicle (part 7):**

| The spec's condition | Evidence |
| --- | --- |
| A part of two chained tasks against a Radicle repository ended at a reviewed patch with no park and no failure mailed, the rig free, the card showing the line under `merge` as a part, and the patrol's runs mailing no one while only the build's review was there | Task 7.2: the build's root closed passing, the card's JSON, the scratch Mayor's mail |
| An owner's request from a listed device mailed within two runs and answered on the patch by the factory's node; no second mail for it; a round by a hand updated the same patch and waited again | Task 7.2: the mail's time against the patrol's runs, the node's comment, the patch's revisions, the record's `heads` |
| Two requests at once, one meeting a dissent: nothing slung until the owner answered | Task 7.2: the comment and the epic's record, no round task until the reply |
| An edited request mailed | Task 7.2 |
| A request that breaks the checks not made: the head did not move, the comment named the failing command with its output, and the discard left the patch, the build's worktrees and the wait | Task 7.2: the patch's head, the comment, `close hand --discard`'s output |
| An owner's revision merged: the part closed within two runs, worktrees gone, recorded as not of the tested commit, the Mayor mailed, no hand between; a squash pushed without a revision waited until it was pushed as one | Task 7.2: the part's close reason and `weforge.close.as_tested`, the patrol's output |
| A merge during a round: the part open with the merge recorded, the hand pushed nothing, the Mayor asked on the patch, the owner's answer mailed and settled | Task 7.2: the record's `merged`, the hand's note, the comments |
| A second patch archived unmerged: mailed as declined, nothing removed | Task 7.2 |
| A plan's branch, proposed by the Mayor's form, waited, showed as a plan, was noticed at its merge | Task 7.2 |
| The owner's merge commit closed a part the same way | Task 7.2 |
| A comment by a node that neither is a delegate nor is listed woke no one | Task 7.2, the stranger's node |
| A request from a second delegate answered, starting no round until the owner wrote | Task 7.2, the second delegate |
| A diverged copy on the factory's node mailed once as `cannot-merge`; the second device's entries reached the factory's node | Task 7.2 |
| In WeForge's city, a dispatched part merged through the loop as before, its proposal carrying the build's review | Task 7.3 |
| The checks pass, and the record is on weforge-commons' `main` | each part's `nix flake check`; part 1 |

**The next release, on GitHub (part 9):**

| The spec's condition | Evidence |
| --- | --- |
| A part of two chained tasks against GitHub ended at a reviewed pull request with no park and no failure mailed, the rig free, the card showing the line under `merge` as a part, and the patrol's runs mailing no one while only the build's review was there | Task 9.3: the build's root closed passing, the card's JSON, the scratch Mayor's mail |
| An owner's request mailed within two runs and answered there by the App; no second mail for it; a round by a hand updated the same pull request and waited again | Task 9.3: the mail's time against the patrol's runs, the App's comment, the pull request's heads, the record's `heads` |
| Two requests at once, one meeting a dissent: nothing slung until the owner answered | Task 9.3 |
| An edited request mailed | Task 9.3 |
| A request that breaks the checks not made: the head did not move, the comment named the failing command with its output, and the discard left the pull request, its branch, the build's worktrees and the wait | Task 9.3 |
| An owner's commit and a squash: the part closed with the merge commit within two runs, worktrees and branch gone, recorded `pushed`, the Mayor mailed, no hand between | Task 9.3: the part's close reason and `weforge.close.as_tested`, the patrol's output |
| A merge during a round: the part open with the merge recorded, the hand pushed nothing, the Mayor asked on the pull request, the owner's answer mailed and settled | Task 9.3 |
| A second pull request closed unmerged: mailed as declined, nothing removed | Task 9.3 |
| A plan's branch, proposed by the Mayor's form, waited, showed as a plan, was noticed at its merge | Task 9.3 |
| A comment by an account without write access woke no one | Task 9.3, with an account the operator gives (Left to the Mayor) |
| A request from a second account with write access answered, starting no round until the owner wrote | Task 9.3, as above |
| The checks pass | part 8's `nix flake check` |

## Left to the builder

- **The wording of every text,** from the spec's declarations and this plan's,
  by the documentation skill, and of each mail and output line beyond the
  fields and prefixes the Decisions name.
- **How the store is listed** for beads that carry a key, closed ones among
  them: the store's metadata filter where it has one, or a listing filtered in
  code.
- **The code,** within the Decisions: what each program reads, writes and
  prints is fixed, and how it is written is the builder's.

## Left to the Mayor

- The sling of each part by The order, and the charge of part 1's hand.
- **The parts derived again** (The revision's round says which change). On
  a rerun `derive` rewrites only each task's description and makes a task
  that is new; it keeps every title, the part epic's prose and the convoy.
  Part 2's change is in a description alone, so a rerun serves it. Parts 4,
  5 and 6 change in their titles and prose too, and no work has started on
  them, so they are best derived afresh, once their old epics, tasks and
  convoys are removed and their build directories with them. A dry run of
  `derive` for part 4 during this revision rendered that part's build inputs
  from the unmerged text; a fresh derive replaces them.
- **Part 7's beads,** where the Mayor made them from the plan before this
  revision: Task 7.1 stays; the old Task 7.2, what needs the App, becomes
  Task 9.1; the old Task 7.3, the drill, becomes Task 7.2 on Radicle and
  Task 9.3 on GitHub; the old Tasks 7.4 and 7.5 become Tasks 7.3 and 7.4,
  with Task 9.4 for GitHub's teardown. Part 9's beads are made when the next
  release opens.
- **What stays open for the next release.** Parts 8 and 9 are the next
  release's, as github-adapter is. The factory release's half is complete at
  Task 7.4; whether the change's build then closes, with parts 8 and 9 filed
  as the next release's work of their own, or stays open until Task 9.4, is
  the Mayor's. The first keeps the release's gate closable when its half is
  done, which is what the operator's decision asks.
- **github-adapter's plan, for the next release:** its Task 4.6 finds
  `review` and `reviews` built on Radicle by this plan's Task 4.7, with the
  review's record in `src/forge.rs`, and builds GitHub's half beside them;
  its Task 4.1 moves this plan's Radicle verbs and `src/radicle_settings.rs`
  behind its seam; its Task 4.7 finds the `radicle` skill's update of a
  patch already through `propose --id` (Task 4.3) and the verbs Task 6.2
  taught there, and moves them into the forge skill. Those three tasks are
  revised to say so before github-adapter's part 4 is derived.
- **Part 1's record accepted** at the feature's completion, which is now
  Task 9.4's, with ADRs 0031 and 0033 where they are still Proposed, by
  weforge-commons' own way of accepting a record. The record decides both
  forges, as ADR 0020 counts verbs before they are built, so it stays
  Proposed through the factory release while its GitHub half is unbuilt,
  and its acceptance is filed with parts 8 and 9 as the next release's.
- **factory-definition's part 5:** its upgrade's exception for an open helper
  root that records `operator-merge` is left out of its brief where it is not
  yet slung, or removed by a task of the Mayor's after it, since this change
  leaves no such root (the spec's Findings).
- **The loop's sentence:** where Task 6.2 finds no `weforge-method.loop` on
  `main`, the Mayor adds its sentence to factory-definition's part 6's brief.
- **What needs the App:** asking github-adapter's App trial to take fact 19's
  three points, which saves Task 9.1.
- **The drill on Radicle** (Task 7.2) needs nothing of the operator's: its
  owner, second delegate and stranger are nodes of the drill's own. The
  scratch city, its nodes and repository, and their removal, are the
  Mayor's.
- **The drill on GitHub's owner** (Task 9.3): the operator's leave for a hand
  to act for the owner on the scratch GitHub repository through the
  operator's own login, and a second GitHub account with write access and
  one without, which only the operator can give; or the operator acting
  themselves at those steps. The GitHub repository's deletion is the
  operator's.
- The finding on publish's review, closed on part 5's merge.
- **The follow-up beneath the change's epic** (`propose --id` refuses a head
  with no review that passed at that head) touches the verb Task 4.3 changes;
  it is slung after part 4.
- **Two findings of the trial,** filed in weforge-method's scope:
  - In a city with the merge line on Radicle, a merge by the factory's node
    and one by an owner on their own line at the same time diverge the
    delegates' copies and freeze the canonical branch (fact 15), after which
    `weforge-forge merge` cannot confirm a merge. This change's path does not
    run there; the finding is the merge line's. With the release
    Radicle-only, it is the release's own path that it touches.
  - Removing the factory's node from a repository's delegates took the
    node's own acceptance with one owner device among two delegates (fact
    16). The release's uninstall, which may remove the node, is that change's
    to design.

## The review's round

One review on Opus, by a fresh reader given the spec with its revision of
2026-11-20, this plan, the trial's record and captures, the plan's charge, a
plan of the same form, the two plans this one depends on and the code, read
only. It found twenty-four points. Each was checked against the code, the
captures or the dependency plans before it was taken; all twenty-four were
taken, some in another form than the reader proposed.

| # | Finding | Disposition |
| --- | --- | --- |
| 1 | GitHub has no `branches` or `delete-ref` in github-adapter's plan | Taken: Task 4.6 builds both on GitHub, which also serves `close hand` and the sweep there (checked: neither verb is in github-adapter's plan or spec) |
| 2 | The patrol read a failed close as a part left open, and never retried | Taken: Decision 23 decides by the close's exit and lines, and a failed close is mailed nothing and run again; Task 5.4's test |
| 3 | A merge before the build's own close, or an unreadable forge, left no record | Taken: Decision 5 writes the record from the helper's values before it reads the forge; Decision 22's mail says where it already merged; tests in Tasks 2.3 and 5.4 |
| 4 | `open-pr`'s recovery still parked an owner's merge at another head in a city with the line | Taken: Decision 18 and Task 5.1 (checked: `merge.md` lines 25 and 34) |
| 5 | The owner reading and the settings would change every `default-branch` and `state` in WeForge's city | Taken: the reading is behind `--owner`, a failed reading is a case and never a failure, and `state` falls back to today's rule (Decisions 12, 14) |
| 6 | `diverged` missed fact 15's second run, and the spec's revision said too little | Taken: Decision 14 and the spec's sentence read both runs; Task 4.5's two tests |
| 7 | Two of the spec's doctor rules had no case | Taken: `factory-not-delegate`, and the check reads every rig in a city without the line (Decisions 14, 25; Task 5.7) |
| 8 | The levelling and the step order changed today's close | Taken: today's order and target kept, and an `unread` merge levels nothing (Decision 6; checked: `checkout_target` in `src/close/build.rs`) |
| 9 | The lease could not work on Radicle's own-namespace branch | Taken: the check and the git lease kept apart on Radicle, and the check's reach stated (Decision 13) |
| 10 | The card's notes as words in the JSON would freeze approved text | Taken: stable codes in the JSON, words only in the printed card (Decision 9, Task 3.1) |
| 11 | Spec checks with no test | Taken: `close hand --discard` (Task 2.2), each shape of merge (Task 4.1), an answer on a merged proposal (Task 5.5); publish's review is a prompt's act, its evidence Tasks 7.3 and 7.4 |
| 12 | What needs the App was measured after the code built on it | Taken: Task 7.2 runs before part 4's sling, by github-adapter's App trial where it can |
| 13 | Radicle gives authors in two forms | Taken: compared as `did:key:` values (Decisions 12, 15; checked in the captures) |
| 14 | `state.revision` named for the commit | Taken: `state.commit` |
| 15 | `merged` written for a hand's wait would show a false note | Taken: a hand's or the Mayor's wait is marked nothing, the mail repeats under its key until the Mayor removes the record (Decisions 9, 23) |
| 16 | The GitHub owner's permission read by a login that a rename changes | Taken: the login read from the account ID first (Decision 14) |
| 17 | `maintain` and a rule unlike `reviews`' | Taken: `admin` or `write`, `reviews`' rule |
| 18 | Part 5's own build cannot carry its review | Taken: the first build after part 5's delivery (part 5's prose, Task 7.4) |
| 19 | Part 1's record lands before its contract, citing Proposed records | Taken: Proposed until the completion, accepted then (Task 1.1, Left to the Mayor) |
| 20 | The guard could catch the pointer's own close | Taken: the calling session and the build's own beads guard nothing (Decision 6; Task 2.4's test) |
| 21 | Fact 18 read the pack's prompts only | Taken: its reach stated in the trial's record and the plan, and the drill observes it (Task 7.3) |
| 22 | Fact 11's follow case was not run | Taken: marked inferred, and the drill measures it (Task 7.3) |
| 23 | Two existing tests assert the old rule; the one-path test does not yet exist | Taken: Task 2.2 reverses both (checked: `tests/merged.rs:160`, `:183`), and the constraint holds once the test is on `main` |
| 24 | The route's display, the fragment's sentence on a part left open, and two overlaps | Taken: Decision 10, Task 6.1, The order |

The same reader then checked the revision that took the findings in. It found
eighteen resolved and six partly, and seven new problems, each checked against
the code before it was taken; all were taken.

| Point | Disposition |
| --- | --- |
| 3, partly: Task 2.3 and part 2's requirement still said "open" | Rewritten to Decision 5 |
| 4, partly: `merge.md`'s branch with no attempt marker | Named in Decision 18 (checked: `merge.md` line 39) |
| 12, partly: Task 7.2 read through `comments`, which part 4 builds; three passages still said "before the drill" | The REST calls under the App's token, and the three passages rewritten |
| New 1: GitHub's `branches` would list the owner's branches, which `close sweep` deletes when merged | `branches` lists only the factory's pull requests' branches, with a sweep test (checked: `src/close/sweep.rs:801`) |
| New 2: `gone: part` also prefixes the close's line for a part left open | The part's line matched whole (checked: `src/close/build.rs:711`), with a test |
| New 3: a close that keeps failing after the part closed was never mailed | The part's line decides whatever the exit, and `close-failed` is mailed once |
| New 4: `factory-not-delegate` read as an owner who cannot merge | Under `word`, the doctor's alone |
| New 5: a merged hand's wait was mailed again at every run | The case `merged` in `reported`, mailed once, and a card note |
| New 6: a discard could write back a removed record | No record under `--discard` |
| New 7: fact 19's captures had no way to `main` | Task 7.2's hand ships them before part 4 is derived |

## The revision's round

The revision for the Radicle-only release, on 2026-11-20, by a hand the
Mayor charged, working alone, from the operator's decision of that day (The
two halves). It moved what rests on github-adapter, the factory's App or fact
19 into parts 8 and 9, for the next release, kept every Decision's GitHub
clause for them, and gave part 4 what github-adapter's part would have given
the Radicle half. Facts 20 to 22 were measured for it in an isolated Radicle
home, so that part 4's doubles have the shapes of a review, a comment, the
delegates, the policy and the follows. It also found that part 4 read the
owner's DIDs in `state` (Task 4.1 before the revision) a task before the task
that reads them was built (Task 4.3 before it), and put the settings first.
Both tables of the first review, above, cite the tasks by their numbers
before the revision.

What changes for the parts already derived:

| Part | What changed | Derived again |
| --- | --- | --- |
| 1 | nothing | no |
| 2 | Task 2.4's brief: Decision 6's step 8 is part 8's, no longer Task 4.6's | yes, by a rerun |
| 3 | nothing | no |
| 4 | the whole part: Radicle alone, nothing of github-adapter, the owner's DIDs first, Task 4.3's update of a patch in the skills and its own-ref lease, and Task 4.7 new | yes, afresh |
| 5 | its prose (part 4's review verbs in github-adapter's place), Task 5.2's evidence, and Tasks 5.5's and 5.6's tests in Radicle's terms | yes, afresh |
| 6 | its prose and requirements, Task 6.1 (the Mayor's form for a branch, on Radicle), Task 6.2 (the `radicle` skill in the forge skill's place, and the round's review through `review`) and Task 6.3 (the README for Radicle) | yes, afresh |
| 7 | the drill on Radicle alone, and its tasks renumbered | the Mayor's beads, as Left to the Mayor maps them |
| 8 and 9 | new, for the next release | in the next release |

One outside review on Opus, by a fresh reader given the charge's aims, the
revision's commit and its diff, the spec, the trial's record and captures,
github-adapter's and factory-definition's plans, `derive`'s help and the
code, read only. It found ten points; each was checked against the code or
the plans before it was taken, and all ten were taken, two in another form
than the reader proposed.

| # | Finding | Disposition |
| --- | --- | --- |
| 1 | The Mayor's form for a hand's branch and a plan's branch was github-adapter's Task 4.7's, so nothing in this release wrote it | Taken: Task 6.1 writes it through the verbs, and The two halves names it (checked: the fragment names only the form's end) |
| 2 | `owner_dids` is one file for the account, so Task 4.1's test and the drill would write the live city's settings | Taken in another form: tests give the reader a passwd entry and a root, and Decision 16 reads `WEFORGE_RADICLE_SETTINGS` first, which a scratch city's environment alone sets; Task 7.2 shows the drill's list is the one read (checked: `Radicle::with_passwd`) |
| 3 | `derive` on a rerun rewrites only descriptions, so titles, epics' prose and convoys stay old; part 7's beads unmapped | Taken: Left to the Mayor says so, recommends a fresh derive of parts 4 to 6 and maps part 7's beads (checked: `src/derive.rs` rewrites `--description` alone) |
| 4 | Decision 18 relied on `state --wait`, which is github-adapter's | Taken: on Radicle plain `state`, whose `ci` is `none`; the spec's revision says so (checked: no `--wait` in `src/bin/forge.rs`) |
| 5 | `ship`'s review stays `rad patch review` without the record, against the spec's round and the new constraint | Taken: Task 6.2 moves `ship`'s and the `radicle` skill's review onto `review`; the constraint is narrowed to what this change gives a verb |
| 6 | A round's head on an owner's revision does not fast-forward the factory's own patch ref, so the push is rejected | Taken: on Radicle the git lease on the factory's own ref is added whenever the head does not descend from its tip; a test in Task 4.3 (checked: `propose` leases only against `state`'s head today) |
| 7 | Decision 12 had no head for a patch no listed author wrote; `merge` pushes `state`'s head; `propose --id` rewrites the title and description | Taken: today's rule as the fallback, `merge`'s head named with publish's checks before and after it (checked: `merge.md`), and the skill passes the present title and description |
| 8 | GitHub tests dropped from Tasks 5.5 and 5.6 and not carried to part 8, and no GitHub case of the owner reading or the doctor | Taken: Tasks 8.4 and 8.5 carry them |
| 9 | The spec's check of the one-path test, and part 1's record's acceptance, left without an owner | Taken: the spec's revision gives the test to the GitHub half, and the record stays Proposed until Task 9.4, filed with parts 8 and 9 |
| 10 | Smaller: the revision's Radicle homes still there; both of the first review's tables use old numbers; Task 4.3's skills test came close to pinning words; the drill's stranger needs the scope `all` | Taken: the homes are removed, the captures taken, the note names both tables, the test keeps the route and the verbs' existence alone, and Task 7.2 sets the scope |


After the review, the revision was rebased on `main`, which had gained
native-watch's plan. Its changes to the wake and the fragment are named among
the overlaps (The order), and Task 6.4 no longer counts the wake's orders,
which native-watch changes.
