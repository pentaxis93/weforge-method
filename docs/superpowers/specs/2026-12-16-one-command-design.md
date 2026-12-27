# One command: the `weforge` command moves into the factory's repository, with the Hub's verbs under `hub`

Date: 2026-12-16. Status: approved on 2026-12-16 by the liaison as the
operator's envoy, read whole, after an outside review by a model of another
family, whose eleven findings are taken in. Nothing in it waits on the
operator. Designed in an envoy brainstorm: the liaison sat in the operator's
chair and answered where the operator's decisions and principles answer, and
each answer is recorded on the brainstorm's phase bead as the liaison's.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `one-command`. It is the move that `light-install`'s spec names as its
seam 8, and `light-install`'s build waits on this feature's build.

## Intent

WeForge has one command a person types, `weforge`. Today it belongs to the
Hub: it lives in the Hub's repository, its four verbs act on the public
service, and every release of the Hub builds and publishes it. The factory
release needs the same name for the factory. The operator decided on
2026-12-05 that there is one program of that name, that the factory holds its
top level, and that the Hub's verbs move under the noun `hub`.

This feature carries out the part of that decision that can be done before
the factory's verbs exist. It moves the command's source into the factory's
repository, where `light-install` can add the factory's verbs beside its
installer program. It gives the Hub's verbs their names under `hub`. And it
shows that the command can be released from its new home to every platform
it is released for today.

The quality it is judged by is that nobody notices the move who did not
mean to. A person who installed the command last month, a person who
installs it while the move is under way, and the release of the Hub that has
been waiting since November each come through it with what they had.

## Terms

- **The command**: the program `weforge`.
- **The Hub**: WeForge's public service, weforge.build with its seed, and
  the repository that holds its code, weforge-hub
  (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`).
- **The factory's repository**: weforge-method
  (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`).
- **The Hub's verbs**: what the command does today, `init`, `remove`,
  `status` and `tools`, each of which acts on the public service or on the
  Radicle tools a person needs for it.
- **A carried verb**: a top-level verb of the present command that goes on
  answering after the move, by doing what the verb under `hub` does and
  saying on standard error where it went.
- **The present command**: what a person has from `/install.sh` before the
  moved command's first final release: 0.1.0 today, and 0.2.0 once the Hub
  has cut it.
- **The pin**: the one commit of the Hub's repository from which the
  command takes the Hub's libraries.
- **A candidate**: a release whose version ends `-rc.N`. It is tagged,
  built, signed, published under its own version and registered, and it
  moves neither `latest` nor `/install.sh`.
- **The fold**: the release at which the names under `hub` reach people.

## The operator's decisions this feature carries

Each is recorded, with its date and reason, on the factory release's epic in
the city's scope.

| Decision | Reason | Source |
| --- | --- | --- |
| The release's `weforge` is one command, holding the present command's verbs and the factory's. Installing the factory updates the person's present `weforge` rather than standing beside it, and no second program of that name forwards to the first. | Two programs sharing a name, with what runs depending on the order of the person's search path and one forwarding to the other, is a fragile design; the fold was already planned before Release 1, and doing it first removes the interim. | 2026-12-05, 19:02Z |
| In the one command the factory holds the top level, and its report is `weforge status`. The public service's verbs move under one noun of their own. Each action word means one thing under every noun. A top-level `init` is left to the first run. | A command's names should map two axes, which system a verb acts on and what it does; in one flat list the choice of synonym carried the object. The top level belongs to what a person works with day to day, which for a WeForge user is the factory. | 2026-12-05, 20:04Z |
| The noun is `hub`: `weforge hub add`, which takes the place of `init`, `weforge hub remove` and `weforge hub status`. | It names which system a verb acts on, and is short and plain for a shared central place. `repo` names an object the factory also acts on, and `seed` already has a meaning in Radicle. The cost accepted: `hub` is a new public word. | 2026-12-05, 20:05Z |
| The shape of this feature. The command's source moves into the factory's repository. The Hub's verbs go under `hub`, `tools` among them. For one release the present top-level `init` and `remove` answer with a line naming the new verb, and the top-level `status` says where the Hub's went. On macOS it is the same command, and the factory's verbs say the factory is a Linux release. The public pages that name the present verbs change with them. The present command's release in flight is not stranded; a person on the present command keeps a working one throughout; the Hub's interface contracts stay where they are. | The shape follows from the three decisions above and `light-install`'s approved spec. It holds two readings of the liaison's from that spec, its 16 and 17: `tools` goes under the noun, and each action word means one thing from the fold on, so that a script calling `weforge status` for a repository's standing stops there with a line saying why. | 2026-12-05, about 20:19Z |
| This feature's design is an envoy brainstorm, with the liaison in the operator's chair. | The design's principles were settled by 2026-12-05, in the shape, the names and the constraints above. | 2026-12-16, about 11:52Z |

## Answered from silence

The liaison gave these answers where no decision or principle of the
operator's covers the point. The operator reads this section. Each is the
liaison's reading until the operator has read it.

1. **The Hub cuts 0.2.0 as it stands, a candidate proves the new home, and
   the names reach people with the factory release.** Before the command's
   source leaves, the Hub's repository cuts 0.2.0 final with today's flat
   verbs. The moved command's release path is shown by a candidate, which
   moves neither `latest` nor `/install.sh`. Its first final release, which
   moves `/install.sh`, the names and the public pages together, is the
   factory release's. Reason: the constraint that the Hub's 0.2.0 is not
   stranded is met most directly by cutting it, and it has waited since
   2026-11-01. The pages name the new verbs from the moment those verbs
   reach people, and this makes that moment one, where the names arrive
   with the factory that explains them. Publishing the moved command as a
   final release now would put before every person a top-level `status`
   that can only say no factory exists. Never cutting 0.2.0 with the
   command would tie a release of the Hub's services to this feature's
   build. The cost: people on 0.2.0, and not only a candidate's testers,
   meet the fold's line on `weforge status`. That is the cost the approved
   shape already took; this widens who meets it and not what it is.
