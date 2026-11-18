# The GitHub adapter: one path to a project's forge

Date: 2026-11-11. Status: approved by the operator on 2026-11-11, after an
outside review and one round of changes, and revised on 2026-11-12 from the
plan's trial. Revised on 2026-11-18 for the factory's own identity on GitHub
(the revision `factory-identity`), from the operator's decision of that day;
what the revision changed is listed under The revision of 2026-11-18, and
it awaits the operator's approval. Home: weforge-method, the WeForge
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
- On GitHub the factory acts as itself: a GitHub App its owner registers and
  installs on the repositories they choose, with tokens of at most an hour
  that no session can renew by itself, and never with its owner's login.
- The factory writes only to the repositories its App is installed on, and
  that boundary is tested, not assumed.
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
- Checks that an app other than GitHub Actions posts. An App can read the
  Checks API, which the fine-grained token of the first design could not, but
  the first release reads Actions runs and commit statuses, as the trial
  measured them; reading check runs is filed as a finding. Where a
  repository requires another app's checks, GitHub itself withholds the
  merge.
- Pull requests in an organisation's repositories. The App is registered
  for the owner's personal account and installed there alone.
- Sending a pull request whose checks fail back into the build's repair
  loop. A failed check parks the merge and wakes the Mayor.
- Upstream contributions. This change prepares none.

## Anti-goals

- A second path. No skill, prompt, order, fragment or script of the pack or
  the city runs `rad`, `gh` or a `git` command that reaches a forge, except
  through `weforge-forge`. A caller that chooses between forges itself fails
  this change even if it works.
- A token, the App's key or the manifest's code written into text. No
  program or session puts a token on a command line, in a log, or in any
  record or message: no bead, mail, patch, report, prompt or URL. The token
  file is readable by the workers' account, since the adapter runs as it;
  what is forbidden is copying what it holds anywhere. The key is read by
  the minter and by the registration that writes it, both as the minter's
  account, and by nothing else.
- The owner's login used by the factory, for anything, at any step. A
  missing token is an error, never a fall back to the `gh` login a person
  keeps for themselves.
- Anything reaching another person's project. The operator files every
  issue, pull request and comment in someone else's repository by hand.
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
  `/var/mnt/scratch/github-adapter/plan/`. The trial ran with the
  fine-grained token of the first design; what the adapter reads of GitHub
  through the App is measured again by the App's trial (Parts, in order).
- **What GitHub's documentation says of Apps, read on 2026-11-18.** Each
  page is listed under Inputs. An installation access token "will expire
  after 1 hour"; it is made by `POST /app/installations/{id}/access_tokens`
  with a JWT signed by the App's private key with RS256, whose expiry "must
  be no more than 10 minutes into the future"; it may be narrowed when it is
  made to named repositories and to fewer permissions, and "cannot be granted
  access to repositories that the installation was not granted access to".
  GitHub began minting such tokens in a new form, `ghs_APPID_JWT`, on
  2026-04-27, so a token's length is not fixed. GitHub calls the private key
  "the single most valuable secret for a GitHub App" and advises a store
  where it can sign and never be read; an App may have up to 25 keys, for
  rotation. Git over HTTPS takes the token "as the HTTP password". Every REST
  call this adapter makes works with an installation token, with the
  permission each page names: getting a repository and a user's permission
  on it (metadata), creating, reading, updating and listing pull requests
  (pull requests), merging one and deleting a reference (contents), creating
  and listing comments on it (issues or pull requests), listing Actions runs
  and workflows (actions), listing a commit's statuses (commit statuses),
  getting a user (none), and creating a repository for the account
  (repository creation). Getting the authenticated user, `GET user`, does
  not work with an installation token. Listing a reference's check runs
  works with an App's tokens and not with a fine-grained personal one. An
  owner installs an App on "All repositories" or "Only select repositories",
  and an App "will always have at least read-only access to all public
  repositories on GitHub". "Pull request authors cannot approve their own
  pull requests." A required approving review comes "from people with write
  permissions in the repository or from a designated code owner"; the pages
  do not say whether an App's approval counts, which does not matter here,
  since the App is the author of every pull request it opens. `gh` takes
  `GH_TOKEN` "over previously stored credentials".
