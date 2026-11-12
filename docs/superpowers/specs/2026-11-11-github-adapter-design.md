# The GitHub adapter: one path to a project's forge

Date: 2026-11-11. Status: approved by the operator on 2026-11-11, after an
outside review and one round of changes, and revised on 2026-11-12 from the
plan's trial. Home: weforge-method, the WeForge
pack. Slug: `github-adapter`. Change 9 of the city upgrade, the arc
`gascity-adoption`, whose record is weforge's
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`: this change's
build is the arc's proof run. It moves no change of the arc. Two sentences of
the arc's record read differently after it, named under Parts, and they are
the Mayor's to revise.

## Intent

A WeForge project lives on one forge, GitHub or Radicle, and the factory
delivers its work there. weforge-commons' ADR 0020 decided it on 2026-11-11:
the factory reaches a project's forge through the pack's forge contract, the
program `weforge-forge`, and each forge is an adapter behind it. The first
release of the factory is for people whose work lives on GitHub, and today
the contract has one adapter, Radicle.

The contract is also not yet the only path. The dispatched loop goes through
it: publish's three steps, the merged check, the bridge, the stacked
worktree and the hand command all call `weforge-forge`. The hands do not.
The `ship` and `radicle` skills drive `rad` and `git push rad` themselves,
and the Mayor merges a hand's branch with a script that opens a patch,
pushes `main` and runs `rad sync`, which is the contract's `propose` and
`merge` written out by hand. A hand pushes its own branch to the forge with
`git push`. The operator, on 2026-11-11: "Everything should use the same
adapter. We should not have multiple paths wandering hither and thither
through all the different parts of our app."

This change adds the GitHub adapter and brings every path through the
contract. Its standard is the operator's, given in this change's brainstorm,
and it is the same on both forges: a delivered change should look like one
"filed by an expert developer who understands the conventions of the
environment and really invests her work with a lot of tender, loving care."
On GitHub that means a pull request with a true title and description,
commits shaped by reshape, the project's checks green, and a merge made the
way the repository itself is set up to merge.

## Goals

- A project names its forge in its own committed file, and every caller
  reaches that forge by passing `weforge-forge` the repository's path and
  nothing else.
- On a project that names GitHub, the dispatched loop delivers a part as a
  merged pull request, with the checks GitHub Actions ran reported in the
  contract's `ci` state and waited for before the merge.
- A hand's work and the Mayor's merge go through the same verbs on either
  forge. `ship` reads no forge's commands, and what only Radicle has is in
  the `radicle` skill, named as Radicle's.
- A review is recorded and read back through the contract, and its record
  says what it is: the factory's own review, not a second person's approval.
- The planning store publishes to a GitHub project through `push-ref`, as it
  does to a Radicle one.
- The factory's credential on GitHub can write only to what the person's
  account owns, and that boundary is tested, not assumed.
- The pack is built on Radicle through the loop, as the arc's proof run, and
  the GitHub lifecycle is proven afterwards by a drill.

## Non-goals

- A project on two forges at once. It is the Hub's first design question and
  stays open, as ADR 0020 leaves it.
- Moving any WeForge repository to another forge.
- The Hub's side of the configuration file's new shape: `weforge init`, the
  seed's services and the registered repositories' files. It is a change of
  its own, described under The project's file.
- A city for a single project. The operator keeps a project of their own for
  the factory release's proof, where it gets a city of its own; this change
  must only not stand in its way.
- GitHub Enterprise or any host but github.com; merge queues; GitHub's
  Releases pages; pull requests from forks, and reviewing an outside
  contributor's pull request.
- Issues on GitHub. The contract has no issue verb. A pull request's
  description closes the issues it answers by GitHub's own keywords, and
  Radicle's issues stay in the `radicle` skill.
- Checks that an app other than GitHub Actions posts. A fine-grained token
  cannot read them; where a repository requires them, GitHub itself withholds
  the merge.
- Sending a pull request whose checks fail back into the build's repair
  loop. A failed check parks the merge and wakes the Mayor.
- Upstream contributions. This change prepares none.

## Anti-goals

- A second path. No skill, prompt, order, fragment or script of the pack or
  the city runs `rad`, `gh` or a `git` command that reaches a forge, except
  through `weforge-forge`. A caller that chooses between forges itself fails
  this change even if it works.
- The token as text. It appears in no bead, mail, patch, report, prompt,
  command line or URL.
- Anything reaching another person's project in the operator's name. The
  operator files every issue, pull request and comment in someone else's
  repository by hand.
- An adapter that assumes the WeForge city. It takes everything from the
  project and from the machine it runs on, so that a city whose one rig is a
  GitHub project works with the adapter as built.
- A guessed number. The wait for checks and its limits are measured on a
  real repository before they are written.

## Constraints

- **The contract as it stands.** `weforge-forge [--forge <name>] [--repo
  <path>] <verb>` prints one line of JSON and exits 0 with a result, 3 with
  `{"refused": <reason>}` for a forge's decision the caller must resolve, or
  1 with `{"error": <message>}`. The verbs are `default-branch`, `state`,
  `propose`, `merge`, `delete` and `push-ref`. `state` returns `status`
  (`open`, `merged` or `archived`), `head`, `merged_commit` and `ci`
  (`pass`, `fail`, `pending` or `none`). The merged check passes a proposal
  that is merged at the tested head with a merged commit and `ci` of `pass`
  or `none`. None of this changes for a Radicle project.
- **The adapters are tested by doubles.** `tests/forge.rs` runs the program
  against a recording stand-in for `rad` and `git`, with answers captured
  from Radicle 1.10. The GitHub adapter is tested the same way, with answers
  captured from GitHub on the trial's repository, so it drives programs and
  does not link an HTTP client.
- **What GitHub's documentation says, read on 2026-11-11.** A fine-grained
  personal access token reaches the resources of one owner; it cannot
  contribute to a public repository its owner does not own, nor to one where
  the person is a collaborator. A personal token may have no expiry, and
  GitHub revokes one unused for a year. Such a token cannot call the Checks
  API, and `gh`'s pull-request commands that read the check rollup fail with
  it; the Actions runs of a commit and its commit statuses are readable.
  Every merge the API makes writes at least one new commit: there is no
  fast-forward. Dolt's own documentation pushes `refs/dolt/data` to GitHub.
- **What the trial measured, on 2026-11-12.** What the documentation left
  open was measured from Babbie with the token on a private scratch
  repository, `pentaxis93/weforge-adapter-trial`, and its answers are stated
  where the design uses them. GitHub accepted the token's creation of that
  repository, which was made after the token, and every read and write the
  token made on it but two it was meant to be refused: a change of the
  repository's settings and a read of the Checks API. The trial's log and the answers it captured are kept at
  `/var/mnt/scratch/github-adapter/plan/`.
- **Babbie has `gh` 2.102.0 and the factory's token.** The operator created
  the token and placed it as a secret on 2026-11-11; it is
  `/run/secrets/github_factory_token`, owned by the operator's account and
  readable by it alone.
- **The identity.** weforge-commons' ADR 0019 has the factory work as the
  person, with that person's keys. On GitHub an account is a person's and not
  a machine's, so on Babbie the agents and the operator share the operator's
  GitHub account. This is the GitHub reading of ADR 0015's "a worker on
  Babbie runs as Babbie with Babbie's keys".
- **The proof run.** The build in weforge-method is slung by the Mayor from
  the approved plan when the arc's eighth change closes, with no hand between
  the sling and the part's close, and its effort is measured per task against
  the target the arc's fifth change set: 60 minutes, 100k output tokens and
  12 hops a task. It builds on `main` as it stands then, after the arc's
  sixth, seventh and eighth changes have re-poured the Mayor's fragment and
  publish's prompts, so this spec names its changes to those files by
  content.
- **The programs and the pack move together.** This change alters the
  contract's verbs and the prompts that call them, so the city's pin moves to
  the merged pack only once Babbie's installed programs are the merged ones,
  as `docs/delivery.md` requires.

## Approaches

**The shape of the whole.** Three were weighed. *One adapter beside
Radicle's, inside `weforge-forge`*, with every caller brought through the
program: chosen, since it is what ADR 0020 decides and what the operator
asked for. *A second program for GitHub, selected by `WEFORGE_FORGE_CMD`*:
each caller would have to choose a program, which is the wandering path under
another name. *Gas City's own GitHub publish for rigs on GitHub*: two
delivery paths, and the pack's assembly, checks and merged check would not
run on one of them.

**Where a project names its forge.** Gas City's `city.toml` refuses a key it
does not know, so a rig's entry cannot carry a `forge` line. Three homes were
weighed. *The rig's formula variables in `city.toml`*: visible and versioned
with the city, but the forge program would have to read Gas City's files to
map a path to a rig, and a repository that is not a rig, which hands work in
today, has no entry. *The repository's git configuration*: every caller gets
the answer from the path alone, but a git setting is private to one checkout,
and which forge a project lives on is the project's fact, the same in every
copy. *The project's committed file, `.weforge/config.toml`*: chosen. ADR
0009 defines that file as what the repository says about itself to WeForge.
The factory reads it from the checkout it is handed, so it needs no fetch to
learn the forge, and a file not yet committed is read the same way.

**How a pull request is merged.** *Pushing the tested commit to the default
branch*, as the Radicle adapter does: the commit on `main` is the very commit
that was tested, but on GitHub the push goes around the pull request and
around the repository's own rules. *Merging through the pull request, by a
method the repository allows*: chosen. The commit on `main` then has the
tested tree under a new ID, which the operator accepted: "The same tree under
a new ID is fine." The difference between the forges is in who performs the
merge. Radicle has no merge of its own, so the factory's push is the merge;
on GitHub the server writes it.

**Where a review is recorded.** On Radicle, `ship` records an accepting
review on the patch. GitHub's convention is that an approval comes from
another account, and the factory works as the author. *An approval through a
second identity* would look like independence and prove none, since whoever
holds one key on the machine holds both. *A comment on the pull request, in a
fixed form that says what the review is*: chosen, with the same sentence in a
Radicle review's message. The operator's reviews are real: a separate
session, a fresh context, often another model. What one key cannot show is
that a second party looked, so the record claims no more than it shows.

**Where the GitHub lifecycle is proven.** *One of the operator's own
projects*, as a rig of the WeForge city or as a city of its own: real work,
but the first puts the project in the wrong ecosystem's city with that
city's store in it, and the second founds a city by hand before the
definition that is to build cities exists, and spends the factory release's
proof. *A private scratch repository that a hand creates and the operator
deletes when the drill is done*: chosen.

## Design

### The project's file

`.weforge/config.toml` is what a project tells WeForge about itself. WeForge
now has two things a project relates to, the factory that delivers its work
and the Hub it may join, and the file's next shape has one table for each:

```toml
[forge]
name = "github"                # or "radicle": where this project's work is delivered

