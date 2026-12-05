# The light install: implementation plan

Date: 2026-12-05. Status: **a draft, stopped at a seam on 2026-12-05** by the
Mayor's word that the city has no room for design work this week. It is not
yet a plan: its parts are outlined and not written as tasks, two of its
trials have not run, `gc weforge-method derive` has not read it, and it has
had no review. [Where the draft stands](#where-the-draft-stands) says what is
settled, what is open and what comes next, for the session that takes it up.
Slug: `light-install`. Home: weforge-method, the factory's repository.

**Spec:** `docs/superpowers/specs/2026-12-04-light-install-design.md` (weforge-method), cited as "the spec".

## Where the draft stands

Done: the spec, the feature's brief, `factory-definition`'s plan and the
state of its parts, and weforge-commons' planning routine were read whole;
the reference library was read for the plan's own techniques; and four
readings and trials ran. Their results are on the city's host under
`/var/mnt/scratch/light-install/plan/`: `command-and-infra.md` (the present
`weforge` command, its release practice, and how the seed serves releases),
`gascity.md` (the supervisor's port, what a Gas City home is, how everything
is stopped), `radicle.md` (a key made unattended, a node on loopback, the
handed-back home, signing with an unlocked key) and, private, the library's
record in draft.

Not done, in the order to take them up:

1. **The rig of clean machines.** `/var/mnt/scratch/light-install/trial/`
   holds the four distributions' cloud images (Ubuntu 26.04, Debian 13,
   Fedora 45, Arch of 2026-12-01), QEMU, a key and `bin/vm`. Its `RIG.md`
   says what of it works and what was never validated. Finish it first.
2. **The two trials on the rig**, whose briefs are written at
   `/var/mnt/scratch/light-install/plan/briefs/`: `account-crossing.md`
   (making and removing the account; SELinux; the crossing for `run` and
   `shell`; acts as the account; `stop` and `start`; sudo's checks; the
   person's home) and `nix.md` (the Nix project's installer, what it
   fetches and what it leaves when cut at each of its acts; a
   distribution's own Nix; the fetch by a statement; the removal of exactly
   the listed paths). Neither has started. They settle most of the spec's
   "Left to the plan".
3. **The plan itself**: the Decisions below completed from the trials, each
   part written in the form `derive` reads, with its requirements and its
   tasks' briefs, tests and `Verify:` lines.
4. **`gc weforge-method derive <plan> --part <n> --dry-run`** for every
   part, since all three repositories are rigs.
5. **The library's record** for this plan, by a patch to the library, and
   this plan's Library section.
6. **The plan's own review, the outside review and its round**, then the
   patch that carries the spec and the plan to `main`, the close of the
   finding on Dolt's home with the merge commit, and the one mail to the
   Mayor.

## Settled so far

Each is the planning hand's decision within the spec, and stands unless a
trial or the review moves it.

### The seam with `factory-definition`

**This feature's parts carry the definition's additions and the account
contract's changed lines; `factory-definition`'s plan is not amended.** Its
plan is approved and its parts' beads are made. Its account check and the
install beside Babbie's tools prove the contract as that plan has it. The
additions (the node's unit, the installer program, the factory's verbs, the
receipt's form, Nix's tools within reach, the stop, the supervisor's port,
the mark on each entry) have no reader until an installer exists, and each
is proven by this feature's own tests. Amending a plan on the release's
route to carry them would widen it and delay it for nothing it uses.

**The build's dependency in `factory-definition` is its part 5**, "the
factory and its upgrade": the factory output, the supervisor's unit, the
account contract, the machine module and `gc weforge-method upgrade`. On
2026-12-05 nothing of it is on `main`; parts 3 to 6 of that plan are open,
unslung and in one chain. Its part 6 writes the README's steps by hand and
the delivery document that this feature's last part rewrites, so that last
part follows part 6 as well.

**The build's other dependency is the move of the `weforge` command** (the
spec's seam 8), a feature of its own that is not yet opened. What this
feature expects of it, for its handover: the command's crate in this
repository, in a Cargo workspace with the pack's crate; the Hub's verbs
under `hub`, with the carrying lines the spec's reading 17 gives; a
top-level `status` that says where the Hub's went; and the command still
buildable as one self-contained file for x86-64 Linux. The research found
that the command's crate does not build outside the Hub's workspace: it
needs three of the Hub's crates and a build script that reads the
workspace's root. How the move meets that is the move's.

### The code's shape

- **One library crate holds the receipt, the machine's interface and every
  act**, in the workspace beside the command's crate. Two programs link it:
  the installer program, `libexec/weforge-install` in the factory, and the
  command, which is static. Rust, as weforge-commons' ADR 0014 has it; the
  script is POSIX `sh`.