2. **The factory repository's rename to `weforge` is a feature of its own,**
   after `factory-definition`'s and `light-install`'s builds have merged and
   before the factory release's first final release is cut. This feature
   proposes the amendment to weforge-commons ADR 0024 that moves it.
   Reason: ADR 0024's decision ties the rename to the command becoming the
   factory's first run, and only its consequences place it in the feature
   that moves the command, written when the two were one event. Under the
   first answer the command reaches people as the factory's at the factory
   release, so a rename before that release keeps what the record's reason
   asks for, and it rewrites the documents when nothing is in flight
   beneath them (The rename). Two conditions travel with it: the rename's
   feature exists before the first final release is cut; and whether the
   pack keeps the name `weforge-method` is a public name, which that
   feature brings to the operator through the liaison, and which neither
   feature settles alone.
3. **"The Hub's interface contracts stay in the Hub's repository" is read
   as the contracts of the Hub's own interfaces, so the command's contract
   moves with the command.** This is a reading of a recorded constraint,
   and a narrowing of it. The Hub's `contracts/` holds six documents. Five
   have one of the Hub's services, or every WeForge program, as their other
   party: the registry's wire, the registry, the service status, the
   observatory and the program conventions. The sixth is the command's own:
   its verbs, its report, its error codes, how it ends and its node runner.
   That one moves to the factory's repository with the program it
   describes. Its section on the `.weforge` directory, the files in a
   project that the Hub's services read, stays in the Hub as a contract of
   its own. Reason: what the approved shape decides is that the command
   leaves the Hub and the Hub keeps the interfaces its services stand on. A
   contract is the promise of whoever holds the program, so the command's
   promises are kept where the command is changed. Left whole in the Hub,
   the document would have the Hub specify a program it no longer holds;
   left there in part, one program's report and codes would be promised in
   two repositories under two version rules.
4. **The factory's repository takes up the command's version line at
   `0.3.0-dev`, and the candidate is `0.3.0-rc.1`.** Reason: a version is
   public text, and every release of the command a person was ever served
   has to sort below what comes from the new home. The Hub's last release
   of the command is 0.2.0. The renamed verbs break the command's contract,
   and before 1.0 a breaking change raises the minor version. The number
   the first final release carries stays the factory release's to choose.

## Goals

- The command's source is in the factory's repository, in one Cargo
  workspace with the pack's crate, and builds there for the four targets it
  is released for.
- The Hub's verbs answer under `hub` exactly as they answer today, and each
  top-level word means one thing.
- A person on the present command has a working command at every moment of
  the move, whether they installed it before the move or install it during
  it, and an install of the moved command over the present one keeps their
  repositories, their state and their node's unit.
- The Hub's 0.2.0 is released.
- The moved command is released once from its new home, as a candidate, by
  the path every later release will take.
- The Hub's repository keeps the contracts of its own interfaces, and its
  release no longer builds a program it does not hold.

## Non-goals

- **The factory's verbs**, the installer program, the receipt, and the
  command's build as a static file in the flake: `light-install`'s.
- **A top-level `init`**, and what `weforge hub add` does on a machine whose
  factory is on a new key: the first run's.
- **The first final release of the moved command**, its number and its
  signers; what `/install.sh` installs once the command is one; the new
  verbs on the public pages: the factory release's and the site's
  follow-up's (The seams).
- **The factory repository's rename**, and whether the pack's name follows
  it (Answered from silence, 2).
- **A change to what any of the Hub's verbs does.** They are moved and
  renamed. Nothing about their behavior, options, report or codes changes.
- **Publishing the Hub's libraries to a registry.**
- **The Hub's history in the factory's repository.** The source arrives as
  a copy that names where it came from.
- **One form for the version line across the repository's programs.** The
  command prints `weforge <version> (<commit>)`, as its contract has it;
  the pack's programs print `<program> <commit> <version>`. This feature
  leaves the difference as it is.
- **A machine that runs macOS.** The macOS archives are built, signed and
  type-checked, and are not run, as today.

## Anti-goals

- A moment at which `/install.sh` or `latest` names a release whose files
  are not all served.
- A final release of the moved command before the factory's verbs exist.
- One word that means two things by where it is typed.
- A second copy of the Hub's wire types or status document kept by hand.
- A change of the keys a person's install script already accepts that
  would make it refuse a release it accepted before, or accept a signer it
  refused.
- A unit, a node, a file or a registered repository left by a test or a
  check on the host it ran on, or on the live seed.
- A change to the command accepted in the Hub's repository after 0.2.0 is
  tagged.

## Constraints

- **The Hub's release practice is built around the command.** One version
  covers the Hub's repository. Every release builds four archives of the
  command, signs and publishes them on weforge.build whether or not the
  command changed, and registers them in a Radicle release record against
  the tag. Its tag check and its tagging command read the keys that sign
  releases from the install script. Each of these changes when the command
  leaves.
- **What is served today.** `https://weforge.build/releases/weforge/latest`
  names 0.1.0, and `/install.sh` is 0.1.0's script. 0.1.0 has `init`,
  `remove` and `tools`. The verb `status` exists in 0.2.0-rc.1 and on the
  Hub's `main`, and no final release has carried it. The Hub's `main` is at
  `0.2.0-dev`, thirteen commits past the candidate of 2026-11-01.
- **The command does not build outside the Hub's workspace today.** It
  depends by path on three of the Hub's libraries: `conventions`, the
  program conventions' code; `registry-api`, the registry's wire types; and
  `status-api`, the service status document. Its build script reads the
  workspace's root. Its tests use two more of the Hub's crates, a test
  fixture and a test site that builds the registry service. No package of
  the Hub's is published to a registry. weforge-infra already takes
  `status-api` as a source dependency from the seed's HTTPS address at a
  pinned commit.
