# The light install: one command installs WeForge's factory in an account of its own, and one command removes it

Date: 2026-12-04. Status: draft. One matter is being reworked with the
operator (Being reworked with the operator); an outside review has been made
and its triage is held until that matter is settled; the liaison's approval
as the operator's envoy follows both. Designed in an envoy brainstorm: the liaison sat in the
operator's chair and answered where the operator's decisions and principles
answer, and each answer is recorded on the brainstorm's phase bead as the
liaison's.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `light-install`. It follows `factory-definition`, which supplies what
it installs, and it is the factory's front door on the factory release's
route. Its build waits for the part of `factory-definition` that makes the
factory output, its unit, the account contract and the upgrade command.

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

This feature is that automation, with one thing the manual steps do not
have. The factory's workers run unattended, and agents can be steered by
what they read. A public release cannot hand such workers every key on a
person's machine. So the factory is installed in an account of its own,
which the installer makes beside the person's and the uninstall removes. The
person holds the whole of the factory, and the factory holds nothing of the
person's that they did not hand it.

The quality this feature is judged by is trust. A stranger grants it
administrator rights on their own machine. In return it tells them before
it acts what it will do, does that and nothing else, and can prove
afterwards that the machine is as it was.

## Terms

- **The person**: whoever runs the install on their own machine, and for
  whom the factory is installed. The install is made for one person, whom
  its receipt names.
- **The factory's account**: the system account `weforge-factory`, which the
  install makes and in which every part of the factory runs.
- **The script**: the short shell script the site's one line fetches and
  runs.
- **The installer program**: a program of the definition, shipped inside the
  factory, that makes and removes everything after Nix is on the machine.
- **The person's command**: the one command the install puts in the person's
  reach, through which they start, stop, upgrade, enter and uninstall the
  factory. It is `weforge`.
- **The receipt**: the install's own list of what it made on the machine. The
  uninstall removes that list and nothing else.
- **The statement**: a signed file that the release publishes for each
  release, which names everything the script fetches and the keys and hashes
  to check it by.
- **The account contract**: the definition's manifest of what an install
  places in an account outside the Nix store (`factory-definition`).
- **The handover**: the uninstall's act of putting the person's work, which
  came to exist in the factory's account, into the person's own home before
  the account is removed.

## The operator's decisions this feature carries

Each is recorded, with its date, on the factory release's epic or in
weforge-commons.

| Decision | Reason | Source |
| --- | --- | --- |
| The factory is a light install for the person, and what it delivers is theirs. | A first trial of a new package should be low friction: an install with an easy uninstall and no virtual machine. | ADR 0019, 2026-11-11 |
| On every forge the factory signs as itself, with an identity of its own, never with the person's keys or login. | One principle on every forge, and the owner's credentials kept from the factory's workers. | 2026-11-18; ADR 0033 |
| The factory runs in an account of its own, which the installer makes beside the person's and the uninstall removes. | It keeps the person's credentials out of the workers' reach on the machine as well as on the forges; agents can be steered by what they read, and the release's quality is trust. | 2026-12-04 |
| The release ships no passwordless sudo, and the factory's workers hold only what the factory needs. | The release is proven on WeForge's own machine, and its workers hold no root there or in the product. | 2026-11-18 |
| Release 1 is a Linux release; macOS is not a platform of it. | The operator has no Mac, so a macOS install could be neither tested nor supported by the one who runs the release's drill. | 2026-12-04 |
| Where the factory requires Nix and the machine lacks it, the installer installs it. The uninstall removes Nix only where the installer put it there. | The one command provides what the factory requires; the uninstall leaves the machine as it was. | 2026-12-04 |
| The uninstall removes what the installer made and nothing it found, and never touches the person's own work: their repositories, their cities' records, their keys. | It leaves the machine as it was, and what the factory delivers is theirs. | 2026-12-04 |
| One command installs and one command uninstalls. A stranger succeeds from the public site alone, and the site states the prerequisites before the install begins. | The release's drill is run from the public site only, on a clean machine, and counts every reach for developer knowledge. | The release's drill |
| Release 1 is Radicle-only. The definition and its city template stay forge-neutral. | The Radicle path works end to end and the city proves it every day; GitHub support is the next release's. | 2026-11-20; ADR 0034. 2026-11-13 |
| Release 1's install supports, and the site names, the current long-term Ubuntu, the current stable Debian, the current Fedora and Arch, each proven by a machine test that installs and uninstalls it. On any other system with systemd the installer checks its needs before changing anything; where they are met it goes on and says the system was not tested, and where they are not it stops, having changed nothing. NixOS is pointed to the definition's machine module. | These cover the families the release's audience uses, Fedora adds SELinux, and Arch is the operator's own family; every public claim has a run behind it. | 2026-12-04 |
| Release 1's install needs no KVM and installs no Radicle CI. Checks on the forge are a feature of their own, after this one. | The install runs on any laptop, desktop or rented machine and adds nothing to the definition. CI installed by a light install would run on the person's own machine inside the same factory: it would isolate the runs and make no independent check, while the project's own checks and the review still gate every change (ADR 0034). | 2026-12-04 |
| The person types `weforge`: one name for the whole factory, its first run, start, stop, upgrade and uninstall. The present `weforge` command keeps working until a change folds it in before Release 1; its `init` is a Hub act. | One name for one thing, and the name the record already points to (ADR 0024). | 2026-12-04 |
| A released factory upgrades at its owner's command and at no other time, to a release whose signature is verified. | No schedule in the product changes the factory. | ADR 0025 |

