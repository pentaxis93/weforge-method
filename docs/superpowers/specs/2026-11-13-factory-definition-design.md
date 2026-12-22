# The definition: WeForge's factory as one flake, a city made from its template, and the line between Gas City, the product and its owner

Date: 2026-11-13, amended 2026-11-16 and 2026-12-22. Status: approved by the operator on
2026-11-16 as amended in a second brainstorm, before its build, after two
outside reviews and a round of changes for each. It was first approved on
2026-11-13 and revised that day from the plan's spike. Home: weforge-method,
which this feature makes the factory's repository. Slug:
`factory-definition`. The first work beneath the capability
`one-command-install`, on the route to the factory release. The amendment of
2026-12-22 is `merged-is-running`'s, whose design was approved that day and
gives the reasons in its section 1: this city's pin follows by itself until
the cutover, the timer waits for the host's lock, and the last restart may be
Babbie's own restart deploy (The upgrade and a release; Babbie's move). This spec was kept
in weforge-commons, on the branch `factory-definition`, beside the records it
proposed, until the planning session carried it into the home, where it
replaced the copy of 2026-11-13.

## Intent

A person cannot install WeForge's factory today, for two reasons. The first is
that the factory is not one thing. Read on Babbie on 2026-11-13:

- **What builds it is spread over four repositories.** weforge-method holds
  the WeForge pack and its twelve programs. pentaxis93-nix-config, the
  operator's own repository, holds Gas City with its patch, `bd`, Dolt, the
  two harnesses and the supervisor's unit, beside the operator's shell, keys
  and tailnet. weforge-infra builds Babbie and pins that configuration. The
  city's repository holds `city.toml`, the pack pins and a Mayor's prompt
  that name the operator's paths, hosts and secret files.
- **The pins disagree.** Babbie's programs were built from one commit of
  weforge-method, the city's pack was pinned at another, and `main` was at a
  third. `bd` and Dolt are pinned twice, in pentaxis93-nix-config and in
  weforge-method's `nix/beads.nix`.
- **A new program takes three repositories to deliver.** That morning
  `weforge-capacity` reached Babbie by a merge in weforge-method, a moved
  input in pentaxis93-nix-config, a moved pin in weforge-infra, two patches,
  a check in each and a restart of Babbie from a workstation, which is a
  proposal to the operator with a deadline. The city's pack pin moved
  separately again.
- **The repository set has grown by accretion.** Two repositories carry the
  name `weforge`, and neither is the factory: one holds the Hub's command and
  seed programs, the other is the city. Five live or historical repositories
  appear in no list.

The operator, on 2026-11-13: "we have attic repositories, we have the
functionality split in several different ways, and I have the feeling that
there's a way to rationalize this and make it simpler and saner. And it all
hinges on this Nix flake definition."

The second reason is that the factory is not yet a product: it does what its
first operator chose, in every city. Read in the WeForge pack and in Gas
City's packs on 2026-11-16:

- **The pack acts where the pack it is built on stops.** The build of Gas
  City's `gascity` pack ends at `publish`, which pushes a branch and opens a
  pull request, each only when a launch authorises it. The WeForge pack
  replaces the last step with a merge, and its Mayor authorises both on
  every build. That pack's build has no deployment, and the WeForge pack
  gives the work a deploy phase. It passes a proposal at its owner's silence
  after 72 hours, and it can publish a city's stores to a forge. As designed
  on 2026-11-13, an order of the pack would have upgraded the factory every
  ten minutes wherever a file named a branch.
- **Its text sends a session outside it.** The Mayor's, the hand's and the
  liaison's prompts cite weforge-commons, by Radicle ID, for how the work
  runs. That file holds WeForge's own arrangements beside the loop any city
  follows.
- **Its word for the unit of work misleads.** The system calls that unit a
  change. In plain speech a deployment is a change too, and so is an edit.

The operator, on 2026-11-16: "we should really make it clear as part of
factory definition, what is part of Gas City, what is part of WeForge, the
product, and what is part of my personal setup. And then make sure that each
of those are implemented in the appropriate way. I think that's what we've got
to do before releasing the MVP even, because otherwise it will never be a
clean release. It'll be a release that has my personal preferences in it,
including things like automatic deployment that could really hurt naive
users."

This feature makes the factory one Nix flake in one repository that WeForge
owns, with every version exact, and a city template that names no path, no
secret, no forge and no provider. It draws the line between what is Gas
City's, what is the product's and what is its owner's, and builds each where
it belongs: the product in the definition, and the operator's own setup in
their city's files, their own pack and their own machine's configuration.
Babbie then runs the factory from that definition as an adopter would. The
feature also records the structure of the whole repository set, of which the
factory's repository is the first piece carried out. It builds no installer:
the light install is the next feature beneath the same capability, and this
one leaves it a clean thing to install.

## Terms

**A feature** is one piece of intent carried from a brainstorm to merged
code: it has one slug, one spec, one plan and one epic, and it is built in
parts, one for each repository. The word replaces "change", which the earlier
records use for the same unit.

**The product** is what a release of the factory holds: the definition, the
packs, their programs and the template. **A released factory** is one
installed from it, with nothing of its owner's set.

**An owner** is whoever holds a city: an adopter in their city, and the
operator in WeForge's. The pack's own text says "the operator" for that
person.

**The factory's workspace** is the city, its stores and the worktrees it
makes, and on its owner's forge the branches and proposals it makes itself
(The line).

**The factory's autonomy** is how far it acts beyond its own workspace
without its owner. **An autonomy setting** is one such behaviour, carried out
by a program, which the product leaves off and an owner may turn on with a
line of configuration: a switch.

**A policy** is a rule that an agent reads and judges by. It is text, and an
owner replaces one from a pack, by the named slot that holds it. This feature
builds no policy; the capability `factory-policy` shapes them.

**A deploy** is the act of making merged work run on a machine. It is not a
feature and not a phase of one.

## Principles this feature applies

**One definition cannot drift** (weforge-commons ADR 0017). What WeForge runs
and what an adopter installs are built from the same flake, so a fault
reaches WeForge first.