[hub]
seed = "seed.weforge.build"    # the Hub seed this project has joined
```

`[forge]` is the factory's. It holds the forge's name and nothing else. The
project's address on that forge stays out of it, because a fork carries the
same committed file and lives somewhere else; the adapter takes the address
from the checkout's remote. `[hub]` is the Hub's and carries what `[forge]
seed` carries today, with the same meaning: a Hub service acts for the
project only when the file names the service's seed and the service's own
file is switched on. Each table is optional. `pages.toml`, `ci.toml` and
`docket.toml` do not change. What `[hub]` means for a project on GitHub is
the Hub's open question.

The file reaches that shape in three steps.

1. *The record.* A weforge-commons ADR amends ADR 0009 with the whole shape
   and names `[forge] seed` as the old spelling of `[hub] seed`. It also
   amends the line of ADR 0020 that has a rig's configuration name the forge:
   the project's file names it.
2. *This change.* `weforge-forge` reads `[forge] name`. A file without it,
   and a project without the file, mean Radicle, so no existing file changes.
   No file holds both meanings at once: a project on GitHub names no seed,
   and WeForge's own repositories name no forge.
3. *The Hub's side, a change of its own.* `weforge init` writes `[hub]
   seed`; the seed's services and Docket read it and accept the old spelling
   for a time; the registered repositories' files are rewritten and gain
   `[forge] name = "radicle"` in the same edit; the site's guide and
   CONTRIBUTING follow. This change files it in the city's scope for the
   Mayor to place, and does not wait for it. When it is done every project
   names its forge outright, and the rule that a missing name means Radicle
   can retire.

`weforge-forge` reads the file at the top of the working tree that `--repo`
names, as that tree holds it: committed or not, and whatever commit the tree
is at. It reads no ref, since it would need the forge to fetch one. A rig's
checkout does not follow its default branch, so the file must be in that
checkout before the factory works there; a project's forge changes only by a
migration, which brings its own procedure. The scratch repository is created
with the file committed. A file that is not valid TOML, or a name that is
neither `github` nor `radicle`, is an error, never a default.

`--forge <name>` remains as the explicit override for tests and for a
checkout whose file is not written yet. The `WEFORGE_FORGE` environment
variable is removed, since a variable
set somewhere in a session's environment would silently overrule the
project's own word. `WEFORGE_FORGE_CMD` is unchanged: it names the
executable that the bridge and the merged check run in place of
`weforge-forge`, and it is for tests.

### The contract

The six verbs keep their meaning, `propose` and `state` each gain one
argument, and `state` gains one field. Two verbs are added for reviews. An
identifier is opaque to every caller: a Radicle patch's is its 40-character
ID, a pull request's is its number.

Every addition leaves a Radicle caller of today working. The programs reach
Babbie before the pack's pin moves, so for a time the installed program
serves the old prompts, and it must serve them unchanged.

- **`propose`** takes `--branch <name>`, the branch the proposal is made
  from. Every caller passes the change's slug, which CONTRIBUTING already
  makes the change's branch name. The argument is optional in the contract:
  the Radicle adapter needs no branch and ignores it, and the GitHub adapter
  requires it and pushes the head there. The body file is the description as
  written. The Radicle adapter still folds it to one line a paragraph, which
  is a limit of Radicle's push options; on GitHub it is Markdown, kept as it
  is.
- **`state`** reports `base` beside `head`: the commit of the default branch
  that the proposal is built on. On Radicle it is the base the patch's
  current revision records; on GitHub it is the merge base of the pull
  request's head and the default branch as fetched. `ship` takes its range
  from it, and `merge` reads from it whether the target has moved. The
  merged check reads the fields it read before.
- **`state`** takes `--wait[=<duration>]`, 300 seconds when no duration is
  given. With it the verb returns when `ci` is no longer `pending` or the
  duration has passed, and reports what it then finds. On Radicle `ci` is
  `none` and the verb returns at once. The default covers the settling time
  and the longest run the trial measured with room, and stays under the ten
  minutes a session's tool call is given; a project whose checks run longer
  passes a longer duration.
- **`merge`** refuses a proposal whose `ci` is `pending` or `fail`, with the
  reasons `ci-pending` and `ci-failed`, so that no caller merges over a red
  or unfinished check by forgetting to look. It refuses `target-moved` when
  the default branch has moved past the commit the proposal was built on, as
  it does today.
- **`review <id> --head <commit> --verdict accept|reject --fingerprint
  <sha256> --body-file <file>`** records a review of the proposal at that
  head. It refuses `head-moved` when the proposal's head is another commit.
  The adapter writes the record's fixed part: the verdict, the head, the
  fingerprint, and the sentence that this is the factory's own review, made
  by a separate session under the author's identity, and not a second
  person's approval.
- **`reviews <id>`** returns the recorded reviews: each one's verdict, head,
  fingerprint and author, and whether it counts. A review counts when its
  author is the running identity or someone with authority over the
  repository: a delegate on Radicle, and on GitHub an account to which
  GitHub's reading of permissions gives write access or more
  (`collaborators/{user}/permission`, which needs only the metadata read
  every fine-grained token carries, and answers `none` for an account with
  no access). The
  association GitHub prints beside a comment is not used: it calls an
  invited reader a collaborator, and on a public repository anyone may post
  a comment that carries the fixed part. A Radicle review recorded before
  this change has no fingerprint and
  is reported without one.

`delete` withdraws a proposal the project has decided against. `push-ref`
publishes one ref, with a lease for a ref that must be replaced; it refuses a
lease on a branch, as today. It serves the planning store's
`refs/dolt/data`, a hand's own branch and a delivery's tag.

### The GitHub adapter

The adapter drives two programs, `gh` and `git`, and uses `gh` in two ways
only: its plain API command, for GitHub's documented REST calls, and its
credential helper, for git over HTTPS. It uses none of `gh`'s pull-request
commands, which read what a fine-grained token cannot.

**The repository.** The remote `origin` of the checkout names it. A remote
that does not point at github.com is an error that says so. The adapter
pushes and fetches at the HTTPS address it derives from that remote, whatever
form the remote's own URL has, so that every write is made with the token
and none with an SSH key that reaches further than the token does. Every git
command of the adapter that reaches GitHub clears the credential helpers the
machine has configured, with `-c credential.helper=`, names `gh`'s as the
only one, `-c 'credential.helper=!gh auth git-credential'`, and forbids git to
prompt. The empty helper clears one configured for `https://github.com`
itself as well as a general one. Git then authenticates through `gh` or
fails at once: it never uses a broader credential that another helper holds,
and never waits at a terminal no one is at.