That Nix is required is a fact of the design and no decision: the factory is
a Nix flake installed as a Nix profile of its own (ADR 0025).

## Answered from silence

The liaison gave these answers where no decision or principle of the
operator's covers the point. The operator reads this section. Each is the
liaison's reading until the operator has read it.

1. **The proof shows a city coming up without the install making one.** The
   operator's record has a line for this feature's proof, that a city with a
   Mayor comes up from nothing, with no author named. It is read as met by
   the proof making a scratch city by the definition's own steps on an
   installed factory. Reason: the release's route gives the person's first
   city to the first run, and the proof only has to show that the installed
   factory runs one.
2. **The person's own Radicle identity is the first run's.** The factory's
   own identity is the install's. A stranger with no Radicle identity must
   still get one or be told plainly how, and that need is named here as the
   first run's, so that its handover inherits it. Reason: the first run is
   where the person's own repository on Radicle is met.
3. **The directory the uninstall leaves in the person's home does not break
   "the machine as it was".** Reason: the operator gave that rule together
   with "what the factory delivers is theirs", so what is left is the
   person's own work handed back and nothing of the factory's. The person
   deletes it if they want nothing kept.
4. **The factory runs from boot, and not only when the person has started
   it.** Reason: the trial's stated purpose is low friction, and a factory
   that is down after every reboot until someone remembers to start it is
   friction. The person's control is the stop in their command, together
   with a true statement of what an idle factory costs.
5. **On a machine whose home is open to other accounts, the one command
   becomes two:** close the home, then install again. Reason: the reason for
   the factory's own account has to be true wherever the factory is
   installed, and an act on the person's own home is theirs to make
   knowingly. "One command installs" yields here.
6. **Where the factory is a delegate of a person's repository, the uninstall
   finishes only once the person has accepted the factory's removal with
   their own key, and it never leaves a factory key behind.** Reason: a key
   that still holds a delegate's power is a credential of the factory's
   outliving it, which the reason for the factory's own account rules out.
   "One command uninstalls" yields here.
7. **After an uninstall the machine still holds the system's own logs of
   what happened and the backup copies its account tools keep, and the
   closing words say so.** Reason: those are records the system keeps of
   itself, and removing them would mean editing what the installer found.
   "As it was" is read as true of everything the factory made.

## Being reworked with the operator

The factory's own Radicle identity is being reworked with the operator: who
owns it, whether a person may bring an existing one at the install, and
whether the uninstall hands it back rather than destroying it. That reaches
the liaison's sixth reading above and, in the design, the making of the key
at the install, the factory's own key under The boundary, The factory's
identities and its node, and the uninstall's steps for the factory's
delegations and for the handover. Those places stand as they were designed
before the rework and change with its outcome. Nothing else waits.

## Goals

- One line, pasted from the site by a person who is an administrator of
  their own Linux machine, installs the working factory in an account of its
  own.
- One command removes it and leaves the machine as it was, with the person's
  work handed to them.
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
  the first city, the person's own Radicle identity and their repository
  (The seams).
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
- A file written in the person's home by the install, a line added to their
  shell's startup files, or a change to their own harness configuration.
- A change to a Nix that was on the machine, to its settings or to anything
  in its store that the install did not add.
- A removal of anything the receipt does not list.
- An account removed before the person's work is out of it and checked.
- A factory key destroyed while it is still a delegate of a repository.
- Anything of the person's environment carried into the factory's account: a
  variable, a token, a key agent, a working directory.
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
- **An account that nobody logs into runs services only where lingering is
  on for it.**