**A distribution supplies the minimum glue, and users adapt to the system**
(the city upgrade's conventions). Each piece is first sought in Gas City's
own vocabulary: a pack imported by path, a fragment a city includes, `gc init
--from`, a delegated supervisor unit. Where the build of the pack the
factory is built on stops, the product's build stops by default.

**The definition holds exactly what a city needs to run, and nothing a person
would have chosen for themselves.** That line decides what leaves
pentaxis93-nix-config and what stays, and what leaves the pack's text and
its defaults.

**By default a released factory changes nothing outside its own workspace
without its owner's act:** not a main branch, not a machine, not itself, not
another project's repository. It takes no decision from its owner's silence.
Whatever goes further is its owner's choice, written where the owner keeps
their choices.

**A cautious default is held where the act happens.** The program that
would perform the act refuses it, and every path of the product to that act
goes through the program. An instruction to the Mayor describes the rule and
is never the rule. The factory works with its owner's keys, so this holds
the product's own paths and is no wall against a session that runs the
forge's tools itself; what makes a branch unwritable is the forge.

**A city holds only its owner's choices.** What WeForge decides arrives by
reference and moves with an upgrade.

**A word the industry already has is used, and none is invented.**

## Goals

- One revision of one repository fixes the whole factory: Gas City, `bd`,
  Dolt, the harnesses, the tools they call, the packs and the pack's
  programs.
- A pack's text and its programs cannot disagree, because they are installed
  together.
- A city is made from the template with Gas City's own command, on either
  provider alone, and runs with no forge, no second machine and no optional
  integration configured.
- A released factory merges nothing into a main branch, publishes no store
  to a forge, passes no proposal at silence, deploys nothing and upgrades
  itself at no time of its own.
- An owner turns the merge, the publishing and the deadline on with one line
  each, in one file, and an upgrade never turns one on.
- An upgrade of the factory is one command that touches no file in the city
  and is undone by one command.
- A merge to the factory's `main` reaches Babbie with no workstation, no
  restart of Babbie and no hand.
- Everything an install places outside the Nix store is listed in one place,
  so that the light install can place it and remove it.
- A session of any city reads how the work runs from the installed factory,
  in text that names no other project.
- One word names the unit of work in every text a session or an adopter acts
  on.
- The repository set has a recorded structure in which each offer has one
  family of repositories and each thing has one home.

## Non-goals

- **The installer.** The one command, the Nix bootstrap on a clean machine,
  the public address a release is fetched from and the uninstall are the
  light install's. This feature supplies what it installs and the list of
  what it removes.
- **Cutting a release.** A release is defined here; the first one, its
  number, its signing key, its published cache of built packages and the
  upgrade test that gates the second are the release's feature.
- **Waiting for an owner's merge as a state of its own.** This feature makes
  the factory stop at its proposal and refuse the merge. The card's stage for
  it, the notice of the owner's merge and the resume with no hand are the
  feature `owner-merge` (Left to the Mayor).
- **Deployment in the product.** A released factory has no word for it.
- **Rewriting history.** Accepted decision records and past specs, plans and
  evidence keep the word "change".
- **The box.** The machine module is built thin and used by the checks.
  Babbie rebuilt as a box is the box's own proof.
- **macOS and other systems.** This feature builds and tests x86-64 Linux and
  claims nothing else.
- **The renames, the lists and the deletions** of the structure's record,
  beyond the factory's own rows. Each is named under Left to the Mayor with
  the feature that carries it.
- **Delivering a feature end to end on Codex alone.** It is a drill of the
  loop, and a gate of the factory release.
- **A redesign of how the Mayor reaches a phone.** The operator intends one;
  this feature only makes the present path optional.
- **Isolating a city's sessions from a person's own harness configuration.**
  It is named for the light install's brainstorm under Left to the Mayor.

## Anti-goals

- A second packaging path. Nothing installs a tool, a pack or a program by
  another road than the definition, on Babbie or anywhere.
- A path, a host name, a tailnet name or a secret's path in the template or
  in the pack.
- A forge or a provider assumed by the template or the pack.
- Text in the pack or the template that names WeForge's own city, another
  WeForge repository or a record kept outside the product.
- An autonomy setting turned on by anything but its owner's line: an environment
  variable, an upgrade, or the Mayor's judgement.
- A schedule in the product that changes the factory.
- A file in an adopter's city rewritten by an upgrade.
- A pack changed under a build in flight.
- A disruption of the running city: no session lost at the cutover, no build
  stopped at its merge for want of a line the city was not given first, and
  every step before the last undone in minutes.
- A claim the documents make that no run has shown, such as a system or a
  provider that was never tried.
- The definition writing into a person's own harness configuration.
- An invented word, or the retired one returning to text a session acts on.

## Constraints

- **The pins today.** Gas City 1.5.1 with upstream's #7497 applied, built
  from source with Go 1.26.10; `bd` 1.3.2 and Dolt 2.6.2, the projects' own
  release builds verified by SHA-256; Claude Code and Codex from the
  `llm-agents` flake, auto-update off; nixpkgs `nixos-26.05`; Rust 1.98.1
  for the pack's crate; the gascity packs at `0b0d962`.
- **Gas City at v1.5.1, read in its source and run in the plan's spike**
  on the city's pins (What the spike settled).
  - *An import from a plain path* is read live at every load. Nothing is
    copied to a cache, it has no entry in `packs.lock`, and `gc import
    install` and `gc import check` pass over it. A relative path resolves
    against the city's root. `~` and environment variables are not expanded
    at load. A read-only directory works: the load only reads. `gc import
    install` still writes a `packs.lock` that holds no entry.
  - *A `file://` source* needs a git repository and a lock entry, so it
    cannot name a directory in the Nix store.
  - *The core and `bd` packs are embedded in the binary,* and a source at
    the binary's own pin resolves with no network, but takes a lock entry
    and a copy in Gas City's home. The binary also embeds gascity-packs, at
    a commit older than the one the city pins; the superpowers pack is not
    embedded.
  - *A fragment that `city.toml` includes* may carry named sessions, rigs
    and agent patches, which append, providers, which merge by field, and
    whole sections such as `[session]` and `[orders]`, which replace the
    city's. It cannot carry an agent: schema 2 refuses an `[[agent]]` table
    anywhere but a pack's `agents/`. A fragment's sections and patches win
    over `city.toml`'s, and a later fragment's over an earlier one's.
    `[defaults]` is read from `city.toml` alone. Imports in a fragment are
    dropped. A fragment cannot include another, and an absent fragment fails
    every load.
  - *Rig paths* live only in the machine-local `.gc/site.toml`, with the
    workspace's name and prefix. `city.toml` holds none. `gc rig add` writes
    the rig's imports into `city.toml`, copied from `[defaults.rig.imports]`;
    a rig with none of its own gets none at load.
  - *`gc init --from <directory>`* copies a local city directory, and it
    loads the copy before it finishes, so a fragment the copy includes must
    already be reachable. It needs a global Dolt identity. `gc init` with a
    template and a provider over a directory that already holds a
    `city.toml` exits 2, which the steps in the city's README do not allow
    for.
  - *The supervisor.* Left alone, the first `gc start` writes its own user
    unit with the binary's store path in it and turns on lingering for the
    account, and its uninstall does not turn lingering off. With
    `GC_SUPERVISOR_SYSTEMD_UNIT` and `GC_SUPERVISOR_SYSTEMD_SCOPE` set, it
    drives an existing unit and writes none; the scope must be given, since
    it defaults to the system's. This delegation is an error on anything but
    Linux. One supervisor serves every city the account has registered. A
    platform supervisor refuses a `HOME` other than the account's; `gc
    supervisor run` in the foreground takes any `GC_HOME`.
  - *A session's harness wiring* is Gas City's: a Claude session is started
    with the city's `.gc/settings.json`, a Codex session gets hook files in
    its working directory, and an MCP server declared for an agent is
    projected into the agent's working directory in the form its harness
    reads, `.mcp.json` for Claude and `.codex/config.toml` for Codex. Two
    agents that share a working directory and project different servers stop
    the city from starting. Gas City writes nothing to `~/.claude` or
    `~/.codex`.
  - *A session's environment.* tmux runs a session's command through the
    account's login shell with `-c`, so that shell's startup files run for
    every session, and a tmux server keeps the environment it started with
    for every session it starts later, across restarts of the supervisor.
  - *Outside the city* Gas City keeps its home, `~/.gc` unless `GC_HOME`
    names another, a runtime directory, tmux sockets, and the outcome files
    of order runs in `$TMPDIR`. Its usage metrics are on by default after a
    first notice; `GC_DISABLE_USAGE_METRICS` or `DO_NOT_TRACK` turns them
    off. `bd` and Dolt send usage metrics too: `DO_NOT_TRACK=1` turns off
    `bd`'s, and with `DOLT_DISABLE_EVENT_FLUSH=1` Dolt's.
- **Where Gas City's builds stop,** read in gascity-packs at the city's pin
  on 2026-11-16. The `gascity` pack, which the city imports and the factory's
  build is made from, ends at `publish`: two steps that leave the machine, a
  push and the opening of a pull request, each run only when the launch
  gives it a positive authorisation, `push` and `open_pr`, which default to
  false. Its build formulas merge nothing and deploy nothing. Gas City's
  `gastown` pack, which the city does not import, treats the merge as a
  setting of the work: its refinery merges a branch or publishes a pull
  request by a merge strategy, and work in the pull request's mode stays
  blocked until a later patrol sees the merge.
- **What the WeForge pack's `publish` does with those two authorisations.**
  Its `push` step proposes: it pushes the branch and opens the proposal. Its
  step under upstream's name `open-pr` is the merge. The Mayor gives both
  authorisations on every build.
- **What a template can reach,** read in Gas City's source at v1.5.1. A
  named template, `templateFirst` and a pack's `template-fragments/` reach a
  prompt and nothing else. A program cannot read one.
- **Who performs the acts.** A build's worker merges a proposal by running
  `weforge-forge merge`, as the pack's `publish` step tells it, and the
  step's check confirms the merge only where the proposal's head is the
  commit that was tested. A hand merges by the pack's `ship` and `radicle`
  skills, which push to the default branch with git. The watchdog passes a
  proposal at its deadline and mails the Mayor that it passed; a proposal
  marked as waiting on an act only a person can do is never passed and is
  reminded every 72 hours. The `escalate` tool refuses a deadline on a
  proposal that waits, and with no ping file configured it records no
  proposal at all. The bridge publishes a scope's store to its forge where
  `WEFORGE_BRIDGE_PUSH` or its `--push` argument names the scope.
- **The commons' records state today's behaviour for every city.**
  weforge-commons ADR 0015 has no step hold finished work, ADR 0016 has
  silence at a proposal's deadline be consent, ADR 0018 has that deadline be
  a setting in `city.toml`, and ADR 0026 gives the work a deploy phase where
  its plan names one.
- **Babbie is a microVM guest of metal-1.** A change to its system image
  restarts it, from a workstation. The operator's Nix configuration reaches
  Babbie through that image. What is installed in the operator's account,
  the factory's profile among it, is outside the image. By the operator's
  standing decision of 2026-11-16 a deploy is on demand and the Mayor
  orchestrates it, with no approval for each.
- **Babbie runs a Radicle node** that holds the factory's repository. A
  node's storage keeps a repository's `main` as its delegates' signatures
  set it (read in Radicle's documentation, not run).
- **Clean close built `weforge-pin`** as its spec has it, by the Mayor's
  decision of 2026-11-13, for the days until this feature lands. This
  feature retires its pin-specific half, carries the rest over and gives the
  program the name of what it now does (The upgrade and a release).
- **The pack has a liaison** since the feature `liaison-agent`: a standing
  session through which the operator talks with the city, declared beside
  the Mayor's.
- **A person's own pack** has an approved spec, `personal-pack`, not yet
  built: an owner's pack is imported beside the factory's and defines the
  Mayor's charter and a strategy tool.
- **City capacity puts `capacity.toml` in a city,** and a routes fragment
  that the route tool writes and `city.toml` includes; the template carries
  both.
- **The GitHub adapter makes the forge a project's own word.** A project
  names its forge in its committed `.weforge/config.toml` (weforge-commons
  ADR 0021), and every forge operation goes through `weforge-forge`.
- **Releases have a form already.** The feature `radicle-releases` set it in
  the repository called `weforge` today: one version for the repository, in
  its root `Cargo.toml`, and one release as one signed, annotated tag,
  `releases/<version>`, whose released forms are `X.Y.Z` and `X.Y.Z-rc.N`.
- **Babbie collects its Nix store** weekly, deleting what is older than
  seven days, and again whenever the store passes half its volume.
- **The identity.** The factory works as the person, with the person's keys
  (ADRs 0015, 0019 and 0022). Logging a harness or a forge in is the
  person's act.
- **Public text names a feature by its slug.** Bead IDs stay in the store,
  and a secret is never text; the path of a secret is not a secret.

## Approaches

Each was laid out in the brainstorm as statements of the world afterwards,
and the operator chose.

**Where the factory lives.** *One repository, the one called weforge-method
today:* chosen. It holds most of the factory already, the features in flight
are undisturbed, and one pin carries a merge from the first day. *One
repository, the one called `weforge` today,* with weforge-method merged into
it: the product's name and public ID would be kept, but the city's busiest
repository would have to move first, an arc that would hold the release's
route behind it. *A repository of its own for the flake and the template:*
one more repository, and every pack change would take two moves for ever.
Both of the first two end with one factory repository named `weforge`; the
choice was which repository ID keeps going, and moving the quiet
repository's contents into the busy one is the cheaper direction.

**Whether the definition carries the packs.** *It does, and a city imports
them by path:* chosen. One lock, one fetch, one switch, and the rule that
the pin never names a pack whose programs are not installed holds by
construction. It costs that every pack change is a new revision that must be
installed, which is why Babbie takes the account's form. *The pack stays a
pinned import beside the definition:* pack text would move without an
install and Gas City's cache would work as upstream intends, but two things
could disagree, an order would exist to reconcile them, and the template
could not name its own commit.

**How a city relates to the template.** *The city holds only its owner's
choices, and WeForge's defaults arrive by reference:* chosen. *The template
is copied once and every file is the adopter's from then on:* simple, and
every city, WeForge's among them, would keep the defaults of the day it was
made.

**What follows what.** *Babbie follows the head and adopters take
releases:* chosen; it is how the operator already works, and how the
maintainers of most distributions do. *Everyone follows releases:* a release
for every merge, or a city waiting days for a fix to its own prompts.
*Everyone follows the head:* adopters would take every experiment the day it
is made.

**What a fresh city needs.** *Either subscription alone:* chosen. The
operator set it against the cheaper claim, Claude alone, so the design must
make it true and the documents may say it only when a run has shown it
(Completion; Left to the Mayor). *Both subscriptions:* matches Babbie and
doubles the price of a first trial.

The operator chose each of the following on 2026-11-16.

**Whether a released factory knows what a deploy is.** *It does not, and the
product's build stops where the build it is made from stops:* chosen. No
adopter's factory ever takes a deploy on itself. *An empty, optional deploy
phase, as the pack has it:* nothing would change for WeForge's city, and the
release would name deploys while carrying no rule for them, so an adopter's
plan could write deploy tasks that run with no caution. *The phase with a
cautious deploy policy:* deployment would become something the release
designs, tests, documents and supports.

**What a deploy is on Babbie.** *Its own piece of work, apart from any
feature:* chosen. The product is only cut. One restart of Babbie already
carries several features' work, and once this feature lands a merge to the
factory reaches Babbie with no deploy at all. *The fourth stage of a
feature, on Babbie alone:* "done" would mean "running", and the product would
have to let a city add a stage of its own, a public surface built for one
city.

**What the unit of work is called.** *A feature:* chosen. It is the
industry's word from the development side: the branch such work is built on
is a feature branch whatever the work is, the methodology the factory ships
speaks of feature work, and in the ladder the operator's roadmap already
uses a feature sits beneath a capability. The pack and the commons do not
use the word for anything else. It costs that a removal or a decision record
is called a feature, which is the industry's own habit. *An epic:* the
store's word, and the store types a part and an arc as epics too. *A change,
kept and defined more strictly:* a deployment is a change in plain speech,
and in operations "change management" includes deployments. The operator
declined to keep it even for an interval: a rename filed for later can be
lost, and the word would stay. A word made up for the purpose was declined
as well.

**How far the rename reaches.** *Living text is renamed and history keeps
its words under one new record:* chosen. Nothing a newcomer reads to learn
or use the system says "change", records stay true to what was written when,
and links to them keep working. *Everything is renamed:* several hundred
edits to accepted records, which the commons amends and never rewrites, and
file renames that break every citation of them.

**What a released factory does about a newer version of itself.** *Nothing,
until its owner runs one command:* chosen. It is what people expect, and the
factory never reaches out to look. *It looks for a release and tells its
owner:* every adopter's machine would call out on a schedule, in a product
that turns usage metrics off. *An order that runs everywhere and acts only
where a file names a branch,* as designed on 2026-11-13: automatic upgrade
would sit in every adopter's factory one line away from following an
unreleased branch.

**What runs the upgrade on Babbie.** *A timer in the operator's account,
declared in their Nix configuration:* chosen. The updater stands outside
what it updates, so it works when the supervisor does not and restarts it
directly. *An order in the operator's own pack:* Gas City's own form and
visible among the city's orders, but the supervisor it may have to restart
is the one that starts it, and the product would keep a workaround for that
which no adopter needs.

**What an upgrade trusts.** *Babbie follows `main` through its own Radicle
node, and verifying a release's signature is a gate of the release's
feature:* chosen. The gap on Babbie closes with what Radicle already does,
and an adopter's check is designed when the key it checks against exists.
*The upgrade program verifies a signature on everything it installs, built
now:* one rule in code from the first day, at the price of signing every
commit that reaches `main` and of designing the release's key ahead of the
release. *The seed's HTTPS address, as planned:* HTTPS proves which server
answered and not who signed the commit, so that server alone would decide
what runs in the operator's account.

**Who merges.** *The factory stops at its reviewed proposal and its owner
merges:* chosen. The pack the factory is built on stops at the creation of
the pull request, Gas City elsewhere makes the merge a setting of the work,
and a proposal that waits for a person is what people expect of an agent that
writes code. An adopter's main branch never changes without them. It costs
that a feature of several parts pauses at each until its owner acts. *The
factory merges its own work after its checks and review,* as the pack does: a
factory that delivers with nobody watching, and that changes an adopter's
main branch from its first run.

**What silence means.** *A proposal waits for its owner's answer:* chosen.
The operator named the 72-hour rule as their personal one. It costs that the
feature a proposal blocks stalls while its owner is away. *Silence is
consent for every city:* a new adopter who has not set up the channel would
return to find the factory had chosen for them where a choice is costly to
undo.

**Where an owner turns such a behaviour on.** *In the city's settings file,
read by the program that performs the act:* chosen. The default is enforced
by code and not by a model's obedience, and every setting is one line in one
visible file. It is WeForge's own file and no mechanism of Gas City's, and an
owner of two cities sets it twice. *In the owner's pack, as a named template
over a default:* Gas City's own idiom, which instructs the Mayor and enforces
nothing, and which the watchdog cannot read at all. *In the owner's pack, as
a formula of their own:* enforced, but which pack's formula wins rests on a
layering order upstream does not document, and the owner's copy would drift
from the product's at every upgrade.

**What those settings are called.** *The factory's autonomy, in a table
`[autonomy]`:* chosen. It names what the three have in common, how much the
factory does without asking. *Policies, in a table `[policy]`:* the operator
keeps that word for a rule an agent reads and judges by, which is text and is
overridden from a pack, so one word would have named two mechanisms.
*Switches, in a table `[switches]`:* plain, and says nothing of what they
switch.

**Where a session reads how the work runs.** *In the product, which the
commons points to:* chosen. An adopter's session never reads another
project's house rules, and what it reads matches the version it runs. *The
pack keeps citing weforge-commons:* no text would move, and an adopter's
sessions would read commands that are wrong for their city. *Each prompt
holds the loop itself:* the same rules three times, drifting apart.

**One feature or two.** *Two:* chosen. This feature carries the cuts, the
pass over the text and the refusal of the merge. A second,
`owner-merge`, designs the waiting. The cautious default is enforced from
the first build, and the new design gets a brainstorm of its own. It costs
that until the second lands, a factory without the line stops clumsily at
every merge; no adopter exists before the release, and the second feature is
a gate of it. *One:* one spec and one approval, with the waiting build held
until a design that touches the loop, the card and the wake is worked out.

## Design

### The line

Three owners hold everything a running factory is made of, and each thing
the factory does is built where its owner keeps it.

**Gas City's** is what Gas City does as it ships: sessions, the store,
formulas, orders, packs and their layering, and where a build stops. The
product takes it as it is, and where the pack shadows a file of upstream's
it records the copy.

**The product's** is what every city needs to run the loop, with cautious
defaults. It is the definition, the packs, their programs, the template and
WeForge's defaults for a city.

**An owner's** is everything a person chose. An owner keeps choices in three
places: their city's files, which hold the settings file, the rigs, the
facts the Mayor is given about the city and the overrides; their own pack,
which holds the charter and the strategy tool (`personal-pack`); and their
own machine's configuration.

The rule that sorts a thing is the fourth principle: by default a released
factory changes nothing outside its own workspace without its owner's act,
and takes no decision from its owner's silence. A behaviour that passes the
rule may be the product's default. One that does not is an autonomy setting,
off until its owner turns it on, or it is no part of the product at all.

| Thing | Until this feature | After it |
| --- | --- | --- |
| The deploy phase, in the Mayor's text and on the card | The product's | Gone from the product. In WeForge's city a deploy is its own item in the store, and the operator's rule for it is among the city's facts for the Mayor |
| The schedule that upgrades the factory | The product's, an order | The operator's: a timer in their Nix configuration. The product ships the command alone |
| What Babbie follows | The seed's HTTPS address | `main` in Babbie's Radicle node, which the timer names |
| The merge of the factory's own work | The product's, always | An autonomy setting. WeForge's city turns it on |
| Consent by silence after 72 hours | The product's default | An autonomy setting. WeForge's city sets 72 hours |
| The publishing of a city's stores to its forge | An integration, which a variable or an argument could turn on | An autonomy setting. WeForge's city names its scope |
| The description of the loop | weforge-commons' CONTRIBUTING | A skill of the pack. The commons points to it |
| The word for the unit of work | A change | A feature, in every living text |
| A rule for the Mayor's first week, a secrets path of Babbie's, Babbie's name in help texts and program messages, a scratch path of Babbie's in a step, the operator's git address in the bridge | The pack's text and its programs | Cut, or said without the machine and the person |

**What a released factory does write, unasked,** is its own work in its
owner's own repository on the forge: the branch it built and the proposal
for it; a comment on an issue that work answers, and that issue's close once
the work is merged; and the removal, after the merge, of the branches it
made. On Radicle a push announces the repository's references to its seeds,
so a proposal is as public as the repository is. The factory writes to no
branch it did not make and to no repository its owner does not own
(weforge-commons ADR 0022).

Three rules that began as the operator's stay the product's, because each is
already the cautious behaviour: the factory prepares a contribution to
another project and never files it; a build's roles never run on a premium
model, and fan-out runs on a middleweight model at most; usage metrics are
off, and every optional integration is off until its owner configures it.

### A feature and its phases

A feature has three phases, brainstorm, plan and build, and it is done when
every one of its parts is merged. In a released factory its owner makes each
merge (The factory's autonomy). The Mayor's fragment loses its fourth phase, the
`deploy` label and the duty to close a deploy's phase bead. The card loses
its `deploy` row and its deploy counts, in what it prints and in `--json`,
and the capacity program no longer reads a `phase:deploy` bead.

**In WeForge's city a deploy is a task in the city's scope,** labelled
`deploy`. The Mayor files it when merged work needs a machine to change, and
it names by slug the features whose work it carries; one deploy may carry
several. The Mayor runs it on demand, under the operator's standing
decision. The rule itself, what restarts Babbie and that such a deploy runs
from a workstation, stays among the city's own facts for the Mayor, where it
is today. Deploys that wait are given in the Mayor's briefing as items of
their own. The city's open deploy phase beads, this feature's among them, are
closed by the Mayor, each with a reason that names this decision. A feature
in WeForge's city is closed against its completion condition as before; where
that condition asks that something run on a machine, as this feature's does
of Babbie, the work is a part of the feature and not a deploy.

The commons' CONTRIBUTING loses the deploy phase where it describes the
loop, and a new record amends ADR 0026 (The records).

### The structure of the repository set

Each of WeForge's three offers has one family of repositories, and each
thing has one home. The record proposed beside this spec states it in full;
this is its table.

| Family | Repository | Holds | Change from today |
| --- | --- | --- | --- |
| Factory | today's weforge-method | The packs, the programs, the definition and the template; later the `weforge` command | Takes the name `weforge` at the first-run feature |
| Hub | today's weforge | The registry, the observatory, the seed's crates and the interface contracts | Takes the name `weforge-hub` at the same moment |
| Hub | weforge-explorer | The Explorer and the site | None |
| Operations | weforge-infra | Hosts, guests and the compute pool | Stops pinning the factory through pentaxis93-nix-config |
| Operations | the city | WeForge's own city: the template plus WeForge's choices | Its repository takes the name `weforge-city` and joins the members |
| Operations | weforge-internal, weforge-commons | Records | None |
| Clients | gazette-works, docket | As now | None |
| Clients | gazette-craft | The newsroom's craft | Joins the members |
| Not a member | pentaxis93-nix-config | The operator's machines | Loses its Beads, Gas City and pack modules and the harness pins |
| Not a member | vane | A design document | None |

weforge-attic and weforge-original-database-archive join the retired list.
weforge-pages-proof, label-proof-1 and label-proof-2 are deleted, as two
repositories were on 2026-10-29. pentaxis93-babbie-ops is the operator's
own and gets a retirement notice in its own README.

This feature carries out the factory's row and the rows of
pentaxis93-nix-config and weforge-infra. The rest is recorded as the target,
and each move is named under Left to the Mayor.

### What the definition holds

**In the definition, each pinned once:**

- Gas City with its one patch, `bd` and Dolt. The pins in
  pentaxis93-nix-config and in weforge-method's `nix/beads.nix` become this
  one.
- Claude Code and Codex, with auto-update off.
- What `gc` and the pack's checks call: tmux, jq, git, `flock`, `pgrep`,
  `lsof`, and Python with PyYAML.
- Both forges' tools, `gh` and Radicle's, since the template assumes
  neither forge.
- The pack's programs.
- The packs: the WeForge pack, the Superpowers integration, and every
  upstream pack the city imports, core and `bd` among them.
- The supervisor as a user unit, with the settings that keep sessions alive
  across its restarts.
- The city template and WeForge's defaults for a city.

**Stays the operator's, in pentaxis93-nix-config:** the account, SSH keys
and hosts, the tailnet, the shell, editor and terminal tools, the git
identity, the tmux seat, the status line and shortcuts, the Radicle node's
configuration and peers, the builder delegation, Podman, and the
directories Babbie lays out for cities and worktrees, which are the
machine's facts. It gains the timer by which Babbie follows the factory's
`main` (The upgrade and a release).

**Stays weforge-infra's:** Babbie's host boundary, storage, backup, health
checks, the compute client, and the secrets.

**Always the adopter's, never in the definition:** the harness logins and
subscriptions, the forge login, and the secrets of any integration.

Three things the survey found in pentaxis93-nix-config are in none of
these lists, because they date from before the city: the Method's workspace
file, which nothing in the pack reads, and the machine-wide Beads session
hooks and Superpowers plugin, which are removed before this feature's build
(Findings).

### The flake

The flake at the root of the factory's repository exposes four things.

| Output | What it is | Who uses it |
| --- | --- | --- |
| The factory | One environment: every tool in one `bin`, the packs, the template, the defaults and the supervisor's unit file | An account install; Babbie |
| The parts | Each tool, the programs, the packs and the template as packages of their own | weforge-infra's compute pool, which takes `bd` and Dolt from here; the checks |
| A machine module | A NixOS module that gives a named account the factory and applies the account contract | The checks now; the box later |
| The checks | Described under The checks | The Mayor, at every merge |

One lock file and the fixed hashes of the fetched sources pin everything.
The gascity packs become an input of the flake, so the pack's recorded
copies of upstream's files are checked against that input and no longer
against a pack cache. The core and `bd` packs are taken from the Gas City
source the definition already builds, so that every pack a city imports is
a path and none takes a lock entry.

**How `gc` is shipped.** The definition's `gc` is wrapped so that a call
under the account's own Gas City home hands the supervisor's lifecycle to the
definition's unit, with the user scope named. A call under another home, as a
scratch city's is, is left as Gas City has it: the delegation reads its
variable alone, and with it set a scratch city's start could restart the
account's unit. The wrapper also turns usage metrics off:
`GC_DISABLE_USAGE_METRICS=1`, `DO_NOT_TRACK=1` and
`DOLT_DISABLE_EVENT_FLUSH=1`, which `gc`'s children, `bd` and Dolt, inherit,
as do the supervisor's sessions through the unit's environment; `bd` and Dolt
are not wrapped, since a wrapper would rename the Dolt server's process that
`bd` and Gas City look for. None needs a write to the account. The README
states the default, and an adopter may turn metrics on.

**What is on a session's `PATH`.** One directory, the factory's `bin`,
holds what a person, an agent or a step's check calls by name: `gc`, `bd`,
Dolt, the two harnesses, `gh`, Radicle's tools, jq, tmux, git and the pack's
programs. A step's check runs with only the directories where the supervisor
finds `gc`, `bd`, Dolt and jq, which is why they share one. That directory
comes first on a session's `PATH`, so nothing in it may stand in for a
project's own toolchain: the factory puts no language runtime there. Python
with PyYAML serves the upstream packs alone. They reach it by first line and
by name: the gascity pack's scripts and gate, its `claim` command and its
Mayor skill, the superpowers pack's step prompts, which tell a worker to run
`python3` on a validator, and the `bd` pack's scripts, which fall back to it.
The build therefore rewrites, in the copies of the upstream packs it ships,
every `python3` that is a first line or a command word to the definition's
Python by its store path, and a check fails on any that remains; upstream's
source stays as it is. `flock`, `pgrep` and `lsof` are `gc`'s own
requirements and are given to `gc` by its wrapper, after the account's own.

**The supervisor's unit** is the definition's, `weforge-factory.service`. It
cannot be named `gascity-supervisor` or by that prefix, which `gc` treats as
its own. It keeps what Babbie's unit has today: it signals only the
supervisor's own process, preserves the sessions on a signal, survives a
session killed for memory, and does not restart a duplicate that lost the API
port. It starts the supervisor through the account's login shell, with the
factory's `bin` put ahead of the `PATH` that shell built, by the profile's
path and never one generation's, so that a switch changes nothing a session's
environment holds, as Babbie's unit does today: tmux runs every session's
command through that shell, whose startup files run again for each session,
so a session gets the account's own environment and toolchain, and a
project's checks run with the project's own. The account's own startup files
may put its own directories ahead of the factory's.

**One version.** The definition has one version, in the root `Cargo.toml`
of the factory's repository, which the flake reads and no longer repeats.
Every program and the wrapped `gc` report it with the revision they were
built from; clean close already has the programs print their build commit.

**Systems.** The flake builds and tests x86-64 Linux. Its pins are written
by system, so that a second system is added pins and not a redesign.
macOS needs its own answer for the supervisor, since Gas City's delegation
is Linux's.

### The account contract

The definition ships a manifest: a list of everything an install places
outside the Nix store, with its place and what removes it. It is the
contract between the definition and whatever installs it. The machine module
applies it; the light install will apply it, and its uninstall will remove
exactly that list.

**The factory is installed as a Nix profile of its own,**
`~/.local/state/nix/profiles/weforge-factory`, apart from any profile the
person keeps. A profile's generations are roots of the store's collection,
so the installed generation and the one before it cannot be collected from
under a city, and its switch and rollback are Nix's own, atomic acts. A
link in a city or a state directory is no such root. The plan checks that
both of Babbie's collections leave the current and the previous generation.

The manifest holds, as far as the brainstorm read them: the profile; how the
person's own shell finds the factory's commands; the link to the supervisor's
unit; whether the account lingers, which a machine wants and a trial may not;
Gas City's home; the directory in which the bridge keeps its hubs, which the
bridge already makes for itself; the directory in which the pack's programs
keep their state (The upgrade and a release); the liaison's notebook, where
the feature `liaison-notebook` places it; and any setting `bd` or git needs
that cannot be given through the wrapper. The spike found one: `gc init`
needs a global Dolt identity, which Dolt keeps in `~/.dolt` beside its own
caches, as `bd` keeps its own under `~/.cache/beads`; the identity is the
person's, like git's. What a harness writes for itself, under `~/.claude` and
`~/.codex`, is the harness's and is listed as such, not removed.

The definition writes nothing into a person's own harness configuration.

### The template and the city

**The template** is a directory in the definition. A city is made by making
its directory with the `factory` link in it, then copying the template into
it with `gc init --from`, which loads the copy before it finishes and so
must already reach the defaults. The repository keeps one source for it, and
the build produces a copy for Claude and a copy for Codex, which differ in
the workspace's provider, the models of the capacity table and the Mayor's
provider-specific settings.

**After the copy an adopter's city holds only their choices:** the city's
name; their provider's models; their rigs, which `gc rig add` writes, each
with the four imports it copies from the template's defaults, as paths
through the link with no version; anything they chose to override, in a
fragment of their own that `city.toml` includes after WeForge's defaults,
since a fragment wins over `city.toml` and a later fragment over an earlier
one; and a short section of their own facts for the Mayor. An upgrade
changes none of these lines.

**Everything WeForge decides arrives by reference,** through one link at
the city's root, `factory`, that points at the installed factory's stable
path, which for an account is the profile and never one generation of it.
The link is machine-local and ignored by git, as Gas City's own `.gc` is.
Through it the city imports the packs, by a path relative to the city, and
includes WeForge's defaults, a fragment: the Mayor's session and the
liaison's, the roles' patches and their routes' starting values, the orders
that escalate to the Mayor, and the intervals WeForge has tuned. The Mayor's
and the liaison's agents and prompts arrive in a pack of the definition,
since a fragment cannot carry an agent, and the Mayor's named session keeps
its public name `mayor`. An upgrade moves what the link points at, and no
file in the city changes. `gc import install` writes a
`packs.lock` holding no entry, which the template's `.gitignore` names.

Each rig keeps the four imports it has today. The spike tried one import
that re-exports the four: Gas City named every role by that one binding, so
that every patch, route and formula target would have moved. Whatever Gas
City cannot layer stays in the copied files, and a doctor check of the pack
compares that remainder with the installed template and names what
differs. It compares with the
copy for the city's own workspace provider, and reads only the lines that
are WeForge's: a second provider's rows in the capacity table, a rig, an
override and anything else an owner added are their choices and are never
reported. It rewrites nothing.

**The Mayor's prompt** arrives from the definition. It opens with the slot
for an owner's charter, the template `mayor-charter`, which `personal-pack`
fills from the owner's pack and which renders nothing without one. Its
section on the city takes the city's path, its scope and its rigs from Gas
City, not from text. The city adds a section of its own facts, the template
`city-facts`, in its own directory; the prompt takes it when it is defined
and goes without otherwise. For WeForge's city those facts are Babbie, the
workstations and the rule for a deploy. A methodology's integration names its
continuation formula in the template `weforge-methodology`. A slot that
nothing fills renders nothing, so a misspelt name would drop a city's facts
with no sign: a doctor check of the pack warns when the city, or a pack it
imports beside the factory's, defines a template name that no prompt of the
installed factory calls. The programs that find the Mayor by its session's
template take the name it has once the agent arrives from a pack.

**The settings file.** The pack's optional integrations are configured today
as overrides in `city.toml`'s `[orders]` table: the files that hold the two
ping URLs, the file that holds the Healthchecks key and the wake's quiet
limit. The scopes the bridge publishes are set there too, and they are an
autonomy setting (The factory's autonomy). That table cannot be layered, so
while a city sets it the definition cannot. The pack's programs therefore
read those settings from a small file at the city's root, `weforge.toml`, as
`weforge-capacity` already reads `capacity.toml`, and the `[orders]` table
belongs wholly to the definition. The file holds paths to secrets and never a
secret. An environment variable still overrides an integration's setting, for
tests. The file also holds the city's autonomy settings, which no variable
overrides (The factory's autonomy). A table or a line the installed factory
does not know is an error, which every program that reads the file names and
the doctor reports; a mistyped line is never passed over in silence, and
while the error stands no autonomy setting is on.

The definition ships an example of the file, with every integration and every
autonomy setting shown, commented, with placeholder values, as an
`.env.example` is shipped. It sits in the installed factory and is reached
from the city through the link, as `factory/weforge.example.toml`, a name the
programs never read. An adopter copies it to `weforge.toml` at the city's
root and edits it. The example is not copied into the city, where it would
stay as it was on the day the city was made: through the link it always
describes the installed version's integrations. With no settings file every
integration is off: a proposal that needs the active pole is still a record
in the store and stands in the Mayor's briefing, as ADR 0018 requires of
every crossing, and nothing pings. The watchdog and the wake skip what is not
configured and report no failure for it. None of this is so today: `escalate`
records nothing when no ping file is configured, and the watchdog reports an
unset ping as a fault. Making it so is this feature's work in the channel,
the `escalate` tool and the watchdog.

**The Mayor's channel** is declared once, in the pack, as an MCP server of
the Mayor's agent, and Gas City projects it for either harness. The Mayor
works in a directory of its own inside the city, `.gc/agents/mayor`: the
city's root is also the working directory of the provider's default agent,
whose servers differ, and Gas City refuses to start a city in which two
agents project different servers to one file. The hand-written `.mcp.json`
at the city's root, which only Claude reads, goes, and none takes its
place there.

**How the product stays free of each thing.**

| Free of | How |
| --- | --- |
| A person's paths | Rig paths are Gas City's machine-local binding; imports and includes are relative to the city; the prompt takes the city's facts from Gas City; worktrees, hubs and a build's evidence go where Gas City and the pack's programs put them by default |
| Secrets | The template holds no secret and no secret's path; the settings file is the adopter's, and its example stays in the installed factory |
| Any one forge | The template names no forge and publishes nothing; a project names its own in `.weforge/config.toml`; both forges' tools are installed |
| Any one provider | The provider is chosen at the copy; no prompt, order or check of the pack names one; the channel is projected by Gas City |
| WeForge's own city | The pack's text cites the pack's own skill for the loop and states a rule where it cited a record; it names no repository of WeForge's and no Radicle ID |
| The retired word | The pack's text says "feature" for the unit of work |

The city upgrade's test that there is one path to the forge is the model: a
test in the pack reads the template, the defaults, the pack's text and the
strings its programs print. It fails on an absolute path under a home; on a
host or tailnet name; on `/run/secrets` and on a machine's own layout, such
as the directories Babbie keeps under `/var/mnt`; on a provider's or a
model's name outside the capacity table and the two provider copies; on a
Radicle ID and on the name of another WeForge repository; on a person's own
address; and on the retired word used as the term. The ordinary word "change"
stays in the text, so the last is a closed list of the phrases in which the
word was the term, which the test names, and the three public names of
`personal-pack` that held it are among them. What a line names for a reason
the test states, such as the provenance record of the pack's skills, is
allowed by name.

**WeForge's own city** becomes the template plus WeForge's choices: its four
rigs, the Codex rows of its capacity table, Remote Control for the Mayor,
its settings file with its integrations and its three autonomy lines, the import
of its owner's own pack, which carries the Mayor's charter
(`personal-pack`), and the Mayor's section on Babbie, the workstations and
the rule for a deploy.

### The upgrade and a release

**An upgrade.** The installed factory is the current generation of its
profile. An upgrade builds or fetches the target revision, checks it, and
switches the profile to it. No file in a city changes and nothing is
committed to a city's repository.

**A released factory upgrades at its owner's command and at no other time.**
The product ships one command, `gc weforge-method upgrade`, which is given
the revision or the release to move to. No file names a target, no order
runs the command, and nothing in the product looks for a newer version. The
light install wraps the command for an adopter.

**The switch is the account's, not a city's.** The profile and the supervisor
are one for the account, and a city's `factory` link names the profile, so
one switch moves every city of the factory's in the account: each city
registered with the account's Gas City whose `factory` link names the
profile. A city registered there with no such link is not the factory's and
is neither checked nor counted. No link is rewritten. The program therefore
takes one lock for the account, checks each of those cities, and switches
once, from whichever city it was run. Babbie has one city today; the rule is
stated so that a second city is never switched under by a command run in the
first.

**One program does it, for Babbie and for an adopter.** It is
`weforge-upgrade`, written from clean close's `weforge-pin` and aimed at the
installed revision of the factory. "Pin" names the city's entry in
`packs.lock`, which a city of the factory's does not have, so the program, its
check and its task label have names of their own.

**The pin follows until the cutover.** WeForge's city still imports the pack
pinned while the factory is built, and that lasts for many merges. An act by
hand at each of them, in a set order, would sooner or later be forgotten. So
`weforge-pin` and its order go on doing it, as the bridge of that one city.
The pack no longer ships the order, its command or its check, so a city made
from the template gets none of them; the city keeps the order, the check and
the Mayor's passage in its own files; and the program stays in the package of
the pack's programs, left out of the installed factory. The two programs share
the making of a scratch copy. The cutover ends the order and the check, and
the program's source goes once the way back no longer needs it.

| Step | What happens |
| --- | --- |
| Target | The revision or the release the command is given |
| Check | A scratch copy of each registered city is pointed at the new revision and must lint and pass the doctor's checks, as clean close has it. The target's programs must also read the city's settings file, so that a rollback past a line a newer factory added is refused before the switch |
| Route audit | When the revision changes a formula, a step's prompt, a check or a worker role, the `route-audit` task opens in each city's scope before the switch (weforge-method's ADR 0024) |
| Seam | The switch is made only when no dispatched build is in flight in any registered city. Otherwise the run records that an upgrade waits, as clean close's waiting task does, and ends. Running the command again tries again |
| Switch | The profile moves to the new generation and each city reloads softly. Where Gas City or the unit changed, the supervisor's unit is reloaded and restarted, keeping its sessions |
| A failed check | Nothing of a running city was touched. One task in the scope of the city that failed, one mail to its Mayor, and that revision is not tried again while the task is open |

What an upgrade does not have of clean close's version: the comparison of the
pin, the head and the installed build; the fast-forward of the checkout the city imported
from; the rewrite of versions in `pack.toml` and `city.toml`; the commit to
the city's `main`, which was the one place the city wrote to its own `main`
without review; and an order. A run ends waiting for one of two
things, a revision that will not build or a build in flight, and records
either as clean close's waiting task does. A check, in the place of
`pin-level`, reports an upgrade that waits, and reports nothing in a city that
has no `factory` link.

The command restarts the supervisor itself. Gas City ends an order's
processes when its supervisor stops, which is why an order could not; a
command that a person, the Mayor or a timer runs is not the supervisor's
order (Left to the builder).

**A build in flight.** Gas City's cache kept a pinned pack's old commit for
a build that started under it. A path import has no such copy: Gas City
resolves it at every load, through the city's link, so the moment the
profile moves, every later step of a running build reads the new pack,
however immutable each generation's own directory is. The switch is
therefore made only at a seam, when no dispatched build is in flight in any
registered city. A build is a convoy's workflow that is open in a rig's
scope; a hand's session and the Mayor's are not builds and do not hold the
switch. A build that has stopped at its proposal for its owner's merge does
not hold it either: it has one step left, which is read from the installed
pack when it resumes, and were it to count, a released factory with a
proposal waiting could neither upgrade nor roll back. A city that named one
generation's directory would be no remedy, since every load follows the
link.

In a busy city no such moment may come by itself, so making the seam is the
Mayor's, and the Mayor's fragment gives it the technique. The waiting task
says that an upgrade is waiting, for which revision and since when. The
Mayor judges how soon it matters: a routine upgrade can wait for a natural
seam, and a fix the city needs is worth making one. To make it, the Mayor
pauses lifting: it slings no next part and starts no new line's build, in
any rig, recording the hold on each line it holds with the upgrade as its
reason, as city capacity's hold is recorded. A running build is never
stopped for it; the builds in flight run to their parts' close. The Mayor
then runs the command, which finds the seam and switches, and lifts the
holds. The card shows a held line's reason where the line is in build, and
the Mayor's Room line says that the city is paused for an upgrade, so the
operator sees why. The target is the one its owner or the owner's timer
asked for, so the Mayor completes an upgrade and never begins one.

**Rollback.** The previous generation stays in the profile, and an upgrade
that breaks a city is undone with one command, `gc weforge-method upgrade
--rollback`, under the same seam. The program keeps the current generation
and the one before it and deletes the older ones. A person's own collection
of the store can delete a profile's older generations, as
`nix-collect-garbage -d` does, so the program also holds a root of its own on
the previous generation's path, and the rollback switches to that path where
the profile no longer lists it.

**What an upgrade trusts.** An upgrade to a release verifies the signature
of the release's tag before it switches. The key it verifies against does
not exist until a release does, so the check is the release's feature, and
no release is cut without it (Left to the Mayor). Until then the command is
given a revision by someone who chose it.

**Babbie follows the head by a timer of the operator's own.** A systemd
timer in the operator's account, declared in pentaxis93-nix-config, runs
every ten minutes. It syncs Babbie's Radicle node, reads the factory's
`main` from the node's storage, where Radicle has checked the delegates'
signatures, and runs the upgrade to that revision, fetched from the same
storage. Babbie never follows the seed's HTTPS address, which proves which
server answered and not who signed the commit. The timer is the whole of
Babbie's following, and the product holds none of it. An upgrade builds, and
on Babbie a build runs under the host's one lock for heavy work, so the
timer's service holds that lock around the upgrade and waits for it with no
timeout. It stands outside the
supervisor, so it also brings a fix to a supervisor that does not start.
Between the cutover and the timer's delivery the Mayor runs the command by
hand, under the same lock.

**The programs' state.** Gas City names a pack's state directory after the
pack's cached copy, so what a program kept there was lost when the pin
moved, which a finding in weforge-method's scope records. The pack's
programs therefore keep their state in one directory for each city, outside
the city and the store, listed in the account contract. Whether Gas City's
own directory would hold still under a path import, whose directory keeps
one name across generations, is for the plan's spike; if it does, the
programs may keep to it and the contract loses the entry (Left to the
builder). A build's evidence, which one
workflow step writes under a scratch directory of Babbie's today, is written
there too.

**A release** is a tag on a revision of the factory's repository that Babbie
has run. Its version is the definition's one version, and its tag has the
form `radicle-releases` set: `releases/X.Y.Z`, or `releases/X.Y.Z-rc.N` for
a candidate, signed and annotated. The number the first release carries,
and how the two repositories' version lines meet when the `weforge` command
moves in, are the release's feature. The newest release is the supported
one, and any older one upgrades to it. Babbie never walks the path from one
release to the next, so that path is tested by machine when a release is
cut: a clean virtual machine installs the previous release, makes a city
from its template, upgrades to the candidate and must still pass. The test
needs a previous release, so it is the second release's gate and the
release's feature builds it.

The factory's repository is already fetchable by plain HTTPS git from
WeForge's seed, with no Radicle on the fetching machine. The address an
adopter is given, and a published cache of built packages, without which a
first install compiles Gas City and the programs for some minutes, are the
installer's and the release's.

### The factory's autonomy

An owner turns an autonomy setting on with one line in the `[autonomy]` table
of the city's `weforge.toml`. With no line, and with no file at all, the
factory does the cautious thing. The product has three settings.

| Line | With the line | Without it |
| --- | --- | --- |
| `merge = "factory"` | The factory merges its own proposal after its checks and review | `weforge-forge merge` refuses, and the build stops at its reviewed proposal until its owner merges |
| `proposal_deadline = "72h"` | A proposal passes at its owner's silence when that time has run | Every proposal waits for its owner's answer |
| `publish_stores = ["<scope>"]` | The bridge publishes the named scopes' stores to their forge | The bridge publishes nothing to a forge; each scope still syncs to its own hub on the machine |

**The merge.** The Mayor gives a build both of upstream's authorisations, as
today, so the build proposes and then reaches the pack's merge step. A build
in a released factory therefore ends with a reviewed pull request or patch on
the forge, which is where the pack it is built on stops when it is authorised
to. At the merge step `weforge-forge merge` learns its city as the pack's
programs do, from `--city` or from `GC_CITY`, which Gas City sets for every
session, and reads that city's line. Without the line it refuses, with a
reason that says the proposal waits to be merged by the operator, the pack's
word for the city's owner. It refuses as well where it is given no city or
cannot read the city's settings. The build then stops as any refused step
stops (weforge-method's ADR 0023): it is parked, the Mayor is mailed once,
and the briefing names the feature, the part and the proposal that wait.

The owner merges the proposal as it was tested, by a fast-forward or a merge
commit of its head. When they have, the Mayor resumes the step in place; the
step finds the proposal merged at the commit that was tested, and closes the
part. A rebase or a squash makes a commit the build did not test, and the
step's check does not confirm it: the Mayor then stops the build and closes
the part by hand, naming the owner's merge. Making the stop a stage of its
own, which the card shows, the wake notices and the build resumes from with
no hand, and settling what a build accepts as its owner's merge, are the
feature `owner-merge`. Gas City's `gastown` pack already has the shape, work
that stays blocked until a patrol sees its pull request merged, and that
feature starts from it.

Every path of the product to a merge goes through the program. The pack's
`ship` and `radicle` skills, by which a hand merges, call `weforge-forge
merge` in place of a push with git, so the line holds for a hand as for a
build.

**A proposal's deadline.** With the line, the `escalate` tool gives a
proposal that deadline, the Mayor may shorten one to no less than 24 hours
with a reason, and the watchdog passes it at silence, as today. The line's
value is 24 hours or more, and a smaller one is refused when the file is
read. Without the line, `escalate` records every proposal as one that waits,
whatever deadline it was asked for, and says so in its answer; it refuses
nothing on that account. The watchdog passes none and reminds every 72
hours, as it already does for a proposal that waits on an act only a person
can do. What the programs say of a proposal follows the city's line: the
tool's description, the message a proposal is rendered as and its reminders
say that silence is consent only where a deadline is set.

**The stores.** The bridge reads the scopes it publishes from the line
alone. Its `--push` argument and the variable `WEFORGE_BRIDGE_PUSH` go.

Three rules hold for every autonomy setting, these three and any a later
feature adds.

- **Only the file turns a setting on.** No environment variable, no order's
  override and no argument does, since each would be a way round the line.
- **The program that performs the act holds the default.** The Mayor's
  fragment says what the settings are and that the programs hold them
  whatever the Mayor intends.
- **An upgrade never makes a factory bolder.** A setting that a later release
  adds arrives off, and a line's name, once released, keeps its meaning.

**The table is its owner's alone to write.** The Mayor's fragment and the
hand's prompt say that no session of the city edits it. `gc weforge-method
autonomy` prints each setting the installed factory knows and its state in
the city; the fragment has the Mayor read it at every start and give it in the
briefing, so a line that changed is seen by its owner.

**What this holds, and what it does not.** The line holds every path the
product has to the act. The factory works with its owner's keys, so a
session that ran the forge's own tools could still push to a branch; no
program of the factory's can prevent that. The README says so, and says that
an owner who wants the branch unwritable protects it on the forge.

**What is not a setting.** A rule that the Mayor or another agent judges by
is a policy, and it is text: the rule for a deploy in WeForge's city is one,
held in the city's own facts. An owner changes such a rule by the named slot
that holds it, from the city's files or their own pack, and never here. The
slots the product offers for that are the capability `factory-policy`'s to
shape; this feature offers the Mayor's four and no more.

WeForge's city sets all three lines. The order of delivery matters there:
the city holds its lines before the programs that read them reach Babbie,
since a build would otherwise stop at its merge and the bridge would stop
publishing.

### The word, and the loop's own account

**The word.** "Feature" replaces "change" wherever it is the term, in every
text a session or an adopter acts on: weforge-commons' CONTRIBUTING,
`AGENTS.md` and README; the pack's prompts, skills, command help and workflow
texts, and the Superpowers integration's; the programs' output and help; the
city's files; and the line or two that each other repository's own
instructions give it. The ordinary word stays where it is the ordinary word:
a change to a file is a change. Accepted decision records and past specs,
plans and evidence keep their words. A test in the pack fails when the
retired term returns to the text it ships. Features designed and not yet
built write their texts with the new word (Left to the Mayor): the strategy
hooks of `personal-pack` are `feature-opened` and `feature-closed`, and its
command takes `--feature`.

The store has a bead type of its own named `feature`, which marks one bead
as new functionality. A feature's record is not of that type: it stays an
epic, since `bd` treats an epic as what holds other beads and a bead typed
`feature` as a piece of work its ready list hands out. The product creates no
bead of that type, a doctor check of the pack warns when a scope holds one
and says what a feature's record is, and the loop's skill states the
difference once.

**The loop's own account.** The description of how the work runs moves into
the factory's repository as a skill of the pack, `weforge-method.loop`. Gas
City already gives a pack's skills to every session by name, at the
installed version, so a session follows no path and reads nothing from
another project; the README links the same file for a person. The skill
holds what any city follows: what a feature is, its phases, its epic, parts
and tasks, who closes what and on what evidence, how work is found, claimed,
filed and synced, and the slug. Its command forms name the city by a
placeholder.

The Mayor's fragment, the hand's prompt and the liaison's prompt cite the
skill. Where one cites a commons record by Radicle ID today, for the three
doors or for a proposal's passing, it states the rule itself.
weforge-commons' CONTRIBUTING keeps WeForge's own arrangements, which are
its homes and members, the designing of a feature from the commons, issues,
continuous integration and where decisions are recorded, and it points to
the skill for the loop.

**What is cut or said without the machine.** The Mayor's fragment loses its
rule for the first week under the handoff, and the sentence that states the
loop ahead of a merge long since made. Its passage on the ping files, the
comments of the watchdog's and the wake's orders and the example in the
`escalate` command's help name the settings file in place of a path of
Babbie's. The programs' own strings lose Babbie's name, in the message that
tells an operator where to attach to the Mayor and in the upgrade program's
output, and the bridge makes a hub's first commit under the person's own git
identity and no longer under the operator's address.

**What is said as a released factory does it.** The fragment's sentence that
no step waits for the operator, and the two `publish` steps that say
delivery runs without waiting for the operator, are true of a city that set
its autonomy and of no other. Each is rewritten to hold in both: what waits
for the owner, and what does not, is what the city's lines say. The
fragment's example of a deploy task left open beneath a part goes with the
deploy phase. The factory's delivery document is rewritten to describe the
install and the upgrade command, and holds nothing of Babbie. How Babbie is
delivered to is described where Babbie is the subject: in the city's README
and in pentaxis93-nix-config's. Until the cutover the delivery document keeps
the procedure of the day in a dated section, the city's pin order among it.

### The records

Five records are proposed beside this spec in weforge-commons, and its last
part accepts them.

| Record | Decides | Amends |
| --- | --- | --- |
| 0024 | WeForge's repositories are arranged by offer, and the factory is one repository | None |
| 0025 | The definition carries the packs and is installed in an account, a city holds only its owner's choices, and a released factory upgrades at its owner's command | None; it carries out ADRs 0017 and 0019 |
| 0029 | The unit of work is a feature | ADRs 0003, 0005, 0008 and 0026, whose titles say "change" |
| 0030 | A feature has three phases and ends at the merge, and a deploy is its own work | ADR 0026 |
| 0031 | A released factory's defaults are cautious, and its owner sets its autonomy in the city's settings file | ADRs 0015, 0016 and 0018 |

Records 0024 and 0025 were proposed on 2026-11-13 and are not yet accepted,
so they are written whole as this spec now stands. In weforge-method's own
series the builder records that the pack is installed with the factory it
runs on, that a city's integrations and its autonomy are set in its settings
file, and that the factory is upgraded by a command; the last supersedes
that series' record of the pin's order, and says that WeForge's city keeps
that rule in its own files until its cutover.

### The names other features rely on

The light install and the first run are built against these, so they are
fixed here and not left to the build.

| Thing | Name |
| --- | --- |
| The factory's profile | `~/.local/state/nix/profiles/weforge-factory` |
| The supervisor's unit | `weforge-factory.service`, a user unit |
| The city's link to the installed factory | `factory`, at the city's root |
| The city's settings file | `weforge.toml`, at the city's root |
| Its example | `factory/weforge.example.toml`, reached through the link |
| The autonomy table and its lines | `[autonomy]`, with `merge = "factory"`, `proposal_deadline = "<duration>"` and `publish_stores = ["<scope>"]` |
| The Mayor's prompt's slots | `mayor-charter` and `strategy-tool`, an owner's pack's (`personal-pack`); `city-facts`, the city's; `weforge-methodology`, a methodology's |
| The command that prints the autonomy settings | `gc weforge-method autonomy` |
| The command that upgrades the factory | `gc weforge-method upgrade`, with `--rollback` |
| The skill that describes the loop | `weforge-method.loop` |
| The version | The root `Cargo.toml` of the factory's repository |
| A release's tag | `releases/X.Y.Z`, and `releases/X.Y.Z-rc.N` for a candidate |

### The checks

- Each pinned tool reports the version it is pinned at. The two pin checks
  move here from pentaxis93-nix-config.
- The programs' tests and the pack's tests run as today.
- The template lints, once for each provider's copy, and the test of what the
  template is free of passes.
- In a virtual machine, the machine module gives an account the factory. A
  city is made from each provider's copy of the template, with the provider's
  readiness probe skipped. The supervisor is active under the definition's
  unit and wrote none of its own, the doctor's checks of the pack pass, and
  the account holds what the manifest lists and nothing else.
- With no settings file, and with one that holds no `[autonomy]` table,
  `weforge-forge merge` refuses and names the operator's merge; `escalate`,
  with no channel configured and whatever deadline it is asked for, records a
  proposal that waits; the watchdog, its clock moved past any deadline,
  passes none; and the bridge publishes no scope. With each line set, the
  merge runs, a proposal passes at its deadline and the named scopes are
  published. An environment variable or an argument that names a setting
  changes nothing.
- The `ship` and `radicle` skills name `weforge-forge merge` and no push to a
  default branch.
- A scope that holds a bead typed `feature` draws the doctor's warning, and
  so does a template name that no prompt calls.
- A settings file with a line the factory does not know is an error in every
  program that reads it, and no autonomy setting is on under it.
- The wrapped `gc`, run under a Gas City home that is not the account's, sets
  no delegation to the unit.
- The card prints three stages and no deploy row, and a `phase:deploy` bead
  changes nothing it prints.
- No order of any shipped pack runs the upgrade.
- The test that the retired term is not in the shipped text passes.

No provider can be logged in inside a check, so a Mayor that answers is
proven on Babbie, in the scratch cities of Babbie's move.

### Babbie's move

Each step leaves the city working, and every step before the last is undone
in minutes.

1. **Build.** The definition is built in the factory's repository. Nothing on
   Babbie changes.
2. **Install beside.** The factory is installed in the operator's account, as
   its own profile, beside the system's tools. It is on no `PATH`, so nothing
   uses it yet. The steps that install it are written in the factory's
   README, by hand until the light install automates them, and they are that
   feature's starting point.
3. **Prove in scratch.** A scratch city on Claude alone and one on Codex
   alone are made from the template with the installed factory. One
   supervisor serves an account's Gas City home and holds one API port, and
   until the cutover that is the live city's, under the old unit. The scratch
   cities therefore run under a Gas City home of their own, with a supervisor
   and a port of their own, started from the installed factory in the
   foreground, with a runtime directory, a tmux directory and a `TMPDIR` of
   their own, so that they neither join the live supervisor, which would run
   them on the old tools, nor contend with it. Each one's Mayor starts and
   answers, the doctor passes, and the city and its home are removed. The
   account then holds what the manifest lists.
4. **Rewrite the city's files.** WeForge's city becomes the template plus its
   choices, on a branch. Its three autonomy lines are in the city's
   `weforge.toml` before any program that reads them runs on Babbie, whether
   that program arrives at the cutover or by a delivery before it. In a
   scratch copy, Gas City's resolved configuration before and after must be
   equal but for the differences the plan names in advance: the packs'
   sources, the settings that moved to the settings file, the Mayor's agent,
   which arrives from the definition with a working directory of its own, and
   the channel's declaration.
5. **Cut over, at a seam with no build in flight.** The city's files merge,
   the old supervisor unit stops and the definition's starts. Gas City adopts
   the running sessions again, as at any restart of the supervisor. The
   city's tmux server outlives the old unit and would give every session
   started after the cutover the old unit's environment, so its global
   environment is set to the new unit's at the cutover. The old unit is
   masked in the account, so that a restart of Babbie before the clean-up
   starts the definition's unit alone. The city's pin comes to rest first: a
   move in progress is finished, its waiting task is closed, and the new files
   leave its order and its check out. The old unit and the old files remain,
   so the way back is one command, one revert and the removal of the `factory`
   link, and the revert brings the pin's order back.
6. **Clean up.** pentaxis93-nix-config drops `beads.nix`, `gascity.nix`,
   `weforge-method.nix`, the harness pins and the two pin checks, and its
   README and `AGENTS.md` say what the repository now is. It gains the timer
   by which Babbie follows the factory's `main`. weforge-infra takes `bd` and
   Dolt for the compute pool from the definition, and its guest check reads
   the new arrangement. Delivering both restarts Babbie, the last restart the
   factory causes: it is a deploy the Mayor files and runs as any other, and
   it may carry other features' work. It may be weforge-infra's restart deploy
   from Babbie, once that deploy's confirmation knows the factory's unit and
   where it carries nothing that repository protects; otherwise a workstation
   makes it. The pin program leaves the factory's repository after it.

## Findings this feature takes

| Finding | Disposition |
| --- | --- |
| The machine-wide Beads session hooks: pentaxis93-nix-config gives every Claude session on Babbie a `bd prime` hook and an actor-naming hook, names Codex sessions in `/etc/zshenv` and merges `bd`'s hooks into `~/.codex/hooks.json`. They predate the city, and a hand the city started on 2026-11-13 received `bd prime`'s generic protocol beside its own instructions | Filed under the slug in the city's scope and decided by the operator: removed, delivered and verified before part 1 is built, so that the definition is built on the clean state |
| The pack's state directory moves at every pin move (weforge-method's scope) | Taken whole, by the programs' one state directory for each city |
| The city's README gives recreation steps that Gas City 1.5.1's source refuses | Taken whole: the README's steps are replaced by the making of a city from the template |
| `bd` and Dolt are pinned twice | Taken whole |
| The machine-wide Claude settings in pentaxis93-nix-config enable an auto-updating Superpowers plugin for every Claude session on Babbie, the city's among them, beside the pinned Superpowers pack | Filed under the slug in the city's scope and decided by the operator: removed with the session hooks, before part 1 is built. A city's sessions take Superpowers from the pinned pack alone |
| The plan had Babbie follow the factory's `main` at the seed's plain HTTPS address, which checks no signature | Taken whole: Babbie's timer reads `main` from its own Radicle node |
| The pack's `publish` step that writes a build's evidence names a scratch directory of Babbie's, which the test of 2026-11-13 would not have caught | Taken whole: the evidence is written in the programs' state directory, and the test fails on a machine's own layout |
| The pack's prompts cite weforge-commons by Radicle ID for how the work runs | Taken whole, by the skill `weforge-method.loop` |
| The bridge makes a hub's first commit under the operator's own git address, in the product's code | Taken whole: the commit is made under the person's own git identity |
| The pack's `ship` and `radicle` skills merge by a push with git, past the forge program | Taken whole: they call `weforge-forge merge` |
| `escalate` records nothing when no ping file is configured, and the watchdog reports an unset ping as a fault, where the spec of 2026-11-13 said every integration is off without failure | Taken whole, as work this feature names |
| This spec had two copies that had diverged, one in weforge-commons with the owner's pack named among WeForge's city's choices, one in weforge-method revised from the plan's spike | Taken whole: this text is written from both, and the planning session replaces the home's copy with it |

## Parts, in order

The removal of the legacy session hooks and of the machine-wide
Superpowers plugin comes before part 1.

1. *weforge-method, the factory.* The flake's four outputs with their pins;
   the packs as an output and the gascity packs as an input; the wrapped
   `gc`; the supervisor's unit; the account contract and the machine module;
   the template and its two copies; the example settings file; WeForge's
   defaults and the doctor check of the copied remainder; the programs'
   reading of the settings file and their one state directory; the channel
   declared in the pack; a proposal recorded and nothing reported as a fault
   where no channel is configured; the `[autonomy]` table, held by
   `weforge-forge merge`, by `escalate` and the watchdog and by the bridge,
   the skills' merge through the forge program, and the `autonomy` command;
   the `upgrade` command in place of `pin`, with no order, its check, and the
   fragment's passage on making a seam for it, the pin program kept beside it
   as the bridge of WeForge's city; the deploy phase out of the
   fragment and the card; the skill `weforge-method.loop` and the prompts
   that cite it; the word in the pack's text and the programs' output, and
   the doctor checks of the store's `feature` type and of a template name
   that nothing calls; the cuts, in the pack's text and the programs'
   strings; the test of what the product is free of; the checks; the README,
   with the account's install steps and the autonomy settings,
   `docs/delivery.md` rewritten, and the records in that repository's series.
   Dispatched. The pack keeps serving today's city until the cutover: an
   override in `[orders]` still sets an integration, and the city's pin follows
   by an order in the city's own files, which stands, with the operator's
   configuration naming the programs' package, before a commit without the
   pack's order is first delivered. An autonomy setting is
   read from the settings file alone, which is why the city holds its lines
   first (part 3).
2. *Babbie, the install beside and the scratch cities.* The Mayor, with a
   hand.
3. *The city.* Its files as the template plus WeForge's choices, checked in a
   scratch copy; its three autonomy lines, set before the programs that read
   them reach Babbie; the cutover; `packs.lock` and `.mcp.json` removed; a
   deploy as an item of the city's store, the rule for it among the city's
   facts, and the open deploy phase beads closed; the word in its files; its
   README, which describes how Babbie is delivered to, and `AGENTS.md`. The
   Mayor.
4. *pentaxis93-nix-config.* The removals; the timer by which Babbie follows
   the factory's `main` through its Radicle node; the word in its
   instructions. A hand.
5. *weforge-infra.* The pool's input and the guest's check; the word in its
   instructions. A hand. The restart of Babbie that delivers parts 4 and 5 is
   a deploy the Mayor files and runs.
6. *weforge-commons.* The five records accepted, each "Amended by" line on
   the records they amend, and a line on ADRs 0017 and 0019 that names the
   record which carried out their consequences; CONTRIBUTING kept for
   WeForge's own arrangements and pointed at the skill for the loop, with the
   deploy phase gone; the word in CONTRIBUTING, `AGENTS.md` and the README;
   the README's index. A hand. It follows part 1, whose skill it points to.
7. *The other members.* The word in the instructions of the repositories
   called weforge, weforge-explorer, weforge-internal, gazette-works and
   weforge-docket today, one small patch to each. A hand.

## Completion

The feature is complete when:

- Babbie's city runs its tools, programs and packs from one installed
  revision of the definition, in the operator's account, and the city's
  repository holds no `packs.lock`;
- the resolved configuration matched across the cutover but for the named
  differences, and the sessions running at the cutover survived it;
- afterwards the next merge to the factory's `main` that changes a program,
  of whatever feature, reached Babbie by the operator's timer alone: read
  from Babbie's Radicle node, checked in a scratch copy, switched, with no
  restart of Babbie, no workstation and no hand;
- a dispatched part of any feature then merged through the loop, in
  WeForge's city with its autonomy lines set, with no hand between the sling
  and the part's close;
- the checks show that with no settings file the merge is refused, no
  proposal passes and no store is published;
- a scratch city came up from the template on Claude alone and on Codex
  alone, its Mayor answered, and each was removed leaving the account as the
  manifest says;
- pentaxis93-nix-config holds no factory module, and weforge-infra pins the
  factory through nothing else;
- the checks pass, the test of what the product is free of among them: no
  text the factory ships names a deploy phase, the retired term, or anything
  outside the product;
- the five records are on weforge-commons' `main`.

The measure is in the third condition: one merge and no restart, against
three repositories, two patches and a restart on 2026-11-13.

## Left to the Mayor

- **The legacy session hooks and the machine-wide Superpowers plugin** are
  removed ahead of part 1, by the operator's decision of 2026-11-13, and the
  city is verified without them.
- **The feature `owner-merge`,** a gate of the factory release: the stop at a
  proposal becomes a stage of its own, which the card shows, the wake notices
  when the owner has merged and the build resumes from with no hand; and it
  settles what a build accepts as its owner's merge, a rebase or a squash
  among them, on each forge. It is filed under this slug in the city's scope
  and opens through the Mayor as any feature does.
- **The release's signature check,** a gate of the factory release: an
  upgrade to a release verifies the tag's signature before it switches. Filed
  with the release's feature.
- **The autonomy lines before the programs.** WeForge's city holds its three
  lines before a program that reads them reaches Babbie, by whatever delivery
  it arrives.
- **The features in flight.** Each feature designed and not yet built writes
  "feature" for the unit of work and gives the work three phases; the Mayor
  amends their open briefs and plans, as for the features amended on this
  one's account before. `personal-pack`'s spec is amended on its own branch
  for its three public names that hold the old word.
- **The plan and the build's inputs** of this feature are written again from
  this spec, by a planning session the Mayor starts, which also replaces the
  home's copy of the spec.
- **The structure's other moves,** each with the feature that carries it: the
  three names, `weforge`, `weforge-hub` and `weforge-city`, at the first-run
  feature, when the `weforge` command moves into the factory's repository;
  the city and gazette-craft into the members list and weforge-attic and
  weforge-original-database-archive into the retired list, with the public
  steps; the three proof repositories deleted; a retirement notice in
  pentaxis93-babbie-ops.
- **Three findings of the survey, with no verdict here:** the Gazette guest's
  design pins two scripts from the retired weforge-ops, to be checked before
  that repository is treated as history only; the crate `agent-launch` is
  copied between gazette-works and docket and has drifted, which is the home
  team's design to settle; and weforge-infra builds the Explorer and the
  seed's tools by recipes of its own beside those in their source
  repositories.
- **The delivery on Codex alone** is named as a gate of the factory release,
  and the documents say a fresh city runs on either subscription only once it
  has passed.
- **For the light install's brainstorm:** the account contract is what it
  installs and removes; the upgrade command is what it wraps; whether Gas
  City's home is moved with `GC_HOME` so that an uninstall removes one
  directory, and whether Dolt's is moved likewise, since few people have a
  `~/.dolt` before the factory and an uninstall must neither leave one it
  made nor remove one it found; whether a trial account lingers; the Nix
  bootstrap and its removal; the public address; and the fact that a city's
  sessions read the person's own harness configuration, their hooks, plugins
  and instructions among it, since the factory works as the person.
- **For the release's feature:** the first version's number, the signing key
  and the check against it, the published cache, and the upgrade test.
- **Record numbers.** The three new records take the next free numbers on
  this branch, 0029 to 0031. Where another branch takes one first, whichever
  merges second is renumbered.

## What the spike settled

The plan's spike ran on 2026-11-13 in a scratch city on the city's pins,
with its own Gas City home, supervisor and port, and touched nothing of the
running city. Its log is the plan's.

- *`gc init --from`* makes a working city from the template, for either
  provider's copy, once the city's directory holds the `factory` link.
- *What the copied files hold,* and what the defaults carry, as The
  template and the city now states: the Mayor's agent in a pack, the rest in
  a fragment, an owner's overrides in a fragment of their own, and four
  imports for each rig.
- *Every pack reaches a city by path,* with no network and no lock entry,
  once core and `bd` come from the definition too; the gascity pack at the
  city's pin was never the binary's bundle.
- *A session open across a switch* reads the new generation's text of
  every skill and file it already has at once, through the link; it keeps
  the prompt it started with and lacks what is new until it restarts. A
  soft reload restarts nothing. The seam stands.
- *Python* is reached by name as well as by first line, and the build binds
  both in its copies.
- *A scratch city* runs beside the live one under a Gas City home, a
  supervisor and a port of its own, the supervisor in the foreground.
- *The supervisor's sessions* find the account's own toolchain when the unit
  starts the supervisor through the account's login shell, and a tmux
  server keeps its first environment, which the cutover sets.
- *An MCP server declared for the Mayor's agent* is projected for each
  harness into the Mayor's own working directory.

## Left to the builder

The amendment of 2026-11-16 rests on points that were read and not run. The
plan's spike runs each before anything depends on it, and where a result
contradicts this spec the spec is revised in one statement.

- That the storage of Babbie's Radicle node gives Nix the factory's `main` as
  the delegates' signatures set it, and that a revision can be built from it.
- That a command which restarts the supervisor's unit, run from a shell, from
  a timer and from a session of the city, outlives the restart.
- That a build whose merge was refused is parked; that after its owner has
  merged the proposal as tested, with the target branch moved meanwhile, the
  resumed step finds the merge and closes the part; and what the step does
  after a rebase.
- That the last step of a build stopped at its proposal, resumed after a
  switch, runs rightly from the newer pack.
- Whether Gas City's own state directory for a pack holds still across
  generations under a path import.
- That the root the upgrade program holds on the previous generation survives
  both of Babbie's collections and a collection that deletes old generations,
  and that a rollback to it works.
- What template name a session of an agent that arrives from a pack carries,
  for the programs that find the Mayor by it.

The builder decides: the names of the defaults' files; the manifest's form;
the place of the programs' state directory; the form of the `autonomy`
command's output; the names of the check that reports an upgrade that waits
and of the one that warns of a bead typed `feature`; the identity the bridge
commits under where a person has set none; the patterns of the test of what
the product is free of, and its list of what is allowed by name; how the
loop's text divides between the skill and weforge-commons' CONTRIBUTING,
within the rule that the skill holds what any city follows; and the names and
numbers of the records in weforge-method's series.

## Inputs

- The handover brief of 2026-11-13, in the operator's own record, with what
  it names there: the roadmap method, the capability `one-command-install`,
  the factory release, the on-ramp's decisions, the distribution analogy, and
  the outcome of the strategy session `release-milestones`.
- The brainstorm's exchange of 2026-11-13 with the operator, whose decisions
  this spec states.
- The Mayor's handover of 2026-11-16 for the amendment, the operator's
  decision of that day as the liaison recorded it on this feature's epic, and
  the brainstorm's exchange of 2026-11-16 with the operator, whose twelve
  decisions are under Approaches.
- weforge-commons: `README.md`, `CONTRIBUTING.md`, `AGENTS.md` and ADRs 0002,
  0015 to 0026 and 0028.
- The survey of 2026-11-13, of every member, every retired and attic
  repository, the city, pentaxis93-nix-config, vane and the other checkouts
  beside them: each one's stated role, what it holds, who consumes it and
  whether it is live.
- How Babbie's factory is built: pentaxis93-nix-config's `flake.nix`,
  `modules/gascity.nix`, `modules/beads.nix`, `modules/weforge-method.nix`,
  `modules/terminal.nix`, `modules/home.nix`, `modules/workspace.nix` and
  `hosts/babbie`; weforge-infra's `flake.nix` and `os/guest/babbie`; the
  city's `city.toml`, `pack.toml`, `packs.lock`, `AGENTS.md`, `README.md` and
  Mayor's prompt.
- weforge-method: `flake.nix`, `README.md`, `docs/delivery.md`, the orders,
  `src/bin/bridge.rs`, and the specs of clean close, city capacity and the
  GitHub adapter, with the adapter's plan. On 2026-11-16: the Mayor's
  fragment, the hand's and the liaison's prompts, the `publish` formula and
  its merge step, the capacity program's reading of the phases, the
  watchdog's passing of a proposal, the pin's order and help, this feature's
  plan with its decisions and its spike, and `personal-pack`'s spec.
- The city upgrade's record, in the city's repository:
  `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, its shape,
  changes 7 and 8, and its conventions.
- Gas City's source at v1.5.1: the resolution of imports and includes, the
  site binding, `gc init`, the supervisor's install and delegation, the hooks
  and the materialisation of a session's files, and the builtin packs; and on
  2026-11-16 the rendering of a prompt's templates, the scanning of orders
  and their overrides, and what a pack may patch.
- gascity-packs at the city's pin: the `gascity` pack's `publish` formula and
  Mayor's skill, and the `gastown` pack's refinery.
- The operator's shaping notes on factory policy and on the factory's
  contract with its environment, in their own record.
- A second review of 2026-11-16, which the operator brought, and its points,
  each taken, declined or sent on: the wrapper's delegation under another Gas
  City home; the profile's path in a session's environment; a line of the
  settings file that the factory does not know; a template name that nothing
  calls; how the forge program learns its city; the rollback's own root in
  the store; the line between a setting and a policy; and Dolt's home, which
  is the light install's. Its proposal that the stop at a proposal be a clean
  state now is `owner-merge`'s.
- The outside review of 2026-11-16 and its findings, each taken or named for
  the plan's spike: what an owner's merge must be for a build to confirm it;
  a build stopped at its proposal that would have held every upgrade; the
  skills' merge past the forge program, and what the enforcement holds; the
  channel's and the watchdog's behaviour with nothing configured; `escalate`
  under a proposal that waits; the `gastown` pack's merge; the completion
  conditions that no part produced; every write the factory makes on a forge;
  the bridge's publishing as an autonomy setting; the programs' strings and
  the operator's address in the bridge; the shape of the retired-word test;
  the templates other features rely on; which cities an upgrade moves; and
  the state directory's name under a path import.
- The operator's standing decision of 2026-11-16 on deploys, in the city's
  scope.
- The release procedure of the repository called `weforge` today,
  `docs/release.md`, for the form of a version and a release's tag.
- The Mayor's mail of 2026-11-13 on clean close's `weforge-pin`.
- The outside review of 2026-11-13 and its seven findings, each taken: the
  seam, the scratch cities' own Gas City home, the account-wide switch, the
  profile as the store's root, no runtime ahead of a project's own, the
  provider's own copy in the doctor check, the fixed names, and the example
  settings file kept in the installed factory.