- **A person's node starts from a unit the command wrote.** `init` writes a
  systemd user unit, or a launchd agent on macOS, whose command line is the
  installed file's path followed by the hidden verb `node-runner` and the
  profile. The command recognizes a unit as its own by that exact line.
- **Who signs.** The install script accepts an archive signed by a key
  between its allowed signers lines: the Hub repository's three delegates.
  Every archive served so far, 0.1.0's and 0.2.0-rc.1's, was signed by one
  of them, the build host's key. That key is the factory repository's one
  delegate.
- **The factory's repository has one version and a release form already.**
  `factory-definition`'s spec puts the version in the root manifest and
  makes a release one signed, annotated tag `releases/<version>`, and
  leaves to a later feature how the two repositories' version lines meet.
  The repository's identity has no rule that makes a tag canonical.
- **`light-install`'s plan builds on this feature.** It asks for the
  command's crate in one Cargo workspace with the pack's crate; the Hub's
  verbs under `hub` with the carried verbs as its spec's reading 17 gives
  them; a top-level `status` it can replace; the suites of the Hub's verbs
  runnable by name; and a command that still builds as one self-contained
  file for x86-64 Linux.
- **The seed gains a second product.** `light-install`'s plan has a part in
  weforge-infra, not yet built, that gives the factory's own files a path,
  `/releases/weforge-factory/`, and teaches the release record and the
  publisher a second product. The present command's path,
  `/releases/weforge/`, stays the command's. That part and this feature's
  part in weforge-infra change the same record and publisher.
- **The factory repository's check is written for one crate.** The flake
  reads the version from the root manifest's package table, gives the build
  its commit in a variable of the pack's own, and runs the pack's tests with
  the ignored ones included. The command's build script reads another
  variable and refuses a value that is not a commit ID; its conformance
  suite expects a build to name its commit; and its ignored tests are the
  native suites, which need Radicle's tools and a built registry. A test of
  the pack's also requires every relative link in the repository's
  documents to resolve.
- **The command is released under the MIT license,** and every archive
  carries the license's text, which the command's crate reaches by a link
  to the Hub repository's root. The factory's repository has no license
  file and names no license in its manifest.
- **Work is in flight on the same repositories.** `factory-definition`'s
  parts 3 to 6 are open in the factory's repository, and its part in the
  Hub's repository edits that repository's text.

## Approaches

The design turns on how the command, once it is in the factory's
repository, takes the three libraries that stay in the Hub's. Three ways
were weighed.

**A pin.** Chosen. The command depends on the Hub's libraries as source
dependencies on the Hub's repository at one commit, which the factory's
repository moves when it chooses. What is shared is contracts and data
structures, and the consumer decides when to take a newer one, which is the
condition under which sharing code across a repository boundary is advised
(library record, 1, 2 and 4). Its costs: a build of the factory's repository
that has not fetched the Hub's before needs the seed reachable; and a change
that spans both repositories is two patches and a move of the pin, never one
commit.

**A copy** of the three libraries, kept in the factory's repository. No pin
and no fetch. Declined: the wire types and the status document are what the
Hub's services enforce, and a copy of them drifts with nothing to say so. A
copy suits code that is static and will not change (library record, 3), and
these are the code most likely to.

**The libraries move with the command,** and the Hub depends on the
factory's repository for its own wire types. Declined: it turns the
dependency around, so that the services that keep a contract would take its
code from a repository that only uses it.

## Design

### The order

The feature is six parts and a deploy. Their order is fixed by two rules:
the command's source always has a home, and nothing served is ever
withdrawn.

1. **The Hub cuts 0.2.0.** The Hub's repository rehearses the release
   build, sets its version to 0.2.0, merges and tags it, builds the four
   archives from the tag and qualifies them, by its release guide as it
   stands.
2. **The command comes into the factory's repository:** the workspace, the
   crate, its documents, its release scripts and its checks; the verbs
   under `hub`; the command's contract; the version line.
3. **The command leaves the Hub's repository,** once part 2 is on the
   factory repository's `main` and 0.2.0 is published. Its release guide is
   rewritten for a repository that releases no program to people.
4. **weforge-infra's release record and procedure** learn that a version of
   the command can be tagged in the factory's repository. This part waits
   on no other feature. `light-install`'s part in weforge-infra changes the
   same record and publisher, and whichever of the two merges second is
   built on the first.
5. **weforge-commons** takes the record that amends ADR 0024.
6. **weforge-explorer** corrects one sentence of the Pages guide when 0.2.0
   is published (The delivery and its checks).

Then the deploy: 0.2.0 is published and registered, which can begin as
soon as it has qualified; the factory repository's identity gains its rule
for tags; the candidate is cut, built, published and registered; and the
delivery's checks run. The candidate
takes the whole path a release takes and stops short of being what people
get, which is how a new path is shown to work before anyone depends on it
(library record, 11).

Part 2's copy waits until 0.2.0 has been built from its tag and has
qualified. A tag never moves, so a fault found in the build or the
qualification is mended by a 0.2.1 from the Hub's repository, and the copy
has to be made from the last release of the command that the Hub makes,
whichever version that turns out to be. The release build is rehearsed
before the tag for the same reason: thirteen commits lie between the Hub's
`main` and the last build of its archives. Part 3 waits further,
until that release is published, so that the Hub's repository can still
mend what it has served until the moment it is served whole.

From the tag of that release the Hub's copy of the command takes no further
change, so that the copy made from that commit is the whole of it. Between
part 2 and part 3 the source is in two places, and the factory's is the one
that is changed.

### The Hub's 0.2.0

The Hub's release guide is followed as written: a rehearsal of the release
build, which the guide asks for when the build has changed since the last
release; the version and the changelog's date in a patch; the everyday
checks and the native suites; the merge; the signed tag; the four archives
built from the tag and signed on the build host; the qualification in a
clean container against the live seed; the hand-off to weforge-infra; the
publication; and the registration of the archives in the release record.