- **The site** is weforge.build, served from the seed's guest, which
  weforge-infra declares. Files reach the directory it serves releases from
  by weforge-infra's release publishing procedure. `/install.sh` and
  `/releases/weforge/` are taken by the present `weforge` command, which
  keeps serving people today.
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
  daemon.** Arch's does.
- **A change to a Radicle repository's delegates needs the acceptance of the
  delegate being removed.** `owner-merge`'s plan trial measured it: with the
  factory's node and one owner device as delegates and a threshold of one,
  a revision signed by the owner alone did not reach a quorum until the
  factory's node accepted it.
- **The person's own Radicle node often runs on the same machine.** The
  present `weforge` command's first use starts one.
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
undo by itself; and no install is possible until the release's cache exists.

**A short script, then a self-contained installer fetched before Nix**, as
the present `weforge` command is released. Everything, the Nix step too,
would be one tested program. Declined: it is a second road and a second
thing for every release to build, sign, publish and keep in step with the
factory; one install would have two chains of trust; and the uninstaller
would have to be kept as a copy outside the store.

## Design

### What the install leaves on the machine

After an install the machine holds five things it did not hold before. The
receipt lists these and nothing else, each act by itself.

1. **Nix**, only where it was absent, installed by the Nix project's own
   installer, which is told to leave every shell's startup files alone. The
   factory needs no shell of the person's to know Nix.
2. **One directory, `/var/lib/weforge-factory`**, the administrator's. It
   holds the receipt and, inside it, the home of the factory's account,
   closed to every other account. The account is a system account: it has no
   password, nobody logs into it, and it is on no login screen. Lingering is
   on for it, so its services run without a login. Where the machine's Nix
   admits only a group to its daemon, the account is in that group.
3. **In that home, the account contract**, applied as the definition's
   machine module applies it: the factory's profile, and its unit linked and
   enabled. Beside it is what is the factory's own in an account of its own:
   its Dolt identity, its git identity, its Radicle key and its node. Gas
   City's home and Dolt's home stay where each keeps it by default, inside
   that home. The question `factory-definition` left open, whether they are
   moved so that an uninstall removes one directory, is answered by the
   account: the whole home is the installer's, and it goes with the account.
4. **The factory's packages in the Nix store**: those the install fetched,
   listed by name in the receipt. A Nix that was already there loses exactly
   them at the uninstall, and nothing it had.
5. **The person's command**, the administrator's, at
   `/usr/local/bin/weforge`.

It leaves nothing else: no file in the person's home, no line in their
shell's startup files, no administrator's rule, no change to a Nix it found
or to that Nix's settings.

### The names other features rely on

The first run, the release and the site's follow-up are built against these.

| Thing | Name |
| --- | --- |
| The factory's account, and its group | `weforge-factory` |
| The install's directory | `/var/lib/weforge-factory` |
| The receipt | `/var/lib/weforge-factory/receipt.toml` |
| The account's home | `/var/lib/weforge-factory/home` |
| The person's command | `/usr/local/bin/weforge` |
| The command's verbs | `start`, `stop`, `status`, `run`, `shell`, `upgrade` with `--rollback`, `check`, `uninstall` |
| The installer program | `libexec/weforge-install` in the factory, on no session's path |
| The unit of the factory's Radicle node | `weforge-factory-radicle.service`, a user unit |
| The script's address | `https://weforge.build/releases/weforge-factory/install.sh` |
| The pointer to the newest release | `https://weforge.build/releases/weforge-factory/latest` |
| A release's statement and its signature | `https://weforge.build/releases/weforge-factory/<version>/statement.toml` and `statement.toml.sig` |
| The flag that answers the one question with yes | `--yes` |
| The directory of the person's work after an uninstall | `weforge-factory-kept-<date>` in the person's home |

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
with an OpenSSH signature beside it in the form the present releases use. It
holds:

- the version and the revision it was built from;
- the factory's store path for x86-64 Linux, and its size;
- the cache's address and the cache's public key;
- the oldest version of Nix the factory installs under;
- the Nix installer's version, its address and its SHA-256.

The script reads the pointer to the newest release, fetches that release's
statement and signature, and verifies the signature. It refuses a statement
whose version is older than the version a receipt on the machine names. The
installed person's command carries the same signers and does the same at an
upgrade.

**The script is generated.** The flake builds it from one source with the
signers as an input, so the product's script carries the release's signers
and the proof's script carries a test's key. An environment variable names
another releases address, as the present script has one; it changes where
signed files are fetched from and nothing about what is accepted.

**The script's own care.** It sets its own `PATH` and makes its temporary
directory with `mktemp`, since it will run as administrator and a planted
program or a predictable file name is how such a script is turned (library
record, 12 and 14).

### The install, step by step

