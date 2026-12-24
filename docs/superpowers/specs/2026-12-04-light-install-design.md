# The light install: one command installs WeForge's factory, and one command removes it

Date: 2026-12-04, reworked on 2026-12-05 for the operator's decisions on the
Radicle identity. Status: approved on 2026-12-05 by the liaison as the
operator's envoy, read whole, after two outside reviews, one of the text
before the rework and one of the reworked text, whose findings are taken
in. Nothing in it waits on the operator. Designed in an envoy brainstorm:
the liaison sat in the operator's chair and answered where the operator's
decisions and principles answer, and each answer is recorded on the
brainstorm's phase bead as the liaison's.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `light-install`. It follows `factory-definition`, which supplies what
it installs, and it is the factory's front door on the factory release's
route. Its build waits for the part of `factory-definition` that makes the
factory output, its unit, the account contract and the upgrade command, and
for the move of the `weforge` command into the factory's repository.

## Intent

The factory release is for people who are curious about agentic coding and
Gas City and find the setup too hard, or who feel ready for the next level
and are not sure how to reach it. They come from the site, install on a
machine of their own, and try it. A first trial has to cost little: no
virtual machine to set up, one command to install, and one command that
takes it all away again.

Today the factory reaches a machine by steps a person carries out by hand:
build the definition with Nix, set a profile, link a unit, set identities.
`factory-definition` writes those steps in its README and names this feature
as what automates them.

This feature is that automation. It has two forms, and one fact gives it
both. In WeForge the agent is how a person changes code, so what the factory
signs is the person's work, and it signs with a key that is theirs. But the
factory's workers run unattended, and agents can be steered by what they
read. A public release cannot, unasked, hand such workers everything on a
person's machine.

So the install makes a new key for the person and runs the factory in an
account of its own, which the installer makes beside the person's and the
uninstall removes. The factory holds that key and nothing else of the
person's. A person who already has a Radicle identity on the machine is
asked, and may choose to put the factory on that identity instead. Then it
runs as them, in their own account, and holds what they hold.

The quality this feature is judged by is trust. A stranger grants it
administrator rights on their own machine. In return it tells them before
it acts what it will do, does that and nothing else, and can prove
afterwards that the machine is as it was.

## Terms

- **The person**: whoever runs the install on their own machine, and for
  whom the factory is installed. The install is made for one person, whom
  its receipt names.
- **The person's key**: the Radicle key the factory signs with. It is the
  person's in both forms: one they brought, or one the install made for
  them.
- **An install on a new key**: the form in which the install makes the key
  and the factory runs in an account of its own.
- **An install on the person's own identity**: the form in which the factory
  runs in the person's own account, with the Radicle identity and the node
  they already have on the machine.
- **The factory's account**: the system account `weforge-factory`, which an
  install on a new key makes and in which every part of the factory then
  runs.
- **The script**: the short shell script the site's one line fetches and
  runs.
- **The installer program**: a program of the definition, shipped inside the
  factory, that makes and removes everything after Nix is on the machine.
- **The command**: `weforge`, the one command through which the person
  starts, stops, upgrades, enters and uninstalls the factory. It is the
  same program as the `weforge` command people have today. The factory's
  verbs are at its top level, and the verbs it has today, which act on the
  public service, are under the noun `hub`.
- **The receipt**: the install's own list of what it made on the machine. The
  uninstall removes that list and nothing else.
- **The statement**: a signed file that the release publishes for each
  release, which names everything the script fetches and the keys and hashes
  to check it by.
- **The account contract**: the definition's manifest of what an install
  places in an account outside the Nix store (`factory-definition`).
- **The handover**: the uninstall's act of putting the person's key and
  work, which came to exist in the factory's account, into the person's own
  home before the account is removed.

## The operator's decisions this feature carries

Each is recorded, with its date, on the factory release's epic or in
weforge-commons.

