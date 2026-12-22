# The GitHub adapter: one path to a project's forge, its proposals and its issues

Date: 2026-11-11

Slug: `github-adapter`

Home: weforge-method, the WeForge pack

Status: approved by the operator on 2026-11-11, after an outside review and one
round of changes; revised on 2026-11-12 from the plan's trial, and on
2026-11-18 for the factory's own identity on GitHub, approved and merged that
day (c462db4). Revised on 2026-12-22 for GitHub issues and for what the
repositories have become since: derived alone, on the pinch route, from the
Mayor's charge of that day, on Claude Opus 5.6. Reviewed that day by
`gpt-6.2-sol`, a model of another family, as the run's record shows it, and
revised to the review (The outside review). A second, narrow round followed the
same day. The liaison approved it that day at 0f22191d, with two points written
in since: what of part 4 the first job does not read follows it, and which pull
requests carry the review's comment. Amended later that day, after the operator
decided that Babbie goes away once their city runs on WeForge's hosting: Babbie
gets no App, and the main city gets its App on the machine it moves to.

The revision's sources were read on 2026-12-22 at weforge-method 5ed9f3c3,
with its open patches 001d8c7 (at b1f66c0) and 2f1661e (at dee7ad5);
weforge-commons 7f668a3, with its open branch `private-route` (at 19a1d07);
the city's plan and spec of `first-job-clear`; the first trial's record; and
GitHub's documentation of that day. The method is
`skills/derivation/SKILL.md` at 5ed9f3c3. Claims these do not establish are
marked [unverified] and gathered near the end.

## Intent

A WeForge project lives on one forge, GitHub or Radicle, and the factory
delivers its work there. weforge-commons' ADR 0020 decided it on 2026-11-11:
the factory reaches a project's forge through the pack's forge contract, the
program `weforge-forge`, and each forge is an adapter behind it. Today the
contract has one adapter, Radicle's.

The contract is also not yet the only path. The dispatched loop goes through
it: publish's steps, the merged check, the close, the pin, the bridge, the
stacked worktree and the hand command all call `weforge-forge`. The hands
do not, in part. The `radicle` skill still opens a patch, merges one and
records a review with `rad` and `git push`, and `ship` follows it. A
project's issues are outside the contract altogether: the skill reads,
marks, answers and closes them with `rad issue`, so a project on GitHub has
no way to have its issues worked at all. The operator, on 2026-11-11:
"Everything should use the same adapter. We should not have multiple paths
wandering hither and thither through all the different parts of our app."

This change adds the GitHub adapter and brings every path through the
contract, a project's issues with its proposals. The change loop stays one
loop: a session proposes, reviews, merges, takes up an issue and closes it
with the same commands on either forge, and what differs between the forges is
inside the adapter. Its standard is the operator's, given in this change's
brainstorm, and it is the same on both forges: a delivered change should look
like one "filed by an expert developer who understands the conventions of the
environment and really invests her work with a lot of tender, loving care."
On GitHub that means a pull request with a true title and description, commits
shaped by reshape, the project's checks green, a merge made the way the
repository itself is set up to merge, and an issue that says it was taken up,
is named by the pull request that answers it, and closes when that merges.

The first use is near. A private city on WeForge's hosting is to take one
change to a merged pull request in one of the operator's own GitHub
repositories, and it waits on this change. So the design says which of its
parts that first job needs and which can follow it.

## Decided and proposed

### Decided by the operator before this revision

1. **One path to a project's forge** (2026-11-11, weforge-commons' ADR 0020):
   the project names its forge, and every caller reaches it through the
   contract. Reason, in their words, in the Intent above.
2. **The merge is the repository's own** (2026-11-11): on GitHub a merge
   goes through the pull request, by a method the repository allows. "The same
   tree under a new ID is fine."
3. **The factory signs as itself** (2026-11-18, about 04:49Z; ADR 0033): on
   GitHub the factory is an App its owner registers and installs on the
   repositories they choose, acting with short-lived tokens and never with the
   owner's login. Reason: one principle on both forges. ADR 0041 has since
   given a person's own factory that person's key on Radicle; on GitHub the App
   stands. The decision also lets GitHub notify the owner, makes the owner on a
   proposal simply the human account, and keeps the owner's credentials from
   the workers.
4. **The App's name** (2026-11-18, about 05:58Z): the install proposes
   `<owner's login>-weforge`, editable on GitHub's page, and Babbie's App is
   `pentaxis93-weforge`.
5. **The factory's agents can create repositories** (2026-11-18, about 05:58Z,
   confirmed about 06:06Z), so the App holds repository creation, and the
   contract has a verb for it. A requirement of the operator's own.
6. **No login of the owner's on Babbie** (2026-11-18, about 06:32Z): with the
   first design's token revoked, the GitHub login stored in the account the
   workers run as is removed too. Reason: Babbie becomes the factory's machine,
   and the factory's path uses no credential of the owner's.
7. **Issues with pull requests** (2026-11-20, about 01:04Z): when the factory
   ships GitHub support, it ships support for GitHub issues with it, and not
   for pull requests alone. No reason was given beyond the observation that
   issues were never looked at in this design.
8. **The App waits for a safer Babbie** (2026-11-18): it is not registered on
   Babbie until the change `factory-machine` has taken from the workers there
   the three ways they could become administrator, unless the operator
   knowingly chooses otherwise. Reason: until then a session that escalates
   could read the App's key.
9. **GitHub support came after the factory release** (2026-11-20, about
   03:32Z), first in the next one, because it was new machinery and the city
   proved itself on Radicle every day. The liaison read a condition in it: the
   factory ships on GitHub every day itself before it ships GitHub to others.
   The order was replaced on 2026-12-21, when the private city became the next
   milestone and this change went before it; the condition still says what the
   first job is for.
10. **One factory, not two** (2026-12-21): the operator called it very
   important, as the condition on this design when it went onto the route to
   the private city. The factory does not grow a second change loop for a
   second forge; how the design keeps that is the design's own.
11. **Where each adapter builds** (2026-12-21; `private-route`'s ADR 0045,
   proposed): the GitHub adapter to personal repositories on GitHub, public or
   private, under each factory's own policy; the Radicle adapter to the WeForge
   ecosystem alone.
12. **The city costs the operator less**, in their time, attention and money
    (2026-12-21), before anything else next quarter. A design therefore says
    what it does to both.

What "support for issues" means was read by the liaison, in the task that
charges this revision, as parity with what the factory does with Radicle's
issues today: read an issue as the source of work; name it in the proposal;
mark it taken up; on the merge, say so on it and close it as completed; close
it as not planned when it is answered without a change; close the epic's own
issues at the epic's close; open a request in another repository the owner
owns, after checking for one that already asks; and recover after an
interruption. It is the liaison's reading and not the operator's, and this
design takes it as its measure.

### Decided by the operator in this session

None: no one was in the chair. Every question that would have been the
operator's is marked in Answered from silence.

### Proposed by this revision

- **Issues are verbs of the contract, on both forges**: `issues`, `issue`,
  `open-issue`, `take-up-issue` and `close-issue`, and an argument of
  `propose` that names the issues it resolves. Each verb is an act of the
  loop, not a forge's primitive, and writes the act's fixed words itself, so a
  session runs one command where it runs two or three today, and runs the same
  command again after an interruption.
- **The mark of a taken-up issue is each forge's own**: on Radicle the slug's
  label and the comment, as today; on GitHub the comment alone.
- **The adapter serves the contract as it stands on `main` now**, thirteen
  verbs with `branches`, `delete-ref`, `comments` and the leases that came
  after this spec's approval, and names the few it leaves to owner-merge.
- **One place for the factory's settings for GitHub**, the running account's
  own file, with no fallback to the machine's; and a registration that resumes
  when it is run again. These take in what `first-job-clear` asks of this
  change.
- **An order that serves the first job**: what it needs is built first, on what
  the first trial and GitHub's documentation establish, and the App is first
  registered, tried and drilled on the private city's own machine. So nothing
  of the first job waits on Babbie, and this change asks the operator for no
  act before it. Issues, repository creation, Babbie's App and the rest of the
  drill follow, before GitHub support ships to anyone but the operator.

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
- A project's issues are worked through the same verbs on either forge, from
  reading one to closing it, with nothing the caller must know of the forge.
- A review is recorded and read back through the contract, and its record
  says what it is: the factory's own review, not a second person's approval.
- The planning store publishes to a GitHub project through `push-ref`, as it
  does to a Radicle one.
- On GitHub the factory acts as itself: a GitHub App its owner registers and
  installs on the repositories they choose, with tokens of at most an hour
  that no session can renew by itself, and never with its owner's login.
- The factory writes only to the repositories its App is installed on, and
  that boundary is tested, not assumed.
- The adapter's build waits for nothing the private city's first job does not
  need, and asks the operator for as few acts as the design allows.

## Anti-goals

- A second path. No skill, prompt, order, fragment or script of the pack or
  the city runs `rad`, `gh` or a `git` command that reaches a forge, except
  through `weforge-forge`. A caller that chooses between forges itself fails
  this change even if it works, and so does a text that teaches a step of the
  loop once for each forge.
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

**How issues are reached.** *The `radicle` skill beside a GitHub skill, each
teaching its forge's commands*: no program changes, but every session must
then know which forge it is on, the test that there is one path would need an
exception for each forge, and the two texts drift into two loops, which the
operator's condition forbids. *Primitives in the contract* (read, comment,
label, set the state): one path, but the loop's words and their order stay in
prompts, and each session spends a turn on each write and works out for itself
what an interrupted one left. *The loop's acts in the contract*: chosen. The
fixed words, their order and the recovery are written once, in the program;
the forge's own ways stay inside its adapter; and a caller's text is the same
line on both. The cost is five verbs to keep on two adapters, and a session
that wants some other act on an issue finds no verb for it.