The person pastes the one line as themselves, not as administrator. The
order is the one that suits an act that cannot be taken lightly: check, show
the plan, act, check again (library record, 11).

**Before anything changes**, the script, as the person:

1. **Checks the machine.** x86-64 Linux; systemd as its init; the person can
   act as administrator, and as another account; the tools the script itself
   calls, `curl` and `ssh-keygen` among them; room on the disk for the
   factory's stated size; no account named `weforge-factory` that an install
   did not make; the person's home closed to other accounts (below); and,
   where Nix is present, that it runs a daemon and is at least the version
   the statement names. A Nix without a daemon belongs to one account and
   serves no other, and a Nix that was found is never changed. A check
   that fails stops the install with one sentence that says what was found
   and what to do. Nothing has changed.

   The systems the release names are the current long-term Ubuntu, the
   current stable Debian, the current Fedora and Arch. On any other system
   with systemd the script makes the same checks; where they pass it goes
   on, and what it shows the person in step 3 says that the release was not
   tested on this system. On NixOS it stops and names the definition's
   machine module.
2. **Fetches and verifies the statement**, as above.
3. **Shows the person what it will do**: each of the five things in a line;
   Nix's installer named with its version where Nix will be installed; the
   size; what it will not touch; and what the account's separation covers
   and does not. It asks once, at the terminal. With no terminal it stops,
   unless it was started with `--yes`.
4. **Asks for administrator rights once.** From here one administrator's
   process does the rest, and no rule is written to make that possible.

**As administrator**, the script:

5. **Makes the receipt**, with the person's name and the release, before any
   other act. Every act from here is written to the receipt before it is
   made and marked when it is done.
6. **Installs Nix where it is absent.** It fetches the Nix project's
   installer at the version the statement names, checks it against the
   statement's hash, and runs it with the shells' startup files left alone.
7. **Fetches the factory** from the release's cache, by the store path the
   statement names, checked against the cache's key the statement names. The
   administrator fetches, so no setting of a Nix that was found is changed
   and the factory's account needs no standing with Nix. The packages this
   fetch adds are written to the receipt by name before they are fetched.
8. **Hands over** to the installer program inside the factory it fetched.

**As administrator**, the program:

9. **Makes the account** and its home, turns its lingering on, and then,
   acting as the account: sets the factory's profile; links, enables and
   starts the supervisor's unit; gives the account its Dolt and git
   identity; makes the factory's Radicle key; and starts the factory's node
   (The factory's identities and its node).
10. **Places the person's command.**
11. **Checks its own work.** The unit is up and `gc` answers in the account.
    The node is up. The account holds no administrator's right by any road
    and no trusted standing with Nix. Acting as the account, the person's
    home cannot be entered. Then it marks the receipt complete.
12. **Prints its closing words** (What the person is told).

**When a step fails**, the install undoes, in reverse, what the receipt
lists as made, by the same code the uninstall uses, and says what failed in
one sentence. Nothing of the person's exists in the account yet, so there is
no handover. Where the undoing itself is cut short, by a loss of power for
one, the receipt remains, and the next run of the install or of the
uninstall reads it, looks at what is on the machine, and finishes one way or
the other. An install never starts as if the machine were clean when a
receipt exists. The reason is that an act can succeed on the machine and
fail to reach the record, so a second run has to compare the record with
what is there and adopt or remove what it finds (library record, 3).

**The person's home.** The installer checks whether an account other than
the person's could enter their home: whether the home's permissions admit
everyone, or admit a group that has any member but the person. Where one
could, it stops, says what it found and why it matters, gives the one
command that closes the home, and asks the person to run the install again.
It changes nothing of the person's. The reason for the factory's own account
is true only where the home is closed, and the home's permissions are the
person's to change (library record, 6).

### The receipt

The receipt is the install's own record and the uninstall's only list. A
fetched script or an unpacked archive leaves a machine with no way to find
what was put on it unless its author built one (library record, 2), and a
tool that keeps a record of what it made, and looks at nothing else, cannot
remove what it found (library record, 1). The receipt is both.

It is a TOML file, the administrator's, readable by everyone and writable
by the administrator alone. It names the person the factory was installed
for, the installed release, and its own state: installing, installed or
uninstalling. Below that it lists each thing made, with its kind, what
identifies it, and whether it is intended, made or removed. The kinds are:
Nix; the directory; the account; a membership of a group; lingering; the
packages added to the store; and the person's command. The form admits a
second account, for the release that brings GitHub.

It is outside the factory's account, so that it survives the account and the
workers cannot write it. An entry is written before its act, since a record
written afterwards is lost with the act that was cut short.

The account contract and the receipt divide the work. The contract is the
definition's list of what an install places inside an account. The receipt
is this feature's list of what an install places on a machine. The account's
home goes whole with the account, so the uninstall removes the receipt's
list, and the contract's entries go with the home.

### The boundary

**The rule.** The person holds the whole of the factory. The factory holds
nothing of the person's that the person did not hand it.

**The account.** A system account with no password. It holds no
administrator's right by any road: no rule, no membership of a group that
carries one, and no trusted standing with Nix. The install checks this at
its end, and `weforge check` reports it at any time. Its home is closed to
every other account. An unattended agent is treated as one more user of the
system, given the least that its work needs (library record, 10).

**From the person to the factory, one road.** The person's command enters
the account by the administrator's rights the person already holds. The
system asks for their password as its own settings have it, and no rule
exists for the crossing. The system's own tool already lets an administrator
act as a named account that is not the administrator's (library record, 4),
so nothing has to be added. A helper program with special permissions of its
own is a thing not to write (library record, 5), and none is needed.

The command carries across the terminal's type and the language settings,
and nothing else: no variable of the person's environment, no key agent, no
token, and no working directory of theirs. An agent that acts on what it
reads becomes the deputy of whoever wrote it, and whatever authority of the
person's is within its reach is then theirs to spend (library record, 9).
So nothing of the person's authority crosses.

Anyone else who is an administrator of the machine can enter too, being an
administrator. The receipt names the one person the factory was installed
for, and the uninstall hands the work to that person.

**From the factory to the person, no road.** No rule, no shared group, no
shared socket, no shared directory. The person's work reaches the factory
only through the forge: the factory's node takes a repository from Radicle,
and no path in the person's home is ever given to it.

**What the person hands it, knowingly.** Two things, both acts of the first
run and named here so that the account of the boundary is whole. The first
is a harness login, made inside the factory's account, which the workers
then hold because the factory cannot work without it. It is the one
credential of the person's that the factory holds, and the site says so. It
is a subscription that agents use unattended, and the providers' terms for
that use are an open matter of the release's own check of licenses and
terms, which this feature does not settle. The second is the standing of
delegate on a repository.

**The factory's own key.** The factory's Radicle key rests in the account's
home without a passphrase, since a node that starts with nobody present
cannot be asked for one, and the workers can use it. It is the factory's
identity, and it opens nothing of the person's but what they delegated to
it.

**What the separation does not cover.** The spec, the site and the closing
words say this alike.

- The network. The workers can reach whatever listens on the machine's own
  addresses, the person's Radicle node and any local service among them.
- The names and command lines of the person's running programs, which every
  account on an ordinary system can list.
- Files the person has put where every account can read, outside their
  home.
- A machine where the workers could become administrator. The installer
  gives them no road to it, and the release's gate that the workers hold no
  root is what holds the rest.

**One machine, one factory, one person.** A second install on a machine is
refused by the receipt.

### The person's command

`weforge`, a small shell script that the factory ships and the installer
places at `/usr/local/bin/weforge`. It is outside the Nix store and the
administrator's, so that it is there before the account is entered and after
the store is gone.

- `start`, `stop` and `status` act on the factory's unit in the account.
- `run <a command of the factory's>` runs it in the account, and `shell`
  opens a shell there. The first run's one command is built on these.
- `upgrade` and `upgrade --rollback` are below.
- `check` reports the receipt's list against what the machine holds, and
  the account's rights.
- `uninstall` is below.

It carries the signers, for the upgrade. After an upgrade's switch it is
replaced by the new factory's copy.

**Beside the present command.** A person may already hold the present
`weforge` command, which the site's `/install.sh` puts in their
`~/.local/bin` and whose `init` is a Hub act. It keeps working until the
change that folds it into the factory's, and this installer neither
overwrites it nor shadows it. So the factory's command hands a verb it does
not know to another `weforge` on the person's path, where there is one. And
where the person's shell finds the present command first, the install's
closing words say so and give the factory's command by its full path. Both
arrangements end with the fold.

### The factory's identities and its node

An account of its own has identities of its own, as ADR 0033 decides for
every forge. The installer sets them in the account and never from the
person's:

- **Dolt's and git's identity** name the factory. `factory-definition`
  counted the Dolt identity as the person's, in a person's own account; in
  the factory's account it is the factory's.
- **The Radicle key** is made at the install, with an alias that names the
  factory. This is the node identity of the factory's own that ADR 0033
  requires of the feature that builds the install, and with it `owner-merge`
  reads its owner's word on a light install, which it could not while the
  factory signed with its owner's key.
- **The node** runs from a unit the definition gains,
  `weforge-factory-radicle.service`, which the installer links, enables and
  starts in the account. The definition ships the unit and enables it
  nowhere by itself, so it stays forge-neutral. The node keeps everything of
  its own in the account's home. It listens only on the machine's own
  address, at a port that is not Radicle's usual one, and takes no setting,
  key or socket of the person's. It therefore runs the same whether the
  person has a node or not. The port is in the receipt, where the first run
  reads it. How the person's node and the factory's node meet is the first
  run's.

### The uninstall

The person types `weforge uninstall`. One rule fixes its order: nothing of
the person's is put at risk before it is safe, and nothing is removed before
the last thing the person must do is done.

1. **It shows what it will do.** What it will remove, each thing in a line;
   what it will leave, which is the person's work in one directory in their
   home and the system's own records; and that work in flight will stop. It
   asks once. Administrator rights are taken from here as the acts need
   them, and the owner's half of the next step is done as the person.
2. **The factory's delegations.** For each repository of which the factory's
   node is a delegate, it calls the act that takes the factory out, which
   belongs to the feature that made it a delegate (The seams). The factory's
   half is its node's own signed proposal. The owner's half is asked for in
   the same run, in the person's terminal and as the person: their own
   Radicle tools are run at their own key's prompt, one repository at a
   time. Where their tools are not found, it names the command and waits. It
   goes on only when no repository lists the factory as a delegate. Until
   then nothing has been removed, and a person who stops here still has a
   working factory.
3. **It stops the factory.**
4. **The handover.** In the person's home it makes one directory,
   `weforge-factory-kept-<date>`, the person's own. Into it go every city's
   directory, whole, with its records; and, for every repository the account
   holds, in its clones, its worktrees and its node's storage, one file that
   git reads and that holds every ref, with what a worktree held uncommitted
   kept as a commit on a ref of its own. A page in plain words says what
   each thing is and how to read it. Then it checks the handover against its
   source: every file by its hash, and every repository's file by git's own
   verification and by the list of refs it holds. Only when the check passes
   does it go on. If the handover or its check fails, the uninstall stops
   and says what failed, and the account is whole and can be started again.
5. **It removes**, marking each in the receipt: the account's lingering and
   its running programs; whatever the account owns outside its home, in the
   system's temporary directories; the account, with its home and its
   memberships; the factory's packages the receipt names, each only if
   nothing else on the machine now uses it, and it says which it left for
   that reason; Nix, only where the receipt says the install put it there,
   by the Nix installer's own uninstall; the person's command; and last the
   receipt and its directory.
6. **It checks** that nothing the receipt listed remains, and prints its
   closing words.

An uninstall that is cut short is finished by running it again; the receipt
says where it stood. The last acts remove the store the installer program
lives in, so the person's command, which is outside the store, performs
them.

Every repository goes into the handover, whether or not its work is on a
forge. The factory's own node is the only place some of its work may be,
and the uninstall cannot know what another node holds.

### The upgrade

The person types `weforge upgrade`. It fetches the newest release's
statement and checks it as the install does. Equal to what is installed, it
says so and ends; older, it refuses. The administrator fetches the new
factory from the cache and adds its packages to the receipt. Then, as the
account, it runs the definition's own upgrade with the fetched factory,
unchanged: its check in a scratch copy of each city, its wait for a moment
with no build in flight, its switch, and its rollback. `weforge upgrade
--rollback` is the definition's rollback. After a switch the person's
command is replaced by the new factory's.

Nothing upgrades the factory but this command, typed by the person. This is
also where the release's signature check, a gate of the factory release, is
met for an install: no factory is fetched or switched to but one a signed
statement names.

### What the person is told

The words are part of the design, because trust is what they are for. The
wording itself is the build's and the site's follow-up's; what must be said
is fixed here.

**The prerequisites**, which the site states before the install and the
script checks: a machine with x86-64 Linux and systemd; the person an
administrator of it; their home closed to
other accounts; room on the disk; and a network connection. Virtualization
is not among them. The site names the four systems the release was tested
on, and says that on another system with systemd the installer checks the
same things and says that it was not tested there.

**Before the one question**: the five things the install makes, what it does
not touch, and what the separation covers and does not.

**The install's closing words**: what was installed, and its version; the
factory's Radicle identity; how to stop, start, check and uninstall; what
the separation covers and does not; that the factory runs from boot until
it is stopped; what an idle factory spends, as the proof measured it; and
the first run's command, once that feature exists. Until it exists, the
closing words name only what exists.

**The uninstall's closing words**: what was removed; where the person's work
is, and that it is theirs to keep or delete; any package left because
something else uses it; and what remains, which is the system's own logs of
what happened and the backup copies its account tools keep.

**Every refusal**: one sentence that says what was found and what to do.

### The seams

This feature ends where another's work begins in eight places. Each is
stated as what this feature gives and what it expects, so that the other
feature's handover inherits it.

1. **`factory-definition`.** This feature builds on the factory output, its
   unit, the account contract and the upgrade command. It adds four things
   to the definition: the unit of the factory's Radicle node, the installer
   program, the person's command, and the receipt's form. One line of the
   account contract changes: lingering is the install's to turn on in both
   of the definition's forms, where the plan has it the person's on a trial.
   The definition's non-goal named for this brainstorm, isolating a city's
   sessions from a person's own harness configuration, is answered by the
   account and needs no feature: the factory's sessions read the factory's
   own account.
2. **The first run.** It receives a running, empty factory in its own
   account, with its own Radicle identity and node, and a road into the
   account on which to build its one command. It owns: the provider and the
   harness login, made in the factory's account; the person's own Radicle
   identity, which a stranger with none must get or be told plainly how to
   make; how the person's node and the factory's node meet; the owner's DIDs
   written into the factory's settings for Radicle, which `owner-merge`
   expects of the install and which falls to the first run because the
   install makes no city; the first city; making the factory a delegate of a
   repository, and with it the act that takes the factory out again, both
   halves, which the uninstall calls; and the next step that the install's
   closing words name.
3. **The release.** For each release it makes, signs and publishes the
   statement and the pointer to the newest, and it names the signers that
   the script and the installed command carry. It owns the cache, the
   version, the upgrade test from one real release to the next, the check of
   licenses and of the providers' terms for a subscription used unattended,
   and the operator's drill. This feature fixes what the installer reads and
   what it refuses, and proves itself against a release made for the test.
4. **The site's follow-up** (`site-and-download`). It owns the page, the
   wording of the prerequisites, a shorter address if one is wanted, and
   what becomes of `/install.sh` and the present command beside the
   factory's. This feature gives it the prerequisites as the installer
   checks them and the statement of what the separation covers.
5. **`harness-adapter`**: which harness runs which role. Nothing here
   assumes one.
6. **The next release, with GitHub**: the account beside the factory's that
   holds the App's key.
7. **Checks on the forge, Radicle CI**: a feature of its own, after this
   one. On a light install the forge's checks are absent, which a build's
   gates allow (ADR 0034), and the project's own checks and the review gate
   every change.
8. **The present `weforge` command.** A change folds it into the factory's
   before Release 1, and that change is not this feature's. Until then the
   two share a name on a machine that holds both (The person's command).

### The records

- **weforge-commons**, one record, Proposed, which amends ADR 0019 again, as
  ADR 0033 foresees. It records: the factory runs in an account of its own,
  which the install makes and the uninstall removes; the uninstall removes
  what the installer made and nothing it found, and hands the person their
  work; Nix is installed where absent and removed only where the install put
  it; the release is a Linux release; the install leaves no administrator's
  rule; it is refused where the person's home is open; and a factory key
  that is still a delegate is never destroyed. Each entry carries the
  operator's reason and date, or is marked as the liaison's reading until
  the operator has read Answered from silence. It notes that ADR 0034's
  cost of a light install whose factory signs with its owner's key ends
  with this feature.
- **weforge-method**, one record in the pack's series, for the mechanism: a
  short script and then a program of the definition; the receipt as the
  uninstall's only list; and trust taken from the signed statement and
  never from an address.

### The proof

The proof serves the definition's rule that the documents claim nothing no
run has shown. The list of systems the site states is the list the second
layer runs on.

**Layer 1: the program's own tests**, in `nix flake check`, at every merge.
The receipt is written before each act and read back after a cut. A
statement with a bad signature, or older than what is installed, is refused.
Each refusal of the install's checks changes nothing. The person's command
carries nothing of the person's environment across, and hands a verb it
does not know to another `weforge` on the path. A system the release does
not name is told so, and NixOS is refused with the machine module named.
The program reaches the machine through one narrow interface, so these
tests run against a stand-in for the machine and need no administrator.

**Layer 2: the machine proof.** For each of the four systems the release
names, a clean machine as its distribution publishes it, run under the
builder's virtualization, with no network but one server the test provides.
The server holds a release made for the test: the script, a statement signed
with a test's key, Nix's installer, and a cache of the factory as built from
the commit under test. On each system:

- **From clean, with no Nix.** A record of the machine is taken: its
  accounts and groups; its files outside the temporary and log directories,
  with their owners, modes and hashes; its enabled services; and whether it
  has Nix. Comparing such a record before and after an act is how a change
  to a machine is shown whole (library record, 13). Install. The install's
  own checks pass. A scratch city made by the definition's steps comes up
  under the installed factory's supervisor and passes the doctor. Uninstall.
  The record taken again equals the first, but for the system's own records
  that the seventh reading names and the directory of the person's work.
- **With Nix already there**, once as that system's own package where it has
  one and once as the Nix project's installer leaves it. After install and
  uninstall, that Nix, its settings and every package it held are as they
  were.
- **Each refusal**: an open home, an account of the factory's name that no
  install made, a Nix too old or without a daemon, a person who is no
  administrator. Each leaves the record unchanged.
- **Cut short.** The install is killed after each of its acts in turn; a
  second install finishes, and in a separate run an uninstall leaves the
  record as it was. The uninstall is killed after each of its acts likewise,
  and a second run finishes.
- **The handover.** With a city that holds records, a clone that holds a
  commit on no forge, and a worktree with uncommitted changes, the uninstall
  leaves all three in the person's directory, checked. With the handover
  made to fail, the account is whole afterwards.
- **The delegate.** With a repository of which the factory's node is a
  delegate, made by hand for the test, the uninstall removes nothing until
  the owner has accepted, and the key is gone only after.
- **The upgrade**, from the test's first release to its second, and the
  rollback.
- **The boundary.** Acting as the account, the person's home cannot be
  entered and no administrator's right is held.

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
  tests; the definition's additions (the node's unit, the program and the
  person's command in the factory output, the receipt's form, the account
  contract's line on lingering); the script and its generation; the upgrade;
  the proof's harness and its runs; the README's and the delivery document's
  account of installing, which replace the steps by hand for an adopter, and
  the pack's record.
- **weforge-infra**: the seed's guest serves `/releases/weforge-factory/`
  from the directory it serves releases from, and the release publishing
  procedure names it.
- **weforge-commons**: the record that amends ADR 0019.

## Completion

The feature is complete when:

- on every system of the release's list, layer 2's runs pass from the commit
  that merges, and their evidence is published;
- layer 3's two runs are made and recorded, and the liaison has the figure;
- the script is served at its address from a release made by weforge-infra's
  procedure, and an install from that address succeeds on a clean machine;
- the README and the delivery document describe the install, the uninstall
  and the upgrade as the runs showed them, and claim no system the runs did
  not cover;
- the two records are written, and each reading in the weforge-commons
  record is either confirmed by the operator or still marked as a reading.

## Left to the Mayor

- **The outcome of the rework of the factory's Radicle identity** enters
  this spec before the outside review's triage and the approval.
- **Checks on the forge** are opened as a feature of their own, after this
  one, by the operator's decision of 2026-12-04.
- **The first run's handover** takes the list under The seams. The liaison
  writes it.
- **The release's and the site's follow-up's handovers** take theirs.
- **`factory-definition`'s open plan** gains the changed line on lingering
  and the four additions, or this feature's parts carry them, as the plan
  settles with the part that is in flight.
- **The finding on Dolt's home** closes when this spec merges. **The
  release's task on a stranger's Radicle identity** passes to the first
  run's handover. **The finding that a delegate's removal takes the node's
  own acceptance** closes when the uninstall is built.
- **The dependency of the build**: which part of `factory-definition` lets
  the definition install into an account is named at the plan.

## Left to the plan

- **The home's place on a system with SELinux enforcing.** The spec places
  it at `/var/lib/weforge-factory/home`. A trial on such a system confirms
  that an account's services run from a home there, or moves the home and
  records why.
- **The node's port**, and how the installer finds it free.
- **How "an administrator who may act as another account" is tested** on
  each system before anything changes.
- **The form of a worktree's uncommitted state in the handover**, and how
  large a city's directory is allowed to be before the handover says how
  much room it needs.
- **How Radicle counts a quorum** when the factory's node proposes its own
  removal, which `owner-merge`'s trial did not measure further; the first
  run's design of the act that takes the factory out depends on it.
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
  and `docs/superpowers/builds/owner-merge-plan/trial.md`: who can merge, the
  owner's DIDs, and the trial's facts on delegates.
- The present install script of the `weforge` command, in the Hub's
  repository, `release/install.sh`.
- The Nix project's installer's README, and Determinate Systems' installer's
  README, read on 2026-12-04.
- The operator's decisions of 2026-11-18, 2026-11-20 and 2026-12-04, on the
  factory release's epic in the city's scope.
- The liaison's answers of 2026-12-04, on the brainstorm's phase bead.