| Decision | Reason | Source |
| --- | --- | --- |
| The factory is a light install for the person, and what it delivers is theirs. | A first trial of a new package should be low friction: an install with an easy uninstall and no virtual machine. | ADR 0019, 2026-11-11 |
| The factory signs with a key that is the person's. A person who already has a Radicle identity on the machine is asked at the install to choose: the factory runs on that identity, or on a new one made for them. Neither is preselected, and each says in one line what it means. A person with no Radicle identity gets a new key with no question. | In WeForge the agent is how the developer changes code, so what it signs is their work, and their reputation builds on the key it signs with. A second key would split their record and leave their real work under an identity nobody knows. | 2026-12-04, 18:46Z. On Radicle it takes the place of the decision of 2026-11-18 that ADR 0033 carries, that the factory signs as itself. |
| On a new key the factory runs in an account of its own, guarded, which the installer makes beside the person's and the uninstall removes. On the person's own identity it runs in their own account on their existing node, ungated, the agents can sign as them, and no separate account is made. | The account keeps the person's credentials out of the workers' reach on the machine; agents can be steered by what they read, and the release's quality is trust. The person who brings their own identity chooses to have the factory work as them. | 2026-12-04, 15:32Z and 18:46Z |
| A new key is the person's from its making, is kept on their machine, and is never destroyed. The uninstall hands it back with its node's state. On the person's own identity the uninstall leaves their key and node untouched. | A key is a lasting identity, so one made for the person is theirs. | 2026-12-04, 18:46Z |
| The install offers only a Radicle identity already on the machine: the key in the Radicle profile, with its node. No other SSH key is offered or converted, and the install sees only this machine's profile. | What a person brings is the identity, the key with its node and its history on Radicle. An ordinary SSH key has none there, so making one into an identity gives them nothing a new key does not. | 2026-12-04, 18:49Z |
| No install needs a second identity. A person has one Radicle identity, theirs, brought or made new: it owns their repositories, signs their agents' work, and gives their word on a merge. On a new key the guard is the separate account and the release's cautious default, that the factory merges nothing until its owner turns its merge on (ADR 0031). How `owner-merge` tells the owner's word from the factory's without a second identity is that feature's to redesign. | The newcomer owns their repository, and WeForge itself runs on one identity. | 2026-12-05, 18:54Z |
| Where the person already runs a Gas City of their own, the install refuses the form on their own identity and offers the new key, which installs there beside it. "One command installs" yields for that person on that form. | Both would claim Gas City's one home and its supervisor's port. Very few people run a Gas City of their own, and they are experienced enough to choose. Making the two coexist moves Gas City's home, which breaks the definition's wrapper and unit, and is a later release's work. | 2026-12-05, 18:56Z |
| The release ships no passwordless sudo, and the factory's workers hold only what the factory needs. The gate that the workers hold no administrator's right is the install's on a new key, where the factory has an account of its own. | The release is proven on WeForge's own machine, and its workers hold no root there or in the product. | 2026-11-18, narrowed on 2026-12-05 |
| On the person's own identity, where the person's account can become administrator without a password, the install says so, naming the rule it found by a check that no remembered password satisfies, and goes on. Its line says plainly what the rule allows, that an unattended agent of the factory, steered by something it read, could become administrator of the machine, and names the two safer paths: require a password for sudo, or choose the new key. The spec states the risk that remains. | That form is ungated, the agents being the person's hands. But the factory runs unattended and reads others' input, which a person's own sessions do not, so the case for going on rests on the person choosing it knowingly. | 2026-12-05, 18:43Z and 18:54Z |
| Release 1 is a Linux release; macOS is not a platform of it. | The operator has no Mac, so a macOS install could be neither tested nor supported by the one who runs the release's drill. | 2026-12-04 |
| Where the factory requires Nix and the machine lacks it, the installer installs it. The uninstall removes Nix only where the installer put it there. | The one command provides what the factory requires; the uninstall leaves the machine as it was. | 2026-12-04 |
| The uninstall removes what the installer made and nothing it found, and never touches the person's own work: their repositories, their cities' records, their keys. | It leaves the machine as it was, and what the factory delivers is theirs. | 2026-12-04 |
| One command installs and one command uninstalls. A stranger succeeds from the public site alone, and the site states the prerequisites before the install begins. | The release's drill is run from the public site only, on a clean machine, and counts every reach for developer knowledge. | The release's drill |
| Release 1 is Radicle-only. The definition and its city template stay forge-neutral. | The Radicle path works end to end and the city proves it every day; GitHub support is the next release's. | 2026-11-20; ADR 0034. 2026-11-13 |
| Release 1's install supports, and the site names, the current long-term Ubuntu, the current stable Debian, the current Fedora and Arch, each proven by a machine test that installs and uninstalls it. On any other system with systemd the installer checks its needs before changing anything; where they are met it goes on and says the system was not tested, and where they are not it stops, having changed nothing. NixOS is pointed to the definition's machine module. | These cover the families the release's audience uses, Fedora adds SELinux, and Arch is the operator's own family; every public claim has a run behind it. | 2026-12-04 |
| Release 1's install needs no KVM and installs no Radicle CI. Checks on the forge are a feature of their own, after this one. | The install runs on any laptop, desktop or rented machine and adds nothing to the definition. CI installed by a light install would run on the person's own machine inside the same factory: it would isolate the runs and make no independent check, while the project's own checks and the review still gate every change (ADR 0034). | 2026-12-04 |
| The person types `weforge`: one name for the whole factory, its first run, start, stop, upgrade and uninstall. The release's `weforge` is one command, holding the present command's verbs (the Hub's) and the factory's. Installing the factory updates the person's present `weforge` rather than standing beside it, and no second program of that name forwards to the first. | One name for one thing, and the name the record already points to (ADR 0024). Two programs sharing a name, with what runs depending on the order of the person's search path and one forwarding to the other, is a fragile design; the fold was already planned before Release 1, and doing it first removes the interim. | 2026-12-04, 16:40Z; 2026-12-05, 19:02Z |
| In the one command the factory holds the top level, and its report is `weforge status`. The public service's repository verbs move under the noun `hub`: `weforge hub add`, which takes the place of `init`, `weforge hub remove` and `weforge hub status`. Each action word means one thing under every noun. A top-level `init` is left to the first run. | A command's names should map two axes, which system a verb acts on and what it does; in one flat list the choice of synonym carried the object. The top level belongs to what a person works with day to day, which for a WeForge user is the factory. `hub` is short and plain for a shared central place; `repo` names an object the factory also acts on, and `seed` already has a meaning in Radicle. The cost accepted: `hub` is a new public word. | 2026-12-05, 20:04Z and 20:05Z |
| A released factory upgrades at its owner's command and at no other time, to a release whose signature is verified. | No schedule in the product changes the factory. | ADR 0025 |

That Nix is required is a fact of the design and no decision: the factory is
a Nix flake installed as a Nix profile of its own (ADR 0025).

## Answered from silence

The liaison gave these answers where no decision or principle of the
operator's covers the point. The operator reads this section. Each is the
liaison's reading until the operator has read it. The numbers are those the
readings were given under, so the sixth, which the operator's decision of
2026-12-04 replaced, keeps its place.

1. **The proof shows a city coming up without the install making one.** The
   operator's record has a line for this feature's proof, that a city with a
   Mayor comes up from nothing, with no author named. It is read as met by
   the proof making a scratch city by the definition's own steps on an
   installed factory. Reason: the release's route gives the person's first
   city to the first run, and the proof only has to show that the installed
   factory runs one.
2. **Replaced.** It gave the person's own Radicle identity to the first
   run, and an identity of the factory's own to the install. The operator's
   decisions of 2026-12-04 and 2026-12-05 replace it: a person has one
   identity, theirs, and the install gives it to a person who has none.
3. **The directory the uninstall leaves in the person's home does not break
   "the machine as it was".** Reason: the operator gave that rule together
   with "what the factory delivers is theirs", so what is left is the
   person's own key and work handed back and nothing of the factory's. The
   person deletes it if they want nothing kept.
4. **On a new key the factory runs from boot, and not only when the person
   has started it.** Reason: the trial's stated purpose is low friction, and
   a factory that is down after every reboot until someone remembers to
   start it is friction. The person's control is the stop in their command,
   together with a true statement of what an idle factory costs.
5. **On a new key, on a machine whose home is open to other accounts, the
   one command becomes two:** close the home, then install again. Reason:
   the reason for the factory's own account has to be true wherever that
   account is made, and an act on the person's own home is theirs to make
   knowingly. "One command installs" yields here. On the person's own
   identity no account is made and nothing is refused for an open home.
6. **Withdrawn.** It had the uninstall wait until the person accepted the
   factory's removal as a delegate, so that no factory key was left behind.
   The operator's decision of 2026-12-04 replaces it: a key the install made
   is the person's, is never destroyed, and is handed back.
7. **After an uninstall the machine still holds the system's own logs of
   what happened and the backup copies its account tools keep, and the
   closing words say so.** Reason: those are records the system keeps of
   itself, and removing them would mean editing what the installer found.
   "As it was" is read as true of everything the factory made.
8. **On the person's own identity the factory starts with the person's
   session, and the install changes no lingering.** Where their account
   already lingers, it runs from boot as a result, and the closing words say
   which holds on this machine. Reason: the operator gave that form as the
   person's account and node as they are. Lingering turned on would change
   how the whole account behaves, beyond the factory, on the install meant
   to touch least of theirs; and a key with a passphrase cannot sign until
   the person is there, so a factory up at boot would gain nothing.
9. **On a new key the administrator keeps a copy of the person's key from
   its making, outside the factory's account, and the uninstall hands that
   copy back.** Reason: a worker can overwrite the key it signs with, and
   the operator has a key never destroyed; the administrator could read
   the first copy already, so the second opens nothing new.
10. **"Ungated", on the person's own identity, does not turn the factory's
    own merge on.** Whether the factory merges stays its owner's setting
    there too, which a released factory ships off (ADR 0031), and what it
    merges it merges as the person. Reason: the operator's record names no
    change to ADR 0031 on that form and keeps its default as the guard on
    a new key, and an install never makes a factory bolder than its owner
    set it. Confirmed by the liaison on 2026-12-05 at 18:31Z.
11. **Decided.** It had the install refuse the person's own identity beside
    a Gas City home of the person's own. The operator decided so on
    2026-12-05, and it stands in the table above.
12. **On a new key beside a Gas City of the person's own, the factory's
    supervisor takes a port of its own, and the install does not refuse
    for the usual port being held.** Reason: the operator chose that the
    new key is what such a person is offered, so it has to install there;
    the person's Gas City holds the usual port, and the account's own home
    already keeps everything else apart.
13. **A `weforge` command the person already had stays after an uninstall,
    at the newer version, and its factory's verbs say that no factory is
    installed.** Reason: "the machine as it was" is read as the person
    still having their command; restoring the older file would be exact
    and would hand them a command out of date.
14. **The move of the `weforge` command into the factory's repository is a
    change of its own, before this feature's build.** Reason: the operator
    left open where the fold lands; it touches three repositories and the
    command's release, which an installer's feature does not otherwise
    touch. It must not strand the release of the present command that is
    in flight, and a person on the present command keeps a working one
    throughout.
15. **On a new key no verb of the command makes a second identity
    unasked.** Today the Hub's `init`, which becomes `hub add`, makes a
    Radicle identity where the person's home has none, and on a new key
    it has none. What `hub add` does there instead, and what a top-level
    `init` does, are the first run's to design together, and the release
    waits on them. Reason: the operator's decision of 2026-12-05 that no
    install needs a second identity is read as following the act and not
    the verb's name. This feature's proof does not exercise either verb
    on a new key.
16. **The present command's fourth verb is `weforge hub tools`.** The
    operator's decision names three verbs under `hub` and is silent on
    `tools`, which installs or repairs the Radicle tools the Hub's verbs
    run on, in the person's own home. Reason: the noun says which system
    a verb acts on; the factory carries its own Radicle tools in its
    release, and at the top level `tools` would read as the factory's.
17. **Each action word means one thing from the fold on, and the present
    top-level verbs are carried by a line, not by a second meaning.** The
    top-level `status` is the factory's report; where no factory is
    installed it says so and names `weforge hub status` in the same
    line. The top-level `remove` answers as `hub remove` for a release,
    with a line naming the new verb. The top-level `init` answers as
    `hub add` with that line until the first run's `init` takes the
    name, and that `init` then owes a person who meant the Hub's a line
    saying where it went. Reason: people on the present command's
    release use these verbs; `status` cannot keep the Hub's meaning
    beside the factory's, and a word whose meaning follows where it is
    typed is what the decision on names rules out. The cost: a script
    that calls `weforge status` for a repository's standing stops at the
    fold, with a line saying why. These are requirements on the move and
    on the first run (The seams, 8 and 2), which this feature does not
    design.

## Goals

- One line, pasted from the site by a person who is an administrator of
  their own Linux machine, installs the working factory: on a new key in an
  account of its own, or on their own identity in their own account.
- One command removes it and leaves the machine as it was, with the person's
  key and work in their hands.
- The installer says what it will do before it does it, and takes
  administrator rights once.
- Nothing is trusted for the address it came from, except the script.
- A failed or interrupted install or uninstall is finished by running it
  again.
- One command upgrades the factory to a release that a signed statement
  names.
- Every claim the site and the documents make about the install is shown by
  a run.

## Non-goals

- **The first run.** Reaching the Mayor, the provider and the harness login,
  the first city and the person's repository (The seams).
- **The site's page**, the wording around the one line, and what becomes of
  `/install.sh`.
- **The release.** The version, the signers, the statement's making and
  publishing, the cache, the upgrade test between two real releases, the
  check of licenses and of the providers' terms, and the operator's drill.
- **The box**, the form of a factory that runs day and night on a machine
  that stays up.
- **Which harness runs which role** (`harness-adapter`).
- **macOS and Windows.**
- **NixOS.** The installer points a person on NixOS to the definition's
  machine module and changes nothing. The place an added command goes on
  other systems, `/usr/local/bin`, does not exist there, and a system whose
  accounts are declared is the module's ground.
- **Checks on the forge, Radicle CI.** A feature of its own, after this
  one. The install needs no KVM.
- **A Radicle identity from another machine, or one made from another SSH
  key.** The install sees this machine's Radicle profile and nothing else.
- **Changing an installed factory from one form to the other.** The person
  uninstalls and installs again.
- **Several people sharing one machine's factory**, or several factories on
  one machine.
- **Building the factory from source on the person's machine.** A stranger
  fetches the release's built factory from its cache.
- **A way into the factory's account that asks for no password.** None was
  found that needs no administrator's rule. One can be designed later if the
  drill counts the password as a reach.
- **The account that holds a GitHub App's key** beside the factory's (ADR
  0033). It is the next release's, with GitHub.

## Anti-goals

- An administrator's rule, of sudo or of any other tool, left on the machine
  for any account.
- A line added to the person's shell's startup files, or a change to their
  own harness configuration, their Radicle profile or their node, in either
  form.
- On a new key, a file written in the person's home by the install, with
  one exception by the operator's decision of 2026-12-05: a `weforge`
  command the person already has there is updated where it is.
- A change to a Nix that was on the machine, to its settings or to anything
  in its store that the install did not add.
- A removal of anything the receipt does not list.
- An account removed before the person's key and work are out of it and
  checked.
- A key destroyed.
- Anything of the person's environment carried into the factory's account: a
  variable, a token, a key agent, a working directory.
- Anything a worker could have written, run as administrator or as the
  person: a program found through the account's home, a repository's own
  configuration or hooks, a file reached through a link.
- A second packaging path: a tool or a program reaching the machine by
  another road than the definition, once the script has done its part.
- A claim that no run has shown.

## Constraints

Facts the design rests on.

- **The factory requires Nix**, x86-64 Linux and a systemd user unit
  (`factory-definition`).
- **The definition fixes names** this feature uses unchanged: the profile
  `~/.local/state/nix/profiles/weforge-factory`, the unit
  `weforge-factory.service`, and the upgrade command `gc weforge-method
  upgrade`, which takes the store path of a built factory.
- **The definition's unit leaves the cities' sessions and stores running
  when the supervisor stops**, so that an upgrade restarts the supervisor
  without ending work in flight. Stopping the unit therefore does not stop
  the factory.
- **The definition's upgrade ends with the same success whether it switched
  or recorded that it waits** for a build in flight, and the Mayor finishes
  a waiting switch later, inside the factory.
- **A profile outside Nix's own directories is kept alive by a root that Nix
  registers in its own directory**, which outlives the profile's removal.
- **An account that nobody logs into runs services only where lingering is
  on for it.**
- **The site** is weforge.build, served from the seed's guest, which
  weforge-infra declares. Files reach the directory it serves releases from
  by weforge-infra's release publishing procedure. `/install.sh` and
  `/releases/weforge/` are taken by the present `weforge` command, which
  keeps serving people today.
- **The present `weforge` command** is one program in the Hub's
  repository, released as a self-contained file for Linux and macOS and
  installed in the person's own `~/.local/bin`. Its verbs are `init`,
  `remove`, `status` and `tools`.
- **The present release practice**, which this feature follows: a file is
  published with a checksum and an OpenSSH signature, the script carries the
  signers, and it runs only from its last line, so that a download cut short
  does nothing.
- **The Nix project's installer** (`NixOS/nix-installer`) installs Nix at a
  pinned version from an address that names the version, keeps a receipt of
  its own at `/nix/receipt.json` and removes what it installed with
  `/nix/nix-installer uninstall`. It can be told to leave shells' startup
  files alone. Read from its README on 2026-12-04.
- **A Nix from a distribution's package may admit only a group to its
  daemon.** Arch's does. A Nix's settings may also name accounts it trusts,
  and an account Nix trusts can do as the administrator in the store.
- **A store path of the factory names what it was built from and not the
  bytes in it.** A cache's own signature is what vouches for the bytes,
  unless something else names their hashes.
- **The person's own Radicle node often runs on the same machine.** The
  present `weforge` command's first use makes a Radicle identity in the
  person's own account and starts a node for it.
- **On some systems a home is open to other accounts.** Fedora, Arch, Debian
  since 12 and Ubuntu since 21.04 make a new home closed, Ubuntu's to all
  but the person's own group; older installs, and systems upgraded from
  them, may not.

## Approaches

Three mechanisms were weighed. All three share the one line on the site, the
checks before any change, the single consent, the receipt and the signed
statement.

**One shell script does everything.** Nothing is fetched or trusted but the
script and what it checks, and a person can read the whole of what runs as
administrator. Declined: the receipt, the handover that is checked before
the account goes, and a second run after a failure are the parts that most
need tests, and shell is where they are hardest to write and to test. It
would share nothing with the definition's programs, which are Rust and
tested at every merge.

**A short script, then a program of the definition.** Chosen. The script
does the checks and the consent, installs Nix where it is absent, and
fetches the release's factory from its cache. It then hands over to an
installer program that is part of the factory itself. After the script,
there is one road by which anything reaches the machine, the definition,
which is the definition's own rule. The hard parts are a tested program that
reads the same account contract the machine module applies. The upgrade is
the same program, so an install and an upgrade are proven together. Its
costs: the script still installs Nix in shell, a short stretch but an
administrator's; a failure between Nix and the program is the script's to
undo by itself; and no install is possible until a release's cache exists.

**A short script, then a self-contained installer fetched before Nix**, as
the present `weforge` command is released. Everything, the Nix step too,
would be one tested program. Declined: it is a second road and a second
thing for every release to build, sign, publish and keep in step with the
factory; one install would have two chains of trust; and the uninstaller
would have to be kept as a copy outside the store.

## Design

### The two forms

One install, one script, one statement, one receipt and one command serve
both forms. They differ in where the factory runs and in what it holds.

| | On a new key | On the person's own identity |
| --- | --- | --- |
| Who gets it | A person with no Radicle identity on the machine, with no question; a person with one, who chooses it | A person with a Radicle identity on the machine, who chooses it, and who runs no Gas City of their own |
| The account | `weforge-factory`, made by the install | The person's own |
| The key | Made at the install, the person's from its making, held in the factory's account | The person's existing key, where it is |
| The node | The factory's own, in its account | The person's existing node, as it is |
| What the workers hold | That key, and what the person hands the factory | Everything the person's account holds |
| The factory's own merge | Off until its owner turns it on (ADR 0031); what it merges it signs with the person's key | The same |
| When it runs | From boot | With the person's session |
| In the person's home | Nothing | The factory's profile and its unit, and what the factory makes there as the person |
| The uninstall | Hands back the key, the node's state and the work, and removes the account | Leaves key, node, cities and repositories where they are |

### What the install leaves on the machine

**On a new key** the machine holds five things it did not hold before. The
receipt lists these and nothing else, each act by itself.

1. **Nix**, only where it was absent, installed by the Nix project's own
   installer, which is told to leave every shell's startup files alone. The
   factory needs no shell of the person's to know Nix.
2. **One directory, `/var/lib/weforge-factory`**, the administrator's. It
   holds the receipt and, inside it, the home of the factory's account,
   closed to every other account. The account is a system account: its
   password is locked, nobody logs into it, and it is on no login screen. It
   has an ordinary shell, since the supervisor and its sessions start
   through one. Lingering is on for it, so its services run without a
   login. Where the machine's Nix admits only a group to its daemon, the
   account is in that group.
3. **In that home, the account contract**, applied as the definition's
   machine module applies it: the factory's profile, and its unit linked and
   enabled. Beside it are a Dolt identity and a git identity that name the
   factory, the person's new key, and the node. Gas City's home and Dolt's
   home stay where each keeps it by default, inside that home. The question
   `factory-definition` left open, whether they are moved so that an
   uninstall removes one directory, is answered here by the account: the
   whole home is the installer's, and it goes with the account.
4. **The factory's packages in the Nix store**: those the install fetched,
   listed by name in the receipt, and the roots that keep them. A Nix that
   was already there loses exactly them at the uninstall, and nothing it
   had.
5. **The command.** Where the person has no `weforge`, it is placed at
   `/usr/local/bin/weforge`, the administrator's. Where they have one, that
   file is updated where it is, and stays theirs.

It leaves nothing else: no other file in the person's home, no line in
their shell's startup files, no administrator's rule, no change to a Nix it
found or to that Nix's settings.

**On the person's own identity** the first, fourth and fifth are the same.
`/var/lib/weforge-factory` holds the receipt alone, and no account is made.
The account contract is applied in the person's own home, as the
definition's steps by hand apply it, by acts made as the person: the
factory's profile, and its unit linked and enabled. Gas City's home and
Dolt's home are where each keeps it by default, since the definition's
programs are built on that.

The question `factory-definition` left open returns on this form, and a
refusal answers it. Where the person already has a Gas City home, the
install stops before any change and offers the new key: two Gas Cities
cannot share one account's home, and the install writes into nothing it
found. A Dolt home the person already has is theirs, and the factory uses
it as they would. The install sets a Dolt identity only where none is set,
from the person's git identity or, where they have none, from their login
name. The receipt records, for every place the account contract names and
for every directory the install had to make above one, whether it existed
before the install.

The install changes nothing of the person's Radicle profile or node: no
setting, and no start. It adds no line to a shell's startup files and no
administrator's rule, and it leaves the person's lingering as it found it.

### The names other features rely on

The first run, the release and the site's follow-up are built against these.

| Thing | Name |
| --- | --- |
| The factory's account, and its group | `weforge-factory` |
| The install's directory | `/var/lib/weforge-factory` |
| The receipt | `/var/lib/weforge-factory/receipt.toml` |
| The account's home | `/var/lib/weforge-factory/home` |
| The command | `weforge`: at `/usr/local/bin/weforge`, or where the person already has it |
| The factory's verbs in it, at the top level | `start`, `stop`, `status`, `run`, `shell`, `upgrade` with `--rollback`, `uninstall` |
| The Hub's verbs in it, under the noun `hub` | `hub add` (the present `init`), `hub remove`, `hub status`, `hub tools` |
| A top-level `init` | The first run's to design |
| The installer program | `libexec/weforge-install` in the factory, on no session's path |
| The unit of the factory's Radicle node, on a new key | `weforge-factory-radicle.service`, a user unit |
| The script's address | `https://weforge.build/releases/weforge-factory/install.sh` |
| The pointer to the newest release | `https://weforge.build/releases/weforge-factory/latest` |
| A release's statement and its signature | `https://weforge.build/releases/weforge-factory/<version>/statement.toml` and `statement.toml.sig` |
| The signature's namespace | `weforge-factory` |
| The flag that answers the one question with yes | `--yes` |
| The flag that names the form where the install would ask | `--identity own` or `--identity new` |
| The script's flag that undoes or finishes from a receipt | `--uninstall` |
| The directory of the person's key and work after an uninstall | `weforge-factory-kept-<date and time>` in the person's home |

The script's address does not change between releases. `/install.sh` stays
the present command's; a shorter address for the factory's script, and which
of the two holds the plain path if either moves, are the site's follow-up's
to settle.

### The script and the statement

**The one line.** The site shows one line that fetches the script over HTTPS
and runs it, and beside it the same thing as two steps, fetch and then run,
for a person who reads a script before running it. A fetched script can be
altered at its source and go unnoticed for as long as nobody compares it
with anything (library record, 8). The two steps are what give a reader that
chance; the site's follow-up decides whether it also publishes the script's
hash.

**What is trusted.** The script is the one thing trusted for the address it
came from. Everything it fetches afterwards is checked against the statement,
and the statement is checked against signers the script carries. This
follows the reason ADR 0025 gives for declining an address as proof: an
address proves which server answered and not who signed. The design holds
four things with it: a hash guards only against corruption; a signed list of
hashes gives authenticity; it is the author that is authenticated, and not
the server; and a validly signed older release, served in place of the
newest, is still an attack (library record, 7).

**The statement** is a TOML file the release publishes for each release,
with an OpenSSH signature beside it. The signature is made in a namespace
of this feature's own, `weforge-factory`, so that a signature the same
signers made over a file of the present command's cannot be passed off as a
statement. The statement holds:

- the version, the revision it was built from, and the date it was made;
- the factory's store path for x86-64 Linux, and its size;
- every store path the factory needs to run, each with the hash of its
  contents;
- the cache's address and the cache's public key;
- the oldest version of Nix the factory installs under;
- the Nix installer's version, its address and its SHA-256, and the same
  for anything further that installer needs from the network.

**What the cache is trusted for: nothing.** The install fetches from the
release's cache, which holds every path the statement lists, and from no
other. It fetches the paths the statement lists and no path besides,
whatever the cache says they refer to. It then compares the hash of each
path's contents with the statement's before anything in them is run. A
cache that was taken over, its signing key with it, can therefore serve
nothing that the release's signers did not name. Where a hash differs the
install removes what it fetched and stops.

**Older releases.** The script carries the version it was released with and
refuses a statement older than that, so a fresh install takes nothing older
than its script. It also refuses a statement older than the release in use
on the machine, as the receipt names it, and the installed command does the
same at an upgrade. This does not show that a newer release exists: a
server that keeps serving the release a machine already has cannot be told
from one with nothing newer. The upgrade therefore prints the date of the
statement it found, and the spec claims no more than this. It is a known
limit of this release: a statement that lapses unless its signers renew it
would close it, and is a later release's to weigh.

**The script is generated.** The flake builds it from one source with the
signers and the version as inputs, so the product's script carries the
release's signers and the proof's script carries a test's key. It fetches
over HTTPS alone. An environment variable names another releases address,
as the present script has one. With it, files on the machine are admitted
for every address the script and the statement name, which is how the proof
serves a release to a machine with no network. It changes where signed
files are fetched from and nothing about what is accepted.

**The script's own care.** It sets its own `PATH` and makes its temporary
directory with `mktemp`, since it will run as administrator and a planted
program or a predictable file name is how such a script is turned (library
record, 12 and 14). The script reaches the shell through a pipe, so it asks
its questions at the person's terminal itself and not on its input. Its
administrator's part reads nothing the person's part left in a place the
person can write. It is given the version the person was shown, fetches
that release's statement for itself, and verifies its signature and that it
is that version, so that what is installed is what was consented to.

### The install, step by step

The person pastes the one line as themselves, not as administrator. The
order is the one that suits an act that cannot be taken lightly: check, show
the plan, act, check again (library record, 11).

**Before anything changes**, the script, as the person:

1. **Checks the machine.** x86-64 Linux; systemd as its init; the person can
   act as administrator through `sudo`, and as another account, which is
   then left no handle on the person's terminal; the tools
   the script itself calls, `curl` and `ssh-keygen` among them; room on the
   disk for the factory's stated size; no receipt of an install made for
   another person; and, where Nix is present, that it runs a daemon and is
   at least the version the statement names. A Nix without a daemon belongs
   to one account and serves no other, and a Nix that was found is never
   changed. A check that fails stops the install with one sentence that
   says what was found and what to do. Nothing has changed.

   The systems the release names are the current long-term Ubuntu, the
   current stable Debian, the current Fedora and Arch. On any other system
   with systemd the script makes the same checks; where they pass it goes
   on, and what it shows the person in step 4 says that the release was not
   tested on this system. On NixOS it stops and names the definition's
   machine module.
2. **Fetches and verifies the statement**, as above.
3. **Settles the form.** It looks in the person's Radicle profile on this
   machine for a key. Where there is none, the form is a new key and nothing
   is asked. Where there is one, it names the identity it found, by the
   profile's place and the public key the profile holds, and asks which the
   factory runs on, with neither answer offered as the default and
   one line for each (What the person is told). With no terminal it stops
   and names `--identity`, since `--yes` answers the consent and not this.

   Then it makes the form's own checks, which also change nothing. On a new
   key: no account named `weforge-factory` that an install did not make; the
   person's home closed to other accounts (below); and, where Nix is
   present, that the account will be able to use its daemon without any
   setting changed and without Nix trusting it. Where the daemon admits a
   group, joining that group is enough. Where it admits named accounts
   alone, or would trust the account, the script stops and says so. On the
   person's own identity: the person can use the daemon as they are; the
   person has no Gas City home of their own; and whether the person's
   account can become administrator without a password, by a check that a
   password the system still remembers does not satisfy. Where it can, the
   script names the rule it found, says in step 4 what it allows and which
   two paths are safer (No boundary, on the person's own identity), and
   goes on if the person consents. Where the person's node is not running, it
   goes on and the closing words say so.
4. **Shows the person what it will do**: each thing the form makes, in a
   line; Nix's installer named with its version where Nix will be
   installed; the size; what it will not touch; and what the form means for
   what the workers can reach. It asks once, at the terminal. With no
   terminal it stops, unless it was started with `--yes`.
5. **Asks for administrator rights once.** From here one administrator's
   process does the rest, and no rule is written to make that possible.

**As administrator**, the script:

6. **Makes the receipt**, with the person's name, the form and the release,
   before any other act. Every act from here is written to the receipt
   before it is made and marked when it is done.
7. **Installs Nix where it is absent.** It fetches the Nix project's
   installer at the version the statement names, checks it against the
   statement's hash, keeps it in the install's directory until Nix is
   marked as made, and runs it with the shells' startup files left alone.
   Anything further the statement names for that installer the script
   fetches and checks likewise and hands to it from the machine, so that
   the installer fetches nothing by itself.
8. **Fetches the factory** from the release's cache, path by path as the
   statement lists them, and checks every path against the statement's
   hashes. It registers a root of the administrator's for the release, so
   that nothing collects it before it is in use. The administrator
   fetches, so no setting of a Nix that was found is changed and the
   factory's account needs no standing with Nix. The paths this fetch adds
   are those of the statement's list that the store does not hold, and
   they are written to the receipt by name before they are fetched.
9. **Hands over** to the installer program inside the factory it fetched,
   by the store path the receipt now names.

**As administrator**, the program:

10. **Places the factory.** On a new key it makes the account and its home,
    turns its lingering on, waits until the account's own service manager
    is up, and then, acting as the account: gives the factory's supervisor
    a port of its own where a Gas City of the person's own holds the usual
    one, so that the two run side by side; sets the factory's profile;
    links, enables and starts the supervisor's unit; sets the Dolt and git
    identity; and makes the person's new key and starts the node (The
    person's key and the node). The key is the last thing this step makes
    before the node, after everything else of the step has succeeded, and
    before steps 11 and 12. On the person's own identity it makes no
    account. It first confirms that the factory's own Radicle tools work
    with the person's node, where that node runs, and a failure here undoes
    the install like any other. Then, acting as the person: it sets the
    profile; links, enables and starts the unit; and sets a Dolt identity
    where none is set.
11. **Places the command**, or updates the one the person has, and writes
    to the receipt which it did and where.
12. **Checks its own work.** The unit is up and `gc` answers. On a new key:
    the node is up; the account holds no administrator's right by any road
    and no trust of Nix's; acting as the account, the person's home cannot
    be entered; and the crossing gives the account no handle on the
    person's terminal. On the person's own identity: whether the person's
    node runs and whether the factory can sign with their key, each of
    which it reports and neither of which it changes. Then it marks the
    receipt complete.
13. **Prints its closing words** (What the person is told).

**When a step fails**, the install undoes, in reverse, what the receipt
lists as made, and says what failed in one sentence. Before the handover to
the program the script undoes its own acts; after it the program does, by
the same code the uninstall uses. Until the key is made nothing of the
person's exists in the factory, so there is no handover. From the moment
the key is made, an undoing hands it back as the uninstall does, since a
key is never destroyed.

Where the undoing itself is cut short, by a loss of power for one, the
receipt remains. The one line, run again, reads it, looks at what is on the
machine, and finishes the install; run with `--uninstall` it finishes the
undoing. Where the receipt says an uninstall was under way, the one line
refuses to install and names `--uninstall`. The command, where it
is already placed, finishes likewise. An install never starts as if the
machine were clean when a receipt exists. The reason is that an act can
succeed on the machine and fail to reach the record, so a second run has to
compare the record with what is there and adopt or remove what it finds
(library record, 3).

Nix's own installer is the one act the script cannot answer for by itself.
Where it was cut short, the script calls that installer's own undoing from
its kept copy. Whether that installer always leaves enough of a record of
its own to undo from is not known; a trial at the plan cuts it at each of
its acts. Where the trial finds a state that no second run finishes, this
spec is returned to before the claim is made.

**The person's home, on a new key.** The installer checks whether an account
other than the person's could enter their home: by its permissions for
everyone; by its permissions for its group, counting as members the
accounts that have that group as their own as well as those the group
lists; and by any access list on it. Where one could, it stops, says what
it found and why it matters, gives the one command that closes the home,
and asks the person to run the install again. It changes nothing of the
person's. The reason for the factory's own account is true only where the
home is closed, and the home's permissions are the person's to change
(library record, 6).

### The receipt

The receipt is the install's own record and the uninstall's only list. A
fetched script or an unpacked archive leaves a machine with no way to find
what was put on it unless its author built one (library record, 2), and a
tool that keeps a record of what it made, and looks at nothing else, cannot
remove what it found (library record, 1). The receipt is both.

It is a TOML file, the administrator's, readable by everyone and writable
by the administrator alone, in a form plain enough that the script and the
program read and write it alike; the program's tests fix that form. It
names the person the factory was installed for, the form, and its own
state: installing, installed or uninstalling. It lists every release the
install or an upgrade fetched, each with its store path and the root the
administrator registered for it, and names the one in use and, while an
upgrade waits, the one pending. On a new key it holds the identity of the
key the install made; on the person's own identity, the place of the
person's Radicle profile.

Below that it lists each thing made, with its kind, what identifies it, and
whether it is intended, made or removed. The kinds are: Nix; the directory;
the account, with whatever it owns in the system's temporary directories;
a membership of a group; lingering; the packages added to the store; the
command, with its place and whether it was placed or updated; the
node's port and the supervisor's; the kept
directory, with its place and
its state, in both forms; and, on the person's own identity, the profile,
the unit's links, and each place of the account contract and each
directory made above one, with whether it existed before. The form admits a
second account, for the release that brings GitHub.

The roots Nix registers for the factory are not listed one by one, since
the factory makes more of them as it runs: at every switch of its profile,
and at every build a worker makes. They are known by where they point. On
a new key every root that points into the account's home is the factory's.
On the person's own identity the factory's are those that point at its
profile and at its upgrade's own state; a root that a worker's build left
in the person's home is the person's, as the work is.

It is outside the factory's account, so that it survives the account and the
workers cannot write it. An entry is written before its act, since a record
written afterwards is lost with the act that was cut short.

The account contract and the receipt divide the work. The contract is the
definition's list of what an install places inside an account. The receipt
is this feature's list of what an install places on a machine. On a new key
the account's home goes whole with the account, so the uninstall removes
the receipt's list, and the contract's entries go with the home. On the
person's own identity there is no home to go, so the receipt lists the
contract's places one by one.

### The boundary, on a new key

**The rule.** The person holds the whole of the factory. The factory holds
the key the person was given for it and nothing else of the person's that
the person did not hand it.

**The account.** A system account with a locked password. It holds no
administrator's right by any road: no rule, no membership of a group that
carries one, and no trust of Nix's. The install checks this at its end, and
`weforge status` reports it at any time. Its home is closed to every other
account. An unattended agent is treated as one more user of the system,
given the least that its work needs (library record, 10).

**From the person to the factory, one road.** The command enters
the account by the administrator's rights the person already holds. The
system asks for their password as its own settings have it, and no rule
exists for the crossing. The system's own tool already lets an administrator
act as a named account that is not the administrator's (library record, 4),
so nothing has to be added. A helper program with special permissions of its
own is a thing not to write (library record, 5), and none is needed.

The command carries across the terminal's type and the language settings,
and nothing else of the person's: no variable of their environment, no key
agent, no token, and no working directory of theirs. What the account needs
of its own the command sets for it: its own runtime directory, and a path
that holds the factory's programs and Nix's. An agent that acts on what it
reads becomes the deputy of whoever wrote it, and whatever authority of the
person's is within its reach is then theirs to spend (library record, 9).
So nothing of the person's authority crosses.

The crossing also gives the account no handle on the person's terminal.
`run` and `shell` put a terminal of their own between the two, so that
nothing in the account can read what the person types afterwards or type
for them. The install checks this on the machine as it is configured,
before it changes anything and again at its end, and stops where it cannot
be had.

Anyone else who is an administrator of the machine can enter too, being an
administrator. The receipt names the one person the factory was installed
for, and the uninstall hands the key and the work to that person.

**From the factory to the person, no road.** No rule, no shared group, no
shared socket, no shared directory. The person's work reaches the factory
only through the forge: the factory's node takes a repository from Radicle,
and no path in the person's home is ever given to it.

**Nothing a worker wrote is run by the administrator or by the person.**
Everything in the account's home is the workers' to write, the profile
among it. So the administrator's side never finds a program through that
home. It runs the installer program, and takes the command's copy, from a
store path the receipt lists, which the administrator fetched and checked.
Where it reads the account's home, at the handover, it reads as the account,
follows no link out of it, and takes no repository's own configuration or
hooks with it.

**What the person hands it, knowingly.** Beside the key, one thing, an act
of the first run and named here so that the account of the boundary is
whole: a harness login, made inside the factory's account, which the
workers then hold because the factory cannot work without it. It is a
subscription that agents use unattended, and the providers' terms for that
use are an open matter of the release's own check of licenses and terms,
which this feature does not settle.

**The key.** The person's new key rests in the account's home without a
passphrase, since a node that starts with nobody present cannot be asked
for one, and the workers can use it. That is what the form means: the
agents sign the person's work with a key that is the person's. It is the
person's one identity: it owns their repositories on Radicle and gives
their word on a merge, and no second identity stands beside it.

So the account guards the machine and everything else of the person's, and
it does not guard what the key itself may sign. A steered worker can sign
with it whatever that key may sign, a change to the main branch of a
repository the key owns among it. What stands against that is the
release's cautious default, under which the factory's own programs merge
nothing until the owner turns its merge on (ADR 0031), and the review and
the checks a change passes on its way. A worker that was steered past the
factory's programs is not held by them. The spec, the site and the closing
words say this with what the separation does not cover. The key opens
nothing else of the person's.

A worker could also overwrite the key, so the administrator keeps a copy
from its making, in the install's directory and readable by the
administrator alone. That copy is what the uninstall hands back.

**What the separation does not cover.** The spec, the site and the closing
words say this alike.

- The network. The workers can reach whatever listens on the machine's own
  addresses, the person's Radicle node and any local service among them.
- The names and command lines of the person's running programs, which every
  account on an ordinary system can list.
- Files the person has put where every account can read, outside their
  home.
- What the factory prints while the person is in `weforge shell` or
  `weforge run`. It can clear the screen or print something that looks like
  the system asking for a password.
- What the uninstall hands back. It was written by the factory's workers,
  and the person opens it as they would anything an agent wrote.
- What the person's key may sign. The workers hold it, and a repository it
  owns is theirs to change with it.
- A machine where the workers could become administrator. The installer
  gives them no road to it, and the release's gate that the workers hold no
  root is what holds the rest.

**One machine, one factory, one person.** A second install on a machine is
refused by the receipt.

### No boundary, on the person's own identity

The factory runs as the person. Its workers hold what the person's account
holds: their files, their keys and logins, their harness configuration, and
their Radicle key, with which they sign as the person. Nothing is guarded.
This is the form the person chose, and the line beside the choice says it
before they choose.

As on a new key, the person has one identity and no second stands beside
it. Whether the factory merges at all stays its owner's setting, which a
released factory ships off (ADR 0031) and this feature does not change.
What it merges, where its owner has turned that on, it merges as the
person.

The command serves the person the receipt names and refuses any other
account, since on this form it runs with no crossing to stop one.

The factory's sessions read the person's own harness configuration and
login, their hooks, plugins and instructions among it, as
`factory-definition` found. A harness configuration of the factory's own on
this form is the first run's and `harness-adapter`'s to settle (The seams).

The install stores no passphrase and makes no copy of the person's key. The
factory signs while the person's key is unlocked for their own session, and
`weforge status` reports whether it can.

Where the person's account can become administrator without a password,
the workers can too. The install ships no such rule and removes none it
finds. Before the person consents it names the rule it found and says
plainly what it allows: an unattended agent of the factory, steered by
something it read, could become administrator of the machine. It names the
two safer paths, to require a password for sudo or to choose the new key,
and goes on if the person does. The closing words repeat it, and `weforge
check` reports it.

The risk that remains is stated here as it is. On such a machine one page,
one issue or one file that a worker reads and is steered by can cost the
person the whole machine, and nothing of this feature's stands in the way.
A person's own sessions on that machine carry the same rule, but they are
attended and the factory's are not. The release's gate that the workers
hold no administrator's right is the install's on a new key, and on this
form the person chooses knowingly.

### The command

`weforge` is one program. The factory's verbs are at its top level, since
the factory is what its person works with day to day. The verbs people
know from the present command act on the public service, and are under
the noun `hub`. Each action word means one thing under every noun:
`status` reports, on the factory at the top level and on a repository's
standing under `hub`. The definition builds it from the factory's
repository, to which the command moves before this feature is built (The
seams, 8), as a self-contained file that needs nothing of the Nix store.
So it is there before the factory is entered and after the store is gone.

**Where it sits.** Where the person has no `weforge`, the install places it
at `/usr/local/bin/weforge`, the administrator's. Where they have one, the
install updates that file where it is, and it stays the person's. No second
program of the name is placed, so nothing depends on the order of the
person's search path. A command in the person's home is the person's to
write and no worker's, and nothing an administrator's act runs is taken
from it: those acts run the installer program from a store path the
receipt lists.

**The factory's verbs** are thin. Each finds the receipt and runs the
installed factory's own program for the verb, crossing into the factory's
account on a new key and running as the person on their own identity.
Where there is no receipt they say that no factory is installed, and
`status` names `weforge hub status` in the same line, for a person who
meant a repository's standing (Answered from silence, 17).

- `start` brings the factory up, and `stop` ends everything of the
  factory's that runs: the supervisor, every city's sessions and stores,
  and on a new key the node. On a new key `stop` ends every program of the
  account, its own service manager among them, and none starts again, at
  boot either, until `start`. After `stop` nothing is spent. The person's
  own node is never stopped.
- `run <a command of the factory's>` runs it in the factory, and `shell`
  opens a shell there. The first run's one command is built on these.
- `upgrade` and `upgrade --rollback` are below.
- `status` reports whether the factory runs, the receipt's list against what
  the machine holds, and what the workers can reach: on a new key the
  account's rights, and on the person's own identity whether the node runs,
  whether the factory can sign, and any rule that lets the workers become
  administrator.
- `uninstall` is below. The end of an uninstall, after the store is gone,
  is the command's own.

It carries the signers, for the upgrade.

**The Hub's verbs** are `weforge hub add`, which is the present `init`,
`weforge hub remove`, `weforge hub status` and `weforge hub tools`. They
do what the present command's verbs do, and the move gives them these
names and carries the old ones (The seams, 8). A top-level `init` is the
first run's to design, with what `hub add` does on a machine whose
factory is on a new key (The seams, 2). This feature neither changes nor
proves the Hub's verbs beyond their answering as before.

**The command and the release in use.** The factory's profile says which
fetched release runs, and the factory itself moves it: the definition's
upgrade switches it, at once or later when a build in flight has ended. On
a new key a worker can move it too, since it is in the account's home. So
the administrator's side reads where the profile points as a fact, runs
nothing through it, and follows it in one direction only. The receipt names
the release in use and, while an upgrade waits, the one pending, and only
`weforge upgrade`, as administrator, writes either. When `upgrade` finds
the profile at the pending release, it names that release as in use and
replaces the command, where it sits, with that release's copy. A rollback
is made by `weforge upgrade --rollback` as administrator, which writes the
receipt itself. Where the profile points anywhere else, an older release
the receipt lists included, nothing is taken from there and `status`
says so. The command is therefore never replaced by an older copy at a worker's
doing, and no verb asks for administrator rights that did not before.

### The person's key and the node

**On a new key.** The key is made at the install, in the factory's account,
by the factory's own Radicle tools. Its alias is the person's login name,
which they can change, since the identity is theirs and not the factory's.
The install's closing words give the identity. The Dolt and git identities
in the account name the factory, since they mark which program wrote and
are not the person's identity on a forge.

The node runs from a unit the definition gains,
`weforge-factory-radicle.service`, which the installer links, enables and
starts in the account. The definition ships the unit and enables it nowhere
by itself, so it stays forge-neutral. The node keeps everything of its own
in the account's home. It listens only on the machine's own address, at a
port that is not Radicle's usual one, and takes no setting, key or socket of
the person's. It therefore runs the same whether the person has a node of
their own or not. The port is in the receipt, where the first run reads it.
How a node of the person's own and the factory's node meet is the first
run's.

**On the person's own identity.** No key is made and no node's unit is
installed. The factory uses the person's Radicle profile and their running
node as they are, with the factory's own Radicle tools. Once the factory is
fetched and before anything is placed in the person's account, the install
confirms that those tools work with the node the person runs, and undoes
itself where they do not. Where the node is not running there is nothing to
confirm, and `weforge status` confirms it later.

### The uninstall

The person types `weforge uninstall`. One rule fixes its order: nothing of
the person's is put at risk before it is safe, and nothing is removed before
the person's key and work are in their hands.

**On a new key:**

1. **It shows what it will do.** What it will remove, each thing in a line;
   what it will leave, which is the person's key, their node's state and
   their work in one directory in their home, and the system's own records;
   how much room that directory needs; and that work in flight will stop.
   It asks once.
2. **It stops the factory**, as `stop` does, and then checks that no program
   of the account's runs, its service manager included. Nothing writes in
   the account's home from here, and nothing a worker left there to start
   later can start. The account is whole and can be started again.
3. **The handover.** It is packed inside the install's directory, by acts
   made as the account, and nothing in it is in a form that runs when it is
   opened. Three rules hold throughout. No repository's own directory of
   git's is copied, wherever the repository is found, inside a city's
   directory and among the bridge's hubs too. A repository is read only as
   git reads one that someone else wrote: its refs are fetched into a fresh
   repository, and no command is run that reads its working files through
   its configuration. And only plain files and directories are taken; a
   link is kept as a link and never followed, and anything else is left
   and named. Into the handover go:
   - the key, from the administrator's own copy, with a line that says
     whether the account's copy still matched it;
   - the Radicle home, made anew around that key: the repositories the
     node holds, each from every ref the node has, the list of what the
     node follows, and settings written afresh, so that the person's own
     Radicle tools take it up and nothing a worker wrote is taken on
     trust;
   - every city's directory, with its records, as one archive each;
   - for every repository found in the account's home, its refs as one
     file that git reads, and its working files as an archive, which keeps
     what was uncommitted and what git did not yet track. A repository
     with no commit has no such file, and the page says so;
   - every other place the account contract marks as the person's to keep,
     the liaison's notebooks and the bridge's hubs among them;
   - a page in plain words that says what each thing is and how to take it
     up, that the workers wrote it, and that the key rested without a
     passphrase, with the command that gives it one.

   A list of every file's hash is taken as it is packed. The uninstall
   checks again that no program of the account's runs, and moves the
   handover into the person's home as
   `weforge-factory-kept-<date and time>`, the person's own and closed to
   others. There it is checked: every file against the list, every
   repository by checking every object in it and comparing its refs with
   the source's, and the key against the identity the receipt holds. The
   receipt records the directory's place and its state, so that a second
   run neither repeats nor overwrites it. If the handover or its check
   fails, the uninstall stops and says what failed, and the account is
   whole and can be started again.
4. **It removes**, marking each in the receipt: the account's lingering,
   after which it ends any session of the account's that remains and waits
   until none does, since an account in use cannot be removed; whatever
   the account owns in the system's temporary directories; the
   account, with its home and its memberships; the factory's roots; the
   factory's packages the receipt names, together, each only if nothing
   else on the machine now uses it, and it says which it left for that
   reason; Nix, where the receipt says the install put it there and
   nothing but the factory's is in it, by the Nix installer's own
   uninstall; the administrator's copy of the key; the command, where the
   install placed it; and last the receipt and its directory. A command
   the person already had stays, at the version the factory brought, and
   its factory's verbs then say that no factory is installed.
5. **It checks** that nothing the receipt listed remains, and prints its
   closing words.

**On the person's own identity** there is no handover, since everything is
already the person's and in their home. The uninstall shows what it will
do and asks once, and stops the factory, and not the person's node. Of the
places of the account contract that the receipt says did not exist before
the install, it moves those the contract marks as the person's to keep
into `weforge-factory-kept-<date and time>`, and removes the rest, the
caches and the upgrade's own state. It removes the profile, the unit's
links, the factory's roots, the packages, Nix and the command by the same
rules, and each directory the install made above a place, where it is now
empty. Then it checks. The person's key, their Radicle profile and node,
their cities and their repositories stay where they are, untouched, and the
closing words name them. A place of the account contract that existed
before the install stays where it is and is named too. The receipt records
the kept directory's place and state here as well.

**Nix that the person has come to use.** Where the install put Nix on the
machine and the uninstall finds in it something that is not the factory's,
a profile or a root of the person's own, it leaves Nix, says what it found,
and names the Nix installer's command that removes it. Removing it would
take the person's own work with it. On the person's own identity a build
that a worker made in the person's home is such a thing.

**Cut short.** An uninstall that is cut short is finished by running it
again; the receipt says where it stood. The last acts remove the store the
installer program lives in, so the command, which needs nothing of the
store, performs them. Where the command is already gone and a receipt
remains, the one line with `--uninstall` finishes.

Every repository goes into the handover, whether or not its work is on a
forge. The factory's own node is the only place some of its work may be,
and the uninstall cannot know what another node holds.

### The upgrade

The person types `weforge upgrade`. It fetches the newest release's
statement and checks it as the install does, and prints its date. Equal to
the release in use, it says so and ends; older, it refuses. The
administrator fetches the new factory from the cache as the install does,
checks it against the statement's hashes, and writes to the receipt the
release, the paths the store did not hold before, the root registered for
it, and that it is pending. Then, in the factory, it runs the definition's
own upgrade with the fetched factory, unchanged: its check in a scratch
copy of each city, its wait for a moment with no build in flight, its
switch, and its rollback.

The command reads what the definition's upgrade did and says it: switched,
or waiting for a build in flight. Where it switched, the pending release
becomes the one in use and the command takes that release's copy of itself
(The command). Where it waits, the Mayor finishes the switch
inside the factory, and `weforge upgrade`, typed again, finds it finished
and takes it up; until then `status` says that a finished switch waits
to be taken up. `weforge upgrade --rollback` runs the definition's rollback
and names the release it returned to as the one in use.

Nothing upgrades the factory but this command, typed by the person. This is
also where the release's signature check, a gate of the factory release, is
met for an install: no factory is fetched or switched to but one a signed
statement names. ADR 0025 has an upgrade verify the signature of the
release's tag; the statement names the revision that tag is on and is
signed by the release's signers, and the record this feature writes says
so (The records).

### What the person is told

The words are part of the design, because trust is what they are for. The
wording itself is the build's and the site's follow-up's; what must be said
is fixed here.

**The prerequisites**, which the site states before the install and the
script checks: a machine with x86-64 Linux and systemd; the person an
administrator of it, through `sudo`; room on the disk; and a network
connection. For an install on a new key, also the person's home closed to
other accounts; for one on the person's own identity, no Gas City home of
the person's own. Virtualization is not among them. The site names the four
systems the release was tested on, and says that on another system with
systemd the installer checks the same things and says that it was not
tested there. It says that a person with a Radicle identity on the machine
will be asked which the factory runs on.

**Beside the choice**, one line for each answer. The factory on your own
identity: it runs as you, in your account and on your node; its agents sign
as you and can use everything your account can. The factory on a new key:
the key is yours, and the factory runs in an account of its own; its agents
can use that key and nothing else of yours.

**Before the one question**: the things the install makes, what it does not
touch, and what the form covers and does not.

**The install's closing words**: what was installed, its version and its
form; the identity the factory signs with; how to stop, start, check and
uninstall; on a new key what the separation covers and does not, and on
the person's own identity that nothing is separated, and any rule found
that lets the workers become administrator; when the factory runs, from
boot or with the person's session, as it is on this machine;
what an idle factory spends, as the proof measured it; and the first run's
command, once that feature exists. Until it exists, the closing words name
only what exists.

**The uninstall's closing words**: what was removed; anything left because
something else uses it, Nix among it; and what remains, which is the
system's own logs of what happened and the backup copies its account tools
keep. On a new key: where the person's key and work are, that they are
theirs to keep or delete, and that the key rested without a passphrase. On
the person's own identity: that their key, node, cities and repositories
are where they were, and where the kept directory is. Where the person had
a `weforge` before the install: that it stays, at the newer version.

**Every refusal**: one sentence that says what was found and what to do.

### The seams

This feature ends where another's work begins in nine places. Each is
stated as what this feature gives and what it expects, so that the other
feature's handover inherits it.

1. **`factory-definition`.** This feature builds on the factory output, its
   unit, the account contract and the upgrade command. It adds to the
   definition: the unit of the factory's Radicle node; the installer
   program; the factory's verbs in the one command, and the command's
   build as a self-contained file; the receipt's form; Nix's own tools
   within the factory's reach, which the definition's upgrade calls by
   name; a way to stop everything of the factory's that runs; and a way
   for the install to give the supervisor a port. The account contract
   changes in these lines: lingering is the install's to
   turn on, on a new key, where the plan has it the person's on a trial;
   the node's unit and its links, and the Radicle home, are added for a new
   key; the Dolt identity is made by the install, and so, on a new key, is a
   git identity that names the factory; how a session finds the
   factory's programs is the command's, and no shell's startup file; and
   each entry gains a mark saying whether it is the person's to keep at an
   uninstall. The definition's non-goal named for this brainstorm,
   isolating a city's sessions from a person's own harness configuration,
   is answered by the account on a new key and stays open on the person's
   own identity.
2. **The first run.** It receives a running, empty factory that signs with
   the person's one identity, and the one command on which to build its
   own verb. It owns: the provider and the harness login, made in the
   factory's account on a new key; on the person's own identity, which
   harness configuration the factory's sessions read; how a node of the
   person's own and the factory's node meet, where a person on a new key
   has both; the first city; the person's repositories on Radicle, which
   their one identity owns; whether and how a person turns on the
   factory's own merge, which a released factory ships off in both forms
   (ADR 0031); and the next step that the install's closing words name.

   It also owns the top-level `init`, which the decision on the command's
   names leaves free for it, and what `weforge hub add` does on a machine
   whose factory is on a new key. Today the Hub's `init`, which becomes
   `hub add`, makes a Radicle identity in the person's own account where
   there is none. On a new key the person's one identity rests in the
   factory's account, whose workers cannot enter the person's home. So
   no verb there makes a second identity unasked (the operator,
   2026-12-05): a project in the person's home is reached with the one
   identity, and `hub add` either does that or says so and names the verb
   that does. Where the first run's `init` takes the name the Hub's had,
   it owes a person who meant the Hub's a line saying where it went. The
   release waits on this, and this feature's proof exercises neither verb
   on a new key.

   It owes the install no second identity and the uninstall no act on a
   repository's delegates: the key stays the person's.
3. **The release.** For each release it makes, signs and publishes the
   statement, with the hash of every path, and the pointer to the newest;
   it names the signers that the script and the installed command carry;
   and its cache holds every path the statement lists. It owns the version,
   the upgrade test from one real release to the next, the check of
   licenses and of the providers' terms for a subscription used unattended,
   the first install from the public address, and the operator's drill.
   This feature fixes what the installer reads and what it refuses, and
   proves itself against a release made for the test.
4. **The site's follow-up** (`site-and-download`). It owns the page, the
   wording of the prerequisites and of the choice, a shorter address if one
   is wanted, and what `/install.sh` installs once the command is one.
   This feature gives it the prerequisites as the installer checks them
   and the statement of what each form covers.
5. **`harness-adapter`**: which harness runs which role. Nothing here
   assumes one.
6. **The next release, with GitHub**: the account beside the factory's that
   holds the App's key. The operator's decisions on the person's key speak
   of Radicle, and this feature says nothing of how the factory signs on
   GitHub.
7. **Checks on the forge, Radicle CI**: a feature of its own, after this
   one. On a light install the forge's checks are absent, which a build's
   gates allow (ADR 0034), and the project's own checks and the review gate
   every change.
8. **The move of the `weforge` command into the factory's repository**, a
   change of its own that ADR 0024 foresees, made before this feature's
   build, which waits on it. It moves the command's source from the Hub's
   repository and leaves the Hub's interface contracts where they are. It
   must not strand the release of the present command that is in flight,
   and a person on the present command keeps a working one throughout. It
   gives the Hub's verbs their names under `hub` and carries the present
   top-level ones: `remove` answers as `hub remove` for a release, and
   `init` as `hub add` until the first run's `init` takes the name, each
   with a line naming the new verb; `status` at the top level is the
   factory's, and until this feature writes it, and wherever no factory
   is installed, it says where the Hub's went. The public service's
   pages that name the present verbs change with the names. It settles
   what the one command is on macOS, where there is no factory and
   the factory's verbs say that the factory is a Linux release. This
   feature then writes the factory's verbs into the command beside the
   installer program, with which they share the receipt's code.
9. **`owner-merge`.** It was designed on two identities, the factory's and
   its owner's, and tells the owner's word from the factory's by who
   signed. No install now has a second identity. How it tells the two
   apart under one identity is that feature's to redesign (ADR 0034), and
   is a known consequence of the operator's decision of 2026-12-05, not
   the install's to settle. Until it is redesigned the factory reads a
   proposal's state and not its owner's word, as `owner-merge` already
   has it where the two identities are one.

### The records

- **weforge-commons**, one record, Proposed. It amends ADR 0019 again, as
  ADR 0033 foresees, and ADR 0033 and ADR 0025 with it. It records: on
  Radicle the factory signs with a key that is the person's, one they
  brought or one the install made for them, which takes the place of ADR
  0033's node identity of the factory's own, and is the person's one
  identity; on a new key the factory runs in an account of its own, which
  the install makes and the uninstall removes, and on the person's own
  identity it runs as them; a key is
  never destroyed, and the uninstall hands back one the install made; the
  uninstall removes what the installer made and nothing it found; Nix is
  installed where absent and removed only where the install put it and
  nothing else has come to live in it; the release is a Linux release; the
  install leaves no administrator's rule; on a new key it is refused where
  the person's home is open; and an upgrade verifies the release's signed
  statement, which names the revision, where ADR 0025 has the tag's
  signature. Each entry carries the operator's reason and date, or is
  marked as the liaison's reading until the operator has read Answered
  from silence. It notes for ADR 0034 and `owner-merge` that no install has
  a second identity, so the factory's identity and its owner's are one in
  both forms, by the operator's decision of 2026-12-05.
- **weforge-method**, one record in the pack's series, for the mechanism: a
  short script and then a program of the definition; the receipt as the
  uninstall's only list; trust taken from the signed statement and its
  hashes, and never from an address or a cache; and nothing a worker wrote
  run by the administrator or the person.

### The proof

The proof serves the definition's rule that the documents claim nothing no
run has shown. The list of systems the site states is the list the second
layer runs on.

**Layer 1: the tests at every merge**, in `nix flake check`. Of the
program: the receipt is written before each act and read back after a cut;
the handover takes no repository's own directory, follows no link, and
hands back the administrator's copy of the key. The program reaches the
machine through one narrow interface, so these tests run against a stand-in
for the machine and need no administrator. Of the script, which is shell:
each refusal of the script's checks changes nothing; a
system the release does not name is told so, and NixOS is refused with the
machine module named; the form is asked only where an identity is found, is
never defaulted, and is refused without `--identity` where there is no
terminal; a statement with a bad signature, one signed in another
namespace, one older than the script or than the release in use, an
installer or a path whose hash differs, a path the statement does not
list, and a script cut short are each refused; and the administrator's
part installs the version the person was shown and no other. Of the
command: its factory's verbs say that no factory is installed where there
is no receipt; they carry nothing of the person's environment across;
they follow the profile to the pending release and to no other; `status`
with no receipt names `weforge hub status`; and the Hub's verbs under
`hub` answer as they did before the factory's were added.

**Layer 2: the machine proof.** For each of the four systems the release
names, a clean machine as its distribution publishes it, run under the
builder's virtualization, with no network at all. The test gives the
machine a release made for it, as files: the script, a statement signed
with a test's key, Nix's installer, and a cache of the factory as built from
the commit under test. The script's variable for another releases address
points at them. On each system:

- **On a new key, from clean, with no Nix.** A record of the machine is
  taken: its accounts and groups; its files outside the temporary and log
  directories, with their owners, modes and hashes; its enabled services;
  and whether it has Nix. Comparing such a record before and after an act
  is how a change to a machine is shown whole (library record, 13).
  Install. The install's own checks pass. A scratch city made by the
  definition's steps comes up under the installed factory's supervisor and
  passes the doctor. The machine is restarted, and the factory and its node
  are up with nobody logged in. `stop` leaves no program of the account's
  running, and after a restart none has started. Uninstall. The record
  taken again equals the first, but for the system's own records that the
  seventh reading names and the directory of the person's key and work.
- **On the person's own identity.** With a Radicle profile and a node made
  for the test, and a `~/.dolt` put there before the install, the install
  asks, and the answer is given. No account is made, and the person's
  lingering is as it was. The scratch city comes up, and the factory signs
  with the person's key, once with a key that has no passphrase and once
  with one unlocked for the person's session; with the key locked, `status`
  says the factory cannot sign. Where the person's account takes
  administrator's rights without a password, the install names the rule
  and goes on, and a password the system still remembers does not make it
  say so. `stop` leaves the person's node running.
  After a restart the factory is down until the person logs in. The
  upgrade, the rollback and an install and an uninstall cut short are run
  on this form too. Uninstall. The `~/.dolt` is untouched, and the record
  equals the first but for the kept directory and what the person's node
  gained while the factory worked. With a `~/.gc` put there first, a node
  that is stopped, and a node the factory's tools do not work with, the
  install on this form refuses, goes on and says so, and undoes itself, in
  that order.
- **On a new key beside an identity of the person's own.** With the same
  profile and node, and the other answer given, the factory's node and the
  person's run side by side.
- **What of the person's Radicle is compared, in both of these.** A running
  node writes to its own databases without anyone's act, so the node is
  not compared byte for byte. The person's key and the settings of their
  profile are, across the install and across the uninstall. The node is
  compared by what can be held: its identity, its settings, and the refs
  of its repositories as the person left them, none of which the install
  or the uninstall may change. What the factory's own work added to the
  node on the person's own identity is the work, and is expected.
- **With Nix already there**, once as that system's own package where it has
  one and once as the Nix project's installer leaves it. After install and
  uninstall, that Nix, its settings and every package and root it held are
  as they were, and no root of the factory's is left in it. A package of
  the factory's that something else on the machine has come to use is left
  and named. After an install that put Nix there, and a profile of the
  person's own added to it, the uninstall leaves Nix and says so.
- **Each refusal**: an open home, by its permissions, by its group and by an
  access list; an account of the factory's name that no install made; a Nix
  too old, without a daemon, or one that would trust the account; a person
  who is no administrator; a second install; too little room; no terminal
  without `--yes`, and without `--identity` where an identity is found.
  Each leaves the record unchanged.
- **Beside a Gas City of the person's own**, running in the person's
  account: the install on a new key comes up beside it, on a port of its
  own, and the person's Gas City and its home are as they were after the
  install and after the uninstall.
- **The chain of trust**, against the test's server: a path in the cache
  whose contents differ from the statement's hash, though the cache signed
  it, is refused before anything of it runs; a path the cache says the
  factory refers to, which the statement does not list, never reaches the
  store; and each case of Layer 1's is refused on the real machine.
- **Cut short.** The install is killed after each of its acts in turn; the
  one line run again finishes, and in a separate run the one line with
  `--uninstall` leaves the record as it was. Nix's own installer is killed
  at each of its acts likewise, as far as the plan's trial showed a second
  run can finish. An install killed after the key is made hands the key
  back. The uninstall is killed after each of its acts in turn, and a
  second run finishes, by the command or, where the command is gone, by
  the one line.
- **The handover.** With a city that holds records and is itself a
  repository, a clone that holds a commit on no forge, a worktree with
  changes uncommitted and files untracked, a repository with no commit, a
  repository that only the node holds, with a patch on it, a hub of the
  bridge's, and a liaison's notebook, the uninstall leaves all of them in
  the person's directory, checked, and each is taken up from there: the
  commits and the working files are read back, and a node started on the
  handed-back Radicle home has the same identity and serves the same
  repositories. A link planted in a city that points outside the account's
  home, a named pipe, a hook and a setting planted in a repository, and a
  unit planted in the account to start later are neither followed nor run,
  and nothing of git's own from the account reaches the person's
  directory. With the handover made to fail, the account is whole
  afterwards. A second uninstall on the same day overwrites nothing.
- **The key.** The identity the install's closing words gave is the
  identity of the handed-back key, and a repository of which it was a
  delegate still lists it. With the account's copy of the key overwritten
  before the uninstall, the key handed back is still the one the install
  made, and the page says the two differed.
- **The upgrade**, from the test's first release to its second, and the
  rollback; an upgrade that waits for a build in flight and is finished
  inside the factory, after which `weforge upgrade` takes it up and the
  command and the receipt name the new release; a fetched release that
  survives a collection of the store while it waits; and an uninstall
  after an upgrade, which leaves the record as it was.
- **The boundary, on a new key.** Acting as the account: the person's home
  cannot be entered; no administrator's right is held; Nix refuses the
  account what it refuses an account it does not trust; nothing of the
  person's environment arrives, under the system's own settings; and after
  `run` and `shell` end, nothing in the account can read or write the
  person's terminal. With the account's profile pointed at a program a
  worker made, and then at an older release the receipt lists, `status`,
  `upgrade` and `uninstall` run nothing of the first and the command is
  not replaced by the second's copy.
- **Where the person already has the command.** With the present
  `weforge` installed first, by its own release's installer, the install
  updates that file where it is and places no other. The Hub's verbs
  answer under `hub` as before, and what the present command keeps in the
  person's home is unchanged. After the uninstall the file is still
  there, at the version the factory brought, its factory's verbs say that
  no factory is installed, and the record equals the first but for that
  file. With no `weforge` on the machine, the install places the command
  and the uninstall removes it.

These are named outputs of the flake, one for each system, outside `nix
flake check`, since each takes long and needs virtualization. The Mayor runs
them when the build ends, and the release runs them as a gate of every
release.

**Layer 3: two runs that need a harness login**, which no clean machine
holds. Both are made by a hand, where a login exists, and the plan says
where.

In the first, the Mayor of a city answers, on a factory that this installer
installed. A city on a factory that came by another road would show that
the definition works, which `factory-definition` shows already, and nothing
of the install. So this run is made on a machine of a system on the
release's list, to which a login is brought.

In the second, a city with a Mayor and nothing in flight is left for a full
day, so that every periodic check has run, and what it spent in tokens is
read from the provider's own meter. That figure depends on the city's checks
and not on the road the factory came by, so a scratch city of the definition
on WeForge's own machine serves. The figure is written in the evidence, goes
into the closing words and to the site's follow-up, and goes to the liaison,
whatever it is, before the claim about it is called shown.
The liaison's fourth reading rests on the person never being surprised by
what the factory spends while they are not looking; a figure that is
material returns that reading to the liaison and is not settled in the
build.

**Not this feature's**: the release's proof, which is the operator's own run
from the public site on a clean machine.

The evidence of layers 2 and 3 is published with the build's, as the pack
publishes evidence.

## Library

The need: which design choices make an installer that takes administrator
rights trustworthy and exactly reversible, and make a dedicated account a
real boundary between unattended agents and the person who owns the machine,
answered as options with their conditions, to settle the mechanism before an
approach was chosen.

The reference library was read, by a delegated reading at the depth of a
decision. The record holds the passages cited, at
`pentaxis93-library: citations/weforge-method/2026-12-04-light-install-design.md`.
Where this design's judgment rests on a passage, the text says so by the
passage's number in the record, and the judgment is the design's own.

The library held nothing adequate on four points, and the record lists the
terms searched for each: the risk of piping a fetched script to a shell and
its remedies; what an installer should print and ask of a person who is no
expert; keeping a journal of an install so that an interrupted one recovers;
and how strong an account's separation is against an agent that has been
steered. What this design says on those is its own.

The record lists two corrections to the catalogue.

## Parts

One or more for each repository. The plan settles their order and their
number.

- **weforge-method**: the receipt and the installer program, with its
  tests; the definition's additions and the account contract's changed
  lines (The seams, 1); the script and its generation; the factory's verbs
  in the one command; the upgrade; the proof's harness and its runs; the
  README's and the delivery document's account of installing, which
  replace the steps by hand for an adopter; and the pack's record.
- **weforge-infra**: the seed's guest serves `/releases/weforge-factory/`
  from the directory it serves releases from, and the release publishing
  procedure names it.
- **weforge-commons**: the record that amends ADRs 0019, 0033 and 0025.

## Completion

The feature is complete when:

- on every system of the release's list, layer 2's runs pass from the commit
  that merges, and their evidence is published;
- layer 3's two runs are made and recorded, and the liaison has the figure;
- the seed's guest serves `/releases/weforge-factory/`, shown by a file
  published there by weforge-infra's procedure and fetched from the public
  address. The first install from that address is the release's, since no
  release exists before it;
- the README and the delivery document describe the install, the uninstall
  and the upgrade as the runs showed them, and claim no system the runs did
  not cover;
- the two records are written, and each reading in the weforge-commons
  record is either confirmed by the operator or still marked as a reading.

## Left to the Mayor

- **Checks on the forge** are opened as a feature of their own, after this
  one, by the operator's decision of 2026-12-04.
- **The first run's handover** takes the list under The seams. The liaison
  writes it.
- **`owner-merge`'s redesign for one identity** is opened as work of that
  feature's own (The seams, 9).
- **The release's and the site's follow-up's handovers** take theirs.
- **`factory-definition`'s open plan** gains the definition's additions and
  the account contract's changed lines, or this feature's parts carry them,
  as the plan settles with the part that is in flight.
- **The finding on Dolt's home** closes when this spec merges. **The
  release's task on a stranger's Radicle identity** is met by the install,
  which gives a person with none their one identity. **The finding that a
  delegate's removal takes the node's own acceptance** no longer bears on
  the uninstall, and passes to whichever feature removes a delegate.
- **The move of the `weforge` command** into the factory's repository is
  opened as a feature of its own, before this feature's build (The seams,
  8).
- **The dependency of the build**: the move of the command; and the part
  of `factory-definition` that lets the definition install into an
  account, which is named at the plan.

## Left to the plan

- **The home's place on a system with SELinux enforcing.** The spec places
  it at `/var/lib/weforge-factory/home`. A trial on such a system confirms
  that an account's services run from a home there, or moves the home and
  records why; a rule the trial needs is a kind of the receipt's.
- **By which of the system's tools the crossing is made on each system**,
  so that it sets the account's own runtime directory and gives the account
  no handle on the person's terminal, shown by a trial on each of the four.
- **How `stop` ends the cities' sessions and stores**, which the
  definition's unit leaves running by design.
- **The node's port**, and how the installer finds it free.
- **How "an administrator who may act as another account" is tested** on
  each system before anything changes; and how the script learns, on the
  person's own identity, that an account takes administrator's rights
  without a password, by a check that a remembered password does not
  satisfy.
- **Whether the Nix project's installer fetches anything further when it
  runs.** Where it does, the statement names it and the script hands it
  over. **And what that installer leaves when it is cut at each of its
  acts**, by a trial, with what a second run can then finish.
- **The supervisor's port**: how the install finds the usual one held and
  gives the factory's supervisor another.
- **The form of the handed-back Radicle home**, shown by a node started on
  it; and the form of a worktree's uncommitted state.
- **How large a handover is allowed to be** before the uninstall says how
  much room it needs and stops for want of it.
- **On the person's own identity: how the factory's sessions reach the
  person's unlocked key**, with no passphrase stored and no copy made; and
  which versions of a person's node the factory's Radicle tools work with.
- **Where layer 3's runs are made.**
- **The clean machines of layer 2**: where each distribution's image comes
  from, how it is pinned, and how it is refreshed at a release.

## Inputs

- weforge-commons ADRs 0015, 0017, 0018 and 0019 (accepted); 0025, 0029,
  0031, 0033 and 0034 (proposed).
- weforge-commons, `docs/superpowers/specs/2026-11-13-factory-definition-design.md`:
  its non-goals and anti-goals, what the definition holds, the flake, the
  account contract, the names other features rely on, and Left to the Mayor.
- weforge-method, `docs/superpowers/plans/2026-11-13-factory-definition.md`:
  the installed factory, the wrappers, the unit, the account contract, the
  upgrade, the README's steps by hand, and Left to the Mayor.
- weforge-method, `docs/superpowers/specs/2026-11-17-owner-merge-design.md`
  and `docs/superpowers/builds/owner-merge-plan/trial.md`, which commit
  9f68e8a7 still holds: who can merge, the
  owner's identities, and the trial's facts on delegates.
- The present `weforge` command, in the Hub's repository: its install
  script, `release/install.sh`, and its verbs.
- The Nix project's installer's README, and Determinate Systems' installer's
  README, read on 2026-12-04.
- The operator's decisions of 2026-11-18, 2026-11-20 and 2026-12-04, on the
  factory release's epic in the city's scope.
- The liaison's answers of 2026-12-04 and 2026-12-05, on the brainstorm's
  phase bead.
- The outside reviews of 2026-12-04, of this spec before its rework, and
  of 2026-12-05, of the reworked text, with their triage on the
  brainstorm's phase bead.
- weforge-commons ADR 0031, for what a released factory merges.