- **Decisions return acts, and one narrow interface applies them.** Every
  run, a first or a second, begins by reading the receipt and the machine,
  changing nothing, and yields the acts still to make (library record, 5
  and 8). The interface is "run this program as this identity with this
  environment", a few file operations and the clock.
- **The tests' stand-in for the machine holds state**, so that a second run
  sees what a first left, and the tests assert on that state and on the
  receipt, not on which calls were made (library record, 8 and 10).
- **Every act is written as "see that this is so"**, each kind of thing has
  a question to ask of the machine that is true both before and after its
  act, and a thing found that the receipt does not list as the install's is
  refused and never adopted (library record, 1, 5 and 6).
- **The cut points are two for every act**: after the intent is written and
  before the act, and after the act and before its mark (library record, 2
  and 3). A test cuts at each, then runs again, once to finish and once
  with the undoing. The undoing and the uninstall are journaled in the same
  receipt and are cut and resumed likewise (library record, 4). The library
  held nothing on choosing cut points; this list is the plan's own.
- **The receipt is rewritten whole and atomically at each mark**, in a
  subset of TOML with one string value to a line: a header (the person, the
  form, the state, the release in use and the one pending), a table for
  each release fetched, and a table for each thing made with its kind, what
  identifies it and its state. The script writes and marks it with `printf`
  and `awk`; the program's tests read receipts the script's functions wrote,
  and the script's tests read the program's.
- **The administrator's last acts of an uninstall are made by a copy of the
  command taken from the store.** Before the acts that remove the store,
  the installer program copies the command from the store path the receipt
  lists into the install's directory, as the administrator's, and runs it;
  that copy removes the packages, Nix, the kept copy of the key, the placed
  command and, last, the receipt and its directory with itself. So nothing
  the administrator runs is ever taken from the person's home, and a second
  run finds either the store's program, that copy, or only a directory the
  script removes.
- **The signers are one file of the repository**, in OpenSSH's
  allowed-signers form with the namespace `weforge-factory`, from which the
  script and the command are built. It is empty until the release's feature
  fills it, and a script or a command built from an empty one refuses every
  statement and says that no release exists. The proof's builds take a
  test's key in its place.

### From the Gas City reading and trial (`gascity.md`)

- **The supervisor's port** is read from `supervisor.toml` in the Gas City
  home alone, as `[supervisor]` with `port`; there is no flag and no
  variable. Every `gc` call of the account reads the same file. The install
  writes it before the account's first `gc` call: without it, a `gc` in a
  second account answers from the first account's supervisor on the usual
  port, which the trial saw. The port is chosen below 32768. The
  administrator learns that the usual port is held, and by which account,
  from the kernel's own table of listening sockets.
- **A held port makes the supervisor exit with 1, not 3**, so the unit's
  `RestartPreventExitStatus=3` does not stop a retry every five seconds.
  The install therefore checks the port before it starts the unit. Whether
  the unit should change is `factory-definition`'s; this plan reports it to
  the Mayor.
- **"A Gas City home of the person's own" is tested as: `~/.gc` exists.**
  Reading commands create nothing there.