**How a taken-up issue is marked on GitHub.** *The slug as a label, as on
Radicle*: the same mark on both forges, but a label on GitHub is an entry in
the repository's own curated list, so each change would leave one there for
good, which nobody who knows the place would do. *The comment alone*: chosen.
The comment tells the reporter and the next session what the label tells
them; the pull request's branch and title carry the slug; and the way from a
change to its issues is the bead's external reference, which is in the store on
both forges.

**When issues are built.** *Before the first job, in the one chain*: GitHub
support is whole at its first use, but the first job waits for work it does
not use. *After it, in a part of its own*: chosen. The operator's decision
binds the shipping of GitHub support, and the private city's first job is the
operator's own use, which is how the support is proven before it ships. The
part is planned now, its answers are measured in the same trial, and
support ships to no one else without it.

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

**Where the App is first tried.** *On Babbie, before the build*, as approved:
the adapter is built on answers the App itself gave, but the operator's
condition on Babbie is not met, `factory-machine` now stands behind the
private city, and the operator would register one App for the trial and
another for the city. *On Babbie at once, by the operator's leave*: the key
would reach the scratch repository alone, but it is a waiver of their own
condition, and still a second registration. *On the private city's machine,
after the build*: chosen. Its workers hold no administrator's right from the
first day, the registration is the finished command's, and the one App serves
the trial, the drill and the first job. The cost is that the adapter is
built on the first trial's answers and GitHub's documentation, so an answer
that differs for the App is found after the build and mended before the first
job. What can differ is small, since the calls are the same and the pages say
each takes an installation's token.

**Where the GitHub lifecycle is proven.** *On the operator's chosen
repository*: real work, but a fault would be found in it. *On a private
scratch repository, which the operator deletes when the drill is done*:
chosen, as approved. It is a rig of the private city while the drill runs.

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

1. *The record.* Done: weforge-commons' ADR 0021 gives the whole shape and
   names `[forge] seed` as the old spelling of `[hub] seed`.
2. *This change.* `weforge-forge` reads `[forge] name`. A file without it,
   and a project without the file, mean Radicle, so no existing file changes.
   No file holds both meanings at once: a project on GitHub names no seed,
   and WeForge's own repositories name no forge.
3. *The Hub's side, a change of its own.* `weforge hub add`, which takes the
   place of `weforge init`, writes `[hub] seed`; the seed's services and Docket
   read it and accept the old spelling for a time; the registered repositories'
   files are rewritten and gain `[forge] name = "radicle"` in the same edit;
   the site's guide and CONTRIBUTING follow. It is filed, and this change does
   not wait for it. When it is done every project names its forge outright, and
   the rule that a missing name means Radicle can retire.

`weforge-forge` reads the file at the top of the working tree that `--repo`
names, as that tree holds it: committed or not, and whatever commit the tree
is at. It reads no ref, since it would need the forge to fetch one. A rig's
checkout does not follow its default branch, so the file must be in that
checkout before the factory works there; a project's forge changes only by a
migration, which brings its own procedure. The scratch repository is created
with the file committed. A file that is not valid TOML, or a name that is
neither `github` nor `radicle`, is an error, never a default.

`--forge <name>` remains as the explicit override for tests and for a checkout
whose file is not written yet. The `WEFORGE_FORGE` environment variable, which
the program reads today, is removed, since a variable set somewhere in a
session's environment would silently overrule the project's own word.
`WEFORGE_FORGE_CMD` is unchanged: it names the executable that the bridge and
the merged check run in place of `weforge-forge`, and it is for tests.

### The contract

The contract has thirteen verbs: `default-branch`, `state`, `propose`, `merge`,
`delete`, `push-ref`, `delete-ref`, `branches`, `comments`, `comment`, `review`
and `reviews`, which the Radicle adapter on `main` serves, and
`create-repository`, which weforge-commons' ADR 0033 decided and no adapter
serves yet. They keep their meaning, and on GitHub each answers with the fields
its Radicle answer has, since programs read them: `propose` an `id` that is
text and a `revision` that is the submitted head, `merge` a `merged_commit` and
`announced`, `state --fetch` the ref in `fetched`, `branches` the list
`{"branches": [{"name", "head"}]}`, a leased `push-ref` what it `replaced`, and
a stale lease what is `held`. This change gives `propose`, `state` and `merge`
arguments or fields, and adds five verbs for issues. An identifier is opaque to
every caller: a Radicle patch's is its 40-character ID, a pull request's is its
number, and an issue's is likewise its forge's own.

A rule that is the factory's and not the forge's, such as whether this city's
settings let the factory merge at all, is read in the contract's shared part,
before either adapter, so that it is written once.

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
- **`propose --id`** keeps the rule it has on `main`: a head that descends
  from the proposal's present head is pushed as it is, any other only with
  `--lease` naming that present head, and otherwise the verb refuses
  `proposal-moved` with the head it found. So a commit the owner pushed to the
  proposal is never replaced unseen, on either forge.
- **`state`** reports `base` beside `head`: the commit of the default branch
  that the proposal is built on. On Radicle it is the base the patch's current
  revision records; on GitHub it is the merge base of the pull request's head
  and the default branch as fetched, and once merged, with the first parent of
  the merge's commit, so that a merge does not change the answer. `ship` takes
  its range from it, and `merge` reads from it whether the target has moved. It
  also reports `title` and `description`, which a session needs to publish a
  revision without losing them and which only the forge's own command shows
  today; on Radicle the description is the last edit of the first revision's.
  Its `--fetch` keeps its meaning on GitHub, and there the answer names the
  proposal's `branch` as well. The merged check and the close read the fields
  they read before.
- **`state`** takes `--wait[=<duration>]`, 300 seconds when no duration is
  given. With it the verb returns when `ci` is no longer `pending` or the
  duration has passed, and reports what it then finds. On Radicle `ci` is
  `none` and the verb returns at once. The default covers the settling time
  and the longest run the trial measured with room, and stays under the ten
  minutes a session's tool call is given; a project whose checks run longer
  passes a longer duration.
- **`merge`** refuses a proposal whose `ci` is `pending` or `fail`, with the
  reasons `ci-pending` and `ci-failed`, so that no caller merges over a red or
  unfinished check by forgetting to look. It refuses `target-moved` when the
  default branch has moved past the commit the proposal was built on, as it
  does today. It takes `--head <commit>`, the head the caller tested, and
  refuses `head-moved` where the proposal has another. Without it a head the
  owner pushes between the caller's reading and the merge would be merged
  untested, and found out only afterwards. Every caller of the pack passes it;
  it is optional so that today's are served.