- **Babbie has `gh` 2.102.0.** The operator created a fine-grained token on
  2026-11-11 and weforge-infra placed it as a secret; this revision retires
  it (The credential and its boundary).
- **The identity.** weforge-commons' ADR 0033, proposed beside this
  revision, records the operator's decision of 2026-11-18: on every forge
  the factory signs as itself and its owner as themselves, and on GitHub the
  factory is a GitHub App its owner registers and installs, acting with
  short-lived tokens from the App's key and never with the owner's login. It
  supersedes ADR 0022, which had the factory work as the person's account,
  and amends ADR 0019, whose factory worked with the person's keys. On
  Radicle it is ADR 0015's reading already: a worker on Babbie runs as Babbie
  with Babbie's keys.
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
review on the patch. On GitHub the App is the author of every pull request
it opens, and GitHub does not let a pull request's author approve it. *An
approval through a second identity* would look like independence and prove
none, since whoever holds one key on the machine holds both. *A comment on
the pull request, in a fixed form that says what the review is*: chosen,
with the same sentence in a Radicle review's message. The factory's reviews
are real: a separate session, a fresh context, often another model. What
the factory's own identity cannot show is that a second party looked, so the
record claims no more than it shows. The owner, who is not the author, can
approve or request changes, and a repository's rule that needs an approval
is met by theirs.

