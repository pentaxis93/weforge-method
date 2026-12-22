# merged-is-running: design

Date: 2026-12-22

Slug: merged-is-running

Home: weforge-method, with weforge-infra

Status: derived alone, on the pinch route, on 2026-12-22, by a hand of the
weforge-method rig on Claude Opus 5.6 (`claude-opus-5-6[1m]`), from the Mayor's
charge of 02:23Z and the brief on the change's epic. The operator was not in
the chair. Every answer that would have been theirs is marked so under Answered
from silence. Not yet reviewed.

Sources read: weforge-method at `b638b5be`, with factory-definition's design
and plan, workflow-deep-dive's design and plan, and `skills/derivation/SKILL.md`,
the method followed here; weforge-infra at `e25c9952`, with change-path's design
and plan there and its open patch `76fc83a` at `fb76d5e`, and city-home's
approved design at `a0dfb2b`; weforge-commons at `7f668a3`;
pentaxis93-nix-config at `0925a16` (factory-machine's design); the city's
repository at `07fc1c0`; Gas City's source at v1.5.1; and microvm.nix, deploy-rs,
and nixpkgs at the revisions weforge-infra's lock names. The operator's standing
decisions and the planning store were read on 2026-12-22 between 02:30Z and
03:30Z. Nothing was deployed, built, or run on a machine for this design. Claims
that these sources do not establish are marked [unverified] and gathered under
Unverified repository claims (for the plan).

## Intent

A merge and its running are two facts today, and people carry the distance
between them. A session that wants to know what a machine runs reads a status
diary of about five hundred lines in weforge-infra's instructions, or asks. A
fix once waited for a later restart because a session believed the last one had
not been deployed, and it had. A fix for one guest of `metal-1` waits for a
restart of Babbie, the guest the whole city lives on. And an edit of the city's
own configuration has closed every running hand of the city, which nobody saw
coming until it landed.

After this change:

- Each machine states the revision it runs. One command compares that with
  `main` and names what is merged and does not run yet. No text says it.
- A merge restarts only what it changes. Most merges go live by themselves or by
  one act that touches no other tenant.
- A change to a city's own configuration shows, before it lands, what it alters
  and which sessions it would restart. It then lands without restarting them.

The last holds for a client's city as much as for this one, and matters more
there, since nobody at hand can read a configuration.

## Decided and proposed

### Decided by the operator before this session

- **The factory is installed from its definition, in the account**
  (2026-11-13 and 2026-11-16, factory-definition's two brainstorms). The
  definition carries the packs and their programs together. Babbie follows the
  factory's `main` by a timer of the operator's own, with no restart of Babbie.
  Reason, the operator's, of the restarts: they had been "a major pain point"
  since the city moved to `metal-1`, and it was getting worse.
- **A released factory knows no deploy** (2026-11-16). Reason: automatic
  deployment is a preference of the operator's own that could hurt a naive user.
- **A deploy is on demand, with no approval for each, one that restarts Babbie
  included** (2026-11-16). Reason: deploys come daily or more often, and an
  approval gates the system without protecting it. The operator's part is the
  policy and an environment that makes a mistake cheap.
- **A mechanism upstream already has** (2026-11-17). Upstream's way is the
  default, and a departure needs a recorded reason.
- **What may stop work** (2026-11-28). Only a real dependency does. Reason:
  holds outlived their reasons.
- **Following a field's convention** (2026-12-10). It is the default, and a
  departure names the convention and its reason.
- **The city applies its own reviewed changes** (2026-12-18). The operator's
  hand stays only where the machine truly needs it. Reason: it takes them out
  of the city's critical path, and reverting the commit is the way back.
- **Less internal machinery** (2026-12-19). A principle: new machinery is built
  only where what exists cannot carry the work, and the design says why.
  Reason: everything built must be kept working for its whole life.
- **change-path's Decision 1** (2026-12-20). The restart deploy is built now,
  ahead of factory-machine's door, with a check that sends protected paths to a
  workstation. The operator chose the recommendation and gave no separate reason.
- **change-path's Decision 2** (2026-12-20). weforge-method's programs and
  `song-release` stay pinned in Babbie's system and arrive by the restart
  deploy. The other option moved the programs out to follow `main` through the
  compute pool. The operator chose the recommendation, whose reason was that one
  delivery mechanism covers every change to Babbie and a second update system on
  it is avoided.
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
3. **One read compares it with `main`**, on the Mayor's card and by one flag.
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
| What stops with it | Babbie and every session | Nothing |
| What keeps pack and programs level | The `pin` order, which waits | They are installed as one thing |

**The definition is the destination.** The operator approved it whole, with
exactly this purpose, and it is on the private city's road. change-path's
question of 2026-12-20 did not name it. The option it declined was a second
updater standing beside Babbie's system. The definition is not that option under
another name: at the cutover it replaces the road for the programs, so Babbie
has one at every moment. Until the cutover Decision 2 holds as it was given.
That reading would be the operator's to make, and it is put to them (For the
operator, 1).

**What ends at the cutover and what stays:**

| Thing | After the cutover |
| --- | --- |
| The restart deploy, its confirmation, its policy check, and the base it keeps | Stays, for Babbie's system: nixpkgs, the operator's configuration, Babbie's modules, `song-release`, and the few programs of weforge-infra that Babbie runs |
| The scan before a merge | Stays |
| Moving weforge-method's pin in weforge-infra for Babbie | Ends. The compute pool keeps an input of its own |
| The `pin` order and the wait for level programs | Ends |
| The steps in weforge-method's `docs/delivery.md` for a deploy of Babbie | Leave the product, for the city's own facts and weforge-infra's operations guide |

**Nothing more is built on the bridge.** change-path's Parts 2 and 4 go ahead as
approved: they are short texts, needed from the first restart deploy until the
cutover, and most of what they say about a restart stays true after it. This
design adds nothing to the `pin` order, to the pin program, or to the steps that
move a pin.

**What meeting change-path changes in factory-definition's plan.** Its author
could not know of the restart deploy. Part 1 here amends it:

- **The interval after its Part 5.** That part removes the pin program. Its plan
  has the pin moved by hand from then until the cutover. change-path now
  delivers a merge promptly, so the interval begins sooner than the plan
  expected. The delivery that first carries Part 5 moves the city's pin in the
  same act, and so does each later one until the cutover. change-path's aim for
  a change to the pack alone does not hold in that interval.
- **The deploy of its Parts 9 and 10** is a restart deploy from Babbie, unless
  it carries a protected path. The plan and the city's README say a workstation.
- **The timer's build waits its turn.** On Babbie a Nix build runs under one
  lock for heavy work, which came after the plan was written. The timer's
  service takes that lock around the upgrade, with no timeout. The upgrade
  itself is the product's and knows no lock of this host's.
- **Its comparison of the city's configuration** (Task 8.2) uses this change's
  command if it is there by then, and is made by hand as planned if it is not.
  The cutover does not wait for it.

change-path's design gains one dated note: Decision 2 holds until the
definition's cutover, and what of its text ends there.

### 2. The stamp

A machine is asked one question: from which revision was what it runs activated?
Three things can hold the answer.

| Form | What speaks against it |
| --- | --- |
| Written on the host by whoever deploys | It is a second fact beside the first. A failed write, a rollback, or an activation by another hand leaves it wrong |
| NixOS's own `system.configurationRevision` | The convention. Its value enters the system itself, so every commit makes a new system, even one that only edits a document. It changes the system path, which restarts a unit that watches that path, and whether `main` changes a machine can no longer be read by comparing systems. It also says nothing of guests |
| In the deployed profile, beside the system | Nothing found. It is chosen |

deploy-rs activates a small environment that holds the system and the script
that switches to it. weforge-infra adds one file to that environment,
`weforge-stamp.json`:

```json
{
  "revision": "<the full commit of weforge-infra>",
  "guests": {
    "seed": {
      "system": "/nix/store/<hash>-nixos-system-seed-<version>",
      "holds": { "weforge-explorer": "<commit>", "weforge": "<commit>" }
    }
  },
  "holds": { "weforge-method": "<commit>" }
}
```

- `revision` is the checkout's commit. A checkout with changes gives the commit
  with `-dirty`, as Nix does, and a reader says that it is no commit of `main`.
- `guests` is there on a host with guests, and gives each one's system.
- `holds` names the commit of each WeForge repository whose code the machine or
  guest carries by a pin. A service that follows its trunk, as the Gazette does,
  is named with the word `follows`.

This has the properties the question needs:

- **It cannot disagree with what was activated.** The file and the system are
  one store path. A rollback, magic or by hand, brings back the earlier file.
- **It has no writer.** No step, permission, or failure is added to a deploy.
- **It changes no system.** A commit that alters nothing on a machine still
  gives that machine the same system, and no unit restarts for a stamp.
- **History is kept already.** Each host keeps its newest ten generations, and
  each now names its revision.

**Reading it.** The profile's newest generation is what was installed last, and
not always what runs: a machine booted into an earlier one, or a guest whose
restart failed, runs something else. So the reader starts from what runs and
looks for its name:

1. A host's running system is `/run/current-system`. Its revision is that of the
   newest kept generation that holds that system.
2. A guest's running system is on its own kernel command line, which the host
   sees in the guest's process. Its revision is that of the newest kept
   generation whose `guests` gives it that system.
3. A system that no kept generation holds is `unstamped`.

The newest generation is the right one where several hold the same system: the
machine then runs exactly what that later revision asks of it. So a guest that a
deploy left alone reads as level with it.

**The installed factory has this stamp by design.** factory-definition's
`release.toml` lies in the factory's profile, names its revision, and rolls back
with it. This change adds nothing there.

**change-path's base is another fact, and stays as it is.** It is the commit
past which no protected change lies unseen by the check or by the operator's
hand. By change-path's own rule a plain deploy from Babbie never advances it,
and that is the commonest deploy, so it cannot say what runs. The two are not
merged. A stamp that lagged on purpose would be wrong for every reader here, and
a base that advanced with each deploy would let a protected change pass the
check. No reader of this design reads the base, and no text calls it the stamp.

### 3. One read

**The machines' side.** A session on Babbie can already take one fixed, read-only
reading of `metal-1`, with a key that opens nothing else. That program gains a
second fixed word, `standing`, which answers at once. The same account, key, and
form are declared on WeForge's other two hosts, for that word alone.
`bin/host-reading --standing`, in weforge-infra, asks each host and prints one
line for each thing that runs:

```text
weforge-infra     metal-1    <commit>   :!docs :!tests :!*.md :!os/host/compute-1 ...
weforge-infra     babbie     <commit>
weforge-infra     compute-1  <commit>   :!docs :!tests :!*.md :!os/guest ...
weforge-explorer  seed       <commit>   :!docs
gazette-works     gazette    follows
```

The fields are the repository, the place, what the place runs from it, and,
where it helps, Git's own path patterns for what can reach that place. The word
in place of a commit is `follows`, `unstamped`, or `unread`. A guest has a line
of its own for weforge-infra only where it runs something other than its host's
newest installed revision gives it.

The patterns follow how weforge-infra is laid out: a document or a test reaches
no machine, a host's or a guest's directory reaches that machine, and everything
else reaches all of them. Without them `compute-1` would read as behind after
every merge that concerns only `metal-1`. They can count a merge that turns out
to change nothing, and are written so that they never leave one out.

**The city's side.** The owner names the command in the city's settings file:

```toml
[live]
read = ["/path/to/weforge-infra/bin/host-reading", "--standing"]
```

The capacity card's program runs it, reads the lines, and compares each commit
with the default branch of the rig of that name, by `git rev-list` over the
patterns. It adds the installed factory by itself, from `release.toml` through
the city's `factory` link, where the city has a rig for the factory's
repository. The card shows one block:

```text
Live      level    metal-1 · seed · pages · factory
          behind   weforge-infra on metal-1: 3 merges since Mon 21 Dec
                     change-path part 1 · liaison-record · 1 other
                   weforge-explorer on seed: 1 merge since today 09:10Z
          pending  babbie: installed, and runs at its next restart
          unread   reference-1: no answer in 10 s
```

A merge is named by its change and part, found by the merged commit that a
part's close records, and counted where none matches. `gc weforge-method
capacity --live` prints the block whole, with each merge's subject. It is the one
read of the epic's brief, for a session in any repository.

- **It is a reading and does nothing.** It starts no deploy, opens no task, and
  sends no mail. The act stays the Mayor's, by the decision of 2026-11-16.
- **It never holds up the card.** The command has a bound of 20 seconds in all.
  A line that cannot be read is shown as `unread`, never as level.
- **Without the owner's line it shows the factory alone,** and without a rig for
  the factory's repository it shows the installed version and compares nothing.
  An adopter's factory looks nowhere for a newer version of itself.
- **A client's product fits the same line.** A command that asks a web service
  which commit it serves gives the same four fields.

**What rests on it.** A deploy's task is closed on this reading: every place the
task names runs a commit that contains what it carries. The reading takes the
place of the checks by hand in `docs/delivery.md`'s Verification that ask which
build is installed. A merge that has reached no machine and has no deploy task
is shown here, where today nothing shows it.

**The diary goes.** weforge-infra's `AGENTS.md` loses "Where the work stands".
Each paragraph is read once before it goes. A rule or procedure still in force
and held nowhere else moves to the operations guide. An act still owed becomes a
bead. What was done is in the evidence files already. The section is replaced by
the name of the command. The README and the guides lose each sentence that says
whether something is deployed. In a plan or a bead, a delivery names its commit
and what proved it, which is a record of that day and stays.

### 4. A merge restarts only what it changes

**What restarts Babbie now.** Since 20 November, 34 commits on weforge-infra's
`main` moved its pins. Twenty-four of them moved weforge-method. The cutover
ends those. The next cause is one package. weforge-infra keeps all its Rust
programs in one crate, and Babbie and five other guests each carry the whole of
it, for one to four programs apiece. Its operations guide says what follows: any
change to that crate restarts the public seed, its registry, and the site. It
restarts Babbie and the Gazette as well. Of the 43 commits that changed the
crate's source in the same month, 31 touched none of the modules that hold
Babbie's own programs.

**Each machine carries its own.** The crate is divided so that a machine's
system holds only the programs it runs:

| Machine | Its programs |
| --- | --- |
| Babbie | the mirrors' program, the second node's two, the restart deploy |
| `seed` | the publisher |
| `pages` | the Pages poller |
| `releases` | the two release stages |
| `custodian` | the custodian |
| `gazette` | the follower and the compute client |
| `compute-1` | the compute shell |
| No machine | the operator's `ops` command and the deploy guard |

What several share, such as the running of child processes and SSH, is a library
they each build in, and a change to it still reaches them all. The compute client
and shell speak one protocol, so they stay together. Two guests' programs are
packages of their own today, made so for this very reason, and are the pattern.

- **A machine's package takes only its own sources and tests.** A check then
  proves only what a commit touched.
- **No file at a protected path moves.** change-path's check knows those files
  by their paths, and moving one would need the operator's hand. The rest of the
  crate moves around them.
- **The commit leaves the package.** The `ops` command is built with the commit
  inside it, so every commit rebuilds the crate and runs its whole suite again,
  for `tests/run` and for each deploy. The launcher gives the commit to the
  command when it runs. A commit that touches none of its sources then builds
  nothing.

**What is left that restarts Babbie:** a move of nixpkgs or of the operator's
configuration, a change to Babbie's own modules, and one to its own programs.
Each is about Babbie, and the restart deploy carries it.

**The Gazette's day.** The operations guide's rule stands: no deploy that
changes the Gazette's guest runs from 00:00Z to about 01:45Z. After the division
far fewer do.

**Why no guest gets a deploy of its own.** microvm.nix has a form in which a
host installs a guest once and the guest is updated apart from it. It was
weighed for the seed first. It would let a fix reach one guest while a change to
Babbie waits. It would also bring a second way to activate and to roll back, a
host and guests at different revisions where the host's shares and units are
made from the guest's own declaration, and a change to the deploy guard, which
is protected. What it would save shrinks twice before it could be built: a
restart deploy no longer waits for the operator, and after the cutover and the
division few merges change Babbie. Rolling back one guest needs none of it:
reverting its change on `main` and deploying restarts that guest alone.

One case remains. While a change to a protected path waits for the operator's
workstation, every restart deploy is refused, and a fix for another guest waits
too if `main` also holds anything that changes Babbie. The Live
block shows it. If two fixes for another guest have waited so within the two
months after the division is deployed, the Mayor files the seed's own deploy as
a change, with those two as its evidence. A dated check holds this.

A lighter form was weighed as well: install Babbie's new system with every
deploy and restart Babbie apart from it. It uses what microvm.nix has. But a
crash of Babbie or a reboot of the host would then start a system that no
confirmation watches, which is the protection change-path was built to give.

### 5. A change to the city shows its effect

`gc weforge-method effect [<revision>]` compares the city as it runs with the
city as a revision of its files would make it. It is a verb of the program that
already reads the city's settings, and it changes nothing.

1. **Two scratch copies** of the city, in the form the upgrade already makes for
   its check: one of the running checkout's commit and one of the revision, the
   checkout's `HEAD` by default. Each is read with the Gas City its own files
   name, so the same command compares two versions of the factory
   (`--factory <path>`).
2. **What it alters.** Gas City resolves each copy (`gc config show`). The two
   results are compared key by key and printed in the city's own terms, one line
   each: which agent, provider, order, or session, which key, from what, to what.
   A value whose key names a file is compared by the file's content and shown as
   `changed`. Where a value differs that comes from a pack the city holds
   privately, the line names the key and not the value.
3. **Whom it would restart.** Gas City restarts an open session when what
   defines it differs from what it started with. The command lists the city's
   open sessions whose agent, provider, or named files differ. It passes over a
   key only where a test against the pinned Gas City shows that the key moves no
   session. So the list may name a session that would have stayed, and never
   leaves out one that would go. A session whose agent the revision removes is
   listed apart, since no form of reload keeps it.

```text
alters    agent weforge-method.hand · model: <a> → <b>
          order benchmark · env WEFORGE_BENCHMARK: on → off
restarts  on a plain reload: 6 open sessions (5 hands, liaison)
          on a soft reload: none; each takes the change at its next start
removes   nothing
```

**Where it is used.** The pack's text for the Mayor gains one short rule. A
proposal that changes a city's own files carries the command's output, and says
which decision it carries out. The one who merges reads it. The liaison can put
it to an owner in a sentence, which is what serves a client.

**It lands softly.** Gas City has a reload that keeps every open session on the
configuration it started with (`gc reload --soft`), and the pack's own tools use
it. The rule makes it the way a city's change lands: merge, bring the running
checkout level, and reload softly at once. A change meant for a session that is
open reaches it at its next start, or by a handoff the Mayor asks for. Sessions
that would be removed finish first.

Gas City also watches the city's files and reloads by itself when they change.
Whether the soft reload always wins that race is [unverified], and a scratch
city settles it before the rule is written. If it does not, the open sessions
are pinned before the checkout moves and unpinned after the reload, as
factory-definition's cutover does.

**Why not Gas City's own preview.** `gc start --dry-run` lists what a city would
start. In a scratch copy there are no open sessions to compare with, so it
cannot say who would restart.

### 6. What was weighed and left

| Thing | Why it is left |
| --- | --- |
| Each guest as its own deploy | Section 4, with what would reopen it |
| A clock for the base's updates | It is about what has not been merged, not about what has. nixpkgs is locked at 12 October, and moving it is a task of its own that waits on nothing here. The Mayor is told in the closing mail |
| The Explorer following its trunk | Its pin moved three times in two months. weforge-commons ADR 0002 says what it needs before it may follow, and the Live block shows its lag meanwhile |
| The Hub's services following theirs | The Hub is held as it stands |
| Keeping `main`'s passing check results in `metal-1`'s store | It shortens a check and needs disk that is not granted yet. The commit leaving the package takes most of the same cost away |
| A mail or an order that tells of merged work not running | The card is read at every briefing. An order would add to a controller already over its line |

### 7. Beside the changes in flight

- **change-path** (Part 1 merges and deploys first). The stamp is added to the
  profile that its engine activates, and the engine treats the profile as one
  store path. Its base and its check are untouched.
- **factory-definition** (building). Section 1. The settings file's `[live]`
  table is one more table of the loader that its Part 3 builds. Its Part 5
  takes the deploy stage off the card. The Live block is not that stage: it
  belongs to no change's phases, and it uses no word for a deploy.
- **workflow-deep-dive** (planned). Its Part 1 rewrites the head of the card and
  owns it. The Live block stands below, beside `Running` and `Machine`, and
  changes nothing in `Next`. Its queue offers a deploy once what the task
  delivers has merged. This reading says when that task may close.
- **lost-wakeup-alarm** (approved). A deploy task that waits names its wait by
  that change's record. Nothing is added to it.
- **city-home** (approved). A city's name outlives its machine, and `reference-1`
  will hold the first private city. A place in the stamp is a machine or a guest
  and never a city. The factory a hosted city runs is stated by that city's own
  profile and read on its own card. WeForge's read of `reference-1` shows the
  machine alone. When the main city leaves Babbie, the reading key goes to the
  city's new guest, by the declaration that admits it.
- **factory-machine.** The door takes the deploys and gives no session a way to
  read a stamp. The fixed reading stays outside the door, since it holds no
  right to change anything.

## Tests

- **The stamp**: a host with guests and one without; a checkout with changes; a
  commit that edits a document alone gives the same system and a new stamp; an
  activation and a rollback, in the VM test change-path adds, each read back
  with its own revision.
- **The machines' read**: a host booted into an earlier generation; a guest that
  runs an earlier system than the one installed; two generations with the same
  system; a system no generation holds; the key given any other word; a host
  that does not answer.
- **The patterns**: for each top-level path of weforge-infra, the places it is
  counted against. A new top-level path is counted against every place.
- **The Live block**: level, behind, pending, `follows`, `unstamped`, and
  unread; a commit the rig does not hold; a merge that a part's close names and
  one that none does; no `[live]` table; no rig for the factory; a command that
  fails, that hangs, and that prints too much.
- **The division**: each machine's closure holds its own programs and no other
  machine's; a change to one program's source leaves every other machine's
  system the same, by comparing evaluated systems; two commits with the same
  sources give one `ops` package.
- **The effect**: an agent's model, a provider's option, an order's setting, a
  prompt's text, a removed agent, and a change of comment alone; a private
  pack's value not printed. For each kind of change, the list is compared with
  the sessions that a real controller restarts in a scratch city: it holds every
  one of them.
- **The soft landing**: in a scratch city, a change to each of the city's files
  followed at once by the soft reload, repeated, with the open sessions the same
  processes afterwards.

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
  > *Decision.* What a WeForge machine, guest, or installed factory runs states
  > the full commit it was activated from, in the thing that is activated, so
  > that an activation or a rollback carries it. Whoever wants to know reads it
  > there and compares it with canonical `main`. No current document, prompt, or
  > instruction states what is deployed. A dated record of a delivery is history
  > and may.
  >
  > *Consequences.* A deploy is done when the reading shows its commit. A new
  > kind of machine or service states its revision before it is relied on.
  > NixOS's own field for this is not used on WeForge's hosts, because it makes
  > every commit a new system.

- **weforge-method**: factory-definition's design and plan (section 1). ADR
  0026, on the card, gains a dated note for the Live block. `docs/delivery.md`'s
  Verification names the reading. `docs/upstream/departures.md` records the
  effect command, with what would retire it: a preview in Gas City that names
  the open sessions a reload would restart.
- **weforge-infra**: change-path's design (section 1); `docs/operations.md` for
  the stamp, the reading, and which machine carries which program; `AGENTS.md`
  and the README (section 3).

## The parts, in order

A part merges by itself, and "delivered" means that what it changes runs where it
is used.

1. **weforge-method, factory-definition's design and plan amended.** For a hand.
   Section 1's four points, and the Mayor carries them into the tasks already
   made from that plan. *Waits on:* nothing.
2. **weforge-commons, the record.** For a hand. *Waits on:* nothing.
3. **weforge-infra, the stamp and the standing.** The file in each host's
   profile, the reading's second word on three hosts, `--standing`, change-path's
   note, the guides, and the diary's end. *Waits on:* change-path's Part 1
   deployed. *Deploys:* `metal-1`, `compute-1`, and `reference-1`, whose own
   changes in flight say when it may be deployed. The part changes no guest.
4. **weforge-infra, each machine its own programs.** *Waits on:* Part 3 merged.
   *Deploy:* `metal-1`, by the restart deploy, outside the Gazette's hours. It
   restarts every guest that carried the crate, once.
5. **weforge-method, the Live block.** *Waits on:* factory-definition's Part 3
   and workflow-deep-dive's Part 1, each merged, and Part 3 merged for the
   lines' form.
6. **The city, its `[live]` line.** For a hand. *Waits on:* Parts 3 and 5
   delivered, since a program refuses a table it does not know.
7. **weforge-method, the effect of a change to the city.** The scratch city's
   answer on the race comes first. *Waits on:* factory-definition's Part 5
   merged, whose scratch copies it uses.

No part of the private city's road waits on any of these. Where Part 5 or 7
would touch a file that a part of factory-definition is changing, that part goes
first.

## Completion

- Every host of WeForge's states its revision, and the reading has been seen
  right after a deploy and after the next one.
- weforge-infra's `AGENTS.md` holds no account of what is deployed, and no
  current document says it.
- A merge to one guest's program has gone live with no other guest restarted.
- The card has shown a merge that did not run yet, and then level, with no hand
  between the deploy and the change of the line.
- A change to the city's files has landed with its effect in its proposal, and
  the sessions open before it were the same processes after it.
- factory-definition's plan and change-path's design each name the other as
  section 1 says.

One figure is read afterwards and is no condition: for the month after Part 4's
deploy, how often Babbie restarted, for what, and how often by the operator's
hand. The stamps of the kept generations and the restart deploy's journal give
it, against the 24 moves of weforge-method's pin counted here.

## Answered from silence

The designer made each. Those marked **the operator's** are ones they would have
answered.

1. **The operator's. Decision 2 of 2026-12-20 is read as the bridge's**, in
   force until factory-definition's cutover. *Reason:* the question put to them
   did not name the definition, which they had approved for this very purpose.
   At the cutover one road replaces another and none is added.
2. **The operator's. The Live block is in the product, and only an owner's line
   gives it more than the factory itself.** *Reason:* a client needs it as much
   as this city. It reads and never acts, so the decision that a released
   factory knows no deploy stands.
3. **The operator's. The reading key Babbie holds is admitted on `compute-1` and
   `reference-1` too**, for the one fixed word. *Reason:* the alternative is to
   read with the controller's key, which can change those machines and which is
   to leave the sessions' reach.
4. **The stamp is in the deployed profile, against NixOS's convention.**
   *Reason:* the convention's field makes every commit a new system.
5. **change-path's base is not the stamp.** *Reason:* it lags by design.
6. **A guest's revision is the newest that asks for the system it runs**, not
   the one it was started under. *Reason:* the question is whether it runs what
   `main` asks.
7. **Merges are matched to places by path**, and may be counted where they
   change nothing. *Reason:* the exact answer needs an evaluation of every
   machine, which takes minutes and memory the card cannot spend. A deploy
   settles a false one at no cost.
8. **The owner's line is a command.** *Reason:* only the owner's side knows its
   machines, and the pack then holds nothing of any host's.
9. **No guest gets a deploy of its own, and two waits in two months reopen it.**
   *Reason:* section 4. The number is a judgment: one wait may be chance.
10. **The crate is divided by machine**, and shared code stays shared. *Reason:*
    a machine is what restarts.
11. **The effect is a verb of the settings program**, built after the upgrade's
    scratch copy exists. *Reason:* built sooner, it would rest on the pin
    program, which is about to go.
12. **The list of restarts may be too long and never too short.** *Reason:* Gas
    City's own rule is internal to it and moves between versions. A session
    named in vain costs a glance, and one left out costs its conversation.
13. **A city's change lands softly by default.** *Reason:* a hand's
    conversation is worth more than an hour's delay of a setting.
14. **The timer's build waits for the host's one lock**, taken by the operator's
    service. *Reason:* the lock is this host's, and the product knows none.
15. **No alarm tells of merged work that does not run.** *Reason:* section 6.

## Non-goals

- Any change to the restart deploy, its check, its base, or its protected paths.
- A second updater on Babbie, or a faster road for the programs before the
  cutover.
- Moving nixpkgs, or a rhythm for moving it.
- Deploying anything by itself. The one thing that goes live with no act is the
  factory, by the operator's own timer, as already approved.
- The Hub's and the Explorer's own release and delivery.
- Reading the store of a client's city, or what a client's factory runs.

## Constraints

- No new program, session, store, order, or timer.
- The Gazette's day, 00:00Z to about 01:45Z, is not crossed by a deploy that
  restarts its guest.
- What goes live without the operator's hand stays within their standing
  decision of 2026-11-16 and change-path's protected paths.
- The reading holds no right to change a machine, and no output of it names an
  address or a key.
- Nothing from a private pack is printed into a proposal.
- A merge changes no machine. Each deploy is its own task.
- Nothing on the private city's road waits on this change.

## Library

The need: how to keep deployed state known and truthful, when to make parts
deployable apart, and how a change's effect is shown before it is applied. The
library was read, and the private record holds the passages:
`pentaxis93-library:
citations/weforge-method/2026-12-22-merged-is-running-design.md`.

- Deploying one service without the others is worth having as the default way
  of releasing, and code they share is what most often prevents it (library
  record, 1). The crate's division follows this, and is taken before any new
  way to deploy, since a separate deploy of guests that still shared the crate
  would gain little.
- Running two versions side by side means fixing a fault twice and reasoning
  about both (library record, 2). It weighed against guests at revisions of
  their own.
- A preview of what a change would create, alter, or destroy, posted with the
  proposal, makes a configuration change something a reader can review (library
  record, 3). The effect in the city's proposal follows it. The same comparison,
  run against what is live, is how drift is found, and the Live block does so.

The record lists no corrections.

## For the operator

Three answers here would have been yours. Each stands until you correct it, and
nothing waits.

1. **Is your decision of 2026-12-20, that the factory's programs stay in
   Babbie's system, meant to last only until the factory is installed in the
   account?** You approved that installation on 2026-11-16, and the question put
   to you on the 20th did not mention it. Recommended: yes. The restart road
   then carries the programs for the weeks until the cutover, and afterwards
   only changes to Babbie itself. Otherwise the cutover and the private city's
   road would need a new design.
2. **May the factory we release show what is merged and does not run yet?** You
   decided that a released factory knows no deploy. Recommended: yes. It only
   reads, and it shows a client's machines only where the client names them.
3. **May Babbie's read-only key be admitted on the two rented servers as well?**
   It can ask one question there, which revision runs, and do nothing else.
   Recommended: yes.

## Unverified repository claims (for the plan)

- That Gas City's soft reload, asked for right after the city's files change,
  always comes before the reload that Gas City's own file watcher starts.
- That the account of the fixed reading can see each guest's kernel command line
  on `metal-1` as it runs, as the reading's present use of the same process
  files suggests.
- That deploy-rs and change-path's engine accept one more file in the activated
  profile, as their source suggests. change-path's VM test shows it.
- That three hosts answer within the read's bound from Babbie under load.
- That every close of a part records its merged commit, which
  workflow-deep-dive's plan also checks.
- That `gc config show` gives the same output twice for the same files in two
  scratch copies, but for the copies' own paths.
- That the crate can be divided with every file at a protected path left where
  it is.
- That nothing but a person reads the commit that `ops version` prints.

## Mid-session asks

None

## Left to the plan

- Where the shared library's line falls, crate by crate, and in how many steps
  the division merges.
- How the stamp is added to the profile, and how a host's `holds` is declared
  beside each pin.
- The exact path patterns, and where they are kept so that the layout and they
  change together.
- The reading's form on a host with no guests.
- Which of Gas City's keys move no session, found by trial.
- How the Live block orders and shortens its lines when many merges wait.
- What of the diary moves where, paragraph by paragraph.
- How long the timer's service may wait for the lock before the next run, and
  that two runs never both wait.