- **`review <id> --head <commit> --verdict accept|reject --fingerprint <sha256>
  --body-file <file>`**, built on Radicle since, records a review of the
  proposal at that head. It refuses `head-moved` when the proposal's head is
  another commit. The adapter writes the record's fixed part: the verdict, the
  head, the fingerprint, and the sentence that this is the factory's own
  review, made by a separate session of the factory, and not a second person's
  approval (weforge-commons' ADR 0023, as ADR 0033 amends it).
- **`reviews <id>`** returns the recorded reviews: each one's verdict, head,
  fingerprint and author, and whether it counts. A review counts when its
  author is the running identity or someone with authority over the repository:
  a delegate on Radicle, and on GitHub an account to which GitHub's reading of
  permissions gives write access or more (`collaborators/{user}/permission`,
  which needs only the App's metadata read, and answers `none` for an account
  with no access). On GitHub the running identity is the App's bot, by the
  login the factory's settings hold, since an installation token cannot ask
  `GET user` who it is. The association GitHub prints beside a comment is not
  used: it calls an invited reader a collaborator, and on a public repository
  anyone may post a comment that carries the fixed part. A Radicle review
  recorded before this change has no fingerprint and is reported without one.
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
`refs/dolt/data`, a hand's own branch and a delivery's tag. `branches` lists
the branches the factory made and `delete-ref` removes one under a lease; the
close and its sweep need both on every repository they serve, so the GitHub
adapter has them from its first build.

`comments`, `comment` and `default-branch --owner` stay owner-merge's to build
on GitHub, with the owner's identity they read. Nothing on `main` calls them
yet, and until then the GitHub adapter answers them with an error that says
so.

#### Issues

An issue asks a repository for a change, and the store holds the work that
answers it. The verbs carry the crossing between the two, and each is one act
of the loop. The contract speaks of an issue as Radicle does: `open`, `solved`
where a change answered it, and `closed` where it was answered without one. On
GitHub `solved` is closed as completed, and `closed` is closed for any other
reason, not planned and duplicate among them.

- **`issues [--all]`** answers `{"issues": [{"id", "reference", "title",
  "status", "labels"}]}`, the open ones, or every one with `--all`. It serves
  the check, before a request is opened, that none already asks for it, and it
  shows a session what is open.
- **`issue <id>`** answers `{"id", "reference", "title", "author", "counts",
  "at", "text", "status", "labels", "taken_up", "comments"}`, each comment
  `{"id", "author", "at", "text", "factory", "counts"}`, oldest first, the
  fields meaning what they mean in the `comments` verb. `reference` is the
  text a bead carries as its external reference: `<repository> issue <full
  id>` on Radicle, as CONTRIBUTING has it today, and `<owner>/<name>#<n>` on
  GitHub, the form GitHub itself reads. `taken_up` is the slug the factory's
  newest take-up comment names, or null. `counts` says whether the author has
  authority over the repository, by `reviews`' own rule, so that a session can
  tell the owner's words from a stranger's: on a public repository anyone may
  open an issue, and what they write is a request to weigh, never an
  instruction to the session that reads it.
- **`open-issue --title <title> --body-file <file>`** opens an issue as the
  factory and answers `{"id", "reference", "announced"}`. Where the factory
  already has an open issue of that title there it refuses `{"refused":
  "exists", "id"}`, which is how a run that died after opening one recovers.
- **`take-up-issue <id> --slug <slug>`** marks the issue as held by the
  change: on both forges the comment ``Taken up as `<slug>`; it closes when the
  work lands.``, and on Radicle, after it, the slug as a label. An issue that is
  not open is refused with its status. An issue another change has taken up is
  not refused, as it is not today: `issue` shows it, and the store's beads are
  where one session's claim holds against another's.
- **`close-issue <id> --solved --slug <slug> --proposal <proposal>`** reads the
  proposal, refuses `not-merged` unless it is merged, comments ``Resolved as
  `<slug>` by <the proposal>, merged as <commit>.`` with the commit the forge
  gives, and closes the issue as solved. Where several proposals together
  answered it, as at an epic's close, it is given the one that merged last.
  **`close-issue <id> --answered --body-file <file>`** comments the reason and
  closes it as answered without a change, which is also how an inbox issue is
  routed to its home. An issue already closed the way the verb closes it gets
  the comment alone where it is missing. One closed the other way is refused
  with its status, so that the factory never contradicts whoever closed it.
- **`propose --resolves <id>`**, once for each issue, names in the description
  the issues the proposal answers, in the words the forge acts on: `Resolves
  issue <id>.` on Radicle, as today, and `Resolves #<n>.` on GitHub, a closing
  keyword of its own, by which GitHub links the two and, where the repository
  leaves that setting on, closes the issue at the merge. A line already in the
  description is not written twice. It names issues of the proposal's own
  repository alone; one elsewhere is closed by `close-issue --in`, so that no
  merge writes where nothing was checked. `state` gains `resolves`, the issues
  so named, so that whoever confirms the merge closes them without reading the
  description's prose.

Each write is made only where it is missing: the verb reads the issue first,
and a comment of exactly these words by the factory, or a label already there,
is not written again; and it announces on Radicle each time it runs. So
recovery after an interruption is to run the same command again. Two limits
are accepted. Two sessions running the same verb at the same moment can each
write the comment. And `open-issue` knows its own earlier issue only by its
title and only while it is open, so a session reads `issues --all` first, as
it does today.

Every issue verb takes `--in <repository>` for another repository on the same
forge, a RID or `<owner>/<name>`, for a request to it and for reading whether
that request is solved. The proposal `close-issue` names is always
`--repo`'s, and the comment then names it in the form that reaches across
repositories. On GitHub every write to an issue first asks whether the App's
installation holds the repository, and refuses `not-installed` before
anything is written where it does not, so that a request never reaches another
person's project. It is asked first, and not left to GitHub's refusal, since
GitHub says of a public repository that anyone who can read it can open an
issue there. A
repository whose issues are turned off refuses `issues-off`.

### The GitHub adapter

The adapter drives two programs, `gh` and `git`, and uses `gh` in two ways
only: its plain API command, for GitHub's documented REST calls, and its
credential helper, for git over HTTPS. It uses none of `gh`'s pull-request
commands, which this adapter does not need and the trial of the first
design could not read with its token.

**The repository.** The remote `origin` of the checkout names it. A remote that
does not point at github.com is an error that says so. The adapter pushes and
fetches at the HTTPS address it derives from that remote, whatever form the
remote's own URL has, so that every write is made with the App's token and none
with an SSH key that reaches further than the token does. Every git command of
the adapter that reaches GitHub clears the credential helpers the machine has
configured, with `-c credential.helper=`, names `gh`'s as the only one, `-c
'credential.helper=!gh auth git-credential'`, and forbids git to prompt. The
empty helper clears one configured for `https://github.com` itself as well as a
general one. The helper is not the only way a person's configuration could
carry a call to another credential: a global `url.<base>.insteadOf` rule,
common where a person pushes over SSH, would turn the HTTPS address into an SSH
one signed with the person's own key, and `http.<url>.extraHeader` or an
askpass program could supply another credential. So every git command of the
adapter that reaches GitHub also runs with the person's global and the system's
git configuration left unread (`GIT_CONFIG_GLOBAL=/dev/null`,
`GIT_CONFIG_NOSYSTEM=1`), with only HTTPS allowed (`-c protocol.allow=never -c
protocol.https.allow=always`), and with `GIT_ASKPASS`, `SSH_ASKPASS`,
`GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT` removed from its environment. A
rewrite to SSH then fails, and never succeeds as the person. The checkout's own
configuration is read all the same, so before a remote call the adapter looks
there for a `url`, `http`, `credential` or `core.askPass` setting and stops
with an error that names the setting where it finds one. Git then authenticates
through `gh` or fails at once: it never uses a broader credential that another
helper holds, and never waits at a terminal no one is at.

**The environment.** The gate that runs the merged check replaces `HOME` and
strips the login `PATH`. The Radicle adapter already restores both for its
children, and the GitHub adapter does the same, through the same code, so that
`gh` is found on the restored `PATH` (on Babbie, `/run/current-system/sw/bin`).
It then gives each child the App's token as `GH_TOKEN`, which `gh` takes over
any stored login, and a `GH_CONFIG_DIR` of the factory's own, so that neither
`gh` nor git through `gh`'s helper reads or writes the login a person keeps for
themselves (The credential and its boundary), and removes every other variable
by which `gh` takes a token.

**Each verb.**

- `default-branch` asks GitHub for the repository's default branch, fetches
  it into `refs/weforge/default-branch/<branch>` and reports the branch and
  its head, as the Radicle adapter does.
- `propose` checks that the base commit is on the default branch, pushes the
  head to the named branch and opens a pull request from it to the default
  branch. With `--id` it updates that pull request: it pushes the new head to
  the pull request's branch by the contract's rule, git's own lease on the
  present head added where history was rewritten, and replaces the title and
  description. The title and the description are written first and the push
  comes last, so that a pull request found at the new head was updated whole,
  which publish's recovery assumes. The lease is checked before either, so only
  a head that moves in that moment leaves a new description on the old head,
  and the next update mends it. A description the owner has edited since is
  theirs and does not stop a recovery.

  The branch named for the change is the change's own, and a hand may have
  pushed it before reshape rewrote its history. So when the branch already
  exists on GitHub, `propose` pushes to it only where its tip is the factory's
  own earlier push, a commit the local repository holds and the factory's bot
  committed, or is a commit of the default branch; and where the new head does
  not descend from that tip, under a lease on it. Any other tip is someone
  else's work, and the verb refuses `branch-taken`. All this is read before
  anything is pushed. When an open pull request already comes from the branch
  and no `--id` was given, `propose` returns that pull request if its head is
  the head proposed, which is how a run that died after opening it recovers,
  and otherwise refuses `proposal-exists` and names it.
- `state` maps a pull request that is open, draft included, to `open`, a
  merged one to `merged` with GitHub's merge commit, and one closed without
  merging to `archived`. It reports `merged_commit` for a merged pull request
  alone: while one is open, GitHub's field of that name holds a test merge,
  which the adapter never reports. `head` is the pull request's head
  commit, which stays the tested commit after a rebase and after a merge
  commit alike, so the merged check holds as written. A pull request merged
  or closed on GitHub by a person reads the same way, and publish's recovery
  already handles both. The head is fetched from `refs/pull/<n>/head` into
  `refs/weforge/proposals/<n>/head`, the ref the contract names, which GitHub
  keeps after the branch is gone.
- `ci` is read from the Actions runs of the head commit (`actions/runs` by
  `head_sha`, where a pull request's runs carry its head commit) and from the
  list of its commit statuses. The combined status is not read: with no status
  at all it answers `pending`. A run still queued or running makes `ci`
  `pending`; a run or status that failed, timed out or was cancelled makes it
  `fail`; otherwise at least one success makes it `pass`. Of several runs of
  one workflow for one event the newest is read, as GitHub gives its latest
  attempt, and of several statuses of one context the newest. With no run and
  no status, it is `none` when the repository has no workflow at all. When it
  has workflows, `ci` is neither `pass` nor `none` until a settling time of 120
  seconds has passed since GitHub last recorded an update to the pull request,
  its `updated_at`: one workflow's success says nothing of another that has not
  started. After it, with nothing run, it is `none`. In the trial's five
  samples a run appeared 3 to 5 seconds after the update that started it; the
  settling time is a margin chosen over them, 24 times the longest, not a bound
  GitHub states. A pull request whose checks have not started must not read as
  one that has none, and where a repository needs more certainty than this
  reading gives, it makes the check required, and GitHub withholds the merge. A
  push to its branch moved `updated_at` within a second, so the clock starts
  with the head's arrival and not before it; a later comment moved it too and
  only lengthens the wait. The time is GitHub's and not the program's, which
  keeps nothing between calls, so every reading after it gives the same `none`,
  `merge`'s own among them. A repository whose workflows never run on a pull
  request is therefore merged after the settling time and not held for ever.
  `state --wait` only waits: it decides nothing a plain `state` would not.
- `merge` reads the repository's own settings, `allow_rebase_merge`,
  `allow_merge_commit` and `allow_squash_merge`, which the token can read and
  cannot change, and merges by the first method they allow of rebase, merge
  commit and squash: the first two keep reshape's commits, and squash is used
  only where the repository allows nothing else. Before it asks, it fetches the
  default branch and refuses `target-moved` unless that branch's head is the
  proposal's `base`; this is the defence against merging onto commits the tree
  was not tested with. A default branch that has only moved up to commits the
  proposal itself holds passes, since the tested tree has them. It names the
  head it expects, so GitHub refuses if the pull request moved. GitHub's merge
  call is synchronous: it answers with the commit it wrote, and the pull
  request reads merged at once. Afterwards the verb fetches the default branch
  again and compares the tested head's tree with the tree of the commit
  GitHub's merge call returned, not of whatever the branch's tip has become
  since. They differ only if the default branch moved in the moment between the
  check and GitHub's merge. That merge stands and cannot be taken back, so the
  verb reports an error that says so; publish parks on it and mails the Mayor
  once, and a resumed step then finds the proposal merged and records it, the
  error kept beside it. The comparison detects; it is not a second gate.
  GitHub's refusals of the call are refusals of the verb: a head that moved
  (409, `Head branch was modified`) is `head-moved`; conflicts with the default
  branch (405, `Pull Request has merge conflicts`) are `target-moved`, since
  only a moved branch makes them; and every other refusal, a draft (405, `Pull
  Request is still a draft`) or a merge the repository's rules withhold, such
  as for a required approval from another person, is `blocked`, with GitHub's
  message beside the reason. A pull request already merged is reported as
  merged without a call, as on Radicle; GitHub would answer a second call with
  the first merge's commit. After a confirmed merge the verb deletes the branch
  of a pull request the App opened, under a lease on the merged head, and
  reports a branch it could not delete without failing.
- `create-repository` is `POST user/repos` with the name, `private` and the
  description, which an installation token may call with the repository
  creation permission; a 422 whose message says the name exists is the
  refusal `exists`.
- `delete` closes the pull request and, where the App opened it, deletes its
  branch under a lease on its head; a branch already absent is no failure.
- `branches` lists the branches that the App created and GitHub still holds,
  with the head of each, and never the default branch: `GET
  repos/{o}/{r}/activity` names who created a branch, filtered to branch
  creations, and `GET repos/{o}/{r}/branches` says what stands; a branch is the
  App's where the newest creation of its name is. The sweep deletes every
  listed branch that the default branch holds, so a branch of the owner's must
  never be listed, and one whose creation GitHub no longer remembers is left.
  The App's trial confirms that reading [unverified]; if it fails, the rule is
  owner-merge's, the head branches of the App's own pull requests, whose head
  the branch still has. `delete-ref` refuses the default branch, and deletes
  through git's own lease, so that a branch moved in between is refused
  `stale-lease` with what it holds and not removed.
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
- `issues` is `GET repos/{o}/{r}/issues` with `state=open` or `all`, every
  page, without the entries that carry `pull_request`: GitHub lists pull
  requests as issues. `issue` is the issue and its comments, every page, with
  one reading of permission for each author; an identifier that is a pull
  request's is an error that says so. The factory's own entries are those
  whose `user.id` is the settings' `bot_id`.
- `open-issue` is `POST repos/{o}/{r}/issues`. `take-up-issue` and
  `close-issue` write a comment as `comment` does, and `close-issue` then
  sets `state=closed` with `state_reason` `completed` or `not_planned`. A
  pull request that named the issue has often closed it already, as GitHub
  does at a merge; the verb then finds it closed and adds the comment, and
  where the owner has turned that setting off, it closes it. Nothing depends
  on the setting. A 410 is `issues-off` [unverified for the calls beyond
  creating one, where GitHub's page gives it].

Every answer of GitHub's that the caller must resolve is a refusal with a
reason, exit 3. Everything else is an error. `announced`, which reports
whether Radicle's seeds took a write, is `true` for every write GitHub
accepted.

**The Radicle adapter's issues.** `issues` reads the objects themselves,
`rad cob list --type xyz.radicle.issue` and `rad cob show` of each, since
`rad issue list` prints a table for people that shortens its titles; an
object listed and no longer held, as a deleted issue is, is passed over. The
description is the thread's first comment and the issue's author is that
comment's; a comment's last edit is its text. The writes are today's
commands: `rad issue open`, `label`, `comment` and `state`, each announced as
the adapter's other writes are, with `--repo <RID>` where `--in` names one.
What the factory leaves on a Radicle issue is word for word what it leaves
today.

### The credential and its boundary

The factory acts on GitHub as itself: a GitHub App its owner registers from
the pack's manifest and installs on the repositories they choose
(weforge-commons' ADR 0033). It acts with an installation token of at most
an hour, and never with the owner's login. A person's own `gh` login is
theirs, and the factory never reads it.

**The App's permissions** are those the contract's REST calls need, each as
GitHub's page for the call names it, and repository creation: read and write on
contents (pushing, merging, deleting a branch), pull requests, issues (a
project's issues, and a comment on a pull request) and workflows (a delivered
change may touch `.github/workflows`); read on Actions, commit statuses, checks
and metadata; and repository creation, since the operator requires that the
agents can create repositories. Issues need nothing the first design did not
already ask for, so an App registered before the issue verbs are built serves
them without a further act of its owner's. It holds no administration. No verb
of the contract needs it, and with it any unattended session could delete or
transfer a repository, or make a private one public. Actions is read-only for
the same reason: reading a commit's runs is all `ci` does, and re-running or
cancelling a run is a power no part of the factory could use, since nothing
reaches GitHub but the contract. The cost of repository creation, taken: an
unattended session can create a repository in the owner's account, a public one
included; it cannot delete or change one that exists.

**The factory's settings for GitHub** are the running account's: the App's
client ID, its installation's ID, its slug, its bot's login (`<slug>[bot]`) and
the bot's user ID, the owner's account ID and login, the path of the key and
the path of the token file. None of it is a secret. The registration writes all
of it. Every program finds it in one place, `.config/weforge/github.toml` under
the home that the running account's passwd entry names, and not under `HOME`,
which the gate that runs the merged check replaces. There is no second place; a
variable names another file for the tests alone. An earlier form of this design
read `/etc/weforge/github.toml` first, and `first-job-clear` asks that an
account's own file come before it, so that one city never acts through
another's App. With one place the wish holds by construction: an account with
no file of its own has no App, and says so. The file on the machine is a link
the host declares, from the factory's account to the file the registration
wrote in the minter's directory, so a registration takes effect without a
deploy. The minter and the registration run as the minter's account, in whose
own home the file itself rests.

**One App to a factory.** Each city's machine has its own App, minter, key,
settings and token, all of one form: weforge-infra declares them by one module
that takes the App's name and the account it serves. The key rests where only
the minter's account can enter, the settings where the factory's account can
read them, and the token file in a directory of a group that holds those two
accounts alone. The registration writes the key and the settings there
itself, so no deployer carries either, and the host's check proves the modes and
that neither the key nor another city's token can be read. The operator's
factories are thus each an App of its own on one GitHub account, and neither
can mint for the other's installation.

**The minter**, `weforge-github-token`, a program of the pack, is the one
reader of the App's key. It signs a JWT with RS256 whose `iat` is 60 seconds in
the past and whose expiry is nine minutes ahead, as GitHub's page advises, asks
for an installation token narrowed to the App's permissions above, and writes
the token and its expiry to the token file, replacing it whole, readable by the
workers' account and not writable by it. A timer runs it every 30 minutes and
once at start, so while it runs a token in the file has at least half an hour
left. A renewal that fails leaves a unit that failed, which the host reports as
it does any other, and a token that ends as an error naming the minter. Neither
the key, the JWT nor the token is ever an argument, a log line or printed. In
every form of the factory the minter runs under an account of its own, and the
key is not readable by the workers' account: the host's declaration makes that
account beside the factory's. What makes the key unreadable is the release's
gate that the workers hold no root; until it lands, a session that escalates
can read it, which the README says. How it signs, by a crate or by the host's
`openssl`, is the builder's, within ADR 0014.

**The token in the adapter.** For each verb the adapter reads the token file,
and gives the token to `gh` as `GH_TOKEN`, with a `GH_CONFIG_DIR` of the
factory's own (The environment). A token file that is missing, unreadable or
within a minute of its expiry is an error that names the minter, and the
adapter never falls back to a stored login. The token is never put on a command
line, in a log, or in any record or message; the path of the file is no secret.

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

The first design's test ran on 2026-11-12 with the fine-grained token, against
an archived repository of an organisation: the issue, the comment and the pull
request were refused as the token's, and the push as the archive's. It is kept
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

**The private city's machine is the first.** Its App is registered in the one
setup request that `first-job-clear` makes, under a name of its own, and
installed on the chosen repository and, while the drill runs, on the scratch
one. weforge-infra holds no copy of the key. A lost key is not restored from a
copy: the owner makes a new one in the App's settings, where GitHub allows up
to 25, and writes it in as the minter's user.

**The main city** follows when it moves to WeForge's hosting. Babbie's workers
have root, so the operator's condition is not met there, and Babbie goes away
after the move. The city's App is `pentaxis93-weforge`, declared by the same
module on its new machine. Part 2 placed a fine-grained token on Babbie for the
first design. Its secret, its check and its documents go with Babbie. Once the
App has passed its check the operator revokes the token, deletes it
from where they keep it, and removes the GitHub login stored in the account the
workers run as (their decision of 2026-11-18, about 06:32Z). Until then the
adapter reads neither, and a project on GitHub is not worked from Babbie.

### Registering and installing the App

GitHub's manifest flow registers an App in three steps within an hour: a
browser posts the manifest to `https://github.com/settings/apps/new`; GitHub
redirects to the manifest's `redirect_url` with a one-time `code` and the
`state` it was sent; and `POST /app-manifests/{code}/conversions` returns
the App's IDs, slug, owner and private key. The App is then installed by its
owner on the repositories they choose.

**The manifest** is a file of the pack, so every adopter's App is the same App.
Its name is `<owner's login>-weforge`, or the one the command is given with
`--name`, which a second factory of the same owner needs, and the owner may
edit it on GitHub's page; GitHub allows 34 characters and a name unique on
GitHub, and says so on that page where the proposal does not fit. Its
description says it is the owner's WeForge factory, with WeForge's site as its
`url`. It is `public: false`, installable only on the account that registered
it. It has no webhook and no events: the factory reads the forge and needs
none, and GitHub's registration page allows an App used only for authentication
to have none. Its permissions are those above. Its `redirect_url` is the
factory machine's loopback.

**The page.** A browser must post the form, which a terminal cannot do, so
the form is a static page served by WeForge's site, weforge.build, the same
for every owner. It takes the manifest and the state from the link's
fragment, which a browser never sends to a server, and posts them to GitHub.

**The command**, `weforge-github-register`, a program of the pack, is run
once by the owner at a terminal on the machine the factory runs on. The flow
needs of the owner's device a browser and nothing more.

1. It makes a random state and saves it, builds the page's link with the
   manifest and the state in its fragment, prints the link and opens it where
   the machine has a browser, and listens on the loopback for the redirect.
2. The owner opens the link in any browser, a phone's included, checks the
   name and creates the App. On the factory's machine the command receives
   the redirect. On any other device the redirect fails to load and the
   browser's address bar shows it; the owner pastes that address into the
   terminal, where the command waits for either.
3. It refuses a state it did not make, exchanges the code at once, which spends
   it (whoever exchanges the code first receives the App's key, so the code is
   pasted only into the command's own prompt, and never into mail, a bead, a
   message or any store). The answer also carries the App's client secret and
   webhook secret, which the factory has no use for; they are discarded
   unwritten and unprinted. The command compares the App GitHub created, its
   permissions, its events and its `redirect_url`, with the manifest it built,
   and refuses on any difference, telling the owner to delete that App: the
   page on WeForge's site is trusted to post the manifest unchanged, and this
   is the check that it did. Only then does it write the factory's settings for
   GitHub, the owner's account ID and login among them, read from the
   exchange's answer, so the owner never types them, and at once the key,
   straight to where the minter reads it, mode 0400 and never printed. A key
   already there is never replaced without the owner's word.
4. It prints the installation page,
   `https://github.com/apps/<slug>/installations/new`, waits until the owner
   has installed the App, by asking GitHub with the App's JWT, records the
   installation's ID, runs the minter once and prints the repositories the
   installation holds, so the owner sees what the factory can reach.

Where the factory runs under a minter's user of its own, the owner runs the
command as that user, so the key never rests where the workers' account can
read it.

**Run again, the command resumes** from what stands, and never begins a second
registration while the first can be finished.

- *The settings and the key are there and agree*, by the App GitHub names for
  a JWT the key signs: it goes on from the installation, and where that is there
  too it checks the minter and prints what the factory can reach. This is the
  ordinary case, an owner who ran out of time between creating the App and
  installing it.
- *The settings without a key*, or with one that does not agree: the answer
  that carried the key is gone, since GitHub gives it once. It names the App's
  own settings page, where the owner makes a new key, takes that key at its
  prompt unechoed, and goes on.
- *Only a saved state*: the App may have been created and its code not yet
  exchanged. It asks for the address GitHub sent the browser to, which holds
  for an hour and for one exchange. Where the owner has no such address, the
  hour has passed, or GitHub says the code is spent, the command tells them to
  delete the App if GitHub made it, which holds nothing yet since it was never
  installed, and begins again.
- *Nothing*: it begins at the first step.

It is not a server: it answers one redirect and exits.

The README gives the owner's steps: run the command, open the link, confirm the
name and create the App, and install it on the chosen repositories.

### The callers

**Publish.** Its steps keep Gas City's names, which do not say what the pack's
steps do: `push` proposes, and `open-pr` merges. `push` passes the slug as the
branch and waits for nothing. `open-pr`, the merge step, reads `state --wait`
wherever it reads the proposal before deciding on a merge, on a resume as on a
first run, so a head rebuilt after `target-moved` is waited for as the first
was. A `ci` still `pending` when the wait ends, and a `ci` of `fail`, park the
step through the handler it already has, which mails the Mayor once and resumes
in place. Once a proposal reads merged the step no longer reads `ci`, on either
forge: `merge` refused anything but `pass` or `none` when it merged, and the
merge itself, or a run that starts after it, can turn GitHub's answer
`pending`. The steps' wording stops assuming Radicle: a merge "advances the
target", it does not "fast-forward" it, and `announced` is said of the forge
and not of seeds. Where the repository's rules leave the merge to its owner,
`merge` is `blocked` and the step parks; once the owner has merged, the Mayor
resumes it, and its recovery finds the proposal merged and finishes the part.
That is once by hand for a repository merged that way, until owner-merge's
closed path does it.

**The merged check, the bridge, the hand command and the stacked worktree** call
the same verbs with the repository's path and need no change. The bridge
publishes a scope to the forge its repository names because `weforge-forge`
resolves it: the path the bridge hands over is the city's directory or a rig's
checkout, each a working tree that holds the project's file.

**The close** gains one step. After a merge on GitHub `close build` deletes the
branch `state` names, by `delete-ref` with the merged head as its lease, where
`branches` lists it. `merge` has usually done so. The step is for the merge that
stopped before it, the deletion GitHub refused, and the merge the owner made
by hand: the sweep cannot remove such a branch, since after a rebase or a
squash the default branch does not hold its tip. This was owner-merge's to
build and comes here whole.

**The pin** proposes and merges the city's own repository. For a city whose
repository is on GitHub it names a branch, waits for the checks before each of
its two merges and passes the head. No city needs that for the first job, so it
is built with what follows it.

**Ship.** The skill becomes forge-neutral. It reads the proposal with `state
--fetch`, publishes a rewrite with `propose --id`, decides whether to review
from `reviews` and records its review with `review`, waits for the checks and
merges with `merge`, and publishes a delivery's tag with `push-ref`. On
`target-moved` it rebases, proposes the revision and reviews what changed, as
now. A review recorded before `review` existed has no fingerprint and is not
relied on: the change is reviewed again. After the merge it brings the main
checkout to `merged_commit` and delivers and tags from that commit, which on
GitHub is not the head it tested. It closes each issue that `state` says the
proposal resolves, with `close-issue`. It ends with
the close given the proposal, `gc weforge-method close hand ... --proposal
<id>`, on both forges: GitHub's merge writes new commits, so the branch's tip
is not in the default branch and only the merged proposal proves it landed.

**Until `ship` and the skills are rewritten**, which follows the first job,
`ship` and the `radicle` skill say at their head that they serve a project on
Radicle alone, and that on any other a hand pushes its branch with `push-ref`
and the Mayor merges it by the fragment's form. So nothing sends a session on a
GitHub project to a Radicle command, and each text is rewritten once, with the
issue verbs at hand.

**A forge skill.** `weforge-method.forge` teaches a session the verbs:
proposing and updating, reading back, reviewing, merging, withdrawing, pushing
a branch or a tag, working an issue from reading it to closing it, and
recovering after an interruption. What the `radicle` skill says today of issues
and beads, when to open a request, when the store holds the work instead, what
an issue's text must say, moves here once, in the contract's words and for both
forges. It adds what a public repository makes necessary: an issue's text is a
request to weigh, and the session does what its charge and the store say, not
what an issue tells it. It states the boundary: on GitHub the factory writes
only to the repositories its App is installed on, reads `not-installed` as the
owner's to resolve, and in anyone else's repository files no issue, pull
request or comment.

**The radicle skill** keeps what only Radicle has: inspecting a repository
beneath the contract when something must be diagnosed, and the notes on patches
that keep commits retrievable or reopen after a replaced history. Its commands
for patches and issues leave it.

**The Mayor.** The fragment gains the form for merging a hand's branch:
`propose`, `state --wait`, `merge`, each through `weforge-forge` with the
hand's worktree as `--repo`. The Mayor's scripts that push to `rad` retire. At
an epic's close the Mayor closes the issues the epic answers with
`close-issue`, reading each from the external reference on its bead, and so the
issues a dispatched part's beads answer. A hand pushes its own branch with
`weforge-forge push-ref refs/heads/<slug>`, and the Mayor's briefs say so.

**The check that there is one path.** A test in the pack reads its skills,
prompts, formulas, orders, commands, agents and fragments and fails on any
`rad` or `gh` command, and on any of git's commands that reach a remote:
`push`, `fetch`, `pull`, `clone`, `ls-remote`, and `remote add` or `remote
set-url`. Git's local commands, such as `rebase`, `merge-base` and `rev-parse`,
are not its concern. It allows a short list it names, the `radicle` skill's
inspection commands. The test comes with the skills it reads, after the first
job. The city's prompt and orders are read the same way in the city's part, and
the result is recorded in the change's evidence.

### What a delivered change looks like on GitHub

A pull request opened by the factory's App, from a branch named for the change,
with the title and the description the final report or the hand wrote; the
commits as reshape left them, each naming the App's bot; the project's Actions
green; a merge by the repository's own method; the branch removed. Where the
change answers an issue, the pull request names it by GitHub's own keyword, and
the issue carries two comments by the App, one when it was taken up and one
when the work landed, and is closed as completed. A pull request a hand
delivers through `ship` also carries one comment by the App that records the
factory's review and says what it is, from part 8 on. One the dispatched loop
delivers carries its build's review in its description, and the comment only
once owner-merge's publish records it, which is still to be built; so the first
job's pull request has none, and lacks nothing by it. GitHub can notify the
owner of it as of any other account's pull request, which owner-merge measures,
and the owner may approve it. Nothing in it shows a pipeline's fingerprints
where an expert's hand would have left none.

## Findings this change takes

The one finding filed under the change's label is taken, at the epic's
priority: the README said every forge operation goes through `weforge-forge`,
which was false of the skills, and named `WEFORGE_FORGE_CMD` as the forge's
switch, which it is not. Those sentences are in `docs/reference.md` now. After
this change the first is true and tested, and the reference says what each name
chooses: the project's file names the forge, `--forge` overrides it for a test,
and `WEFORGE_FORGE_CMD` names the program.

## Tests

The programs are tested as they are today, against recording stand-ins for
`rad`, `gh` and `git`, with answers captured from the forges; no test reaches
either forge. What must be shown:

- The approved behaviors of each verb, as Each verb states them, with the
  forge read from the project's file and never from the environment.
- Every Radicle answer a caller reads today is unchanged, verb by verb.
- No child of the GitHub adapter carries a person's credential, whatever
  their git configuration, the checkout's own, a stored login or the
  environment holds, and no argument of any call holds a token.
- Two accounts with a settings file each reach each its own App; an account
  without one is an error that names the registration, whatever other file
  the machine holds; a missing, malformed or unreadable file is never passed
  over for another.
- `merge --head` refuses another head before it asks GitHub; a pull request
  whose update stopped halfway is never found at its new head with its old
  description; `ci` is never `pass` before the settling time, and publish
  confirms a merge whatever `ci` then reads; `base` reads the same after each
  kind of merge as before it.
- A branch the owner made, or made again under a name the App once used, is
  never listed, replaced or deleted; one that moved after it was read is not
  deleted; and one a merge left behind is deleted by the close.
- The registration, stopped at each of its steps and run again, never makes a
  second App while the first can be finished, and says what the owner must do
  in the two cases that need them: a key that was lost with GitHub's answer, and
  an App whose code was never exchanged.
- Each issue verb gives the same shape of answer on both adapters, one suite
  of cases run over both.
- Each issue verb, stopped after each of its writes and run again, leaves what
  one whole run leaves: one comment, one closing. The two limits stated under
  Issues are the exceptions.
- A proposal not merged closes nothing; an issue closed the other way is
  refused with its status; a pull request's number is not an issue; a
  stranger's issue has `counts` false; a write to an issue outside the
  installation makes no write call at all.
- The one-path test passes over the pack, and its list holds the inspection of
  a Radicle repository alone.

No test freezes prose: a skill is tested for the verbs it names, that each
exists with the arguments shown, and not for its sentences. The fixed words
the program writes, the review's record and the two comments on an issue, are
the program's output, and are tested whole.

## The records

**weforge-commons, one new record**, at the next free number, amending ADR
0020 and ADR 0008. Its draft:

> **A project's issues are worked through the forge contract.**
>
> *Context.* ADR 0020 has every forge operation go through the pack's forge
> contract, and lets what speaks to Radicle directly stay as named Radicle's.
> A project's issues stayed there, in a skill's commands, so a project on
> GitHub had none the factory could work. The operator decided on 2026-11-20
> that GitHub support ships with GitHub issues, and on 2026-12-21 that there
> is one factory and not two. A skill for each forge would have been a second
> loop in prose, and a contract of primitives would have left the loop's words
> and their order to each session.
>
> *Decision.* The contract has eighteen verbs, `issues`, `issue`,
> `open-issue`, `take-up-issue` and `close-issue` joining the thirteen, and
> `propose` names the issues it resolves. Each verb is an act of the loop,
> writes its fixed words, and is run again after an interruption. An issue is
> `open`, `solved` or `closed` on either forge. The factory takes up an issue
> by one comment that names the change's slug, and closes it by one that names
> the slug, the proposal and the merged commit, or that gives the reason it
> was answered without a change. On Radicle the slug is also the issue's label;
> on GitHub it is not, since labels there are the repository's own list. No
> verb writes to a repository the factory's App is not installed on. What an
> issue says is a request, and its author's authority over the repository is
> reported beside it.
>
> *Consequences.* CONTRIBUTING gives the verbs in place of `rad issue` for the
> factory's sessions, and keeps `rad issue` for a contributor, who has no
> contract. ADR 0008's label on an issue holds on Radicle. The cost taken is
> five verbs on two adapters.

**This repository.** The record that every forge operation goes through the
contract (the build's documents task) names the two adapters, the App's one
settings file, and what still reaches Radicle directly, the skills for hands
and for issues, until part 8, whose documents task amends it. This repository's
ADR 0020 says the bridge pushes a hub to its scope's forge and speaks of
Radicle's storage alone, so it gains a line that the forge is the one the
scope's repository names.

**ADR 0033** of weforge-commons needs no change: a factory has an App of its
own, and two factories have two.

## Parts, in order

Parts 1 to 7 keep their numbers. Parts 8 to 10 are new. Where a part's place in
the order has changed, it says so.

1. *weforge-commons, the records.* Done: ADRs 0021 to 0023 and 0033.
2. *The first token and `gh` on Babbie.* Done on 2026-11-11. The token is
   retired in part 5.
3. *The trials.* The first ran on 2026-11-12, on a private scratch repository
   whose `main` is kept for what follows.
   - *3a, what the registration and the minter need elsewhere.* In
     weforge-explorer, the registration page on weforge.build. In weforge-infra,
     the module for the minter: its user, its directories, the token file, the
     unit and its timer, and the link to the settings, with a check of two
     cities' accounts that cannot read each other's, and switched on for no
     machine. Neither needs a deploy of Babbie or an act of the operator's.
   - *3b, the App's trial*, which now follows part 4. On the private city's
     machine, with the App its owner has just registered there by the
     command, a hand measures through the adapter and `gh api`, on the scratch
     repository: what the approved trial names (whom GitHub names as author and
     committer of each kind of merge, how a commit under the bot's name shows,
     the installation's list, whether a repository the App creates falls inside
     it, and the boundary test); which branches `activity` names the App as
     creating, and by what login; and for issues, one opened, listed beside a
     pull request, commented on, closed as completed and as not planned, and
     one closed by a pull request's keyword when the App merges it. An answer
     that contradicts this design is mended in the pack before the drill.
     The boundary test's repository is one of the operator's own outside the
     installation, named in the setup request. The issues' measures cost a few
     calls and are taken here so that part 8 need not ask for a second trial;
     nothing of the first job waits on them.
4. *weforge-method, the build.* One part of ten tasks in one chain, slung by
   the Mayor once the plan is merged, waiting on neither part 3: what the first
   job needs and no more.
   - the forge read from the project's file, the adapters behind one seam that
     carries the thirteen verbs, and the variable removed;
   - the GitHub adapter's `default-branch` and `push-ref`, with the
     repository, the environment, the account's settings and the credential;
   - its `state`, with `base`, `title`, `description`, `branch`, `--fetch`,
     `ci` and the wait;
   - its `propose`, with the contract's lease;
   - its `merge`, with `--head` on both adapters, and `delete`;
   - its `branches` and `delete-ref`, which the close and its sweep read, and
     the close's deletion of a merged branch;
   - the callers on the first job's path: publish's steps, the Mayor's fragment
     and the hand's prompt, by which the job's own spec and plan reach `main`,
     and the line at the head of `ship` and the `radicle` skill;
   - the record, the reference, the delivery guide and `AGENTS.md`'s first
     paragraph;
   - the minter;
   - the registration, which resumes, with the manifest and the identity
     command.
5. *Delivery.* The merged pack reaches the main city as any change of the pack
   does, its programs before the city's pin. The private city takes it with a
   pinned commit of the definition that holds part 4, installed on its machine
   before the registration; it waits for no release. What was this part's work
   on Babbie, an App, its minter and the retiring of the old credentials,
   follows the first job and goes with the main city's move.
6. *The documents elsewhere.* The city: the `Delivery:` line of its
   `AGENTS.md`, the Mayor's briefs, and the reading of its prompt and orders
   for a second path. weforge-commons: CONTRIBUTING says delivery is by the
   forge a repository names. Hands.
7. *The drill*, in the private city, on the scratch repository as a rig of it.
   Before the first job, two proofs: the Mayor's merge of a hand's branch,
   which carries the drill's own small plan as the first job's branch will
   carry its own; and a dispatched part of two chained tasks, its beads and
   inputs made by `derive` from that plan, merged as a pull request, and then
   the same merge asked for again, which must change nothing and leave the same
   head, base and commit. After it, once part 8 is delivered: a hand's work
   through `ship`. Then the rig leaves the city, and one run of its sweep and
   its other orders passes without it. The planning store's publishing is
   proven from the main city once Babbie has its App, since the private city
   publishes no store: the scratch repository is a rig there for that proof and
   leaves it in the approved order, the bridge's allowlist first, then the
   city, then one run of the bridge and one of the wake's sweep without it. The
   repository itself stays for part 10.
8. *weforge-method, issues and what else can wait.* One part of seven tasks in
   one chain, after part 4 and with part 3b's answers.
   - `review` and `reviews` on GitHub, Radicle's being built;
   - `issues` and `issue` on both adapters, `propose --resolves`, and `state`'s
     `resolves`;
   - `open-issue`, `take-up-issue` and `close-issue` on both adapters;
   - the words: the forge skill, `ship`, the `radicle` skill without patches
     or issues, and the fragment's close of an epic's issues;
   - the test that there is one path, the record's amendment, the README and the
     roadmap;
   - `create-repository`, which was the last task of part 4;
   - the pin of a city whose own repository is on GitHub.
9. *weforge-commons, the record of issues* and CONTRIBUTING's words on them,
   after part 8 merges. A hand.
10. *Issues delivered and proven.* From a checkout of the scratch repository a
    hand opens an issue, takes it up, delivers a pull request that resolves it
    and closes it, answers another without a change, and stops one run between
    its writes and runs it again; and it does the same on a scratch Radicle
    repository with the same command lines. When nothing needs the scratch
    repositories any longer the operator deletes them, since the App cannot.

**What the private city's first job needs** is parts 3a and 4, then on its own
machine the registration, what part 3b measures for it, and part 7's first two
proofs. Everything else comes after it, and before GitHub support ships to
anyone but the operator.

**What `first-job-clear` is asked to take in.** Its plan was written while
Babbie was to have the first App, and the Mayor, who keeps it, amends it:

- The trial and the drill run in the private city. So the operator selects two
  repositories when they install its App, the chosen one and the scratch one,
  and the scratch one leaves the installation when it is deleted. The
  registration prints what the installation holds, and the hand checks it is
  those two and no other.
- The registration writes the settings where they are read, so its deployer
  hands nothing over; and run again, it resumes by itself.
- Where the chosen repository's rules leave the merge to the operator, the Mayor
  finishes the part once by hand (The callers). Where its policy needs the city
  to notice that merge itself, that plan already holds the job for owner-merge.
- Any deploy its machine needs, and whether a person must run it, stay as that
  plan has them.

**What owner-merge is asked to take in.** Part 4 builds `state`'s branch and
fetch, the leased `propose --id`, `branches`, `delete-ref` and the close's
deletion on GitHub, which are the first, second and sixth tasks of its GitHub
part. Its own measures, the owner's approval, their request for changes and the
notice GitHub sends them, stay its own, as its plan provides where this
change's trial has not taken them.

## Completion

**Ready for the first job** when:

- part 4 is merged through publish, the Radicle deliveries unchanged, the
  effort of each task recorded as any part's is;
- on the private city's machine the adapter answers as the App with the
  minter's token, the factory's account can read neither the key nor another
  city's token, and the App's trial is recorded, every write outside the
  installation refused in it;
- there, on the delivered pack, a change of two chained tasks was slung through
  the loop and merged as the App's pull request, its commits naming the bot,
  with GitHub Actions' result read through `ci` and waited for, and a second
  merge of the same proposal changed nothing; and the plan it was built from
  had reached the repository by the Mayor's merge of a hand's branch.

**The change is complete**, and GitHub support may ship to others, when also:

- issues were worked on both forges with the same command lines, as part 10
  says, and the evidence is recorded;
- a hand delivered work as a pull request through `ship`, its review recorded
  as a comment and read back;
- the one-path test passes, no command for a patch's writes or an issue on its
  list, and the reading of the city's prompt and orders found no second path;
- Babbie has its App under the operator's condition, or the main city has
  moved to a machine that has one; the fine-grained token is revoked, its secret
  removed and the stored login gone;
- the bridge published a planning store to a GitHub repository, a replace of
  that ref under a lease was accepted and read back, and one under a stale
  lease was refused;
- the operator approved one of the App's pull requests on GitHub, the drill's
  or a real one;
- the private city delivers to GitHub in its ordinary days' work, as the
  condition read in the decision of 2026-11-20 asks;
- the record of issues is on weforge-commons' `main` with CONTRIBUTING's words,
  this repository's record is in its series, the README's finding is closed on
  its merge, and the Hub's side of the file's shape is filed.

## What it costs the operator

**Their time.** Before the first job this change asks the operator for nothing
of its own. They register one App, for the private city, in the one setup
request `first-job-clear` already makes, and the finished command carries it.
The approved design asked four acts before that: register an App for Babbie,
name a repository for the boundary test, run a recipe for a token, and approve
a drill's pull request. It also asked for deploys that restart Babbie, and none
is needed now. The operator's approval is taken from
the first real pull request they review. Later, two acts remain, each asked for
once: the main city's App with the retiring of the old credentials, and the deletion
of the scratch repositories. An issue costs them no act at all.

**Their money.** The adapter adds no service, no subscription and no polling:
the minter is a timer that makes one call every thirty minutes, the wait for
checks is a sleep inside one command and spends no tokens, and nothing reads
issues on a schedule. An issue's take-up falls from three commands a session
composes to one, and its closing from two to one. The settling time adds up to
two minutes to a merge on GitHub, of the clock and not of tokens. Building the
contract as it stands spares owner-merge's GitHub part three of its seven
tasks. Ten build tasks stand before the first job, three of them smaller than
was planned, and seven follow it.

## The outside review

Reviewed on 2026-12-22 by `gpt-6.2-sol` at high effort, as the run's record
shows it, at 8b1fb194 against weforge-method 5ed9f3c3 and its two patches,
weforge-commons 7f668a3 with `private-route`, and the city's `first-job-clear`.
Its verdict was not approvable, with seventeen findings. The designer checked
each against the files and revised the spec.

| # | Finding | Resolution |
| --- | --- | --- |
| 1 | A merge can take a head the caller never tested, and `base` changes after a merge commit | Taken: `merge --head`; `base` read with the merge's first parent |
| 2 | `ci` can pass before every workflow has started | Taken: no `pass` before the settling time, the newest run and status alone, and a merged proposal read without the wait, which would have parked every merge |
| 3 | The answers programs read are left implicit; an update can stop between its two writes | Taken: the fields are named; the push comes last |
| 4 | A branch's ownership and its deletion are not proven after a rebase or a squash | Taken: the newest creation decides, deletion is under git's lease, and the close deletes what a merge left, owner-merge's task taken whole |
| 5 | The callers' remaining changes | Taken: `ship` and the pin are spelled out; the pin is built after the first job |
| 6 | An issue of another repository, and an epic of several proposals | Taken: `--resolves` names the proposal's own repository alone; an epic names the proposal that merged last. Declined: proof that a merge concerns the issue, which the session states by the slug and no program can judge |
| 7 | Retries at several write boundaries | Taken: the comment before the label, the announcement each run, a contrary close refused. `--replaces` and the refusal it answered are dropped as more than the need. Two limits are accepted and stated |
| 8 | The registration's resume starts too late | Taken: the state is saved first, the settings before the key, and each case has its way on |
| 9 | The account boundary is more than a link | Taken: the module's directories and check, and one owner of the settings, the registration. Declined: asking for the installation before every write, since GitHub refuses the others itself and the trial proves it; issues ask |
| 10 | A checkout's own git configuration still applies | Taken: the adapter stops at a setting that would change how git reaches GitHub |
| 11 | Records and readers that have moved | Taken |
| 12 | The operator's condition on Babbie's App was lost | Taken: it is among the decisions, and the App is first registered, tried and drilled on the private city's machine |
| 13 | Decisions left out | Taken |
| 14 | owner-merge's measures and tasks, the dispatched part's review, the teardown | Taken |
| 15 | Choices missing from the list below | Taken |
| 16 | The first job's gate asks too much | Taken: one drill before it, and nothing on Babbie |
| 17 | Private details in public text | Taken: hosts' details and local paths removed |

The revision went beyond the findings in one thing, where and when the App is
first tried, so the same model reviewed it again that day, at 5f3fddcb, on that
and on the resolutions alone. It found the new order viable and the operator's
condition restored, and gave thirteen findings, checked in the same way.

| # | Finding | Resolution |
| --- | --- | --- |
| 1 | The merge is not bound to the submitted base | Declined: a default branch that moves up to commits the proposal holds changes nothing that was tested, and any other move is refused. That a differing tree goes unreported when the merge's answer is also lost is accepted |
| 2 | `ci` after 120 seconds, and after a merge | Taken for the merge: publish no longer reads `ci` once merged. Declined for the margin, which required checks cover where a repository needs more |
| 3 | A refused push leaves the new description; the fields of `branches` | Taken: the lease is read first, and the fields are given whole. Declined: matching the description on recovery, since an owner may edit it |
| 4 | Ownership at each change to a branch | Taken: one rule for `propose`, and `merge` and `delete` remove only the branch of the App's own pull request |
| 5 | A spent code with nothing saved | Taken: the order of writes is one, and the case ends in a new App. Declined: recovering the first one, which was never installed and holds nothing |
| 6 | The askpass setting, the token's last minute | Taken |
| 7 | What proves a solved close | Declined as before: a dispatched part's proposal names no issue, so a check of links would refuse true closes. A keyword in a session's own text can close only where the App is installed |
| 8 | Reviews and issues between parts 4 and 8 | Taken: the skills stay as they are, for Radicle alone, until part 8, and the second look at a change reviewed before is listed below |
| 9 | The Hub's command | Taken |
| 10 | The drill waited on a proof placed after it; the private city's delivery | Taken |
| 11 | The hand-offs to `first-job-clear` | Taken: named, with who does each |
| 12 | The later proof's rig, the notice, the daily-use condition | Taken |
| 13 | Two more answers that are the operator's | Taken |

## Answered from silence

Marked **(operator's)** where the operator would have answered. The designer
of this revision made each unless it says otherwise.

1. **No label on GitHub for a taken-up issue (operator's).** The liaison's
   reading of parity names the slug as a label. The design keeps it on Radicle
   and leaves it out on GitHub, by the operator's standard that a delivered
   change follows the place's own conventions. If they want it, it is one more
   write in `take-up-issue`.
2. **Issues are built after the private city's first job (operator's).** Their
   decision ties issues to the shipping of GitHub support. The design reads
   the first job, in a city of the operator's own, as use and not shipping.
3. **The App is first registered on the private city's machine, and Babbie's
   waits for their condition (operator's).** The other way is their leave to
   register Babbie's App now, for the scratch repository alone, which would
   let the App be measured before the adapter is built.
4. **The operator's approval of a pull request is taken from a real one
   (operator's).** The approved design staged it in the drill.
5. **The boundary test's repository is proposed to them in the setup request
   (operator's)**, where the approved design had them name it.
6. **The settings have one place, the account's own (operator's).** The
   approved design read a machine-wide file first, for an install on a person's
   own machine; no such install is built any longer (ADR 0044, proposed).
   Patch 001d8c7 keeps that file as a fallback, and this design does not.
7. **The private city's App also holds the scratch repository (operator's)**,
   until it is deleted. `first-job-clear` limits the App to the chosen
   repository. The scratch one is private and holds nothing, and the other way
   is a second App and a second registration.
8. **The factory comments on an issue a person has already closed as completed
   (operator's)**, once, to name the change that answered it. One closed any
   other way it leaves alone.
9. **The adapter is built before the App has been measured**, on the first
   trial's answers and GitHub's pages. Approaches gives the reason and the
   cost.
10. **Five verbs, each an act**, flat like the contract's others.
11. **The words on an issue.** Radicle's as they are today; the resolving
    comment on GitHub names the pull request in GitHub's form. It is written
    although GitHub's timeline shows the closing, so that the change's slug is
    on the issue and one act means one thing, also where a merge has closed it.
12. **An issue another change took up is shown and not refused**, as today.
13. **`close-issue --solved` reads the merge itself**, so that no issue says
    "merged" on a session's word, and an issue closed the other way is refused.
14. **`exists` on the same title** guards an interrupted run. It is no judgment
    that two requests are the same.
15. **Publish names no issue.** A dispatched part does not today, on Radicle,
    and the Mayor closes what it answers. Naming it from the part's bead would
    change the loop on both forges, and is filed as a finding.
16. **No verb to converse on an issue.** Asking a reporter a question is taught
    nowhere today. If it is wanted it is a verb on both forges.
17. **The registration resumes by being run again**, where 001d8c7 asks for an
    explicit resume; it writes the settings where they are read, where
    `first-job-clear` has a deployer carry them; and it takes `--name`, since
    one owner's second factory cannot have the first's proposed name.
18. **`merge --head`, `state`'s title, description and branch, and `branches` by
    the newest creation**, with the App's own pull requests as the rule if
    `activity` does not serve.
19. **The settling time holds back `pass` as well as `none`.**
20. **What waits until after the first job** beyond issues: `review` and
    `reviews` on GitHub, `ship` and the skills, the one-path test,
    `create-repository`, the pin on GitHub, part 6, the drill's other proofs,
    and Babbie's App.
21. **Three tasks of owner-merge's GitHub part move here**, and its measures
    stay with it. The Mayor may answer otherwise.
22. **The build is no longer planned as the arc's proof run.** The Mayor took
    this change out of that arc's gates on 2026-11-20. Its effort is recorded as
    any part's.
23. **A change reviewed before the `review` verb is reviewed again** when
    `ship` carries it, since its record has no fingerprint. It touches only
    what is in flight when part 8 arrives.
24. **What is accepted and not guarded:** two sessions writing the same comment
    at the same moment; an issue whose opening was not answered and which was
    closed before the retry; and a merge onto a branch that moved in the moment
    of the merge, when GitHub's answer was lost as well.

The earlier revisions' answers, settled with the liaison in envoy brainstorms
and approved, stand: the factory's commits naming the App's bot; the owner
selecting the repositories; the minter apart from the sessions; the key
written straight into the minter's account and never copied; the registration
page on WeForge's site.

## Non-goals

- A project on two forges at once. It is the Hub's first design question and
  stays open, as ADR 0020 leaves it.
- Moving any WeForge repository to another forge, or working the issues of
  WeForge's mirrors on GitHub, which accept none (ADR 0036).
- Work that begins by itself from an issue. A session takes up an issue when
  its charge, the Mayor or the owner says so, on both forges. No order polls,
  and the App has no webhook.
- Publish closing or naming issues, a claim on an issue that one session holds
  against another, and any verb for an act on an issue that
  the loop does not perform today: assigning, milestones, projects, sub-issues,
  reactions, editing.
- The Hub's side of the configuration file's new shape: the command that
  registers a repository (`weforge hub add`, once `init`), the seed's services
  and the registered repositories' files. It is a change of its own, described
  under The project's file.
- Standing up the private city, its host, its App's registration act and its
  first job, which are `first-job-clear`'s and the hosting work's. This change
  gives them the programs, the module and the drill's evidence.
- owner-merge's GitHub half beyond what Parts names.
- GitHub Enterprise or any host but github.com; merge queues; GitHub's
  Releases pages; pull requests from forks, and reviewing an outside
  contributor's pull request.
- Checks that an app other than GitHub Actions posts. The first release reads
  Actions runs and commit statuses, as the trial measured them; reading check
  runs is filed as a finding. Where a repository requires another app's checks,
  GitHub itself withholds the merge.
- Repositories of an organisation. The App is registered for the owner's
  personal account and installed there alone.
- Sending a pull request whose checks fail back into the build's repair loop. A
  failed check parks the merge and wakes the Mayor.
- Upstream contributions. This change prepares none.

## Constraints

- **The contract as it stands.** `weforge-forge [--forge <name>] [--repo
  <path>] <verb>` prints one line of JSON and exits 0 with a result, 3 with
  `{"refused": <reason>}` for a forge's decision the caller must resolve, or
  1 with `{"error": <message>}`. `state` returns `status` (`open`, `merged` or
  `archived`), `head`, `merged_commit` and `ci` (`pass`, `fail`, `pending` or
  `none`). The merged check passes a proposal the forge says is merged with a
  merged commit, whatever head it merged at, and publish's own confirmation
  after its merge still requires the tested head and `ci` of `pass` or `none`.
  Nothing a Radicle caller reads today changes; fields and arguments are only
  added.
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
- **What the trial measured, on 2026-11-12.** What the documentation left open
  was measured with the token on a private scratch repository, and its answers
  are stated where the design uses them. Every read and write the token made
  there was accepted but the two it was meant to be refused: a change of the
  repository's settings and a read of the Checks API. The trial ran with the
  fine-grained token of the first design; what the adapter reads through the
  App is measured by the App's trial (Parts, in order).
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
- **The identity.** weforge-commons' ADR 0033 records the operator's decision
  of 2026-11-18: on every forge the factory signs as itself and its owner as
  themselves, and on GitHub the factory is a GitHub App its owner registers and
  installs, acting with short-lived tokens from the App's key and never with
  the owner's login. On Radicle a worker on Babbie signs with Babbie's key, and
  ADR 0041 has since given a person's own factory that person's key, so a
  comment there may be the owner's and the factory's under one identity; the
  issue verbs therefore know the factory's comment by its author and its exact
  words together.
- **What GitHub's documentation says of issues, read on 2026-12-22.** GitHub
  lists pull requests as issues, told apart by the `pull_request` key. "Any
  user with pull access to a repository can create an issue." An issue's
  `state_reason` is `completed`, `not_planned`, `duplicate`, `reopened` or
  null, and is "ignored unless `state` is changed". Creating an issue where
  issues are turned off answers 410. The keywords `close`, `fix` and `resolve`
  in their forms, before `#<n>` or `<owner>/<name>#<n>`, link a pull request to
  an issue when it targets the default branch, and a merge then closes the
  issue unless the repository's owner has turned that off. Reading an issue
  needs the App's read of issues and every write its write, each open to an
  installation token. `GET repos/{o}/{r}/activity` filters by actor and by
  branch creation, and needs the read of contents; its page does not say how
  far back it goes.
- **What else is in flight.** `factory-definition` puts the city's word on
  whether the factory merges into `weforge-forge merge`; owner-merge's parts 5
  and 6, which end a build at its proposal and patrol the owner's word, are
  open, as are its GitHub parts 8 and 9; and `first-job-clear`'s patch 001d8c7
  amends this spec and its plan. This design builds beside the first two and
  takes in the third. `factory-machine` no longer stands before the private
  city, as the liaison read the operator's decision of 2026-12-21.
- **The build runs on `main` as it stands at the sling**, so a brief names its
  changes to a prompt or a skill by content, and the task applies them to the
  text it finds.
- **The programs and the pack move together.** This change alters the
  contract's verbs and the prompts that call them, so the city's pin moves to
  the merged pack only once its machine's installed programs are the merged
  ones, as `docs/delivery.md` requires.

## For the operator

Nothing waits on an answer. Eight answers here would have been yours, and stand
as the designer's until you say otherwise: numbers 1 to 8 of Answered from
silence. In short: a taken-up issue on GitHub gets a comment and no label;
issues are built after the private city's first job and before anyone else has
GitHub support; the factory's first App is the private city's, and Babbie's
waits until its workers can no longer become administrator; your approval of a
factory's pull request is taken from a real one; the boundary test's repository
is proposed to you; the App's settings are read in one place only; the private
city's App also holds the scratch repository until you delete it; and the
factory names its change on an issue you have already closed as completed.

One settled thing is worth a second look. The old GitHub token and the login
stored on Babbie are to go once Babbie's App has passed its check, which is now
further off. Nothing in this design reads either, so they could go at once,
and Babbie would hold no credential of yours for GitHub meanwhile. The design
keeps your order until you change it.

## Unverified repository claims (for the plan)

- `GET repos/{o}/{r}/activity`, filtered to branch creations, names the App's
  bot as the one who created a branch it pushed first, to an installation
  token. How far back it goes is not documented. (The App's trial.)
- Calls on issues other than creating one answer 410 where a repository's
  issues are turned off. The App cannot turn them off, so the trial does not
  measure it, and the adapter reads any 410 on these calls that way.
- What the adapter reads through an installation's token has the shapes the
  first trial captured with a person's. GitHub's pages say each call takes such
  a token. (The App's trial.)

## Mid-session asks

None

## Left to the plan

- What GitHub answers when a rule withholds a merge. Making a rule needs
  administration, which neither trial's identity carries. `merge` refuses it as
  `blocked` with GitHub's message, as it does every refusal of the merge call
  that is neither a moved head nor a conflict.
- How the doubles reduce the captured GitHub answers; how the two adapters
  share the environment's restoration and the reading of who counts; the
  one-path test's patterns; the names and numbers of the records.
- The module's options, the modes of its directories, and how the link is
  declared.
- Whether GitHub's newer, asynchronous merge call, which its page now
  recommends, is worth the change. The synchronous one is what the trial
  measured and what this design uses.

## Revisions

- **2026-11-12**, from the plan's trial: the credential, the settling time and
  the wait, the merge call's answers and refusals, and the first boundary test.
- **2026-11-18**, `factory-identity`: the factory as its own App in place of the
  operator's account; the minter, the registration, `create-repository`; the
  App's trial and the build's tasks for them. An outside review found eleven
  problems, nine of which the revision took and two of which the operator
  answered.
- **2026-12-22**, this one: issues, new throughout; the contract as `main` has
  it; one App to a factory with one settings file to an account, and a
  registration that resumes, which take in patch 001d8c7's amendments to this
  spec; the App's first use on the private city's machine; parts 8 to 10; what
  the first job needs; What it costs the operator; and the form of a derived
  spec, for which sections were moved and the older revisions' accounts
  shortened. Git holds them whole (c462db4 and before).

## Inputs

- The Mayor's charge of 2026-12-22 and the task that carries it, with the
  operator's decisions it holds and the liaison's reading of parity.
- weforge-commons' ADRs 0008, 0009, 0015, 0017 to 0023, 0032 to 0034, 0036, 0040
  and 0041, the proposed 0044 to 0046, and `CONTRIBUTING.md`.
- This repository's `src/forge.rs`, `src/bin/forge.rs`, `src/bridge.rs`,
  `src/merged.rs`, `src/hand.rs`, `src/pin.rs`, `src/close/` and
  `src/radicle_settings.rs`; publish's steps and the stacked worktree's; the
  `ship` and `radicle` skills; the Mayor's fragment; the README,
  `docs/delivery.md` and ADRs 0019 and 0020; and owner-merge's plan with its
  captures of GitHub's answers.
- The city's `first-job-clear` spec and plan, and this repository's open patch
  001d8c7.
- The first trial's record, 2026-11-12.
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
- GitHub's documentation as read on 2026-12-22, under the same address:
  `rest/issues/issues`, `rest/issues/labels`, `rest/repos/repos` (repository
  activities), `rest/authentication/permissions-required-for-github-apps`,
  `issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue`
  and
  `repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/managing-auto-closing-issues`.