- **Stopping everything, on the person's own identity**: one interrupt
  signal to the unit's main process (`systemctl --user kill --signal=SIGINT
  --kill-whom=main weforge-factory.service`), which ends sessions, stores
  and tmux and exits with success, so that the unit does not restart. A
  plain stop of the unit, and `gc supervisor stop` through the definition's
  wrapper, leave them running by design. `gc stop <city>` also removes the
  city from the registry and is not used. Where a plain stop already left
  programs running, `stop` starts the unit, waits, and interrupts it. What
  runs is verified by the registered cities' and rigs' paths, so that the
  person's own node and their own tmux are never matched.
- **`start` brings everything back by itself**: the supervisor restarts
  every registered city.
- **What Gas City leaves outside the home**: its directory under the
  runtime directory, tmux's sockets under the temporary directory, and a
  few named files there, listed in the results. They are "what the account
  owns in the system's temporary directories".
- A scratch city's default pool agent starts the real harness, so every
  scratch city of the proof gives it a stand-in command.

### From the Radicle trials (`radicle.md`)

- **The key is made** with the factory's `rad auth --alias <login>` under an
  empty passphrase, no key agent and a `umask` of 077. The identity is
  checked from the private key itself (`ssh-keygen -y`), never from the
  public file beside it, which a worker can replace. The handover's page
  gives `ssh-keygen -p` as the command that gives the key a passphrase.
- **The node** runs as `radicle-node --force --listen 127.0.0.1:<port>`
  with `RAD_HOME` set, which is what keeps it in the account's home; its
  control socket is inside that home. Its settings, written by the install,
  make its peers static and its connections empty, since a fresh node
  otherwise dials public bootstrap nodes. A held port fails the start, so
  the install finds a free one first and writes it to the receipt.
- **The handed-back Radicle home** is made as the spec says and the trial
  showed: the two key files, settings written afresh, each repository a
  fresh bare one with every ref fetched by git's own transport, the
  node's policies read as data and replayed. Planted configuration and
  hooks did not run. Two things the plan adds from the trial: the fetch
  names its own `upload-pack` with the refs unhidden, because a planted
  setting otherwise drops refs silently, and the comparison of refs after
  the fetch is required and not a courtesy; and patches and issues appear
  only after the caches are rebuilt, which the page tells the person, with
  the commands.
- **On the person's own identity, a session signs when it inherits the
  socket of a key agent that holds the key.** The node itself never uses
  the agent. "Can the factory sign" is answered without side effect by
  asking the agent whether it holds the key. Reading commands succeed
  whatever the key's state and answer nothing. How the socket reaches a
  user service on each system is not yet tried; it goes to the rig.
- **That the factory's tools work with the person's node** is checked by
  the node's answer to a status request and a settings request. Only one
  version of Radicle was at hand, so no pair of versions was tried.

### weforge-infra's part is more than a path

The seed's web server matches the present command's path alone, and so do
the publisher, the rules that hold the release record, and the procedure's
document. The part therefore: serves `/releases/weforge-factory/` as plain
text from the same directory; teaches the record and the publisher a second
product with its own files (the script, a release's statement and its
signature, the pointer to the newest) and its own signature namespace;
writes the procedure; and, in a deploy task, records, deploys and publishes
one candidate that holds the script alone, built from weforge-method's
`main`, and fetches it from the public address. A candidate never becomes
the newest and never replaces the unversioned script.

### The proof's machines

Layer 2 runs each distribution's published cloud image under QEMU inside the
builder, with the guest's network cut to the one forwarded port, driven
over SSH by `sh` and, where a terminal is needed, `expect`. The rig is its
prototype. Each image is pinned by address and SHA-256 in one file, and a
script refreshes the pins at a release; Arch keeps its dated images only
for some months, so its pin fails first and the refresh is routine. A
distribution's own Nix package, for the runs "with Nix already there", is
fetched with its dependencies by the same pins and installed from files.

Layer 3's first run is made in a machine of the rig with its network on, by
a hand; how a harness login reaches it is the operator's act or the
operator's decision, and is put to the Mayor. Its second run is a scratch
city on WeForge's own machine.

## Parts, as outlined

Not yet in the form `derive` reads. All three repositories are rigs.

1. **weforge-commons**: the record that amends ADRs 0019, 0033 and 0025, at
   the next free number at the build. One task. Waits on this plan's merge
   alone.
2. **weforge-infra**: the path served; the record and the publisher; the
   procedure's document; and the deploy task that publishes the candidate,
   which waits on part 6.
3. **weforge-method, the definition's additions**: the contract's changed
   lines and its mark on each entry; the node's unit; Nix's tools within
   the factory's reach; the stop; the supervisor's port; the command built
   as a self-contained file and shipped in the factory; the signers' file.
4. **weforge-method, the receipt and the installer program**: the crate and
   the receipt's form; the machine's interface and its stand-in; placing on
   a new key; the key and the node; placing on the person's own identity;
   the command placed or updated, the checks of its own work and the
   closing words; the undoing, the second run and the cuts.
5. **weforge-method, the uninstall and the handover**: the stop and its
   check; the packing and its three rules; the Radicle home made anew and
   the page; the move, the check and the failure that leaves the account
   whole; the removal, the last acts and the uninstall on the person's own
   identity.
6. **weforge-method, the script and the statement**: the statement's form,
   its check and a release made for a test; the script's generation and its
   checks of the machine; the form and its checks; the consent and the
   administrator's part; the script's tests at every merge.
7. **weforge-method, the factory's verbs and the upgrade**: the verbs with
   no factory; `start`, `stop`, `run` and `shell` with the crossing;
   `status`; `upgrade` and its rollback; `uninstall`.
8. **weforge-method, the machine proof**: the harness, the pins and the
   record of a machine; the scenarios of the spec's layer 2, in groups; the
   four systems.
9. **weforge-method, the runs, the documents and the record**: layer 2's
   runs from `main`, layer 3's two runs, the README and the delivery
   document as the runs showed them, the pack's record. A hand's.

Parts 3 to 9 wait on both dependencies and follow one another in that
order.

## Library

The need: how to structure and test a program that performs privileged,
hard-to-reverse acts on a machine, so that every act is recorded before it
is made, a second run finishes an interrupted one, and all of it is tested
without administrator rights against a stand-in and by cutting the run after
each act, answered as techniques with their preconditions.

The reference library was read, by a delegated reading at the depth of a
technique. The record is drafted and is not yet in the library; its place
will be `pentaxis93-library: citations/weforge-method/2026-12-05-light-install.md`.
Where this plan's judgment rests on a passage, the text says so by the
passage's number, and the judgment is the plan's own. The spec's Library
section names the record of its own reading, which answers part of this
need.
