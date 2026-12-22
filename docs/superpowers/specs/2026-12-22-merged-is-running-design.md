# merged-is-running: design

Date: 2026-12-22

Slug: merged-is-running

Home: weforge-method, with weforge-infra

Status: derived alone, on the pinch route, on 2026-12-22, by a hand of the
weforge-method rig on Claude Opus 5.6 (`claude-opus-5-6[1m]`), from the Mayor's
charge of 02:23Z and the brief on the change's epic. The operator was not in
the chair. Every answer that would have been theirs is marked so under Answered
from silence. Reviewed on 2026-12-22 by `gpt-6.2-sol` at high effort, in Codex
(the run's record shows that model), read-only against the live repositories.
Its first review, of `889a6107`, found the design approvable after revision,
with fourteen findings. Its second, of `29cab2d7`, found the revision
approvable after revision, with eleven. The liaison approved it at `4a5671a3`
with three points, which are written into this text. A third, short review read
the first of them, with eight findings. The Outside review says where each
went.

Sources read: weforge-method at `b638b5be`, with factory-definition's design
and plan, workflow-deep-dive's design and plan, and
`skills/derivation/SKILL.md`, the method followed here; weforge-infra at
`e25c9952`, with change-path's design, plan, and patch, which merged as
`3ac6a6e9` during the review, and city-home's approved design; weforge-commons
at `7f668a3`; pentaxis93-nix-config at `0925a16`, for factory-machine's design;
the city's repository at `07fc1c0`; Gas City's source at v1.5.1; and
microvm.nix, deploy-rs, and nixpkgs at the revisions weforge-infra's lock
names. The operator's standing decisions and the planning store were read on
2026-12-22 between 02:27Z and 02:52Z. Nothing was deployed, built, or run on a
machine for this design. weforge-infra is private, so its interfaces are named
here only as far as another repository depends on them. Claims that these
sources do not establish are marked [unverified] and gathered under Unverified
repository claims (for the plan).

## Intent

A merge and its running are two facts today, and people carry the distance
between them. A session that wants to know what a machine runs reads a status
diary of about five hundred lines in weforge-infra's instructions. Such texts go
stale: that repository's README still says that a guest deployed on 30 November
has not been. A fix for one guest of `metal-1` waits for a restart of Babbie,
the guest the whole city lives on. And an edit of the city's own configuration
has closed every running hand of the city, which nobody saw before it landed.

After this change:

- Each machine carries the revision its system was made from. One command
  compares that with `main` and says what is merged and does not run yet. No
  text says it.
- A merge restarts only what it changes. Most merges go live by themselves or by
  one act that touches no other tenant.
- A change to a city's own configuration shows, before it lands, what it alters,
  a removed agent or session among it. It lands in the way that restarts the
  fewest open sessions.

The last matters most in a client's city, where nobody at hand can read a
configuration.

## Decided and proposed

### Decided by the operator before this session

- **The factory is installed from its definition, in the account**
  (2026-11-13 and 2026-11-16, factory-definition's two brainstorms). The
  definition carries the packs and their programs together. Babbie follows the
  factory's `main` by a timer of the operator's own, with no restart of Babbie.
  Reason: a pack and its programs that arrive by two roads can disagree, and
  each new program cost three repositories and a restart from a workstation.
- **A released factory knows no deploy** (2026-11-16). The product's build stops
  where the build it is made from stops. Reason: automatic deployment is a
  preference of the operator's own that could hurt a naive user.
- **A deploy is on demand, with no approval for each, one that restarts Babbie
  included** (2026-11-16). Reason: deploys come daily or more often, and an
  approval gates the system without protecting it. The operator's part is the
  policy and an environment that makes a mistake cheap.
- **A mechanism upstream already has** (2026-11-17). Upstream's way is the
  default, and a departure needs a recorded reason. Reason: a native mechanism
  is one WeForge can count on without maintaining it.
- **What may stop work** (2026-11-28). Only a real dependency does. Reason:
  holds outlived their reasons.
- **Following a field's convention** (2026-12-10). It is the default, and a
  departure names the convention and its reason. Reason: conventions usually
  carry good ones.
- **The city applies its own reviewed changes** (2026-12-18). The operator's
  hand stays only where the machine truly needs it. Reason: it takes them out
  of the city's critical path, and reverting the commit is the way back.
- **Less internal machinery** (2026-12-19). A principle: new machinery is built
  only where what exists cannot carry the work, and the design says why.
  Reason: everything built must be kept working for its whole life.
- **change-path's Decision 1** (2026-12-20). The restart deploy is built now,
  ahead of factory-machine's door, with a check that sends protected paths to a
  workstation. The operator chose the recommendation and gave no separate
  reason.
- **change-path's Decision 2** (2026-12-20). weforge-method's programs and
  `song-release` stay pinned in Babbie's system and arrive by the restart
  deploy. The other option moved the programs out to follow `main` through the
  compute pool. The operator chose the recommendation and gave no separate
  reason. Its reason was that one delivery mechanism covers every change to
  Babbie and a second update system on it is avoided. The record names no end
  to the decision, and does not mention factory-definition.
- **The city costs the operator less, in time, attention, and money**
  (2026-12-21). It was given as a choice among options, with no further reason.

### Set by the Mayor and the liaison before this session

- change-path is the bridge until factory-definition's cutover, and the
  definition is the destination (the liaison's reading, 2026-12-22). This design
  settles it against both plans.
- One stamp, designed once. No new program, session, or store. Nothing on the
  private city's road waits on this change (the epic's brief).
- No design adds an order until dispatch keeps up (the liaison, 2026-12-21).

### Decided by the operator in this session

None: the operator was not in the chair.

### Proposed by this design

1. **The definition is the destination, and change-path is the bridge for the
   factory's programs.** Its restart deploy outlives the bridge, for what stays
   in Babbie's system.
2. **The stamp is part of what is activated.** It travels in the deployed
   profile, so it rolls back with it and no writer can forget it.
3. **One read compares it with `main`**, on the Mayor's card.
4. **Each machine carries only the programs it runs**, so that a fix to one
   guest's program restarts that guest alone.
5. **No guest gets a deploy of its own.** With 1 and 4 done, too little would be
   left for it to save.
6. **A change to the city shows its effect in its proposal and lands softly.**

## Design

### 1. The two roads

The two approved designs answer the same question at different times, and
neither names the other.

| | change-path | factory-definition |
| --- | --- | --- |
| Where the factory's programs live | Babbie's system | A profile in the account |
| How a merge reaches them | A pin moved in weforge-infra, then the restart deploy | The operator's timer, then one switch of the profile |
| What stops with it | Babbie and every session | Nothing, but for a restart of the supervisor that keeps its sessions |
| What keeps pack and programs level | The `pin` order, which waits | They are installed as one thing |

**This design takes the definition as the destination.** The operator approved
it whole and for this purpose, and a hosted city runs the factory it installs.
That Decision 2 of 2026-12-20 ends at the cutover is this design's reading and
the liaison's, and not the operator's word.

**The hard side of that reading.** The decision's recorded reason was to avoid a
second update system on Babbie. The definition's timer is one. After the cutover
the timer updates the factory's programs and the restart deploy goes on updating
Babbie's system, so Babbie has two, each for its own things. The programs
themselves have one road at every moment, and that does not meet the reason in
full. What speaks for the reading all the same: the operator approved the
definition whole for this purpose, it installs a pack and its programs as one
thing, and it stops no session when it updates. The liaison brings the question to
the operator (For the operator, 1). Their word is needed before the cutover, and
nothing waits on it until then. Until the cutover Decision 2 holds as it was
given, and both records say whose the reading is.

**What ends at the cutover and what stays:**

| Thing | After the cutover |
| --- | --- |
| The restart deploy, its confirmation, its check, and the base it keeps | Stays, for Babbie's system: nixpkgs, the operator's configuration, Babbie's modules, `song-release`, and the few programs of weforge-infra that Babbie runs |
| The scan before a merge | Stays |
| Moving weforge-method's pin in weforge-infra for Babbie | Ends. The compute pool keeps an input of its own |
| The `pin` order, its program, and the wait for level programs | End |
| The steps in weforge-method's `docs/delivery.md` for a deploy of Babbie | Leave the product, for the city's own facts and weforge-infra's guide |

**Nothing more is built on the bridge.** change-path's Parts 2 and 4 go ahead as
approved: they are short texts, needed from the first restart deploy until the
cutover, and most of what they say about a restart stays true after it. This
design adds nothing to the pin program or to the steps that move a pin, and only
keeps the program for as long as the bridge stands (below, point 2).

**What meeting change-path changes in factory-definition's plan.** Part 1 here
amends it in five points. The Mayor carries them into the tasks already made.

1. **After the cutover a restart deploy needs a mended confirmation.**
   change-path's confirmation requires the city's supervisor to be up, by the
   name of today's unit. The cutover masks that unit and starts another, so
   every restart deploy after it would time out and roll back. The review found
   it, and the Mayor has filed the fix for change-path to make. Until the fix
   is deployed, a deploy that restarts Babbie after the cutover goes by a
   workstation, as the plan has it now. The cutover switches
   supervisors, does not restart Babbie, and need not wait.
2. **The pin follows by itself until the cutover.** The plan as it stood on
   2026-12-21 had its Part 5 remove the pin program and its order, and the pin
   moved by hand from then on.
   The cutover now stands behind the private city, so that would be weeks of
   merges, each with an act that is easily forgotten or done out of order. The
   order and its program are the bridge's and end with it. The code allows
   this: the program names its state by the city and not by the pack that runs
   it, and Gas City reads a city's own orders last, so that one replaces a
   pack's of the same name. So:
   - *The order moves to this city's own files,* with its check, registered as
     the city's own, and the Mayor's passage on it. A hand's small patch does
     it, and the city's order is seen to run before a system that holds Part 5
     is delivered. A city made from the template gets none of the three.
   - *Part 5 writes the upgrade beside the pin program* and not in its place.
     The two share the making of a scratch copy. The pack loses its `pin`
     order, its `pin` command, and its check. Each text that names the command,
     in the delivery guide, the benchmark's resume, and change-path's
     acceptance, then names `weforge-pin --check`.
   - *The program stays in the package of the pack's programs* and is left out
     of the installed factory. Part 5 makes the factory the flake's default
     package, which is the one Babbie's system takes today. So the operator's
     configuration names the programs' package before that delivery, or the
     system would lose the pin program and take the factory in its place.
   - *The new check for an upgrade that waits* reports nothing in a city with no
     `factory` link, since the profile is installed beside the live city first.
   - *At the cutover* a pin's move in progress is finished and its waiting task
     closed, and the city's new files leave the order and the check out. The
     way back removes the `factory` link and brings them back with the reverted
     files. The program's source goes from weforge-method once Parts 9 and 10
     are deployed, since until then the way back still needs it.

   Nothing else of the pin changes. It waits for level programs, checks in a
   scratch copy, and opens the route audit as it does today, and change-path's
   aims and its acceptance hold as approved.
3. **The deploy of its Parts 9 and 10** may be a restart deploy from Babbie,
   once point 1's fix is deployed and where it carries no protected path.
   Otherwise it is a workstation's, as planned. Between the cutover and that
   deploy the Mayor runs the upgrade by hand, as the plan already has it.
4. **The timer's build takes the host's lock.** On Babbie a Nix build runs
   under one lock for heavy work, which came after the plan was written. The
   service of its Task 9.1 holds it around the upgrade and waits for it with no
   timeout. systemd starts no second run of a service that is still running, so
   two never wait. The upgrade itself is the product's and knows no lock of
   this host's.
5. **Its comparison of the city's configuration** (Task 8.2) may take its first
   listing from this change's command, if that is there by then. Every proof the
   task names stays, and is made by hand as planned if the command is not there.
   The cutover does not wait for it.

change-path's design gains one dated note: this reading of Decision 2, whose it
is, and what of its text ends at the cutover.

### 2. The stamp

Three things can hold the revision a machine runs.

| Form | What speaks against it |
| --- | --- |
| Written on the host by whoever deploys | It is a second fact beside the first. A failed write, a rollback, or an activation by another hand leaves it wrong |
| NixOS's own `system.configurationRevision` | The convention. Its value enters the system itself, so every commit makes a new system, even one that only edits a document. It changes the system path, which restarts a unit that watches that path. And it says nothing of guests |
| In the deployed profile, beside the system | A departure from the convention. It is chosen |

deploy-rs activates a small environment that holds the system and the script
that switches to it. deploy-rs and change-path's engine pass over any other file
in it [unverified]. weforge-infra adds one, in this form:

```json
{
  "version": 1,
  "revision": "<full commit>",
  "system": "/nix/store/<hash>-nixos-system-host",
  "holds": { "factory": "<commit>" },
  "guests": {
    "web": {
      "system": "/nix/store/<hash>-nixos-system-web",
      "holds": { "site": "<commit>" }
    }
  }
}
```

- `revision` is the checkout's commit. A checkout with changes gives the commit
  with `-dirty`, as Nix does, and a reader says that it is no commit of `main`.
- `system` is the system the environment activates. The environment and the
  system are different store paths, and the reader compares systems.
- `holds` names the commit of each WeForge repository whose code the machine
  carries by a pin.

It has the properties the question needs. It cannot disagree with what it was
activated with, since the file and the system are in one store path, and a
rollback brings back the earlier file. It has no writer, so no step or failure
is added to a deploy. It changes no system, so no unit restarts for a stamp.
And history is kept already: each host keeps its newest ten generations, and
each now names its revision.

**What the reader may claim.** The stamp says which revision *asks for* a
system, and that is all a match proves. It does not say when the system was
activated, by which deploy, or that its activation is over. The reader starts
from what runs and looks for its name:

1. A host's running system is `/run/current-system`. It **matches** the newest
   kept generation whose `system` is the same.
2. A guest's running system is the one it booted, which stands on its kernel
   command line. The host sees that line in the guest's process, and the
   reading's account may read it there [unverified]. It matches the newest kept
   generation that gives the guest that system. WeForge's guests change by a
   restart and never from inside, so what a guest booted is what it runs.
3. A system no kept generation holds is `unstamped`. A process that cannot be
   read, or is not there, is `unread` or `down`.

The newest match is right where several generations hold the same system. They
ask for the same thing, so the machine runs what the later one asks, whichever
of them was activated. A commit that edits a document, once deployed, reads as
level, and so does a guest that a deploy left alone.

`pending` is said apart. A host is pending when the profile's current generation
asks for another system than the one that runs. A guest is pending when that
generation asks for another system than it booted, or when the runner installed
for it is not the one recorded at its start. A failed restart, a deploy for the
next boot, and a change to a guest's memory alone read so. microvm.nix records
the runner at an ordinary start and not when a crashed guest is brought back, so
such a guest may read as pending when it is not. That errs the safe way. The
match is about a guest's system alone. What the host gives it from outside, its
memory and its shares, is read only through `pending`.

**An activation that is still being confirmed** already matches the new
revision. So the reading alone never closes a deploy (section 3).

**The installed factory has its stamp by design.** factory-definition's
`release.toml` lies in the factory's profile, names its revision, and rolls back
with it. This change adds nothing there.

**change-path's base is another fact, and stays as it is.** It marks how far the
check has seen, and by change-path's own rule a plain deploy from Babbie never
advances it. That is the commonest deploy, so the base cannot say what runs. A
stamp that lagged on purpose would be wrong for every reader here, and a base
that advanced with each deploy would let a protected change pass the check. The
epic asks for the stamp change-path writes "where it will do". Here it will not.

### 3. One read

**The machines' side.** A session on Babbie can already take one fixed,
read-only reading of `metal-1`. It gains a second fixed word, `standing`, which
answers at once. Any other request still gets the reading of today. The command
in weforge-infra that asks for it goes through every host the repository
declares and prints the list of places it answers for, then their lines:

```text
standing 1: host-a web host-b press
weforge-infra   host-a   <commit>  runs      :!docs :!tests :!*.md
site            web      <commit>  runs      :!docs
weforge-infra   host-b   -         unread
news            press    -         follows
```

The fields are the repository, the place, the commit it matches, its state, and
Git path patterns that say which merges can concern it. The state is `runs`,
`pending`, or why there is no commit; only the card's program knows `main`, and
so says what is level or behind. A place has one line for
the repository that declares it and one for each entry of its `holds`, read from
the generation it matches. The hosts come from the repository's declaration and
the guests from the host's stamp, so a host that does not answer is still on the
first line, and a place there with no line of its own is a fault of the read and
is shown as one. A service that follows its trunk has the state `follows`: its
own health check tells of a build that fails, this read does not say what it
runs, and it is never counted as level.

The patterns are there because one repository declares every machine. Without
them a machine that changes seldom would read as behind after each merge that
concerns another. They are an estimate and are worded as one, since the exact
answer needs an evaluation of every machine. Each names what cannot concern a
place, and every path none of them names is counted. Nothing is closed on them.

**The city's side.** The owner names the command in the city's settings file:

```toml
[live]
read = ["/path/to/the/command", "--standing"]
```

The capacity card's program runs it and compares each commit with the canonical
head of the rig of that name, as the machine already holds it, with no fetch.
It adds the installed factory by itself, from the one reader of `release.toml`
that factory-definition's Part 5 builds, once the city has a `factory` link and
where the city has a rig for the factory. The card shows one block:

```text
Live      level    host-a · web · factory
          behind   weforge-infra on host-c: up to 3 merges, since Mon 21 Dec
          pending  cache: installed, and runs at its next restart
          unread   host-b
```

`gc weforge-method capacity --live` prints it whole, with the subject of each
merge that is counted. It is the one read of the epic's brief, for a session in
any repository.

- **What cannot be known is said first.** A place that is down, unread, or
  unstamped shows that word. One that is pending shows that and the commit it
  runs. Only then is the commit compared, by ancestry: one the rig does not
  hold is `unknown`, one that `main` does not contain is `not on main`, and a
  place is `level` when no merge after it can concern it.
- **It is a reading and does nothing.** It starts no deploy, opens no task, and
  sends no mail.
- **It never holds up the card.** The command has 20 seconds in all and a bound
  on its output. Three hosts answer in that time from Babbie under load
  [unverified].
- **Without the owner's line it shows the factory alone,** and without a rig for
  the factory it shows the installed version and compares nothing. An adopter's
  factory looks nowhere for a newer version of itself.
- **A client's product fits the same lines.** A command that asks a web service
  which commit it serves can print them.

**When a deploy's task closes.** The task names what it delivers: for each
place, the repository and the commit that must run there. It closes on two
things.

- *The deploy's own outcome*, of that attempt: the confirmation's record for a
  restart deploy, and the deploy command's own success for any other.
- *The reading*, taken after that outcome: each place it names matches a commit
  of that repository that contains the one named, by ancestry, and is not
  pending. For code that a machine carries by a pin, that is the line of its
  `holds`.

Where the reading cannot answer, because a host is not read yet or a service
follows its trunk, the check by hand that stands today is the second thing. So
no delivery waits for this change, and the steps in `docs/delivery.md` that ask
which build is installed go only when the reading has been seen to answer them.
A merge that no deploy task carries is shown on the card, where today nothing
shows it.

**The diary goes.** weforge-infra's `AGENTS.md` loses the account of what is
deployed, once the read has been seen right on `metal-1`. What it says of a
host that is not read yet stays until that host is. The section also holds a
launch procedure, which six links point at. That procedure moves first, to the
operations guide under a heading of its own, and the links follow it. Each
other paragraph is read once: a rule still in force and held nowhere else moves
to the guide, an act still owed becomes a bead, and what was done is in the
evidence files already. The README and the guides lose each sentence that says
whether something is deployed. In a plan, a bead, or an evidence file, a
delivery names its commit and what proved it. That is a record of its day and
stays.

### 4. A merge restarts only what it changes

**What restarts Babbie now.** From 20 November to `e25c9952`, 34 commits on
weforge-infra's `main` changed its lock, and 24 of them moved weforge-method's
pin. The cutover ends those. The next cause is one package. weforge-infra keeps
nearly all its own programs in one crate, and Babbie and five other running
guests each carry the whole of it, for one to four programs apiece. Its guide
says what follows, that any change there restarts the guests that carry it. In
the same month 43 commits changed the crate's source.

**Each machine carries its own.** The crate is divided so that a machine's
system holds only the programs it runs, and each package is built from its own
sources, its own tests, and the shared library's. The programs no machine
carries, the operator's command among them, are a package apart. Two of the
guests' programs are packages of their own today, made so for this reason, and
are the pattern. Three things follow:

- A change to one program restarts the machines that run it. A change to the
  shared library, the lock, or the toolchain still reaches them all.
- A check proves what a commit touched, and no more.
- Two programs that speak one protocol share it as a library with its tests, and
  are still two packages.

**No file at a protected path moves, and none is added that the check should
cover.** change-path's check knows those files by their paths, and its
confirmation is compared with the installed one. The rest of the crate can move
around them [unverified]. How the crate is built also reaches what those files
do, so the part passes change-path's VM test unchanged, and shows that the
confirmation it installs equals the one that runs. If either fails, the part is
treated as a protected change and its deploy is a workstation's.

**The commit leaves the package.** The operator's command is built with the
commit inside it, so every commit rebuilds the crate and runs its whole suite
again, for the checks and for each deploy. The launcher gives the commit to the
command when it runs, and `version` prints it as before. The package's own check
of that line changes with it.

**What is left that restarts Babbie:** a move of nixpkgs or of the operator's
configuration, a change to Babbie's own modules, and one to its own programs or
to what they share. The restart deploy carries it.

**The Gazette's day.** The guide's rule stands: no deploy that changes the
Gazette's guest crosses it. After the division far fewer do.

**Why no guest gets a deploy of its own.** microvm.nix has a form in which a
host installs a guest once and the guest is updated apart from it. It was
weighed for the seed first. It would let a fix reach one guest while a change to
Babbie waits. It would also bring a second way to activate and to roll back, a
host and its guests at different revisions although the host's shares and units
are made from the guest's own declaration, and a change to the protected deploy
guard. What it would save shrinks twice before it could be built: a restart
deploy no longer waits for the operator, and after the cutover and the division
few merges change Babbie. Rolling back one guest needs none of it, since
reverting its change on `main` and deploying restarts that guest alone.

One case remains. While a change to a protected path waits for the operator's
workstation, every restart deploy is refused, and a fix for another guest waits
too if `main` also holds anything that changes Babbie. The Live block shows it.
If it is seen to recur after the division, that is the reason to open the seed's
own deploy as a change.

A lighter form was weighed as well: install Babbie's new system with every
deploy, and restart Babbie apart from it. A crash of Babbie or a reboot of the
host would then start a system that no confirmation watches, which is the
protection change-path was built to give.

### 5. A change to the city shows its effect

`gc weforge-method effect [<revision>]` compares the city as it runs with the
city as a revision of its files would make it. It is a verb of the program that
already reads the city's settings, and it changes nothing.

1. **Two scratch copies** of the city, in the form the upgrade makes for its own
   check: one of the running checkout's commit and one of the revision, by
   default the `HEAD` it is run from. `--factory <path>` gives the second copy
   another installed factory, for a cutover or an upgrade.
2. **What it alters.** Gas City resolves each copy (`gc config show`). Two
   copies of the same files give the same output but for their own paths
   [unverified]. The two are compared key by key, and so are the files Gas City
   does not read, such as the city's settings file. Each difference is one
   line: which agent, provider, order, named session, or setting, which key,
   from what, to what. A key that names a file is compared by the file's
   content and shown as `changed`. A value is printed only where the proposal's
   own files hold it. Any other, such as one from a pack the city holds
   privately, is named by its key alone.

```text
alters    agent hand · model: <a> → <b>
          order benchmark · env BENCHMARK: on → off
removes   agent old-hand
          named session review
```

A removed agent or named session stands apart, since no form of reload keeps a
session of it.

**It does not list the open sessions that would restart.** Gas City decides
that inside its controller, from what each session was started with, that
session's own settings, and whether it is attached or busy. A list here would
be a second model of that judgment, kept in step with upstream for good, to
inform an act that does not depend on it: a soft reload leaves open sessions as
they are. If soft landings are seen to restart sessions nobody expected, that
is the reason to build the list, or to press upstream for a preview of a reload
that names them. The city asks for that preview now. Gas City's `gc start
--dry-run` is not it, since it lists what a city would start.

**Where it is used.** The pack's text for the Mayor gains one short rule. A
proposal that changes a city's own files carries the command's output and says
which decision it carries out. Whoever merges it reads both. The rule comes
with the command, and does not reach what a program of the pack writes itself,
such as the pin's own proposal. Until then a city's change is reviewed as it is
today. The liaison can put it to an owner in a sentence, which is what serves a
client.

**It lands softly.** Gas City has a reload that keeps open sessions on the
configuration they started with (`gc reload --soft`), and the pack's own tools
use it. The rule for a city's change is then:

1. Read the effect. A session of an agent or a name it removes finishes first. A
   change that Gas City takes only by a restart of its controller goes by that
   procedure and not by this one.
2. Write down every open session with its process, and which named sessions are
   pinned already. Pin the city's standing sessions, the Mayor's and the
   liaison's among them, where they are not. Gas City does not restart a pinned
   named session for a changed configuration.
3. Merge, bring the running checkout level, and ask for the soft reload at once.
4. Read its answer, and compare every open session's process with what was
   written down. Then take off the pins this set, and no other.

| What step 4 finds | What the Mayor does |
| --- | --- |
| Accepted, and the same processes | Nothing more |
| Refused, or the city does not load | Reverts the change and reloads softly again, with the pins still set. The proposal goes back. If that is refused too, the pins stay and the city is mended as a fault of its own |
| Accepted with some sessions left out | Asks once more. A session still left out keeps its pin, or is told to hand off, before the rest are unpinned |
| A session's process is another one | Records it on the change, and reads that the session has taken up its work again |

**One gap stays, and is said.** Gas City watches the city's files and may start
a reload of its own before the soft one is asked for. Its source orders the two
in no way. A hand that such a reload reaches can be restarted. A soft reload
that comes in time cancels a restart already queued. The pin covers named
sessions and not hands. A hand restarted so begins again from its bead's notes,
which is what they are for. Where a hand's work should not be interrupted at
all, the Mayor lands the change when that hand has finished a step and said so.
The city asks upstream for a way to have a watched change accepted softly, and
carries no patch for it.

### 6. What was weighed and left

| Thing | Why it is left |
| --- | --- |
| Each guest as its own deploy | Section 4 |
| A clock for the base's updates | It is about what has not been merged. nixpkgs is locked at 12 October, and moving it is a task of its own that waits on nothing here. The closing mail tells the Mayor |
| The Explorer following its trunk | Its pin moved three times in two months. weforge-commons ADR 0002 says what it needs before it may follow, and the Live block shows its lag meanwhile |
| The Hub's services following theirs | The Hub is held as it stands |
| Keeping `main`'s passing check results on the build host | It needs disk that is not granted yet. The commit leaving the package takes much of the same cost away |
| Naming the change and part of each merge on the card | A commit's subject says enough, and closes record their merge in more than one form |
| A mail or an order that tells of merged work not running | The card is read at every briefing, and the controller is already over its line |

### 7. Beside the changes in flight

- **change-path** (merged, and deployed with the next restart batch). The stamp
  is one more file in the profile its engine activates. Its base and its check
  are untouched.
- **factory-definition** (building). Section 1. The `[live]` table is one more
  table of the loader its Part 3 builds, and the factory's row uses the reader
  its Part 5 builds. That part also takes the deploy stage off the card. The
  Live block is not that stage: it belongs to no change's phases, and it uses no
  word for a deploy.
- **workflow-deep-dive** (planned). Its Part 1 rewrites the head of the card and
  owns it. The Live block stands below, beside `Running` and `Machine`, and
  changes nothing in `Next`. Its queue offers a deploy once what the task
  delivers has merged. Section 3 says when that task may close.
- **lost-wakeup-alarm** (approved). A deploy task that waits names its wait by
  that change's record. Nothing is added to it.
- **city-home** (approved). A city's name outlives its machine. A place in the
  stamp is a machine or a guest, and never a city. The factory a hosted city
  runs is stated by that city's own profile and read on its own card. If the
  main city changes its machine, whoever plans that move declares the reading
  for the new one and proves it there. Until then the block reads `unread`, and
  nothing else depends on it.
- **factory-machine.** The door gives a session no way to read a stamp. The
  fixed reading stays outside it and holds no right to change anything.

## Tests

- **The stamp**: a host with guests and one without; a checkout with changes; a
  commit that edits a document alone, which gives the same system and another
  stamp. In the VM test change-path adds, its engine activates a profile that
  holds the file, and the read is taken during the confirmation, after it, and
  after a rollback.
- **The machines' read**: two generations with the same system; an earlier
  generation chosen by hand; a deploy for the next boot; a guest whose restart
  failed; a guest that restarted by itself; a new runner for the same system; a
  system no generation holds; a guest that is down; a host that does not answer;
  and any other request, which still gets the reading of today.
- **The patterns**: each top-level path of weforge-infra, and the places it is
  counted against. A new one is counted against every place.
- **The Live block**: each state; a commit not on `main` and one the rig lacks;
  a place of the first line with no line of its own; an entry of `holds`; a path
  no pattern names; no `[live]` table; no rig for the factory; a
  command that fails, that hangs, and that prints too much.
- **The division**, by comparing evaluated systems: a change to one program
  alone, to the shared library, to a test's file, and to the revision alone,
  each with the machines it reaches. The operator's `version` line is unchanged.
- **The effect**: an agent's model, a provider's option, an order's setting, a
  line of the settings file, a prompt's text, a named session given another
  agent, a removed agent, a removed named session, and a comment alone; a
  private value not printed.
- **The soft landing**, in a scratch city: the four steps, for a change to each
  of the city's files, one that does not load, and one with a session pinned
  before, with what the reload answered and which sessions kept their
  processes. This shows what happens and not that the race is won.

No test holds the wording of a line, a document, or a prompt, the list of
WeForge's machines, or a count of programs.

## The records

- **weforge-commons**, a new record at the next free number:

  > **What runs is read from what runs it**
  >
  > *Context.* A merge and its running are two facts. Where the second was
  > written down by hand, in a diary, a bead, or a mail, sessions acted on lines
  > that had gone stale.
  >
  > *Decision.* What is activated on a WeForge machine, guest, or factory carries
  > the full commit it was made from, so that an activation or a rollback brings
  > it along. Whoever wants to know what runs reads, there, the revision that asks
  > for it, and compares that with canonical `main`. No current document, prompt, or
  > instruction states what is deployed. A dated record of a delivery is history
  > and may. Where a place cannot be read yet, what proves a delivery is its
  > record, and a document may go on saying what runs there until it can be read.
  >
  > *Consequences.* A deploy is done when its own outcome is recorded and the
  > reading shows its commit. A new kind of machine or service carries its
  > revision before it is relied on. NixOS's own field for this is not used on
  > WeForge's hosts, because it makes every commit a new system.

- **weforge-method**: factory-definition's design and plan (section 1). ADR
  0026, on the card, gains a dated note for the Live block. `docs/delivery.md`
  names the reading. `docs/upstream/departures.md` records the soft landing's
  four steps, with what would retire them, and the two requests to upstream are
  filed.
- **weforge-infra**: change-path's design (section 1), its guides, `AGENTS.md`,
  and the README (sections 2 to 4). The plan's part in that repository holds
  the list of readers: the diary's inbound links, both launchers and the
  package's own check of `version`, every declaration, check, and recovery step
  that takes the crate or its sources, a guest that is declared and not
  deployed among them, and the existing reading's callers and test.

## The parts, in order

"Delivered" means that what the part changes runs where it is used.

1. **weforge-method, factory-definition's design and plan amended.** For a hand.
   *Waits on:* nothing.
2. **weforge-commons, the record.** For a hand. *Waits on:* nothing.
3. **weforge-infra, the stamp and the standing.** The file in every host's
   profile, the reading's second word on `metal-1`, `--standing`, and
   change-path's note. *Waits on:* change-path's Part 1 deployed. *Deploys:*
   each host's next one gives it its stamp, and `metal-1`'s is made for this
   part. The part changes no guest.
4. **weforge-infra, the diary's end.** For a hand. *Waits on:* Part 3 deployed
   on `metal-1` and its read seen right there after a deploy. What the diary
   says of the other two hosts goes with Part 5.
5. **weforge-infra, the reading on the other two hosts.** Small, and optional:
   without it they read `unread`. *Waits on:* Part 3 merged. *Deploys:* those
   hosts, when their own changes in flight allow.
6. **weforge-infra, each machine its own programs.** *Waits on:* Part 3 merged.
   *Deploy:* `metal-1`, outside the Gazette's hours, by the restart deploy, or
   by a workstation where section 1, point 1, or a protected path asks for it.
   It restarts every guest that carried the crate, once.
7. **weforge-method, the Live block.** *Waits on:* factory-definition's Part 3
   and workflow-deep-dive's Part 1, each merged, and Part 3 merged for the
   lines' form. The factory's row comes with factory-definition's Part 5,
   whichever lands second adding it.
8. **The city, its `[live]` line.** For a hand. *Waits on:* Parts 3 and 7
   delivered, and the Mayor's reading that what a rollback would return to, on
   the road the programs then come by, also knows the table. A program that
   does not know a table in the settings file turns every autonomy setting off.
   If one is ever restored, the line is taken out first, by one commit.
9. **weforge-method, the effect of a change to the city.** *Waits on:*
   factory-definition's Part 5 merged, whose scratch copies it uses. The Mayor's
   rule is part of it.

No part of the private city's road waits on any of these. Where a part here
would touch a file that a part of factory-definition is changing, that one goes
first. The Mayor runs or charges each deploy as its own task.

## Completion

- Every host of WeForge carries a stamp, and the reading of `metal-1` and its
  guests has been seen right after a deploy, after the next one, and after a
  rollback in the VM test.
- No current document says what is deployed on a host whose reading is live, and
  every link to the moved procedure works.
- A merge to one guest's program has gone live with no other guest restarted.
- The card has shown a merge that did not run yet, and then level, with no hand
  between the deploy and the change of the line.
- A change to the city's files has landed by the four steps with its effect in
  its proposal, and what became of each open session is recorded.
- factory-definition's plan and change-path's design each name the other as
  section 1 says.

## The outside review

`gpt-6.2-sol`, by the run's own record, read the sources above at their commits.
Each finding was checked against the files before it was answered.

| Finding | Resolution |
| --- | --- |
| 1, blocking: the restart deploy's confirmation names a supervisor the cutover retires | Taken. Filed at once as change-path's to mend. The restart deploy waits for it after the cutover, and the cutover does not (section 1, point 1) |
| 2, blocking: a matching system does not prove an activation | Taken. The stamp names its system, the claim is narrowed to a match, `pending` is told apart, and a deploy closes on its own outcome as well |
| 3, blocking: a guest's kernel line shows what it booted, not its runner | Taken: the claim says so, a differing runner reads as pending, and a guest that is down or came back by itself is tested |
| 4, blocking: two configurations cannot list every session that restarts | Taken, and since the approval the command lists no open sessions. The exact answer is asked of upstream |
| 5, blocking: nothing orders the soft reload before the watcher's | Taken: the claim is withdrawn, the landing has four steps that end in a check, and the gap is stated |
| 6: what the Live block can prove | Taken, except the patterns. They stay as an estimate that closes nothing, since without them a machine that seldom changes always reads as behind. The example's `tests` pattern reaches only the top-level directory and not the crate's own tests |
| 7: a consumer missing, and the counts | Taken: the inventory moves to the plan, the protocol's two programs are two packages, and the count with no stated query is dropped |
| 8: missed readers of the diary and the package | Taken: sections 3 and 4, and the records |
| 9: a reading of the operator's decision in settled language | Taken: section 1 says whose reading it is, and so will both records |
| 10: the interval after Part 5 has no owned order | Taken, and then made needless as the second review's finding 4 says |
| 11: a second reader of the release file, a rollback past `[live]`, and the reading after a move | Taken: one reader, the rollback's target read before the line, and an owner for the move |
| 12: choices missing from the list, and the lock's two rules | Taken |
| 13: over-built | Taken for the merge's names, the counted trigger, the figure read afterwards, and the remote reading, which is now optional. The patterns stay, as above |
| 14, blocking: public text | Taken in part. Examples use made-up places, and the programs of each guest, the arrangement of keys, and the protected files are gone, as are the operator's quoted words. Host names, commands, and commits that weforge-method's and weforge-commons' public documents already carry stay, since both method and records need them. The library record's place stays, since the library's rule asks a spec to name it, and it names no book |

The second review read the revision at `29cab2d7`, with weforge-infra at
`3ac6a6e9`.

| Finding | Resolution |
| --- | --- |
| 1, blocking: a match proves what a revision asks for, and no more | Taken: the reader's claim, `pending`, the Intent, and the record all say so. Two generations with one system ask for the same thing, so the later one's name is no error |
| 2, blocking: what closes a deploy | Taken: the task names repository, commit, and place, the outcome is that attempt's, and the checks by hand stay wherever the reading cannot answer |
| 3, blocking: the mended confirmation was made a gate of the cutover | Taken: it is a condition of using the restart deploy afterwards, and the workstation's route stands until then |
| 4, blocking: the interval before the pin is moved | Taken, and then made needless by the Mayor's point: the pin goes on moving by itself until the cutover (section 1, point 2) |
| 5, blocking: what the effect compares | Taken: named sessions' entries, the whole city's settings, and the settings file are in, and a value is printed only where the proposal's own files hold it. The list it was about is gone since the approval |
| 6, blocking: a landing with no failure path | Taken: processes and pins written down first, and a table of what step 4 may find |
| 7: the lines' protocol | Taken: the first line lists the places, `holds` gives lines, the order of the states is set, and a path no pattern names is counted |
| 8: waits that name their proof | Taken: the lock is in Task 9.1, the diary goes host by host, the rollback's target is read before the `[live]` line, and the proposal rule comes with its command |
| 9: counts and package contracts | Taken: the counts name their commit, the links are six, and the division passes change-path's test and comparison unchanged |
| 10: marks and choices | Taken. That the fix is filed is by the Mayor's mail of 02:51Z |
| 11, blocking: public text | Taken in part. The reading's command, the hours of the Gazette's day, and what was said of a later move are gone. Commits stay: the method asks a spec to name what it read, a hash opens nothing, and the city's public planning store already carries commits of that repository |

The approval and the third review. The liaison approved the design at
`4a5671a3` with three points, and the text holds them: the pin follows by
itself until the cutover, the question on Decision 2 states its hard side, and
the effect lists no open sessions. The third review read the revision that
brought in the first of them.

| Finding | Resolution |
| --- | --- |
| 1, blocking: Babbie's system would lose the pin program when the flake's default package changes | Taken: the operator's configuration names the programs' package first (section 1, point 2) |
| 2, blocking: the handoff to the city, and the way back from the cutover | Taken: the city's order is seen to run first, the check is the city's own, each text that names the command changes, and the link goes on the way back |
| 3, blocking: a guest's runner has no identity in the match | Taken as a limit that the text states. The match is about the system, which is what a merge to a guest changes |
| 4, blocking: a deploy might close on a generation that was not activated | Declined. A match needs the same system, and a place that runs the system a later commit asks for runs that commit's work. The reading is taken after the attempt's own outcome |
| 5, blocking: sessions already due, a second failed reload, and the pin's own proposal | The first is gone with the list. The other two are taken |
| 6, blocking: public text | Declined for the reason given at the second review's finding 11 |
| 7: the cutover's gate, and Part 6's route | Taken |
| 8: the diary's end and an optional reading | Taken: it goes host by host, and completion says so |

## Answered from silence

The designer made each. Those marked **the operator's** are ones they would have
answered.

1. **The operator's. Decision 2 of 2026-12-20 is read as holding until
   factory-definition's cutover.** *Reason:* section 1. The liaison brings it to
   them, and their word is needed before the cutover.
2. **The operator's. The Live block is in the product, and only an owner's line
   gives it more than the factory itself.** *Reason:* a client needs it as much
   as this city. It reads and never acts, so a released factory still knows no
   deploy. The liaison agreed it at the approval.
3. **The operator's. The fixed reading is also allowed on WeForge's two rented
   hosts, for the one word `standing`.** *Reason:* a session would otherwise ask
   them with a key that can change them. The liaison agreed it at the approval.
4. **The stamp is in the deployed profile, against NixOS's convention.**
   *Reason:* section 2.
5. **change-path's base is not the stamp.** *Reason:* it lags by design.
6. **What runs is named by the newest revision that asks for it.** *Reason:* the
   question is whether a machine runs what `main` asks.
7. **A deploy closes on its own outcome and on the reading**, which retires the
   checks by hand. *Reason:* each covers what the other cannot see.
8. **Merges are matched to places by path**, as an estimate. *Reason:* the exact
   answer takes minutes and memory the card cannot spend.
9. **The owner's line is a command.** *Reason:* only the owner's side knows its
   machines, and the pack then holds nothing of any host's.
10. **The diary is deleted and not shortened**, after the read is proven.
    *Reason:* a short diary goes stale the same way.
11. **The crate is divided by machine**, and shared code stays shared. *Reason:*
    a machine is what restarts.
12. **No guest gets a deploy of its own.** *Reason:* section 4.
13. **The effect is a verb of the settings program**, built after the upgrade's
    scratch copy exists. *Reason:* built sooner, it would rest on the pin
    program, which ends at the cutover.
14. **Every proposal that changes a city's own files carries its effect.**
    *Reason:* the reader who needs it most cannot tell when it is needed.
15. **A city's change lands softly, and a hand may still be restarted.**
    *Reason:* stopping the supervisor for each change would cost more than the
    rare restart, and a hand's notes carry it over one.
16. **The timer's build waits for the host's lock with no timeout**, in the
    operator's own service. *Reason:* the lock is this host's, and a timeout
    would turn a queue into a failure.
17. **No alarm tells of merged work that does not run.** *Reason:* section 6.
18. **The pin program and its order stay until the cutover, the order in this
    city's own files.** The Mayor's, at the spec's approval, in place of a pin
    moved by hand from the plan's Part 5 on. *Reason:* an act by hand at every
    merge, for weeks, is one that is forgotten or done out of order.
19. **The `[live]` line waits until a rollback's target knows it.** *Reason:* a
    program that does not would stop every merge.
20. **A soft landing that leaves a session out is asked for once more and then
    settled by hand.** *Reason:* a second refusal is not chance.
21. **The effect does not list the open sessions a change would restart.** The
    liaison's, at the approval, narrowing the brief's line, which was theirs.
    *Reason:* section 5.

## Non-goals

- Any change to the restart deploy, its check, its base, or its protected paths.
- An updater on Babbie beside the two that are approved, or a faster road for
  the programs before the cutover.
- Moving nixpkgs, or a rhythm for moving it.
- Deploying anything by itself. The one thing that goes live with no act is the
  factory, by the operator's own timer, as already approved.
- The Hub's and the Explorer's own release and delivery.
- What a client's factory runs.

## Constraints

- No new program, session, store, order, or timer.
- No deploy that restarts the Gazette's guest crosses its day.
- What goes live without the operator's hand stays within their standing
  decision of 2026-11-16 and change-path's protected paths.
- The reading holds no right to change a machine, and prints no address or key.
- Nothing from a private pack is printed into a proposal.
- A merge changes no machine. Each deploy is its own task.
- Nothing on the private city's road waits on this change.

## Library

The need: how to keep deployed state known and truthful, when to make parts
deployable apart, and how a change's effect is shown before it is applied. The
library was read, and the private record holds the passages:
`pentaxis93-library:
citations/weforge-method/2026-12-22-merged-is-running-design.md`.

- Releasing one service without the others is worth having as the default, and
  code they share is what often prevents it (library record, 1). So the crate is
  divided before any new way to deploy is built.
- Two versions kept side by side cost a fix made twice and a system harder to
  reason about (library record, 2). It weighed against guests at revisions of
  their own.
- A preview of what a change would create, alter, or destroy, posted with the
  proposal, makes a configuration change something a reader can review, and the
  same comparison made against what is live finds drift (library record, 3). The
  effect and the Live block follow it.

The record lists no corrections.

## For the operator

Three answers here would have been yours. The first is a question the liaison
brings to you. The other two the liaison has agreed, and you can correct them.

1. **Does your decision of 2026-12-20, that the factory's programs stay in
   Babbie's system, last only until the factory is installed in the account?**
   Its reason was to have no second update system on Babbie. The timer you
   approved on 2026-11-16 is one: after the cutover it updates the factory's
   programs, beside the restart deploy, which goes on updating the machine. The
   question put to you on the 20th did not mention it. Recommended: yes. The
   timer installs a pack and its programs as one thing and stops no session when
   it does, though it restarts the supervisor where Gas City itself changed,
   while each merge of a program by the other road restarts Babbie. If
   no, the cutover, and what stands behind it, needs a new design. Your word is
   needed before the cutover, and nothing waits on it until then.
2. **May the factory we release show what is merged and does not run yet?** You
   decided that a released factory knows no deploy. Recommended: yes. It only
   reads, and it shows a client's machines only where the client names them.
3. **May the city's read-only look at `metal-1` be allowed on the two rented
   servers as well?** It could ask one question there, which revision runs, and
   do nothing else. Recommended: yes. Without it those two show as unread.

## Unverified repository claims (for the plan)

- That deploy-rs and change-path's engine pass over any other file in the
  activated environment, as their source suggests.
- That the fixed reading's account may see each guest's kernel command line on
  `metal-1` as it runs, as its present use of the same process files suggests.
- That three hosts answer within 20 seconds from Babbie under load.
- That the crate can be divided with every file at a protected path left where
  it is.
- That `gc config show` gives the same output for two scratch copies of the same
  files, but for the copies' own paths.

## Mid-session asks

None

## Left to the plan

- Where the shared library's line falls, and in how many steps the division
  merges.
- How a host's `holds` is declared beside each pin.
- The exact path patterns, and where they are kept so that the layout and they
  change together.

- How the Live block orders and shortens its lines when many merges wait.
- What of the diary moves where, paragraph by paragraph.