It is a final release, so `latest` and `/install.sh` move to it. From then
until the fold, a person who runs the one line from the site gets 0.2.0,
with the four flat verbs. 0.2.0 is the last release whose command comes
from the Hub.

Whether the production seed is also moved to run 0.2.0's registry and
observatory is weforge-infra's own decision, as its guide says: the seed
need not run every release, and the command and the seed fit by the wire
contract both speak. This feature does not move the seed's pin.

### The command in the factory's repository

**One workspace.** The factory's repository becomes one Cargo workspace. The
pack's crate stays at the root, with its programs, unchanged. The command's
crate is the directory `weforge/`, with the package and the program both
named `weforge`. `light-install`'s crate, `install/`, joins the same
workspace later, and the command can then depend on it by path.

**The source arrives as one copy.** One commit copies the command's crate
from the Hub's repository at the commit 0.2.0 is tagged on, and its message
names that commit. The two histories therefore join at a tag anyone can
read, and a reader who wants the command's earlier history reads the Hub's
up to that tag.

**What comes with it** is everything that exists for the command alone:

- its README and its documents: the product specification, the roadmap
  and the testing guide;
- its release scripts and their tests: the install script, the build of
  the four archives in a container, with the macOS SDK archive that build
  links against, and the registration in the release record;
- the check that type-checks and lints it for macOS;
- the release guide's account of building, qualifying, handing off and
  registering a release of the command, rewritten as the factory
  repository's.