**The environment.** The gate that runs the merged check replaces `HOME` and
strips the login `PATH`. The Radicle adapter already restores both for its
children, and the GitHub adapter does the same, through the same code, so
that `gh` is found on the restored `PATH` (on Babbie,
`/run/current-system/sw/bin`) and finds its stored login under the restored
`HOME`.

**Each verb.**

- `default-branch` asks GitHub for the repository's default branch, fetches
  it into `refs/weforge/default-branch/<branch>` and reports the branch and
  its head, as the Radicle adapter does.
- `propose` checks that the base commit is on the default branch, pushes the
  head to the named branch and opens a pull request from it to the default
  branch. With `--id` it updates that pull request: it pushes the new head to
  the pull request's branch, under a lease on the previous head when history
  was rewritten, and replaces the title and description.

  The branch named for the change is the change's own, and a hand may have
  pushed it before reshape rewrote its history. So when the branch already
  exists on GitHub and the new head does not descend from its tip, `propose`
  replaces it under a lease on that tip, provided the local repository holds
  the tip's commit: that is the factory's own earlier push. A tip the local
  repository has never seen is someone else's work, and the verb refuses
  `branch-taken`. When an open pull request already comes from the branch and
  no `--id` was given, `propose` returns that pull request if its head is the
  head proposed, which is how a run that died after opening it recovers, and
  otherwise refuses `proposal-exists` and names it.