**Where the App's key is held.** *The adapter mints a token on every call
from the key*: no service and no state, but every session reads the key,
which is a credential to every repository of the installation and does not
expire. *A signing service the adapter asks for each JWT*: the key is
unreadable, but any session that can reach the service mints tokens without
limit, so it bounds nothing more. *A minter apart from the sessions, which
alone reads the key and leaves a token for them*: chosen. A session that
goes wrong in the ordinary way then holds at most an hour of the App's
reach, narrowed to the contract's permissions. The minter's account keeps
the key from the workers' account once they hold no root, which is a gate
of the release the operator decided on 2026-11-18, on Babbie and in the
product; until it lands, a session that escalates by sudo can read the key.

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
argument, and `state` gains one field. Two verbs are added for reviews, and
one, `create-repository`, by the revision of 2026-11-18. An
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
  by a separate session of the factory, and not a second person's approval
  (weforge-commons' ADR 0023, as ADR 0033 amends it).
- **`reviews <id>`** returns the recorded reviews: each one's verdict, head,
  fingerprint and author, and whether it counts. A review counts when its
  author is the running identity or someone with authority over the
  repository: a delegate on Radicle, and on GitHub an account to which
  GitHub's reading of permissions gives write access or more
  (`collaborators/{user}/permission`, which needs only the App's metadata
  read, and answers `none` for an account with no access). On GitHub the
  running identity is the App's bot, by the login the factory's settings
  hold, since an installation token cannot ask `GET user` who it is. The
  association GitHub prints beside a comment is not used: it calls an
  invited reader a collaborator, and on a public repository anyone may post
  a comment that carries the fixed part. A Radicle review recorded before
  this change has no fingerprint and
  is reported without one.
- **`create-repository <name> --private|--public [--description-file
  <file>]`**, given `--forge github` and no `--repo`, since the repository
  does not exist yet, creates a repository in the owner's account through
  the App, as the operator requires that the agents can. Its visibility has
  no default: one of the two flags is required. It answers `{"repository":
  "<owner>/<name>", "url": "https://github.com/<owner>/<name>.git"}`, and
  refuses `exists` when the account already holds the name. GitHub grants
  the App access to a repository it creates, so the factory can work there
  at once. On Radicle it is an error that says the verb is GitHub's.

`delete` withdraws a proposal the project has decided against. `push-ref`
publishes one ref, with a lease for a ref that must be replaced; it refuses a
lease on a branch, as today. It serves the planning store's
`refs/dolt/data`, a hand's own branch and a delivery's tag.

### The GitHub adapter

The adapter drives two programs, `gh` and `git`, and uses `gh` in two ways
only: its plain API command, for GitHub's documented REST calls, and its
credential helper, for git over HTTPS. It uses none of `gh`'s pull-request
commands, which this adapter does not need and the trial of the first
design could not read with its token.

**The repository.** The remote `origin` of the checkout names it. A remote
that does not point at github.com is an error that says so. The adapter
pushes and fetches at the HTTPS address it derives from that remote, whatever
form the remote's own URL has, so that every write is made with the App's
token and none with an SSH key that reaches further than the token does. Every git
command of the adapter that reaches GitHub clears the credential helpers the
machine has configured, with `-c credential.helper=`, names `gh`'s as the
only one, `-c 'credential.helper=!gh auth git-credential'`, and forbids git to
prompt. The empty helper clears one configured for `https://github.com`
itself as well as a general one. The helper is not the only way a person's
configuration could carry a call to another credential: a global
`url.<base>.insteadOf` rule, common where a person pushes over SSH, would
turn the HTTPS address into an SSH one signed with the person's own key, and
`http.<url>.extraHeader` or an askpass program could supply another
credential. So every git command of the adapter that reaches GitHub also
runs with the person's global and the system's git configuration left
unread (`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`), with only
HTTPS allowed (`-c protocol.allow=never -c protocol.https.allow=always`), and
with `GIT_ASKPASS`, `SSH_ASKPASS`, `GIT_CONFIG_PARAMETERS` and
`GIT_CONFIG_COUNT` removed from its environment. A rewrite to SSH then
fails, and never succeeds as the person. Git then authenticates through `gh` or
fails at once: it never uses a broader credential that another helper holds,
and never waits at a terminal no one is at.

**The environment.** The gate that runs the merged check replaces `HOME` and
strips the login `PATH`. The Radicle adapter already restores both for its
children, and the GitHub adapter does the same, through the same code, so
that `gh` is found on the restored `PATH` (on Babbie,
`/run/current-system/sw/bin`). It then gives each child the App's token as
`GH_TOKEN`, which `gh` takes over any stored login, and a `GH_CONFIG_DIR`
of the factory's own, so that neither `gh` nor git through `gh`'s helper
reads or writes the login a person keeps for themselves (The credential and
its boundary).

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
- `create-repository` is `POST user/repos` with the name, `private` and the
  description, which an installation token may call with the repository
  creation permission; a 422 whose message says the name exists is the
  refusal `exists`.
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

The factory acts on GitHub as itself: a GitHub App its owner registers from
the pack's manifest and installs on the repositories they choose
(weforge-commons' ADR 0033). It acts with an installation token of at most
an hour, and never with the owner's login. A person's own `gh` login is
theirs, and the factory never reads it.

**The App's permissions** are those the contract's REST calls need, each as
GitHub's page for the call names it, and repository creation: read and write
on contents (pushing, merging, deleting a branch), pull requests, issues (a
comment on a pull request) and workflows (a delivered change may touch
`.github/workflows`); read on Actions, commit statuses, checks and metadata;
and repository creation, since the operator requires that the agents can
create repositories. It holds no administration. No verb of the contract
needs it, and with it any unattended session could delete or transfer a
repository, or make a private one public. Actions is read-only for the same
reason: reading a commit's runs is all `ci` does, and re-running or
cancelling a run is a power no part of the factory could use, since nothing
reaches GitHub but the contract. The cost of repository creation, taken: an
unattended session can create a repository in the owner's account, a public
one included; it cannot delete or change one that exists.

**The factory's settings for GitHub** are the install's, not a city's, since
one App serves every city an account holds: the App's client ID, its
installation's ID, its slug, its bot's login (`<slug>[bot]`) and the bot's
user ID, the owner's account ID and login, the path of the key, the path of the token file
and the factory's directory for `gh`'s configuration. None of it is a
secret. The registration command writes all of it (Registering and
installing the App). Every program that reads it finds it by a path that
holds wherever it runs, since the gate that runs the merged check replaces
`HOME` and strips the environment: first the machine's
`/etc/weforge/github.toml`, which a box and Babbie declare, then
`.config/weforge/github.toml` under the home that the account's passwd entry
names, not under `HOME` as the gate leaves it.

**The minter**, `weforge-github-token`, a program of the pack, is the one
reader of the App's key. It signs a JWT with RS256 whose `iat` is 60 seconds
in the past and whose expiry is nine minutes ahead, as GitHub's page
advises, asks for an installation token narrowed to the App's permissions
above, and writes the token and its expiry to the token file, replacing it
whole, readable by the workers' account and not writable by it. A timer runs
it every 30 minutes and once at start, so a token in the file always has at
least half an hour left. Neither the key, the JWT nor the token is ever an
argument, a log line or printed. On a machine where the factory runs day and
In every form of the factory the minter runs under an account of its own,
and the key is not readable by the workers' account: on Babbie and the box
weforge-infra and the box's definition declare it, and a light install,
which creates an account for the factory at install, creates the minter's
beside it. What makes the key unreadable is the release's gate that the
workers hold no root; until it lands, a session that escalates can read it,
which the README says. How it signs, by a crate or by the host's
`openssl`, is the builder's, within ADR 0014.

**The token in the adapter.** For each verb the adapter reads the token
file, and gives the token to `gh` as `GH_TOKEN`, with a `GH_CONFIG_DIR` of
the factory's own (The environment). A token file that is missing,
unreadable or past its expiry is an error that names the minter, and the
adapter never falls back to a stored login. The token is never put on a
command line, in a log, or in any record or message; the path of the file is
no secret.

**The boundary is the installation.** The factory writes only to the
repositories its owner installed the App on. The owner installs it on "Only
select repositories", those they bring to the factory, and adds a repository
in the App's settings when a new project joins. A refusal GitHub gives a
call because the repository is outside the installation is the contract's
refusal `not-installed`, which names the repository and says the owner adds
it in the App's settings; the adapter tells it from other refusals by the
installation's list of repositories, `GET installation/repositories`, which
an installation token can read. A repository the App itself creates falls
inside its installation: "If the app creates any repositories, the app will
automatically be granted access to those repositories as well" (installing
your own GitHub App); the App's trial confirms it. The Method
states the boundary, in the forge skill and the README.

GitHub's documentation supports the boundary, and the claim is still tested
before it is relied on. With the App's token, a hand tries to open an issue,
comment, push and open a pull request on a repository that the operator's
account owns and the installation does not include, and every attempt must
be refused. The account could make each of those writes, so a refusal is
the App's and not the account's; and the same four writes on the scratch
repository, inside the installation, must succeed, so that a refusal is not
the token failing everywhere. The test records GitHub's answer to each
attempt. An attempt outside the installation that succeeds is a finding
that stops the App's trial, and the operator decides what follows. This
replaces the test of the first design in an organisation's repository.

The first design's test ran on 2026-11-12, with the fine-grained token, in
the operator's organisation `tesserine`, on `tesserine/commons`: the issue,
the comment and the pull request were each refused 403, and the push was
refused by the repository's archive, which refuses every account. It is kept
as that token's record.

**Commits.** In a project on GitHub the factory's commits name the App's bot
as author and committer, `<slug>[bot]` and its noreply address
`<bot id>+<slug>[bot]@users.noreply.github.com`, which GitHub links to the
App. A command of the pack, `gc weforge-method identity --repo <path>`,
writes them as `user.name` and `user.email` into the repository's own git
configuration when its project's file names GitHub, from the factory's
settings, and does nothing for a project on Radicle. A repository's
worktrees share its configuration, so every build's worktree and every
hand's takes them. The hand command runs it on the repository it is given;
the city's procedure for adding a rig runs it on the rig's checkout. The
owner's own commits, made from their own checkouts, keep the owner's name.
GitHub's page on signature verification says a commit is shown verified as
the bot's only when GitHub makes it for the App through the API with no
custom author; commits pushed with git are unsigned, as the factory's are
today. The App's trial reads whom GitHub names as author and committer of
the App's merges by each method. On GitHub the factory's commits therefore
stop counting toward the owner's own account activity, which the README
says. Babbie's commits on Radicle go on naming the operator's git identity
until a change of their own, filed as a finding.

**Babbie.** The operator registers Babbie's App, `pentaxis93-weforge`, and
installs it on the scratch repository. weforge-infra declares the minter's
user, its state directory, which holds the key that the registration wrote
there, its unit and timer, the token file and the factory's settings for
GitHub; it holds no copy of the key. A lost key is not restored from a copy:
the operator makes a new one in the App's settings, where GitHub allows up
to 25, and writes it in as the minter's user. `gh` stays among Babbie's
tools in pentaxis93-nix-config.

**What of part 2 is amended.** Part 2 merged with a fine-grained token,
placed by weforge-infra as the secret `github_factory_token`, owned by the
operator's account with mode 0400, with a check in `os/checks.nix`, a line
in the operations guide and an entry in its prerequisites, and with `gh`
among Babbie's tools. `gh` stays. The token's secret, its check and its
documents give way to the minter's declarations above, in the delivery's
task in weforge-infra. Once Babbie's App has passed its check there, the
operator revokes the token on GitHub and deletes it from where they keep it,
and removes the GitHub login stored in their account on Babbie, the account
the workers run as, because Babbie becomes the factory's machine and the
factory's path uses no credential of the owner's (their decision of
2026-11-18, about 06:32Z); these are their acts, put to them then; the secret is
removed in the same task. Nothing on Babbie changes before that task.

### Registering and installing the App

GitHub's manifest flow registers an App in three steps within an hour: a
browser posts the manifest to `https://github.com/settings/apps/new`; GitHub
redirects to the manifest's `redirect_url` with a one-time `code` and the
`state` it was sent; and `POST /app-manifests/{code}/conversions` returns
the App's IDs, slug, owner and private key. The App is then installed by its
owner on the repositories they choose.

**The manifest** is a file of the pack, so every adopter's App is the same
App. Its name is `<owner's login>-weforge`, which the owner may edit on
GitHub's page; GitHub allows 34 characters and a name unique on GitHub, and
says so on that page where the proposal does not fit. Its description says
it is the owner's WeForge factory, with WeForge's site as its `url`. It is
`public: false`, installable only on the account that registered it. It has
no webhook and no events: the factory reads the forge and needs none, and
GitHub's registration page allows an App used only for authentication to
have none. Its permissions are those above. Its `redirect_url` is the
factory machine's loopback.

**The page.** A browser must post the form, which a terminal cannot do, so
the form is a static page served by WeForge's site, weforge.build, the same
for every owner. It takes the manifest and the state from the link's
fragment, which a browser never sends to a server, and posts them to GitHub.

**The command**, `weforge-github-register`, a program of the pack, is run
once by the owner at a terminal on the machine the factory runs on. The flow
needs of the owner's device a browser and nothing more.

1. It makes a random state, builds the page's link with the manifest and the
   state in its fragment, prints the link and opens it where the machine has
   a browser, and listens on the loopback for the redirect.
2. The owner opens the link in any browser, a phone's included, checks the
   name and creates the App. On the factory's machine the command receives
   the redirect. On any other device the redirect fails to load and the
   browser's address bar shows it; the owner pastes that address into the
   terminal, where the command waits for either.
3. It refuses a state it did not make, exchanges the code at once, which
   spends it (whoever exchanges the code first receives the App's key, so
   the code is pasted only into the command's own prompt, and never into
   mail, a bead, a message or any store), and writes the key straight to
   where the minter reads it, mode 0400, never printing it. The answer also
   carries the App's client secret and webhook secret, which the factory
   has no use for; they are discarded unwritten and unprinted. The command
   compares the App GitHub created, its permissions, its events and its
   `redirect_url`, with the manifest it built, and refuses on any
   difference, telling the owner to delete that App: the page on WeForge's
   site is trusted to post the manifest unchanged, and this is the check
   that it did. It then writes the factory's settings for GitHub, the
   owner's account ID and login among them, read from the exchange's
   answer, so the owner never types them. A key already there is never replaced without the
   owner's word.
4. It prints the installation page, `https://github.com/apps/<slug>/installations/new`,
   waits until the owner has installed the App, by asking GitHub with the
   App's JWT, records the installation's ID, runs the minter once and prints
   the repositories the installation holds, so the owner sees what the
   factory can reach.

Where the factory runs under a minter's user of its own, the owner runs the
command as that user, so the key never rests where the workers' account can
read it. An owner who passes the hour runs the command again. It is not a
server: it answers one redirect and exits.

The release's install calls the command at its GitHub step for an owner
whose work is on GitHub; the install itself is another change's, and this
change gives it the command, the manifest and the page. The README gives the
owner's steps: run the command, open the link, confirm the name and create
the App, and install it on the chosen repositories.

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
the boundary: on GitHub the factory writes only to the repositories its App
is installed on, reads `not-installed` as the owner's to resolve, and in
anyone else's repository files no issue, pull request or comment.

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

A pull request opened by the factory's App, from a branch named for the
change, with the title and the description the final report or the hand
wrote; the commits as reshape left them, each naming the App's bot; the
project's Actions green; one comment by the App that records the factory's
review and says what it is; a merge by the repository's own method; the
branch removed. GitHub notifies the owner of it as of any other account's
pull request, and the owner may approve it. Nothing in it shows a pipeline's fingerprints where an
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

1. *weforge-commons, the records.* Done: ADRs 0021 to 0023, the
   configuration file's shape, the factory as the person's account on
   GitHub, and reviews through the contract. ADR 0033, proposed beside this
   revision on weforge-commons' branch `factory-identity`, supersedes ADR
   0022 and amends ADRs 0019, 0023 and 0031; it merges with this revision.
2. *The token and `gh` on Babbie.* Done on 2026-11-11, and amended by this
   revision: `gh` stays, and the token's secret gives way to the minter's
   declarations in part 5's task (The credential and its boundary).
3. *The trial, in the plan phase.* The planning hand created the private
   scratch repository `pentaxis93/weforge-adapter-trial` under the
   operator's account, with the token: a small Rust crate, an `AGENTS.md`
   with a `Checks:` line, one Actions workflow and the file that names
   GitHub. On it the hand measured what the documentation left open, and it
   ran the boundary test; this spec states what it found. The repository is
   left with `main` alone, for the drill.
   Two parts follow it before the build, both in the plan phase.
   - *Before the App's trial.* Two tasks in other repositories, ordered by
     the Mayor, neither changing how the city runs: in weforge-explorer, the
     registration page on weforge.build; in weforge-infra, the minter's user
     and its state directory on Babbie, holding no key yet, deployed by
     weforge-infra's procedure. Hands.
   - *The App's trial.* The operator
     registers Babbie's App, `pentaxis93-weforge`, from the manifest the plan
     writes as the pack's, by the site's page, and installs it on the scratch repository alone; the
     command does not exist yet, so the exchange is made by hand as the
     minter's user, writing the key into that user's state directory, where
     it stays. The exchange is the operator's alone, at a terminal on
     Babbie, by a recipe the plan gives that puts the code on no command
     line and prints neither the key nor the App's other secrets, and never
     through a session, whose transcript is a store, since whoever
     exchanges the code first receives the key. With a token minted by hand, the hand measures: `gh api`
     and git through `gh`'s helper with `GH_TOKEN` and a `GH_CONFIG_DIR` of
     the factory's; a pull request opened, commented on, given the review's
     record and merged by each method the repository allows, and whom GitHub
     names as author and committer of each merge; a commit pushed under the
     bot's name and noreply address, and how GitHub shows it; the bot's user
     ID; the installation's list of repositories and GitHub's answer to a call
     on a repository outside it; whether a repository the App creates falls
     inside the installation; and the boundary test, on a repository the
     operator names. The answers the adapter reads are captured for the
     doubles in place of the token's, and the spec is revised from any answer
     that contradicts it before the build. Its log is kept beside the first
     trial's.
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
     is one path;
   - the factory's settings for GitHub and the minter;
   - the registration command and the manifest.
5. *Delivery.* pentaxis93-nix-config takes the merged pack, and
   weforge-infra declares the minter's unit, its timer, the token file and
   the factory's settings for GitHub, checks that the App answers, removes
   the fine-grained token's secret, its check and its documents, and deploys;
   the operator then revokes the token on GitHub; then the city's pin moves. Hands and the Mayor, or publish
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
   repository that is gone and mails the Mayor about it. The App cannot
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
- the boundary test was run with the App's token and every write outside
  its installation was refused;
- the drill's pull requests were opened, reviewed and commented on by the
  App, their commits name its bot, and the operator approved one of them on
  GitHub;
- the fine-grained token is revoked and its secret removed;
- the test that there is one path passes in the pack, and the reading of the
  city's prompt and orders found none;
- no Radicle delivery changed: the pack's own part, a Radicle patch, merged
  through the same verbs it rewrote;
- the three records and ADR 0033 are on weforge-commons' `main`, the record is in this
  repository's series, the finding is closed on its merge, and the Hub's side
  of the file's shape is filed in the city's scope.

## Left to the builder

The trial could not settle one point:

- What GitHub answers when a rule withholds a merge. Making a rule needs
  administration, which neither the first trial's token nor the App
  carries, so the answer could not be measured. `merge` refuses it as `blocked` with GitHub's message, as it does
  every refusal of the merge call that is neither a moved head nor a
  conflict.

The builder also decides: the fixed part of a review's record and how
`reviews` recognises it; how the doubles reduce the GitHub answers the trial
captured; how the two adapters share the environment's restoration; the
patterns of the one-path test; and the names and numbers of the records.

## For the operator, waiting

These acts are the operator's, and the Mayor asks for each by door 3 with
`waits`: registering Babbie's App and installing it on the scratch
repository, for the App's trial; naming a repository of their account
outside the installation, for its boundary test; approving one of the
drill's pull requests on GitHub; revoking the fine-grained token once
Babbie's App has passed its check; and deleting the scratch repository once
the Mayor reports its evidence recorded and its rig removed. Nothing else in
this change needs a hand outside the city.

## The revision of 2026-11-18

The operator decided on 2026-11-18, at about 04:49Z, that on every forge the
factory signs as itself and the owner as themselves, and that on GitHub the
factory is a GitHub App of its own (weforge-commons' ADR 0033). This spec
had been approved with the factory working as the operator's account, and
the revision makes it the App's before the build. It was made in an envoy
brainstorm, the liaison in the user's chair, the liaison approving it
section by section and carrying to the operator what was theirs.

What the revision changed:

- Goals, Non-goals and Anti-goals: the App as the factory's identity, the
  installation as the boundary, the key and the token kept out of every
  session's text, no fall back to the owner's login; organisations'
  repositories out of scope; checks of other apps out of scope for a new
  reason.
- Constraints: GitHub's documentation of Apps, read on 2026-11-18; the
  identity of ADR 0033; the first trial marked as the token's.
- Approaches: where a review is recorded, for its new reason; where the
  App's key is held, new.
- The contract: the review's fixed sentence (ADR 0023 as amended); who
  counts on GitHub, by the bot's login from the settings.
- The GitHub adapter: the token given to `gh` as `GH_TOKEN` with a
  configuration directory of the factory's own.
- The credential and its boundary: rewritten whole; and Registering and
  installing the App, new.
- The callers and What a delivered change looks like: the boundary sentence
  and the App's pull request.
- Parts, Completion, Left to the builder and For the operator, waiting: the
  two parts before the App's trial and the trial; the build's two new
  tasks; delivery; the boundary test and the operator's acts.

Decided by the operator in the revision, on 2026-11-18:

- The install proposes the App's name `<owner's login>-weforge`, editable
  on GitHub's page, and Babbie's App is `pentaxis93-weforge` (about 05:58Z).
- The App holds repository creation, since the agents must be able to
  create repositories, which is the operator's own requirement (about
  05:58Z, confirmed about 06:06Z).

Settled with the liaison, for the operator's approval of the revision: the
principle recorded for every forge, with the light install's own Radicle
identity filed for the install's change; the factory's commits naming the
App's bot; the owner selecting the repositories; the minter apart from the
sessions; the key written straight into the minter's account and never
copied; the registration page on WeForge's site; and ADR 0022 superseded.

Decided by the operator during the revision, as a gate of the release: the
factory's workers hold no root, no passwordless sudo included, on Babbie
and in the product, and Babbie becomes the factory's machine. That gate is
what makes the key unreadable by the workers' account; until it lands, a
session that escalates can read it. A light install creates an account for
the factory at install, which the install's change records; this design
assumes it creates the minter's account beside it, so the key is held apart
in every form.

The revision's order: the finished revision of both specs, the plan and the
records goes to an outside review, by a session that did not make it; then,
with the review taken in, to the operator's approval through the liaison;
and only then does the Mayor merge this branch and weforge-commons' branch
`factory-identity` together.

An outside review of the finished revision, on 2026-11-18, by a session
that did not make it, found eleven problems, and the revision takes nine of
them: git's remote calls now read none of the person's configuration, so an
`insteadOf` rule cannot turn the App's push into one signed with the
person's key; the settings are found under the merged check's gate; a
command gives a repository the App's commit identity; the drill's checkout
is made with no credential but the App's; the registration writes every
setting, discards the App's other secrets and compares the App GitHub made
with its manifest; the trial's exchange of the code is the operator's
alone, at a terminal; the token file has a group of its own; the anti-goal
on tokens says what it forbids; and a repository the App creates is in its
installation, as GitHub's page says. Two went to the operator, and their answers are in: the
agents create a repository through a verb of the contract,
`create-repository`; and the GitHub login stored in the operator's account
on Babbie, the account the workers run as, is removed with the token's
revocation once Babbie's App has passed its check, because the operator
decided at about 06:32Z that Babbie becomes the factory's machine, and the
factory's path uses no credential of the owner's.

With owner-merge's outside review of the same day, the factory's settings
for GitHub hold the owner's account ID beside their login, since
owner-merge holds the owner by an ID that a rename does not change.

Filed by the revision, in the city's scope: reading check runs for `ci`;
Babbie's commits on Radicle naming the factory; and, for the change that
builds the release's install, the light install's own Radicle identity.

## Inputs

- weforge-commons' ADRs 0009, 0015, 0017, 0018, 0019 and 0020, and
  `CONTRIBUTING.md`; for the revision of 2026-11-18, ADRs 0022, 0023 and
  0031, and ADR 0033 as proposed.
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
- GitHub's documentation as read on 2026-11-18, for the revision, each page
  at `https://docs.github.com/en/` followed by its path:
  `apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app`,
  `.../authenticating-as-a-github-app-installation`,
  `.../generating-a-json-web-token-jwt-for-a-github-app` and
  `.../managing-private-keys-for-github-apps` (tokens, JWTs, keys, git over
  HTTPS); `apps/sharing-github-apps/registering-a-github-app-from-a-manifest`
  and `apps/creating-github-apps/registering-a-github-app/registering-a-github-app`
  (the manifest flow, names, webhooks); `apps/using-github-apps/installing-your-own-github-app`
  (all or select repositories); `apps/maintaining-github-apps/modifying-a-github-app-registration`
  (permission changes); `rest/authentication/permissions-required-for-github-apps`
  and each REST page's statement of the tokens it takes: `rest/repos/repos`,
  `rest/pulls/pulls`, `rest/pulls/reviews`, `rest/issues/comments`,
  `rest/collaborators/collaborators`, `rest/actions/workflow-runs`,
  `rest/actions/workflows`, `rest/commits/statuses`, `rest/checks/runs`,
  `rest/git/refs`, `rest/users/users`, `rest/apps/apps`,
  `rest/apps/installations`; `pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/approving-a-pull-request-with-required-reviews`,
  `repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches`
  and `.../managing-rulesets/available-rules-for-rulesets` (who may approve);
  `authentication/managing-commit-signature-verification/about-commit-signature-verification`
  (bots' commits); `subscriptions-and-notifications/get-started/configuring-notifications`;
  `rest/using-the-rest-api/rate-limits-for-the-rest-api`; and `gh`'s
  environment manual, `https://cli.github.com/manual/gh_help_environment`.
- The operator's decision of 2026-11-18 on the factory's identity, recorded
  on the feature's epic, and their answers in the revision's brainstorm,
  carried by the liaison.
- The finding filed under the change's label in the city's scope.
- The operator's words in this change's brainstorm, quoted above.