**The license.** The command keeps the license it is released under. The
MIT license's text becomes a file of the crate's own, `weforge/LICENSE`, in
place of the link; the crate's manifest names the license; and the release
build puts that file in every archive. The factory repository's own license
is not this feature's: the check of licenses is the factory release's
(`light-install`'s seam 3).

**The documents' links.** The command's documents and its contract link
today to files that stay in the Hub's repository. Each such link becomes a
citation of the Hub's repository by its ID and the file's path, and each
path inside the crate follows the crate to `weforge/`, so that the
repository's check of its documents' links holds.

**The lints.** The command keeps the lint levels it is written to, in its
own manifest. The pack's crate is held to nothing new.

**The build script** records the commit a build comes from, by the
conventions library's stamp, as today. The paths it watches are the new
workspace's manifest and lock file.

**The repository's check.** `nix flake check` builds the command and runs
its everyday suite, the one the Hub's everyday checks ran. Four things hold
of how it does so:

- The command's native suites stay ignored and are not run by the check,
  which goes on running the pack's ignored tests as it does today. They
  are run by name, with Radicle's tools, before a release.
- The pack's package holds the pack's programs and never `weforge`: the
  factory ships the command at a place of its own, which `light-install`
  gives it, and no session's path has it.
- The command's build is given its commit by the variable its build script
  reads, wherever the flake knows the commit. `nix flake check` passes on a
  tree with uncommitted changes too, where the flake knows none; how the
  conformance suite's expectation of a commit is met there is the plan's.
- The flake's build names the hash of the Hub's source at the pin, so a
  build in the sandbox fetches nothing unnamed.

The checks that need Git's history, a version against the release tags and
a tag against its signers, cannot run in the check's sandbox, which has no
history. They stay commands run from a checkout, named in the repository's
instructions beside `nix flake check`, as they are in the Hub's.

A static build of the command as a flake output is `light-install`'s, and
this feature adds none.

**The toolchain** is the factory repository's, which is one patch release
ahead of the Hub's. The release build's container follows it.

### The Hub's libraries, by a pin

The command depends on `weforge-conventions`, `weforge-registry-api` and
`weforge-status-api` as Git dependencies on the Hub's repository, fetched
from the seed's HTTPS address,
`https://seed.weforge.build/zyT4ocmuv2yx1aT2B9CQVwtVoFzr.git`, each at the
same commit. Its tests take the Hub's test fixture and its registry test
site the same way.

The first pin is the commit 0.2.0 is tagged on, so the moved command begins
from exactly the libraries the present command was built with.

A check holds every dependency on the Hub's repository, in the manifest and
in the lock file, to one commit. A pin that moved for one library and not
for another would build a client from two states of one contract.

Moving the pin is a change to the factory's repository like any other. It
is made when the command needs something newer of the Hub's, and the suites
below are what it has to pass.

### The tests across the boundary

Two of the command's suites test its registry client against the Hub's
registry. Both are tests of the command's code and move with it.

- **The contract suite** runs the client's transport and its reading of
  replies against the registry's own router, served in the test's process.
  It runs in the everyday checks. In the factory's repository it takes the
  registry test site by the pin, so it holds the client to the registry at
  the pin, and a move of the pin is when the client meets a newer registry.
- **The native suite** runs the built command against the built `registry`
  program with disposable Radicle nodes. It takes the registry program's
  path from its environment, as today, and is run by hand before a
  release.

Before the move, a change to the registry that broke the client failed in
the Hub's everyday checks. After it, a change in the Hub does not run the
client's tests unless something makes it. So the Hub's release keeps both
suites as a requirement: before a release is merged, both run from a
checkout of the factory's repository, with the Hub's crates taken from the
Hub's own tree in place of the pin. The Hub's command that runs the native
suite today takes that checkout's path and runs both. Three things make
that run possible and harmless: the command's dependencies on the Hub name
no version, so that a later version of the Hub's libraries still takes the
pin's place; all of them, the two test crates included, are replaced
together, so that no library is built twice from two states; and the run
resolves its dependencies outside the factory checkout's lock file, which
it leaves as it found it.

The two repositories then hold the boundary from both sides. The consumer
states what it expects and holds itself to the provider at its pin; the
provider runs the consumer's expectations against itself before it
releases (library record, 1 and 5). What this does not catch is a change to
the Hub's `main` between releases, which reaches the client when the pin
moves or the Hub next releases, whichever is first. The production seed
runs releases, so nothing a person's command talks to changes in between.

### The verbs

| Typed | What it does | For how long |
| --- | --- | --- |
| `weforge hub add`, `hub remove`, `hub status`, `hub tools` | What `init`, `remove`, `status` and `tools` do today, with the same options, report and error codes | From this feature on |
| `weforge init` | Answers as `hub add`, after one line on standard error that names the new verb | Until the first run's `init` takes the name |
| `weforge remove`, `weforge tools` | Answer as `hub remove` and `hub tools`, with that line | Through the moved command's first final release; the release after it drops them |
| `weforge status` | The factory's report. Until `light-install` writes it, it fails with one line: no factory is installed, and a repository's standing on the Hub is `weforge hub status` | Until `light-install` replaces it |
| `weforge node-runner` | Unchanged, and hidden from the help | Stays |

**The carried verbs.** A release that renames a public name carries the old
one beside the new in the same program for a stated time, and tells the
person who used it (library record, 6 and 9). `init`, `remove` and `tools`
each take the same arguments as before and do what the verb under `hub`
does. Their line goes to standard error in every mode, so what they write
to standard output, the JSON report included, is what the new verb writes.
That holds for the report's `resume` member too: it names `weforge hub add`
whichever verb was typed, since that is the invocation that continues the
run from here on. The line is written when a carried verb runs. A request
for its help and a usage failure write what the new verb would write, and
no line, since the program conventions keep standard error empty there. A
script that calls a carried verb keeps working, and its log says what to
change.

`tools` is carried exactly as `remove` is. The handover left it open, and
it follows from the reason that carries `remove` and `init`: a line naming
the new verb is what carries a person's habit. The factory takes neither
word.

No more than two generations of a name are carried, and only for a stated
time (library record, 8): `remove` and `tools` are dropped in the release
after the first final one, and `init` passes to the first run.

**The top-level `status`** is the factory's from this feature on, and until
`light-install` writes the factory's report it has nothing to report. It
fails. It does not answer with a report of another shape, because a name
that keeps answering while it means something else breaks a caller without
telling it (library record, 7). A script that asked for a repository's
standing stops and reads why:

- with no argument, or with `--json`, on Linux, it writes the command's
  report with a new error code, `no-factory`, and exits 1. The message
  says that no factory is installed on this machine, and that a
  repository's standing on the Hub is `weforge hub status`;
- on macOS it writes the report with the code the contract already has for
  a platform that cannot support an operation, `unsupported-environment`,
  and exits 1. The message says that the factory is a Linux release, and
  names `weforge hub status` the same way;
- given the Hub's arguments, a repository ID or `--timeout`, it is a usage
  failure, exit 2 with the code `invalid-input`, whose message names
  `weforge hub status`.

**`node-runner`** stays at the top level, hidden, with the command line it
has. A person's node starts from a unit that names the installed file and
this verb, and the command recognizes its own unit by that exact line. An
install of the moved command over the present one must find those units
still its own, so the line does not change. It is the one top-level word
that is neither the factory's nor carried, and it is no part of what a
person types.

**The help.** The top-level help lists `status` and `hub`, and lists
`init`, `remove` and `tools` each with where it went. `weforge hub --help`
lists the four verbs with the help they have today.

**The words the command prints.** Every text the command writes that names
a verb names the new one: a report's next steps and its `resume` member,
the reasons in its messages, the message of a usage failure, which today
points at `weforge init --help`, and the install script's closing line,
which says to run `weforge hub add`.

### The contract

The command's contract moves to the factory's repository with the program
(Answered from silence, 3) and is rewritten there for the verbs above. It
states the four verbs under `hub`; the carried verbs and how long each is
carried; the top-level `status`, with its error code; the report; the error
codes; how a command ends; and the node runner. It goes on citing the
program conventions, which stay in the Hub's repository and which the
command's conformance tests go on holding it to.

The Hub keeps a contract for the `.weforge` directory, made from the
section of the present document that describes it: the files in a project
that the Hub's services read. The Hub's five other documents do not move.
The conventions keep their table of programs by mode and point to the moved
contract for the command's verbs.

The Hub's rule, that a change which breaks a contract raises its minor
version, no longer reads the command's contract. The factory's repository
takes the same rule for it: before 1.0, a change that breaks the command's
contract raises the minor version, and any other change the patch version.

### The version line

The factory's repository has one version, in its root manifest, and a
release is one signed, annotated tag `releases/<version>`
(`factory-definition`'s spec). That version is 0.1.0 today, and no release
of the repository has been made. With the move it becomes `0.3.0-dev`
(Answered from silence, 4), and the pack's crate and the command's both
inherit it from the workspace.

The grammar is the Hub's: `X.Y.Z`, `X.Y.Z-dev` or `X.Y.Z-rc.N`. A tagged
commit is the last at its version, so the first change after a candidate
returns to `-dev`. The checks that hold a version to this grammar, a
changelog's top heading to the version, and a tag to the signers come over
from the Hub with the release scripts, since the same rules now bind this
repository. The factory's repository gains a changelog at its root, whose
first heading is the version of the move and whose first entry says what
changed for a person on the present command: the verbs.

The candidate this feature cuts is `0.3.0-rc.1`. A candidate reserves the
right to break before the final release (library record, 9), so
`light-install` can replace the top-level `status` and add its verbs
without a further raise. The number the first final release carries is the
factory release's to choose: 0.3.0, or another above the candidate.

### Signing and what a person trusts

The moved command's archives are built on the same host and signed with the
same key as every archive served so far. An install script a person already
has therefore accepts them, and no person's trust changes hands. The
library held nothing on changing a set of trusted keys, and this design
needs no such change.

The moved install script carries the keys of the factory repository's
delegates, which today is the build host's key alone. The Hub's two other
delegates' keys leave it: they are not delegates of the factory's
repository and could not make one of its tags canonical. That narrows what
a new script accepts and widens nothing. The script's header and its
address for reporting a problem name the factory's repository.

The script stays the one thing trusted for the address it came from, and a
script fetched and run in one line can be altered at its source and go
unnoticed (library record, 10). This feature changes nothing about that,
and adds no new address: the candidate's script is served under the
candidate's version, and `/install.sh` is not touched.

Which signers the factory release names is that release's
(`light-install`'s seam 3).

**The rule for tags.** For a tag of the factory's repository to be
canonical, its identity gains the rule the Hub's has: a tag pushed by a
delegate is canonical. It is one revision of the identity, signed by its
delegate, made in the deploy before the candidate is tagged.

### Recording and publishing

The path and the procedure stay. The moved command's files are served under
`/releases/weforge/<version>/`: the four archives, each with its checksum
and signature, and the install script with its own. weforge-infra publishes
them by its present procedure, from a hand-off issue that names the
version, the tag, the commit and every file's SHA-256. The archives are
then registered in a Radicle release record against the tag, which is now
on the factory's repository.

weforge-infra changes in three places:

- its release record says which repository a version's tag is in: the
  Hub's for 0.1.0, 0.2.0-rc.1 and 0.2.0, the factory's from 0.3.0-rc.1;
- its publisher accepts, for each version, the keys of the delegates of
  the repository that version's tag is in: the Hub's three for the Hub's
  versions, 0.2.0 among them, and the factory's from 0.3.0-rc.1. The keys
  it accepts for the Hub's versions do not narrow, and the rule that its
  signers match the install script's is kept version by version;
- its operations guide says that a hand-off for the command comes from the
  factory's repository, and where the script whose signers it must match
  now lives.

Publishing a version is, in weforge-infra's procedure, more than one
command: the version and its files' digests are recorded in a patch to
weforge-infra, which is merged and deployed to the seed's host, and only
then does the publisher run. The deploy of this feature therefore carries
two such rounds, one for 0.2.0 and one for the candidate, and the second
comes after part 4 has merged.

The factory's own files, the factory's script and a release's statement,
have their own path and their own signature namespace, and are
`light-install`'s and the factory release's. Nothing here touches them.

### The Hub after the command leaves

Part 3 removes from the Hub's repository the command's crate, its release
scripts with their tests, and its macOS check, and raises the Hub's version
to `0.2.1-dev`: the first change after a release raises the version, and
this one breaks none of the Hub's contracts.

A release of the Hub is from then on the signed tag and the seed's deploy
from the tag, with no archive built, signed or published. Its release guide
is rewritten to that. Whether a release also registers a release record
with no files, as the two seed releases made before the Hub had one
version do, is left to the plan. Its tag check and its tagging command read the
delegates' keys from a file of the Hub's own, where they read them from the
install script today. The tag check reads the keys as they stood at a tag's
commit, so for the tags up to the last release that carries the command it
goes on reading them from the install script at that commit. The command
that runs the native registry suite takes a checkout of the factory's
repository (The tests across the boundary).

Everything in the Hub's repository that names the command's crate, its
scripts, its macOS check or its contract is brought level in the same part.
A search found these, and the list is what a search found, not a checklist:
the repository's instructions, whose checks run the macOS check and whose
delivery line has the Hub build and sign the command; the contributors'
guide; the conventions, which link to the command's contract; the registry
wire contract, whose table of tests names the command's contract suite; and
the test that holds the list of programs that stamp their build.

The Hub's guides that tell a person how to use the released command, its
README, the registry's guide and the releases service's guide for
publishers, keep today's verbs. Those are the verbs `/install.sh` serves
until the fold, and the guides change with the fold (The seams, 1).

### The delivery and its checks

These are the deploy. Each is a run whose evidence is kept.

1. **0.2.0 is published,** with the qualification and the install script's
   tests its release guide asks. `/install.sh` serves its script and
   `latest` names it, each read back from the public address. With it,
   weforge-explorer's guide to Pages, which says that `weforge status`
   ships only in the candidate and that the release is 0.1.0, is corrected
   to name 0.2.0, since the publication is what makes that sentence false.
2. **The candidate is released.** `0.3.0-rc.1` is built from its tag for
   the four targets, signed, published under its version and registered.
   `latest` and `/install.sh` are read back unchanged.
3. **A clean install of the candidate,** by the candidate's own script, in
   each distribution the install script is tested in: Debian 12, Ubuntu
   22.04 and 24.04, Fedora 44 and Alpine 3.22. In one of them, as the
   release's qualification does today, the installed command runs
   `weforge hub add` and `weforge hub remove` against the live seed, and
   `weforge status` fails with its line.
4. **An install over the present command.** A machine has 0.2.0 from
   `/install.sh` and a repository added with `weforge init`. The candidate
   is then installed by the script that person already has, 0.2.0's, asked
   for the candidate by name. After it, `weforge hub status` reports the
   repository, and the carried `init` and `remove` answer with their line.
   This run shows three things at once: the present script accepts what
   the new home signs; the moved command reads the state the present one
   wrote; and a person's habits still work.
5. **The platforms, said as they are.** Linux on x86-64 is run. Linux on
   ARM64 is run under emulation where the build host has it, and the
   hand-off says whether it did. The two macOS archives are built, signed
   and type-checked and are not run, since there is no Mac to run them on;
   the install script goes on warning a person on macOS of that.

That a unit 0.2.0 wrote stays the command's own is held by a test in the
command's suite, which reads a unit as 0.2.0 writes it. The containers
these runs use have no user session in which a unit could start.

### Nothing left behind

An open finding records a development build of the command that left an
enabled user unit running a node on the city's own host. No test or check
of this feature leaves a unit, a node, a file or a registered repository
behind.

- Every run of the delivery that installs or runs the command happens in a
  container made for that run, with a home of its own inside it. The
  container is removed when the run ends, so the command's files, its
  state, any node it started and any unit it wrote end with it. No run
  executes the command in the build host's own account, and none is given
  that account's home or Radicle profile.
- The runs add their repository with the option that registers no startup,
  as the release's qualification does today, so no unit is written even
  inside the container.
- The test that a unit 0.2.0 wrote stays the command's own reads the
  unit's text and starts nothing.
- The command's suites keep the rule the Hub's contributors' guide states:
  temporary and explicit profiles, and never an operator's own. Under
  `nix flake check` they run where there is no home to reach, so a test
  that reached for one fails there.
- Each run reads the build host's user units and listening ports at its
  start and at its end, and fails if a unit named for the command's node,
  or a node, is there at the end that was not at the start. Its evidence
  carries both readings.
- The throwaway repositories the runs add on the live seed are removed by
  the run itself, with `weforge hub remove`, and the run fails if the seed
  still reports one.

### The rename

ADR 0024 places the factory repository's rename to `weforge` in the feature
that moves the command. It leaves this feature (Answered from silence, 2).
What argues for a feature of its own is what the rename is made of and what
is in flight under it.

- The rename changes the Radicle project's name and its GitHub mirror's,
  which hold one name on both forges. The repository's ID does not change.
- Every document that names the repository by its old name is brought
  level in the same feature, by ADR 0024's own rule. In the factory's
  repository the word stands on about 900 lines of 150 files outside the
  dated records, and most of those uses are not the repository's name: the
  word is also the pack's name, the prefix of its skills and agents, the
  `gc weforge-method` commands, the rig's name and path, a label in the
  planning store, and the Cargo package. Each line has to be told apart,
  and whether the pack keeps its name is a decision no record holds.
- `factory-definition`'s parts 3 to 6 are open in the repository; part 6
  rewrites the README, the delivery document and the roadmap; and every
  brief of its plan and of `light-install`'s names the repository and the
  rig by the present name.
- Under this design the feature publishes a candidate only. Until the
  first final release no public text but the candidate's script names the
  repository, and it names it by an ID that does not change.

### The seams

This feature ends where another's work begins in five places.

1. **The factory release** makes the moved command's first final release,
   which moves `latest` and `/install.sh`. In the same act the public pages
   and the Hub's guides take the new verbs: weforge-explorer's
   `src/marketing/GetStarted.svelte` and `RepoGrid.svelte`, which show
   `weforge init`, and its guide to Pages, `src/marketing/docs/pages.md`,
   which names `weforge status`; and the Hub's README, `docs/registry.md`
   and `docs/releases.md`. This feature changes none of the verbs they
   name. The release chooses the version's number and names the signers.
2. **The release after that one** drops the carried top-level `remove` and
   `tools`.
3. **The rename of the factory's repository** is a feature of its own,
   after `factory-definition`'s and `light-install`'s builds have merged
   and before the first final release is cut. It brings the question of
   the pack's name to the operator through the liaison.
4. **`light-install`** receives the command's crate at `weforge/` in one
   workspace with the pack's crate; the top-level `status`, which it
   replaces with the factory's report, and with it the two codes that
   `status` answers by, `no-factory` and, on macOS,
   `unsupported-environment`, which are in the command's contract for its
   other factory verbs to use; the suites of the Hub's verbs, which
   `cargo test -p weforge` runs; the line a factory verb says on
   macOS, which it widens from `status` to every factory verb; and the
   release build of the four archives, beside which it adds the flake's
   static build. The first run receives the carried `init`, and owes a
   person who meant the Hub's a line saying where it went, as
   `light-install`'s spec already asks of it.
5. **`factory-definition`'s two parts on the word,** one in the factory's
   repository and one in the Hub's, read text the command prints.
   Whichever lands after the move reads the command where it then is: the
   Hub's part finds no command to read, and the factory's part reads it.

### The records

- **weforge-commons**, one record, Proposed. It amends ADR 0024: the
  `weforge` command moves into the factory's repository ahead of the
  factory's first run; the factory's repository takes the name `weforge`
  in a feature of its own, before the factory release's first final
  release; the command's contract moves with the command, and the Hub
  keeps the contracts of its own interfaces; and the factory's repository
  takes up the command's version line. Each entry is marked as the
  liaison's reading until the operator has read Answered from silence. The
  same part brings level the contributors' guide's example of a
  repository's checks on the forge, which names the Hub's macOS check.
- **weforge-method**, one record in the pack's series, for the mechanism:
  the repository is one Cargo workspace; the command takes the Hub's
  libraries by one pin, and both repositories run the suites that cross
  it; the version is the workspace's, beginning at `0.3.0-dev`, which
  amends ADR 0002's first version and tag form to the release form
  `factory-definition` set.
- **weforge-hub** records, in its changelog and its release guide, that
  0.2.0 is the last release that carries the command.

## Library

The need: how a command-line program should take interface libraries that
stay in the repository it leaves, where the tests of the client against the
real service live after the move, how its public verb names are retired, and
how its release is staged from a new home, answered as options with their
conditions, to settle this feature's architecture and delivery.

The reference library was read, by two delegated readings at the depth of a
decision. The record holds the passages cited, at
`pentaxis93-library: citations/weforge-method/2026-12-16-one-command-design.md`.
Where this design's judgment rests on a passage, the text says so by the
passage's number in the record, and the judgment is the design's own.

The library held nothing adequate on three points, and the record lists the
terms searched for each: changing the set of keys a person trusts for
signed files; carrying a version line across a change of source repository;
and choosing among a Git pin, a registry and a vendored copy for a shared
library. What this design says on those is its own.

The record lists five corrections to the catalog.

## Parts

One or two for each repository, and the deploy. The plan settles the tasks
in each.

- **weforge-hub**, first part: the release of 0.2.0, as far as its
  archives built and qualified.
- **weforge-method**: the workspace; the command's crate, documents,
  release scripts and checks, its license file and its documents' links;
  the flake's build and check of the workspace; the pin and its check; the
  verbs under `hub`, the carried verbs and the top-level `status`; the
  command's contract; the version line, its checks and the changelog; and
  the pack's record.
- **weforge-hub**, second part: the command, its release scripts and its
  macOS check removed; the contract for the `.weforge` directory; the
  release guide rewritten; the tag check's keys in a file of the Hub's
  own; the native suite's command taking a checkout of the factory's
  repository; and every document and check that names what left.
- **weforge-infra**: the release record's repository for each version, the
  publisher's signers by that repository, and the operations guide.
- **weforge-commons**: the record that amends ADR 0024, and the
  contributors' guide's example.
- **weforge-explorer**: the one sentence of the Pages guide, at 0.2.0's
  publication.
- **The deploy**: 0.2.0 published and registered; the factory repository's
  rule for tags; the candidate cut, built, published and registered; and
  the delivery's checks.

## Completion

The feature is complete when:

- the command builds and passes its everyday suite in the factory's
  repository at the commit that merges, and `nix flake check` passes
  there;
- the Hub's repository holds no copy of the command, and its checks pass
  without it;
- `https://weforge.build/releases/weforge/latest` names 0.2.0, and
  `/install.sh` is 0.2.0's script, and the site's guide to Pages names
  0.2.0 as the release that carries `weforge status`;
- `0.3.0-rc.1` is served under its version, registered in the factory
  repository's release record, and `latest` and `/install.sh` are
  unchanged by it;
- the delivery's five checks are run and their evidence is published, and
  each run's two readings of the host show nothing left;
- the two records are written, and each reading in the weforge-commons
  record is either confirmed by the operator or still marked as a
  reading.

## Left to the Mayor

- **The rename of the factory's repository** is opened as a feature of its
  own, placed after `factory-definition`'s and `light-install`'s builds
  and before the factory release's first final release (The seams, 3).
- **The factory release's handover** takes its seam: the first final
  release, the pages and the Hub's guides (The seams, 1).
- **The carried `remove` and `tools`** are filed to be dropped in the
  release after the first final one (The seams, 2).
- **`light-install`'s build** takes the paths this spec fixes: the crate at
  `weforge/`, and `cargo test -p weforge` for the Hub's verbs.
- **The edge between the two features.** What `light-install`'s part 3
  waits on is this feature's part 2 merged, as its plan says, and not this
  feature's deploy. Its part in weforge-infra waits on nothing of this
  feature's, and this feature's part there waits on nothing of its. The
  edge in the store is placed to say so, so that neither feature waits on
  the whole of the other.
- **The open finding on a development build's unit** is not closed by this
  feature. This feature's tests and checks leave nothing behind; the
  finding also asks that the command write a unit only from an installed
  build, which changes what a verb does and is that finding's own work.
- **The acts of the deploy that need a person's hand** are named by the
  plan from the two guides: the Hub's release guide and weforge-infra's
  operations guide.

## Left to the plan

- **How the flake builds a workspace with Git dependencies**; how it reads
  the version from the workspace's table, with the pack's test of that
  line; how it keeps `weforge` out of the pack's package and the command's
  ignored tests out of the check; how the command's build is given its
  commit, and how the conformance suite's expectation of one is met on a
  tree with uncommitted changes; and which of the command's everyday tests
  need a tool in the check's sandbox.
- **Whether the macOS type-check can run inside `nix flake check`**, with
  the target's standard library from the flake's own toolchain, or stays a
  check run by name.
- **The form of the check that holds the pin to one commit**, and of the
  version and tag checks that come over from the Hub's `xtask`.
- **How the Hub runs the factory repository's two suites against its own
  tree**: the mechanism by which the pin is replaced by a path for that
  run, and by which the factory checkout's lock file is left untouched.
- **How the release build's container reaches the pin**: its image has no
  Git today, since every library it built was in the archive of the tag,
  and the Hub's libraries now come from a Git repository.
- **Where the release build's scripts sit** in the factory's repository,
  beside or under the command's crate, and how the release build's
  container follows the repository's toolchain.
- **The exact wording** of the carried verbs' line, the top-level
  `status`'s message on each platform, and the help.
- **The file in the Hub** that holds its delegates' keys for the tag
  check.
- **Whether the Hub's release still registers a record with no files**, or
  the tag alone is its release, after reading what weforge.build's count
  reads.
- **The form of the release record's entry for a version's repository** in
  weforge-infra, and how its part is ordered after `light-install`'s.
- **Whether ARM64 emulation is on the build host** for the delivery's
  runs.
- **The order of `factory-definition`'s parts on the word and this
  feature's parts**, with the Mayor.

## Inputs

- The liaison's handover of 2026-12-05, on this feature's epic in the
  city's scope, and the operator's decisions of 2026-12-05 and 2026-12-16
  on the factory release's epic and this feature's.
- The liaison's answers of 2026-12-16, on the brainstorm's phase bead.
- The outside review of 2026-12-16, with its triage on the brainstorm's
  phase bead.
- weforge-commons ADRs 0024, 0036 and 0038, and its `CONTRIBUTING.md`.
- weforge-method,
  `docs/superpowers/specs/2026-12-04-light-install-design.md`: the command,
  Answered from silence 13 to 17, the upgrade and the seams; and
  `docs/superpowers/plans/2026-12-05-light-install.md`: its part in
  weforge-infra, its task 3.4, and what it asks of this feature.
- weforge-method,
  `docs/superpowers/specs/2026-11-13-factory-definition-design.md`, as commit
  `166727d2` holds it: the version and the release's form; and ADRs 0001 and
  0002 of the pack's series.
- The Hub's repository at the head of its `main` on 2026-12-16:
  `docs/release.md`, `release/install.sh`, the command's crate with its
  manifest, build script and tests, `contracts/`, `CONTRIBUTING.md`, the
  changelog and `xtask`.
- weforge-infra: `docs/operations.md`, "Publish a weforge release", and
  the release record.
- weforge.build as served on 2026-12-16: `latest`, `/install.sh`, and the
  signatures of the x86-64 Linux archives of 0.1.0 and 0.2.0-rc.1.