- `state` maps a pull request that is open, draft included, to `open`, a
  merged one to `merged` with GitHub's merge commit, and one closed without
  merging to `archived`. It reports `merged_commit` for a merged pull request
  alone: while one is open, GitHub's field of that name holds a test merge,
  which the adapter never reports. `head` is the pull request's head
  commit, which stays the tested commit after a rebase and after a merge
  commit alike, so the merged check holds as written. A pull request merged
  or closed on GitHub by a person reads the same way, and publish's recovery
  already handles both.
- `ci` is read from the Actions runs of the head commit (`actions/runs` by
  `head_sha`, where a pull request's runs carry its head commit) and from the
  list of its commit statuses. The combined status is not read: with no
  status at all it answers `pending`. A run still queued or running makes
  `ci` `pending`; a run or status that failed, timed out or was cancelled
  makes it `fail`; otherwise at least one success makes it `pass`. With no
  run and no status, it is `none` when the repository has no workflow at all.
  When it has workflows and none has yet run on this head, time alone
  decides: `pending` until a settling time of 120 seconds has passed since
  GitHub last recorded an update to the pull request, its `updated_at`, and
  `none` after it. In the trial's five samples a run appeared 3 to 5 seconds
  after the update that started it; the settling time is a margin chosen
  over them, 24 times the longest, not a bound GitHub states. A pull request
  whose checks have not started must never read as one that has none. A
  push to its branch moved `updated_at` within a second, so the clock starts
  with the head's arrival and not before it; a later comment moved it too
  and only lengthens the wait. The time is GitHub's and not the program's,
  which keeps nothing between calls, so every reading after it gives the same
  `none`, `merge`'s own among them. A repository whose workflows never run on
  a pull request is therefore merged after the settling time and not held for
  ever. `state --wait` only waits: it decides nothing a plain `state` would
  not.
- `merge` reads the repository's own settings, `allow_rebase_merge`,
  `allow_merge_commit` and `allow_squash_merge`, which the token can read and
  cannot change, and merges by the first method they allow of rebase, merge
  commit and squash: the first two keep reshape's commits, and squash is used
  only where the repository allows nothing else. Before it asks, it fetches
  the default branch and refuses `target-moved` unless that branch's head is
  the proposal's `base`; this is the defence against merging onto commits the
  tree was not tested with. It names the head it expects, so GitHub refuses
  if the pull request moved. GitHub's merge call is synchronous: it answers
  with the commit it wrote, and the pull request reads merged at once.
  Afterwards the verb fetches the default branch again and compares the
  tested head's tree with the tree of the commit GitHub's merge call
  returned, not of whatever the branch's tip has become since. They differ
  only if the default branch moved in the moment between the check and
  GitHub's merge. That merge stands and cannot be taken back, so the verb
  reports an error that says so; publish parks on it and mails the Mayor
  once, and a resumed step then finds the proposal merged and records it, the
  error kept beside it. The comparison detects; it is not a second gate.
  GitHub's refusals of the call are refusals of the verb: a head that moved
  (409, `Head branch was modified`) is `head-moved`; conflicts with the
  default branch (405, `Pull Request has merge conflicts`) are
  `target-moved`, since only a moved branch makes them; and every other
  refusal, a draft (405, `Pull Request is still a draft`) or a merge the
  repository's rules withhold, such as for a required approval from another
  person, is `blocked`, with GitHub's message beside the reason. A pull
  request already merged is reported as merged without a call, as on Radicle;
  GitHub would answer a second call with the first merge's commit. After a
  confirmed merge the verb deletes the pull request's branch, and reports a
  branch it could not delete without failing.
- `delete` closes the pull request and deletes its branch; a branch already
  absent (422, `Reference does not exist`) is no failure.
- `push-ref` pushes the one ref. A ref GitHub does not hold yet is created
  by a plain push, which needs no lease. A plain push GitHub rejects as not a
  fast-forward is refused `target-moved`, which is how the bridge learns that
  Dolt has cut its hub's history. With a lease it reads what GitHub holds for
  the ref, refuses `stale-lease` with that commit when it differs, or with
  none when the ref is absent, replaces the ref under git's own lease, and
  reads it back. If another writer moves the ref between the reading and the
  push, git's lease rejects the push (`stale info`); the adapter reads the
  ref again and refuses `stale-lease` with what GitHub now holds. That is a
  refusal, never an error. GitHub accepts and lists `refs/dolt/data`: the
  trial pushed weforge-method's planning store there, 158 MB whose largest
  file is Dolt's 50 MiB chunk, below GitHub's 100 MiB limit for a file, and
  replaced it under a lease.
- `review` writes the record as a comment on the pull request, and `reviews`
  reads the comments that carry the fixed part.

Every answer of GitHub's that the caller must resolve is a refusal with a
reason, exit 3. Everything else is an error. `announced`, which reports
whether Radicle's seeds took a write, is `true` for every write GitHub
accepted.

### The credential and its boundary

The factory works on GitHub as the person: `gh`, authenticated as that
person. The adapter adds nothing to that for someone who has logged `gh` in
themselves.

On Babbie the credential is one fine-grained personal access token whose
resource owner is the operator's personal account, covering all of its
repositories, with no expiry, and with these permissions: read and write on
contents, pull requests, issues and workflows; read on Actions and on commit
statuses; and the permission GitHub calls repository creation. It carries
no administration. No verb of the contract needs it, and with it any
unattended session could delete or transfer a repository, or make a private
one public. Actions is read-only for the same reason: reading a commit's
runs is all `ci` does, and re-running or cancelling a run is a power no part
of the factory could use, since nothing reaches GitHub but the contract. The
agents must still be able to create repositories, which is what the
creation permission is for: GitHub announced it for fine-grained tokens on
2026-10-13, and the trial created its private repository with it, without
administration. The token cannot change a repository's settings: GitHub
refused it the change of a merge method, 403 `Resource not accessible by
personal access token`.

The operator created the token and placed it as a secret; weforge-infra
declares the secret, readable by the operator's account alone, and
pentaxis93-nix-config declares `gh` among Babbie's tools. The secret reaches
`gh` as its stored login, which `gh` accepts when it cannot rewrite it: with
the token in a `hosts.yml` of mode 0400 in a directory of mode 0500, `gh
auth status` named the login and its file, `gh api` and git through `gh`'s
helper answered, and `gh` wrote nothing and reported nothing. weforge-infra
therefore renders the secret as `gh`'s `hosts.yml` for the operator's
account, `~/.config/gh/hosts.yml`, a file the account can read and not
write, and the adapter passes no token to its children: `gh` finds the login
under the restored `HOME`, as it does for a person who has logged in. The
token is never an argument, a URL or anything printed, and the path of a
secret is not a secret.

The boundary is the operator's: the agents work freely in the operator's own
repositories, short of deleting one, transferring it or changing who can see
it, and have no power to file an issue, a pull request or a comment in
anyone else's. The token enforces it, and the Method states it,
in the forge skill and the README. GitHub's documentation supports it, with
one unanswered report of such a token opening an issue in a public
repository it did not own. So the claim is tested before it is relied on:
with the token, a hand tries to open an issue, comment, push and open a pull
request in a repository of an organisation of the operator's, which the
personal account does not own, and every attempt must be refused. The
operator's account can itself write to that organisation's repositories, so
a refusal there is the token's and not the account's; and the same four
writes, made with the same token on the scratch repository, must succeed, so
that a refusal is not the token failing everywhere. The test records
GitHub's answer to each attempt. An attempt outside the account that
succeeds is a finding that stops the drill, and the operator decides what
follows.

The trial ran it on 2026-11-12 in the operator's organisation `tesserine`, on
`tesserine/commons`. The issue, the comment and the pull request were each
refused 403, `Resource not accessible by personal access token`. The push was
refused 403, `This repository was archived so it is read-only`, a refusal
that holds for every account: all of `tesserine`'s repositories that the
trial could reach are archived, so the push was not refused by the token
there. The same four writes on the scratch repository succeeded. The
organisation also refuses this token every read, 403, because it forbids a
fine-grained token whose lifetime exceeds 366 days; any organisation with
that rule refuses the token whole. No write outside the account succeeded,
and the push's refusal by the token waits on a repository of an organisation
of the operator's that is not archived.

### The callers

**Publish.** Its steps keep Gas City's names, which do not say what the
pack's steps do: `push` proposes, and `open-pr` merges. `push` passes the
slug as the branch and waits for nothing. `open-pr`, the merge step, reads
`state --wait` wherever it reads the proposal before deciding on a merge, on
a resume as on a first run, so a head rebuilt after `target-moved` is waited
for as the first was. A `ci` still `pending` when the wait ends, and a `ci`
of `fail`, park the step through the handler it already has, which mails the
Mayor once and resumes in place. The steps' wording stops assuming Radicle:
a merge "advances the target", it does not "fast-forward" it, and
`announced` is said of the forge and not of seeds.

**The merged check, the bridge, the hand command and the stacked worktree**
call the same verbs with the repository's path and need no change. The
bridge publishes a scope to the forge its repository names because
`weforge-forge` resolves it: the path the bridge hands over is the city's
directory or a rig's checkout, each a working tree that holds the project's
file.

**Ship.** The skill becomes forge-neutral. It reads the proposal with
`state`, publishes a rewrite with `propose --id`, decides whether to review
from `reviews` and records its review with `review`, waits for the checks
and merges with `merge`, and publishes a delivery's tag with `push-ref`. On
`target-moved` it rebases, proposes the revision and reviews what changed,
as now. The one place it names a forge is the issues a change resolves: on
Radicle they are resolved as the `radicle` skill describes, and on GitHub
the description's closing keywords do it.

**A forge skill.** `weforge-method.forge` teaches a session the verbs:
proposing and updating, reading back, reviewing, merging, withdrawing,
pushing a branch or a tag, and recovering after an interruption. It states
the boundary on other people's repositories.

**The radicle skill** keeps what only Radicle has: issues, issues and beads,
inspecting a repository beneath the contract when something must be
diagnosed, and the notes on patches that keep commits retrievable or reopen
after a replaced history. Its patch commands leave it.

**The Mayor.** The fragment gains the form for merging a hand's branch:
`propose`, `state --wait`, `merge`, each through `weforge-forge` with the
hand's worktree as `--repo`. The Mayor's scripts that push to `rad` retire.
A hand pushes its own branch with `weforge-forge push-ref
refs/heads/<slug>`, and the Mayor's briefs say so.

**The check that there is one path.** A test in the pack reads its skills,
prompts, formulas, orders, commands, agents and fragments and fails on any
`rad` or `gh` command, and on any of git's commands that reach a remote:
`push`, `fetch`, `pull`, `clone`, `ls-remote`, and `remote add` or `remote
set-url`. Git's local commands, such as `rebase`, `merge-base` and
`rev-parse`, are not its concern. It allows a short list it names: the
`radicle` skill's issue and inspection commands. The city's prompt and
orders are read the same way in the city's part, and the result is recorded
in the change's evidence.

### What a delivered change looks like on GitHub

A pull request from a branch named for the change, with the title and the
description the final report or the hand wrote; the commits as reshape left
them; the project's Actions green; one comment that records the factory's
review and says what it is; a merge by the repository's own method; the
branch removed. Nothing in it shows a pipeline's fingerprints where an
expert's hand would have left none.

## Findings this change takes

The one finding filed under the change's label is taken, at the epic's
priority: the README says every forge operation goes through
`weforge-forge`, which was false of the skills, and it names
`WEFORGE_FORGE_CMD` as the forge's switch, which it is not. After this
change the first sentence is true and tested, and the README says what each
name chooses: the project's file names the forge, `--forge` overrides it for
a test, and `WEFORGE_FORGE_CMD` names the program.

## Parts, in order

1. *weforge-commons, the records.* Three decisions that bind more than one
   repository, one record each: the configuration file's shape, amending ADR
   0009 and the rig's line of ADR 0020; that on GitHub the factory works as
   the person's account and writes only to what that account owns, the
   GitHub reading of ADRs 0015 and 0019; and that a review is recorded
   through the forge contract and names itself as the factory's own,
   amending ADR 0020's count of the verbs. A hand.
2. *The token and `gh` on Babbie.* The operator creates the token and places
   it. weforge-infra declares the secret and pentaxis93-nix-config declares
   `gh`; the deploy runs as weforge-infra's procedure directs. Hands, and one
   act of the operator's.
3. *The trial, in the plan phase.* The planning hand created the private
   scratch repository `pentaxis93/weforge-adapter-trial` under the
   operator's account, with the token: a small Rust crate, an `AGENTS.md`
   with a `Checks:` line, one Actions workflow and the file that names
   GitHub. On it the hand measured what the documentation left open, and it
   ran the boundary test; this spec states what it found. The repository is
   left with `main` alone, for the drill.
4. *weforge-method, the build, and the arc's proof run.* One part, its tasks
   in one chain, slung by the Mayor:
   - the forge read from the project's file, the adapters behind one seam,
     and the variable removed;
   - the GitHub adapter's `default-branch` and `push-ref`, with the
     repository, the environment and the credential;
   - its `propose` and `state`, with `ci` and the wait;
   - its `merge` and `delete`;
   - `review` and `reviews` on both adapters;
   - the callers: publish's steps, `ship`, the forge skill, the `radicle`
     skill, the Mayor's fragment and the hand's prompt;
   - the documents and the test: the README, `docs/delivery.md`, the
     roadmap, `AGENTS.md`'s first paragraph, a record in this repository's
     series with an amendment line on its ADR 0020, and the test that there
     is one path.
5. *Delivery.* pentaxis93-nix-config takes the merged pack, and
   weforge-infra renders the token's secret as `gh`'s stored login and
   deploys both; then the city's pin moves. Hands and the Mayor, or publish
   itself where the arc's seventh change has built the pin's move, under the
   constraint that the programs arrive first.
6. *The documents elsewhere.* weforge, the city: the `Delivery:` line of its
   `AGENTS.md`, the Mayor's briefs, and the reading of its prompt and orders
   for a second path. weforge-commons: CONTRIBUTING says delivery is by the
   forge a repository names, and keeps its Radicle forms for the
   repositories that name Radicle. Hands.
7. *The drill.* The Mayor adds the scratch repository as a rig of the city
   and runs the four proofs below. The teardown has an order. The rig leaves
   the bridge's allowlist and then the city, and one run of the bridge and
   one of the wake's sweep pass without it. Only then, with the evidence
   recorded, is the repository deleted, so that no order reaches for a
   repository that is gone and mails the Mayor about it. The token cannot
   delete a repository, so the deletion is the operator's.

Two sentences of the arc's record read differently after this change, and
the Mayor revises them: its eighth change says the forge choice is a rig's
setting, and it is the project's file; and its seventh has publish move the
city's pin at a merge to weforge-method, which must wait for the programs
when a change alters their contract, as this one does.

## Completion

The change is complete when:

- the proof run passed as the arc's Completion defines it: the weforge-method
  part was slung by the Mayor from the approved plan, merged through publish
  with no hand between the sling and the part's close, left the rig clean,
  and its tokens, wall-clock time, beads and hops per task are recorded
  against the target;
- the drill passed on the scratch repository, on the delivered pack: a
  change of at least two chained tasks was slung through the loop and merged
  as a pull request, with GitHub Actions' result read through `ci` and waited
  for; a hand delivered work as a pull request through `ship`, its review
  recorded and read back; the Mayor merged a hand's branch by the fragment's
  form; and the bridge published the rig's planning store to the
  repository, a replace of that ref under a lease was accepted and read
  back, and one under a stale lease was refused;
- the boundary test was run with the token and every write outside the
  operator's account was refused;
- the test that there is one path passes in the pack, and the reading of the
  city's prompt and orders found none;
- no Radicle delivery changed: the pack's own part, a Radicle patch, merged
  through the same verbs it rewrote;
- the three records are on weforge-commons' `main`, the record is in this
  repository's series, the finding is closed on its merge, and the Hub's side
  of the file's shape is filed in the city's scope.

## Left to the builder

The trial could not settle one point:

- What GitHub answers when a rule withholds a merge. Making a rule needs
  administration, which the token does not carry, so the answer could not be
  measured. `merge` refuses it as `blocked` with GitHub's message, as it does
  every refusal of the merge call that is neither a moved head nor a
  conflict.

The builder also decides: the fixed part of a review's record and how
`reviews` recognises it; how the doubles reduce the GitHub answers the trial
captured; how the two adapters share the environment's restoration; the
patterns of the one-path test; and the names and numbers of the records.

## For the operator, waiting

Two acts remain the operator's, and the Mayor asks for both by door 3 with
`waits`. The first is asked at the drill's start: a repository in an
organisation of the operator's that is not archived and admits a token of no
expiry, on which the boundary test's push is run again, or the push's waiver,
which is a change of this spec. The second ends the drill: delete the scratch
repository once the Mayor reports its evidence recorded and its rig removed.
The token was created and placed on 2026-11-11. Nothing else in this change
needs a hand outside the city.

## Inputs

- weforge-commons' ADRs 0009, 0015, 0017, 0018, 0019 and 0020, and
  `CONTRIBUTING.md`.
- The arc's record and evidence, in weforge:
  `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, its eighth
  and ninth changes, Completion, The arc in the store and Conventions; and
  `docs/evidence/2026-11-gascity-adoption.md`, section 5.
- This repository's `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`,
  `src/bridge.rs`, `src/merged.rs` and `src/hand.rs`; publish's three steps
  and the stacked worktree's; the `ship` and `radicle` skills; the Mayor's
  fragment; the README, `docs/delivery.md` and ADRs 0019 and 0020.
- The Mayor's scripts that open and merge a hand's patch, kept with each
  change's archive.
- Gas City's source at v1.5.1, `internal/config/config.go` and
  `undecoded.go`: a rig's fields, and that an unknown key is fatal.
- weforge's `crates/weforge/src/declaration.rs` and weforge-infra's readers
  of `[forge] seed`, for the file's present shape and who reads it.
- GitHub's documentation as read on 2026-11-11: managing personal access
  tokens and their limitations, the permissions each REST call requires, the
  pull request, Actions, commit status and Git reference calls, pull request
  merges and indirect merges, protected branches and rulesets; the `gh`
  manual's environment page; and Dolt's documentation of git remotes.
- The finding filed under the change's label in the city's scope.
- The operator's words in this change's brainstorm, quoted above.
