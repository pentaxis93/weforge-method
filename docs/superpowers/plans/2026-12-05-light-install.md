# The light install: implementation plan

Date: 2026-12-05, finished on 2026-12-12, cut on 2026-12-21. Status:
planned by the planning hand, alone, from the spec approved on 2026-12-05;
reviewed by the hand and three times by a model of another family, whose
findings are taken in (The review's round); cut to the hosted account on
2026-12-21 (The cut of 2026-12-21). Slug: `light-install`. Home:
weforge-method, the factory's repository (weforge-commons ADR 0024).

> **For agentic workers:** Parts 3 and 4 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries its brief, and the brief is
> read with this plan's Global Constraints, Decisions and What the trials
> settled; nothing else of the plan is needed. Part 5 is worked by a hand.
> Parts 1 and 2 are done. Steps use checkbox (`- [ ]`) syntax.

## The cut of 2026-12-21

On 2026-12-21 the operator decided that WeForge has no front door, now or
later, and no aim at mass adoption; that the Radicle adapter builds to the
WeForge ecosystem alone; that hosting returns, for Second Wind's clients,
each running their own factory under their own policies on WeForge's
hosting; and, at 18:16Z, that the route's next milestone is a private city
stood up by hand from the factory's template on WeForge's hosting, building
to GitHub, for a named person, the operator first. weforge-commons records
these as ADR 0045, ADR 0046 and ADR 0047; ADR 0045 amends ADR 0041, which
this plan's Part 1 wrote. On the proposal of the change `private-route`, the
Mayor cut this feature to the part that stands a city up in its own account
on WeForge's hosting. Installing on a person's own machine is dropped.

What the cut did to this plan:

- **Parts 1 and 2 are done** and stay as they were written: the record in
  weforge-commons, and the factory's releases on the seed, which can carry a
  hosted factory's releases if upgrades go by release.
- **Part 3 is the hosted account**: the account contract's mark on each
  entry, now what a city's account keeps when the city is removed from the
  hosting; Nix within reach of an account whose shell knows none; the
  supervisor's port as an entry of the contract; and one program that stops
  everything of a city's. The self-contained command (the old Task 3.4), the
  installer program's place, the release signers' file and the factory's own
  Radicle node unit are dropped.
- **Part 4 is new and takes the place of the old Parts 4 and 8**: a city's
  account declared on its machine by factory-definition's machine module,
  one city to a machine, and a virtual machine's proof of that account.
- **Part 5 is the old Part 9, narrowed** to its Tasks 9.1 and 9.4, now 5.1
  and 5.2: the idle factory's daily spend as the hosting's cost per city, and
  the README's and the delivery document's account of a hosted city.
- **The old Parts 4 to 8 are removed**: the receipt and the imperative
  installer, the uninstall and the handover, the one-line script and the
  signed statement, the factory's verbs in `weforge` and its upgrade, and the
  four-distribution machine proof. So are the trials and decisions that
  served only them. They stand in this file's history at the commit before
  the cut, and the spec keeps its own record of the design.
- Upgrade verification goes to the release's signature check and the
  hosting work. The feature has no deploy of its own: standing a city up on
  the hosting is the milestone's act.

**One city to a machine.** On 2026-12-22 the Mayor held the plan to the
operator's layout of 2026-11-18, decided in the change `factory-machine` and
stated in weforge-commons ADR 0045: one city runs to a machine, and a virtual
machine counts as a machine, because Gas City runs several cities on one
machine but does not yet keep them apart. So the boundary between clients is
the machine. Part 4 declares one city on a machine and refuses a second, and
its proof runs one city on one machine; a change to the layout is the
operator's.

The cut's two questions were answered by the liaison on its own judgment
on 2026-12-21 at 21:08Z, with reasons on the change's epic; the operator
may still correct either, and the plan builds nothing that a correction
would undo:

- **(a) The main city's Radicle node** is an engineering choice, Babbie's
  node for the one city that builds to Radicle against a node held in the
  city's own account, made by whoever builds the main city's move, from the
  live system, when that work is planned. The node unit the old Task 3.2
  wrote is not kept on this question's account; if the move's design wants
  it, it is built then.
- **(b) A client's city that leaves the hosting is owed a handover** of what
  lives only on the hosting: the city's state, its configuration and its
  pack. Its code is already on the client's own GitHub. The old Part 5's
  handover design, in this file's history at the commit before the cut, is
  reused for it when the first client's leaving is near, and is not built
  before then. Task 3.1's mark of what a city's account keeps is what that
  handover will read. The hosting's legal session may shape what the service
  promises.

**Goal:** a city is stood up for a named person on a machine of its own on
WeForge's hosting, a NixOS machine that WeForge runs, a virtual machine
counting as one, in an account of its own, by declaring it in the machine's
configuration through the factory's machine module: the account, its home,
its lingering, its supervisor's port, the account contract applied, its git
and Dolt identities, and a start at boot. The machine declares one city and
refuses a second; the city's account holds no administrator's right and
cannot read another account's home.

**Architecture:** the definition's account contract says, for every entry,
what a city's account keeps when the city is removed from the hosting, and
lists the supervisor's settings file that carries the account's port. The
factory reaches Nix's tools from an account whose shell knows none, and
ships one program, run as the account, that stops everything of a city's.
factory-definition's machine module gains a declaration of the machine's
one city, from which it makes the account and applies the contract. A
`nixosTest` declares a city on one machine beside an ordinary account and
proves the account's boundary, the stop, and the start at boot.

**Tech Stack:** Nix flakes, nixpkgs 26.05, NixOS modules and `nixosTest`;
POSIX `sh` for the factory's scripts, checked by `shellcheck`; systemd user
units and lingering; Rust 1.98.1 for the tests in `tests/factory.rs`
(weforge-commons ADR 0014); Gas City 1.5.1, bd 1.3.2 and Dolt 2.6.2 as the
definition pins them.

**Spec:** `docs/superpowers/specs/2026-12-04-light-install-design.md` (weforge-method), cited as "the spec". Where the spec describes an install on a person's own machine, the cut above replaces it; the spec is not amended.

## Global Constraints

Every dispatched task's brief includes these.

- **Where the code is.** The definition's sources are `nix/` and
  `factory/`, as `factory-definition`'s plan lays them out: the account
  contract `factory/manifest.toml`, the starter
  `factory/weforge-supervisor.in`, the `gc` wrapper `nix/gc-wrapper.sh`,
  the factory `nix/factory.nix`, the machine module `nix/module.nix` and its
  check `nix/checks/account.nix`, with the definition's tests in
  `tests/factory.rs`. What each part needs before the sling says how a hand
  confirms these names before Part 3 is slung.
- **Building and checking.** On WeForge's machine `cargo` is the
  compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/light-install/target`. A tool call ends
  after ten minutes, so `nix flake check`, every `nix build` of the factory
  and every virtual machine's check are started detached (`setsid -f nohup
  flock /var/mnt/scratch/heavy-run.lock <command> </dev/null
  >/var/mnt/scratch/light-install/<task>.log 2>&1`) and read from the log's
  end; one Nix command at a time, `free -m` first, and every heavy check
  under the host's lock with no timeout. The repository's `Checks:` line, which publish's preflight runs, is `nix flake
  check`. A task's own verification runs the smaller checks it names, with
  `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt
  --check` where it changes Rust.
- **No test changes the machine it runs on.** No test at a merge runs
  `sudo`, makes an account, writes outside its own temporary directory, or
  reaches the network. What needs a real machine is proven in a NixOS
  virtual machine (`nixosTest`), exposed as a package and not as an
  attribute of `checks`, so that `nix flake check` never runs it, as
  factory-definition's account check is.
- **No key, passphrase or token appears** in any argument, fixture, log,
  commit, bead, mail or report. The city's and the rigs' scopes are public:
  every bead, mail, patch, commit message and report names the feature by
  its slug, `light-install`, never by a store ID, and names no client.
- **Words a person reads** are plain American English (weforge-commons ADR
  0037), one sentence for a refusal that says what was found and what to do.
  A test asserts the facts a message must carry, not its whole wording.
- **Records.** A decision about the pack is a record in weforge-method's
  series, Proposed until a release contains it, naming no model or version;
  its number is the next free one in `docs/adr/` at the build. Historical
  records under `docs/evidence/` and `docs/superpowers/` keep their words.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the cut implies that no single task's tests exercise by themselves;
each line's test is in the task named.

1. **One city to a machine.** The module refuses a second city on the
   machine at evaluation (Task 4.1), and the city's account cannot list,
   read or enter another account's home, nor another its own (Task 4.3).
2. **No administrator's right.** A city's account is in no administrator's
   group, has no rule of `sudo`, and `sudo -n true` fails as it (Task 4.3).
3. **The module never undoes an upgrade.** A declaration applied again,
   by a rebuild of the machine, leaves a city's profile, its git and Dolt
   identities and its port as the account last set them (Tasks 4.1, 4.2 and
   4.3).
4. **The stop is the city's alone.** Stopping the city ends its
   supervisor, sessions, stores and tmux server, and nothing of another
   account's (Tasks 3.3 and 4.3).
5. **The contract says what the account holds.** The account's home holds
   what the manifest lists and the cities, and nothing else (Task 4.3).
6. **At boot, by itself.** After the machine restarts, the declared city's
   supervisor runs with nobody logged in (Task 4.3).

## Decisions this plan makes

Within the spec, as the cut of 2026-12-21 leaves it, settled here so that
every brief can carry them.

### The seams with other features

- **`factory-definition`: this feature's parts carry the definition's
  additions and the machine module's declaration of a city, and that
  feature's plan is not amended.** Its account check proves the contract as
  that plan has it; Part 3 changes the contract and Part 4 the module, each
  with its own checks, and each keeps that plan's account check passing.
- **The build's one dependency is `factory-definition`'s part 5**, "the
  factory and its upgrade": the `factory` output, the supervisor's unit and
  its starter, the account contract, the machine module and its account
  check, and `gc weforge-method upgrade`. Part 3 waits on it. Part 5 also
  follows that plan's part 6, which writes the README's steps by hand and
  the delivery document that Part 5 rewrites.
- **The feature `one-command` is no longer a dependency.** The old Part 3
  waited on it for the command's crate; nothing that stands builds on the
  command.
- **The host's own declaration is weforge-infra's, and not a part of this
  plan.** Part 4 makes the module able to declare a city and proves it in a
  virtual machine. Declaring the operator's city on a machine of WeForge's
  hosting, in weforge-infra's configuration of that machine, is standing a
  city up, which is the milestone's act.

### The hosted account

- **One city to a machine.** The module declares at most one city on a
  machine, and refuses at evaluation a city beside an account that
  `weforge.factory.accounts` gives the factory, naming the layout
  (weforge-commons ADR 0045). The boundary between clients is the machine, a
  virtual machine counting as one; within it, the city's account bounds what
  its workers hold.
- **A city's account is a system account the module declares**, named for
  the city, with its home at `/var/lib/weforge-factory/<name>`, mode 0700,
  its own group, the shell `bash` by store path, its password locked, in no
  other group, and lingering on. The uid comes from the system's range for
  system accounts and is never chosen, as the trials found on four
  distributions; NixOS gives one the same way.
- **The account keeps what the contract marks as kept when the city is
  removed from the hosting.** The contract's new key `kept` says so for
  every entry. Removing a city from the hosting is the hosting work's, by
  hand until it is made a product, and reads the contract to know what it
  hands back and what it removes.
- **The city's supervisor's port is the declaration's**, 8372, the usual
  port, unless the declaration names another, written by the module in
  `~/.gc/supervisor.toml` as `[supervisor]` with `port` before the account's
  first `gc` call, so that the port the hosting reaches is the one it
  declared (Decisions, Gas City).
- **The identities name the city.** The module writes a git identity in
  `~/.gitconfig` and a Dolt identity in `~/.dolt/config_global.json`, each
  the declaration's name and address, only where none is set, so that a
  rebuild never replaces one the city's owner changed.
- **Radicle is not in a hosted city's account for now.** A client's city
  builds to GitHub (weforge-commons ADR 0046). Whether the operator's own
  city keeps Babbie's node or gets a node unit of its own is decided by
  whoever builds that city's move, as question (a) of the cut was answered,
  and nothing here forecloses either.

### Gas City (trial and source, 2026-12-05)

- **The supervisor's port** is read from `supervisor.toml` in the Gas City
  home alone, as `[supervisor]` with `port`; there is no flag and no
  variable, and every `gc` call of the account reads the same file. Without
  it a `gc` in a second account answers from the first account's supervisor
  on the usual port, 8372, which the trial saw.
- **A held port makes the supervisor exit with 1, not 3**, so the unit's
  `RestartPreventExitStatus=3` stops nothing and the unit would retry every
  five seconds. A port held by another program therefore shows as a unit
  that keeps restarting, which `systemctl --user show -p NRestarts`
  reveals; the proof reads it once, after the city is started again (Task
  4.3).
- **Stopping everything of a city's**: one interrupt signal to the unit's
  main process, `systemctl --user kill --signal=SIGINT --kill-whom=main
  weforge-factory.service`, sent once, which ends every city's sessions,
  stores and tmux server and exits with success, so the unit does not
  restart. A plain stop of the unit, and `gc supervisor stop` through the
  definition's wrapper, leave them running by design, and `gc stop <city>`
  removes the city from the registry and is never used. Where a plain stop
  already left programs running, the stop starts the unit, waits until it
  answers, and interrupts it. What still runs is found by the paths of the
  registered cities and their rigs and by each city's tmux socket, read
  before anything is stopped: each city's `path` from the registry's
  `[[cities]]` in `~/.gc/cities.toml`, which may also hold other tables,
  such as `[[rigs]]`, that the program does not read; its rigs' paths from
  the city's `.gc/site.toml` (`[[rig]]` with `name` and `path`, a relative
  path being the city's, and a city with no rigs having no `[[rig]]`, as
  `src/rigs.rs` reads them); and its tmux socket, named as Gas City names it and as
  `src/benchmark/ledger.rs`'s `socket_of` reads it: `socket` under
  `[session]` in the city's `city.toml`, else `workspace_name` in its
  `.gc/site.toml`, else `name` under `[workspace]` in `city.toml`, else the
  name of the city's directory.
- **`start` brings everything back by itself**: the supervisor starts
  every registered city.
- **What Gas City leaves outside the home**: its directory under the
  account's runtime directory, a tmux socket for each city under
  `/tmp/tmux-<uid>/`, and a few files under `/tmp` named `gc-*`.
- A scratch city's default pool agent starts the real harness, so every
  scratch city of the proof gives its agents a stand-in command.

## What the trials settled

The plan's trials ran on 2026-12-05 and 2026-12-11 on WeForge's machine, in
scratch homes on the host and in clean virtual machines of four
distributions, for an installer that the cut has dropped. What they showed
of systemd's user managers, of acting as an account and of stopping and
starting one still holds of a hosted account, and is kept here; on the
hosting the module declares the account in place of the sequence below,
which stays as the record of what the declaration must amount to. The
trials' own records are scratch files on WeForge's machine under
`/var/mnt/scratch/light-install/plan/`; this section is the lasting record.

### The account

One sequence makes the account, unchanged on all four, as administrator:

```sh
install -d -m 0755 -o root -g root /var/lib/weforge-factory
groupadd --system weforge-factory
useradd --system --gid weforge-factory --home-dir /var/lib/weforge-factory/home \
        --no-create-home --shell /bin/bash --comment 'WeForge factory' weforge-factory
install -d -m 0700 -o weforge-factory -g weforge-factory /var/lib/weforge-factory/home
passwd -l weforge-factory
loginctl enable-linger weforge-factory
```

- The shell is always named. Left to itself `useradd --system` gives
  `/bin/sh` on Ubuntu and Debian, `/bin/bash` on Fedora and
  `/usr/bin/bash` on Arch. `/bin/bash` exists on all four, and a
  shell run as the account is the one named.
- The uid comes from each system's own range for system accounts (999 on
  Ubuntu and Debian, 990 on Fedora, 969 on Arch) and is read back, never
  chosen. It is below 1000 on all four, which is what keeps the account
  off a login screen; the images hold no desktop, so no login screen was
  looked at.
- `useradd --system` already leaves the password locked (`!`), and
  `passwd -l` on it changes nothing; it stays in the sequence as "see
  that this is so".
- A system account gets no line in `/etc/subuid` or `/etc/subgid` and no
  mail spool.
- **The wait for the account's manager.** `loginctl enable-linger`
  returns at once and the manager is up 0.2 to 0.6 seconds later. The
  wait is: `systemctl is-active user@<uid>.service` prints `active`, and
  `systemctl --user is-system-running`, run as the account (Acts as the
  account), prints `running` or `degraded`. Poll every 0.2 seconds, for
  at most a minute. Neither the socket `/run/user/<uid>/bus` nor
  `systemctl --user --machine=` is used: Debian's image has no D-Bus, and
  there neither ever answers.

Removal: the order that worked on all four, with three lines the plan
added afterwards, the first and the two for schedules:

```sh
usermod --expiredate 1 weforge-factory         # nothing is launched for it on a schedule from here
loginctl disable-linger weforge-factory
systemctl stop user@<uid>.service
loginctl terminate-user weforge-factory        # exit 1 where nothing is left: ignored
# until `pgrep -u <uid>` finds nothing: pkill -KILL -u <uid>; wait 0.2 s
crontab -r -u weforge-factory                  # where the system has it; no schedule is no failure
# each job `atq` lists for the account: atrm <job>, where the system has it
find /tmp /var/tmp /dev/shm /var/spool /var/mail -xdev -uid <uid> -delete
userdel weforge-factory
rm -rf --one-file-system /var/lib/weforge-factory/home
```

- `userdel` refuses with exit 8 (`user weforge-factory is currently used
  by process N`) while any process of the uid exists, a detached child
  with no manager among them. So the kill loop comes first and is a loop:
  a process may start another between the listing and the kill.
- `loginctl disable-linger` alone stops nothing while units run, and
  `loginctl terminate-user` alone does not end a child that was started
  through `sudo` as the account. The order above is the one that ended everything,
  in under ten seconds.
- `userdel` removes the group of the same name with the account; where
  `getent group` still finds it afterwards, `groupdel` removes it.
- The account's files in `/tmp`, `/var/tmp` and `/dev/shm` stay behind
  under the bare uid, which a later account could be given. The `find`
  line removes them, and what the account may own in the system's spool
  and mail directories with them; it was reasoned and not run.
- **Nothing may start for the account by a schedule** once it is
  stopped: a worker can leave a `cron` or an `at` job, which no stop of
  the manager and no kill by uid removes, and which would start a
  program of the account's during the handover or after a stop. So the
  first act expires the account, which makes the system's schedulers and
  its service manager refuse to act for it, since each asks the system
  whether the account is valid before it launches anything; acts made as
  the account by an administrator's program do not ask, and still work.
  The removal also deletes the schedules themselves, which `userdel`
  leaves on some systems. The expiry and the two removals are the
  plan's, reasoned and not run; the old Part 8 was to show them, and the
  cut removed it.

**What each system keeps afterwards**, which is the spec's seventh
reading for the account and was the content of the old Part 8's files of
admitted differences:

| System | Kept after the account is removed |
| --- | --- |
| all four | `/etc/passwd-`, `/etc/group-`, `/etc/shadow-`, `/etc/gshadow-`: the account tools' own backups, which hold the state before the last change and so still name the account until the next change of any account |
| all four | the journal's records of the account's manager and sessions, under `/var/log`, which the record leaves out everywhere |
| Fedora, Arch | `/var/lib/lastlog/lastlog2.db`, changed by the manager's session |

Nothing else differed in a comparison of every file of the root file
system before the account was made and after it was removed.

### Acts as the account

The administrator's program acts as the account by becoming it: the
supplementary groups, the group and the user set in that order, the
environment emptied and given `HOME`, `USER`, `LOGNAME`, `SHELL`, `PATH`
and `XDG_RUNTIME_DIR=/run/user/<uid>`. The trial did this with `setpriv
--reuid --regid --init-groups --reset-env env -i ...`. With `XDG_RUNTIME_DIR` set,
`systemctl --user` reached the account's manager on all four, with
SELinux enforcing and without D-Bus: `link` of a unit by its absolute
path, `enable`, `enable --now`, `daemon-reload`, `start`, `is-active`,
`stop`, `disable`, `show-environment` and `is-system-running` all exited
0, and the files they made were the account's. Without the variable every
one fails with `Failed to connect to user scope bus`.
`DBUS_SESSION_BUS_ADDRESS` is not needed and is not set, since on Debian
no such socket exists. `systemctl --user disable` also removes the link
that `link` made. These acts work only while the manager runs; with the
account stopped they fail.

### Stop and start

In the trials, after the supervisor was interrupted (Decisions, Gas City),
a stop of the account ended it whole by the first five lines of the account's
removal: the account expired, lingering off, the manager's unit stopped,
the user's sessions ended, and the kill loop by uid. The units are not
disabled: `systemctl --user disable` removes the links that `link` made,
and with no manager an enabled unit starts nothing. The
check that nothing runs, which held at every step on all four:

```sh
! pgrep -u <uid> >/dev/null \
  && [ "$(systemctl is-active user@<uid>.service)" != active ] \
  && [ ! -e /run/user/<uid> ]
```

`loginctl list-users` still shows the account as `closing` for a while
and is not used. After a restart of the machine nothing of the account
runs and `/var/lib/systemd/linger/` is empty, while the units' links stay
enabled in the home (all four). The start is `usermod --expiredate ''`,
`loginctl enable-linger` and the wait for the manager, with which the
enabled units start; the manager was up in 0.3 seconds and an enabled unit active
0.4 seconds after the call, with nobody logged in. With lingering on, a
restart of the machine brings the units up by themselves (all four).


## Parts, in order

Five parts. Parts 1 and 2 are done. Parts 3 and 4 are weforge-method's and
follow one another; Part 3 waits on `factory-definition`'s part 5 (What each
part waits on). Part 5 is a hand's, after Part 4 and the first hosted city.

| Part | Repository | What it delivers |
| --- | --- | --- |
| 1 | weforge-commons | the record that amends ADRs 0019, 0033 and 0025 (done; since amended by weforge-commons ADR 0045) |
| 2 | weforge-infra | `/releases/weforge-factory/` served, recorded and published (done) |
| 3 | weforge-method | the hosted account: the definition's additions |
| 4 | weforge-method | a city's account declared by the machine module, one city to a machine, and its proof in a virtual machine |
| 5 | weforge-method | the hosting's cost per city and the documents |

### Part 1: weforge-commons, the record

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Task 1.1, slung once this plan is merged; it
waits on nothing else, and no other part waits on it. The record is what
tells the next reader of ADRs 0019, 0025 and 0033 that the factory's
identity and its front door have changed, and why, so it is written from the
spec and not from this plan. The part is done when the record and its
amendment lines are on `main`.

**Requirements**

1. One record, Proposed, at the next free number, states the decisions the
   light install carries, each with the operator's reason and date or marked
   as the liaison's reading, and ADRs 0019, 0025 and 0033 each carry its
   amendment line.

#### Task 1.1: the record that amends ADRs 0019, 0033 and 0025

**Covers:** 1

**Files:**
- Create: `docs/adr/NNNN-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md`, `NNNN` the next free number in `docs/adr/` at the build (0040 on 2026-12-05; `git fetch` and `rad sync --fetch` first)
- Modify: `docs/adr/0019-*.md`, `docs/adr/0025-*.md`, `docs/adr/0033-*.md`, `README.md`

**Brief:**

The spec is in weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, at
`docs/superpowers/specs/2026-12-04-light-install-design.md`; read its "The
operator's decisions this feature carries", "Answered from silence" and "The
records". Write the record in this series' form (`# N. Title`, `Date:`, `##
Status` with `Proposed`, then the `Amends` paragraph linking ADRs 0019, 0025
and 0033, then Context, Decision and Consequences), as ADR 0033's header
shows it. It records, each with the operator's reason and date as the spec's
table gives them:

- on Radicle the factory signs with a key that is the person's, one they
  brought or one the install made for them; it is the person's one identity,
  and it takes the place of ADR 0033's node identity of the factory's own;
- on a new key the factory runs in an account of its own, which the install
  makes and the uninstall removes; on the person's own identity it runs as
  them, in their account, and nothing is separated;
- a key is never destroyed, and the uninstall hands back one the install
  made, with its node's state and the work;
- the uninstall removes what the installer made and nothing it found;
- Nix is installed where it is absent, and removed only where the install
  put it there and nothing else has come to live in it;
- Release 1 is a Linux release;
- the install leaves no administrator's rule, and the factory's workers hold
  no administrator's right on a new key;
- on a new key the install is refused where the person's home is open to
  other accounts;
- an upgrade verifies the release's signed statement, which names the
  revision, where ADR 0025 has the signature of the release's tag.

Each reading of the spec's "Answered from silence" that the record relies on
(the numbers 3, 4, 5, 7, 8, 9, 10, 12 and 13) is stated as the liaison's
reading until the operator has read that section, in those words. Under
Consequences the record notes, for ADR 0034 and the feature `owner-merge`,
that no install has a second identity, so the factory's identity and its
owner's are one in both forms, by the operator's decision of 2026-12-05; and
that the account beside the factory's which holds a GitHub App's key (ADR
0033) is the next release's.

Under the Status of ADRs 0019, 0025 and 0033 add one line each, in the
series' form, `Amended <date> by [ADR NNNN](<file>): <what changes>.`: for
0019, that the light install has two forms and on a new key the factory runs
in an account of its own; for 0033, that on Radicle the factory signs with
the person's key and has no identity of its own; for 0025, that an upgrade
verifies the release's signed statement. Add the record to `README.md`'s
index, newest first, with its status.

Verify: `cargo test` (the repository's `Checks:` line; `checks/tests/records.rs`,
`readme.rs` and `links.rs` hold the series' form, the index and the links).

Commit: `Record that the factory signs with its person's key and that the light install leaves the machine as it was`.

- [ ] **Step 1: fetch, and read the next free number.**
- [ ] **Step 2: write the record, the three amendment lines and the index's row.**
- [ ] **Step 3: run `cargo test`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: weforge-infra, the factory's releases on the seed

Repository weforge-infra, rig `weforge-infra` (prefix `wi`), private. Built
by the dispatched path: one convoy over Tasks 2.1 to 2.3 in that order, slung
once this plan is merged; it waits on nothing else. The seed's guest
serves the present command's releases from one directory by one path, and
its publisher, its release record and its procedure know that one product.
This part gives them a second product, the factory, with its own path, its
own files and its own signature namespace, so that the release's feature can
publish a factory release by a procedure that already exists and is tested.
Its checks are weforge-infra's: `tests/run --quick` at publish's preflight,
and the named checks each task gives. The part changes no machine: the
deploy that delivers it, and the candidate that shows the path served, are
the feature's deploy (The deploy). The part is done when the path, the
record's rules, the publisher and the procedure's document are on `main`.

**Requirements**

1. The seed's guest serves `/releases/weforge-factory/` as plain text from
   the directory it serves releases from, with a missing file answered as
   missing and never with the Explorer's page.
2. The release record and the publisher know the factory as a second
   product: its files, its versions, its signers and its signature namespace,
   with a candidate never becoming the newest or replacing the unversioned
   script.
3. The operations guide gives the procedure by which a factory release is
   recorded, published and read back.

#### Task 2.1: the path served

**Covers:** 1

**Files:**
- Modify: `os/guest/seed/default.nix`, `os/checks.nix`, `tests/nixos/seed.nix`

**Brief:**

`weforge.build` is served by Caddy in the seed's guest
(`os/guest/seed/default.nix`, the virtual host's `extraConfig`). Two
`handle` blocks serve the present command's files from
`${state}/downloads`: `/install.sh` and `/releases/weforge/*`. Every other
path falls to the Explorer's block, which answers a missing file with
`index.html` and status 200. `/releases/weforge-factory/...` matches neither
block today, so a fetch of a factory file that is not there would return a
page of HTML with success, which an installer must never be handed.

Add, before the Explorer's block:

```
handle /releases/weforge-factory/* {
  root * ${state}/downloads
  header Content-Type "text/plain; charset=utf-8"
  header Cache-Control "public, max-age=60"
  file_server
}
```

Every file of the factory's tree is text (the script, the pointer, a
statement and its signature), so the type is set for the whole block. A
missing file under it is Caddy's own 404.

In `os/checks.nix`, the check `seed-caddy` asserts the configuration's
fragments by `contains`; add `handle /releases/weforge-factory/*` and its
two headers to that list. In `tests/nixos/seed.nix`, the subtest "the apex
serves the Explorer, statistics and downloads, and returns 404 for missing
files" makes files in the guest's downloads root and fetches them through
loopback TLS: add `releases/weforge-factory/install.sh`,
`releases/weforge-factory/latest` and
`releases/weforge-factory/0.1.0-rc.1/statement.toml` with one line each, and
assert for each status 200, `text/plain; charset=utf-8` and `max-age=60`;
assert 404 for `releases/weforge-factory/0.1.0-rc.1/absent` and for
`releases/weforge-factory/absent`; and assert that the present command's
paths answer as before.

Verify: `tests/run --check seed-caddy`, then `tests/run --check seed`
(the VM test; one Nix command at a time, through `tests/run` alone).

Commit: `Serve the factory's releases from the seed as plain text`.

- [ ] **Step 1: add the assertions to the check and the VM test**; expected: both fail.
- [ ] **Step 2: add the `handle` block.**
- [ ] **Step 3: run the two checks**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.2: the record's rules and the publisher's second product

**Covers:** 2

**Files:**
- Create: `os/guest/seed/downloads/factory-allowed-signers`
- Modify: `os/guest/seed/downloads/releases.json`, `os/lib/releases.nix`, `tests/seed-releases.nix`, `os/checks.nix`, `ops/src/release.rs`, `ops/src/release/publish.rs`, `ops/src/bin/seed-publish.rs`, `os/guest/seed/default.nix`

**Brief:**

The release record `os/guest/seed/downloads/releases.json` holds one key,
`weforge`, with `latest` and `releases.<version>.{tag,commit,files}`;
`os/lib/releases.nix` states its form and `seed-releases-record` checks it.
The publisher `weforge-seed-publish VERSION SOURCE` (`ops/src/bin/seed-publish.rs`,
`ops/src/release/publish.rs`) copies a recorded release's files under
`<root>/releases/weforge/<version>/`, checks each against its recorded
SHA-256 and each signed file against `allowed-signers` with `ssh-keygen -Y
verify -I weforge -n file`, and, when the version is the record's `latest`,
replaces `<root>/install.sh` and `<root>/releases/weforge/latest`. Each of
these names the one product. Give them the factory as a second, by one
parameter, the product, so that both run the same code.

The factory's product, as the spec's "The names other features rely on" and
this plan's Decisions (The statement) fix it:

| | `weforge` (unchanged) | `weforge-factory` |
| --- | --- | --- |
| Record key | `weforge` | `weforge-factory` |
| A version's directory | `releases/weforge/<version>/` | `releases/weforge-factory/<version>/` |
| A version's files | `install.sh`, four archives, each with `.sha256` and `.sig` | `install.sh`, `statement.toml`, `statement.toml.sig`; a candidate may hold `install.sh` alone |
| Signed, and how | `install.sh` and each archive, `-I weforge -n file`, `allowed-signers` | `statement.toml` alone, `-I weforge-factory -n weforge-factory`, `factory-allowed-signers` |
| At `latest` | `<root>/install.sh` and `releases/weforge/latest` | `releases/weforge-factory/install.sh` and `releases/weforge-factory/latest` |
| Tag | `releases/<version>` in the Hub's repository | `releases/<version>` in weforge-method |

`factory-allowed-signers` is in OpenSSH's allowed-signers form, one line for
each signer, `weforge-factory namespaces="weforge-factory" <key type>
<key>`, with a comment above each naming whose key it is. It starts with no
signer: the release's feature names them. The publisher refuses to publish a
version that holds a statement while the file names no signer, and a
candidate that holds the script alone needs none.

`releases.json` gains `"weforge-factory": {"latest": null, "releases": {}}`.
`latest` is `null` until a final release is recorded; the publisher writes
neither the pointer nor the unversioned script while it is `null`, and never
for a candidate. `os/lib/releases.nix`: `recordHolds` checks both keys;
for the factory a version's `files` are exactly the three names, or
`install.sh` alone when the version is a candidate, each a 64-digit
SHA-256; `latest` is `null` or a recorded version that is no candidate.

In `ops/`: add `enum Product { Weforge, Factory }` with the table's values
as methods (`key`, `directory`, `principal`, `namespace`, `signed(name)`,
`unversioned_script(root)`), parse the record's two keys, and thread the
product through `recorded`, `stage`, `check`, `same` and `publish`. The
command becomes `weforge-seed-publish [--product weforge|weforge-factory]
VERSION SOURCE`, the product defaulting to `weforge`, so that the present
procedure's command line is unchanged; `os/guest/seed/default.nix` gives the
publisher the second signers file's path as it gives the first. The `.sha256`
sidecar rule applies to the present product alone.

Tests, beside the existing ones in `ops/src/release.rs` and
`ops/src/release/publish.rs`, each on a temporary root with keys the test
makes: `a_factory_release_is_published_under_its_own_directory`;
`the_factory_s_statement_is_verified_in_its_own_namespace` (a statement
signed with `-n file` by the same key is refused);
`a_statement_signed_by_a_weforge_delegate_alone_is_refused` (a key in
`allowed-signers` and not in `factory-allowed-signers`);
`a_factory_candidate_may_hold_the_script_alone`;
`a_final_factory_release_without_a_statement_is_refused`;
`a_factory_candidate_moves_neither_the_pointer_nor_the_script`;
`the_newest_factory_release_replaces_the_pointer_and_the_script_under_its_own_path`
(and `<root>/install.sh` is untouched);
`a_published_factory_version_never_changes`;
`the_present_product_is_published_as_before` (the existing fixtures,
unchanged, with no `--product`). In `tests/seed-releases.nix`: the record's
rules accept the empty factory key, a candidate with the script alone and a
final release with the three files, and refuse a final release with the
script alone, a `latest` that names a candidate, and an unknown file name.

Verify: `tests/run --check ops`, `tests/run --check seed-releases-record`,
`tests/run --check rust-format`.

Commit: `Teach the release record and the seed's publisher the factory as a second product`.

- [ ] **Step 1: write the Rust tests and the record's rule tests**; expected: fail.
- [ ] **Step 2: add the product to the record's rules, the record and the publisher.**
- [ ] **Step 3: run the three checks**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.3: the procedure's document

**Covers:** 3

**Files:**
- Modify: `docs/operations.md`, `AGENTS.md` (only where it names the downloads the seed serves)

**Brief:**

`docs/operations.md` has, under "The seed", the section "Publish a weforge
release": a hand-off issue with the version and every file's SHA-256, the
record, the checks, the deploy, the publisher's command in the guest, and
the read back from the public address. Write beside it "Publish a factory
release", for the reader who will run it with no other document open: what a
factory release is here (the script, a statement and its signature, the
pointer to the newest; the factory itself is in the release's cache, which
this procedure does not hold); the hand-off, which names the version,
whether it is a candidate, the tag and commit in weforge-method, and the
SHA-256 of each file; the record's entry under `weforge-factory` and the
signers file, which must hold the signers the script carries; the same
checks, merge and deploy as the present procedure, by reference to its
steps and not by a second copy; the command `sudo weforge-seed-publish
--product weforge-factory VERSION SOURCE`; and the read back: each file from
`https://weforge.build/releases/weforge-factory/VERSION/`, compared with the
record, then for a final release `.../latest` and `.../install.sh`. State
the two rules a reader could otherwise break: a published version never
changes, and a candidate moves neither the pointer nor the unversioned
script. Correct the seed section's sentence that says what the downloads
directory serves, and the same sentence in `AGENTS.md` if it has one.

Verify: `tests/run --quick` (the documents' link checks among it).

Commit: `Say how a factory release is published on the seed`.

- [ ] **Step 1: write the section and correct the two sentences.**
- [ ] **Step 2: run `tests/run --quick`**; expected: pass.
- [ ] **Step 3: commit.**


### Part 3: weforge-method, the hosted account

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 3.1 to 3.3 in that order, slung when
`factory-definition`'s part 5 is merged (What each part waits on).
The definition was written for an account that a person or the machine
module prepares by hand. A city on WeForge's hosting, on a machine of its
own (weforge-commons ADR 0045), needs a few things more of it: a contract that
says, for every entry, what a city's account keeps when the city is removed
from the hosting, and that lists the file carrying the account's own port;
Nix within the reach of an account whose shell knows nothing of Nix; and one
program that stops everything of a city's. This part adds those, and nothing
that declares an account. The part is done when the three are on `main`,
`nix flake check` holds them, and factory-definition's account check still
passes.

**Requirements**

1. The account contract says, for every entry, whether a city's account
   keeps it when the city is removed from the hosting, and lists the
   supervisor's settings file and the git and Dolt identities the module
   writes.
2. An account whose shell does not know Nix reaches Nix's tools by name from
   the supervisor's sessions and from `gc`.
3. The factory ships one program, run as a city's account, that stops
   everything of that city's and nothing of any other account's, and says
   what it stopped.

#### Task 3.1: the account contract's mark on each entry, and the entries a hosted account adds

**Covers:** 1

**Files:**
- Modify: `factory/manifest.toml`, `tests/factory.rs`, `nix/checks/account.nix` (only if its comparison reads the new keys), `README.md` (the contract's table, where it has one)

**Brief:**

`factory/manifest.toml` is the account contract `factory-definition` wrote:
one `[[entry]]` for each thing an install places in an account outside the
store, with `path`, `kind`, `made_by`, `removed_by` and `why`, shipped as
`share/weforge-factory/manifest.toml`. On WeForge's hosting each city has an
account of its own, and removing a city from the hosting, which is the
hosting work's and is done by hand at first, reads the contract to know what
it hands back to the city's owner and what it removes. So every entry now
answers one more question.

Add one key, `kept`, required on every entry, `"yes"` or `"no"`: whether a
city's account keeps the entry when the city is removed from the hosting,
so that it goes to the city's owner and is not deleted.

Change and add entries:

| Entry | Change |
| --- | --- |
| Lingering | `made_by = "the machine module"`, `kept = "no"`: the module turns it on for every account it declares or names |
| `~/.gc/supervisor.toml` | new: `kind = "file"`, `made_by = "the machine module"`, `removed_by = "uninstall"`, `kept = "no"`: the port of the account's own supervisor, which every `gc` call of the account reads (Decisions, The hosted account) |
| `~/.dolt/` | `made_by = "the machine module"` for the identity: the module sets a Dolt identity that names the city, only where none is set; `kept = "no"` |
| `~/.gitconfig` | new: `kind = "file"`, `made_by = "the machine module"`, `removed_by = "uninstall"`, `kept = "no"`: a git identity that names the city, set only where none is |
| how the shell finds `bin/` | `made_by = "the machine module"` for a city's account, `kept = "no"` |
| `~/.gc` | `kept = "no"`: the registry, the supervisor's settings and Gas City's caches; the cities themselves are not in it |
| `~/.local/share/weforge/beads/` | `kept = "yes"`: the bridge's hubs |
| `~/.local/state/weforge-method/` | split in two entries: `~/.local/state/weforge-method/.upgrade/`, `kept = "no"`, the upgrade's own state; and `~/.local/state/weforge-method/`, `kept = "yes"`, each city's liaison notebook |
| `~/.cache/beads/`, the profile, the unit's links | `kept = "no"` |
| `~/.claude`, `~/.codex`, `~/.nix-defexpr`, `~/.cache/nix` | `kept = "no"`; they stay `removed_by = "the person"` |

A harness's directory holds a login, which is made again in a minute, and
settings the workers can write, so it is not kept. On the hosting,
`removed_by = "uninstall"` names the city's removal from the hosting, the
act that reads the contract, and the new entries take that value of the
contract's own.

Tests in `tests/factory.rs`, reading the manifest's text with the `toml`
crate as the existing tests do:
`every_entry_says_whether_a_city_s_account_keeps_it` (each has `kept`, yes
or no); `lingering_the_port_and_the_identities_are_the_machine_module_s`;
`the_account_keeps_the_hubs_and_the_notebooks`;
`the_upgrade_s_state_is_removed_and_the_notebooks_beside_it_are_kept`
(the two entries, and that the kept one is the parent of the other);
`nothing_the_person_removes_is_marked_as_kept`;
`no_entry_names_a_shell_s_startup_file`. Update
`the_manifest_lists_every_entry_and_how_it_is_removed` for the new entries.

Verify: `cargo test --test factory`, `nix build .#checks.x86_64-linux.factory`.

Commit: `Mark each entry of the account contract as kept or not when a city leaves the hosting, and add what a hosted account holds`.

- [ ] **Step 1: write the tests**; expected: fail on the missing key and entries.
- [ ] **Step 2: change the manifest and the README's table.**
- [ ] **Step 3: run the tests and the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.2: Nix's tools within the factory's reach

**Covers:** 2

**Files:**
- Modify: `factory/weforge-supervisor.in`, `nix/gc-wrapper.sh`, `flake.nix` (the `pins` check), `tests/factory.rs`

**Brief:**

A city's account is a system account whose shell knows nothing of where
Nix is, while the definition's upgrade calls `nix-env` and `nix-store` by
name and a worker's build calls `nix`. The starter and the `gc` wrapper
therefore add the directories in which a Nix for every account keeps its
tools, at the end of `PATH`, after the account's own, as the wrapper already
adds util-linux's: `/run/current-system/sw/bin`, where NixOS keeps them, and
`/nix/var/nix/profiles/default/bin`, where the Nix project's installer does.
Where a directory does not exist the entry is inert. The machine's own Nix
is used, and none is shipped, so the tools always match the daemon they talk
to.

In `factory/weforge-supervisor.in` the inner command's `PATH="$1/bin:$PATH"`
becomes `PATH="$1/bin:$PATH:/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin"`.
In `nix/gc-wrapper.sh` the appended list gains the same two directories,
last, in that order. In the `pins` check, the wrapper's printed `PATH` ends
with them.

Tests in `tests/factory.rs`:
`the_starter_puts_nix_s_directories_after_the_account_s_own_path` (run the
starter with a stand-in `$SHELL` and `gc`, as the existing starter test
does, and read the `PATH` the stand-in saw);
`the_wrapper_puts_nix_s_directories_last`.

Verify: `cargo test --test factory`, `nix build .#checks.x86_64-linux.factory .#checks.x86_64-linux.pins`.

Commit: `Reach Nix from an account whose shell does not know it`.

- [ ] **Step 1: write the tests and the check's line**; expected: fail.
- [ ] **Step 2: change the starter and the wrapper.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: one program that stops everything of a city's

> Built smaller on 2026-12-23, in Python alone, and without the parts of the
> brief that nobody would miss: `factory/weforge-factory-stop.in` says what it does.

**Covers:** 3

**Files:**
- Create: `factory/weforge-factory-stop.in`, `tests/factory_stop.rs`
- Modify: `nix/factory.nix`, `flake.nix` (the `factory` check), `factory/manifest.toml` (no entry: the program is in the store; its `why` lines name it where a stopped city is described), `README.md`

**Brief:**

The one who runs the hosting must be able to stop a city whole without
stopping its machine, for a repair, a removal or a handover, and a plain stop
of the supervisor's unit leaves its sessions, stores and tmux server running by
design (Decisions, Gas City). The factory ships the stop as one `sh` program,
`libexec/weforge-factory-stop`, run as the city's account. The name keeps it
apart from the pack's `weforge-stop` (`src/bin/stop.rs`, tested by
`tests/stop.rs`), which stops a build.

Every tool the program runs is named by a placeholder in the template,
`@sh@` on its first line, `@systemctl@`, `@gc@`, `@tmux@`, and `@python@`,
which `nix/factory.nix` replaces with store paths by `substitute
--replace-fail`, as `nix/tools.nix` makes the `gc` wrapper; the program
never reads the caller's `PATH`. Two more placeholders are the test's seam:
`@proc@`, the directory it reads processes from, `/proc` in the build, and
`@wait@`, the most seconds each wait lasts, 120 in the build. The program
reads TOML with `@python@` and its `tomllib`, a few lines of Python given
on its command line that print the values it asks for, and never parses
TOML in `sh`. The same `@python@` does what `sh` has no builtin for: the
waits' pauses and step 3's reading of `@proc@`, so that no command falls
back to a `PATH`.

What it does, in order:

1. Reads, before anything is stopped, each registered city's path from
   `~/.gc/cities.toml`, its rigs' paths from the city's `.gc/site.toml`,
   and its tmux socket, as Decisions, Gas City gives them. A registry that cannot be read is named, and the program exits 1
   having stopped nothing.
2. Where `weforge-factory.service` is active, sends its main process one
   interrupt, `systemctl --user kill --signal=SIGINT --kill-whom=main
   weforge-factory.service`, and waits, for at most `@wait@` seconds, until
   the unit is inactive. Where the unit is inactive but programs of the
   cities still run (a plain stop left them), it starts the unit, waits, for
   at most `@wait@` seconds, until `gc supervisor status` answers, and
   interrupts it the same way. A wait that runs out is named, with what it
   waited for, and the program exits 1.
3. Checks that nothing of the cities runs: no tmux server on any of the
   sockets read in step 1, and no process of the account's own, other than
   the program itself and the processes it descends from, found by
   following each parent's pid from `@proc@/<pid>/stat`, whose working
   directory, or any argument of whose command line, is a city's or a rig's
   path or lies below it. A path lies below another when it begins with that
   path followed by `/`, so `/srv/alpha` never matches `/srv/alpha-other`.
   The program reads `@proc@/<pid>/cwd`, and `@proc@/<pid>/cmdline` split at
   its NUL bytes, for each process whose `@proc@/<pid>` the account owns.
   Anything left is named, and the program exits 1 without killing it, since
   what it found is not known to be the city's.
4. Prints one line for each city stopped, and exits 0.

It never runs `gc stop <city>`, which removes the city from the registry,
and matches nothing by name alone. Starting again is `systemctl --user start
weforge-factory.service`, after which the supervisor starts every registered
city by itself.

`nix/factory.nix` places it at `libexec/weforge-factory-stop`, not in
`bin/`. The `factory` check gains: the file exists, is executable, holds no
placeholder, and passes `shellcheck`.

Tests in `tests/factory_stop.rs` substitute the template themselves:
`@systemctl@`, `@gc@`, and `@tmux@` with stand-ins that record their
arguments; `@sh@` and `@python@` with the test environment's own `sh` and
`python3`; `@proc@` with a scratch directory in which the test writes each
process as `<pid>/cwd`, a link, `<pid>/cmdline`, its arguments joined by
NUL bytes, and `<pid>/stat`, which carries its parent's pid; and `@wait@`
with 2;
and they run the program with a scratch home holding a `cities.toml`, each
city's `.gc/site.toml` and `city.toml`:
`an_active_supervisor_is_interrupted_once_and_the_program_waits`;
`a_plain_stop_that_left_programs_is_started_and_interrupted`;
`what_is_left_is_named_and_not_killed`;
`a_process_under_a_rig_s_path_is_found`;
`a_neighboring_path_is_not_the_city_s` (`/srv/alpha-other` beside the
city `/srv/alpha`);
`the_program_and_its_parents_are_not_counted`;
`a_named_socket_is_read_from_the_city_s_settings`;
`the_socket_falls_back_to_the_workspace_name_and_then_the_directory`;
`a_wait_that_runs_out_exits_1`;
`gc_stop_is_never_called`;
`the_cities_are_read_before_anything_is_stopped`.

Verify: `cargo test --test factory_stop`, `nix build .#checks.x86_64-linux.factory`.

Commit: `Ship one program that stops everything of a city's account and nothing else`.

- [ ] **Step 1: write the tests**; expected: fail, no such program.
- [ ] **Step 2: write the program and place it in the factory.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

### Part 4: weforge-method, a city's account declared on its machine

Repository weforge-method, rig `weforge-method`, as part 3. Built by the
dispatched path: one convoy over Tasks 4.1 to 4.3 in that order, slung once
part 3 is merged. It takes the place of the old Parts 4 and 8. On WeForge's
hosting a city's machine is a NixOS machine, one city to a machine, and the
city's account is declared in that machine's configuration through the
factory's machine module, not made by an installer. What an installer's
proof on four distributions was to show is shown once, in a NixOS virtual
machine, for the one system the hosting runs. The machine module is the factory's, so the part is weforge-method's;
declaring a real city on a machine of WeForge's hosting is weforge-infra's
and is the milestone's act, not this part's. The part is done when the module declares
a city, the virtual machine's proof passes, and factory-definition's account
check still passes.

**Requirements**

1. factory-definition's machine module declares the machine's one city for
   a named person: a system account of its own with its home, lingering, its
   supervisor's port, the account contract applied, git and Dolt identities,
   and a start at boot, refusing a second city on the machine, and never
   undoing what the account changed since.
2. A NixOS virtual machine with a city declared beside an ordinary account
   shows that the city runs in its own account on its declared port, holds
   no administrator's right, and cannot read the other account's home, nor
   it the city's; that the city's stop leaves the other account's programs
   running; and that the city starts at boot.

#### Task 4.1: the module's declaration of a city

**Covers:** 1

**Files:**
- Modify: `nix/module.nix`, `flake.nix`, `README.md` (the module's options, where it lists them)

**Brief:**

factory-definition's module, `nixosModules.default`, gives the factory to
accounts that already exist, `weforge.factory.accounts = [ "<user>" ]`:
the profile set only where it does not exist, the unit linked and enabled,
lingering on, the factory's `bin` on that user's `PATH`. Keep that option as
it is. Add a second, `weforge.factory.city`, the machine's one city, `null`
by default, a submodule whose `name` is the account's:

```nix
weforge.factory.city = {
  name = "...";                 # the city's account; types.str, required
  port = 8372;                  # the supervisor's port; types.port, 8372 unless named
  git = { name = "..."; email = "..."; };    # the city's git identity; both required
  dolt = { name = "..."; email = "..."; };   # the city's Dolt identity; both required
};
```

For the city the module:

- declares `users.users.<name>` as a system account, `isSystemUser = true`,
  with `group = <name>` (declared too), `home =
  "/var/lib/weforge-factory/<name>"`, `createHome = true`, `homeMode =
  "0700"`, `shell` the system's `bash`, `linger = true`, no
  `extraGroups`, and its password locked (`hashedPassword = "!"`);
- applies the contract as for `accounts`, by the same code: the profile,
  the unit's link and its enablement, and the factory's `bin` on the path;
- writes, in activation steps run as the account, `~/.gc/supervisor.toml`
  with `[supervisor]` and `port`, and the git and Dolt identities. The steps
  depend on `users` and on nothing of the profile, so that every file is on
  disk before the account's manager starts the unit, at boot or when a
  switch restarts it. Each value is written only where it is absent, and is
  asked for and written by key, never by replacing a file: the port in
  `supervisor.toml`, read with `tomllib` through the store's `python3` and,
  only where absent, written as `port = <port>` under an existing
  `[supervisor]` header, or as a new `[supervisor]` table where the file has
  none or does not exist, `git config --file ~/.gitconfig --get` and `--add` for
  `user.name` and `user.email`, and `dolt config --global --get` and
  `--add` for `user.name` and `user.email`, so that what else a file holds,
  such as Dolt's server id in `~/.dolt/config_global.json`, stays. A rebuild
  therefore never replaces what the account changed;
- adds an assertion that `accounts` is empty when `city` is set, whose
  message says that a machine runs one city and names weforge-commons ADR
  0045, since an account given the factory runs a city of its own.

The type itself holds one city, so a second cannot be declared beside it.

The start at boot is the lingering and the unit's `WantedBy=default.target`
that factory-definition's unit already has; the module adds nothing else for
it.

Unit-level tests evaluate the module without a machine: add
`checks.x86_64-linux.module-eval`, which evaluates a NixOS configuration
with a city and asserts on the evaluated `users.users` (`isSystemUser`,
home, mode, shell, `hashedPassword`, empty `extraGroups`, linger) and
`users.groups.<name>`, and on the port written, defaulted and named; and
evaluates one with a city and an entry in `accounts` and expects the
assertion's message.

Verify: `nix build .#checks.x86_64-linux.module-eval`; then `nix build
.#account-check`, detached under the host's lock (Global Constraints).

Commit: `Declare a machine's one city and its account through the machine module`.

- [ ] **Step 1: write the evaluation check**; expected: fail, no such option.
- [ ] **Step 2: write the option and its acts.**
- [ ] **Step 3: run the check, and the account check detached**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.2: what a city declared twice keeps

**Covers:** 1

**Files:**
- Modify: `nix/module.nix`, `flake.nix` (the `module-eval` check)

**Brief:**

The module's activation runs at every rebuild of the machine. Each of its acts
for a city must be "see that this is so", true both before and after it,
and must never undo what the account changed since: the profile set only
where it does not exist (so that an upgrade the account made stands), the
port, the git identity and the Dolt identity each written only where absent,
the unit's link made only where it is missing. Task 4.1 writes its own acts
so; this task holds every act of the city's to it, factory-definition's
acts for the profile and the unit's link among them, which the city reuses.
Each act is a small `sh` step with that question first. Add to `module-eval`
a check that reads the generated activation steps, and whatever hook
factory-definition's module uses for the profile and the unit's link where
it is not an activation step, and finds, for each act, its question before
its write. The proof of the behavior on a real machine is Task 4.3's
second rebuild.

Verify: `nix build .#checks.x86_64-linux.module-eval`.

Commit: `Make each of the module's acts for a city leave what the account changed`.

- [ ] **Step 1: extend the check**; expected: fail on any act that writes unasked; where every act already asks, it passes at once, and the commit says so.
- [ ] **Step 2: rewrite each act the check names.**
- [ ] **Step 3: run the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.3: a city on a machine of its own, proven in a virtual machine

**Covers:** 2

**Files:**
- Create: `nix/checks/hosting.nix`
- Modify: `flake.nix`

**Brief:**

`packages.x86_64-linux.hosting-check`, a `nixosTest`, not an attribute of
`checks`, run detached under the host's lock (Global Constraints). One
machine, the city `alpha` declared by the module on port 18372, so that the
declared port is seen to be used, and one ordinary account `visitor`, which
runs a long `sleep` of its own throughout. The city's agents are given a
stand-in command, as factory-definition's account check gives them. The
harnesses are never logged in. The machine sets `system.switch.enable =
true`, since the test framework of the pinned nixpkgs leaves it off unless
`specialisation` is set, and the rebuild below switches the machine. As
factory-definition's Task 5.5 gives its check a second build of the factory,
the test is given, as a store path, a second build of the factory that
differs in a pack's text, since the machine fetches nothing. The test:

- **In its own account, on its port**: the supervisor's unit is active
  under `alpha` with nobody logged in; `gc supervisor status` run as
  `alpha` answers, and `ss -ltnpe` shows port 18372 held by a process with
  `alpha`'s uid alone and 8372 held by nothing.
- **The city answers from its own**: a city is made in the account as
  factory-definition's Decisions "Making a city" say, with `gc init
  --skip-provider-readiness` as its Task 5.2 runs it, under the Dolt
  identity the module wrote and with no `dolt config` by hand, and
  registered; `gc cities` (or the registry read) as `alpha` lists it.
- **No administrator's right**: as `alpha`, `id -G` holds only its own
  group; `sudo -n true` fails; and the administrator's `sudo -n -l -U
  alpha` lists no rule.
- **Neither reads the other's home**: as `alpha`, `ls`, `cat` of a file and
  `cd` into `visitor`'s home each fail with permission denied, and the same
  as `visitor` into `alpha`'s.
- **The contract and nothing else**: the home holds what the manifest lists
  and the city, compared by listing (`find ~ -maxdepth 3`) against the
  manifest's paths, as the account check compares.
- **The stop is the city's**: before it, the supervisor, the city's tmux
  server and its Dolt store are seen running, and `alpha` also runs two
  programs that are not the city's, a `sleep` started from its home outside
  the city's path and a tmux server on a socket of another name.
  `libexec/weforge-factory-stop` run as `alpha` exits 0; afterwards nothing
  of `alpha`'s city runs, while `alpha`'s own `sleep` and other tmux server,
  and `visitor`'s `sleep`, run unchanged. Then `alpha`'s unit is started,
  its city answers again, and `systemctl --user show -p NRestarts` of the
  unit is 0.
- **At boot, by itself**: the machine is restarted (`machine.shutdown()`,
  `machine.start()`); the supervisor runs with nobody logged in, and the
  city answers.
- **A rebuild leaves what the account changed**: as `alpha`, change the git
  identity, the Dolt identity and the port in `~/.gc/supervisor.toml`, and
  set the profile to the second build of the factory; switch the machine's
  configuration again
  (`/run/current-system/bin/switch-to-configuration test`); the two
  identities, the port and the profile are as `alpha` left them.

Give the test `meta.timeout` of 3600.

Verify: `nix build .#hosting-check`, detached, with its log under
`/var/mnt/scratch/light-install/`, and the log's end recorded on the task's
bead.

Commit: `Prove a city on a machine of its own in a virtual machine, in its own account and apart`.

- [ ] **Step 1: write the test.**
- [ ] **Step 2: run it detached and read the log's end**; expected: pass.
- [ ] **Step 3: commit.**

### Part 5: weforge-method, the hosting's cost per city and the documents

Repository weforge-method, rig `weforge-method`, as part 3. Worked by a
hand the Mayor charges, since one task waits on a day's time and the other
on the first city stood up by hand on WeForge's hosting, and neither is a
build: Tasks 5.1 and 5.2 in that order, after part 4's merge and after
`factory-definition`'s part 6, whose README steps and delivery document
this part rewrites. These were the old Tasks 9.1 and 9.4. A document may
claim only what a run has shown, so this part makes the measurement first
and writes the documents from it and from the first hosted city. The part is
done when the idle day's evidence is in the repository, the liaison has the
figure, and the README and the delivery document describe a hosted city as
the first one stood up by hand showed it.

**Requirements**

1. A city with a Mayor and nothing in flight is left for a full day, what it
   spent is read from the provider's own meter, and the figure, the hosting's
   cost per city at rest, is in the evidence and with the liaison before any
   text states it.
2. The README's "Planned" section and the delivery document describe how a
   city is stood up in its own account on WeForge's hosting, as the first one
   stood up by hand showed it, and claim nothing a run did not show.

#### Task 5.1: what an idle city costs the hosting

**Covers:** 1

**Files:**
- Create: `docs/evidence/light-install/idle-day.md`

**Brief:**

Each city on the hosting runs from boot, and whoever pays for a city's
subscription must know what it spends while nobody uses it. So the figure
is measured before anything states it.

What an idle city spends depends on its periodic checks and not on where it
runs, so a scratch city of the definition on WeForge's own machine serves: a
city made from the template, under a Gas City home and a supervisor's port
of its own, with a real Mayor on one provider and nothing in flight.

The provider's own meter is the source, and nothing else serves: a
harness's own count of its sessions is not what the provider charges. So
the measurement needs a day in which nothing else draws on the provider
account the city's Mayor uses. Ask the Mayor for such a window, or for an
account that has one, before starting; where the city cannot give one, this
task waits and says so, and no figure from another source is written
anywhere. In the window: read the provider's meter for the account, leave
the city for 24 hours, and read it again. `idle-day.md` holds the city's
settings, the checks that ran and how often, the two readings with where and
when each was read, and the figure as tokens and as a share of the
subscription's window.

Send the figure to the Mayor in one mail for the liaison, whatever it is,
before any document states it. A figure the liaison finds material is the
liaison's to take up with the operator, and this task then waits on the
Mayor's word.

Verify: `idle-day.md` names both readings and where each was read.

Commit: `Record what an idle city on the hosting spends in a day`.

- [ ] **Step 1: ask the Mayor for the window; start the city and take the first reading.**
- [ ] **Step 2: after 24 hours, take the second, and write the evidence.**
- [ ] **Step 3: mail the Mayor the figure for the liaison, wait for its word, and commit.**

#### Task 5.2: the README and the delivery document

**Covers:** 2

**Files:**
- Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md` (its line for the light install, where it has one)

**Brief:**

This task waits on the first city stood up by hand on WeForge's hosting,
the milestone's act, whose record the Mayor names in the charge. The README's
"Planned" section today describes an installer for a person's own Linux
machine, which the cut dropped. Rewrite it, and the delivery document, for a
reader who wants to know how WeForge's factory reaches someone: a city is
stood up for a named person in an account of its own on WeForge's hosting,
declared through the machine module (`weforge.factory.city`), one city to
a machine (weforge-commons ADR 0045), and builds
to the forge its projects name; what the account holds and keeps, by the
contract; how a city is stopped and started; and what an idle city costs,
from Task 5.1's figure. Name no client. The steps by hand that
factory-definition wrote stay, under a heading for a person who builds the
definition themselves or runs NixOS, with the module. The roadmap's line for
the light install, where it has one, says the hosted account in its place.
The documentation skill governs the writing.

Every claim is one of: a line of the hosting check's log, the first hosted
city's record, the idle day's figure, or a test at a merge. Before
committing, list each claim with its evidence in the commit's body. A claim
with none is cut.

Verify: `cargo test --test links --test pack` (the documents' links and the
pack's files), and the list in the commit's body.

Commit: `Describe a city stood up on WeForge's hosting as the first one showed it`.

- [ ] **Step 1: write the README's account, the delivery document's and the roadmap's line.**
- [ ] **Step 2: list every claim with its evidence, and cut what has none.**
- [ ] **Step 3: run the tests and commit.**

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1, weforge-commons | done |
| 2, weforge-infra | done |
| 3, weforge-method | `factory-definition`'s part 5 merged |
| 4, weforge-method | part 3 merged |
| 5, weforge-method | part 4 merged; `factory-definition`'s part 6 merged; for Task 5.2, the first city stood up on WeForge's hosting |

The edges in the store are the build's: on `factory-definition`'s part 5
and, for part 5 alone, on its part 6. The edge on `one-command` is removed
by the cut.

## What each part needs before the sling

| Part | On the rig's `main` before the sling |
| --- | --- |
| 3 | `factory-definition`'s part 5 |
| 4 | part 3 |

Each rig part's beads and build inputs are made from this plan by `gc
weforge-method derive <plan> --part <n>`, which also prints the variables
the Mayor slings with.

**The names to confirm before part 3 is slung.** The briefs of parts 3 and
4 name files of `factory-definition`'s part 5 as that plan names them
(`factory/manifest.toml`, `factory/weforge-supervisor.in`,
`nix/gc-wrapper.sh`, `nix/factory.nix`, `nix/module.nix`,
`nix/checks/account.nix`, `tests/factory.rs`) and the module's option
`weforge.factory.accounts`. Before the Mayor derives part 3's beads, a hand
reads `main` as that feature left it and amends this plan in one patch where
any of them was named otherwise. The amendment changes names and nothing of
the design. Where that feature left something this plan's design cannot
build on, the hand takes it to the Mayor instead.

## The deploy

The feature has no deploy of its own. Part 2's deploy, the factory's
releases on the seed, was made before the cut. Standing a city up on
WeForge's hosting, by declaring it in weforge-infra's configuration of the
city's machine and switching that machine, is the private-city milestone's act, which the
Mayor charges, and it uses this feature's module as Part 4 proves it.

## The completion condition, mapped

The spec's completion condition is replaced by the feature's epic brief as
the cut of 2026-12-21 left it.

| Condition | Evidence |
| --- | --- |
| a city's account is declared on a NixOS machine of its own from the definition's machine module, with its home, lingering, port, the contract applied, git and Dolt identities, and a start at boot | Tasks 4.1 and 4.2 |
| a machine declares one city and refuses a second, and the city runs in its own account, holds no administrator's right, and cannot read another account's home | Task 4.1's `module-eval`; Task 4.3's `hosting-check`, its log's end on the task's bead |
| the contract marks what a city's account keeps when the city is removed from the hosting; Nix is within reach; a city can be stopped whole | Tasks 3.1, 3.2 and 3.3 |
| the hosting's cost per idle city is measured and with the liaison | Task 5.1 |
| the README and the delivery document describe a hosted city as the first one stood up by hand showed it | Task 5.2, each claim listed with its evidence |

## Left to the builder

Within the cut and the Decisions above:

- The wording of everything a person reads, given what each message must
  say.
- The module's internals below the option the briefs give, within the
  dependency on `users` that Task 4.1 sets.
- The stop program's exact waits and its output's layout.

## Left to the Mayor

- **The edge of the build** on `factory-definition`'s part 5 and, for part
  5, its part 6; the removal of the edge on `one-command`; and the
  confirmation of names before part 3's sling (What each part needs before
  the sling).
- **Two facts for `factory-definition`, found by this plan's trial of Gas
  City and outside this plan.** With the unit as that plan has it, a
  supervisor whose port is held exits with 1 and not 3, so
  `RestartPreventExitStatus=3` stops nothing and the unit retries every five
  seconds. And a `gc` in an account with no `supervisor.toml` answers from
  another account's supervisor on the usual port. This feature plans around
  both; whether the unit should change is that feature's.
- **A day for the idle measurement** (Task 5.1): a window in which nothing
  else draws on the provider account the measured city's Mayor uses.
- **The idle city's figure** (Task 5.1) goes to the liaison, whatever it is,
  before anything states it.
- **The hosting check after the build**: the Mayor runs `hosting-check`
  when part 4's build ends and records its log's end on the part; it is a
  heavy job under the host's lock.
- **Standing the first city up**, the milestone's act, and naming its record
  in Task 5.2's charge.
- **The cut's two answered questions**, which reach this plan again only as
  an amendment if the operator corrects the liaison's answers: (a) the main
  city's Radicle node is left to the work that builds its move; and (b) the
  handover owed to a client's city that leaves is charged, from the old
  Part 5's design, when the first client's leaving is near.
- **The plan's rig**, `/var/mnt/scratch/light-install/trial/`, and the
  trials' records beside it are scratch, kept for the old Tasks 9.2 and 9.3
  and the old Part 8, which the cut removed; the Mayor can free the rig. The
  trials' records under `/var/mnt/scratch/light-install/plan/` back What the
  trials settled and are kept until the feature closes.
- **A finding this feature does not meet**: that a factory installed
  elsewhere gets Dolt's default log level. The setting is each city's
  store's, and the module makes no city, so it is the city template's or the
  first run's.

## Library

The Library section and The review's round below are records of the plan before the cut of 2026-12-21, kept as they were; the parts, tasks and sections they name beyond Parts 1 to 3 are the old ones, which the cut removed or replaced.

The need: how to structure and test a program that performs privileged,
hard-to-reverse acts on a machine, so that every act is recorded before it
is made, an interrupted run is finished by a second run that compares the
record with the machine, and all of it is tested without administrator
rights against a stand-in for the machine and by cutting the run after
each act, answered as techniques with their preconditions, to settle the
plan's code structure and its tests.

The reference library was read, by a delegated reading at the depth of a
technique. The record holds the passages cited, at
`pentaxis93-library: citations/weforge-method/2026-12-05-light-install.md`.
Where this plan's judgment rests on a passage, the text says so by the
passage's number in the record, as "(library record, 2)", and the judgment
is the plan's own. The spec's Library section names the record of its own
reading, which answers part of this need; where this plan cites that
record it says "the spec's" before the number.

The library held nothing adequate on four of the plan's questions, and the
record lists the terms searched for each: how to choose the points at
which a run is cut, and how to kill a program after each of its steps;
how to test a shell script's refusals without administrator rights; what
a record of a machine leaves out, and why; and how a more privileged
program safely copies files that a less trusted one wrote, links, special
files and git repositories among them. What this plan says on those is its
own, from the trials.

The record lists four corrections to the catalogue.

## The review's round

The plan was read three times by a model of another family (Codex,
gpt-6-astra at high effort, read-only, from the repository's checkout),
since its author is a Claude model: once as a draft, before the trials'
section and Tasks 7.2 and 7.3 were written; once whole; and once more
for the changes the second reading led to. Each time the reader had the
spec and the plan and none of the author's context.

**The draft's review, 2026-12-11**: 17 findings, 2 blockers, 12 major, 3
minor. All were taken.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | A linked worktree's working files were lost at the handover | the walk reports a linked work tree by its pointer, and its files are archived under `worktrees/` (Task 5.2) |
| 2 | A release could be followed before its closure was checked | a release is `made`, and only then named pending, once every path is checked and rooted (Decisions; Task 7.5) |
| 3 | The cuts missed the interval between the key and the administrator's copy | the key is two things in the receipt, with inner cuts and one recovery both directions call (Tasks 4.5 and 5.7) |
| 4 | Two administrator's runs could write over one another's receipt | one lock, taken before the receipt is read (Decisions; Tasks 4.2 and 6.4) |
| 5 | A cut upgrade could stay stuck, or leave the command behind | the upgrade is one reconciliation that every run begins with, and the command's thing names the release whose copy it holds (Task 7.5) |
| 6 | A rollback that waits was taken as done | `previous` and `pending_how` in the receipt; a rollback is pending until the profile is at its target (Task 7.5) |
| 7 | A second run chose new ports | a port is chosen once and reused from the receipt (Tasks 4.4 and 4.5) |
| 8 | The receipt and the kinds could not hold what later tasks needed | `left` on any thing, a release's own mark, `make` given the receipt, more fixtures (Tasks 4.1 and 4.3) |
| 9 | A Dolt identity set in part could lose a value the person had | each of the two values is set, recorded and unset by itself (Tasks 4.6 and 5.6) |
| 10 | `status` without a password could not read the account's profile | it reads the profile only as administrator and says so otherwise (Task 7.4) |
| 11 | The signing check spoke for sessions it had not asked | new sessions and running sessions are reported apart (Tasks 4.6 and 7.4) |
| 12 | The proof's second release would not make the definition upgrade | it has a revision of its own and a file that marks it (Task 8.2) |
| 13 | The machine's record took in files that no comparison can hold still | it walks persistent file systems only, and fails on a type it does not know (Task 8.1) |
| 14 | The idle figure could come from a source the spec excludes | the provider's own meter, or no figure (Task 9.1) |
| 15 | The published proof would be older than the program's last change | part 9's order: the two runs that need a login, then the proof from `main` (Tasks 9.1 to 9.3) |
| 16 | The static command's check took the store's prefix for a dependency | it refuses a hashed store path and allows the bare prefix (Task 3.4) |
| 17 | The clean install's scenario asked the opposite of the spec's `--yes` | corrected (Task 8.3) |

**The whole plan's review, 2026-12-12**: 20 findings, 4 blockers, 14
major, 2 minor. Nineteen were taken as given and one in part.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | The check that no rule of `sudo` names the account asked the account, and a setting of `sudo`'s can hide a rule from it | the administrator lists the account's rules, with the person's own listing as the control, and the account's `sudo -n true` must fail (What the trials settled; Tasks 4.7, 7.4 and 8.3) |
| 2 | The terminal's check let a caller with no controlling terminal hand its terminal down | the line also refuses a terminal among its streams where it has no controlling terminal; run again under `dash` and `bash` (Task 4.7) |
| 3 | The test for a Nix in use let a person's store path with no root be deleted | taken in part: the test stays the spec's, a profile or a root, with the shared default profile and other running programs added to it; paths with no root go with Nix, counted and said before the one question, since on a new key every worker's build leaves them (What the trials settled; Tasks 5.4, 5.5 and 6.5; Left to the Mayor) |
| 4 | Joining whatever group the daemon admits could give the account that group's other rights | `nix-users` and no other group (What the trials settled; Tasks 4.7 and 6.3) |
| 5 | A scheduled job could start a program of the account's after the stop | the stop expires the account, and the removal deletes its schedules (Decisions; What the trials settled; Tasks 4.3, 5.1 and 8.7) |
| 6 | The lock's open file could reach a worker, and the last acts had no lock | closed in every child that is not the administrator's, and handed on by number to the command's copy (Decisions; Tasks 4.2, 5.5, 6.4, 6.5 and 7.6) |
| 7 | `sudo weforge status` had the administrator run a file that may be in the person's home | `weforge status --all` runs the installer program by its store path (Tasks 7.4 and 8.3) |
| 8 | A cut after Nix's own undoing skipped what it leaves | the `nix` kind's question has `Partly`, and the removal keeps a copy of the installer until it is done (Tasks 5.5 and 6.5) |
| 9 | The fresh machine's checks of Nix ran before the receipt was read, and refused a run that should resume | the receipt is read first (Tasks 6.2 and 6.5) |
| 10 | The stop disabled the units, which removes the links the start needs, and a second stop needed a manager that was gone | on a new key the units stay enabled and a stopped account is stopped again without its manager; on the person's own identity the start links again (Decisions; Task 5.1) |
| 11 | No rule covered a cut between `useradd` and the reading of the uid | the `uid` is empty until read back, and the account's question covers the interval (Tasks 4.1 and 4.3) |
| 12 | The comparison of references assumed every path names itself | references are written and compared exactly as Nix records them (Decisions; What the trials settled; Task 6.1) |
| 13 | A derivation in the statement would be built, and its outputs are not listed | a statement that lists a derivation is refused (Decisions; Task 6.1) |
| 14 | The password was asked for before the consent, against the spec's order | it is asked for once, after the consent, and the checks that need it are made then, before anything changes (What the trials settled; Tasks 6.2 and 6.4; Left to the Mayor) |
| 15 | Git's cleaned environment made the identity's reading and writing impossible | the identity names its file (Global Constraints; Tasks 4.4 and 4.6) |
| 16 | The script rooted a release before it wrote it, and its receipt writes were not flushed | the release is written as intended first, and the script's writes are flushed as the library's are (Task 6.4) |
| 17 | The script's receipt left out keys the library requires | every intent carries every key, an unknown value empty, and the receipt the script leaves is read by the library in the script's own test (Tasks 4.1 and 6.4) |
| 18 | The install with `--yes` and no terminal could not give `sudo` a password | it is run where `sudo` asks for none, and refused where it asks (Task 8.3) |
| 19 | The proof's evidence could outlive a change to the command | the evidence names the store paths of what a release is made of (Task 9.3) |
| 20 | A home whose access list names only its owner was refused | the list's entries are read, and a list that cannot be read is said not to be shown closed (What the trials settled; Task 6.3) |

**A third pass, 2026-12-12**, read only that round's changes, for
whether each finding was met and whether a change had broken something
else: 6 findings, 1 blocker, 4 major, 1 minor, all taken.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | With the password asked for after the consent, a rule that `sudo` lists only once it has the password went unseen | the rules are read again after the password, and a rule found then is shown and consented to before anything changes (Tasks 6.3, 6.4 and 8.4) |
| 2 | A baseline of Nix written on a resumed run could take in what the person had added meanwhile | nothing is written down: what is Nix's own is read from the first generation of its default profile (What the trials settled; Tasks 4.1, 5.5 and 6.4) |
| 3 | The removal of Nix asked its question after the tools it needs were gone, and took a cut undoing for a cut install | the removal has three stages recorded in the receipt, the question asked while Nix is whole (What the trials settled; Tasks 4.1, 5.5, 6.5 and 8.6) |
| 4 | The kept installer's entry, once `removed`, could not be made again | a thing that is `removed` is intended anew by a later `ensure` (Tasks 4.1 and 4.3) |
| 5 | An upgrade of a stopped factory would start what the stop ended | a stopped factory is not upgraded, rolled back or reconciled until it is started (Tasks 5.1, 7.5 and 8.7) |
| 6 | The receipt's table did not let the script write a key it did not yet know | that key is gone with the baseline (Task 4.1) |

The changes made for the third pass were not read again from outside:
the plan's author checked them against the spec and ran the nine parts
through `derive --dry-run`.
