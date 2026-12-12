# The light install: implementation plan

Date: 2026-12-05, finished on 2026-12-12. Status: planned by the planning
hand, alone, from the spec approved on 2026-12-05; reviewed by the hand and
three times by a model of another family, whose findings are taken in (The
review's round). Slug: `light-install`. Home: weforge-method, the factory's
repository (weforge-commons ADR 0024).

> **For agentic workers:** Parts 1 to 8 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries its brief, and the brief is
> read with this plan's Global Constraints, Decisions and What the trials
> settled; nothing else of the plan is needed. Part 9 is worked by a hand, and the deploy by the Mayor.
> Steps use checkbox (`- [ ]`) syntax.

**Goal:** a person who is an administrator of their own Linux machine pastes
one line from the site and has WeForge's factory installed, on a new key in
an account of its own or on their own Radicle identity in their own account;
`weforge uninstall` removes it and leaves the machine as it was, with their
key and their work in their hands; `weforge upgrade` moves it to a release a
signed statement names; and every claim the documents make about it is shown
by a run on each of the four systems the release names.

**Architecture:** a short POSIX `sh` script checks the machine, verifies the
release's signed statement, asks once, installs Nix where it is absent and
fetches the factory from the release's cache, path by path against the
statement's hashes. It then hands over to the installer program, a Rust
program shipped inside the factory, which places the factory in the form the
person chose, and which the uninstall and the upgrade run again. One library
crate holds the receipt, the statement, the machine's interface and every
act; the installer program and the `weforge` command both link it. Every act
is written to the receipt before it is made and marked after, every run
begins by comparing the receipt with the machine, and a second run finishes
what a first left. The same library is tested at every merge against a
stand-in for the machine that holds state, cut after every act, and on four
clean machines under QEMU, with no network, as named outputs of the flake.

**Tech Stack:** Rust 1.98.1 (weforge-commons ADR 0014), in a new crate of the
repository's workspace, with `ssh-key` (the statement's signature and a
key's identity) and `sha2` and `tar` (the handover) beside the workspace's
`clap`, `serde` and `serde_json`; POSIX `sh` with `awk`, checked by
`shellcheck` and run under `dash` and `bash`, for the script, which exists
before Nix and before any program of the factory's can run (the spec's
Approaches); Nix flakes, nixpkgs 26.05; OpenSSH signatures in the namespace
`weforge-factory`; the Nix project's installer; systemd user units,
`loginctl`, `sudo` and the system's account tools on the person's machine;
QEMU with KVM for the machine proof; Gas City 1.5.1, bd 1.3.2, Dolt 2.6.2
and Radicle 1.10.3 as the definition pins them.

**Spec:** `docs/superpowers/specs/2026-12-04-light-install-design.md` (weforge-method), cited as "the spec".

## Global Constraints

Every dispatched task's brief includes these.

- **Where the code is.** After the feature `one-command` the repository is a
  Cargo workspace that holds the pack's crate at its root and the `weforge`
  command's crate. This plan writes the command's crate as `<command>/`,
  since that feature's design places it; What each part needs before the
  sling gives the path. This feature's own crate is `install/`, package
  `weforge-install`, a member of that workspace. The definition's sources
  are `nix/` and `factory/`, as `factory-definition`'s plan lays them out.
- **Building and checking.** On WeForge's machine `cargo` is the
  compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/light-install/target`. A tool call ends
  after ten minutes, so `nix flake check` and every `nix build` of the
  factory are started detached (`setsid -f nohup <command> </dev/null
  >/var/mnt/scratch/light-install/<task>.log 2>&1`) and read from the log's
  end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available. The repository's `Checks:` line, which publish's preflight
  runs, is `nix flake check`. A task's own verification runs the smaller
  checks it names, each with `cargo clippy --workspace --all-targets -- -D
  warnings` and `cargo fmt --check`.
- **No test changes the machine it runs on.** No test at a merge runs
  `sudo`, makes an account, writes outside its own temporary directory, or
  reaches the network. The library is tested against the stand-in (Decisions,
  The stand-in). The script is tested with its tools replaced by stand-ins on
  a `PATH` the test builds, under `env -i`. What needs a real machine is the
  machine proof's, in part 8, in a virtual machine.
- **Nothing a worker could have written is run by the administrator or by
  the person.** Code that runs as the administrator takes every program
  from a store path the receipt lists or from the system's own directories
  on a `PATH` it sets itself, never through a home, a profile or the
  caller's `PATH`. It reads a home only by acts made as that home's account,
  follows no link there, and runs no repository's hooks or configuration.
  Each brief that touches a home says how it keeps this.
- **Git is always run cleaned.** Every `git` call of the installer program
  has `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null`,
  `GIT_TERMINAL_PROMPT=0` and `GIT_NO_REPLACE_OBJECTS=1`, and no
  `GIT_SSH_COMMAND`, `SSH_ASKPASS`, `GIT_ASKPASS`, `GIT_EDITOR`, `GIT_DIR`,
  `GIT_WORK_TREE`, `GIT_CONFIG_PARAMETERS` or `GIT_CONFIG_COUNT`. The
  one use of git that is not a repository's, reading or setting an
  identity, names its file itself (`git config --file <home>/.gitconfig`)
  under the same environment, and runs in no repository.
- **No key, passphrase or token appears** in any argument, fixture, log,
  commit, bead, mail or report. A test's key is made by the test in its
  temporary directory, and a fixture's signature is committed without the
  private key that made it. The city's and the rigs' scopes are public: every
  bead, mail, patch, commit message and report names the feature by its
  slug, `light-install`, never by a store ID.
- **Words the person reads** are plain American English (weforge-commons ADR
  0037), one sentence for a refusal that says what was found and what to do
  (the spec's What the person is told). A test asserts the facts a message
  must carry, not its whole wording.
- **Records.** A decision about the pack is a record in weforge-method's
  series, Proposed until a release contains it, naming no model or version;
  its number is the next free one in `docs/adr/` at the build. Historical
  records under `docs/evidence/` and `docs/superpowers/` keep their words.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no single task's tests exercise by
themselves; each line's test is in the task named.

1. **Nothing is adopted.** An account, a group, a home's directory, a
   profile or a command that the receipt does not list as the install's is
   refused and never taken over, on a first run and on a second (Tasks 4.3
   and 4.8).
2. **The intent first.** A cut between an act and its mark, in either
   direction, never makes a thing twice and never loses one, for every
   kind, in an install, an uninstall and an upgrade (Tasks 4.8, 5.7 and
   7.5).
3. **One key.** No sequence of cuts and second runs makes a second key, and
   no undoing or uninstall removes the administrator's copy before the
   person holds the key (Tasks 4.5, 5.5, 5.7 and 6.5).
4. **The administrator never opens the account's home.** Every read of it
   is a command run as the account; the real machine's own file operations
   refuse a path under it (Task 4.2).
5. **What a worker planted does not run.** A hook, a setting, a link, a
   named pipe, a trigger in a database and a unit left to start later are
   each planted and each neither followed nor run (Tasks 5.2, 5.3 and 8.7).
6. **Two readers, one answer.** The script and the library read the same
   receipts and refuse the same statements, from one set of fixtures
   (Tasks 6.1, 6.3 and 6.4).
7. **The version shown is the version installed.** A pointer that moves
   between the person's part and the administrator's changes nothing
   (Tasks 6.4 and 7.5).
8. **The profile is followed one way.** Wherever a worker points it,
   nothing found there is run by the administrator or the person, and the
   command is never replaced by an older copy at a worker's doing (Tasks
   7.5 and 8.3).
9. **By path, never by name.** On the person's own identity, the stop and
   its check end and match nothing of the person's own: their node, their
   tmux, their stores (Task 5.1).
10. **A place that existed is not touched.** On the person's own identity
    the uninstall leaves, byte for byte, every place the receipt recorded
    as there before, and unsets a Dolt identity only where it set one (Task
    5.6).
11. **A refusal changes nothing.** Every refusal of the script's is
    followed by a comparison of the whole tree, at a merge and on the four
    systems (Tasks 6.2, 6.3 and 8.3).
12. **The stand-in refuses what it does not know.** A command line the
    library builds wrongly fails a test at a merge, and what the stand-in
    assumes of a real tool is shown on the four systems (Tasks 4.2 and
    8.8).

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Where a decision rests on a passage of the reference
library, it says so by the passage's number in this plan's record (Library),
and the judgment is the plan's own.

### The seams with other features

- **`factory-definition` (the spec's seam 1): this feature's parts carry the
  definition's additions and the account contract's changed lines, and that
  feature's plan is not amended.** Its plan is approved and its parts' beads
  are made. Its account check and the install beside the system's tools
  prove the contract as that plan has it. The additions have no reader until
  an installer exists, and each is proven by this feature's own tests.
  Amending a plan on the release's route to carry them would widen it and
  delay it for nothing it uses. Part 3 holds the additions.
- **The build's first dependency is `factory-definition`'s part 5**, "the
  factory and its upgrade": the `factory` output, the supervisor's unit and
  its starter, the account contract `factory/manifest.toml`, the machine
  module, and `gc weforge-method upgrade`, which takes the store path of a
  built factory. On 2026-12-11 it is open and unslung, behind that plan's
  parts 3 and 4. Part 9 of this plan also follows that plan's part 6, which
  writes the README's steps by hand and the delivery document that part 9
  rewrites.
- **The build's second dependency is the feature `one-command`** (the
  spec's seam 8), which moves the `weforge` command into this repository.
  It is opened, its edge to this feature's build is placed, and its design
  has not begun. What this feature needs of it is in What this plan asks of
  `one-command`; its paths reach the briefs through What each part needs
  before the sling.

### The code's shape

- **One library crate, `install/`, holds the receipt, the statement, the
  machine's interface and every act.** Two programs link it. The installer
  program, `weforge-install`, is this crate's binary; the factory ships it
  at `libexec/weforge-install`, on no session's path. The command links the
  library for the factory's verbs, and is built static, so that it runs
  before the store exists and after it is gone. The library therefore
  depends on nothing that needs a C library of the system's or a program of
  the store's at link time.
- **Decisions return acts, and one narrow interface applies them.** Every
  run, a first or a second, begins by reading the receipt and the machine,
  changing nothing, and yields the acts still to make (library record, 5 and
  8). The interface is the trait `Machine`: run this program as this
  identity with this environment; a few file operations on the
  administrator's own places; the clock; and a cut point. Everything that
  knows a system tool's command line is in one module for each kind of
  thing, above that trait.
- **Every act is written as "see that this is so"**, and each kind of thing
  has a question to ask of the machine that is true both before and after
  its act: is this there, as the receipt describes it (library record, 1 and
  6). A thing found on the machine that the receipt does not list as the
  install's is refused and never adopted (library record, 5).
- **Each entry of the receipt has three states**: `intended`, written
  before the act; `made`, written after it; `removed`, written after its
  removal. The receipt's own state, `installing`, `installed` or
  `uninstalling`, says which direction a run is going. An entry `intended`
  whose thing is there, or `made` whose thing is gone, is the trace of a cut
  between an act and its mark, and the kind's question resolves it (library
  record, 2 and 3). An undoing is an uninstall of what the receipt lists,
  journaled in the same receipt (library record, 4).
- **The cut points are two for every act**: after the intent is written and
  before the act, and after the act and before its mark (library record, 2).
  The library calls `Machine::cut(name)` at each. The stand-in stops the run
  at the cut a test chooses. In the product the call does nothing. A build
  with the cargo feature `proof`, which only the machine proof's factory is
  built with, counts the cuts it passes against a number in the file
  `/var/lib/weforge-factory/cut` and kills its own process at that one,
  which is how the proof kills an install after each act in turn on a real
  machine without knowing the acts' names. The proof's generated script
  counts its own cuts the same way, from the variable `WEFORGE_PROOF_CUT`,
  and hands what is left of the count to the program in that file; the
  product's script reads neither.
- **A kind whose act is several commands is cut between them too.** Making
  the account is a group, an account, a home and a lock; each such kind
  calls `cut` between its commands, writes each as "see that this is so",
  and has a question that holds from every one of those points, so that a
  second run in either direction, finishing or undoing, starts from
  whatever the first left.
- **One administrator's run at a time.** Every administrator's run that
  changes anything holds one lock, `/var/lib/weforge-factory/lock`, a file
  of the administrator's with mode 0600, so that no other account can
  hold it, taken with `flock`
  before the receipt is read and held to the run's end: the script's
  administrator's part takes it and hands its open file to the program it
  starts, and the program and the command's copy take it where they are
  started alone. A run that cannot take it at once stops and says that
  another install, upgrade or uninstall is running. So two runs never both
  pass a check and then write over one another's receipt. The lock's open
  file is kept from every process that is not the administrator's: it is
  closed in each child that runs as the account or the person, and it is
  passed on, by its number, only to the administrator's own next program
  (the installer program from the script, the command's copy from the
  installer program), so that the lock is never dropped between them and
  never held by a worker. A start or a
  stop on the person's own identity is the person's own act, writes
  nothing in the receipt, and holds no lock.
- **The stand-in for the machine holds state** (library record, 8 and 10):
  accounts, groups, files with their owner and mode, lingering, units,
  running programs, listening ports, the store's paths and roots. It
  interprets the command lines the library issues against that state, and
  refuses a program or a flag it does not know, so a wrong command line
  fails a test at a merge. Tests assert on the state and on the receipt, not
  on which calls were made. What the stand-in cannot show is that the real
  tools behave as it models them, and that is what the machine proof is for
  (library record, 9).

### The line form, the receipt and the statement

- **One line form serves the receipt and the statement.** Both are read by
  the script, in `awk`, and by the library, so both are written in a subset
  of TOML small enough that the two readers cannot disagree: a line is
  blank, a comment that begins `#`, a table header `[name]`, an array
  table header `[[name]]`, or `key = "value"`. Keys match
  `[a-z][a-z0-9_]*`, table names `[a-z][a-z0-9_]*`, and a value is a basic
  string in which only `\\` and `\"` are escapes and no control character
  appears. Every value is a string, numbers too. A line outside this form
  makes the whole file unreadable, and a reader that cannot read a receipt
  or a statement stops. The library reads and writes the form with its own
  code and not a TOML library, so that it accepts nothing the script's
  reader would not.
- **The receipt** is `/var/lib/weforge-factory/receipt.toml`, mode 0644,
  the administrator's, rewritten whole at each mark: written to
  `receipt.toml.new` in the same directory, flushed, and renamed over. Its
  top level holds `form_version = "1"`, `person` (the login name),
  `person_uid`, `person_home`, `form` (`new-key` or `own-identity`), `state`,
  `in_use`, `previous`, `pending` and `pending_how` (versions, empty when
  there is none; below),
  `system` (the tested system's name, or `untested`), `nix_bin` (the
  directory that holds the machine's `nix-store`), `key_identity` (on a new
  key, once the key is made, as `did:key:...`), and, on the person's own
  identity, `radicle_profile` and `passwordless_rule` (the rule of `sudo`
  the script found, or empty). Then one `[[release]]` for each release
  fetched, with `version`, `store_path`, `root`, `statement_date` and its
  own `mark`; and one `[[thing]]` for each thing made, with `kind`, `id`,
  `mark` and the keys its kind needs. The kinds and their keys are in Task 4.1's table. An
  account's entry names its account in `id`, so the form admits a second
  account.
- **The statement** is `statement.toml` in the same form, with the OpenSSH
  signature `statement.toml.sig` beside it, made with `ssh-keygen -Y sign -n
  weforge-factory`. Top level: `form_version = "1"`, `version`, `revision`
  (40 hex), `date` (UTC, `YYYY-MM-DDTHH:MM:SSZ`), `factory` (the factory's
  store path), `size` (the bytes of every path's contents, summed),
  `cache` (the cache's address), `cache_key` (its public key, in Nix's
  form) and `nix_minimum`. One `[nix_installer]` with `version`, `url` and
  `sha256`; that installer takes nothing further from the network (What
  the trials settled, The Nix project's installer), so the form names no
  further file. One `[[path]]` for each store path the factory needs
  to run, the factory's own among them, with `store_path`, `nar_hash`
  (`sha256:` and the hash in Nix's base 32), `nar_size` and `references`
  (the store paths it refers to, separated by one space, exactly as Nix
  records them: a path that refers to itself names itself, and one that
  does not, does not). No listed path is a derivation: a name that ends
  `.drv` is refused, since asking Nix for a derivation would build what
  it describes. The list is closed: every reference of a listed path is
  a listed path.
- **A release is `made` only when its whole closure is in the store,
  checked against the statement's hashes, and rooted.** Until then it is
  `intended`, and nothing follows the profile to it. `in_use` names the
  release the receipt holds as running; `previous` the one before it, which
  a rollback returns to; `pending` a release the administrator has
  authorized the factory to move to and whose move is not yet taken up,
  with `pending_how` saying whether by `upgrade` or by `rollback`. Only a
  release that is `made` is ever named in any of the three.
- **Versions** are `X.Y.Z` and, for a candidate, `X.Y.Z-rc.N`, with no
  leading zeros, as weforge-infra's record has them. They are ordered by
  their numbers, and a candidate is older than its release. "Older than" in
  the spec's refusals is this order.
- **The signers are one file of the repository**, `factory/signers`, in
  OpenSSH's allowed-signers form, each line `weforge-factory
  namespaces="weforge-factory" <key type> <key>` under a comment naming
  whose key it is. The script and the library are built from it. It holds no
  signer until the release's feature names them, and a script or a program
  built from an empty file refuses every statement and says that no release
  exists yet. The proof's builds take a test's key in its place.
- **Two readers check a statement, by the same cases.** The script verifies
  with the machine's `ssh-keygen -Y verify -I weforge-factory -n
  weforge-factory`. The library verifies in its own code with the `ssh-key`
  crate, since after the install nothing of the machine's is relied on.
  One directory of fixtures, `install/tests/fixtures/statements/`, holds the
  cases of the spec's Layer 1 (a good statement, a bad signature, another
  namespace, a signer the file does not name, an older version, a line
  outside the form, an open list), and the script's tests and the library's
  tests both read it.

### What the administrator's side runs

- **The script** sets `PATH=/usr/sbin:/usr/bin:/sbin:/bin` as its first
  act, in both of its parts, and calls every tool by name on that path. It
  finds `nix-store` in the directory it recorded as `nix_bin`.
- **The installer program** runs the factory's own tools by their path
  beside it: it is at `<factory>/libexec/weforge-install`, and `git`, `rad`,
  `radicle-node`, `gc`, `curl` and the shell's tools are in `<factory>/bin`.
  It runs the system's tools (`groupadd`, `useradd`, `usermod`, `userdel`,
  `groupdel`, `passwd`, `install`, `loginctl`, `systemctl`, `pgrep`,
  `pkill`, `find`, `rm`, `getent`, `sudo`, and `crontab`, `atq` and `atrm`
  where the system has them) by name on the same fixed `PATH` as the
  script, and Nix's by `nix_bin`. It never resolves a program through a
  home, the profile or the caller's `PATH`.
- **The command** finds the receipt, and runs the installer program by the
  store path the receipt lists for the release in use. Where it must act as
  administrator it runs `sudo` with that path, and no rule is written.
- **The administrator's last acts of an uninstall are made by a copy of the
  command.** Before the acts that remove the store, the installer program
  copies the command from `<factory>/libexec/weforge` into
  `/var/lib/weforge-factory/weforge`, the administrator's, and runs it with
  the hidden verb `finish-uninstall`. That copy removes the packages, Nix,
  the kept copy of the key, the placed command and, last, the receipt and
  its directory with itself. So nothing the administrator runs is ever
  taken from the person's home, and a second run finds the store's
  program, that copy, or only a directory that the script removes.

### Gas City (trial and source, 2026-12-05)

- **The supervisor's port** is read from `supervisor.toml` in the Gas City
  home alone, as `[supervisor]` with `port`; there is no flag and no
  variable, and every `gc` call of the account reads the same file. The
  install writes it, as the account, before the account's first `gc` call
  and before the unit is enabled. Without it a `gc` in a second account
  answers from the first account's supervisor on the usual port, 8372,
  which the trial saw.
- **On a new key the factory's supervisor always has a port of its own**:
  the first free one from 18372 upward, below 32768, free meaning that no
  row of `/proc/net/tcp` or `/proc/net/tcp6` in the listening state holds
  it on any address. The spec gives the factory another port where a Gas
  City of the person's own holds the usual one; giving it one always also
  keeps the usual port free for a Gas City the person starts later, and
  costs nothing, since every `gc` call of the account reads the file and the
  first run reads the port from the receipt. On the person's own identity
  the usual port is taken when it is free and the next free one above it
  when it is not, since that account's Gas City is the factory.
- **A held port makes the supervisor exit with 1, not 3**, so the unit's
  `RestartPreventExitStatus=3` stops nothing and the unit would retry every
  five seconds. The install therefore settles the port before it starts the
  unit, and `status` reports a unit that keeps restarting
  (`systemctl --user show -p NRestarts`).
- **"A Gas City home of the person's own" is: `~/.gc` exists.** No reading
  command of `gc` creates it, and every command that makes an account a
  Gas City user does.
- **Stopping everything of a factory's**: one interrupt signal to the
  unit's main process, `systemctl --user kill --signal=SIGINT
  --kill-whom=main weforge-factory.service`, sent once, which ends every
  city's sessions, stores and tmux server and exits with success, so the
  unit does not restart. A plain stop of the unit, and `gc supervisor stop`
  through the definition's wrapper, leave them running by design, and `gc
  stop <city>` removes the city from the registry and is never used. Where
  a plain stop already left programs running, the stop starts the unit,
  waits until it answers, and interrupts it. What still runs is found by
  the paths of the registered cities and their rigs and by each city's tmux
  socket name, read from `~/.gc/cities.toml` before anything is stopped, so
  that the person's own node, tmux and stores are never matched.
- **`start` brings everything back by itself**: the supervisor starts
  every registered city.
- **What Gas City leaves outside the home**: its directory under the
  account's runtime directory, a tmux socket for each city under
  `/tmp/tmux-<uid>/`, and a few files under `/tmp` named `gc-*`. With the
  harnesses' own files there, they are what the account owns in the
  system's temporary directories.
- A scratch city's default pool agent starts the real harness, so every
  scratch city of the tests and the proof gives its agents a stand-in
  command.

### Radicle (trials, 2026-12-05)

- **The key is made** by the factory's `rad auth --alias <login>` with
  `RAD_PASSPHRASE` set and empty, no `SSH_AUTH_SOCK`, standard input from
  `/dev/null` and a `umask` of 077, as the account. Its identity is derived
  from the private key itself and never read from the public file beside it,
  which a worker can replace: the library parses the key with `ssh-key` and
  encodes `did:key:z` and the base 58 form of the bytes `0xed 0x01` and the
  32 bytes of the public key.
- **The node** runs as `radicle-node --force --listen 127.0.0.1:<port>`
  with `RAD_HOME` set, which is what keeps it in the account's home; its
  control socket is inside that home, so it meets no other node. Its
  `config.json`, written by the install, has `"peers": {"type": "static"}`
  and `"connect": []`, since a fresh node otherwise dials public bootstrap
  nodes. `--force` takes over a socket a killed node left, without which the
  unit would fail at every restart. The port is the first free one from
  18776 upward, found as the supervisor's is, and written to the receipt.
  A port is chosen once: a later run reuses the port the receipt holds and
  looks for a free one only where the receipt holds none, since on a
  second run the port is held by the factory itself.
- **The handed-back Radicle home** is made as the trial made it: the two
  key files; `config.json` written afresh with the alias and the seeding
  policy read from the account's as data and validated; each repository of
  the node's storage as a fresh bare repository made with `git init --bare
  --template=`, into which every ref is fetched over git's own transport
  with `--upload-pack='git -c transfer.hideRefs=!refs -c
  uploadpack.hideRefs=!refs upload-pack'`, because a planted setting
  otherwise hides refs with no error; `HEAD` read as data; and the node's
  seeding and following policies read as data and replayed with the
  factory's `rad` on the new home before any node has run on it, where the
  trial found the replay to succeed offline. The comparison of every ref
  with the source's after the fetch is required. Planted configuration and
  hooks did not run in the trial.
- **Reading the node's policies as data** takes a reader of SQLite, and the
  factory ships one for this alone: `libexec/weforge-sqlite3`, run as the
  account on the policies database opened read-only and immutable with
  untrusted schema, printing rows as JSON, each of which the library
  validates before it replays it.
- **Patches and issues** appear on a handed-back home only after their
  caches are rebuilt (`rad patch cache --storage`, `rad issue cache
  --storage`). The page tells the person, with the commands.
- **That the factory's tools work with the person's node** is checked by
  `rad node status --only nid`, whose exit status says whether the node
  runs, then `rad node config`, which decodes a whole reply, then a
  comparison of the node's identity with the profile's. Only one version of
  Radicle was at hand, so no pair of versions was tried; the check is what
  stands between an install and a pair that does not work.


### The handover and the uninstall

- **The packing runs as the account, and the administrator reads nothing
  of the home.** The installer program starts itself again as the factory's
  account, by its store path, to walk, archive and fetch; the
  administrator's side makes the directory the packing writes into, puts
  its own copy of the key there, and afterwards sees that the result holds
  plain files and directories alone before it gives it to the person.
- **A repository's commits are handed back as one bundle, and its working
  files as one archive beside it.** The bundle is made from a fresh
  repository into which every ref was fetched over git's own transport, so
  no directory of git's from the account reaches the person. The archive
  holds the work tree without anything of git's, which keeps what was
  uncommitted and what git did not yet track, ignored files among it, since
  no command may ask the repository which files it ignores. A detached
  head, of the repository or of a worktree, is fetched by its commit so
  that work on no branch is not lost.
- **A handover has no size limit.** The uninstall measures what it will
  pack before it changes anything, says how much room the kept directory
  needs, and stops for want of it. On one file system the move is a rename
  and the room is needed once; across two, the handover is copied as the
  person and the room is needed in both until the source is removed.
- **A harness's own directory is not handed back.** It holds a login,
  which is made again in a minute, and settings the workers could write
  that would run in the person's own sessions if copied there. The page
  says so. The account contract marks it accordingly (Task 3.1).
- **A handover that fails is removed, and the account stays whole.** A
  later uninstall packs anew under a new time. Once the account is gone the
  kept directory is the only copy and nothing removes it.
- **The kept directory's name** is `weforge-factory-kept-<YYYYMMDD-HHMMSS>`
  in UTC, never an existing path.
- **A stop on a new key stays a stop across a restart, and nothing of the
  account's starts by itself until `start`**: the account's lingering is
  turned off, so that no manager of its starts at boot, and the account
  is set as expired, so that nothing the system launches for an account
  on a schedule (a `cron` job, an `at` job, a manager) is launched for
  this one. The units stay linked and enabled in the home throughout:
  with no manager they start nothing, and disabling them would remove the
  links `start` needs. `start` clears the expiry and turns lingering on
  again. The receipt's `lingering` thing stays `made` through a stop,
  since it is the install's to remove; `status` reads the machine for
  whether the factory is stopped. On the person's own identity the stop
  disables the factory's unit, which removes its links, and `start` links
  it from the profile again, enables it and starts it, the same three
  acts by which the install placed it.

### On the person's own identity

- **How the factory's sessions reach the person's unlocked key.** A
  session signs where its process has the socket of a key agent that holds
  the key, and a session takes that variable from the supervisor's
  environment at the session's start (the trial of 2026-12-11). The install
  stores no passphrase, makes no copy of the key and changes nothing of the
  person's session. Instead `weforge start`, typed in a shell where the
  key is unlocked, passes that shell's `SSH_AUTH_SOCK` to the factory's
  unit alone, by a drop-in in the person's runtime directory, which is gone
  at their logout, and restarts the supervisor, which keeps its sessions.
  A unit that started by itself at login has the variable only where the
  person's session manager gives it to every service. `status` says
  whether the factory can sign and, where it cannot, to run `weforge
  start` from such a shell. A key without a passphrase needs none of this.
- **The spec's one mention of `weforge check`** is read as `weforge
  status`, the verb its table of names gives; no verb `check` is added.

### The proof and its runs

- **Layer 2's machines** are each distribution's published cloud image,
  pinned by address and SHA-256 in one file, run under QEMU with KVM
  inside the builder, the guest's network restricted to one forwarded
  port, driven over SSH by `sh` and, where a terminal is needed, `expect`.
  The plan's rig is the prototype. A script refreshes a pin by hand at a
  release; Arch keeps its dated images for some months only, so its pin
  goes first and the refresh is routine.
- **Each group of scenarios is a derivation of its own**, so that one can
  be built again alone, and a system's proof gathers them. The groups that
  cut a run after every act take hours.
- **Layer 3's first run** is made by a hand in a machine of the plan's rig
  with its network on, installed by this installer; the harness login is a
  person's act, asked for through the Mayor. **Its second run** is a
  scratch city of the definition on WeForge's own machine, left for a day.

## What the trials settled

The spec left to the plan what only a machine could answer. The plan's
trials ran on 2026-12-05 and 2026-12-11 on WeForge's machine: Gas City and
Radicle in scratch homes on the host, and the rest in clean virtual
machines of the four systems, made from each distribution's published
cloud image: Ubuntu 26.04 (systemd 259, sudo-rs 0.2.13, AppArmor), Debian
13 (systemd 257, sudo 1.9.16), Fedora 45 (systemd 262, sudo 1.9.17,
SELinux enforcing) and Arch (systemd 262, sudo 1.9.17, neither). What
Gas City and Radicle showed is in Decisions. This section holds the
rest, as the commands and facts the briefs use. "Seen" means run on the
systems named; what was reasoned and not run says so, and What no trial
ran lists what the machine proof of part 8 is the first to show. The
trials' own records, scripts and logs are scratch files on WeForge's
machine under `/var/mnt/scratch/light-install/plan/`
(`account-crossing.md`, `nix.md`, `nix-fedora.md`, `agent-socket.md`,
`gascity.md`, `radicle.md`); this section is the lasting record.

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
  `/usr/bin/bash` on Arch. `/bin/bash` exists on all four, and the
  crossing's shell is the account's.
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
  through the crossing. The order above is the one that ended everything,
  in under ten seconds.
- `userdel` removes the group of the same name with the account; the
  library still asks `getent group` afterwards and runs `groupdel` where
  it is left.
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
  whether the account is valid before it launches anything; the acts the
  installer program makes as the account do not ask, and still work.
  The removal also deletes the schedules themselves, which `userdel`
  leaves on some systems. The expiry and the two removals are the
  plan's, reasoned and not run; part 8 shows them with a job planted to
  run across the handover.

**What each system keeps afterwards**, which is the spec's seventh
reading for the account and the content of part 8's files of admitted
differences:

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
--reuid --regid --init-groups --reset-env env -i ...`; the library makes
the same three calls itself in the child. With `XDG_RUNTIME_DIR` set,
`systemctl --user` reached the account's manager on all four, with
SELinux enforcing and without D-Bus: `link` of a unit by its absolute
path, `enable`, `enable --now`, `daemon-reload`, `start`, `is-active`,
`stop`, `disable`, `show-environment` and `is-system-running` all exited
0, and the files they made were the account's. Without the variable every
one fails with `Failed to connect to user scope bus`.
`DBUS_SESSION_BUS_ADDRESS` is not needed and is not set, since on Debian
no such socket exists. `systemctl --user disable` also removes the link
that `link` made. These acts work only while the manager runs; with the
account stopped they fail, so they are made only on a factory that is
not stopped: by the install, by the start once it has brought the
manager back, and by an upgrade, which refuses a stopped factory.

### The crossing

One form met the spec's needs on all four, and it uses nothing but
`sudo`, `env`, `sh` and `bash`:

```sh
sudo -H -u weforge-factory /usr/bin/env -i \
  HOME=/var/lib/weforge-factory/home USER=weforge-factory LOGNAME=weforge-factory \
  SHELL=/bin/bash XDG_RUNTIME_DIR=/run/user/<uid> PATH=<the factory's path> \
  TERM=<the person's> LANG=<the person's> [LC_...=<the person's>] \
  /bin/sh -c '<the terminal's check>; cd "$HOME" && exec "$@"' sh <the person's terminal> <program> [<argument>...]
```

`weforge shell` is the same with `/bin/bash -l` as the program. The
trial ran it with `env` and `sh` found by name and without the
terminal's check, which the plan added afterwards. Seen on all four:

- The system asks for the person's password as its own settings have it,
  and no rule is needed.
- Only the variables listed arrive. The person's `SSH_AUTH_SOCK`,
  `GH_TOKEN`, `XAUTHORITY`, `DBUS_SESSION_BUS_ADDRESS`, `SSH_*` and
  `HOME`, and `sudo`'s own `SUDO_*`, do not.
- Arguments arrive as they were given: spaces, quotes, `$HOME`, `*` and
  `;id` are data. The exit status comes back. A pipe into the command and
  a file as its output both work.
- In the shell: the window's size, job control, an interrupt (status 130)
  and `exit 5` (status 5) all work.
- `systemctl --user` works inside, through the runtime directory given.
- With the account stopped, the crossing runs the program and starts
  nothing of the account's.

What the form does not give by itself:

- **The terminal of its own is `sudo`'s doing, and a setting can take it
  away.** With `use_pty` in force, which is the default of sudo 1.9.14
  and later and of sudo-rs and is written out in Ubuntu's and Debian's
  `/etc/sudoers`, the command runs on a terminal `sudo` makes, and
  nothing in the account could read or write the person's: a line typed
  after the command ended reached the person's own shell every time, a
  leftover process that tried `/dev/tty` got `No such device or address`,
  and `dev.tty.legacy_tiocsti` is 0 on all four. With `Defaults !use_pty`
  the command has the person's own terminal (seen on Ubuntu and Fedora).
  So the crossing checks the machine as it is configured, each time: the
  command passes the number of the person's controlling terminal, and the
  line run as the account compares it with its own before it runs
  anything (The terminal's check, below).
- **A program that detaches inside the crossing outlives it**, under the
  account's uid, in the person's own login session and not under the
  account's manager. `systemctl stop user@<uid>` does not end it; the
  kill loop by uid does. This is why the stop ends by uid.

Forms tried and set aside: `sudo -i -u` leaves the runtime directory
unset and lets `SUDO_*`, `XAUTHORITY` and `LC_ALL` through.
`systemd-run --machine=<account>@.host --user` needs a service for its
terminal that only Arch has installed, needs D-Bus, and on Debian
started the stopped account's manager. `run0` exists only from systemd
256, cannot keep a detached child, and on Debian also started a stopped
manager. `systemd-run --uid` as a system service works everywhere but
cannot take the account's session settings together with children that
outlive it, and on Fedora cannot write to a file the person names as
output.

**The terminal's check.** The seventh field of `/proc/self/stat`, the
fifth after the command's name, is the number of the process's
controlling terminal, and 0 where it has none. The person's side reads
its own. The account's side reads its own and refuses, with status 97
and before it runs the program, where the two are equal and not 0: then
`sudo` put no terminal between them. It refuses as well where it has no
controlling terminal and one of its three streams is a terminal, since
`sudo` makes a terminal of its own only for a caller that has one, and a
caller without one would pass its terminal straight through. The line
that does this is in Task 4.7, written with the shell's own words alone
and run by `/bin/sh`, so that nothing a worker can replace takes part in
it. The script runs the same line as the account `nobody`, once it has
the person's consent (The checks of `sudo`), and the install runs the
whole crossing at its end. The line itself was run on a pseudo-terminal on WeForge's
machine, under `dash` and `bash`. On Fedora, with sudo 1.9.17, the numbers were as the check
needs them: a command under `sudo` had another terminal's number than
its caller, with a pipe as its input and with its output captured as
well, and with `Defaults !use_pty` it had its caller's.

### Stop and start

On a new key, after the supervisor is interrupted (Decisions, Gas City),
the stop ends the account whole by the first five lines of the account's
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

### The checks of `sudo`

sudo 1.9 and sudo-rs answered every check below with the same exit
status and with different words, so the script reads the status alone.

| The question | The check | The answer |
| --- | --- | --- |
| Can the person act as administrator, and as another account? | `sudo -l -u nobody true >/dev/null`, at which the system asks for the password where it needs one | exit 0; 1 for a person who is no administrator, and for one whose rule names the administrator alone |
| Is a terminal put between? | then the crossing's line, run as `nobody`: `sudo -u nobody /usr/bin/env -i HOME=/ /bin/sh -c <line> sh <the script's terminal> /bin/sh -c :` | exit 0; 97 where `sudo` put none between |
| Would `sudo` ask for a password now? | `sudo -n true` | exit 0 where it would not |
| Without a password? | `sudo -k -n true` | exit 0 only where no password is needed |
| By which rule? | `sudo -n -l`, the lines that hold `NOPASSWD:` | the rule as the system prints it; no file is named |
| Does any rule name the factory's account? | as administrator, `sudo -n -l -U <account>`; and, acting as the account, `sudo -n true` | the listing holds no rule; the second exits 1 |

- **`sudo` cannot say whether a person is an administrator without
  asking for their password**: without one, sudo 1.9 answers an
  administrator and a stranger alike. So the first two checks cannot be
  made before the person has been shown the plan without asking for the
  password twice, and the script makes them at its step 5, after the
  consent: the first is where the password is asked for, once, and it,
  the second and the start of the administrator's part follow within a
  moment, for which `sudo` remembers the password on that terminal. All
  three still come before anything is changed. A system set to remember
  nothing asks at each, as its settings have it. Before the consent the
  script checks only what needs no password: that `sudo` is there, and,
  with the third check, that a run with no terminal will not need one.
- `-k` together with a command ignores what `sudo` remembers for that
  command alone and forgets nothing, so the check for "without a
  password" is not satisfied by a remembered password and does not make
  the person type theirs again.
- A rule that frees single commands leaves that check at 1 and still
  shows in the listing. The script names such a rule as what it is,
  commands the account may run as administrator without a password, and
  does not judge them. A setting of `sudo`'s can keep the listing from
  a person until they have given their password, while a rule of theirs
  needs none; so the script reads the listing again once `sudo` has the
  password, and shows what it then finds before anything changes.
- The last check reads the administrator's own listing of the account's
  rules, and does not ask the account, because whether an account may
  list its rules without a password is a setting of `sudo`'s (`listpw`)
  and says nothing sure about what it may run. A rule shows in a listing
  as a line that begins, after its spaces, with `(`; both programs print
  rules so. The same listing is made for the person first, as the
  control: it must hold such a line, since the person is an
  administrator, and where it does not, this `sudo` cannot list another
  account's rules and the check says that it could not be made. The
  trials ran the listings for the caller's own rules, on both programs;
  the form with `-U` was not run.
- With no terminal at all, `sudo` that needs a password exits 1 and the
  script's own shell goes on, so the script checks the status of every
  `sudo` it runs.
- The script never hands `sudo` a password. On Arch three wrong ones
  locked the account out of `sudo` for ten minutes.
- The administrator's part arrives on a pipe (`admin_program | sudo sh -s
  -- <arguments>`). On all four the password was asked at the terminal,
  the arguments arrived whole, quotes among them, the inner `/dev/tty`
  opened and read a typed line, and the output reached the person.
- Acting as the person from the administrator's part is `setpriv
  --reuid=<uid> --regid=<gid> --init-groups --reset-env`, which is in
  `/usr/bin` on all four.

### The person's home

The test, which reads modes and names and enters nothing:

1. The home's mode gives others read or search (`stat -c %a`, the last
   digit not 0 or 2): open to every account.
2. The middle digit gives the group read or search, and the home's group
   holds an account other than the owner, counting the members `getent
   group` lists and every account whose own group it is (`getent
   passwd`, by the group's number): open to those accounts, which are
   named.
3. `ls -ld` shows a `+` after the mode: the home has an access list, and
   the middle digit is its mask, which only bounds what the list gives.
   Where the mask gives neither read nor search, the list gives nothing.
   Otherwise the entries decide, read with `getfacl -p -c`: the home is
   open where an entry for a named account or a named group, or the
   owning group's entry where that group holds another account, has read
   or search within the mask, and closed where none has. `getfacl` is on
   Arch alone of the four as shipped. Where the list cannot be read, the
   home is not shown to be closed, and the script stops and says that,
   with the same one command.

Search without read counts as open, since a path that is known can then
be entered. The test was right in every case made on the systems it ran
on, and an account made for the purpose could enter exactly the homes it
called open. The default home is 0750 with a group of the person's own
on Ubuntu and 0700 on the other three, so a fresh machine passes. The
one command that closes a home is `chmod 700 <home>`; it also closes the
access list's case, since it sets the mask to nothing. The access list's
cases ran on Ubuntu, Fedora and Arch, and not on Debian; the trial's
script treated every list with such a mask as open, and the reading of
the entries is the plan's.

### SELinux and AppArmor

No system needs a rule for the account or its home, so the receipt has
no kind for one and the home stays at `/var/lib/weforge-factory/home`.
On Fedora 45 with SELinux enforcing, the home made by the sequence above
has the type `var_lib_t`, which is the policy's default for the place
(`restorecon -Rvn` would change nothing); the account's manager and its
services run as `unconfined_t`; and a unit linked from outside the home,
a unit file written into the home and a program kept in the home all
started, restarted and ran with no denial in the audit log. On Ubuntu no
denial of AppArmor's concerned the account, its manager, its units or
its home. Debian's AppArmor was not looked at, and Arch has neither.

### What "Nix is present" means

The script looks for `nix-store` in `/nix/var/nix/profiles/default/bin`,
`/usr/bin` and `/usr/local/bin`, in that order; the directory that holds
it is the receipt's `nix_bin`.

| Found | It is | The script |
| --- | --- | --- |
| no `nix-store`, no `/nix`, no `/etc/nix`, no group `nixbld` | no Nix | installs it |
| `nix-store`, and `nix-daemon.socket` or `nix-daemon.service` active | Nix with a daemon | uses it as it is and changes nothing of it |
| `nix-store`, and neither unit active | Nix without a daemon | stops; on Arch, whose package starts none, it names `systemctl enable --now nix-daemon.socket` as the person's own act; on Fedora, whose package's daemon does not start under SELinux as shipped, it says that |
| no `nix-store`, and any of `/nix`, `/etc/nix` or the group | the remains of a Nix | stops and names what it found |

Both units are asked because each system has one of them active: the
Nix project's installer activates the socket and starts the service on
demand, while Ubuntu's and Debian's packages keep the service running and
their socket's unit reads `inactive`. The administrator's part repeats
the fourth row with what only it can see (`/root/.nix-profile`,
`/root/.nix-defexpr`, the units' links under `/etc/systemd/system`)
before it installs anything, so that whatever the Nix installer makes is
the install's to remove. The version is the first number of two or three
parts in the output of `nix-store --version`, compared part by part.
The recipes below ran on Nix 2.26.3, 2.35.4 and 2.36.0, so a release's
statement names `2.26.3` as its `nix_minimum` until a trial shows an
older one.

Each system's own Nix, for a machine that has it already and for the
proof's scenarios with a Nix that was found:

| | Ubuntu 26.04 | Debian 13 | Fedora 45 | Arch |
| --- | --- | --- | --- | --- |
| Package and version | `nix-bin`, `nix-setup-systemd` 2.34.3 | the same two, 2.26.3 | `nix` 2.35.6, which brings `nix-core`, `nix-daemon` and 20 more | `nix` 2.36.0 |
| Tools | `/usr/bin` | `/usr/bin` | `/usr/bin` | `/usr/bin` |
| A daemon after its install | yes | yes | no: both units disabled, and with SELinux enforcing the socket does not start | no: both units disabled |
| Who may reach the daemon | members of `nix-users` | members of `nix-users` | everyone, where it runs (seen with SELinux set permissive) | everyone, once it runs |
| `trusted-users` | `root` | `root` | `root` | `root` |
| Features on by default | none | none | `nix-command`, `flakes` | none |
| To fetch, for a machine with no network | 20 packages, 18.5 MB | 24 packages, 16.4 MB | 23 packages, 8 MB | 28 packages, about 18 MB |

Because three of the four do not turn the new command line on, the script and
the library use Nix's classic commands (`nix-store`, `nix-env`,
`nix-hash`), which need no feature, and pass
`--extra-experimental-features nix-command` on the two readings that
have no classic form, `nix config show` and `nix store info`.

### The daemon and whom it admits

Nix's settings alone give the wrong answer: on Ubuntu and Debian
`allowed-users` is `*` and an account outside `nix-users` is still
refused, by the mode of the socket's directory. So the checks read both.

- **Can this account use the daemon now** (the person, on their own
  identity): `[ -w /nix/var/nix/daemon-socket/socket ]`, which is true
  only where the account can search the directory and write the socket,
  and `allowed-users` holds `*`, the account's name, or `@` and a group
  of the account's. With `allowed-users` naming others, a member of the
  right group is connected and then dropped (`Connection reset by peer`,
  seen on Ubuntu and Arch), which is why the setting is read as well.
- **Could a new account use it** (on a new key, before the account
  exists): `stat -c '%a %G' /nix/var/nix/daemon-socket`. Where others may
  search the directory, as with the Nix project's installer (0755, the
  socket 0666) and on Arch, it can, as it is. Where only the group may,
  the group is `nix-users` (0770 `root:nix-users` on Ubuntu and Debian)
  and `allowed-users` holds `*` or `@nix-users`, it can after joining
  that group, which the receipt's `membership` then records. `nix-users`
  is the one group the account ever joins: it is the group Nix's own
  packaging makes for this and nothing else, while a group of another
  name may carry rights the installer cannot know, a way to the
  administrator's among them. Any other group, and named accounts alone,
  stop the script, which says which.
- **Would Nix trust it**: `trusted-users` holds `*`, the account's name,
  `@weforge-factory`, or `@` and the group it would join. Then the script
  stops. A `trusted-users` line replaces the default, so each entry is
  read as written.
- The two settings are read with `<nix_bin>/nix
  --extra-experimental-features nix-command config show <name>`, and
  where that Nix has no `config show`, from `show-config`.
- **Shown at the install's end**: as the account, `<nix_bin>/nix
  --extra-experimental-features nix-command store info` prints `Trusted:
  0`. An untrusted account got that line on all three Nix versions; a
  trusted one got `Trusted: 1` on Arch.

### The Nix project's installer

On 2026-12-11 the newest release of `NixOS/nix-installer` was 2.35.4, of
2026-10-23, which installs Nix 2.35.4:
`https://github.com/NixOS/nix-installer/releases/download/2.35.4/nix-installer-x86_64-linux`,
34,381,594 bytes, SHA-256
`60f39200fc2690bcf4da7ba3f8b2e4dee0118f487bc9f41cd4e153d1a02dce77`. A
release's statement names the installer its own proof ran.

- **It fetches nothing.** Nix and the certificates are inside the
  program, and no option replaces them. A trace of every network call of
  a whole install on a machine with its network on showed none. So the
  statement names the installer and its hash and nothing further, and the
  form has no table for further files.
- **The command line**: `<the kept copy> install linux --no-confirm
  --no-modify-profile`, 21 to 26 seconds on Ubuntu. With
  `--no-modify-profile` no file of any shell's is made or changed; the
  installer's own closing test then warns that a login shell does not
  find `nix` and still exits 0, which is the state the spec asks for.
- **What it makes outside `/nix`**: the group `nixbld` (30000) and the
  accounts `nixbld1` to `nixbld32` (30001 to 30032); `/etc/nix/nix.conf`
  and `/etc/nix/nix.custom.conf`; the links
  `/etc/systemd/system/nix-daemon.service`, `nix-daemon.socket` and
  `sockets.target.wants/nix-daemon.socket`, and `/etc/tmpfiles.d/nix-daemon.conf`;
  `/root/.nix-profile` and `/root/.nix-defexpr/channels`. Inside `/nix`
  it keeps its own receipt, `/nix/receipt.json`, and a copy of itself,
  `/nix/nix-installer`. On Fedora, with SELinux enforcing, it has an
  eighth act, after the settings and before the units: it writes
  `/usr/share/selinux/packages/nix.pp`, loads it as the policy module
  `nix` (`semodule --install`) and relabels `/nix`. The module gives
  file contexts for paths under `/nix` and nothing else. With it, the
  install took 29 seconds, and everything the factory needs of this Nix
  worked with no denial in the audit log: an account of the system's
  own reached the daemon untrusted, set a profile in its home under
  `/var/lib`, and ran a program from that profile in a unit of its own
  manager; the administrator fetched by a statement and registered a
  root.
- **The Nix it leaves**: tools in `/nix/var/nix/profiles/default/bin`
  and on no shell's path; the daemon's socket open to every account
  (`allowed-users = *`), `trusted-users = root`; the feature
  `nix-command` on and flakes off. An untrusted account reached the
  daemon from that directory with nothing else set.
- **Its undoing**: `/nix/nix-installer uninstall --no-confirm`, 5
  seconds. It leaves `/root/.nix-profile`, a link to nothing, and
  `/root/.nix-defexpr/` with its link `channels`, which the uninstall
  removes after it, and the account tools' four backup files, changed. On Fedora the undoing
  also removes the module and its file, and the policy's own sources
  are then what they were; what differs afterwards is the policy's
  compiled form, which `semodule` rebuilds
  (`/etc/selinux/targeted/policy/policy.35`, and `policy.kern` and
  `commit_num` under `/var/lib/selinux/targeted/active/`). Those three
  are in Fedora's file of admitted differences, as records the system
  keeps of itself (Left to the Mayor). And the undoing removes the
  directory `/etc/tmpfiles.d`, which Fedora's clean image has, empty,
  and which the installer did not make: the script records whether the
  directory is there before it installs Nix, and makes it again after
  the undoing where it was.
- **It asks nothing about what else is in the store.** With a profile of
  a second account's in it, the undoing gave no warning and removed
  `/nix` whole. Whether Nix may go is therefore decided before it is
  called (Nix the person has come to use).

**Cut short.** The installer was killed at eleven points of its seven
acts, and once by a loss of power, on Ubuntu, with a copy kept outside
`/nix`.

| Cut | What is there | Its own undoing, from the kept copy | A second `install`, from the kept copy |
| --- | --- | --- | --- |
| at any point before its last act (9 cuts, and the loss of power) | no `/nix/receipt.json`, no `/nix/nix-installer`, and part of everything else | exit 1, `Reading receipt: No such file or directory`, nothing removed | finishes, exit 0, the machine as after an uncut install |
| after its last act, before its closing test | the receipt, no `/nix/nix-installer` | exit 0, the machine clean but for the leftovers above | exit 0 and does nothing: `already completed` |
| after it finished | both | the same | the same |

So no cut left a state from which the kept copy could not reach an
installed or a clean machine, and the way is always the same: where
`/nix/receipt.json` is absent, run the install again; then, to undo, run
the undoing. Three things a second run does not tidy. A cut during the
write of a settings file leaves `/etc/nix/nix-installer-tmp.<number>`,
which keeps the undoing from removing `/etc/nix`; the script removes
`/etc/nix/nix-installer-tmp.*` before it calls the undoing. A cut
between the last act and the closing test leaves no `/nix/nix-installer`
and the second run does not restore it; the script puts its kept copy
there before it marks Nix as made. A killed `useradd` leaves lock files
in `/etc`, which the second run clears by itself. The installer's own
undoing from a plan file, with no receipt, exits 0 and removes nothing,
and is not used. On Fedora the
installer was killed at three points: during its SELinux act, just after
it, and at the units. The same held: no receipt, the undoing useless,
and a second install finished, with the module loaded once. One thing
differed. A kill during the SELinux act leaves the system's own
`semodule` running for some seconds with the policy's lock held, and a
second install started at once fails on that lock and succeeds after
it; so the script waits until no `semodule` runs (`pgrep -x semodule`)
before it runs the installer again.

**The removal of Nix, in stages.** The cuts above are of an install. A
cut inside the installer's own undoing was not run, so the removal is
journaled in three stages of its own, in the `nix` thing's `removal`,
and each run goes on from the stage the receipt holds:

1. *Nothing else lives in it* (Nix the person has come to use), asked
   while Nix is whole. Where something does, Nix is `Left`. Otherwise
   `removal` becomes `cleared`. A copy of the installer is kept in the
   install's directory from here to the end, since the undoing removes
   the one in `/nix`.
2. *Nix's own undoing*, from the kept copy, after
   `/etc/nix/nix-installer-tmp.*` is removed. When it has exited 0,
   `removal` becomes `undone`. A run that finds `cleared` reads the
   machine first. With `/nix/receipt.json` there, the undoing has not
   run or did nothing, and is run. With no `/nix`, no `/etc/nix` and no
   group `nixbld`, it finished and only the mark was lost, and the run
   goes on to the third stage. Anything between is a cut inside the
   undoing, which leaves part of a Nix and no receipt of it, as a cut
   install does: the kept copy's `install` is run to its end and then
   its undoing, the road the trials found out of every such state. That
   the road also leads out of a cut undoing is the plan's reasoning, and
   part 8 cuts the real undoing to show it.
3. *What the undoing leaves or takes*: `/root/.nix-profile` and
   `/root/.nix-defexpr` with its link removed, `/etc/tmpfiles.d` made
   again where it was there before and is gone, and the kept copy
   removed. A run that finds `undone` does only this, and needs nothing
   of Nix's for it.

The script's undoing of an install that failed follows the same stages.
A Nix whose install never finished (no mark `made`, and no
`/nix/receipt.json`) is first finished and then removed by them, with
the first stage passed at once, since nobody can have used it.

### The fetch by the statement

The administrator fetches, with the classic commands, the cache and its
key given on the command line alone. Every step below ran on Nix 2.26.3,
2.35.4 and 2.36.0 against a cache served as files, with the same
answers. The script first copies what it needs of the release's cache
into a directory of the administrator's, `/var/lib/weforge-factory/fetch`,
and Nix then fetches from that copy, so that the bytes Nix reads are the
bytes the script checked.

1. **What the store holds already**: `nix-store --query --hash <path>
   >/dev/null 2>&1`, exit 0 where the path is valid. (`nix path-info` is
   not used for this: on a path the store lacks it asks the machine's
   usual substituter first.) The listed paths that fail are the ones this
   fetch adds, and are written to the receipt before anything else.
2. **Copy the cache's records.** For each such path, `fetch
   <cache>/<the 32 characters after /nix/store/>.narinfo`, and
   `<cache>/nix-cache-info`, into the directory.
3. **Compare each record with the statement before any contents are
   fetched**: `StorePath:` is the path; `NarHash:` is the statement's
   `nar_hash`; `NarSize:` its `nar_size`; and `References:`, which names
   files without their directory, is the statement's `references`, as a
   set. Both name the path itself exactly where it refers to itself,
   which of the trial's five paths two did. Where anything differs,
   stop. This refused a cache whose record told the
   truth about other contents, and one whose record added a reference to
   a path the statement did not list; without the comparison Nix fetched
   both, the second with the unlisted path, since the cache's own key had
   signed them.
4. **Copy the contents.** Each record's `URL:` must be `nar/` and a file
   name of letters, digits, dots, hyphens and underscores; `fetch` it to
   the same place under the directory.
5. **Fetch into the store**: `nix-store --realise --option substituters
   file:///var/lib/weforge-factory/fetch --option trusted-public-keys
   <cache_key> <every listed path>`. With all the listed paths named and
   the list closed, exactly those arrive. No listed path is a derivation
   (a statement that lists one is refused), so the command fetches
   contents and builds nothing. Without the key Nix refuses
   every path. Contents that differ from their record Nix refuses itself
   (`hash mismatch importing path`). `--option substituters` replaces the
   machine's usual substituter for this call; every call that could
   fetch carries it, since one that did not fetched from the usual one.
6. **Check again, from the store**: for each listed path, `nix-store
   --dump <path> | sha256sum`, the digest turned into Nix's base 32 by
   `nix-hash --type sha256 --to-base32 <digest>` (`--to-nix32` where a
   Nix has renamed it), equals the statement's `nar_hash`; and `nix-store --query --references <path>` is the
   statement's `references`, as a set. (`nix-store
   --verify-path` is not this check: it compares the contents with Nix's
   own database and passed a path that differed from the statement.)
   Where anything differs, or a listed path refers to one the statement
   does not list, which a substituter of the machine's own settings could
   bring, remove what this run added, by the removal below, the unlisted
   path with it, and stop.
7. Remove the directory.

The comparison of references after the fetch is reasoned and was not
run as a step of the trial; the trial's lying caches were refused at
step 3 or by Nix at step 5.

### Roots

`nix-store --add-root /var/lib/weforge-factory/roots/<version> --indirect
--realise <factory>`, with the same two options, makes the link and
Nix's own record of it, `/nix/var/nix/gcroots/auto/<name>`, a link to
our link. A collection of garbage then kept the whole closure. A
profile set by an account (`nix-env --profile
<home>/.local/state/nix/profiles/weforge-factory --set <factory>`, which
an untrusted account may do) is recorded the same way, as a link under
`gcroots/auto` to the profile's numbered link in the home; nothing is
made under `/nix/var/nix/profiles/per-user/` for the account. A record
whose target is gone protects nothing and Nix removes it at its next
collection. The uninstall does not wait for that: after it removes a
root or a home, it removes each link under `/nix/var/nix/gcroots/auto`
whose target, read with `readlink` and not followed, is under
`/var/lib/weforge-factory/` or, on the person's own identity, is the
factory's profile in the person's home. `nix-collect-garbage` is never
run: it deletes everything on the machine that has no root.

### Removal

`nix-store --delete` with several paths removes none of them where one
is still in use. So the paths are deleted one by one, `nix-store
--delete <path>`, in rounds: each round tries every path that is left,
and the rounds end when one deletes nothing. A path that something still
refers to fails in an early round and goes in a later one, once what
referred to it is gone. What is left at the end is in use by something
that is not the factory's (`Cannot delete path ... since it is still
alive`), and is `Left` with that reason. With a second profile holding
one of five paths, exactly the one path nothing else needed was deleted
and the other four were named, on all three versions; the trial deleted
in the order of the references, and the rounds are the same calls
without needing the order. `nix store delete --ignore-liveness` deletes
paths in use and is never run.

### Nix the person has come to use

Asked only where the install put Nix on the machine, while that Nix is
whole, after the factory's own roots and packages are removed, and
before Nix's own undoing is called, which asks nothing itself. The
spec's test is a profile or a root of the person's own. Nothing the
install wrote down is needed for it, so a run that was cut and resumed
answers as an uncut one does. What is Nix's own is read from Nix: the
first generation of its default profile,
`/nix/var/nix/profiles/per-user/root/profile-1-link`, which the
installer made, and that generation's closure (`nix-store --query
--requisites`), 66 paths on a fresh install. Nix is removed only where
both of these hold, and is left, with what was found, where either does
not:

1. The default profile, which every account shares, has its first
   generation and no other: `/nix/var/nix/profiles/per-user/root/`
   holds `profile`, a link to `profile-1-link`, and no `profile-<n>-link`
   with another number. Anything installed into that profile since,
   by anyone, made a second.
2. `nix-store --gc --print-roots`, as administrator, lists nothing but
   that first generation and lines that begin `/proc/` and point into
   its closure, which are Nix's own running programs. Any other line is
   a profile, a root or a running program of someone's own. On a fresh
   install the listing held the one root. The directory
   `/nix/var/nix/profiles/per-user/` alone is not the test, since an
   account's profile lives in its home.

A store path with no root is not such a thing. Nix itself keeps no path
without a root, and any collection of garbage deletes it; and on a new
key every build the workers made leaves such paths, whose roots went
with the account's home, so that treating them as someone's own would
leave Nix on every machine whose factory ever built anything. They are
not removed in silence, though: before the uninstall asks its one
question, it counts the store's entries that are neither in that
closure nor the factory's own packages, and where there are any it says
that Nix will be removed with up to that many store paths that nothing
holds a root to, and that a path worth keeping is kept by giving it a
root (`nix-store --add-root`) before answering. (A fresh install already
holds 7 such paths, which the installer made in passing.) The script's
undoing of a failed install applies the same two conditions wherever the
Nix it installed is whole; a Nix whose install never finished has had no
user. The first condition and the count are the plan's and were not run
as a test; the second is the trial's.

### The agent's socket

From the trial with Gas City 1.5.1 and its source. A session's process
has `SSH_AUTH_SOCK` where the supervisor's own environment had it when
the session started: Gas City starts tmux as its child, and tmux copies
that variable from the client that makes a session. A session that
survives a restart of the supervisor keeps the value it started with. A
supervisor without the variable gives new sessions none. Gas City
neither sets nor removes it. For a unit of the person's own manager, a
drop-in at `$XDG_RUNTIME_DIR/systemd/user/<unit>.d/10-agent.conf` with
`Environment=SSH_AUTH_SOCK=<path>`, then `daemon-reload` and a restart of
the unit, put the person's agent in the unit's environment, and the
agent's key was listed through it (Ubuntu, Fedora and Arch). After the
person logged out and in again the whole directory was gone and the
drop-in with it (Fedora). On Ubuntu and Debian every manager already has
a `SSH_AUTH_SOCK` of the system's own agent, which holds no key until
the person adds one, so that a variable being set says nothing and the
agent is asked what it holds.

### What no trial ran

Part 8's proof is the first to show each of these, and a brief that
depends on one says so.

- Debian with D-Bus installed, as a desktop install has it. The forms
  chosen need none.
- The account's `find` line for the temporary directories, and the
  comparison of references after a fetch.
- The account's expiry as what keeps `cron`, `at` and the service
  manager from acting for it, and the removal of its schedules.
- The listing of another account's rules (`sudo -l -U`), and the first
  check of `sudo` in the form that asks for the password itself.
- The default profile's generations, and the count of store paths
  beyond its closure, as parts of the test for a Nix that something else
  has come to live in.
- A cut inside the Nix installer's own undoing.
- A machine with no network at all: every trial machine had one. That
  the Nix installer fetches nothing rests on the trace of its calls.
- A Nix for one account alone, without a daemon, and the remains of a
  Nix beyond what the installer's own undoing leaves.
- `tmux` inside the crossing; a detached `sleep` stood for it.
- A login screen's list of accounts.
- Cuts of the Nix installer on any system but Ubuntu and, at three points, Fedora, and
  a loss of power at more than one point.
- `Trusted: 1` for an account trusted through a group, on Ubuntu and
  Debian.
- Fedora's own Nix package with a daemon: under SELinux as Fedora ships
  it, the package's socket does not start (`Failed to create listening
  socket ... Permission denied`), so a Fedora with that package is a Nix
  without a daemon, which the script refuses.

## Parts, in order

Nine parts, one or more for each repository: weforge-commons' record,
weforge-infra's serving of the factory's releases, and seven in
weforge-method, which follow one another. Parts 1 and 2 wait on this plan's
merge alone. Parts 3 to 9 wait on the build's two dependencies (What each
part waits on).

| Part | Repository | What it delivers |
| --- | --- | --- |
| 1 | weforge-commons | the record that amends ADRs 0019, 0033 and 0025 |
| 2 | weforge-infra | `/releases/weforge-factory/` served, recorded and published |
| 3 | weforge-method | the definition's additions |
| 4 | weforge-method | the receipt and the installer program: the install |
| 5 | weforge-method | the uninstall and the handover |
| 6 | weforge-method | the script and the statement |
| 7 | weforge-method | the factory's verbs and the upgrade |
| 8 | weforge-method | the machine proof |
| 9 | weforge-method | the runs, the documents and the roadmap |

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

### Part 3: weforge-method, the definition's additions

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 3.1 to 3.4 in that order, slung when
`factory-definition`'s part 5 and the feature `one-command` are merged
(What each part waits on).
The definition was written for an account that a person or a machine module
prepares by hand. An installer needs a few things more of it: a contract
that says what each entry is at an uninstall and which entries exist in
which form, a unit for a Radicle node of the factory's own, Nix within the
reach of an account whose shell knows nothing of Nix, and a place in the
factory for the installer program, the command and the release's signers.
This part adds those and nothing that installs. The part is done when the
four are on `main` and `nix flake check` holds them.

**Requirements**

1. The account contract says, for every entry, whether it is the person's
   to keep at an uninstall and in which form of install it exists, and
   carries the entries and the changed lines the spec's seam 1 lists.
2. The factory ships the unit of a Radicle node of its own, enabled nowhere
   by the definition, and an account whose shell does not know Nix reaches
   Nix's tools by name from the supervisor's sessions and from `gc`.
3. The release's signers are one file from which everything that verifies a
   statement is built, and the factory ships the installer program and the
   reader of a node's policies, on no session's path.
4. The factory ships the `weforge` command as one self-contained file that
   needs nothing of the store.

#### Task 3.1: the account contract's changed lines, and its mark on each entry

**Covers:** 1

**Files:**
- Modify: `factory/manifest.toml`, `tests/factory.rs`, `nix/checks/account.nix` (only if its comparison reads the new keys), `README.md` (the contract's table, where it has one)

**Brief:**

`factory/manifest.toml` is the account contract `factory-definition` wrote:
one `[[entry]]` for each thing an install places in an account outside the
store, with `path`, `kind`, `made_by`, `removed_by` and `why`, shipped as
`share/weforge-factory/manifest.toml`. Until now its only readers were a
person and the machine module. The installer program reads it to know what
it places in an account and, at an uninstall, what it moves into the
person's kept directory and what it removes (the spec's "The receipt" and
"The uninstall"). So every entry now answers two more questions.

Add two keys:

- `kept`, required on every entry, `"yes"` or `"no"`: whether the entry is
  the person's to keep at an uninstall. The uninstall acts only on entries
  with `removed_by = "uninstall"`; of those, it hands back the ones marked
  `kept = "yes"` and removes the rest.
- `form`, optional, `"new-key"` or `"own-identity"`: the entry exists only in
  that form of install. Without it the entry exists in both.

Change and add entries, as the spec's seam 1 lists them:

| Entry | Change |
| --- | --- |
| Lingering | `made_by = "install"`, `form = "new-key"`, `kept = "no"`; `why` says that on the person's own identity the install leaves lingering as it found it, and that the machine module turns it on for the accounts it names |
| `~/.dolt/` | `made_by = "install"` for the identity: the install sets a Dolt identity, on a new key one that names the factory, on the person's own identity only where none is set; `kept = "no"` |
| `~/.gitconfig` | new: `kind = "file"`, `made_by = "install"`, `form = "new-key"`, `kept = "no"`: a git identity that names the factory |
| The node's unit link `~/.config/systemd/user/weforge-factory-radicle.service` and its enablement link under `default.target.wants/` | new: `kind = "link"`, `made_by = "install"`, `form = "new-key"`, `kept = "no"` |
| `~/.radicle/` | new: `kind = "directory"`, `made_by = "install"`, `form = "new-key"`, `kept = "yes"`: the person's new key and the factory's node; the uninstall hands it back made anew, not copied |
| `~/.gc` | `kept = "no"`: the registry, the supervisor's settings and Gas City's caches; the cities themselves are not in it |
| `~/.local/share/weforge/beads/` | `kept = "yes"`: the bridge's hubs |
| `~/.local/state/weforge-method/` | split in two entries: `~/.local/state/weforge-method/.upgrade/`, `kept = "no"`, the upgrade's own state; and `~/.local/state/weforge-method/`, `kept = "yes"`, each city's liaison notebook |
| `~/.cache/beads/`, the profile, the unit's links | `kept = "no"` |
| How a session finds `bin/` | `made_by = "the command"`: `weforge run` and `weforge shell` set the path, and no shell's startup file is written |
| `~/.claude`, `~/.codex`, `~/.nix-defexpr`, `~/.cache/nix` | `kept = "no"`; they stay `removed_by = "the person"`, so on the person's own identity the uninstall leaves them where they are |

A harness's directory holds a login, which is made again in a minute, and
settings that the workers can write and that would run in the person's own
sessions if copied there, so it is not handed back on a new key; the
handover's page says so (Task 5.3).

Tests in `tests/factory.rs`, reading the manifest's text with the `toml`
crate as the existing tests do:
`every_entry_says_whether_it_is_the_person_s_to_keep` (each has `kept`, yes
or no); `an_entry_s_form_is_one_of_the_two_or_absent`;
`lingering_is_the_install_s_on_a_new_key_alone`;
`the_node_s_unit_its_links_and_the_radicle_home_exist_on_a_new_key_alone`;
`the_person_keeps_the_radicle_home_the_hubs_and_the_notebooks`;
`the_upgrade_s_state_is_removed_and_the_notebooks_beside_it_are_kept`
(the two entries, and that the kept one is the parent of the other);
`nothing_the_person_removes_is_marked_as_kept`;
`no_entry_names_a_shell_s_startup_file`. Update
`the_manifest_lists_every_entry_and_how_it_is_removed` for the new entries.

Verify: `cargo test --test factory`, `nix build .#checks.x86_64-linux.factory`.

Commit: `Mark each entry of the account contract as the person's to keep or not, and add what a new key places`.

- [ ] **Step 1: write the tests**; expected: fail on the missing keys and entries.
- [ ] **Step 2: change the manifest and the README's table.**
- [ ] **Step 3: run the tests and the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.2: the node's unit, and Nix's tools within the factory's reach

**Covers:** 2

**Files:**
- Create: `factory/weforge-factory-radicle.service.in`
- Modify: `nix/factory.nix`, `factory/weforge-supervisor.in`, `nix/gc-wrapper.sh`, `flake.nix` (the `factory` and `pins` checks), `tests/factory.rs`

**Brief:**

Two additions an install on a new key needs of the factory.

**The node's unit.** On a new key the factory has a Radicle node of its own,
in the factory's account (the spec's "The person's key and the node"). The
definition ships its unit and enables it nowhere, so the definition stays
forge-neutral: the installer links and enables it, and the machine module
does not. `share/systemd/user/weforge-factory-radicle.service`:

```ini
[Unit]
Description=WeForge factory's Radicle node

[Service]
Type=simple
Environment=RAD_HOME=%h/.radicle
UMask=0077
ExecStart=%h/.local/state/nix/profiles/weforge-factory/bin/radicle-node --force
Restart=on-failure
RestartSec=5s
TimeoutStopSec=60s

[Install]
WantedBy=default.target
```

It names the profile's `radicle-node`, so an upgrade moves it with the
factory. It names no port and no address: the node reads `node.listen` from
`config.json` in its home, which the install writes with a loopback address
alone (Task 4.5). `RAD_HOME` is set because without it the node finds its
home through `HOME` alone and a `--config` elsewhere does not move it (the
Radicle trial). `--force` takes over the control socket a killed node left;
without it the unit fails at every restart after a kill. The node needs no
network target: it listens on loopback and dials nobody.

**Nix within reach.** The install tells the Nix project's installer to leave
every shell's startup files alone (the spec's "What the install leaves on
the machine"), so in the factory's account no shell knows where Nix is,
while the definition's upgrade calls `nix-env` and `nix-store` by name and a
worker's build calls `nix`. The starter and the `gc` wrapper therefore add
the directory in which a Nix installed for every account keeps its tools,
`/nix/var/nix/profiles/default/bin`, at the end of `PATH`, after the
account's own, as the wrapper already adds util-linux's. A Nix that a
distribution packages is in `/usr/bin` and needs nothing. Where the
directory does not exist the entry is inert. The machine's own Nix is used,
and none is shipped, so the tools always match the daemon they talk to.

In `factory/weforge-supervisor.in` the inner command's `PATH="$1/bin:$PATH"`
becomes `PATH="$1/bin:$PATH:/nix/var/nix/profiles/default/bin"`. In
`nix/gc-wrapper.sh` the appended list gains the same directory, last.

In `nix/factory.nix` add the unit to the factory. In the `factory` check:
the node's unit parses with `systemd-analyze verify --user` where the
sandbox allows it; it holds each setting by text; it names no port and no
address; and no file of the factory enables it. In the `pins` check, the
wrapper's printed `PATH` ends with the directory.

Tests in `tests/factory.rs`:
`the_node_s_unit_runs_the_profile_s_node_in_the_account_s_radicle_home`;
`the_node_s_unit_takes_over_a_socket_a_killed_node_left` (`--force`);
`the_node_s_unit_names_no_port_and_no_address`;
`the_starter_puts_nix_s_default_profile_after_the_account_s_own_path` (run
the starter with a stand-in `$SHELL` and `gc`, as the existing starter test
does, and read the `PATH` the stand-in saw);
`the_wrapper_puts_nix_s_default_profile_last`.

Verify: `cargo test --test factory`, `nix build .#checks.x86_64-linux.factory .#checks.x86_64-linux.pins`.

Commit: `Ship the unit of a Radicle node of the factory's own, and reach Nix from an account whose shell does not know it`.

- [ ] **Step 1: write the tests and the checks' lines**; expected: fail.
- [ ] **Step 2: write the unit, and change the starter, the wrapper and `nix/factory.nix`.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: the signers' file, and the installer program's place in the factory

**Covers:** 3

**Files:**
- Create: `factory/signers`, `install/Cargo.toml`, `install/src/lib.rs`, `install/src/main.rs`, `install/src/signers.rs`, `install/build.rs`, `install/tests/signers.rs`, `nix/install.nix`
- Modify: `Cargo.toml` (the workspace's members), `Cargo.lock`, `nix/factory.nix`, `flake.nix`

**Brief:**

This task makes the place where the rest of the feature is written, and
puts it in the factory, so that every later task changes a program that is
already built, shipped and checked.

**The signers.** `factory/signers` is the one file from which everything
that verifies a statement is built (Decisions, The line form, the receipt
and the statement): OpenSSH's allowed-signers form, each line
`weforge-factory namespaces="weforge-factory" <key type> <key>` under a
comment line that says whose key it is. It is committed with comments alone
and no signer; the release's feature adds them.

**The crate.** `install/`, package `weforge-install`, a member of the
workspace: a library `weforge_install` and a binary `weforge-install`. Its
dependencies in this task are `clap` and `ssh-key` (with `ed25519` and
`std`). `build.rs` reads the signers' file, from the path in the environment
variable `WEFORGE_SIGNERS` where it is set and from `../factory/signers`
otherwise, and passes its text to the crate with `cargo:rustc-env`, so that
the proof's build can take a test's key by one variable.
`src/signers.rs`:

```rust
/// One signer the build was given.
pub struct Signer { pub comment: String, pub key: ssh_key::PublicKey }

/// The signers this program was built with. Empty until a release names any.
pub fn built_in() -> Vec<Signer>;

/// Parse allowed-signers text. A line that is not a comment, not blank and
/// not `weforge-factory namespaces="weforge-factory" <type> <key>` is an error.
pub fn parse(text: &str) -> Result<Vec<Signer>, String>;
```

`build.rs` fails the build on text `parse` would refuse, by the same rule
written once in a file both include. `src/main.rs`: a `clap` command with
`--version`, which prints `weforge-install <version>` with the workspace's
version, and the subcommand `signers`, which prints each signer's comment
and key fingerprint, or `no release has been signed yet` where there is
none. Later tasks add the subcommands that act.

**In the factory.** `nix/install.nix` builds the crate with the flake's Rust
platform, as `flake.nix` builds the pack's programs, taking `signers` (a
path, `./factory/signers` by default) and `proof` (a boolean, false by
default, which turns on the crate's feature `proof`; nothing reads the
feature until Task 4.3). `nix/factory.nix` places the binary at
`libexec/weforge-install` and SQLite's shell at `libexec/weforge-sqlite3`
(`pkgs.sqlite`'s `bin/sqlite3`), by which the uninstall reads a node's
policies as data (Decisions, Radicle). Neither is in `bin/`. Expose
`packages.x86_64-linux.weforge-install`. The `factory` check gains: both
files exist and run (`--version`); `bin/` holds neither; and the
installer program's `signers` output is the file's.

Tests in `install/tests/signers.rs`:
`an_empty_file_has_no_signer`; `a_signer_is_read_with_its_comment`;
`a_line_for_another_principal_is_refused`;
`a_line_without_the_namespace_is_refused` (a signer whose line would let
its key sign in any namespace); `a_line_with_another_namespace_is_refused`;
`the_program_says_that_no_release_has_been_signed` (the binary built with the
repository's file).

Verify: `cargo test -p weforge-install`, `nix build .#weforge-install
.#checks.x86_64-linux.factory`, clippy, fmt.

Commit: `Keep the release's signers in one file, and ship the installer program in the factory`.

- [ ] **Step 1: write the tests**; expected: the crate does not exist.
- [ ] **Step 2: write the file, the crate and its build script.**
- [ ] **Step 3: build it into the factory, with the check's lines.**
- [ ] **Step 4: test and build**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 3.4: the command as one self-contained file, shipped in the factory

**Covers:** 4

**Files:**
- Modify: `nix/install.nix`, `nix/factory.nix`, `flake.nix`, `<command>/Cargo.toml` (the dependency on `weforge-install`)

**Brief:**

The `weforge` command is what the person types before the factory is entered
and after the store is gone, so the install places a copy of it outside the
store, and that copy must need nothing of the store (the spec's "The
command"). The feature `one-command` leaves the command's crate in this
repository and releases it as a static file for people who install it by
its own script; this task makes the flake build the same thing and puts it
in the factory, from where the installer program places it and the
uninstall's last acts run it.

In `nix/install.nix` build the command's crate for
`x86_64-unknown-linux-musl`, statically linked, with the flake's Rust
toolchain given that target (`rust-bin.stable."1.98.1".minimal.override {
targets = [ "x86_64-unknown-linux-musl" ]; }`) and `pkgsStatic`'s C compiler
for the crates that build C. Where `one-command` already gave the flake such
an output, use it and add only what follows. The build takes the same
`signers` and `proof` inputs as the installer program, since the command
links the library (make the command's crate depend on `weforge-install` by
path; it uses nothing of it until part 7). Expose it as
`packages.x86_64-linux.weforge-static`. `nix/factory.nix` places it at
`libexec/weforge`, not in `bin/`: a session in the factory has no use for
it, and the person's copy is the one the install places.

Add `checks.x86_64-linux.command-static`: the file is an ELF executable for
x86-64 that names no interpreter and no needed library (`readelf -l` shows
no `INTERP` segment, `readelf -d` no `NEEDED` entry); it holds no store
path (no match of `/nix/store/[0-9a-z]{32}-` in its bytes; the bare prefix
is allowed, since the library checks paths against it), which a build that
leaked one into a default would fail; and it runs with an empty environment and an
empty root: copy it alone into a fresh directory and run `weforge --version`
there under `env -i` with `bubblewrap` (or `chroot` where the sandbox
allows), expecting the version line.

Verify: `nix build .#weforge-static .#checks.x86_64-linux.command-static
.#checks.x86_64-linux.factory`.

Commit: `Build the weforge command as one file that needs nothing of the store, and ship it in the factory`.

- [ ] **Step 1: write the check**; expected: fail, no such output.
- [ ] **Step 2: write the static build and place it in the factory.**
- [ ] **Step 3: build**; expected: pass.
- [ ] **Step 4: commit.**

### Part 4: weforge-method, the receipt and the installer program

Repository weforge-method, rig `weforge-method`, as part 3. Built by the
dispatched path: one convoy over Tasks 4.1 to 4.9 in that order, slung after
part 3's merge.
This part writes the installer program's half of an install: everything
from the moment the script hands over, with Nix on the machine and the
factory in its store, to the closing words. It is the part that makes
things on a person's machine as administrator, so it is built from the
record outward: first the receipt and the stand-in for the machine, then
each thing the install makes, each with its question, its act and its
removal, then the second run and the cuts. Nothing in it is run on the
build's machine but tests against the stand-in. The part is done when
`weforge-install install`, given a receipt as the script leaves it, places
the factory in either form against the stand-in and finishes after a cut
at every point. The undoing of an install that failed is part 5's, since
it is an uninstall.

**Requirements**

1. The receipt is read and written in the line form, by the library, in
   the form the script writes, and holds every kind of thing an install
   makes, each `intended` before its act and `made` after.
2. The library reaches the machine through one narrow interface, with a
   real implementation and a stand-in that holds state and refuses a command
   line it does not know.
3. On a new key the program makes the account and its home, turns its
   lingering on, gives the supervisor and the node their ports, applies the
   account contract as the account, sets the factory's identities, and makes
   the person's key and starts the node, keeping the administrator's copy of
   the key.
4. On the person's own identity it makes no account, confirms that the
   factory's Radicle tools work with the person's node, applies the contract
   as the person, and records for every place whether it existed before.
5. It places the command or updates the person's own, checks its own work
   in the form's terms, marks the receipt complete and prints the closing
   words.
6. A run that finds a receipt finishes the install from a cut at any
   point, makes nothing twice, and never starts as if the machine were
   clean.
7. The mechanism is recorded in the pack's series.

#### Task 4.1: the line form and the receipt

**Covers:** 1

**Files:**
- Create: `install/src/lineform.rs`, `install/src/version.rs`, `install/src/receipt.rs`, `install/tests/lineform.rs`, `install/tests/receipt.rs`, `install/tests/fixtures/receipts/` (the files named below)
- Modify: `install/src/lib.rs`, `install/Cargo.toml` (`toml` as a dev-dependency)

**Brief:**

The receipt is the install's own list of what it made on the machine, and
the uninstall removes that list and nothing else (the spec's "The receipt").
Two programs write it: the script, in `sh` with `printf` and `awk`, before
any program of the factory's exists, and this library afterwards. So its
form is small enough that the two cannot disagree (Decisions, The line form,
the receipt and the statement), and this task fixes it. The script's side is
Task 6.4; the fixtures made here are what its tests read back.

`src/lineform.rs`, the form both the receipt and the statement use:

```rust
pub struct Section { pub name: String, pub array: bool, pub pairs: Vec<(String, String)> }
pub struct Document { pub top: Vec<(String, String)>, pub sections: Vec<Section> }
pub struct FormError { pub line: usize, pub reason: String }

pub fn parse(text: &str) -> Result<Document, FormError>;
pub fn render(document: &Document) -> String;
```

A line is blank, a comment beginning `#`, `[name]`, `[[name]]` or `key =
"value"`, with exactly one space on each side of `=`. Keys and names match
`[a-z][a-z0-9_]*`. A value is between the first and the last `"` of the
line; inside it `\\` is a backslash and `\"` a quote, and any other
backslash, an unescaped quote, or a character below U+0020 is an error.
Nothing may follow the closing quote. A key given twice in one table, a
`[name]` given twice, and a file that does not end with a newline are
errors. `render` writes the top pairs, then each section after one blank
line, in order, and `parse(render(d)) == d` for every document.

`src/version.rs`: `pub struct Version` parsed from `X.Y.Z` or `X.Y.Z-rc.N`
(no leading zeros, `N` positive), `Display`, and `Ord` by the three numbers,
with a candidate before its release and candidates by `N`.

`src/receipt.rs`:

```rust
pub const DIRECTORY: &str = "/var/lib/weforge-factory";
pub const RECEIPT: &str = "/var/lib/weforge-factory/receipt.toml";

pub enum Form { NewKey, OwnIdentity }                 // "new-key", "own-identity"
pub enum State { Installing, Installed, Uninstalling } // "installing", ...
pub enum Mark { Intended, Made, Removed }              // "intended", ...

pub enum How { Upgrade, Rollback }                    // "upgrade", "rollback"

pub struct Release { pub version: Version, pub store_path: String, pub root: String, pub statement_date: String, pub mark: Mark }
pub struct Thing { pub kind: Kind, pub id: String, pub mark: Mark, pub keys: Vec<(String, String)> }

pub struct Receipt {
    pub person: String, pub person_uid: u32, pub person_home: String,
    pub form: Form, pub state: State,
    pub in_use: Option<Version>, pub previous: Option<Version>,
    pub pending: Option<Version>, pub pending_how: Option<How>,
    pub system: String, pub nix_bin: String,
    pub key_identity: Option<String>, pub radicle_profile: Option<String>,
    pub passwordless_rule: Option<String>,
    pub releases: Vec<Release>, pub things: Vec<Thing>,
}

impl Receipt {
    pub fn parse(text: &str) -> Result<Receipt, String>;
    pub fn render(&self) -> String;
    pub fn thing(&self, kind: Kind, id: &str) -> Option<&Thing>;
    pub fn intend(&mut self, kind: Kind, id: &str, keys: &[(&str, &str)]);
    pub fn mark(&mut self, kind: Kind, id: &str, mark: Mark);
    pub fn set_key(&mut self, kind: Kind, id: &str, key: &str, value: &str);
    pub fn release(&self, version: &Version) -> Option<&Release>;
    pub fn release_in_use(&self) -> Option<&Release>;
}
```

`parse` refuses a `form_version` other than `"1"`, an unknown kind, form,
state or mark, a missing key, and a key its kind does not have, each with
one sentence naming it. A key is always written; a value not yet known is
the empty string, and the table says which keys may be empty. It
also refuses a receipt that breaks the rule of Decisions on releases:
`in_use`, `previous` or `pending` naming a release that is not listed or
not `made`, or `pending` without `pending_how`. Every thing may carry one
further key whatever its kind, `left`, the reason it could not be removed
(Task 4.3).
`intend` adds a thing as `intended`, leaves one that is `intended` or
`made` as it is, and sets one that is `removed` to `intended` again, for
a thing that is made a second time, as the kept installer is;
`mark` changes the mark of a thing that exists and panics in a test build on
one that does not. The kinds, which are the spec's list with what each
needs:

| `kind` | `id` | Further keys | Form |
| --- | --- | --- | --- |
| `directory` | `/var/lib/weforge-factory` | | both |
| `nix` | `nix` | `installer_version`; `tmpfiles_dir` (`found` or `absent`: whether `/etc/tmpfiles.d` was there before Nix's installer ran); `removal` (empty, then `cleared` once nothing else was found to live in Nix, then `undone` once Nix's own undoing has finished) | both, where the install put Nix there |
| `installer-copy` | the kept installer's path | | both, until Nix is made, and again while Nix is removed |
| `package` | a store path | `release` | both |
| `account` | the account's name | `uid` (empty until the account is made and its uid read back), `group`, `home` | new key |
| `membership` | `<account>:<group>` | | new key, where the daemon admits a group |
| `lingering` | the account's name | | new key |
| `supervisor-port` | `supervisor` | `port`, `file` | both |
| `node-port` | `node` | `port` | new key |
| `placed` | `profile`, `unit`, `identities`, `key` or `node` | | new key; what was placed in the account's home, which goes with the account |
| `key-copy` | the copy's directory | | new key |
| `profile` | the profile's path | | own identity |
| `unit-link` | the link's path | | own identity |
| `place` | a path of the account contract | `existed` (`yes`, `no`), `kept` (`yes`, `no`) | own identity |
| `directory-above` | a directory the install made above a place | | own identity |
| `dolt-identity` | the Dolt home's path | `name`, `email`: what the install set of each, empty where it set nothing | own identity, where the install set either |
| `command` | the command's path | `how` (`placed`, `updated`), `release` (the version whose copy it holds; empty until a copy is placed) | both |
| `kept` | the kept directory's path | `stage` (`packed`, `moved`, `checked`) | both |

Keep the list in one place, a table in the source from which `parse`
checks each kind's keys, so that a kind added later is added once. The
spec's "Left to the plan" allows one more kind, a rule a system's access
control needs for the account's home. No system needs one (What the
trials settled, SELinux and AppArmor), so the table has none.

Fixtures, each a receipt as a run would leave it, written by hand in the
form and committed: `new-key-installing.toml` (the script's part done:
directory, Nix, packages, one release), `new-key-installed.toml`,
`own-identity-installed.toml`, `new-key-uninstalling.toml` (the account
removed, the packages not yet, one package with `left`),
`upgrade-fetching.toml` (a second release `intended`, nothing pending),
`upgrade-pending.toml` (two releases `made`, one pending by `upgrade`),
`rollback-pending.toml` (pending by `rollback`), and
`command-behind.toml` (the release in use changed and the command's
`release` still the old one).

Tests. `install/tests/lineform.rs`:
`a_document_survives_a_round_trip`; `a_value_keeps_its_quotes_and_backslashes`;
`a_line_outside_the_form_names_its_number`, table-driven over: a bare
number, a single-quoted string, an inline table, an array, a dotted key, a
multi-line string, a trailing comment after a value, a tab in a value, a
key in capitals, a missing final newline; `a_key_given_twice_is_refused`;
`whatever_is_rendered_is_toml` (render several documents and parse each with
the `toml` crate, comparing every value). `install/tests/receipt.rs`:
`each_fixture_is_read_and_rendered_back_byte_for_byte`;
`a_thing_is_intended_then_made_then_removed`;
`intending_a_thing_twice_keeps_the_first`;
`a_thing_removed_and_wanted_again_is_intended_anew`;
`a_key_the_table_says_may_be_empty_may_be_and_no_other`;
`an_unknown_kind_is_refused_by_name`; `a_kind_s_missing_key_is_refused`;
`a_key_its_kind_does_not_have_is_refused`;
`another_form_version_is_refused`;
`a_release_named_in_use_or_pending_must_be_listed_and_made`;
`pending_without_how_is_refused`; `any_thing_may_carry_why_it_was_left`;
`versions_are_ordered_by_their_numbers`
(`0.9.0 < 0.10.0`, `1.0.0-rc.2 < 1.0.0-rc.10 < 1.0.0`);
`a_version_with_a_leading_zero_is_refused`.

Verify: `cargo test -p weforge-install --test lineform --test receipt`, clippy, fmt.

Commit: `Read and write the receipt in a form the script and the program share`.

- [ ] **Step 1: write the fixtures and the tests**; expected: fail to build.
- [ ] **Step 2: write the line form and the version.**
- [ ] **Step 3: write the receipt and its table of kinds.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.2: the machine's interface, the real machine and the stand-in

**Covers:** 2

**Files:**
- Create: `install/src/machine.rs`, `install/src/real.rs`, `install/src/testing/mod.rs`, `install/src/testing/world.rs`, `install/src/testing/programs.rs`, `install/tests/machine.rs`, `install/tests/world.rs`
- Modify: `install/src/lib.rs`, `install/Cargo.toml` (the feature `testing`; `libc`; `tempfile` for the feature)

**Brief:**

The installer program makes accounts, units and store roots as
administrator, and none of that can be done by a test at a merge. So the
library never touches the machine directly. It reaches it through one
narrow trait, which has two implementations: the real one, and a stand-in
that holds a small model of a machine and behaves as the real tools were
seen to behave in the plan's trials (Decisions, The code's shape; library
record, 8 to 10). Every later task of parts 4, 5 and 7 is tested against
the stand-in, so this task decides what those tests can show.

`src/machine.rs`:

```rust
/// Whose rights an act is made with.
pub enum Who { Administrator, Account(String), Person }

pub struct Command {
    pub who: Who,
    pub program: String,            // an absolute path, or a name found on the fixed path
    pub args: Vec<String>,
    pub env: Vec<(String, String)>, // added to the clean environment
    pub stdin: Option<Vec<u8>>,
    pub dir: Option<String>,
}
pub struct Output { pub status: i32, pub stdout: String, pub stderr: String }
pub enum Entry { File, Directory, Link, Other }
pub struct Cut;                     // the run was stopped at a cut point

pub trait Machine {
    fn run(&mut self, command: &Command) -> Result<Output, String>;
    // The administrator's own places only: see below.
    fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String>;
    fn write(&mut self, path: &str, bytes: &[u8], mode: u32) -> Result<(), String>;
    fn make_directory(&mut self, path: &str, mode: u32) -> Result<(), String>;
    fn remove(&mut self, path: &str) -> Result<(), String>;
    fn entry(&mut self, path: &str) -> Result<Option<Entry>, String>;
    fn now(&self) -> u64;                       // seconds since the epoch, UTC
    fn wait(&mut self, seconds: u64);
    fn cut(&mut self, name: &str) -> Result<(), Cut>;
    /// Take the administrator's one lock, or fail at once where another run holds it.
    fn lock(&mut self, inherited: Option<i32>) -> Result<(), String>;
    /// The number of the lock's open file, for the one hand-over of Task 5.5.
    fn lock_fd(&self) -> Option<i32>;
    fn tell(&mut self, line: &str);             // what the person is told
    fn ask(&mut self, question: &str) -> Result<String, String>; // at the terminal
}
```

`run` with `Who::Administrator` runs the program as the process is.
`Who::Account(name)` and `Who::Person` (the person the receipt names; the
implementation is given their name when it is made) run it as that
account: the real implementation looks the account up, and in the child,
before it executes the program, sets the supplementary groups, the group
and the user, in that order, checking each, with the environment emptied
and then given `HOME`, `USER`, `LOGNAME`, `SHELL` (the account's own, from
its entry), `PATH` (`/usr/sbin:/usr/bin:/sbin:/bin`) and
`XDG_RUNTIME_DIR=/run/user/<uid>`, and the working
directory the account's home, so that nothing of the administrator's or of
the person's environment arrives and `systemctl --user` finds the
account's own manager (What the trials settled, Acts as the account). No
address of a message bus is set: one of the four systems has none.
Standard input is closed unless the command gives one. A process that
is not the administrator's cannot become another account: there the real
implementation refuses such a command with an error that says so, and the
stand-in refuses it likewise when a test sets the caller to an ordinary
account, so that no test passes on a read the real program could not
make. A program named
without a slash is found on that fixed `PATH` and nowhere else.

`read`, `write`, `make_directory`, `remove` and `entry` are for the
administrator's own places: the install's directory, the system's
`/usr/local/bin/weforge`, for `read` and `entry` alone `/proc` and
`/etc`, for `make_directory` also `/etc/tmpfiles.d`, and for `remove`
alone the links under
`/nix/var/nix/gcroots/auto` and what the Nix project's installer leaves
behind (`/root/.nix-profile`, `/root/.nix-defexpr` and its link, and
`/etc/nix/nix-installer-tmp.*`; What the trials settled). The real
implementation refuses any other path, and refuses every
path under a home (the factory's account's home and the handover's
directory under the install's directory among them), with an error that
names the path: a home is reached only by `run` as its account, which is
how the library keeps "nothing a worker could have written is read with
the administrator's rights" (Global Constraints). `write` writes a file
beside the path, flushes it, renames it over, and flushes the directory.
`remove` removes a file, a link or an empty directory, and an absent path
is success. `entry` does not follow a link.

`lock` is Decisions' one lock for an administrator's run: the real
implementation opens `/var/lib/weforge-factory/lock`, making it with mode
0600 where it is absent, takes `flock` on it
without waiting, and keeps the file open for the life of the process;
given the number of an open file the script already locked (the
program's `--lock-fd`), it keeps that instead. Where another run holds the
lock it fails with one sentence saying that another install, upgrade or
uninstall is running. The lock's descriptor is close-on-exec, and `run`
closes it besides in every child that is to become the account or the
person, before the child changes its identity, so that no worker's
process ever holds the lock's open file. `fn lock_fd(&self) -> Option<i32>`
gives its number to the one caller that hands the lock on, the
uninstall's last act (Task 5.5), for which `run` leaves it open in that
one administrator's child. Every subcommand of the installer program that
changes anything calls it before it reads the receipt.

`cut` does nothing in the real implementation, unless the crate is built
with the feature `proof`: then it reads a count from
`/var/lib/weforge-factory/cut`, writes the count less one back, and at zero
kills its own process, which is how the machine proof stops a real install
after each act in turn (Task 8.6). `tell` prints a line; `ask` reads an
answer from `/dev/tty` and fails where there is none.

`src/testing/`, built only with the feature `testing`, which this crate's
own tests and the command's tests turn on: `World`, the stand-in. It keeps
files in a temporary directory of its own, standing for `/`, so that code
which walks real files (the packing of Task 5.2) can run inside it, and
keeps beside them what a test cannot make for real:

| The model holds | With |
| --- | --- |
| Accounts and groups | name, uid, home, shell, locked, expired, members; and each account's scheduled jobs, which the model runs when its clock passes their time unless the account is expired |
| Each file's owner and mode | a table beside the real files, since a test owns them all |
| Lingering, and each account's manager | on or off; running or not |
| User units | linked, enabled, active, the restarts counted, by account |
| Running programs | uid, command line, environment, and the city or rig path it belongs to |
| Listening ports | port and uid |
| The store | each path with its hash and references; the roots; whether a daemon runs, its version, whom it admits and whom it trusts |
| What is served | releases and a cache, as files |
| `sudo` | the rules, and whether a password is remembered |
| The clock, the cut to stop at, what was told, the answers to give | |

`World` implements `Machine`. `run` looks the program up in
`testing/programs.rs`, one function for each program the library runs,
which parses the arguments as the real tool would, changes the model, and
answers with the status and text the trials recorded for that tool. A
program it does not know, or a flag it does not model, is an error that
fails the test with the whole command line, so a mistyped command line
never passes at a merge. This task writes the programs the later tasks of
this part name, and each later task adds its own: here `id`, `getent`,
`groupadd`, `useradd`, `usermod`, `userdel`, `groupdel`, `passwd`,
`install`, `loginctl`, `systemctl` (the system's and `--user`), `pgrep`,
`pkill`, `find`, `rm`, `crontab`, `atq`, `atrm`, `readlink`, and the
reading of `/proc/net/tcp`. Each
models what the trials saw: `useradd` of a name that exists is refused;
`userdel` exits 8 while any program of the account runs, and takes the
group of the same name with the account; `loginctl terminate-user` exits
1 where nothing is left; `loginctl disable-linger` stops nothing by
itself; `systemctl --user` fails with no manager running or with no
`XDG_RUNTIME_DIR`; and a program detached inside a crossing is ended by
the kill by uid alone. `World` also gives tests the setters and questions they
assert with (`world.account("weforge-factory")`, `world.running_as(uid)`,
`world.listening(port)`, `world.stop_at_cut(n)`, `world.told()`), and
`world.snapshot()`, a comparable value of the whole model, for "this
changed nothing".

Tests. `install/tests/machine.rs`, of the real implementation, without
privileges: `a_program_is_found_on_the_fixed_path_alone` (a program of the
same name earlier on the caller's `PATH` is not run);
`the_environment_that_arrives_is_the_clean_one` (run `env` as the
administrator's `Who`, which needs no privilege, with a marker in the
test's own environment);
`a_write_replaces_the_file_whole` (a reader never sees half);
`a_path_outside_the_administrator_s_places_is_refused`;
`a_path_under_the_account_s_home_is_refused`;
`removing_what_is_absent_succeeds`; `an_entry_is_read_without_following_a_link`;
`a_second_process_cannot_take_the_lock_and_says_why` (two real processes
on a lock file in a temporary directory, the path a parameter of the real
implementation's constructor);
`a_lock_handed_over_as_an_open_file_is_kept_and_not_taken_twice`;
`a_child_that_is_not_handed_the_lock_does_not_have_its_descriptor` (a
child that lists `/proc/self/fd`);
`the_lock_passed_on_by_number_is_still_held_when_the_parent_ends`.
`install/tests/world.rs`: `an_unknown_program_fails_with_its_command_line`;
`an_unknown_flag_fails_with_its_command_line`;
`an_account_made_is_there_and_made_twice_is_refused`;
`an_account_with_a_running_program_is_not_removed`;
`a_user_unit_needs_its_account_s_manager`;
`lingering_starts_the_manager_and_its_enabled_units`;
`a_run_stops_at_the_cut_it_was_given_and_at_no_other`;
`two_worlds_made_alike_have_equal_snapshots`.

Verify: `cargo test -p weforge-install --test machine --test world`, clippy, fmt.

Commit: `Reach the machine through one narrow interface, with a stand-in that holds state and refuses what it does not know`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the trait and the real implementation.**
- [ ] **Step 3: write the stand-in and its first programs.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.3: the journal of acts, and the account

**Covers:** 3

**Files:**
- Create: `install/src/journal.rs`, `install/src/kinds/mod.rs`, `install/src/kinds/account.rs`, `install/src/kinds/lingering.rs`, `install/src/kinds/membership.rs`, `install/tests/journal.rs`, `install/tests/account.rs`
- Modify: `install/src/lib.rs`, `install/src/testing/programs.rs`

**Brief:**

Every act the installer program makes goes through one function, which is
where "written to the receipt before it is made and marked when it is done"
is true or false for the whole program (the spec's step 6; library record,
1 to 3). This task writes that function and the first three kinds of thing
it makes: the account, its lingering and its membership of a group.

`src/kinds/mod.rs`:

```rust
pub enum There { Yes, Partly, No, Other(String) }
// Partly: some of it is there, left by a cut inside the act.
// Other: something is there that is not what the receipt describes.
pub enum Removed { Gone, Left(String) }      // Left: it may not be removed, and why

pub trait Kind {
    fn kind(&self) -> receipt::Kind;
    /// The question: is this there, as the receipt describes it? Changes nothing.
    fn there(&self, machine: &mut dyn Machine, receipt: &Receipt, id: &str) -> Result<There, String>;
    /// See that it is there. May set its own thing's keys and the receipt's
    /// own values (a uid read back, an identity), which the journal saves
    /// with the mark; a kind that works in stages saves each with `journal::save`.
    fn make(&self, machine: &mut dyn Machine, receipt: &mut Receipt, id: &str) -> Result<(), Stop>;
    /// See that it is gone.
    fn remove(&self, machine: &mut dyn Machine, receipt: &mut Receipt, id: &str) -> Result<Removed, Stop>;
}
```

`src/journal.rs`:

```rust
pub enum Stop { Cut, Refused(String), Failed(String) }

/// See that the thing is there, journaled.
pub fn ensure(machine: &mut dyn Machine, receipt: &mut Receipt, kind: &dyn Kind, id: &str, keys: &[(&str, &str)]) -> Result<(), Stop>;
/// See that the thing is gone, journaled.
pub fn retire(machine: &mut dyn Machine, receipt: &mut Receipt, kind: &dyn Kind, id: &str) -> Result<Removed, Stop>;
/// Write the receipt whole.
pub fn save(machine: &mut dyn Machine, receipt: &Receipt) -> Result<(), Stop>;
```

`ensure`, in order:

1. Where the receipt lists the thing as `made`: ask `there`. `Yes`,
   nothing to do. `No` or `Partly`, the thing was removed behind the
   install's back: make it again. `Other`, refuse, naming it.
2. Where the receipt does not list it, or lists it as `removed`: ask
   `there` first. Anything but `No`
   is refused in one sentence that names the thing and says the install did
   not make it: a thing found is never adopted (library record, 5). Then
   `intend`, `save`, and `cut("<kind>:<id>:intended")`.
3. Where it is listed as `intended`, by this run or an earlier one: ask
   `there`. `Yes` is the trace of a cut after the act and before its mark,
   since nothing of the thing was there when the intent was written. `No`
   or `Partly`, `make`, which sees to whatever is missing. `Other`, refuse.
4. `cut("<kind>:<id>:made")`, then mark `made` and `save`.

A kind whose act is several commands calls `machine.cut("<kind>:<id>:<n>")`
between them, and writes each command as "see that this is so", so that
`make` can be run again from any of those points and `remove` can be run
from any of them too (Decisions, The code's shape). The cut tests of Tasks
4.8 and 5.7 pass through those points like any other.

`retire` mirrors it for a thing listed as `intended` or `made`: ask
`there`; where it is there, wholly or partly, `remove`; `cut("<kind>:<id>:removed")`; mark
`removed` and `save`. `Left` is recorded as the kind's key `left` with the
reason and the mark stays `made`, and the caller decides whether the run
may go on. A thing listed as `removed`, or not listed, is not touched.

The three kinds, each with the commands the trials found to work unchanged
on the four systems (What the trials settled, The account):

- `account`: `there` is `Yes` where the account exists with the uid, group
  and home the receipt names and its home's directory is there, closed;
  `Partly` where only some of the group, the account and the home's
  directory are there, and where the account is there with the receipt's
  group and home while the receipt's `uid` is still empty; `Other` where
  an account of the name exists with another home, another group, or
  another uid than a uid the receipt holds; `No` where none of them is.
  The empty `uid` is the interval between `useradd` and the reading of
  the uid it chose. An account found there with the receipt's home and
  group is the one this install made, since `ensure` refused the name
  before it wrote the intent; `make` reads its uid back, sets the key and
  saves the receipt at once, before its next command, and `remove` reads
  the uid from the machine where the receipt's is empty.
  `make` sees, in order and with a cut between each, that the group
  exists (`groupadd --system`), that the system account exists with its
  home at `/var/lib/weforge-factory/home` and its shell `/bin/bash`
  (`useradd --system --gid ... --home-dir ... --no-create-home --shell
  /bin/bash --comment 'WeForge factory'`), that the home's directory
  exists with mode 0700 and the account as owner (`install -d`), and that
  the password is locked (`passwd -l`); it reads the uid back into the
  thing's keys and never chooses one.
  `remove` first sees that no program of the account runs (Task 5.1's
  check; `Left` otherwise), removes the account's schedule where the
  system has the tools (`crontab -r -u <account>`, whose failure for want
  of a schedule is none; and each job `atq` lists for the account, with
  `atrm`), removes what the account owns in `/tmp`, `/var/tmp`,
  `/dev/shm`, `/var/spool` and `/var/mail` (`find ... -xdev -uid <uid>
  -delete`), removes
  the account (`userdel`, which takes the group; `groupdel` where `getent
  group` still finds it), and removes the home's tree without crossing a
  file system (`rm -rf --one-file-system`, which follows no link).
- `lingering`: `loginctl enable-linger`, then the trials' wait, at most a
  minute, until `systemctl is-active user@<uid>.service` is `active` and
  `systemctl --user is-system-running`, as the account, prints `running`
  or `degraded`. `remove` is the trials' acts in their order: the
  account expired (`usermod --expiredate 1`), so that nothing is launched
  for it on a schedule while it is being removed; `loginctl
  disable-linger`; `systemctl stop user@<uid>.service`;
  `loginctl terminate-user`, whose exit 1 is no failure; and `pkill -KILL
  -u <uid>` every 0.2 seconds until `pgrep -u <uid>` finds nothing, for
  at most thirty seconds, after which it is `Left` naming what runs. Its
  `there` is whether `/var/lib/systemd/linger/<account>` exists.
- `membership`: `usermod -a -G <group> <account>`; it is removed with the
  account, so its `remove` only confirms.

Tests. `install/tests/journal.rs`, with a kind made for the test that
counts its calls: `an_intent_is_saved_before_the_act` (the kind's `make`
reads the receipt file through the world and finds the thing `intended`);
`a_mark_is_saved_after_the_act`;
`a_thing_found_that_the_receipt_does_not_list_is_refused_and_not_made`;
`a_cut_after_the_intent_then_a_second_run_makes_it_once`;
`a_cut_inside_an_act_of_several_commands_is_finished_from_that_point`
(a kind for the test with three commands and two inner cuts);
`a_thing_left_partly_made_is_removed_whole_by_a_retiring`;
`a_kind_may_set_its_thing_s_keys_and_they_are_saved_with_the_mark`;
`a_cut_after_the_act_then_a_second_run_makes_nothing_and_marks_it`;
`a_thing_made_and_gone_is_made_again`;
`a_thing_removed_is_made_anew_by_a_later_ensure`;
`a_thing_there_but_not_as_described_is_refused`;
`retiring_marks_removed_after_the_removal`;
`a_cut_after_a_removal_then_a_second_run_removes_nothing_and_marks_it`;
`a_thing_that_may_not_be_removed_stays_made_with_its_reason`.
`install/tests/account.rs`, against the stand-in:
`the_account_is_a_system_account_with_a_locked_password_and_a_closed_home`;
`an_account_of_the_name_that_no_install_made_is_refused`;
`a_home_s_directory_left_without_its_account_is_refused`;
`an_account_cut_after_its_group_is_finished_and_also_removable`;
`an_account_cut_before_its_uid_was_recorded_is_finished_and_also_removable`;
`the_uid_is_saved_before_the_account_s_next_command`;
`lingering_brings_the_account_s_manager_up_and_the_program_waits_for_it`;
`the_account_is_not_removed_while_a_program_of_its_runs`;
`what_the_account_owned_in_the_temporary_directories_goes_with_it`;
`removing_the_account_leaves_the_stand_in_as_it_was` (snapshots equal but
for what the trials found a real system keeps).

Verify: `cargo test -p weforge-install --test journal --test account`, clippy, fmt.

Commit: `Journal every act in the receipt before it is made, and make the factory's account by it`.

- [ ] **Step 1: write the journal's tests**; expected: fail to build.
- [ ] **Step 2: write the trait and the journal.**
- [ ] **Step 3: write the account's tests, the three kinds and their programs in the stand-in.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.4: placing the factory on a new key

**Covers:** 3

**Files:**
- Create: `install/src/install.rs`, `install/src/ports.rs`, `install/src/contract.rs`, `install/src/kinds/port.rs`, `install/src/kinds/placed.rs`, `install/tests/new_key.rs`, `install/tests/ports.rs`
- Modify: `install/src/main.rs`, `install/src/testing/programs.rs`, `install/Cargo.toml` (`toml`, to read the contract)

**Brief:**

The script hands over with Nix on the machine, the factory in its store and
a receipt that says so (the spec's steps 9 and 10). The installer program
now places the factory. This task is the form on a new key, up to and
without the key: the account, the ports, the account contract applied as
the account, and the factory's identities. `weforge-install install` is the
subcommand the script runs; it reads the receipt, and everything it needs
is there.

`src/install.rs`: `pub fn install(machine: &mut dyn Machine, receipt: &mut
Receipt, factory: &Factory) -> Result<(), Stop>`, where `Factory` is the
store path the program runs from and the paths under it (`bin/`, the
manifest, the units). The subcommand takes the lock first
(`weforge-install install [--lock-fd <n>]`), then reads the receipt. It
refuses a receipt whose state is not `installing`
or whose release in use is not the store path it runs from. For `new-key`,
in this order, each through `journal::ensure`:

1. `account`, then each `membership` the script listed as `intended`
   (where the machine's Nix admits a group to its daemon, the script found
   the group's name and listed the membership; Task 6.4), then `lingering`.
2. `supervisor-port`, id `supervisor`. Where the receipt already holds the
   thing, its `port` is used again, whatever now listens there, since on a
   second run that is the factory's own supervisor. Otherwise
   `ports::free(machine, 18372)` gives the first port at or above the
   start, below 32768, that no row of `/proc/net/tcp` or `/proc/net/tcp6`
   in the listening state holds on any address, and the thing is intended
   with it. The kind's `make` writes, as the account, `~/.gc/supervisor.toml` with `[supervisor]`
   and `port`, the directory made 0700; its `there` reads the file back as
   the account. It is written before any `gc` runs in the account, because
   a `gc` without it answers from another account's supervisor on the usual
   port (Decisions, Gas City).
3. `placed:profile`: as the account, see that the directory
   `~/.local/state/nix/profiles` exists (`mkdir -p`), then `<nix_bin>/nix-env
   --profile ~/.local/state/nix/profiles/weforge-factory --set <factory>`,
   which an account Nix does not trust may do (What the trials settled,
   Roots). `there`
   reads where the profile points, as the account.
4. `placed:unit`: as the account, `systemctl --user link
   <profile>/share/systemd/user/weforge-factory.service`, `enable`, and
   `start`; then wait, at most two minutes, until `<profile>/bin/gc
   supervisor status` answers that it runs. The port was settled first, so
   the unit is never started against a held port, which it would retry
   every five seconds.
5. `placed:identities`: as the account, with the factory's own tools,
   `dolt config --global --add user.name "WeForge factory"` and
   `user.email "weforge-factory@localhost"`, and the same two for git,
   as `git config --file <home>/.gitconfig user.name ...`, run from the
   home, since every git call of the program has its global file set to
   nothing (Global Constraints). They mark which program wrote, and are not the
   person's identity on a forge.

`src/contract.rs` reads the factory's `share/weforge-factory/manifest.toml`
with the `toml` crate into entries with `path`, `kind`, `made_by`,
`removed_by`, `kept` and `form` (Task 3.1), and answers the two questions
the library asks of it: the entries of a form, and whether an entry is the
person's to keep. On a new key the install lists none of them in the
receipt, since the account's whole home goes with the account; the
`placed` things record only how far the placing got, so that a second run
and `status` can say.

Tests in `install/tests/new_key.rs`, against the stand-in, starting from
the fixture `new-key-installing.toml` and a world that holds what the
script left (Nix with a daemon, the factory's paths in the store):
`the_account_s_manager_is_up_before_anything_is_placed_in_it`;
`the_supervisor_s_settings_are_written_before_the_first_gc_runs` (the
stand-in's `gc` fails the test if it runs in an account with no
`supervisor.toml`);
`the_unit_is_started_only_after_its_port_is_settled`;
`the_profile_is_set_as_the_account_and_points_at_the_factory`;
`the_unit_is_linked_from_the_profile_enabled_and_active`;
`the_identities_name_the_factory`;
`where_nix_admits_a_group_the_account_joins_it_and_no_other`;
`nothing_is_written_in_the_person_s_home` (the person's home in the world
is unchanged, byte for byte);
`nothing_of_the_person_s_environment_reaches_the_account` (a marker in the
world's environment for the administrator is in no command run as the
account);
`a_receipt_for_another_release_is_refused`;
`an_install_that_cannot_take_the_lock_changes_nothing`.
`a_second_run_keeps_the_port_the_receipt_holds_though_the_factory_now_listens_on_it`.
`install/tests/ports.rs`: `the_first_free_port_at_or_above_the_start_is_given`;
`a_port_held_on_any_address_is_not_free` (loopback, every address, and the
same in the second file); `a_port_at_32768_or_above_is_never_given`;
`on_a_new_key_the_usual_port_is_left_free`.

Verify: `cargo test -p weforge-install --test new_key --test ports`, clippy, fmt.

Commit: `Place the factory in an account of its own: its ports, its profile, its unit and its identities`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the ports, the contract's reader and the two kinds.**
- [ ] **Step 3: write the install's order for a new key, and the stand-in's programs.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.5: the person's key and the node

**Covers:** 3

**Files:**
- Create: `install/src/key.rs`, `install/src/kinds/key.rs`, `install/src/kinds/node.rs`, `install/tests/key.rs`, `install/tests/node.rs`
- Modify: `install/src/install.rs`, `install/src/testing/programs.rs`

**Brief:**

On a new key the install makes the key the factory signs with. It is the
person's from its making, their one identity on Radicle, and it is never
destroyed (the spec's "The person's key and the node" and "The boundary, on
a new key", The key). It is the last thing the install makes before the
node, after everything else of the step has succeeded, so that an install
which fails earlier leaves nothing of the person's to hand back.

`src/key.rs`:

```rust
/// The identity, `did:key:z6Mk...`, of an OpenSSH private key, from the key itself.
pub fn identity(private_key: &str) -> Result<String, String>;
/// Whether the key file needs a passphrase.
pub fn encrypted(private_key: &str) -> Result<bool, String>;
/// The node's id is the identity without `did:key:`.
pub fn node_id(identity: &str) -> &str;
```

`identity` parses the key with `ssh-key`, takes the 32 bytes of the
Ed25519 public key, puts the bytes `0xed 0x01` before them, and writes them
in base 58 with Bitcoin's alphabet after `z`. The identity is never read
from the public file beside the key, which a worker can replace: the
Radicle trial saw `rad self` print whatever identity that file held. For an
encrypted key `identity` reads the public half the key file itself carries
unencrypted.

The key is two things in the receipt, so that a cut between them is a
state the receipt names and both directions can start from:

- `placed:key`, the key in the account. `there` is `Yes` where, read as
  the account, `~/.radicle/keys/radicle` is a regular file. `make`: as the
  account, with the factory's `rad`, `rad auth --alias <the person's
  login>` with `RAD_PASSPHRASE` set and empty, no `SSH_AUTH_SOCK`,
  standard input closed and a `umask` of 077 (run through `sh -c 'umask
  077; exec "$0" "$@"'`). It is never run where a key is there: `rad auth`
  on a home with a key would not make a second, and the kind does not rely
  on that.
- `key-copy`, id `/var/lib/weforge-factory/key`, the administrator's own
  copy, which is what the uninstall hands back, since a worker can
  overwrite the account's. `make`, with a cut between each step: see that
  the directory exists, mode 0700, the administrator's; read the two key
  files as the account (`cat`, as the account, the output taken; the
  administrator never opens a path in the home); derive the identity from
  the private key; write the private key 0600 and then the public file,
  each beside its path and renamed over; set `key_identity` in the
  receipt. `there`: `Yes` where the copy holds both files and the private
  key's identity is the receipt's; `Partly` where the directory or one file
  is there and the receipt has no identity yet; `No` where nothing is;
  `Other` where the receipt has an identity and the copy's differs.
- `fn recover_key(machine, receipt) -> Result<(), Stop>` is what both
  directions call first when the receipt holds `placed:key` as `made` (or
  `intended` with a key found in the account) and `key-copy` not `made`:
  it finishes the copy from the key that is there. No worker has run in
  the account before the install is complete, so that key is the one `rad
  auth` made. A second run of the install calls it before going on; an
  undoing calls it before its handover (Task 5.7). Neither ever runs `rad
  auth` again once `placed:key` is `made`.
- `key-copy`'s `remove` is one of the uninstall's last acts, and only
  after the key is in the person's hands (Task 5.5).

The `placed:node` kind and the `node-port` kind:

- `node-port`, id `node`: the port the receipt holds, or, where it holds
  none, `ports::free(machine, 18776)`.
- `placed:node` `make`: as the account, write `~/.radicle/config.json`,
  keeping what `rad auth` wrote and setting `node.alias` to the login,
  `node.listen` to `["127.0.0.1:<port>"]`, `node.peers` to `{"type":
  "static"}` and `node.connect` to `[]` (read it as JSON, set the four,
  write it whole). Without the static peers a fresh node dials public
  bootstrap nodes, which the trial saw. Then `systemctl --user link
  <profile>/share/systemd/user/weforge-factory-radicle.service`, `enable`
  and `start`, and wait, at most a minute, until `rad node status --only
  nid` prints the node id of the receipt's identity.

In `install.rs`, after `placed:identities`: `node-port`, `placed:key`,
`key-copy`, `placed:node`.

Tests. `install/tests/key.rs`: `the_identity_of_a_key_is_what_its_public_half_encodes_to`
(a key the test makes with `ssh-keygen` where it finds it; the test takes
the 32 key bytes from `ssh-keygen -y`'s output and writes the encoding out
in plain arithmetic, apart from the library's);
`a_recorded_identity_survives_decoding_and_encoding` (the identity the
plan's trial recorded, `did:key:z6MkhykfkNDeC9wDr7dM4Gt5PY91SPdhJfG2zQP3JyYeq9Wm`:
its base 58 text decodes to `0xed 0x01` and 32 bytes, and encoding those
gives the text back);
`the_identity_is_read_from_the_key_and_not_from_the_file_beside_it`;
`an_encrypted_key_is_said_to_be`; `a_file_that_is_no_key_is_refused`.
`install/tests/node.rs`, against the stand-in:
`the_key_is_made_with_an_empty_passphrase_no_agent_and_a_closed_umask`;
`the_key_is_made_after_everything_else_of_the_step` (with the unit made to
fail, no key exists);
`the_administrator_s_copy_is_the_account_s_key_and_only_the_administrator_reads_it`;
`the_receipt_names_the_identity_of_the_key_itself`;
`a_cut_between_the_key_and_its_copy_is_finished_by_copying_the_same_key`;
`a_cut_between_the_copy_s_two_files_is_finished_without_a_second_key`;
`rad_auth_is_never_run_where_a_key_is_there`;
`a_second_run_keeps_the_node_s_port`;
`the_node_listens_on_loopback_alone_at_a_port_of_its_own`;
`the_node_dials_nobody` (the settings written);
`the_node_s_port_is_not_radicle_s_usual_one_and_is_in_the_receipt`;
`the_node_runs_beside_a_node_of_the_person_s_own` (a node of the person's
on 8776 in the world);
`the_install_waits_until_the_node_answers_with_the_key_s_id`.

Verify: `cargo test -p weforge-install --test key --test node`, clippy, fmt.

Commit: `Make the person's key in the factory's account, keep the administrator's copy, and start the factory's node on loopback`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the identity's arithmetic and the key's kind.**
- [ ] **Step 3: write the node's kinds and the stand-in's `rad`.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.6: placing the factory on the person's own identity

**Covers:** 4

**Files:**
- Create: `install/src/own.rs`, `install/src/agent.rs`, `install/src/cities.rs`, `install/src/kinds/place.rs`, `install/src/kinds/profile.rs`, `install/src/kinds/dolt.rs`, `install/tests/own_identity.rs`, `install/tests/agent.rs`
- Modify: `install/src/install.rs`, `install/src/key.rs`, `install/src/testing/programs.rs`

**Brief:**

A person who already has a Radicle identity on the machine may choose to
run the factory on it. Then no account is made: the factory runs as the
person, in their home, on their key and their node, and the install's care
is the opposite of the other form's. There it kept everything of the
person's out of reach; here it must change nothing of the person's that it
was not asked to, and remember exactly what it added (the spec's "What the
install leaves on the machine", on the person's own identity, and "No
boundary"). Every act of this task is made as the person, `Who::Person`,
never with the administrator's rights, since the person's home is the
person's.

`src/own.rs`: `pub fn place(machine, receipt, factory) -> Result<(), Stop>`,
called from `install` for `own-identity`, in this order:

1. **The factory's Radicle tools work with the person's node**, before
   anything is placed. With `RAD_HOME` the receipt's `radicle_profile`: `rad
   node status --only nid`; where it exits with 2 the node is not running,
   there is nothing to confirm, and the closing words will say so. Where it
   prints an id: `rad node config` must exit 0 and print JSON, and the id
   must be the node id of the profile's key (`key::identity` of the private
   key, read as the person). Any failure is `Stop::Failed` with one
   sentence that names both versions as far as they are known, and the
   install undoes itself like any other failure.
2. **What exists is recorded before anything is made.** For every entry of
   the account contract for this form with `removed_by = "uninstall"`,
   `journal::ensure` a `place` with `existed` set from the machine now and
   `kept` from the contract. For every directory the install will have to
   make above a place, the profile or a unit's link (`~/.local/state/nix/profiles`,
   `~/.config/systemd/user` and each missing parent), a `directory-above`,
   whose `make` makes it and whose `remove` removes it only where it is
   empty. A place's own `make` does nothing: the factory and its tools make
   the places as they run. Its `there` is `Yes` once it is recorded.
3. `supervisor-port`: the usual port, 8372, where it is free, else
   `ports::free` from 8373; written as the person to `~/.gc/supervisor.toml`
   as on a new key. (The script refused this form where `~/.gc` existed, so
   the directory is the install's to make.)
4. `profile`, id the profile's path: as the person, `nix-env --profile ...
   --set <factory>`.
5. `unit-link`, twice, ids the link's path and the enablement link's:
   `systemctl --user link` and `enable`, then `start` and the wait for `gc
   supervisor status`, as on a new key. No lingering is touched.
6. `dolt-identity`, each of the two values by itself: where `dolt config
   --global --get user.name` answers nothing, set it from the person's git
   identity, read as the person with `git config --file ~/.gitconfig --get
   user.name` and, where that answers nothing, the same of
   `~/.config/git/config` (the files are named because every git call of
   the program has its global file set to nothing; Global Constraints), or
   their login name where they have none; and likewise `user.email`,
   from git's or `<login>@localhost`. A value
   the person already has is never replaced. The thing's keys `name` and
   `email` hold what the install set of each, empty where it set nothing,
   so that the uninstall unsets exactly that and only while it still holds.
   Where both were already set, there is no thing.

It writes no line to a shell's startup file, no setting of the person's
Radicle profile or node, starts no node, and makes no copy of the key.

`src/cities.rs`: `pub struct City { pub name: String, pub path: String,
pub rigs: Vec<String> }` and `pub fn registered(machine, receipt) ->
Result<Vec<City>, String>`, which reads `~/.gc/cities.toml` as the
factory's account or the person (`cat`, the text parsed as TOML:
`[[cities]]` with `path` and `name`) and each city's rigs from its
`city.toml` (`[[rigs]]` with `path`), read the same way. A path is data
and must be absolute and inside the home. A missing registry is no city.

`src/agent.rs` and `key::can_sign`, for the install's closing check, for
`status` and for `start`:

```rust
/// The public keys an SSH agent at `socket` holds (the agent protocol's
/// request for identities, over the socket, with a two second limit).
pub fn held(socket: &Path) -> Result<Vec<Vec<u8>>, String>;

pub struct Signing {
    pub new_sessions: Result<&'static str, String>, // why they can, or what to do
    pub running: usize,          // sessions of the factory's that run now
    pub running_cannot: usize,   // of those, the ones that cannot sign
}
/// Whether the factory's sessions can sign with the profile's key.
pub fn can_sign(machine: &mut dyn Machine, receipt: &Receipt, cities: &[City]) -> Result<Signing, String>;
```

A session signs only where its process has the socket of an agent that
holds the key, and the plan's trial showed that a session gets that
variable from the supervisor's own environment at the session's start and
from nowhere else (What the trials settled, The agent's socket). A
session that was already running keeps the environment it started with.
So `can_sign` answers two questions and never merges them. For sessions
started from now on: the key file is unencrypted, or the agent whose
socket the supervisor's process has (`systemctl --user show -p MainPID`,
then `/proc/<pid>/environ`, as the person) holds the key, compared by the
public half the key file carries; otherwise what to do, `run weforge start
from a shell in which your key is unlocked`. For sessions that run now:
each process of the person's whose environment holds `GC_CITY=<a
registered city's path>` (Task 5.1's way of finding them) is asked the
same by its own environment, and those that cannot sign are counted, so
that the person is told that sessions started before the key was unlocked
sign again once they are restarted. It never signs anything and stores no
passphrase.

Tests in `install/tests/own_identity.rs`, against the stand-in with a
person who has a profile, a key and a node:
`no_account_is_made_and_no_lingering_is_changed`;
`every_act_is_made_as_the_person` (no command of this form runs as the
administrator but the receipt's own writes);
`tools_that_do_not_work_with_the_person_s_node_stop_the_install_before_anything_is_placed`
(a node that answers status and garbles its settings);
`a_node_that_is_another_identity_s_stops_the_install`;
`a_stopped_node_is_gone_on_past`;
`each_place_is_recorded_with_whether_it_existed` (a `~/.dolt` there before:
`existed = "yes"`; `~/.cache/beads`: `no`);
`directories_made_above_a_place_are_recorded_and_those_found_are_not`;
`the_dolt_identity_is_set_only_where_none_is_set`;
`a_dolt_email_the_person_has_is_kept_when_only_the_name_is_missing`
(and the other way round);
`the_dolt_identity_comes_from_the_person_s_git_identity_or_their_login`;
`the_person_s_radicle_profile_and_node_are_not_changed` (snapshot of that
part of the world);
`no_shell_startup_file_is_written`;
`the_usual_port_is_taken_when_free_and_another_when_held`.
`install/tests/agent.rs`, with an agent the test serves on a socket in its
temporary directory, speaking the two messages:
`an_agent_that_holds_the_key_is_seen_to`;
`an_agent_that_holds_another_key_is_not`;
`a_socket_nobody_serves_is_an_answer_not_a_hang`;
`an_unencrypted_key_can_sign_with_no_agent`;
`an_encrypted_key_with_no_socket_in_the_supervisor_s_environment_cannot_and_says_what_to_do`;
`a_session_started_before_the_socket_was_passed_is_counted_as_unable_to_sign`.

Verify: `cargo test -p weforge-install --test own_identity --test agent`, clippy, fmt.

Commit: `Place the factory on the person's own identity, as the person, recording what was there before`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the check of the tools against the node, and the kinds.**
- [ ] **Step 3: write the agent's question and `can_sign`.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.7: the command placed, the install's own checks, and its closing words

**Covers:** 5

**Files:**
- Create: `install/src/kinds/command.rs`, `install/src/cross.rs`, `install/script/crossing-line.sh`, `install/src/check.rs`, `install/src/words.rs`, `install/tests/command.rs`, `install/tests/cross.rs`, `install/tests/check.rs`, `install/tests/words.rs`
- Modify: `install/src/install.rs`, `install/src/testing/programs.rs`

**Brief:**

The install ends by giving the person the one command they will type from
now on, checking its own work on the machine as it is, and telling them
what it did (the spec's steps 11 to 13).

**The command** (`kinds/command.rs`). The script, running as the person,
looked for a `weforge` on the person's path and passed what it found in
the receipt's `command` thing as `intended`, with `how` and the path (Task
6.4): `/usr/local/bin/weforge` and `placed` where the person has none; the
file's own path, links resolved, and `updated` where they have one. `make`
writes `<factory>/libexec/weforge` there, beside the path and renamed over,
mode 0755: with the administrator's rights for a file under `/usr/local`,
and as the person for a file in the person's home, which stays theirs.
`there` compares the file's SHA-256 with the factory's copy. No second
program of the name is placed anywhere. `remove` removes a command that
was `placed` and leaves one that was `updated`, by the liaison's reading
that a command the person already had stays, at the newer version.

**The crossing's line** (`cross.rs`). The one road from the person into
the factory's account is a single command line (What the trials settled,
The crossing). It is written here, in the library, because the install
checks it at its end, `status` reports on it, and the command's `run` and
`shell` use it (Task 7.2).

```rust
pub const NO_TERMINAL_BETWEEN: i32 = 97;

/// What may cross: the terminal's type and the language settings.
pub struct Carried { pub term: String, pub language: Vec<(String, String)> }
/// From the caller's variables: `TERM`, `LANG` and every `LC_*`, each only
/// where its value is at most 64 characters of letters, digits and `_.@+-`.
pub fn carried(variables: &[(String, String)]) -> Carried;
/// The number of this process's controlling terminal, 0 where it has none.
pub fn terminal() -> u64;
/// The crossing, as the arguments of `sudo`.
pub fn command_line(receipt: &Receipt, carried: &Carried, terminal: u64, program: &[String]) -> Vec<String>;

pub enum Between { Yes, No, NoTerminal }
/// Whether `sudo`, as this machine has it, puts a terminal of its own
/// between a caller and the factory's account. Changes nothing.
pub fn terminal_between(machine: &mut dyn Machine, receipt: &Receipt) -> Result<Between, String>;
```

`command_line` gives `-H -u <account> /usr/bin/env -i HOME=<home>
USER=<account> LOGNAME=<account> SHELL=<the account's shell>
XDG_RUNTIME_DIR=/run/user/<uid> PATH=<path> TERM=... LANG=... [LC_...=...]
/bin/sh -c <line> sh <terminal> <program>...`, with the account, uid and
home from the receipt's `account` thing, and the path
`<home>/.local/state/nix/profiles/weforge-factory/bin`, then
`/usr/local/bin:/usr/bin:/bin`, then
`/nix/var/nix/profiles/default/bin`. `env` and the shell are named by
their absolute paths, so that the line's own check is run by the system's
shell and not by a program of the profile's, which a worker can replace.
The line is the file `install/script/crossing-line.sh`, which the library
takes in at its build (`include_str!`) and the script's generator copies
(Task 6.2), so that the two cannot differ. It uses the shell's own words
and no other program:

```sh
p=$1; shift
read -r s </proc/self/stat || exit 97
s=${s##*) }; s=${s#* }; s=${s#* }; s=${s#* }; s=${s#* }; t=${s%% *}
case $t in ''|*[!0-9]*) exit 97 ;; esac
if [ "$t" = 0 ]; then
  if [ -t 0 ] || [ -t 1 ] || [ -t 2 ]; then t=held; p=held; fi
fi
if [ "$t" = "$p" ] && [ "$p" != 0 ]; then
  echo 'sudo on this machine runs a command on your own terminal; turn use_pty on in its settings and run again.' >&2
  exit 97
fi
cd "$HOME" && exec "$@"
```

It reads the shell's own line of `/proc/self/stat`, drops everything
through the last `)`, and takes the fifth field of the rest, which is the
number of the process's controlling terminal. Its first argument is the
caller's number. It refuses in two cases, each before anything of the
account's runs. Where it has a controlling terminal and that is the
caller's, `sudo` put no terminal between. And where it has no
controlling terminal and one of its three streams is a terminal all the
same, the stream is one the caller handed down: `sudo` makes its own
terminal only for a caller that has a controlling terminal, so a caller
without one (started under `setsid`, for one) would otherwise pass its
terminal straight through. A run with no terminal anywhere has none to
protect and goes on. `sudo` closes every other descriptor of the
caller's. On a pseudo-terminal the line refused its own terminal's
number, refused a terminal handed down to a shell with no controlling
terminal, and ran the program for another number and with no terminal at
all, under `dash` and `bash` (the plan's check, on WeForge's machine).
`terminal()` reads the same field of the library's own
process, in Rust. `terminal_between` runs the whole crossing as
administrator, `sudo` and `command_line`'s arguments, with the program
`/bin/sh -c :` and the installer program's own terminal number:
`No` where the status is 97; otherwise `NoTerminal` where that number is
0 and `Yes` where it is not; and any status but 0 and 97 an error that
names it.

**The checks** (`check.rs`): `pub fn own_work(machine, receipt) ->
Vec<Finding>`, changing nothing, each finding a sentence and whether it
fails the install. In both forms: the supervisor's unit is active, has not
restarted, and `gc supervisor status` answers. On a new key: the node
answers with the key's id; the account is in no group that carries the
administrator's rights on this system (`sudo`, `wheel`, `admin`), and in
no group at all but its own and, where the receipt lists the membership,
`nix-users`; no rule of `sudo` gives it anything, by the two checks of
What the trials settled (The checks of `sudo`): the administrator's
listing of the account's rules holds none, with the same listing of the
person's rules as the control that this `sudo` can list them, and,
acting as the account, `sudo -n true` fails; no `trusted-users` entry of Nix's settings names it or a group
of its, and, acting as the account, `nix store info` prints `Trusted: 0`
(What the trials settled, The daemon and whom it admits); acting as the
account, the person's home cannot be entered (`cd` to it as the account
fails); and the crossing gives the account no handle on the person's
terminal (`cross::terminal_between` is not `No`; `NoTerminal`, an install
run with no terminal at all, is reported and fails nothing, since the
crossing checks again each time it is used).
Each of these fails the install where it does not hold. On the person's
own identity: whether the person's node runs and whether the factory can
sign (`key::can_sign`), each reported and neither failing; and the rule
that lets the person become administrator without a password, where the
script recorded one, repeated. Then the receipt's state becomes `installed`
and is saved.

**The closing words** (`words.rs`): `pub fn installed(receipt, findings,
facts) -> Vec<String>`, what the spec's "What the person is told" fixes:
what was installed, its version and its form; the identity the factory
signs with; `weforge stop`, `start`, `status` and `uninstall`, each in a
line; on a new key what the separation covers and what it does not, the
spec's seven points, each in a line; on the person's own identity that
nothing is separated, any rule found that lets the workers become
administrator with what it allows and the two safer paths, whether the node
runs and whether the factory can sign; when the factory runs on this
machine, from boot on a new key, and on the person's own identity with
their session, or from boot where their account already lingers (read with
`loginctl show-user`); that an idle factory keeps a few periodic checks
running, which spend tokens once a provider is logged in (Task 9.1 puts
the measured figure here); where the release was not tested on this
system, that it was not; and no next step, since the first run does not
exist yet. Until it exists the closing words name only what exists.

Tests. `install/tests/command.rs`:
`with_no_weforge_the_command_is_placed_as_the_administrator_s`;
`a_weforge_in_the_person_s_home_is_updated_where_it_is_as_the_person`;
`no_second_program_of_the_name_is_placed`;
`an_updated_command_is_left_at_an_uninstall_and_a_placed_one_removed`;
`the_copy_placed_is_the_factory_s_byte_for_byte`.
`install/tests/cross.rs`:
`the_line_empties_the_environment_and_sets_only_its_own`;
`only_the_terminal_s_type_and_the_language_settings_are_carried`;
`a_value_with_a_control_character_or_of_great_length_is_not_carried`;
`a_missing_terminal_type_is_dumb_and_a_missing_language_is_c_utf_8`;
`the_program_and_its_arguments_follow_the_line_unchanged`;
`env_and_the_shell_are_named_by_their_absolute_paths`;
`the_line_refuses_a_caller_whose_terminal_is_its_own` (the test runs
`/bin/sh -c <line>` itself, with no `sudo`, on a pseudo-terminal it
opens and makes the child's controlling terminal: once with another
number and a program that prints the shell's own, then with that number,
which must exit 97 and run nothing);
`the_line_refuses_a_terminal_handed_down_to_a_shell_with_no_controlling_terminal`
(the child in a session of its own, the pseudo-terminal as its three
streams, the caller's number 0);
`the_line_runs_the_program_where_there_is_no_terminal_at_all`;
`the_line_runs_the_program_in_the_account_s_home_when_the_terminals_differ`.
`install/tests/check.rs`: `a_unit_that_keeps_restarting_fails_the_install`;
`an_account_in_an_administrator_s_group_fails_the_install`;
`a_sudo_rule_for_the_account_fails_the_install` (one that frees it of
the password, one that asks for it, and one for a single command);
`a_sudo_that_cannot_list_another_account_s_rules_fails_the_install_and_says_the_check_could_not_be_made`
(the control);
`an_account_in_any_group_but_its_own_and_nix_users_fails_the_install`;
`an_account_nix_trusts_fails_the_install`;
`a_home_the_account_can_enter_fails_the_install`;
`a_sudo_that_puts_no_terminal_between_fails_the_install`;
`an_install_with_no_terminal_reports_that_and_fails_nothing`;
`on_the_person_s_own_identity_a_stopped_node_and_a_locked_key_are_reported_and_fail_nothing`;
`the_receipt_is_marked_installed_only_when_no_check_failed`.
`install/tests/words.rs`, squashing the text and asserting phrases:
`the_words_name_the_version_the_form_the_identity_and_the_four_commands`;
`on_a_new_key_each_of_the_seven_things_the_separation_does_not_cover_is_said`;
`on_the_person_s_own_identity_the_words_say_that_nothing_is_separated`;
`a_passwordless_rule_is_named_with_what_it_allows_and_the_two_safer_paths`;
`the_words_say_when_the_factory_runs_on_this_machine` (three cases);
`an_untested_system_is_said`; `no_next_step_is_named`.

Verify: `cargo test -p weforge-install --test command --test cross --test check --test words`, clippy, fmt.

Commit: `Place or update the person's command, check the install's own work, and say what was installed`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the command's kind and the crossing's line.**
- [ ] **Step 3: write the checks and the words, and call them from `install`.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 4.8: the second run, and every cut

**Covers:** 6

**Files:**
- Create: `install/tests/second_run.rs`, `install/tests/support/scenario.rs`
- Modify: `install/src/install.rs`, `install/src/main.rs`, `install/src/journal.rs` (only what the tests show wrong)

**Brief:**

An act can succeed on the machine and fail to reach the record, and a run
can stop anywhere: a lost connection, a closed terminal, a loss of power.
The spec's answer is that the one line, run again, reads the receipt,
looks at what is on the machine, and finishes the install (the spec's
"When a step fails"; library record, 1 to 4 and 12). Each kind's question
and the journal's order were written for this. This task proves it for the
whole install, in both forms, at every point at which a run can be cut,
and fixes what the proof finds.

`install::install` already resumes by construction, since every step goes
through `journal::ensure`. Make the rest of the rule true in it:

- a receipt `installing` is finished; a receipt `installed` is said to be
  installed, with the version, and nothing is done; a receipt
  `uninstalling` is refused in one sentence that names `--uninstall`. An
  install never starts as if the machine were clean when a receipt exists;
- a receipt for another person than the one the script passed is refused,
  naming that person;
- a step that fails leaves the receipt as it stands and returns the
  failure in one sentence. (The undoing of a failed install is part 5's,
  Task 5.7, since from the moment the key is made an undoing is a
  handover.)

`install/tests/support/scenario.rs`: for each form, a function that makes
the world and the receipt as the script leaves them, and `fn
run_to_the_end(world) -> Result<(), Stop>`. `fn cut_points(form) ->
Vec<String>` runs an install with no cut and returns the names of every
cut it passed, in order, from the world's record.

The tests, in `install/tests/second_run.rs`, each for both forms:

- `an_install_cut_at_any_point_is_finished_by_a_second_run`: for each cut
  point in turn, a fresh world; run to the cut; run again with no cut; then
  the receipt is `installed`, the world equals the world of an install that
  was never cut (compared by `snapshot`, apart from the clock and the two
  keys, which are made anew in each world, so the comparison takes the
  identities from each receipt), and no thing was made twice (the world
  counts each `useradd`, each `rad auth`, each profile set);
- `an_install_cut_twice_is_finished_by_a_third_run`: every pair of cut
  points, the second at or after the first;
- `a_second_run_never_makes_a_second_key`: the cuts around the key
  especially, asserting one identity over the three runs;
- `a_second_run_of_a_finished_install_changes_nothing` (snapshots equal);
- `a_receipt_that_is_uninstalling_is_refused_and_names_the_flag`;
- `a_receipt_for_another_person_is_refused`;
- `a_step_that_fails_leaves_the_receipt_readable_and_says_why` (each
  program of the stand-in made to fail once, in turn: the receipt parses,
  its state is `installing`, and the failure's sentence names the step).

The hypothesis each cut test states is the same: after a cut at this point,
a second run reaches the installed state (library record, 12). Where a cut
test fails, the fix is in the kind's question or the journal's order, and
the commit says which.

Verify: `cargo test -p weforge-install --test second_run`, then the whole
crate's tests, clippy, fmt.

Commit: `Finish an install from a cut at any point, in both forms`.

- [ ] **Step 1: write the scenario helpers and the tests**; expected: some fail.
- [ ] **Step 2: make the receipt's states and the refusals true in `install`, and fix what the cuts show.**
- [ ] **Step 3: run the crate's tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.9: the pack's record

**Covers:** 7

**Files:**
- Create: `docs/adr/NNNN-the-light-install-is-a-short-script-then-a-program-of-the-definition-and-its-receipt-is-the-uninstall-s-only-list.md`, `NNNN` the next free number in `docs/adr/` at the build (0041 on 2026-12-05)
- Modify: `docs/roadmap.md` (one line naming the record, where it lists the pack's decisions)

**Brief:**

The mechanism this part begins is a decision someone would need the reason
for before undoing it (ADR 0001's test), so it is recorded in the pack's
series in the same feature. Write the record in the series' form (`# N.
Title`, `Date:`, `## Status` with `Proposed`, Context, Decision,
Consequences), from the spec's "Approaches", "The script and the
statement", "The receipt" and "The boundary, on a new key". It records
four things, each with its reason and what was declined:

- the install is a short script and then a program of the definition, so
  that after the script one road brings everything to the machine and the
  hard parts are a tested program; one script for everything, and a
  self-contained installer fetched before Nix, were declined, and why;
- the receipt is the install's own list and the uninstall's only one: an
  entry is written before its act, a second run compares the list with the
  machine, and nothing the list does not hold is adopted or removed;
- trust is taken from the release's signed statement and its hashes, never
  from an address or a cache, in a signature namespace of the feature's
  own; and the known limit, that a server which keeps serving an old
  release cannot be told from one with nothing newer;
- nothing a worker wrote is run by the administrator or by the person: the
  administrator's side takes its programs from store paths the receipt
  lists, reads the account's home only as the account, and makes the
  handover from plain files and from repositories read as a stranger's.

It names weforge-commons' record of the same feature for the decisions
that bind other repositories, by the series' citation form, and amends no
record of this series.

Verify: `cargo test --test links --test pack`.

Commit: `Record the light install's mechanism: a short script, a program of the definition, and a receipt`.

- [ ] **Step 1: read the next free number.**
- [ ] **Step 2: write the record and the roadmap's line.**
- [ ] **Step 3: run the tests and commit.**

### Part 5: weforge-method, the uninstall and the handover

Repository weforge-method, rig `weforge-method`, as part 3. Built by the
dispatched path: one convoy over Tasks 5.1 to 5.7 in that order, slung after
part 4's merge.
The uninstall is where the feature keeps its promise: one command removes
the factory and leaves the machine as it was, with the person's key and
work in their hands. One rule fixes its order: nothing of the person's is
put at risk before it is safe, and nothing is removed before the person's
key and work are in their hands and checked (the spec's "The uninstall").
This part writes the stop, the handover, the removal and its last acts, the
uninstall on the person's own identity, and the undoing of an install that
failed, which is the same code. Like part 4 it is tested against the
stand-in at every merge, and for the packing against real files and real
`git`. The part is done when `weforge-install uninstall` leaves the
stand-in equal to the machine before the install in both forms, from a cut
at every point, with the handover in the person's home.

**Requirements**

1. The factory is stopped whole, in each form, with a check that nothing of
   it runs, and started again by one act.
2. The handover is packed as the account, takes no repository's own
   directory, reads every repository as a stranger's, follows no link, and
   lists every file's hash.
3. The person's Radicle home is made anew around the administrator's copy
   of the key, and a page says what each handed-back thing is and how to
   take it up.
4. The handover is moved into the person's home, closed to others, and
   checked there; a handover that fails leaves the account whole.
5. On a new key the uninstall then removes what the receipt lists, each
   marked, the last acts made by the command's own copy; Nix is left where
   the person has come to use it.
6. On the person's own identity the uninstall moves what is the person's to
   keep, removes what the install added and nothing it found, and leaves
   key, node, cities and repositories where they are.
7. A failed install undoes itself by the same code, handing the key back
   once it is made, and an uninstall or an undoing cut at any point is
   finished by a second run.

#### Task 5.1: the stop, the start, and the check that nothing runs

**Covers:** 1

**Files:**
- Create: `install/src/stop.rs`, `install/tests/stop.rs`
- Modify: `install/src/main.rs`, `install/src/testing/programs.rs`

**Brief:**

`weforge stop` ends everything of the factory's that runs, and the
uninstall begins with the same act, because nothing may write in the
account's home while it is packed and nothing a worker left there to start
later may start (the spec's "The command", start and stop, and "The
uninstall", step 2). Stopping is harder than it looks: the definition's
unit leaves the cities' sessions and stores running when the supervisor
stops, by design, so that an upgrade does not end work in flight. A plain
stop of the unit is therefore not a stop of the factory (Decisions, Gas
City).

`cities::registered` (Task 4.6) gives the registered cities and their
rigs, read as the factory's account or the person. They are read before
anything is stopped, since they are what the check afterwards matches by.

`src/stop.rs`:

```rust
pub fn stop(machine: &mut dyn Machine, receipt: &Receipt) -> Result<(), String>;
/// `agent`: the socket of the caller's key agent, on the person's own identity.
pub fn start(machine: &mut dyn Machine, receipt: &Receipt, agent: Option<&str>) -> Result<(), String>;
/// Whether the person stopped the factory: on a new key lingering is off,
/// on the person's own identity the factory's unit is not enabled.
pub fn stopped(machine: &mut dyn Machine, receipt: &Receipt) -> Result<bool, String>;
/// What of the factory's still runs; empty when nothing does. Changes nothing.
pub fn running(machine: &mut dyn Machine, receipt: &Receipt, cities: &[City]) -> Result<Vec<String>, String>;
```

`stop`, in both forms, as the account or the person:

1. Read the registered cities.
2. Where the supervisor's unit is active: `systemctl --user kill
   --signal=SIGINT --kill-whom=main weforge-factory.service`, once, and
   wait, at most a minute for each city and at least two, until the unit is
   inactive. The interrupt ends every city's sessions, stores and tmux
   server, and the supervisor exits with success, so the unit does not
   restart. It is sent once: a second request makes the supervisor exit at
   once and leave sessions behind.
3. Where the unit is inactive and `running` finds anything, a plain stop
   left it: start the unit, wait until `gc supervisor status` answers, and
   do step 2. This is the only road that leaves the registry intact; `gc
   stop <city>` would remove the city from it and is never used.
4. `systemctl --user stop weforge-factory.service`, which does nothing
   where it is inactive. On the person's own identity also `disable`, so
   that it does not start at their next login; that removes the unit's
   links, which `start` makes again. On a new key the units are not
   disabled (Decisions, The handover and the uninstall).
5. On a new key: stop the node's unit, then, as administrator, end every
   program of the account, its service manager among them, and keep it
   ended, by the acts of What the trials settled (Stop and start): the
   account set as expired (`usermod --expiredate 1`), so that nothing is
   launched for it on a schedule from here on; lingering off; the
   manager's unit stopped; the user's sessions ended; and the kill by uid
   repeated until `pgrep` finds nothing. The kill by uid is what ends a
   program that detached inside a crossing, which lives outside the
   account's manager. On the person's own identity the person's node is
   never touched, and nothing but the factory's unit is disabled.

On a new key steps 1 to 4 are acts as the account and need its manager.
Where the manager is not running (`/run/user/<uid>` is absent), the
factory was stopped before, or never started: those steps are skipped,
since nothing can be running under a manager that is not there, and the
stop goes straight to step 5, whose acts are each "see that this is so".
So a second stop succeeds and changes nothing.
6. `running` must be empty; otherwise the stop fails and names what runs.

`running` matches by the factory's own paths and never by a program's
name, because the person's own node, tmux and stores may run in the same
account on the person's own identity: the supervisor by the unit's main
process and by a listening row on the supervisor's port owned by the uid;
a store by a command line that holds `<city or rig path>/.beads/dolt`; a
city's tmux server by `tmux -L <city name> list-sessions` answering, with
the factory's `TMUX_TMPDIR`; and any process of the uid whose environment
holds `GC_CITY=<a registered city's path>`. On a new key it adds the
trials' check, as administrator: no process of the account's uid at all
(`pgrep -u <uid>` finds none), no manager of the account (`systemctl
is-active user@<uid>.service` is not `active`), and no `/run/user/<uid>`.

`start`: on a new key, clear the expiry (`usermod --expiredate ''`),
turn lingering on and wait for the manager, as the install did; the
units, still enabled, start with it, and the start sees that each is
linked, enabled and active (`placed:unit`'s and `placed:node`'s own
acts, which do what is missing) and waits until `gc supervisor status`
and `rad node status` answer. On the person's own identity: link the
factory's unit from the profile, enable it and start it, as the person,
by the `unit-link` kind's own act. The supervisor starts every
registered city by itself.

On the person's own identity `start` first passes the caller's key agent
to the factory's unit, where `agent` is given (Decisions, On the person's
own identity). It writes, as the person,
`$XDG_RUNTIME_DIR/systemd/user/weforge-factory.service.d/10-agent.conf`
with `[Service]` and `Environment=SSH_AUTH_SOCK=<the socket>`, runs
`systemctl --user daemon-reload`, and, where the supervisor already runs
with another value or none, restarts the unit, which keeps its sessions;
sessions started from then on have the socket. The path must be absolute
and hold no newline or quote. The drop-in is in the runtime directory, so
it is gone at the person's logout and nothing is left in their home. On a
new key `agent` is ignored: nothing of the person's crosses.

`weforge-install stop` and `weforge-install start [--agent-socket <path>]`
are the subcommands the command's verbs run.

Tests in `install/tests/stop.rs`, against the stand-in, whose supervisor
models the two stops the trial saw (a plain stop leaves the city's
programs, the interrupt ends them):
`the_supervisor_is_interrupted_once_and_everything_of_the_cities_ends`;
`a_plain_stop_of_the_unit_is_never_taken_for_a_stop_of_the_factory`;
`programs_a_plain_stop_left_are_ended_by_starting_and_interrupting`;
`the_registry_still_lists_every_city_after_a_stop`;
`on_a_new_key_the_units_stay_linked_and_enabled_through_a_stop`;
`on_the_person_s_own_identity_a_stop_removes_the_unit_s_links_and_a_start_makes_them_again`;
`on_a_new_key_no_program_of_the_account_runs_and_none_starts_at_a_restart`
(the world restarted);
`a_job_scheduled_for_the_account_does_not_run_while_it_is_stopped` (the
stand-in's `cron` launches nothing for an expired account, and the world
is moved past the job's time);
`a_second_stop_succeeds_with_no_manager_and_changes_nothing`;
`an_uninstall_after_a_stop_goes_on_from_the_stopped_account`;
`on_the_person_s_own_identity_the_person_s_node_tmux_and_store_are_not_touched`
(a node, a tmux server on the default socket and a Dolt server of the
person's own in the world, all still running);
`running_matches_by_path_and_not_by_name`;
`a_stop_that_leaves_something_running_fails_and_names_it`;
`start_brings_the_units_and_every_registered_city_back`;
`on_the_person_s_own_identity_start_passes_the_agent_s_socket_to_the_unit_alone`
(the drop-in is under the runtime directory, the person's manager's own
environment is unchanged, and nothing is written in the home);
`a_supervisor_running_without_the_socket_is_restarted_and_keeps_its_sessions`;
`on_a_new_key_no_socket_is_passed`;
`stop_then_start_leaves_the_world_as_it_was` (snapshots, apart from
process ids).

Verify: `cargo test -p weforge-install --test stop`, clippy, fmt.

Commit: `Stop everything of the factory's that runs, check that nothing does, and start it again`.

- [ ] **Step 1: write the tests and the stand-in's supervisor**; expected: fail to build.
- [ ] **Step 2: write the registry's reader, `running`, `stop` and `start`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 5.2: the packing, and its three rules

**Covers:** 2

**Files:**
- Create: `install/src/handover/mod.rs`, `install/src/handover/walk.rs`, `install/src/handover/archive.rs`, `install/src/handover/repository.rs`, `install/src/handover/manifest.rs`, `install/tests/handover_walk.rs`, `install/tests/handover_pack.rs`, `install/tests/support/trees.rs`
- Modify: `install/src/lib.rs`, `install/src/main.rs`, `install/Cargo.toml` (`tar`, `sha2`), `nix/install.nix` and `flake.nix` (the tests' `git`)

**Brief:**

Before the factory's account is removed, everything of the person's that
came to exist in it is packed for them: the handover (the spec's "The
uninstall", step 3). Everything in that account's home was the workers' to
write, and agents can be steered by what they read. So the packing is the
one place where the administrator's side reads what a worker wrote, and it
does so by three rules that hold throughout:

1. **No repository's own directory of git's is copied**, wherever the
   repository is found.
2. **A repository is read only as git reads one that someone else wrote**:
   its refs are fetched into a fresh repository over git's own transport,
   and no command is run that reads its working files through its
   configuration.
3. **Only plain files and directories are taken.** A link is kept as a link
   and never followed, and anything else is left and named.

The packing runs as the account, never as the administrator: the installer
program starts itself again as the account, `weforge-install pack`, by the
store path it runs from (Task 5.4 makes that call). It therefore works on
the real file system with the account's own rights and does not use
`Machine`. It writes into the directory it is given, which the
administrator made for it, and nothing in what it writes is in a form that
runs when it is opened: archives, files git reads, and text.

`src/handover/walk.rs`. One walk serves every archive:

```rust
pub enum Found {
    File { path: PathBuf, size: u64, mode: u32 },
    Directory { path: PathBuf, mode: u32 },
    Link { path: PathBuf, target: PathBuf },   // kept as a link, never followed
    Repository { git_dir: PathBuf, work_tree: Option<PathBuf> },
    LinkedWorkTree { work_tree: PathBuf, of: Option<PathBuf> }, // of: the repository it belongs to, where found
    Left { path: PathBuf, why: &'static str },  // named, not taken
}
pub fn walk(root: &Path, skip: &[PathBuf]) -> io::Result<Vec<Found>>;
```

It reads every entry with `symlink_metadata` and never opens a path through
a link. A directory is a repository's own when it holds a file `HEAD`, a
directory `objects` and a directory `refs`; the walk reports it as
`Repository` and does not enter it, except to report each directory under
its `modules/` that is itself such a directory, a submodule's repository,
as a repository of its own. Its work tree is the parent where the directory
is named `.git`, and none otherwise. A file named `.git` is a linked
worktree's pointer: it is never copied, being git's own, and never
followed with git, but it marks its directory as a work tree whose files
must not be lost. The walk reads it as text, accepts `gitdir: <path>` where
the path is absolute, inside the root and of the shape `<a repository's
own directory>/worktrees/<name>`, reports `LinkedWorkTree` with that
repository, and with `of: None` where the text is anything else. The
walk goes on into a linked work tree as into any directory. A socket, a named pipe
and a device are `Left`. A directory the account cannot read is `Left`.
Paths under `skip` are not visited. The result is sorted by path.

`src/handover/archive.rs`: `pub fn archive(root: &Path, found: &[Found],
into: &Path) -> io::Result<u64>` writes one uncompressed tar archive of the
files, directories and links under `root`, paths relative to `root`, with
the `tar` crate. Every entry has owner and group 0 with no names, its
mode's permission bits alone (no set-user, set-group or sticky bit), and its
own modification time. A link is stored as a link with its target as text.
A file that changes or vanishes while it is read is an error: nothing of
the account's should be running.

`src/handover/repository.rs`, by the recipe the Radicle trial ran against a
repository planted with hooks and settings (Decisions, Radicle; Global
Constraints, Git is always run cleaned):

```rust
pub struct Tools { pub git: PathBuf, pub rad: PathBuf, pub sqlite3: PathBuf }
pub struct Fetched { pub refs: Vec<(String, String)>, pub detached: Vec<String> }

/// Fetch every ref of `source` into a fresh bare repository at `fresh`.
pub fn fetch_all(tools: &Tools, source: &Path, fresh: &Path) -> Result<Fetched, String>;
/// Write `fresh`'s refs as one bundle, or nothing where it has no ref.
pub fn bundle(tools: &Tools, fresh: &Path, into: &Path) -> Result<bool, String>;
```

`fetch_all`: `git init -q --bare --template= <fresh>`, then

```
git --git-dir=<fresh> -c protocol.allow=never -c protocol.file.allow=always
  -c fetch.fsckObjects=true -c transfer.fsckObjects=true -c gc.auto=0
  -c maintenance.auto=false fetch -q --no-tags --no-recurse-submodules
  --no-write-fetch-head
  --upload-pack='<git> -c transfer.hideRefs=!refs -c uploadpack.hideRefs=!refs -c uploadpack.allowAnySHA1InWant=true upload-pack'
  <source> '+refs/*:refs/*'
```

The `--upload-pack` line is there because a setting planted in the source
can hide refs from a fetch with no error; only a setting on the serving
command's own line outranks it. Then every detached head is fetched by its
commit: read `<source>/HEAD` and each `<source>/worktrees/*/HEAD` as text,
and for each that is 40 hexadecimal digits fetch that commit into
`refs/kept/detached/<n>`, so that work on no branch is not lost. Then the
comparison, which is required and not a courtesy: `git --git-dir=<source>
for-each-ref` and the same on `<fresh>` must list the same names and
objects, apart from `refs/kept/`; a difference is an error that names the
repository. `Fetched.refs` is the source's list. A ref name or a `HEAD` line
is read as data and must match `^[A-Za-z0-9._/@{}+-]+$`, and anything else
is an error.

`src/handover/manifest.rs`: `pub fn write(root: &Path) -> io::Result<()>`
writes `MANIFEST.sha256`, one line `<64 hex>  <relative path>` for every
file under `root` but itself, sorted, as `sha256sum` writes it, so the
person can check it with that tool; `pub fn check(root: &Path) ->
Result<(), Vec<String>>` reports every file that is missing, differs, or is
not listed.

`src/handover/mod.rs`: `pub fn pack(tools: &Tools, home: &Path, plan:
&PackPlan, into: &Path) -> Result<Packed, String>`, where `PackPlan` names
the cities (name and path, from the registry the stop read), the contract's
kept places, and the paths to skip (the contract's places that are not
kept, the profile, the Radicle home, which Task 5.3 makes anew). It writes:

| In the handover | What |
| --- | --- |
| `cities/<name>.tar` | each city's directory, as one archive |
| `kept/<n>-<last path component>.tar` | each kept place of the contract but the Radicle home |
| `repositories/<n>/refs.bundle` | every repository found anywhere in the home outside the skipped paths, a city's own and a hub among them: its refs as one file git reads; absent where it has no commit |
| `repositories/<n>/refs.txt` | the source's refs, as `fetch_all` read them, for the check after the move |
| `repositories/<n>/worktree.tar` | its working files, where it has a work tree that no city's or kept place's archive already holds |
| `repositories/<n>/WHERE` | one line: where it was in the home |
| `worktrees/<m>/worktree.tar`, `worktrees/<m>/WHERE` | each linked work tree that no city's or kept place's archive already holds: its working files, where it was, and which repository's it is, by that repository's `<n>` |
| `left-out.txt` | every `Left`, with its reason |

`<n>` counts from 1 in path order. The fresh repositories are made under
`into/.work/` and removed when their bundles are written. `Packed` returns
the counts and the total size. `weforge-install pack --home <dir> --plan
<file> --into <dir>` reads the plan as JSON on a file the administrator
wrote, runs `pack`, and prints `Packed` as JSON. `pub fn measure(home,
plan) -> io::Result<u64>` walks the same paths and returns the bytes the
archives will need, for the room the uninstall states before it starts
(Task 5.4).

Tests work on trees the tests build in temporary directories
(`tests/support/trees.rs`: helpers that make a repository with real `git`,
given by `WEFORGE_TEST_GIT` or found on `PATH`, with commits, a branch, an
uncommitted change and an untracked file; plant a hook and a setting; make
a link, a named pipe with `libc::mkfifo`, and a bare hub). The flake's
`programs` check gives the tests `git`.

`install/tests/handover_walk.rs`: `a_link_is_reported_and_never_followed`
(a link to a directory outside the root with a file in it: the file is not
found); `a_repository_s_own_directory_is_not_entered`;
`a_bare_repository_is_found_by_its_shape`; `a_submodule_s_repository_is_found_as_its_own`;
`a_linked_worktree_is_found_by_its_pointer_and_the_pointer_is_not_taken`;
`a_pointer_that_is_not_a_plain_gitdir_line_still_marks_a_work_tree`; `a_named_pipe_and_a_socket_are_left_and_named`;
`skipped_paths_are_not_visited`; `an_unreadable_directory_is_left_and_named`.

`install/tests/handover_pack.rs`:
`an_archive_holds_plain_files_directories_and_links_as_links` (read it back
with the `tar` crate);
`an_archive_holds_nothing_of_git_s_own` (no path component `.git`, no
`HEAD` beside `objects`);
`an_archive_carries_no_owner_and_no_special_permission_bit`;
`uncommitted_and_untracked_files_are_in_the_working_files`;
`every_ref_of_a_repository_is_in_its_bundle` (clone the bundle with real
`git` and compare);
`a_planted_hook_and_a_planted_setting_do_not_run` (each planted program
would write a marker file: `core.fsmonitor`, `core.hooksPath` with every
hook, `uploadpack.packObjectsHook`, `core.sshCommand`, `core.pager`, an
`include.path`; no marker exists after `pack`);
`refs_a_planted_setting_hides_are_still_fetched` (`transfer.hideRefs` and
`uploadpack.hideRefs` in the source);
`a_detached_head_of_a_worktree_is_kept`;
`a_linked_worktree_outside_every_city_keeps_its_modified_untracked_and_ignored_files`
(made with real `git worktree add` in the tree's home, outside the city:
its archive is read back, and its commit is in its repository's bundle);
`a_repository_with_no_commit_has_no_bundle_and_is_said_so`;
`a_city_that_is_a_repository_gives_an_archive_and_a_bundle`;
`a_repository_inside_a_city_has_no_second_archive`;
`a_strange_ref_name_is_refused_by_name`;
`the_manifest_lists_every_file_and_sha256sum_accepts_it` (run the real
tool where the test finds it); `the_check_finds_a_changed_a_missing_and_an_unlisted_file`;
`measure_is_at_least_what_pack_then_writes`.

Verify: `cargo test -p weforge-install --test handover_walk --test handover_pack`, clippy, fmt.

Commit: `Pack what the factory's account holds for its person, taking plain files alone and reading every repository as a stranger's`.

- [ ] **Step 1: write the tree helpers and the walk's tests**; expected: fail to build.
- [ ] **Step 2: write the walk.**
- [ ] **Step 3: write the pack's tests, then the archive, the repository's fetch and the manifest.**
- [ ] **Step 4: write `pack`, `measure` and the subcommand.**
- [ ] **Step 5: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 6: commit.**

#### Task 5.3: the Radicle home made anew, and the page

**Covers:** 3

**Files:**
- Create: `install/src/handover/radicle.rs`, `install/src/handover/page.rs`, `install/tests/handover_radicle.rs`, `install/tests/handover_page.rs`
- Modify: `install/src/handover/mod.rs`, `install/src/main.rs`, `nix/install.nix` and `flake.nix` (the tests' `sqlite3`)

**Brief:**

The person's new key came to exist in the factory's account, with a node
that holds repositories, some of which may be nowhere else. The uninstall
hands that back as a Radicle home the person's own tools take up (the
spec's "The uninstall", step 3, and "Left to the plan", the form of the
handed-back Radicle home). It is made anew around the key and not copied,
so that nothing a worker wrote is taken on trust: the node's databases,
settings and repository directories are all the workers' to write. The
Radicle trial made such a home by this recipe from a storage planted with
hooks and settings, started a node on it, and found the same identity and
the same repositories served, with nothing planted run.

`src/handover/radicle.rs`: `pub fn make_anew(tools: &Tools, source: &Path,
identity: &str, login: &str, into: &Path) -> Result<Anew, String>`, where
`source` is the account's Radicle home, `identity` the receipt's, and
`into` the handover's `radicle/`, in whose `keys/` the administrator has
already put its own copy of the two key files (Task 5.4). In order:

1. Check that each of `into/keys/radicle` and `into/keys/radicle.pub` is a
   regular file, and that the identity derived from the private key
   (`key::identity`, Task 4.5) is `identity`. The account's own copy,
   `source/keys/radicle`, is compared with it byte for byte, and
   `Anew.account_copy_matched` says whether it still matched.
2. `into/config.json` is written afresh: `{"node": {"alias": <alias>,
   "seedingPolicy": <policy>}}` and nothing else. The alias is read from the
   source's `config.json` as data and kept where it matches
   `^[A-Za-z0-9._-]{1,32}$`, else the login name. The policy is kept where
   it is exactly `{"default": "block"}` or `{"default": "allow", "scope":
   "all"|"followed"}`, else `{"default": "block"}`. The factory's own
   settings (its loopback address, its static peers) are not carried, so
   the person's tools use their own defaults.
3. For each directory of `source/storage/` whose name matches
   `^[1-9A-HJ-NP-Za-km-z]{20,40}$` and is a directory and no link:
   `fetch_all` (Task 5.2) into `into/storage/<name>`, and the fresh
   repository stays, since the node reads repositories and not bundles.
   `HEAD` is read from the source as data, accepted only as `ref:
   refs/heads/<name>` with a safe name, and set with `git symbolic-ref`.
   Then `git --git-dir=<fresh> fsck --strict` must pass.
4. The node's policies. Read `source/node/policies.db` with the factory's
   SQLite shell, opened read-only and immutable, schema untrusted, one
   run for each table: `<sqlite3> -readonly -json 'file:<path>?immutable=1'
   "PRAGMA trusted_schema=OFF; SELECT id, scope, policy FROM seeding;"`,
   and the same with `SELECT id, alias, policy FROM following;`. Validate
   every row: a repository id
   `^rad:z[1-9A-HJ-NP-Za-km-z]{20,40}$`, a node id
   `^z6Mk[1-9A-HJ-NP-Za-km-z]{40,50}$`, an alias by the pattern above, a
   scope `all` or `followed`, a policy `allow` or `block`; a row that fails
   is left and named. Replay each on the new home, with `RAD_HOME=<into>`
   and the factory's `rad`: `rad seed <rid> --no-fetch --scope <scope>`,
   `rad follow <nid> --alias <alias>`, `rad block <id>`. The trial found
   the replay to succeed offline on a home that no node had run on, which
   this one is. A missing or unreadable database gives no policies, and the
   page says so.

`Anew` returns the repositories with their ref counts, the policies
replayed and left, and whether the account's key matched.

`src/handover/page.rs`: `pub fn page(facts: &PageFacts) -> String` writes
`READ-ME-FIRST.md`, in plain words, for a person who has never seen the
inside of the factory. It must say (the spec's "The uninstall", step 3, last
item, and "What the separation does not cover"):

- what this directory is, and that it is theirs to keep or delete;
- that everything in it but the key was written by the factory's unattended
  workers, and that they should open it as they would anything an agent
  wrote;
- the key: its identity; that it is the copy the installer kept from the
  moment it was made, and whether the copy in the factory's account still
  matched it; that it rested without a passphrase, and the command that
  gives it one, `ssh-keygen -p -f <dir>/radicle/keys/radicle`;
- the Radicle home: how to use it (`RAD_HOME=<dir>/radicle rad node start`,
  or as `~/.radicle` where they have none), that patches and issues appear
  after `rad patch cache --storage` and `rad issue cache --storage`, which
  policies were replayed and which rows were left, and that the node's
  inbox and its knowledge of other nodes start empty;
- each city's archive and each kept place's, with where it was;
- each repository: where it was, `git clone <dir>/repositories/<n>/refs.bundle`
  for its commits, its working files' archive with what that holds
  (uncommitted and untracked files, no `.git`), a detached head's ref, and
  each repository that had no commit; and each linked work tree, with the
  repository it belonged to and the ref its head was kept under;
- what was left out and why: everything in `left-out.txt` by kind, and the
  harnesses' own directories, whose login is made again;
- that `sha256sum -c MANIFEST.sha256` checks every file.

`weforge-install radicle-anew` is the subcommand by which the administrator
runs step 2 to 4 as the account, as `pack` is.

Tests. `install/tests/handover_radicle.rs`, with real `git`, real `sqlite3`
(`WEFORGE_TEST_SQLITE3` or `PATH`; the test makes its own policies database
with the two tables) and a stand-in `rad` that records its arguments:
`the_settings_are_written_afresh_with_the_alias_and_policy_alone`;
`an_alias_that_is_not_plain_becomes_the_login`;
`a_strange_seeding_policy_becomes_block`;
`each_repository_of_the_storage_is_fetched_whole_and_checked` (refs under
`refs/namespaces/<nid>/` among them);
`a_directory_whose_name_is_no_repository_id_is_left`;
`a_link_in_the_storage_is_left`; `head_is_set_from_the_source_s_as_data`;
`a_head_that_is_no_branch_is_refused`;
`the_policies_are_replayed_row_by_row`; `a_row_that_fails_validation_is_left_and_named`
(an id with a shell's metacharacters: `rad` is never run with it);
`a_planted_trigger_in_the_policies_database_does_not_run`;
`no_policies_database_gives_no_policies`;
`the_account_s_key_that_differs_is_reported_and_the_kept_copy_is_used`.
`install/tests/handover_page.rs`: `the_page_carries_each_fact`, squashing
the text and asserting the phrases for each item of the list;
`the_page_says_when_the_account_s_key_differed`;
`the_page_names_every_repository_with_no_commit`.

Verify: `cargo test -p weforge-install --test handover_radicle --test handover_page`, clippy, fmt.

Commit: `Make the person's Radicle home anew around their key, and write the page that says what each handed-back thing is`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the settings, the repositories and the policies.**
- [ ] **Step 3: write the page.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 5.4: the handover moved, checked, and the failure that leaves the account whole

**Covers:** 4

**Files:**
- Create: `install/src/uninstall.rs`, `install/src/handover/hand.rs`, `install/src/handover/verify.rs`, `install/src/kinds/kept.rs`, `install/tests/handover_hand.rs`
- Modify: `install/src/main.rs`, `install/src/handover/mod.rs`, `install/src/testing/programs.rs`

**Brief:**

Tasks 5.2 and 5.3 pack. This task is the uninstall's first half on a new
key, around them: what the person is shown, the stop, the handover made,
moved into the person's home and checked there, and what happens when any
of it fails (the spec's "The uninstall", steps 1 to 3). Its rule is that
until the handover is in the person's home and checked, the account is
whole and can be started again.

`src/uninstall.rs`: `pub fn uninstall(machine, receipt, factory, yes: bool)
-> Result<(), Stop>`, run as administrator by `weforge-install uninstall`.
A receipt in any state is accepted; the state becomes `uninstalling` at the
first change. On a new key, in order:

1. **Show and ask.** Tell what will be removed, each thing of the receipt
   in a line; what will be left, which is the person's key, their node's
   state and their work in one directory in their home, and the system's
   own records; how much room that directory needs
   (`handover::measure`, run as the account, plus the node's storage);
   where the install put Nix there, that Nix will go, and with it how
   many store paths that nothing holds a root to (What the trials
   settled, Nix the person has come to use), with the one command that
   keeps a path; and that work in flight will stop. Ask once, unless `yes`. With no terminal
   and no `yes`, stop. Nothing has changed.
2. **Room.** The handover is packed in the install's directory and then
   moved. Where the person's home is on the same file system, the move is
   a rename and the room is needed once; otherwise it is needed in both
   places. Where there is too little, stop with one sentence that says how
   much is needed and where. Nothing has changed.
3. **Stop** (Task 5.1), and its check that no program of the account's
   runs.
4. **The `kept` thing**, id the directory's final path,
   `<person_home>/weforge-factory-kept-<YYYYMMDD-HHMMSS>` in UTC from the
   machine's clock, which must not exist; `journal::ensure` it, its `make`
   being steps 5 to 8, with its key `stage` saved after each.
5. **Pack.** The administrator makes `/var/lib/weforge-factory/handover`,
   mode 0700, the account's, and inside it `radicle/keys/`, into which it
   writes its own copy of the two key files (Task 4.5), the account's, the
   private key 0600. As the account, by the store path the program runs
   from: `weforge-install radicle-anew` (Task 5.3), `weforge-install pack`
   (Task 5.2), the page, and the manifest last. Stage `packed`.
6. **Before the move**, check again that no program of the account's runs,
   and walk the handover with the walk of Task 5.2, as the account: it must
   hold plain files and directories alone. A link or anything else there is
   a failure, since the packing makes none outside its archives.
7. **Move.** Give the whole tree to the person (`chown -R -h`, which follows
   no link, on a tree just seen to hold none). On the same file system,
   rename it to its final path, which is one act. Otherwise copy it there
   as the person (`cp -R -P` of the factory's tools, into a directory the
   person makes with mode 0700) and leave the source where it is until
   step 8 has passed: a copy cut half way is then a final directory this
   run made and may remove and copy again, never the only copy. The final
   directory is 0700 and the person's own. Stage `moved`.
8. **Check, as the person**, by the store path the program runs from:
   `weforge-install check-handover <dir> --identity <the receipt's>`
   (`handover/verify.rs`): every file against the manifest and none
   unlisted; every bundle fetched into a fresh repository under the kept
   directory with `fetch.fsckObjects`, its refs compared with `refs.txt`,
   and the fresh repository removed; every repository of the Radicle home's
   storage by `git fsck --strict` and its refs against the list
   `radicle-anew` recorded; and the identity of the handed-back private key
   against the receipt's. Stage `checked`. Only now is a source that was
   copied removed from the install's directory.

**When the handover fails**, at any of steps 5 to 8: the uninstall removes
what it made of it, the directory in the install's directory and the one
in the person's home, the second as the person, marks the `kept` thing
`removed`, says in one sentence what failed, and stops with the receipt's
state set back to `installed`. The account is whole: nothing of it was
removed, and `weforge start` brings it up again. A later uninstall packs
anew under a new time, so a second run neither repeats nor overwrites a
kept directory.

Tests in `install/tests/handover_hand.rs`, against the stand-in, whose
files are real, with a home that holds a city, a repository and a Radicle
home made by the tree helpers of Task 5.2:
`the_person_is_shown_what_goes_what_stays_and_the_room_needed_before_anything_changes`;
`without_a_terminal_and_without_yes_nothing_changes`;
`too_little_room_stops_before_the_factory_is_stopped` (once for each file
system case);
`nothing_is_packed_while_a_program_of_the_account_runs`;
`the_key_handed_back_is_the_administrator_s_copy` (the account's own
overwritten in the world: the kept key's identity is the receipt's, and
the page says they differed);
`the_kept_directory_is_the_person_s_closed_to_others_and_named_by_the_time`;
`on_one_file_system_the_handover_is_renamed_and_on_two_it_is_copied_as_the_person`;
`a_copied_handover_s_source_stays_until_the_check_has_passed`;
`a_copy_cut_half_way_is_removed_and_made_again_by_a_second_run`;
`a_link_found_in_the_handover_before_the_move_fails_it`;
`the_check_runs_as_the_person_and_finds_a_changed_file` (a file changed
in the world between the move and the check);
`a_handover_that_fails_leaves_the_account_whole_and_startable` (each of
steps 5 to 8 made to fail in turn: the account, its home and its lingering
are as before, both directories are gone, the receipt is `installed`, and
`start` succeeds);
`a_second_uninstall_makes_a_second_directory_and_touches_no_first`;
`an_existing_directory_of_the_same_name_is_never_written_into`.

Verify: `cargo test -p weforge-install --test handover_hand`, clippy, fmt.

Commit: `Hand the person their key and work, checked in their own home, before anything of the factory's account is removed`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the uninstall's first half, the `kept` kind, the move and the check.**
- [ ] **Step 3: write the failure's path.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 5.5: the removal on a new key, and the last acts

**Covers:** 5

**Files:**
- Create: `install/src/finish.rs`, `install/src/kinds/package.rs`, `install/src/kinds/nix.rs`, `install/src/kinds/directory.rs`, `install/tests/removal.rs`, `install/tests/finish.rs`
- Modify: `install/src/uninstall.rs`, `install/src/words.rs`, `install/src/main.rs`, `install/src/testing/programs.rs`

**Brief:**

With the handover checked in the person's home, the uninstall removes what
the receipt lists and nothing else, marking each (the spec's "The
uninstall", steps 4 and 5). The order is the reverse of the install's, with
one twist: the last things to go are the store paths the installer program
itself runs from, so the program cannot make its own last acts. The
command can, since it needs nothing of the store (Decisions, What the
administrator's side runs).

In `uninstall`, after Task 5.4's step 8, each through `journal::retire`:

1. `lingering`, whose removal ends the account's remaining sessions and
   waits until none is left, since an account in use cannot be removed.
2. `account`: what it owns in the temporary directories, the account, its
   group and memberships, and its home. The `placed`, `supervisor-port` and
   `node-port` things are in that home and are marked `removed` with it.
3. The factory's roots: every root Nix registered that points into
   `/var/lib/weforge-factory/` (the links under `/nix/var/nix/gcroots/auto`
   whose target is there, and the account's directories under
   `/nix/var/nix/profiles/per-user/` and `/nix/var/nix/gcroots/per-user/`
   where Nix made them; What the trials settled, Roots). They are known by
   where they point and are not listed one by one, since the factory makes
   more as it runs.
4. Copy the command from `<factory>/libexec/weforge` to
   `/var/lib/weforge-factory/weforge`, mode 0755, and run it, handing it
   the lock: `/var/lib/weforge-factory/weforge finish-uninstall --lock-fd
   <n>`, the lock's open file left open in that one child
   (`Machine::lock_fd`), so that the lock is held without a gap from the
   uninstall's first act to its last. The installer program's work ends
   here.

`src/finish.rs`: `pub fn finish(machine, receipt) -> Result<(), Stop>`, in
the library, called by the command's hidden verb (Task 7.6), for both
forms:

5. Each release's root of the administrator's, then the `package` things,
   together, each only where nothing else on the machine now uses it, by
   the recipe of What the trials settled (Removal). A path something else
   uses is `Left`, named in the closing words, and does not stop the
   uninstall.
6. `nix`, where the receipt lists it: Nix is removed only where the install
   put it there and nothing but the factory's has come to live in it. The
   kind's question for "nothing else" is What the trials settled's
   (Nix the person has come to use): the default profile's generations
   and the roots, asked while Nix is whole. Where something else lives in it, Nix
   is `Left`: the closing words say what was found and name
   `/nix/nix-installer uninstall`, the Nix installer's own command.
   Removing it would take the person's own work with it, and that command
   asks nothing about what else the store holds, so the question is asked
   here, before it is called. Otherwise run it, and remove what the
   trials found it leaves behind.
7. `key-copy`: the administrator's copy of the key, now that the person
   holds it.
8. `command`, where it was `placed`. One that was `updated` stays, the
   person's, at the version the factory brought.
9. Check that nothing the receipt listed as made remains, by each kind's
   question; a thing that remains and was not `Left` is a failure that
   names it, with the receipt kept.
10. The closing words (`words::uninstalled`): what was removed; what was
    left because something else uses it, Nix among it; what remains by the
    system's own doing, the logs of what happened and the backup copies its
    account tools keep (What the trials settled lists them for each
    system); where the person's key and work are, that they are theirs to
    keep or delete, and that the key rested without a passphrase; and,
    where the person had a `weforge` before, that it stays at the newer
    version.
11. Last, the receipt, `/var/lib/weforge-factory/weforge` and the
    directory.

The `package` kind's question is `nix-store --query --hash`, which exits
0 for a path the store holds; `directory`'s is the directory itself.
`nix`'s `there` is `Yes` where `/nix/receipt.json` is there and
`<nix_bin>/nix-store --version` answers; `No` where nothing of Nix's or
of its installer's is left, the leftovers named below among it; and
`Partly` for everything between, which is what a cut inside the removal
leaves, so that a second run finishes the removal and does not take a
half-removed Nix for one that is gone. The `nix` kind's `remove` is the
three stages of What the trials settled (The Nix project's installer,
The removal of Nix, in stages), the stage saved in the thing's `removal`
as each is passed, and each run going on from the stage the receipt
holds: the question whether anything else lives in it, asked only of a
Nix that is whole and answered `Left` where something does; the
installer's own undoing from a kept copy
(`journal::ensure` of the `installer-copy` thing, taken from
`/nix/nix-installer` with `install -m 0755`), with a cut inside that
undoing finished by the kept copy's `install` and then its undoing; and
then what the undoing leaves or takes:
`/root/.nix-profile`,
`/root/.nix-defexpr/channels` and `/root/.nix-defexpr` are removed, and
`/etc/tmpfiles.d` is made again, 0755 and the administrator's, where the
thing's `tmpfiles_dir` is `found` and the undoing removed it, as it does
on Fedora. Last, the kept copy is removed. `finish` runs Nix's tools by `nix_bin` and the system's
by the fixed path, and nothing from the store.

Tests. `install/tests/removal.rs`, against the stand-in, from an installed
world with a checked handover:
`the_account_is_removed_only_after_the_handover_is_checked`;
`lingering_goes_before_the_account_and_the_program_waits_for_its_sessions`;
`the_roots_that_point_into_the_install_s_directory_go_and_no_other_root`;
`the_command_s_copy_is_taken_from_the_store_and_run_as_the_last_act_of_the_program`.
`install/tests/finish.rs`:
`the_packages_the_receipt_names_are_deleted_and_no_other_path`;
`a_package_something_else_uses_is_left_and_named`;
`nix_is_removed_where_the_install_put_it_and_nothing_else_lives_in_it`;
`nix_that_was_there_before_is_never_removed` (no `nix` thing in the
receipt);
`what_nix_s_own_undoing_leaves_in_the_administrator_s_home_is_removed`;
`a_directory_nix_s_own_undoing_took_that_was_there_before_is_made_again`;
`nix_the_person_has_come_to_use_is_left_with_the_command_that_removes_it`
(a root of the person's own; a default profile moved since the install;
a running program from a path outside Nix's own closure; each in turn);
`the_question_whether_nix_is_in_use_is_asked_only_while_nix_is_whole`;
`a_removal_found_cleared_with_nix_s_own_undoing_finished_only_tidies`;
`store_paths_with_no_root_do_not_keep_nix_and_are_counted_for_the_person_beforehand`;
`a_removal_of_nix_cut_after_its_own_undoing_removes_the_leftovers_on_the_second_run`;
`a_removal_of_nix_cut_inside_its_own_undoing_is_finished_from_the_kept_copy`;
`the_last_acts_are_handed_the_lock_and_hold_it_to_the_end`;
`the_key_s_copy_goes_only_after_the_person_holds_the_key`;
`a_placed_command_is_removed_and_an_updated_one_stays`;
`the_receipt_and_its_directory_go_last`;
`after_an_uninstall_the_world_equals_the_world_before_the_install`
(snapshots, apart from the kept directory and what the trials found a
system keeps);
`the_closing_words_say_what_was_left_and_where_the_key_is`.

Verify: `cargo test -p weforge-install --test removal --test finish`, clippy, fmt.

Commit: `Remove what the receipt lists and nothing else, the last acts made by the command's own copy`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the removal's order and the three kinds.**
- [ ] **Step 3: write `finish` and the uninstall's closing words.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 5.6: the uninstall on the person's own identity

**Covers:** 6

**Files:**
- Create: `install/src/own_uninstall.rs`, `install/tests/own_uninstall.rs`
- Modify: `install/src/uninstall.rs`, `install/src/kinds/place.rs`, `install/src/kinds/profile.rs`, `install/src/kinds/dolt.rs`, `install/src/words.rs`

**Brief:**

On the person's own identity there is no handover, since everything is
already the person's and in their home. The uninstall removes what the
install added and nothing it found, and the receipt's record of what
existed before is what tells the two apart (the spec's "The uninstall", on
the person's own identity). Every act in the person's home is made as the
person.

`own_uninstall::uninstall`, called from `uninstall` for `own-identity`:

1. Show what will be removed and what will stay (the person's key, their
   Radicle profile and node, their cities and repositories, and each place
   of the contract that existed before the install, by name), and ask
   once.
2. Stop the factory (Task 5.1), and never the person's node.
3. The `kept` thing: `~/weforge-factory-kept-<time>`, made as the person,
   mode 0700. Each `place` the receipt lists with `existed = "no"` and
   `kept = "yes"` is moved into it, as the person, under its own last path
   component (`mv`; a place on another file system is copied without
   following links, compared, and removed). The upgrade's own state inside
   a kept place is removed first, as its own entry says. Where no such
   place exists, no kept directory is made, and the receipt says so.
4. Each `place` with `existed = "no"` and `kept = "no"` is removed, as the
   person, without crossing a file system: the caches, the upgrade's own
   state, Gas City's home. A place with `existed = "yes"` is not touched
   and is named in the closing words.
5. `dolt-identity`, in a Dolt home that existed before: unset `user.name`
   where the receipt records a name the install set, and `user.email`
   likewise, each only while it still holds the recorded value. A value the
   install did not set is never touched.
6. The `unit-link`s (`systemctl --user disable`, then the link removed and
   `daemon-reload`), and the `profile`: the profile's link and its
   generations' links beside it.
7. The factory's roots: those Nix registered that point at the profile and
   at the upgrade's own state. A root a worker's build left in the person's
   home is the person's, as the work is, and stays.
8. Each `directory-above`, deepest first, where it is now empty.
9. The command's copy and `finish` (Task 5.5), as on a new key. A build a
   worker made in the person's home is something else living in Nix, so on
   this form Nix is often `Left`, and the closing words say what was found.

The closing words on this form: that the person's key, node, cities and
repositories are where they were; where the kept directory is, or that
there is none; each place that existed before and stays.

Tests in `install/tests/own_uninstall.rs`, against the stand-in, from the
world Task 4.6's install leaves, with a `~/.dolt` that existed before, a
city the factory made, a hub and a notebook:
`a_place_that_existed_before_is_not_touched` (the `~/.dolt`, byte for
byte);
`the_hubs_and_the_notebooks_are_moved_into_the_kept_directory`;
`the_caches_gas_city_s_home_and_the_upgrade_s_state_are_removed`;
`the_dolt_identity_is_unset_only_where_the_install_set_it_and_it_is_unchanged`;
`a_dolt_email_the_person_had_survives_when_the_install_set_only_the_name`;
`the_person_s_key_profile_and_node_are_untouched_and_the_node_still_runs`;
`the_person_s_cities_and_repositories_stay_where_they_are`;
`the_person_s_lingering_is_as_it_was`;
`a_root_a_worker_s_build_left_stays_and_nix_is_left_for_it`;
`directories_the_install_made_go_when_empty_and_stay_when_not`;
`every_act_in_the_home_is_made_as_the_person`;
`after_an_uninstall_the_world_equals_the_world_before_but_for_the_kept_directory_and_the_work`.

Verify: `cargo test -p weforge-install --test own_uninstall`, clippy, fmt.

Commit: `Uninstall from the person's own account: remove what the install added, keep what is theirs, touch nothing it found`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the uninstall for this form and the kinds' removals.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 5.7: a failed install undone, and every cut of an uninstall

**Covers:** 7

**Files:**
- Create: `install/tests/undo.rs`, `install/tests/uninstall_cuts.rs`
- Modify: `install/src/install.rs`, `install/src/uninstall.rs`, `install/src/finish.rs`, `install/src/main.rs`, `install/tests/support/scenario.rs`

**Brief:**

When a step of an install fails, the install undoes, in reverse, what the
receipt lists as made, and says what failed in one sentence (the spec's
"When a step fails"). After the hand-over to the program the undoing is
this part's uninstall, run on a receipt that is `installing`. Until the key
is made nothing of the person's exists in the factory, so there is no
handover; from the moment it is made, the undoing hands it back as the
uninstall does, since a key is never destroyed. And an undoing or an
uninstall that is itself cut short is finished by running it again.

In `install::install`: a `Stop::Failed` or `Stop::Refused` from any step
after the first runs `uninstall::undo(machine, receipt, factory)` and then
returns the first failure's sentence, followed by `Everything this install
made has been removed.` or, where the undoing itself failed, by what
remains and the one line with `--uninstall`. A `Stop::Cut` undoes nothing:
a cut is what a second run is for.

`uninstall::undo` is `uninstall` without the question, for a receipt in
any state. It sets the state to `uninstalling`. Then, before anything
else, where the receipt holds `placed:key` as `made`, or as `intended`
with a key found in the account, it calls `recover_key` (Task 4.5), which
finishes the administrator's copy from the key that is there and records
its identity, without making another: a cut between the key's making and
its copy must not cost the person the key in either direction. With the
copy made it makes the handover (Task 5.4's steps 3 to 8; with no city and
no work it holds the Radicle home and the page); then the removal and the
last acts. `uninstall` itself begins the same way, since it too may meet
such a receipt. On the person's own identity it is that form's uninstall. A
receipt the script made and never handed over (no `account`, no `place`)
is undone by the removal's last acts alone.

`weforge-install uninstall` on a receipt that is `uninstalling` goes on
from where the receipt stands: every step is a `journal::retire` or the
`kept` thing's staged `make`, so a second run asks each thing's question
and does what is left. The one twist is the kept directory: a `kept` thing
at stage `packed` whose packing directory is gone, or at `moved` whose
final directory fails its check, is treated as a failed handover only
where the account still exists; where the account is already gone, the
kept directory is the only copy, it is never removed, and the run goes on
and says so.

Tests. `install/tests/undo.rs`, both forms:
`a_step_that_fails_undoes_everything_and_leaves_the_world_as_before`
(each program of the stand-in made to fail in turn);
`a_failure_before_the_key_makes_no_kept_directory`;
`a_failure_after_the_key_hands_the_key_back` (the kept directory holds a
key of the receipt's identity, and the page);
`an_install_cut_between_the_key_and_its_copy_and_then_undone_hands_that_key_back`
(for every cut point from `placed:key` to `key-copy`'s mark: the key in
the kept directory is the one `rad auth` made, and `rad auth` ran once);
`the_first_failure_s_sentence_is_what_the_person_reads`;
`an_undoing_that_fails_keeps_the_receipt_and_names_the_flag`;
`a_cut_is_not_undone`.
`install/tests/uninstall_cuts.rs`, both forms, with `cut_points` taken
from an uninstall that was never cut:
`an_uninstall_cut_at_any_point_is_finished_by_a_second_run` (the world
then equals the world of an uninstall never cut, apart from the clock);
`an_undoing_cut_at_any_point_is_finished_by_a_second_run`;
`an_install_cut_at_any_point_and_then_uninstalled_leaves_the_world_as_before`
(for each cut point of an install: cut, then `uninstall --yes`; the world
equals the world before the install, apart from a kept directory where the
key was made);
`there_is_never_more_than_one_kept_directory_for_one_uninstall`;
`a_kept_directory_is_never_removed_once_the_account_is_gone`;
`the_last_acts_cut_at_any_point_are_finished_by_the_copy_or_leave_only_the_directory`
(for the cuts inside `finish`: a second `finish-uninstall` finishes; and
where the copy itself is gone with the receipt present, what remains is
the directory and the receipt, which Task 6.5's script removes).

Verify: `cargo test -p weforge-install --test undo --test uninstall_cuts`,
then the whole crate's tests, clippy, fmt.

Commit: `Undo a failed install by the uninstall's own code, and finish an uninstall from a cut at any point`.

- [ ] **Step 1: write the tests**; expected: some fail.
- [ ] **Step 2: write the undoing and the second run's rules, and fix what the cuts show.**
- [ ] **Step 3: run the crate's tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 6: weforge-method, the script and the statement

Repository weforge-method, rig `weforge-method`, as part 3. Built by the
dispatched path: one convoy over Tasks 6.1 to 6.5 in that order, slung after
part 5's merge.
This part writes what a person meets first: the one line's script, and the
signed statement by which the script and every later upgrade decide what
they will accept. The script is the one thing trusted for the address it
came from, and it runs as administrator on a stranger's machine before any
tested program of the factory's exists there, so it is kept short, every
branch of it is tested at every merge with its tools replaced by stand-ins,
and everything it can leave to the installer program it leaves. The part is
done when the flake builds the script from its sources with the release's
signers, and the script's tests and the statement's tests pass in `nix
flake check`.

**Requirements**

1. A statement is read, verified against the built-in signers in the
   feature's own namespace, and checked for its version and its closed list
   of paths, by the library and by the script alike, against one set of
   fixtures; and one command writes a statement from a built factory.
2. The flake generates the script from one source with the signers and the
   version as inputs; the script runs only from its last line, sets its own
   path, and checks the machine as the person, changing nothing, with one
   sentence for each refusal.
3. The script fetches and verifies the statement, settles the form, asking
   only where a Radicle identity is found and never by a default, and makes
   the form's own checks.
4. The script shows what it will do, asks once, takes administrator rights
   once, and as administrator makes the receipt, installs Nix where it is
   absent, fetches the factory path by path against the statement's hashes,
   and hands over to the installer program.
5. A step of the script's that fails is undone by the script, a second run
   finishes or undoes from the receipt, and `--uninstall` finishes an
   undoing where the command is gone.

#### Task 6.1: the statement's form, its check, and the command that writes one

**Covers:** 1

**Files:**
- Create: `install/src/statement.rs`, `install/src/fetch.rs`, `install/tests/statement.rs`, `install/tests/fetch.rs`, `install/tests/fixtures/statements/` (the cases named below, with `README.md` saying how they were made), `install/tests/support/keys.rs`
- Modify: `install/src/lib.rs`, `install/src/main.rs`, `install/Cargo.toml` (`serde`, `serde_json`)

**Brief:**

Nothing the install fetches is trusted for the address it came from. The
release publishes, for each release, a statement that names everything the
install takes from the network with the hashes to check it by, and signs it;
the script and the installed program carry the signers (the spec's "The
script and the statement"). This task fixes what a statement is and what is
refused, in the library, and makes the fixtures against which the script's
reader is held to the same answers in Task 6.3.

The form is Decisions' (The line form, the receipt and the statement).
`src/statement.rs`:

```rust
pub struct Installer { pub version: String, pub url: String, pub sha256: String }
pub struct StorePath { pub store_path: String, pub nar_hash: String, pub nar_size: u64, pub references: Vec<String> }
pub struct Statement {
    pub version: Version, pub revision: String, pub date: String,
    pub factory: String, pub size: u64,
    pub cache: String, pub cache_key: String, pub nix_minimum: String,
    pub installer: Installer, pub paths: Vec<StorePath>,
}

pub enum Refusal {
    NoSigner,                        // built with no signer: no release exists yet
    Signature(String),               // not signed by a built-in signer in the namespace
    Form(String),                    // a line outside the form, a missing or malformed value
    OpenList { path: String, reference: String },
    Derivation(String),              // a listed path that is a derivation
    FactoryNotListed,
    WrongVersion { asked: Version, found: Version },
    Older { found: Version, than: Version, which: &'static str },
    Address(String),                 // an address the run does not admit
}

pub const NAMESPACE: &str = "weforge-factory";

/// Verify `signature` (an OpenSSH signature, armored) over `text`, then parse.
/// Nothing of `text` is read before the signature holds.
pub fn verified(text: &[u8], signature: &str, signers: &[Signer]) -> Result<Statement, Refusal>;

impl Statement {
    /// The version asked for, and not older than `floor`; `which` names the floor
    /// in the refusal ("this installer" or "the release in use").
    pub fn admit(&self, asked: Option<&Version>, floor: Option<(&Version, &'static str)>) -> Result<(), Refusal>;
    pub fn render(&self) -> String;
}
```

`verified` uses the `ssh-key` crate: parse the signature (`SshSig`), and
accept where any built-in signer's key verifies it over `text` in the
namespace `weforge-factory`. A signature made in another namespace by a
built-in signer is refused, which is what keeps a signature over a file of
the present command's from being passed off as a statement. Parsing then
checks: `form_version` is `1`; the version, a 40-digit revision, the date's
shape; every store path matches `^/nix/store/[0-9a-df-np-sv-z]{32}-[A-Za-z0-9+._?=-]+$`
and does not end `.drv`;
every `nar_hash` is `sha256:` and 52 characters of Nix's base 32; every
`sha256` 64 hexadecimal digits; the factory's path is listed; and the list
is closed, every reference of a listed path being itself listed.

`src/fetch.rs` holds where things are fetched from, for both programs:

```rust
pub const RELEASES: &str = "https://weforge.build/releases/weforge-factory";
pub const VARIABLE: &str = "WEFORGE_FACTORY_RELEASES";

pub struct Source { pub releases: String, pub files_admitted: bool }
impl Source {
    /// From the variable's value, or the built-in address.
    pub fn new(variable: Option<&str>) -> Result<Source, Refusal>;
    /// Whether this run may fetch from `address`: `https://` always, `file://`
    /// only with the variable set, anything else never.
    pub fn admits(&self, address: &str) -> bool;
    pub fn latest(&self) -> String;                 // <releases>/latest
    pub fn statement(&self, version: &Version) -> (String, String);
}
pub fn newest(machine: &mut dyn Machine, curl: &str, source: &Source) -> Result<Version, String>;
pub fn statement(machine: &mut dyn Machine, curl: &str, source: &Source, version: &Version, signers: &[Signer]) -> Result<Statement, Refusal>;
```

The variable changes where signed files are fetched from and nothing about
what is accepted: with it set, `file://` addresses are admitted for the
releases address and for the two addresses a statement names, which is how the
proof serves a release to a machine with no network. The fetches run the
factory's `curl` through `Machine` (`curl --proto '=https' -fsSL`, with
`=https,file` where files are admitted), so the library holds no client of
its own. `statement` refuses, with `Address`, a statement whose cache or
installer is at an address the run does not admit. (Until
Task 4.2's `Machine` exists in this crate these two functions cannot be
written; this part is slung after part 4.)

`weforge-install statement-from --path-info <file> --version <v> --revision
<r> --date <d> --cache <address> --cache-key <key> --nix-minimum <v>
--installer-version <v> --installer-url <u> --installer-sha256 <h>`
writes a statement on standard output
from the JSON that `nix path-info --json --recursive <factory>` prints (an
object or an array, by the Nix that wrote it: read both; and the hash
either as `sha256:` with Nix's base 32 or as `sha256-` with base 64, which
it turns into the first), the factory being the path that no other
listed path refers to. References are written as Nix gives them, a
path's own name among them where it refers to itself. A closure that
holds a derivation is refused: a factory's closure to run holds none. It signs nothing: whoever
makes a release signs the file with `ssh-keygen -Y sign -n weforge-factory`.
The release's feature and the machine proof both use it.

Fixtures in `install/tests/fixtures/statements/`, made once with a key made
for them and then discarded, so that no private key is committed; `README.md`
gives the commands that make each again with a new key, which replaces
`signers`: `good/` (`statement.toml`, `statement.toml.sig`), and one directory
for each refusal, each with the same two files and a file `expect` holding
one word, the refusal's name: `bad-signature` (one byte of the text
changed), `other-namespace` (signed with `-n file`), `stranger` (signed by
a key the signers do not name), `off-form` (a single-quoted value),
`open-list` (a reference that is not listed), `derivation` (a listed
path that ends `.drv`), `no-factory`, `older`
(version below the floor in `floor`), `wrong-version` (not the one in
`asked`), `plain-address` (an `http://` cache). `signers` beside them names
that key's public half.

Tests. `install/tests/statement.rs`:
`every_fixture_is_answered_as_its_directory_says` (walk the directories,
verify with the fixtures' signers, apply `asked` and `floor` where present,
and compare the refusal's name with `expect`);
`nothing_is_parsed_before_the_signature_holds` (text that would fail the
form, with a bad signature, is refused as `Signature`);
`a_program_built_with_no_signer_refuses_every_statement`;
`a_statement_is_rendered_back_byte_for_byte`;
`a_candidate_is_older_than_its_release`;
`a_path_that_refers_to_itself_keeps_its_own_name_among_its_references`;
`statement_from_refuses_a_closure_that_holds_a_derivation`;
`statement_from_writes_what_verified_reads` (make a statement from a
path-info fixture in each of Nix's two shapes, sign it with a key the test
makes by running `ssh-keygen` where the test finds it, and verify it).
`install/tests/fetch.rs`, against the stand-in:
`without_the_variable_only_https_is_admitted`;
`with_the_variable_files_are_admitted_everywhere`;
`a_statement_that_names_a_plain_address_is_refused`;
`the_newest_version_is_read_from_the_pointer`;
`a_pointer_that_is_no_version_is_refused` (a page of HTML, as a server that
answers every path would give).

Verify: `cargo test -p weforge-install --test statement --test fetch`, clippy, fmt.

Commit: `Read a release's signed statement, refuse what it must, and write one from a built factory`.

- [ ] **Step 1: make the fixtures and write the tests**; expected: fail to build.
- [ ] **Step 2: write the statement's check and its rendering.**
- [ ] **Step 3: write the source, the fetches and `statement-from`.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 6.2: the script's generation, its own care, and its checks of the machine

**Covers:** 2

**Files:**
- Create: `install/script/common.sh`, `install/script/person.sh`, `install/script/admin.sh`, `install/script/generate.sh`, `install/script/test/run.sh`, `install/script/test/lib.sh`, `install/script/test/tools/` (the stand-in tools named below), `install/script/test/cases/machine.sh`, `install/script/README.md`
- Modify: `nix/install.nix`, `flake.nix`

**Brief:**

The script is the short shell program the site's one line fetches and
runs (the spec's "The script and the statement", "The script's own care",
and step 1). A person pipes it to `sh` as themselves; it checks, shows and
asks as the person, and only then takes administrator rights, once, for
its second half. This task builds its frame: how it is generated and
tested, the care it takes of itself, and its first step, the checks of the
machine. It changes nothing on a machine yet.

**One source, generated.** The script is written as three files of POSIX
`sh` functions: `common.sh` (messages, the line form's reader, fetching,
hashing, versions), `person.sh` (the person's part, with `main`) and
`admin.sh` (the administrator's part, with `admin_main`). `generate.sh`
writes the one file a person fetches from them, given the signers' file,
the version, and three settings that only tests and the proof change:

```
generate.sh --signers <file> --version <X.Y.Z[-rc.N]> [--proof]
            [--path <PATH value>] [--root <prefix>]
```

The file it writes is, in order: `#!/bin/sh`; a comment that says what it
is, its version, and that it runs only from its last line; `set -u`; the
fixed `PATH`, exported; `VERSION`; `ROOT` (empty in the product); a
function `signers` that prints the signers' text from a quoted here
document; the functions of `common.sh` and `person.sh`; a function
`admin_program` that prints, from a quoted here document, a complete second
program (the same preamble, `common.sh`, `admin.sh` and a last line
`admin_main "$@"`); and the last line, `main "$@"`. Nothing but
assignments and function definitions stands outside a function before
that last line, so a download cut short does nothing: a cut inside a
function is a syntax error, and a cut between functions defines functions
and runs none.

The administrator's part is carried inside the person's part because a
script that arrives on a pipe has no file of its own to run again. The
person's part starts it as `admin_program | sudo sh -s -- <arguments>`:
the program on standard input, everything it is told on its command line,
and nothing in any file. So the administrator's part reads nothing the
person's part left in a place the person can write, which on the person's
own identity is also a place the workers can write.

**Its own care.** It sets `PATH=/usr/sbin:/usr/bin:/sbin:/bin` before
anything else and calls every tool by name on it, since it will run as
administrator and a planted program is how such a script is turned
(library record of the spec, 12). It makes its temporary directory with
`mktemp -d` and removes it on every way out. It keeps `set -u`, since an
unset variable in an administrator's removal is the danger, and checks
each command's result itself and does not use `set -e`, whose exceptions
would hide a failed check (library record, 11). It asks its questions at
`/dev/tty`, never on standard input, which is the pipe it arrived on.
Every fixed path it reads or writes is written with the prefix `$ROOT`,
which is empty in the product and a temporary directory in the tests;
`--path` likewise lets the tests put stand-in tools first. The product's
script has neither setting from its environment: they are fixed when it is
generated.

`common.sh` holds: `say` and `stop` (one sentence, and exit 1; every
refusal goes through `stop`); `ask` (a question at the terminal, or
failure where there is none); `fetch <address> <file>` (`curl --proto
'=https' -fsSL`, with `=https,file` only where `WEFORGE_FACTORY_RELEASES`
is set); `sha256_of`; `version_valid` and `version_older` (the order of
Decisions, in `awk`); and the line form's reader, `form_get <file> <key>`,
`form_get_in <file> <table> <key>`, `form_each <file> <array table>
<key>...` and `form_check <file>`, in `awk`, which refuses every line the
library's reader refuses.

**What a run finds comes first.** Before any check of a fresh machine,
`main` reads whether a receipt is there (Task 6.5 writes what it then
does): a machine with a receipt is finished or undone from the receipt,
and the checks below that would refuse a half-installed Nix apply to a
machine with none.

**Step 1, the machine**, in `person.sh`, each check a function that stops
with one sentence saying what was found and what to do, and all of them
run before anything is fetched or asked:

- it is not run as the administrator (`id -u` is not 0): the one line is
  pasted as oneself;
- x86-64 (`uname -m`) and Linux (`uname -s`);
- systemd is the init (`$ROOT/run/systemd/system` is a directory);
- NixOS (`ID=nixos` in `$ROOT/etc/os-release`): stop, naming the
  definition's machine module and where the README describes it;
- the tools it calls are present: `curl`, `ssh-keygen` with support for
  verifying signatures, `sha256sum`, `awk`, `sed`, `sort`, `stat`,
  `mktemp`, `id`, `getent`, `sudo`, `df`, `flock`, `setpriv`,
  `systemctl`; and so are the system's tools the installer program will
  call (Decisions, What the administrator's side runs) and `/bin/bash`,
  the account's shell, so that a missing one stops the install here and
  not halfway;
- no receipt of an install made for another person (`form_get` of
  `$ROOT/var/lib/weforge-factory/receipt.toml`, where there is one);
- `sudo`, as far as it can be asked without a password. `sudo` cannot
  say whether a person is an administrator before it has their password
  (What the trials settled, The checks of `sudo`), and the spec has the
  person asked for it once, after they have seen what will be done. So
  what the spec's first step lists for `sudo` is checked in two places,
  both before anything changes: here, that with no terminal `sudo -n
  true` succeeds, since such a run cannot be asked for a password; and
  at step 5, after the consent, the rest (Task 6.4);
- the system: `ID` and `VERSION_ID` of `os-release` against the four the
  release names (`ubuntu` `26.04`, `debian` `13`, `fedora` `45`, `arch`).
  A match is recorded for the receipt's `system`; any other system with
  systemd goes on, recorded as `untested`, and step 4 says so;
- Nix, on a machine with no receipt, by the table of What the trials
  settled (What "Nix is present" means), each row a case: none, which the install will install; one that
  runs a daemon, which (once the statement is read, in Task 6.3) must be
  at least the statement's `nix_minimum`; one without a daemon, which
  belongs to one account and serves no other; and the remains of one. A
  Nix that was found is never changed, so the last two stop the install,
  each with its sentence, and on Arch the sentence names the command that
  starts the package's daemon.

The room on the disk is checked in Task 6.3, when the statement's size is
known.

**The tests.** `install/script/test/run.sh <shell>` runs every file of
`test/cases/` under the shell it is given, and exits 1 where any case
fails. `test/lib.sh` gives the cases: `generate` (the script generated
with a key the test makes, `--root` a fresh temporary directory and
`--path` the stand-in tools followed by the real system path); `run_as_person`
(the script under `env -i` with only `HOME`, `USER` and `TERM`, standard
input the script itself as from a pipe, and no terminal unless the case
gives one: the script's terminal is `$ROOT/dev/tty`, which a case makes as
a file of answers or leaves absent); `expect_stop <phrase>`,
`expect_unchanged` (the tree under `$ROOT` is byte for byte what it was,
and the stand-in `sudo` never ran the administrator's part), and
`expect_ran`. `test/tools/`
holds stand-ins, each a few lines of `sh` that read their behavior from
files under `$ROOT/stand-in/`: `uname`, `id`, `getent`, `stat`, `sudo`
(records its arguments; answers `-n true`, `-v`, `-k -n true`, `-n -l`
and `-n -l -u` by the case's files, with the exit statuses of the
trials' table; and runs `sh -c` and `sh -s` itself where the case allows
it), `df`, `nix-store`, `nix`, `systemctl`, `loginctl`. `curl`,
`ssh-keygen`, `sha256sum`, `sed`, `sort` and `awk` are the real ones.

`test/cases/machine.sh`: `run_as_the_administrator_is_refused`;
`another_architecture_is_refused`; `a_system_without_systemd_is_refused`;
`nixos_is_refused_and_the_machine_module_named`;
`a_missing_tool_is_refused_by_name` (each tool in turn);
`a_receipt_for_another_person_is_refused`;
`a_sudo_that_needs_a_password_with_no_terminal_is_refused`;
`no_password_is_asked_for_before_the_consent` (the stand-in `sudo`
fails the case where it is run in a form that could ask, before the
person's answer);
`a_missing_tool_of_the_installer_program_s_is_refused_by_name`;
`a_nix_without_a_daemon_is_refused`;
`on_arch_a_nix_without_a_daemon_names_the_command_that_starts_it`;
`the_remains_of_a_nix_are_refused_and_named` (a `/nix` with no
`nix-store` anywhere; an `/etc/nix` alone; a group `nixbld` alone);
`a_daemon_is_found_by_either_of_its_two_units`;
`each_of_the_four_systems_is_recognized`;
`another_system_with_systemd_goes_on_as_untested`;
`every_refusal_is_one_sentence_and_changes_nothing` (each of the above
ends in `expect_unchanged`);
`a_script_cut_short_does_nothing` (the generated file cut at every
hundredth byte and at each function's end: each prefix, piped to the
shell, runs no stand-in and writes nothing);
`the_script_runs_only_from_its_last_line` (its last line is `main "$@"`,
and the administrator's program's is `admin_main "$@"`);
`the_administrator_s_program_inside_is_a_whole_script` (`admin_program |
sh -n`).

`nix/install.nix` exposes `packages.x86_64-linux.install-script`, generated
with `factory/signers` and the workspace's version, and takes `signers`,
`version` and `proof` as the installer program's build does.
`checks.x86_64-linux.install-script` runs `shellcheck` over the three
sources, the generator and the generated file (the administrator's
program extracted and checked as its own file), and `test/run.sh` under
`dash` and under `bash --posix`.

Verify: `nix build .#install-script .#checks.x86_64-linux.install-script`;
while writing, `sh install/script/test/run.sh dash`.

Commit: `Generate the install script from one source, and check the machine before anything is fetched or asked`.

- [ ] **Step 1: write the test harness, the stand-in tools and the cases**; expected: fail, no script.
- [ ] **Step 2: write the generator and `common.sh`.**
- [ ] **Step 3: write step 1 in `person.sh`, and the frame of `admin.sh`.**
- [ ] **Step 4: add the flake's output and check; run them**; expected: pass under both shells, `shellcheck` clean.
- [ ] **Step 5: commit.**

#### Task 6.3: the statement in the script, the form, and the form's checks

**Covers:** 3

**Files:**
- Create: `install/script/test/cases/statement.sh`, `install/script/test/cases/form.sh`, `install/script/test/tools/rad-profile.sh` (a helper that makes a profile for a case)
- Modify: `install/script/common.sh`, `install/script/person.sh`

**Brief:**

Before it asks the person anything, the script decides what it would
install and in which form (the spec's steps 2 and 3). Both steps change
nothing.

**Step 2, the statement.** `fetch` the pointer `<releases>/latest`; it
must be one line that is a version, so that a server which answers every
path with a page is refused. `fetch` `<releases>/<version>/statement.toml`
and its `.sig` into the temporary directory. Verify first, read after:
write `signers`' text to a file and run

```
ssh-keygen -Y verify -f <signers> -I weforge-factory -n weforge-factory -s statement.toml.sig < statement.toml
```

Where the signers' text holds no signer, stop and say that no release of
the factory exists yet. Where the verification fails, stop and say that
the statement is not signed by the release's signers and that nothing was
installed. Then `form_check`, and by `form_get`: the version is the
pointer's; it is not older than `VERSION`, the release this script came
with; it is not older than the receipt's `in_use`, where a receipt is
there; the factory's path is among the `[[path]]`s; the list is closed;
every address the statement names is one this run admits (`https://`, and
`file://` only with the variable). Then the two checks that waited for
the statement: a Nix that is present is at least `nix_minimum` (`nix-store
--version`, compared by `version_older`), and the disk has room for
`size` and half as much again on the file system that holds `/nix`, or `/`
where `/nix` does not exist (`df -Pk`).

`test/cases/statement.sh` reads the fixtures of Task 6.1, so that the
script and the library answer the same cases the same way: for `good/`
the script goes on; for each other directory it stops, with the sentence
the refusal's name in `expect` stands for (a table in the case maps each
name to the phrase the sentence must hold), and changes nothing. Beside
them: `a_pointer_that_is_a_page_of_html_is_refused`;
`with_no_signer_built_in_the_script_says_that_no_release_exists`;
`a_statement_older_than_the_release_in_use_is_refused`;
`a_nix_older_than_the_statement_s_minimum_is_refused`;
`too_little_room_is_refused_with_how_much_is_needed`;
`without_the_variable_a_file_address_is_refused`.

**Step 3, the form.** The script looks for a Radicle identity on this
machine and nowhere else: the profile at `$RAD_HOME`, or `~/.radicle`
where that is unset, holds one where `keys/radicle` and `keys/radicle.pub`
are regular files. No other key is looked for or offered.

- None found: the form is `new-key`, and nothing is asked. `--identity
  own` is then refused, since there is no identity to run on.
- One found: say where the profile is and print its public key, then ask
  which the factory runs on, with one line for each answer in the words of
  the spec's "Beside the choice", and no default: an empty answer asks
  again, and three answers that are neither end the run. `--identity own`
  or `--identity new` answers instead. With no terminal and no
  `--identity`, stop and name the flag; `--yes` answers the consent and
  not this.

Then the form's own checks. On a new key:

- no account or group named `weforge-factory` (`getent`) unless the
  receipt lists it as the install's;
- the person's home is closed to other accounts, by the test What the
  trials settled gives (The person's home): its permissions for everyone;
  its permissions for its group, counting as members the accounts that
  have the group as their own as well as those it lists; and any access
  list on it. Where another account could enter, stop: say what was found
  and why it matters, give the one command that closes it, and ask the
  person to run the install again. The script changes nothing of the
  person's;
- where Nix is present, the account will be able to use its daemon with
  no setting changed and without Nix trusting it, by the checks What the
  trials settled gives (The daemon and whom it admits). Where the daemon
  admits the group `nix-users`, that is kept for the administrator's
  part. Where it admits another group, named accounts alone, or a
  `trusted-users` line would cover the new account, stop and say which:
  the account joins no group whose other rights the installer does not
  know.

On the person's own identity:

- the person can use the daemon as they are, where Nix is present;
- `~/.gc` does not exist; where it does, stop: say that the person
  already runs a Gas City of their own, which this form would collide
  with, and offer the new key (`--identity new`);
- whether the person's account can become administrator without a
  password, by the two checks What the trials settled gives for it (The
  checks of `sudo`): `sudo -k -n true`, which a password the system
  still remembers does not satisfy, and the `NOPASSWD:` lines of `sudo -n
  -l`. Neither asks for a password. Where the first succeeds, keep those
  lines as the rule, for step 4 and the closing words, and go on; where
  `sudo` lists nothing without a password, the rule is said to exist,
  and its text is read at step 5, once `sudo` has the password (Task
  6.4). Where the first fails and such
  lines are there all the same, a rule frees single commands: keep them
  too, said as what they are, commands the account may run as
  administrator without a password, which the script does not judge;
- whether the person's node runs, kept for the closing words.

`test/cases/form.sh`: `with_no_identity_nothing_is_asked_and_the_form_is_a_new_key`;
`with_an_identity_the_profile_and_its_key_are_named_and_the_form_is_asked`;
`neither_answer_is_the_default` (an empty line asks again);
`the_flag_answers_the_question`; `without_a_terminal_and_without_the_flag_the_script_stops_and_names_it`;
`yes_does_not_answer_the_form`; `identity_own_without_an_identity_is_refused`;
`an_account_of_the_factory_s_name_is_refused`;
`a_home_open_to_everyone_is_refused_with_the_command_that_closes_it`;
`a_home_open_to_its_group_is_refused_when_the_group_has_another_member`;
`a_home_open_to_its_group_is_refused_when_it_is_another_account_s_own_group`;
`a_home_with_an_access_list_for_another_account_is_refused`;
`a_home_open_to_a_group_of_the_person_alone_is_accepted`;
`a_daemon_that_admits_named_accounts_alone_is_refused`;
`a_nix_that_would_trust_the_account_is_refused`;
`a_daemon_that_admits_nix_users_gives_that_group`;
`a_daemon_that_admits_another_group_is_refused_and_the_group_named`;
`a_home_whose_access_list_names_only_its_owner_is_accepted_where_the_list_can_be_read`;
`a_home_with_an_access_list_that_cannot_be_read_is_refused_as_not_shown_closed`;
`on_the_person_s_own_identity_a_gas_city_home_is_refused_and_the_new_key_offered`;
`a_passwordless_rule_is_found_and_named_and_the_script_goes_on`;
`a_remembered_password_is_not_taken_for_a_rule`;
`a_rule_that_frees_single_commands_is_named_as_what_it_is`;
`the_daemon_s_own_settings_are_read_as_well_as_its_socket_s_directory`
(a directory open to a group and `allowed-users` naming others: refused);
`every_refusal_of_the_form_changes_nothing`.

Verify: `sh install/script/test/run.sh dash`, `sh install/script/test/run.sh
'bash --posix'`, `nix build .#checks.x86_64-linux.install-script`.

Commit: `Verify the statement, settle the form without a default, and check the form's needs before asking anything`.

- [ ] **Step 1: write the cases**; expected: fail.
- [ ] **Step 2: write step 2.**
- [ ] **Step 3: write step 3 and the form's checks.**
- [ ] **Step 4: run under both shells and build the check**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 6.4: the consent, and the administrator's part

**Covers:** 4

**Files:**
- Create: `install/script/test/cases/consent.sh`, `install/script/test/cases/admin.sh`, `install/tests/script_receipt.rs`
- Modify: `install/src/main.rs` (the subcommand `receipt-check`), `install/script/common.sh`, `install/script/person.sh`, `install/script/admin.sh`, `install/script/test/tools/` (`nix-installer`, `nix-store`, `nix-hash` and `nix` stand-ins that keep a store as a directory of files, with each path's hash, size and references beside it)

**Brief:**

From here the script changes the machine (the spec's steps 4 to 9). It
shows the person everything it will do, asks once, takes administrator
rights once, and then does the least it can before a tested program takes
over: the receipt, Nix where it is absent, and the factory fetched and
checked.

**Step 4, what it will do**, in `person.sh`: each thing the form makes, in
a line (the spec's "What the install leaves on the machine", the five
things on a new key, or the same without the account on the person's own
identity); Nix's installer by name and version where Nix will be
installed; the factory's version and the statement's date; the size; what
it will not touch (no line in a shell's startup files, no administrator's
rule, no change to a Nix that is there, and on a new key no file in the
person's home but an existing `weforge`); what the form means for what the
workers can reach, in the words of "Beside the choice"; where a
passwordless rule was found, the rule, that an unattended agent of the
factory, steered by something it read, could become administrator of the
machine, and the two safer paths; and, on an untested system, that the
release was not tested on it. Then one question at the terminal. `--yes`
answers it. With no terminal and no `--yes`, stop.

It also finds the person's `weforge`, for the receipt: `command -v
weforge` with the person's own `PATH` as it was when the script started
(saved before the script set its own), resolved through links
(`readlink -f`), accepted where it is a regular file the person or the
administrator owns; else none.

**Step 5, administrator rights, once.** First the checks of `sudo` that
need the person's password (What the trials settled, The checks of
`sudo`), in this order, the script saying in a line beforehand that the
system may now ask for their password and that nothing has been changed
yet:

1. `sudo -l -u nobody true`, at which the system asks for the password
   where it needs one: the person can act as administrator, and as
   another account. Where it fails, stop with one sentence that gives
   both causes: they are no administrator here, or their rule lets them
   act as the administrator alone.
2. The terminal's check, with the crossing's own line,
   `install/script/crossing-line.sh` (Task 4.7), which the generator
   copies into the script as a function that prints it: `sudo -u nobody
   /usr/bin/env -i HOME=/ /bin/sh -c <line> sh <number> /bin/sh -c :`,
   with the number of the script's own controlling terminal, read as the
   line reads it. Status 0 passes; 97 stops the install with the line's
   sentence; any other status stops it and says that the check could not
   be made.

3. On the person's own identity, the rules once more, now that `sudo`
   has the password: where `sudo` would list nothing at step 3, a rule
   that asks for no password may have gone unseen, since a setting of
   `sudo`'s can keep a person's rules from them until they have given
   their password while the rules themselves need none. So `sudo -n -l`
   is read again here. Where it now shows `NOPASSWD:` lines that the
   person was not shown, the script shows them, with what such a rule
   allows and the two safer paths, exactly as step 4 would have, and
   asks its question once more before anything changes; `--yes` answers
   it. What it found is what it hands to the administrator's part.

All three change nothing, and a refusal of any leaves the machine as it
was. Then the administrator's part:

```
admin_program | sudo sh -s -- install \
  --person <login> --uid <uid> --home <home> --form <form> --version <version> \
  --system <system> [--releases <address>] [--command <path>] \
  [--nix-group <group>] [--radicle-profile <path>] [--passwordless-rule <text>]
```

No rule is written to make this possible, and nothing else of the
person's part reaches the administrator's. `sudo` remembers the password
just given for this terminal, so nothing more is asked; a system set to
remember nothing asks again at each `sudo`, as its settings have it. The
person's part takes `sudo`'s exit status as the
run's: a `sudo` that could not start the administrator's part, for want
of a terminal for one, ends the script with one sentence and nothing
changed.

**The administrator's part**, `admin.sh`, `admin_main install`. It checks
that it runs as uid 0, that each argument has the shape it must (a login
by `getent`, whose uid and home must be the arguments'; a version; a form;
absolute paths), and then:

6. **The lock, then the receipt**, before any other act. See that the
   directory `/var/lib/weforge-factory` exists, 0755, the administrator's;
   make `/var/lib/weforge-factory/lock` with mode 0600 where it is absent,
   open it on a file descriptor of the shell's and take it with `flock
   -n`; where another run holds it, stop
   and say that another install, upgrade or uninstall is running. Only
   then read whether a receipt is there, so that two runs cannot both find
   none (Decisions, The code's shape). The lock is held to the end and
   handed to the program at step 9; every child the script starts that
   does not run as administrator is started with that descriptor closed
   (`9>&-`), so that no other account ever holds the lock's open file.
   Then `receipt.toml` with the person,
   the form, `state = "installing"`, the system, and the `directory` thing
   as `made`. `receipt_intend <kind> <id> [key value]...`, `receipt_mark
   <kind> <id> <mark>`, `receipt_set <key> <value>`, `receipt_set_key
   <kind> <id> <key> <value>` and `receipt_release <version> <store path>
   <root> <statement date> <mark>` in `common.sh` rewrite the file whole
   each time, in the line form, exactly as the library renders it, and as
   durably as the library writes it: to `receipt.toml.new`, `sync` of
   that file, renamed over, `sync` of the directory. Every act below is
   `receipt_intend` before and `receipt_mark made` after, and every
   intent carries every key its kind has (Task 4.1's table), a value not
   yet known being empty.
   It fetches the statement for the version it was given and verifies it
   for itself, as step 2 did, and stops where it is not that version, so
   that what is installed is what the person was shown.
7. **Nix, where it is absent.** First look again for the remains of a
   Nix, now with what only the administrator can see (What the trials
   settled, What "Nix is present" means), and stop where any is found:
   whatever the installer makes from here is then the install's own.
   Record in the `nix` thing whether `/etc/tmpfiles.d` is there, since
   that installer's undoing removes the directory whoever made it.
   `installer-copy`: fetch the Nix project's installer from the
   statement's address, compare its SHA-256 with the statement's, and
   keep it at `/var/lib/weforge-factory/nix-installer`, 0755, the
   administrator's. It takes nothing further from the network. Then
   `nix`: run `/var/lib/weforge-factory/nix-installer install linux
   --no-confirm --no-modify-profile`, which leaves every shell's startup
   file alone. Nix is there, the `nix` thing's question, where
   `/nix/receipt.json` exists and
   `/nix/var/nix/profiles/default/bin/nix-store --version` answers. Before
   Nix is marked `made`, see that `/nix/nix-installer` exists and put the
   kept copy there where it does not, which is what a run cut between the
   installer's last act and its closing test leaves; and remove any
   `/etc/nix/nix-installer-tmp.*`. Then mark Nix `made`, remove the kept
   copy and mark it `removed`. Record `nix_bin`. Before any run of the
   installer that is not the first, wait until no `semodule` runs
   (`pgrep -x semodule`, for at most a minute), since on Fedora a killed
   installer can leave one holding the policy's lock for some seconds.
8. **The factory**, by the seven steps of What the trials settled (The
   fetch by the statement), with Nix's classic commands alone. For each
   `[[path]]` of the statement that the store does not hold (`nix-store
   --query --hash`), `receipt_intend package <path> release <version>`;
   then `receipt_release <version> <factory> <root> <date> intended`,
   the root being `/var/lib/weforge-factory/roots/<version>`: the
   packages and the release are all written before anything is fetched
   or rooted. Copy those paths' records from the
   statement's cache into `/var/lib/weforge-factory/fetch`, 0700, the
   administrator's, and compare each with the statement before any
   contents are fetched: a record that differs, or that names a reference
   the statement does not list, stops the install with nothing in the
   store. Copy the contents, then have Nix fetch from that directory,
   which holds exactly what was compared, with the directory and the
   statement's `cache_key` given on the command line alone, so that no
   setting of a Nix that was found is changed and the machine's usual
   substituter is not asked. Then hash every path's contents again from
   the store and read back its references. Where anything differs from
   the statement, remove what this run added and stop. Remove the
   directory. Register the administrator's root for the release at
   that path (What the trials settled, Roots), mark the packages `made`,
   mark the release `made`, and only then set `in_use`.
   Then, for the program to act on: `receipt_intend command <path> how
   <placed|updated> release ""`, the release empty until the program has
   placed a copy; on a new key, where the group `nix-users` was found,
   `receipt_intend membership weforge-factory:nix-users`; and on the
   person's own identity `receipt_set radicle_profile` and
   `passwordless_rule`.
9. **Hand over**: `exec <factory>/libexec/weforge-install install
   --lock-fd <n>`, by the store path the receipt now names, the lock's
   open file passed on.

`install/tests/script_receipt.rs` holds the two readers to one form: it
runs the script's `receipt_*` functions (sourcing `common.sh` under `sh`)
to build each fixture of Task 4.1 step by step and compares the file with
the fixture byte for byte; and it has the library write receipts with
values that need escaping and reads them back with `form_get`.

`test/cases/consent.sh`: `the_person_is_shown_each_thing_the_form_makes`
(both forms); `nix_s_installer_is_named_with_its_version_only_where_nix_will_be_installed`;
`a_passwordless_rule_is_shown_with_what_it_allows_and_the_two_safer_paths`;
`an_untested_system_is_said_before_the_question`;
`no_answer_and_no_terminal_changes_nothing`; `no_changes_nothing`;
`yes_answers_the_question`;
`the_administrator_s_part_is_started_exactly_once`;
`a_person_who_is_no_administrator_is_refused_after_the_consent_and_nothing_changes`;
`a_person_who_may_act_only_as_the_administrator_is_refused`;
`a_sudo_that_puts_no_terminal_between_is_refused` (the stand-in `sudo`
runs the line with the script's own number);
`the_script_s_line_is_the_library_s_byte_for_byte`;
`the_password_is_asked_for_only_after_the_answer`;
`a_rule_sudo_would_not_list_before_the_password_is_shown_after_it_and_the_person_asked_again`
(`listpw=always` in the stand-in, with a rule for one command that asks
for no password: the first check fails, the listing is empty before the
password and holds the rule after it);
`with_no_rule_found_after_the_password_no_second_question_is_asked`;
`the_administrator_s_part_is_handed_arguments_and_no_file` (nothing the
person's part wrote is under `$ROOT` outside its temporary directory, which
is gone before `sudo` runs).

`test/cases/admin.sh`, with the stand-in store:
`the_receipt_is_written_before_any_other_act`;
`a_second_run_while_one_holds_the_lock_stops_and_changes_nothing`;
`the_lock_is_taken_before_the_receipt_is_looked_for`;
`every_act_is_intended_before_it_is_made` (the stand-in tools read the
receipt when they run and fail the case where their act is not there as
`intended`);
`the_version_installed_is_the_version_shown_and_no_other` (the pointer
moved between the two parts: the administrator's part still takes the
version it was given; a statement of another version at that address is
refused);
`an_installer_whose_hash_differs_is_never_run`;
`nix_s_installer_is_told_to_leave_shell_startup_files_alone`;
`the_remains_of_a_nix_that_only_the_administrator_sees_stop_the_install`
(a `/root/.nix-profile`; a unit's link under `/etc/systemd/system`);
`an_installer_that_ended_without_its_own_copy_is_given_the_kept_one`;
`a_settings_file_the_installer_left_half_written_is_removed`;
`the_kept_installer_is_removed_once_nix_is_made`;
`with_nix_present_no_installer_is_fetched_and_nix_is_not_listed`;
`only_the_paths_the_store_lacks_are_listed_as_added`;
`a_record_that_differs_from_the_statement_stops_the_fetch_with_nothing_in_the_store`
(the hash, the size, the path's own name, each in turn);
`a_record_that_names_a_reference_the_statement_does_not_list_is_never_fetched`;
`a_record_whose_contents_are_outside_the_cache_s_own_directory_is_refused`
(a `URL:` with `..`, an absolute one, another address);
`nix_fetches_from_the_administrator_s_copy_and_from_nowhere_else` (the
stand-in `nix-store` fails the case on any substituter but the
directory);
`a_path_whose_contents_differ_from_the_statement_is_removed_and_nothing_of_it_runs`;
`a_path_that_arrived_with_a_reference_the_statement_does_not_list_is_removed_with_it`;
`the_copy_of_the_cache_is_gone_when_the_fetch_ends_either_way`;
`no_setting_of_a_nix_that_was_found_is_changed` (its settings file byte
for byte);
`the_release_has_a_root_of_the_administrator_s`;
`the_release_is_written_as_intended_before_its_root_is_registered`;
`the_receipt_left_at_the_hand_over_is_read_by_the_library` (the case
ends by running the installer program's `receipt-check`, a subcommand
that parses the receipt and exits 0 or prints the library's sentence, on
the receipt the whole sequence left, for each form);
`every_write_of_the_receipt_is_flushed_before_and_after_its_rename`
(the stand-in `sync` records its calls);
`a_child_that_is_not_the_administrator_s_does_not_hold_the_lock`;
`the_program_is_run_from_the_store_path_the_receipt_names`;
`a_malformed_argument_is_refused_before_anything_is_made`.

Verify: both shells, `cargo test -p weforge-install --test script_receipt`,
`nix build .#checks.x86_64-linux.install-script`.

Commit: `Show the plan, ask once, and as administrator make the receipt, install Nix where it is absent, and fetch the factory against the statement`.

- [ ] **Step 1: write the cases and the Rust test**; expected: fail.
- [ ] **Step 2: write step 4 and step 5.**
- [ ] **Step 3: write the receipt's functions, then steps 6 to 9.**
- [ ] **Step 4: run everything**; expected: pass under both shells.
- [ ] **Step 5: commit.**

#### Task 6.5: the script's own undoing, the second run, and `--uninstall`

**Covers:** 5

**Files:**
- Create: `install/script/test/cases/second-run.sh`, `install/script/test/cases/undo.sh`
- Modify: `install/script/person.sh`, `install/script/admin.sh`

**Brief:**

Before the hand-over the script answers for its own acts, and whatever
happened before, the one line run again must do the right thing (the
spec's "When a step fails" and "Cut short"). An install never starts as if
the machine were clean when a receipt exists.

**What a run finds**, decided in `person.sh` first of all, before step
1's checks of Nix, from the receipt. A machine with a receipt is not
held to the fresh machine's checks of Nix: a Nix half installed, or
without its daemon, or in remains, is exactly what a cut run leaves, and
is the receipt's to finish or undo. Such a run still makes the checks
that concern the person (not the administrator, the tools, `sudo`):

| The receipt | The one line | The one line with `--uninstall` |
| --- | --- | --- |
| none | installs | says that no factory is installed |
| `installing` | says that an install was begun and will be finished, shows what remains, asks once, and finishes it | undoes it |
| `installed` | says so, with the version, and names `weforge status` and `weforge upgrade` | says that `weforge uninstall` removes it, and runs the same uninstall where the command is gone |
| `uninstalling` | refuses to install and names `--uninstall` | finishes the undoing |
| for another person | refuses, naming the person | refuses, naming the person |

In each case that acts, the administrator's part is started once, as
`admin_program | sudo sh -s -- resume|uninstall ...`.

**When a step of the script's fails** (in `admin.sh`): it undoes, in
reverse, what the receipt lists, and says what failed in one sentence. The
administrator's root and the fetched packages are removed (each package
only where nothing else uses it, by the rounds of What the trials
settled, Removal). Nix, where this install was installing it, is
removed by the three stages of What the trials settled (The Nix
project's installer, The removal of Nix, in stages), each recorded in
the `nix` thing's `removal` with `receipt_set_key` as it is passed: a
Nix whose install never finished is first finished from the kept copy;
a Nix that is whole is removed only where nothing else has come to live
in it, and is otherwise left, the script saying what it found; a copy of
the installer is kept at `/var/lib/weforge-factory/nix-installer` from
the first stage to the last (`receipt_intend installer-copy`, which
sets a `removed` entry `intended` again), taken from `/nix/nix-installer`
where the kept one is gone; then `/etc/nix/nix-installer-tmp.*` is
removed and the kept copy's `uninstall --no-confirm` run; what it leaves
(`/root/.nix-profile`, `/root/.nix-defexpr` and its link) is removed, and
`/etc/tmpfiles.d` is made again where the receipt says it was there and
the undoing took it. Then the receipt and the directory.

Both `resume` and `uninstall` take the lock as the install does, before
they read the receipt, and hand its open file on to whatever they start
(`--lock-fd`).

**`resume`**: where the receipt names a release in use and its installer
program is in the store, `exec` it with `install`: the program finishes
(Task 4.8). Otherwise go through steps 7 and 8 again: each asks before it
acts (is Nix there, as its own receipt describes it; is this path valid in
the store) and does what is left.

**`uninstall`**, the script's own, for when the command is gone:

1. where a release's installer program is in the store, `exec` it with
   `uninstall` (and `--yes` where given): it handles a receipt in any
   state (Task 5.7);
2. else where `/var/lib/weforge-factory/weforge` is there, run it with
   `finish-uninstall`;
3. else undo by the script's own means, as above. One case needs care:
   where the administrator's copy of the key is still there and the
   receipt shows no kept directory that was checked, the key has not
   reached the person. The script then makes
   `weforge-factory-kept-<time>` in the person's home, as the person (by
   `setpriv --reuid --regid --init-groups --reset-env`, which the trials
   found on all four), with the two key files and one
   line of text saying what they are, checks the private key's public half
   against the receipt's identity with `ssh-keygen -y`, and only then
   removes the copy. A key is never destroyed.

`test/cases/second-run.sh`: one case for each cell of the table that
acts, and one for each that refuses;
`a_second_run_after_a_cut_in_nix_s_install_finishes_it` (the stand-in
installer cut before its receipt, and after it without its own copy);
`an_undoing_after_a_cut_in_nix_s_install_finishes_the_install_and_then_removes_it`;
`an_undoing_cut_inside_nix_s_own_undoing_is_finished_from_the_kept_copy`;
`an_undoing_cut_after_nix_s_own_undoing_only_tidies_and_installs_nothing`;
`the_kept_installer_is_intended_again_for_the_removal`;
`a_second_run_of_the_installer_waits_for_a_semodule_that_is_still_running`;
`an_undoing_leaves_a_nix_in_which_something_else_has_come_to_live`;
`a_machine_with_a_receipt_and_a_half_installed_nix_is_resumed_and_not_refused`
(through the script's whole entry, for `resume` and for `--uninstall`);
`what_nix_s_own_undoing_leaves_is_removed_after_it`;
`a_directory_nix_s_own_undoing_took_is_made_again_only_where_it_was_there_before`;
`a_second_run_after_a_cut_in_the_fetch_fetches_only_what_is_missing`;
`a_second_run_after_the_hand_over_runs_the_program_and_fetches_nothing`;
`the_receipt_is_never_replaced_by_a_fresh_one`.
`test/cases/undo.sh`: `a_failed_fetch_removes_what_was_fetched_nix_and_the_directory`
(the tree under `$ROOT` equals the tree before);
`nix_that_was_there_is_never_removed_by_an_undoing`;
`a_package_something_else_uses_is_left_and_named`;
`uninstall_with_the_program_in_the_store_runs_the_program`;
`uninstall_with_only_the_copy_runs_the_copy`;
`uninstall_with_neither_removes_what_the_receipt_lists`;
`a_key_s_copy_that_never_reached_the_person_is_handed_to_them_before_it_is_removed`;
`in_the_proof_s_script_a_cut_stops_the_run_and_in_the_product_s_nothing_reads_the_setting`.

Verify: both shells, `nix build .#checks.x86_64-linux.install-script`.

Commit: `Finish or undo from the receipt when the one line is run again, and never start as if the machine were clean`.

- [ ] **Step 1: write the cases**; expected: fail.
- [ ] **Step 2: write the receipt's reading in the person's part, and `resume`.**
- [ ] **Step 3: write the script's undoing and `uninstall`.**
- [ ] **Step 4: run everything**; expected: pass under both shells.
- [ ] **Step 5: commit.**

### Part 7: weforge-method, the factory's verbs and the upgrade

Repository weforge-method, rig `weforge-method`, as part 3. Built by the
dispatched path: one convoy over Tasks 7.1 to 7.6 in that order, slung after
part 6's merge.
After the install, `weforge` is the whole of what the person types: it
starts and stops the factory, enters it, reports on it, upgrades it and
removes it. The command itself stays thin. Each verb finds the receipt and
runs the installer program of the release in use, by the store path the
receipt lists, as the person or, where the act is the administrator's,
through `sudo`; the acts themselves are the library's, in the installer
program, where parts 4 and 5 already test them. This part writes the
verbs, the crossing into the factory's account, the report, and the
upgrade. The part is done when every verb of the spec's table answers in
both forms against the stand-in, and the Hub's verbs under `hub` answer as
they did.

**Requirements**

1. With no receipt every verb of the factory's says that no factory is
   installed, `status` naming `weforge hub status` in the same line; on a
   system that is not Linux they say that the factory is a Linux release;
   and a receipt that is not the administrator's is refused.
2. `run` and `shell` enter the factory: on a new key by the crossing, which
   carries the terminal's type and the language settings and nothing else of
   the person's, and on the person's own identity as the person named in the
   receipt and no other account.
3. `start` brings the factory up and `stop` ends everything of the
   factory's that runs, in each form, and never the person's own node.
4. `status` reports whether the factory runs, the receipt's list against
   what the machine holds, and what the workers can reach.
5. `upgrade` fetches the newest release by its signed statement, as the
   install does, runs the definition's own upgrade, follows the profile to
   the pending release and to no other, and replaces the command with that
   release's copy; `upgrade --rollback` returns.
6. `uninstall` shows what it will do, asks once, and runs the uninstall of
   part 5.

#### Task 7.1: the verbs' frame: the receipt found, and no factory

**Covers:** 1

**Files:**
- Create: `<command>/src/factory/mod.rs`, `<command>/src/factory/find.rs`, `<command>/tests/factory_frame.rs`
- Modify: `<command>/src/cli.rs`, `<command>/src/main.rs`, `<command>/README.md`

**Brief:**

The feature `one-command` left the command with the Hub's verbs under
`hub` and a top-level `status` that only says where the Hub's went. This
task gives the top level to the factory (the spec's "The command" and
"Answered from silence", 17): the verbs `start`, `stop`, `status`, `run`,
`shell`, `upgrade` with `--rollback`, and `uninstall`, each of which first
finds the factory. The verbs' own work comes in the tasks after; here each
finds the factory and then says `not yet written`, except where this task
gives its answer.

`src/factory/find.rs`:

```rust
pub struct Found { pub receipt: Receipt, pub installer: PathBuf }
pub enum NotFound { NoFactory, NotLinux, Unreadable(String), NotTheAdministrators(String), AnotherPerson { person: String } }

/// Find the installed factory under `root` ("/" in the program).
pub fn find(root: &Path, caller_uid: u32) -> Result<Found, NotFound>;
```

- On a system that is not Linux (`cfg!(not(target_os = "linux"))`):
  `NotLinux`, and every verb says `The factory is a Linux release; this
  machine cannot run it.`
- No file at `<root>/var/lib/weforge-factory/receipt.toml`: `NoFactory`.
  Every verb says `No factory is installed on this machine.`, and `status`
  adds, in the same line, `For a repository's standing on the Hub, run
  weforge hub status.`
- The receipt, its directory, or `/var/lib` not owned by the administrator
  (uid 0), or writable by its group or by others: `NotTheAdministrators`,
  naming the path. The command is about to run, and to ask `sudo` to run, a
  program whose path the receipt gives, so it takes that path from nothing
  another account could have written.
- A receipt the library cannot read: `Unreadable`, with the library's
  sentence.
- `installer` is `<store path of the release in use>/libexec/weforge-install`.
  The store path must be one the receipt lists as a release and must begin
  `/nix/store/`. Where the receipt names no release in use (an install cut
  before its hand-over), every verb but `status` and `uninstall` says that
  the install did not finish and names the one line and `--uninstall`.
- On the person's own identity, a caller whose uid is not the receipt's
  `person_uid`: `AnotherPerson`, and every verb refuses in one sentence
  naming the person the factory was installed for. On this form the command
  runs with no crossing that would stop another account (the spec's "No
  boundary, on the person's own identity").

`src/factory/mod.rs` holds the verbs' `clap` definitions and `pub fn
run(verb: Verb, root: &Path, env: &Environment) -> ExitCode`, in the
command's own style for reports and exit codes, with text and `--json` as
its other verbs have them. The exit code for no factory is the command's
code for "nothing to act on", as its conventions name it. Help text for
each verb is one line, and `weforge --help` lists the factory's verbs first
and `hub` after.

Tests in `<command>/tests/factory_frame.rs`, each on a temporary root:
`with_no_receipt_every_verb_says_that_no_factory_is_installed`
(table-driven over the seven); `status_with_no_receipt_names_hub_status`;
`a_receipt_someone_else_could_write_is_refused` (mode 0666; and a
directory owned by the test's own uid, which is not 0);
`an_unreadable_receipt_is_refused_with_its_line`;
`the_installer_is_the_release_in_use_s_by_its_store_path`;
`a_store_path_the_receipt_does_not_list_is_never_run`;
`on_the_person_s_own_identity_another_account_is_refused`;
`an_install_that_did_not_finish_is_said_so`;
`the_hub_s_verbs_answer_as_before` (run `weforge hub status --json` and
`weforge hub tools --json` against the command's existing test fixtures and
compare with the answers `one-command`'s tests hold). The ownership checks
take the owner through a small seam (`fn owner(path) -> (uid, mode)`) that
the tests replace, since a test cannot make a file the administrator's.

Verify: `cargo test -p <the command's package> --test factory_frame`, the
command's existing tests, clippy, fmt.

Commit: `Give the command's top level to the factory, and say so where no factory is installed`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write `find` and the verbs' frame.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.2: `run` and `shell`, the crossing

**Covers:** 2

**Files:**
- Create: `<command>/src/factory/enter.rs`, `<command>/tests/factory_enter.rs`, `<command>/tests/support/sudo` (a stand-in, a few lines of `sh`)
- Modify: `<command>/src/factory/mod.rs`

**Brief:**

`weforge run <program> [<argument>...]` runs one program in the factory,
and `weforge shell` opens a shell there. On a new key that means entering
the factory's account, which is the one road from the person to the
factory, and the spec fixes what may travel on it: the terminal's type
and the language settings, and nothing else of the person's (the spec's
"The boundary, on a new key"). The factory's workers act on what they
read, so whatever authority of the person's reached the account would be
theirs to spend (library record of the spec, 9). The crossing's command
line is the library's, written and tested in Task 4.7 (`cross.rs`); this
task is the two verbs that use it.

`src/factory/enter.rs`: `pub fn enter(found: &Found, program: &[String],
env: &Environment) -> ExitCode`, where `Environment` is the command's own
view of its caller's variables and paths, and an empty `program` is
`shell`.

**On a new key**, for any caller, since the system decides who may cross:

1. Read the account's name, uid and home from the receipt's `account`
   thing. Where it is not `made`, say that the install did not finish and
   name the one line.
2. `cross::carried(env)` takes `TERM`, `LANG` and every variable whose
   name begins `LC_` from the caller, each only where its value is at
   most 64 characters of letters, digits, `_`, `.`, `@`, `+` and `-`; a
   missing `TERM` is `dumb` and a missing `LANG` is `C.UTF-8`.
3. `cross::terminal()` reads the number of the command's own controlling
   terminal.
4. `cross::command_line(receipt, &carried, terminal, program)` gives the
   whole line (What the trials settled, The crossing); for `shell` the
   program is the account's own shell with `-l`. The command replaces
   itself with it (`exec`), with `sudo` found at `/usr/bin/sudo` and
   nowhere else, so the person's `PATH` chooses nothing that runs with
   their password.

From there the system asks for the person's password as its own settings
have it; the account's side checks the terminal before it runs anything
and refuses with status 97 and one sentence where `sudo` put none between
(the sentence is in the line, so that nothing has to interpret the
status); and the program's own exit status is the command's. The command
changes no directory and passes none: the account's side starts in the
account's home. With the factory stopped the crossing still works and
starts nothing of the account's, and a program that needs the account's
manager says so itself.

**On the person's own identity** there is no crossing. The frame already
refused every caller but the person the receipt names (Task 7.1). The
command runs the program as the caller, in the caller's directory and
environment, with `PATH` set to the factory's profile's `bin`, the
caller's own `PATH`, and `/nix/var/nix/profiles/default/bin`, in that
order; `shell` runs the caller's `SHELL`, or `/bin/sh` where it is unset.
No `sudo` runs.

Tests in `<command>/tests/factory_enter.rs`, on a temporary root with a
receipt of each form; the stand-in `sudo` writes its arguments and its
environment to a file and exits with the status the test chose, and the
test's seam gives its path in place of `/usr/bin/sudo`:
`on_a_new_key_run_crosses_by_sudo_into_the_factory_s_account`;
`only_the_terminal_s_type_and_the_language_settings_are_carried` (the
caller's environment holds `SSH_AUTH_SOCK`, `GH_TOKEN`, `XAUTHORITY`,
`DBUS_SESSION_BUS_ADDRESS` and a marker; none is in the line, and the
line empties the environment before it sets its own);
`a_language_setting_with_a_control_character_is_not_carried`;
`the_account_s_runtime_directory_and_the_factory_s_path_are_set_for_it`;
`an_argument_arrives_as_it_was_given` (spaces, quotes, `$HOME`, `*`,
`;id`: each is one argument of the line, unchanged);
`shell_runs_the_account_s_own_shell_as_a_login_shell`;
`the_program_s_exit_status_is_the_command_s`;
`sudo_is_taken_from_the_system_and_not_from_the_caller_s_path` (a `sudo`
earlier on the caller's `PATH` is not run);
`an_install_without_its_account_is_said_not_to_have_finished`;
`on_the_person_s_own_identity_the_program_runs_as_the_caller_with_no_sudo`;
`on_the_person_s_own_identity_the_factory_s_tools_come_first_on_the_path`.
That the system asks for the password, that the terminal is the
crossing's own and that nothing of the person's arrives on a real machine
are part 8's (Task 8.3).

Verify: `cargo test -p <the command's package> --test factory_enter`,
clippy, fmt.

Commit: `Enter the factory's account by sudo with the terminal's type and the language settings and nothing else`.

- [ ] **Step 1: write the stand-in and the tests**; expected: fail to build.
- [ ] **Step 2: write `enter` for both forms.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.3: `start` and `stop`

**Covers:** 3

**Files:**
- Create: `<command>/src/factory/startstop.rs`, `<command>/tests/factory_startstop.rs`
- Modify: `<command>/src/factory/mod.rs`

**Brief:**

`weforge stop` ends everything of the factory's that runs, so that an
idle factory costs nothing, and `weforge start` brings it back (the
spec's "The command", start and stop). The acts are the library's
(`stop::stop` and `stop::start`, Task 5.1), run by the installer program
of the release in use; this task is the two verbs, which decide with
whose rights that program runs and what it is told.

`src/factory/startstop.rs`: `pub fn stop(found: &Found, env: &Environment)
-> ExitCode` and `pub fn start(found: &Found, env: &Environment) ->
ExitCode`.

- **On a new key** the acts are the administrator's: ending the account's
  manager and every program of its uid, and turning its lingering off and
  on (What the trials settled, Stop and start). The verb replaces itself
  with `/usr/bin/sudo -- <installer> stop`, or `start`, the installer by
  the store path the receipt lists (Task 7.1). The system asks for the
  password as its settings have it, and no rule is written. The program
  takes the administrator's lock, so a stop does not run into an upgrade
  or an uninstall. Nothing of the caller's is passed: no variable and no
  socket.
- **On the person's own identity** the acts are the person's own, and the
  verb runs `<installer> stop`, or `start`, as the caller, with no `sudo`.
  `start` adds `--agent-socket <path>` where the caller's `SSH_AUTH_SOCK`
  is set, is an absolute path that holds no newline and no quote, and
  names a socket; that is how the factory's sessions come to sign with a
  key the person unlocked in this shell (Decisions, On the person's own
  identity). Where the variable is unset or is no socket, nothing is
  passed, and the program's report says whether the factory can sign.
- The program's words and its exit status are the verb's. `stop` on a
  factory that is stopped, and `start` on one that runs, say so and exit
  0. A stop that leaves something running exits 1 and names it, as Task
  5.1 gives it.

Tests in `<command>/tests/factory_startstop.rs`, with the stand-in `sudo`
of Task 7.2 and a stand-in installer program at the store path the
test's receipt names, which records its arguments, its environment and
the uid it ran as:
`on_a_new_key_stop_runs_the_installer_through_sudo_by_its_store_path`;
`on_a_new_key_start_passes_no_socket_and_nothing_of_the_caller_s`;
`on_the_person_s_own_identity_stop_runs_the_installer_as_the_caller_with_no_sudo`;
`on_the_person_s_own_identity_start_passes_the_caller_s_agent_socket`;
`a_socket_variable_that_names_no_socket_is_not_passed` (a regular file, a
relative path, a path with a newline);
`the_installer_s_exit_status_and_words_are_the_verb_s`.
That a stop ends every program of the account's and stays a stop across a
restart of the machine, and that a start brings every registered city
back, are shown against the stand-in in Task 5.1 and on the four systems
in Task 8.3.

Verify: `cargo test -p <the command's package> --test factory_startstop`,
clippy, fmt.

Commit: `Start and stop the factory by one verb each, with the administrator's rights only where the factory has an account of its own`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the two verbs.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**


#### Task 7.4: `status`

**Covers:** 4

**Files:**
- Create: `install/src/status.rs`, `install/tests/status.rs`, `<command>/src/factory/status.rs`
- Modify: `install/src/main.rs`, `<command>/src/factory/mod.rs`

**Brief:**

`weforge status` is how the person checks, at any time, what the install
told them at its end: that the factory runs, that the machine holds what
the receipt lists and nothing of it is missing, and what the workers can
reach (the spec's "The command" and "The boundary, on a new key"). It asks
for no password: it runs the installer program's `status` as the caller,
and reports what an ordinary account can read. With `--all` it adds the
checks that are made by acting as
the factory's account, which take the administrator's rights, and says
so; run without, it says in one line that these were not made and that
`weforge status --all` makes them. `--all` does not ask the person to
run the command itself as administrator: the command may be a file in
their home, and nothing an administrator's act runs is taken from there
(the spec's "The command"). It starts as the caller and runs
`/usr/bin/sudo -- <installer> status --all`, the installer by the store
path the receipt lists, as the other administrator's verbs do.

`src/status.rs`: `pub fn status(machine: &mut dyn Machine, receipt:
&Receipt, as_administrator: bool) -> Report`, changing nothing. `Report`
holds lines in four groups, each line a fact and whether it is as expected:

1. **The install.** The version in use, the form, the person, the system
   and whether it was tested; a release pending, with how (`an upgrade to
   <version> waits; run weforge upgrade to take it up once the factory has
   switched`); a command behind the release in use; a receipt whose state
   is `installing` or `uninstalling`, with the command that finishes it.
   Where the profile points is read only where the caller can read it: on
   the person's own identity always, and on a new key only as
   administrator, since the profile is in a home closed to every other
   account. There it says whether a finished switch waits to be taken up,
   or that the profile points at neither the release in use nor the pending
   one, from which nothing is taken. Run without the administrator's
   rights on a new key, `status` says in one line that this was not read.
2. **Whether it runs.** The supervisor's unit, by the unit's state where
   the caller can ask (on the person's own identity, `systemctl --user
   is-active` and `show -p NRestarts`), and in every case by a listening row
   on the supervisor's port owned by the factory's uid in `/proc/net/tcp`
   and `/proc/net/tcp6`; on a new key the node likewise by its port, and
   whether lingering is on (`/var/lib/systemd/linger/<account>` exists), so
   that a factory the person stopped reads as stopped and not as broken. A
   unit that keeps restarting is said, with the port it wants.
3. **The receipt against the machine.** For each thing the receipt lists as
   made, its kind's question, asked as far as the caller's rights allow
   (the account exists; the store paths exist; the roots exist; the command
   is where the receipt says; the ports are the receipt's). A thing listed
   and not found is named.
4. **What the workers can reach.** On a new key: the account's groups, and
   that none is one that carries the administrator's rights on this system
   (`sudo`, `wheel`, `admin`) or one Nix trusts; that `/etc/nix/nix.conf`
   and its included files name the account under no `trusted-users`; that
   the person's home is still closed to other accounts (the check of Task
   6.3, run again from the library); and, with `--all` only, the
   administrator's checks of the install's end (Task 4.7): that no rule of
   `sudo` names the account, by the administrator's listing with its
   control, and that `sudo -n true` fails as the account; that the
   person's home cannot be entered; that `nix store info` prints
   `Trusted: 0`; and that `sudo` still puts a terminal between
   (`cross::terminal_between`). On the person's own
   identity: whether the person's node runs; whether the factory can sign
   (`key::can_sign`, Task 4.6), said as two lines that are never merged:
   whether sessions started from now on can, with what to do where they
   cannot (`run weforge start from a shell in which your key is
   unlocked`); and how many of the sessions that run now cannot, which
   sign again once they are restarted; and whether the person's account can become
   administrator without a password, by the check the script made, naming
   the rule.

Exit status: 0 where every line is as expected, 1 where any is not, so that
a script and the machine proof can read it. `<command>/src/factory/status.rs`
runs `<installer> status [--json]` as the caller and passes its output and
status through.

Tests in `install/tests/status.rs`, against the stand-in:
`an_installed_factory_reports_every_line_as_expected` (both forms);
`a_stopped_factory_reads_as_stopped` (lingering off, nothing listening:
exit 0, the line says stopped and names `weforge start`);
`a_missing_store_path_is_named`; `a_missing_command_is_named`;
`an_account_in_an_administrator_s_group_is_reported`;
`an_account_nix_trusts_is_reported`;
`a_home_opened_since_the_install_is_reported`;
`the_sudo_rule_check_is_made_only_with_all_and_said_otherwise`;
`status_all_runs_the_installer_by_its_store_path_through_sudo_and_never_the_command_itself`
(in the command's tests, with the stand-in `sudo`);
`on_a_new_key_the_profile_is_read_only_as_administrator_and_said_otherwise`
(run as the person, no command is run as the account, and the stand-in
refuses one as the real machine would);
`a_profile_at_the_pending_release_says_to_take_it_up`;
`a_profile_pointed_elsewhere_is_said_and_nothing_is_taken`;
`a_command_behind_the_release_in_use_is_said`;
`sessions_started_before_the_key_was_unlocked_are_counted_apart`;
`a_locked_key_says_the_factory_cannot_sign_and_what_to_do`;
`an_unlocked_key_in_the_supervisor_s_agent_can_sign`;
`a_passwordless_rule_is_named_on_the_person_s_own_identity`;
`status_changes_nothing` (the stand-in's state and the receipt are equal
before and after).

Verify: `cargo test -p weforge-install --test status`, `cargo test -p <the
command's package>`, clippy, fmt.

Commit: `Report whether the factory runs, the receipt against the machine, and what the workers can reach`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the report and the verb.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.5: `upgrade`, its rollback, and the command's own copy

**Covers:** 5

**Files:**
- Create: `install/src/upgrade.rs`, `install/tests/upgrade.rs`, `<command>/src/factory/upgrade.rs`
- Modify: `install/src/main.rs`, `install/src/kinds/command.rs`, `install/src/kinds/package.rs`, `<command>/src/factory/mod.rs`

**Brief:**

A released factory upgrades at its owner's command and at no other time,
to a release a signed statement names (the spec's "The upgrade" and "The
command and the release in use"). `weforge upgrade` is that command. It
does three things the definition's own upgrade cannot: it decides what is
accepted, by the statement; it fetches as administrator, so that the
factory's account needs no standing with Nix; and it keeps the receipt and
the person's command in step with what the factory actually switched to.
The switch itself is the definition's `weforge-upgrade`, unchanged, with
its check in a scratch copy of each city, its wait for a moment with no
build in flight, and its rollback.

The difficulty is that the profile is the factory's to move. The
definition's upgrade may switch at once or record that it waits and let the
Mayor finish later, inside the factory; and on a new key a worker can move
the profile too, since it is in the account's home. So the administrator's
side reads where the profile points as a fact, runs nothing through it, and
follows it in one direction only: to the one release the receipt names as
pending, which is never named so before its whole closure has been checked
against a signed statement (Decisions, The line form, the receipt and the
statement).

`src/upgrade.rs` is written as one reconciliation that every run begins
with, so that a run cut anywhere is finished by the next and nothing is
ever taken on the profile's word alone:

```rust
pub enum Standing { InUse, Pending, Listed(Version), Elsewhere(String) }
/// Where the factory's profile points, read as the account or the person, as data.
pub fn standing(machine: &mut dyn Machine, receipt: &Receipt) -> Result<Standing, String>;

/// What the receipt says is still owed: a release not yet `made`, a release
/// pending, a command behind the release in use. Reads the receipt alone.
pub fn owed(receipt: &Receipt) -> Vec<Owed>;

pub fn reconcile(machine: &mut dyn Machine, receipt: &mut Receipt) -> Result<Outcome, Stop>;
pub fn upgrade(machine: &mut dyn Machine, receipt: &mut Receipt, version: &Version, source: &Source) -> Result<Outcome, Stop>;
pub fn rollback(machine: &mut dyn Machine, receipt: &mut Receipt) -> Result<Outcome, Stop>;
```

`standing` runs `readlink -f <profile>` as the factory's account, or as
the person on their own identity, and compares the text with the store
paths of the receipt's releases. It runs nothing found there.

**A stopped factory is not upgraded.** The definition's upgrade works
inside the factory: it needs the account's manager, and it restarts the
supervisor. On a factory the person stopped, starting either would
break the stop's promise that nothing of the factory's runs until
`start`. So `upgrade`, `upgrade --rollback` and `upgrade --reconcile`
first read whether the factory is stopped (`stop::stopped(machine,
receipt)`: on a new key no `/var/lib/systemd/linger/<account>`; on the
person's own identity the factory's unit not enabled), and where it is,
change nothing and say in one sentence that the factory is stopped and
that `weforge start` comes first. What a cut run still owes is paid by
the first upgrade after the start.

`reconcile`, in order, each step doing nothing where nothing is owed:

1. **A release that is `intended`** is a fetch that was cut. It is removed:
   its root, the packages listed for it that nothing else uses, its entry
   marked `removed`. It was never `made`, so it was never pending, and the
   profile is never followed to it, wherever a worker points the profile
   meanwhile. `upgrade` fetches it afresh.
2. **A release pending**, which by the receipt's rule is `made`, its whole
   closure checked and rooted. Where the profile is at it: it becomes the
   release in use, the one it replaces becomes `previous`, `pending` and
   `pending_how` are cleared, and the receipt is saved. Where the profile
   is not at it: the move it waits for is asked for again, which the
   definition allows at any time: `<release in use>/bin/weforge-upgrade
   <the pending release's store path>` where it was pending by `upgrade`,
   and `<release in use>/bin/weforge-upgrade --rollback` where by
   `rollback`, as the factory's account or the person, with the account's
   environment as the crossing sets it and its output passed through; then
   the standing is read once more and taken up where it is now there.
   Otherwise the release stays pending, and the outcome is `Waits`, with
   the definition's own line.
3. **The command behind the release in use**: where the `command` thing's
   `release` is not `in_use`, the command is replaced where it sits with
   `<release in use>/libexec/weforge` (the `command` kind's act: as the
   administrator for `/usr/local/bin/weforge`, as the person for a file in
   their home, written beside it and renamed over), its bytes compared
   with the store's copy, and only then is its `release` set. So a cut
   between naming a release in use and replacing the command leaves a debt
   the receipt shows, and the next run pays it.
4. **Releases that are neither in use, previous nor pending** are dropped
   as in step 1.

The profile anywhere but at the release in use or the pending one changes
nothing in any step: nothing is taken from there, and the outcome says
where it points.

`upgrade`: `reconcile` first; where a release is then still pending, stop
there with its outcome, since one move is authorized at a time. Then the
administrator fetches the statement for `version` for itself and verifies
it, with the release in use as the floor, so that what is installed is
what the person was shown; equal to the release in use it ends. It lists
the release as `intended`, with its root and the store paths the store
does not hold as `intended` packages, and saves. It fetches and checks
them as the install does: the `package` kind of Task 5.5 gains its `make`
here, the script's fetch of Task 6.4 written again in the library by the
same recipe (What the trials settled, The fetch by the statement) and held
to the same cases by the fixtures of Task 6.1. A fetch or a check that
fails removes what this run fetched, as step 1 does, and leaves everything
else untouched. Only when every path is checked and the root is registered
is the release marked `made`, and only then, in the same save, is it named
`pending` with `pending_how = "upgrade"`. Then `reconcile` again, whose
step 2 asks the definition for the switch and takes it up or reports that
it waits, in which case the person is told that the Mayor finishes the
switch inside the factory and that `weforge upgrade`, typed again, takes
it up.

`rollback`: `reconcile` first, and stop where a release is still pending.
The target is the receipt's `previous`; where there is none, say so. Name
it `pending` with `pending_how = "rollback"`, save, and `reconcile`: its
step 2 runs the definition's rollback and takes it up where the profile
is then at the target, or reports that it waits for a build in flight, as
the definition's rollback may. A rollback is the person's own act as
administrator, so the command takes the older release's copy with it
(step 3), which a worker's move of the profile never brings about.

`<command>/src/factory/upgrade.rs`. `weforge upgrade` first reads the
receipt, which needs no rights. Where `upgrade::owed` is not empty it runs
`sudo <installer> upgrade --reconcile` and reports its outcome; where
that leaves a release pending, it ends there. Otherwise it runs
`<installer> upgrade --look` as the caller, which fetches the pointer and
the newest statement (Task 6.1), verifies it, and prints the version, the
statement's date and the release in use; where they are equal it says so
and ends, having asked for no password, and where the newest is older it
refuses. Otherwise it runs `sudo <installer> upgrade --version <that
version>`, passing the releases address where the variable is set, since
`sudo` carries no variable across. `weforge upgrade --rollback` runs `sudo
<installer> upgrade --rollback`. Each of the three administrator's
subcommands takes the lock before it reads the receipt.

Tests in `install/tests/upgrade.rs`, against the stand-in, with a test
release served from files and a stand-in `weforge-upgrade` whose behavior
the test sets (switch, wait, fail) for an upgrade and for a rollback:
`an_upgrade_fetches_checks_and_switches_and_the_receipt_names_the_new_release`;
`the_command_is_replaced_with_the_new_release_s_copy` (at
`/usr/local/bin`, and in the person's home as the person);
`the_newest_equal_to_the_release_in_use_ends_with_nothing_fetched_and_no_password_asked`;
`an_older_statement_is_refused` (the floor is the release in use);
`the_administrator_installs_the_version_the_person_was_shown_and_no_other`
(the pointer moves between the look and the fetch: the fetch still takes
the version it was given, and a statement of another version is refused);
`a_release_is_pending_only_once_its_whole_closure_is_checked_and_rooted`;
`a_worker_who_points_the_profile_at_a_release_still_being_fetched_gains_nothing`
(for every cut point of the fetch: cut, point the profile at the intended
release's path, run again; that release is removed and fetched afresh, it
is never named in use, and the command is not replaced from it);
`an_upgrade_that_waits_leaves_the_release_pending_and_in_use_unchanged`;
`a_finished_switch_is_taken_up_by_the_next_run`;
`a_run_cut_after_pending_was_named_asks_for_the_switch_again` (not stuck);
`a_run_cut_between_naming_the_release_in_use_and_replacing_the_command_replaces_it_next_time`;
`a_profile_pointed_at_a_worker_s_program_is_followed_nowhere` (nothing of
that path is run, the receipt is unchanged, the command is not replaced);
`a_profile_pointed_at_an_older_listed_release_does_not_replace_the_command`;
`a_path_whose_hash_differs_is_removed_and_the_release_in_use_stays`;
`a_pending_release_keeps_its_root` (a collection of the store in the
stand-in leaves its paths);
`a_rollback_returns_to_the_previous_release_and_names_it_in_use`;
`a_rollback_that_waits_stays_pending_and_is_taken_up_when_it_is_finished`;
`a_rollback_with_no_previous_release_says_so`;
`a_second_move_is_refused_while_one_is_pending`;
`releases_that_are_neither_in_use_previous_nor_pending_are_dropped_with_their_roots`;
`a_package_another_root_uses_is_left_and_named`;
`an_upgrade_cut_at_every_point_is_finished_by_a_second_run`
(table-driven over the cut points, as Task 4.8, the world then equal to
that of an upgrade never cut);
`two_upgrades_at_once_do_not_both_run` (the lock);
`a_stopped_factory_is_not_upgraded_rolled_back_or_reconciled_and_stays_stopped`
(both forms: the world's snapshot is unchanged, no manager was started,
and the sentence names `weforge start`).

Verify: `cargo test -p weforge-install --test upgrade`, `cargo test -p <the
command's package>`, clippy, fmt.

Commit: `Upgrade the factory to a release a signed statement names, and follow its profile to that release alone`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write `standing`, `owed` and `reconcile`.**
- [ ] **Step 3: write the fetch, `upgrade`, `rollback` and the verb.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 7.6: `uninstall`

**Covers:** 6

**Files:**
- Create: `<command>/src/factory/uninstall.rs`, `<command>/tests/factory_uninstall.rs`
- Modify: `<command>/src/factory/mod.rs`, `<command>/src/cli.rs`, `<command>/README.md`

**Brief:**

`weforge uninstall` is the one command that removes the factory (the spec's
"The uninstall"). Everything it does is part 5's, in the installer program
and, for the last acts, in the command's own copy; this task is the verb
that starts it and the hidden verb that ends it.

`weforge uninstall [--yes]` finds the factory (Task 7.1; a receipt in any
state is accepted, since an uninstall finishes whatever was begun) and runs
`sudo <installer> uninstall [--yes]`. The installer program shows what it
will do and asks once at the terminal (Task 5.1's order), so the password
comes first and the question after, and nothing is removed before the
answer. With no terminal and no `--yes` it stops. Where the receipt names
no release in use, because an install was cut before the script handed
over, there is no installer program to run: the command says so and gives
the one line with `--uninstall`, which finishes from the receipt (Task
6.5).

`weforge finish-uninstall [--lock-fd <n>]`, hidden from the help, is what
the installer program runs from its copy of the command at
`/var/lib/weforge-factory/weforge`, as administrator, once nothing is left
that needs the store (Task 5.5). It keeps the lock it is handed by
number, and takes the lock itself where it is started without one, as
when a person finishes a cut uninstall. It calls the library's
`uninstall::finish`, which removes the packages, Nix, the kept copy of the
key, the placed command and, last, the receipt, the directory and the copy
itself, checks that nothing the receipt listed remains, and prints the
closing words. It refuses to run from any path but that one, as any uid but
0, and on a receipt whose state is not `uninstalling`. Where a person
types `weforge uninstall` and finds a receipt `uninstalling` with that copy
present, the command runs `sudo /var/lib/weforge-factory/weforge
finish-uninstall`, so an uninstall cut during its last acts is finished by
the same words.

Tests in `<command>/tests/factory_uninstall.rs`, with a stand-in `sudo`
and a stand-in installer program on a temporary root:
`uninstall_runs_the_release_in_use_s_installer_through_sudo`;
`yes_is_passed_through`;
`an_install_cut_before_its_hand_over_is_sent_to_the_one_line`;
`a_receipt_that_is_uninstalling_with_the_copy_present_runs_the_copy`;
`finish_uninstall_refuses_another_path_another_uid_and_another_state`;
`finish_uninstall_keeps_a_lock_it_is_handed_and_takes_one_where_it_is_not`;
`finish_uninstall_is_not_in_the_help`.

Verify: `cargo test -p <the command's package> --test factory_uninstall`, clippy, fmt.

Commit: `Remove the factory by one command, and finish its last acts from the command's own copy`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the verb and the hidden verb.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 8: weforge-method, the machine proof

Repository weforge-method, rig `weforge-method`, as part 3. Built by the
dispatched path: one convoy over Tasks 8.1 to 8.8 in that order, slung after
part 7's merge.
Every claim the site and the documents make about the install has to be
shown by a run (the spec's "The proof", Layer 2). The tests at a merge run
against a stand-in, and a stand-in shows nothing about `useradd` on Fedora
or `sudo` on Ubuntu. This part builds the proof that does: for each of the
four systems the release names, a clean machine as its distribution
publishes it, under QEMU inside the builder with no network at all, given a
release made for the test as files, and put through every scenario of the
spec's list. The proofs are named outputs of the flake and no part of `nix
flake check`: each takes hours and needs virtualization. This part's tasks
run them detached, under the city's lock for heavy work, and never at
publish's preflight. The rig the plan's trials used,
`/var/mnt/scratch/light-install/trial/` with its `RIG.md`, is the
prototype of the driver and may be read, not depended on. The part is done
when `nix build .#machine-proof-<system>` passes for the four systems from
the part's last commit.

**Requirements**

1. The proof boots a pinned, clean image of each system in the builder with
   no network, drives it over SSH, returns it to clean between scenarios,
   and takes and compares a record of the machine.
2. The proof gives the machine a release made for it, as files: the script
   and a statement signed with a test's key, Nix's installer, a cache of
   the factory built from the commit under test, and a second release for
   the upgrade.
3. On a new key from clean: install, the install's own checks, a scratch
   city that comes up and passes the doctor, a restart, the stop, the
   uninstall, and the record equal to the first; each refusal leaves the
   record unchanged; and the boundary holds.
4. On the person's own identity, and on a new key beside an identity of the
   person's own, every item of the spec's list holds, and what of the
   person's Radicle is compared is unchanged.
5. With Nix already there, beside a Gas City of the person's own, and where
   the person already has the command, the machine is as it was but for
   what the spec names.
6. The chain of trust refuses each case on the real machine, and an install
   and an uninstall killed after each act are finished by a second run.
7. The handover hands back every kind of thing checked and taken up, the key
   is the one the install made, and the upgrade, its wait and its rollback
   hold.
8. The four systems pass, each from the same scenarios, with each system's
   differences in one place.

#### Task 8.1: the pins, the driver and the record of a machine

**Covers:** 1

**Files:**
- Create: `nix/proof/pins.json`, `nix/proof/refresh-pins.sh`, `nix/proof/default.nix`, `nix/proof/driver.sh`, `nix/proof/seed/user-data.in`, `nix/proof/seed/meta-data`, `nix/proof/record.sh`, `nix/proof/compare.sh`, `nix/proof/tests/compare-test.sh`, `nix/proof/README.md`
- Modify: `flake.nix`

**Brief:**

The proof's machines are each distribution's own published cloud image, so
that "clean" means what the distribution ships (the spec's "Left to the
plan", the clean machines of layer 2).

**The pins.** `nix/proof/pins.json` holds, for `ubuntu`, `debian`, `fedora`
and `arch`: the release's name as the site will state it, the image's
address, its SHA-256 and its size. The four the plan's rig used, read from
each distribution's own server on 2026-12-05, are the starting values:

| System | Image | SHA-256 |
| --- | --- | --- |
| Ubuntu 26.04 LTS | `https://cloud-images.ubuntu.com/releases/resolute/release-20261129/ubuntu-26.04-server-cloudimg-amd64.img` | `28e6cfe70a195c262710462f8047639f7948b48adcb4a3f1417fe1a53850ab6d` |
| Debian 13 | `https://cdimage.debian.org/images/cloud/trixie/20261130-2678/debian-13-genericcloud-amd64-20261130-2678.qcow2` | `9f9426098bc304df13ad8e5009529264f99f2ea5a3c9f0fda9759f74d25ee5a0` |
| Fedora 45 | `https://dl.fedoraproject.org/pub/fedora/linux/releases/45/Cloud/x86_64/images/Fedora-Cloud-Base-Generic-45-1.4.x86_64.qcow2` | `50bdc5e70f6a24f540932d15411c1c6ae9fcfa40fb990d876d83c5cc823b2ad0` |
| Arch | `https://geo.mirror.pkgbuild.com/images/v20261201.633489/Arch-Linux-x86_64-cloudimg-20261201.633489.qcow2` | `5f4797b16fa8a3eb8a0fcb1bb14ba779e5f229122a23c605715ad43a4d57f361` |

Each is a fixed-output `fetchurl` in `nix/proof/default.nix`. Arch keeps
its dated images for some months only, so its pin fails first and a
refresh is routine: `refresh-pins.sh <system>` reads the distribution's
index for its newest image of the same release, fetches it, verifies it
against the distribution's published checksum and, where one is published,
its signature (the commands are in the rig's `RIG.md`, "Verification"),
and rewrites the system's entry. It is run by hand with the network, at a
release and whenever a pin has gone; it is never run by a build. The same
file pins what the later tasks hand the machine: the Nix project's
installer (What the trials settled gives the one the trials ran), and
each system's own Nix package with every package it needs that the clean
image lacks, each with its address and SHA-256. `refresh-pins.sh
<system> --nix` makes that list with the system's own tool in a machine of
the pinned image with its network on (`apt-get install --print-uris
nix-bin nix-setup-systemd`; `pacman -Sp nix`; `dnf download --resolve
--url nix`); the trials counted 20 packages on Ubuntu, 24 on Debian, 23
on Fedora and 28 on Arch.

**The driver.** `driver.sh`, POSIX `sh`, is the one program that touches
QEMU. `up <system> <dir>` makes a copy-on-write overlay over the pinned
image and a NoCloud seed, boots it with KVM, 2 processors and 3 GiB, the
guest's network restricted to one forwarded port (`-netdev
user,restrict=on,hostfwd=tcp:127.0.0.1:<port>-:22`), and waits until SSH
answers and cloud-init has finished. The seed makes the person, `tester`,
with a password, in the system's administrator group with that group's
default `sudo` rule and no rule of its own, and installs the driver's key
for `tester` and for `root`; the key is made for each build. `ssh`,
`ssh-as`, `tty` (a command under `expect` with a terminal, for the
password and the installer's question), `push`, `pull`, `reboot`,
`snapshot <tag>` and `restore <tag>` (the machine powered off, `qemu-img
snapshot`), `down`. Every scenario starts from the snapshot `clean`, taken
after the first boot.

**The record of a machine** (the spec's Layer 2, first item; library
record, the spec's 13). `record.sh` runs in the guest as root and prints:
every account and group (`getent passwd`, `getent group`, the shadow files'
names and lock states without their hashes); every file of the machine's persistent file systems with its type, owner,
group, mode, size and, for a regular file, its SHA-256, and for a link its
target, by one `find -xdev` from each mount point whose file system is of
a persistent type (`ext4`, `btrfs`, `xfs`, `vfat`; the list is in the
script, and a mounted type that is in neither it nor the list of virtual
types fails the record, so that nothing is skipped silently), leaving out
the temporary and the log directories; no file of a virtual file system is
read; every enabled unit,
system and for each account that has a manager; and whether `/nix` exists.
`compare.sh <before> <after> <allowed>` prints every difference that the
file `<allowed>` does not admit, and exits 1 where any is left. The
exclusions and the admitted differences are data, in
`nix/proof/allowed/<system>.txt`, one pattern to a line with a comment
giving its reason. What is excluded everywhere is what the spec names: the
temporary directories and the log directories. What is admitted after an
uninstall is the spec's seventh reading, the system's own records of what
happened and the backup copies its account tools keep, and the kept
directory; What the trials settled lists them for each system. Nothing is
added to a system's file without its reason beside it, since each line is
a hole in the claim "as it was".

`nix/proof/default.nix` exposes, for each system,
`packages.x86_64-linux.machine-proof-<system>-boots`: a derivation with
`requiredSystemFeatures = [ "kvm" ]` that boots the image, takes a record,
restarts, takes a second, and compares them with that system's file, so
that what a clean machine changes by itself is known before any scenario
runs. `compare-test.sh` tests `compare.sh` on small fixture records (a
changed mode, an added account, an admitted backup file, a link's changed
target) and and that a changed owner, mode and content on a persistent file system are
each caught; it runs in `nix flake check` as `checks.x86_64-linux.proof-compare`,
with `shellcheck` over the three scripts.

Verify: `nix build .#checks.x86_64-linux.proof-compare`; then, detached and
under the city's lock, `nix build .#machine-proof-<system>-boots` for each
of the four.

Commit: `Boot each system's clean image in the builder with no network, and record a machine so that two records can be compared`.

- [ ] **Step 1: write the comparison's test and the three scripts.**
- [ ] **Step 2: write the pins, the seed and the driver.**
- [ ] **Step 3: build the four boot proofs**; expected: each passes, and each system's admitted file holds only what a restart changes.
- [ ] **Step 4: commit.**

#### Task 8.2: the release made for the test

**Covers:** 2

**Files:**
- Create: `nix/proof/release.nix`, `nix/proof/tests/release-test.sh`
- Modify: `nix/proof/default.nix`, `flake.nix`

**Brief:**

The machine has no network, so the proof hands it everything a release
would serve, as files, and the script's variable for another releases
address points at them (the spec's "The script is generated" and Layer 2's
opening). The release is made from the commit under test and signed with a
key made for the build, so the proof never needs, and never holds, a real
signer.

`nix/proof/release.nix` builds, in order:

1. a signing key, made in a derivation of its own, with its allowed-signers
   file in the form of `factory/signers`;
2. the proof's factory: the flake's `factory` with `signers` that file and
   `proof = true`, so that the installer program and the command accept the
   test's statements and stop at a cut the proof names (Decisions, The
   code's shape);
3. a binary cache of that factory's whole closure, as files, signed with a
   cache key made for the build: load the closure's registration into a
   store of the derivation's own and `nix copy --to
   'file://<out>/cache?secret-key=<key>&compression=zstd'`;
4. the statement, by `weforge-install statement-from` (Task 6.1) from `nix
   path-info --json --recursive` of the factory, with the cache's address as
   the `file://` path it will have in the guest, the cache's public key,
   `2.26.3` as the oldest Nix accepted, and the pinned installer's
   version, address and SHA-256; signed with `ssh-keygen -Y sign -n
   weforge-factory`;
5. the script, generated with the same signers, the release's version and
   `proof = true`;
6. the layout a releases address has: `releases/weforge-factory/install.sh`,
   `latest`, `<version>/statement.toml` and `.sig`; beside it `cache/` and
   `installer/`;
7. a second release, one patch version higher, with its own statement and
   its paths added to the same cache, and a `latest` that the upgrade
   scenarios switch to it. The definition's upgrade compares revisions and
   does nothing where the target's equals the installed one, so the second
   factory is built with the version and the revision in its `release.toml`
   both overridden, the revision to a fixed value that differs, and with
   one file the scenarios can see, `share/weforge-factory/proof-second`;
8. the cases of the chain of trust, each a copy of the layout with one thing
   wrong, made here so that the scenarios only run them: a statement with a
   bad signature; one signed in the namespace `file`; one older than the
   script; a cache in which one path's contents differ from the statement's
   hash while the cache's own signature over them is good; a cache whose
   record of one path is the statement's while the contents it points at
   are others; a cache whose record of one path names a reference the
   statement does not list, with that path present in the cache and the
   record's references in sorted order under a good signature (the trial
   found that Nix refuses an unsorted record for its signature, which
   would hide the case); an installer whose bytes differ; and a script cut
   short at each of five points.

Expose `packages.x86_64-linux.proof-release`. `release-test.sh`, run as
`checks.x86_64-linux.proof-release-form` against a release made from a
small stand-in for the factory (one tiny path, so that the check is cheap):
the statement verifies with the installer program built with the test's
signers and is refused by one built with the repository's; every path of
the statement has its record in the cache; the second release is newer than
the first, names another revision and holds the file that marks it; and
each wrong case differs from the good layout in exactly the
thing it names.

Verify: `nix build .#checks.x86_64-linux.proof-release-form`; then,
detached and under the lock, `nix build .#proof-release`.

Commit: `Make a release for the proof: a script, signed statements, the installer and a cache, as files`.

- [ ] **Step 1: write the form's test**; expected: fail.
- [ ] **Step 2: write the release's derivations and the wrong cases.**
- [ ] **Step 3: build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.3: on a new key, from clean; the refusals; the boundary

**Covers:** 3

**Files:**
- Create: `nix/proof/lib.sh`, `nix/proof/scenarios/new-key-clean.sh`, `nix/proof/scenarios/refusals.sh`, `nix/proof/scenarios/boundary.sh`, `nix/proof/scenarios/scratch-city.sh`
- Modify: `nix/proof/default.nix`

**Brief:**

A scenario is a `sh` script the driver runs on the build's side, against
one machine restored to `clean`, using `lib.sh` for what every scenario
does: push the release, run the one line as `tester` with a terminal
(`curl -fsSL file://<release>/releases/weforge-factory/install.sh | sh`,
with the variable set, the password and the answers given by `expect`),
take a record, compare, and assert with a line of evidence for each
assertion (`ok: <what>` or `FAILED: <what>` with what was found). A
scenario's failure fails the build after every scenario of its group has
run, so one build shows every failure. Each group of scenarios is a
derivation of its own, `machine-proof-<system>-<group>`, so that one group
can be built again without the others; `machine-proof-<system>` depends on
them all and gathers their evidence into one file.

`scratch-city.sh` is shared: as the factory, by the definition's own steps
for making a city (`factory-definition`'s Decisions, "Making a city"), with
a stand-in command for every agent so that no harness starts, it makes a
city, registers it, waits until the supervisor has it up, and runs `gc
doctor`.

`new-key-clean.sh`, group `new-key` (the spec's first item): record; the
one line with no terminal and no `--yes` stops and changes nothing; then
the install, with a terminal, the answer given and the password typed
when the system asks, which must be after the answer and once. Two more
runs from clean, with `--yes` and no terminal: as the machine is, where
`sudo` needs a password that nothing can give, the one line stops with
its sentence and changes nothing; and on a machine to which the scenario
first gave `tester` a rule of `sudo`'s that asks for no password, as a
person's own machine may have, it installs, a machine with no Radicle
identity being asked nothing else, and no rule is written or changed by
the install. Then, in the first run: the closing words name the version,
the form, the identity and the commands; `weforge status` exits 0; the
scratch city comes up and passes the doctor, entered through `weforge run`;
restart the machine, and with nobody logged in the supervisor and the node
are up; `weforge stop`, and no program of the account's runs, its manager
included; restart, and none has started, a job scheduled for the account before
the stop among what did not start; `weforge stop` again, which succeeds
and changes nothing; `weforge start`, and the city is up again by
itself; `weforge uninstall`; record; the two records equal but
for what the system's file admits and the kept directory.

`refusals.sh`, group `refusals` (the spec's item "Each refusal"), each
from clean, each asserting the one sentence's facts, exit status and a
record equal to the first: an open home by its permissions, by its group
(a second account in the person's group, and one whose own group it is),
and by an access list (where the system has the tool, which the scenario
installs from pinned packages); an account named `weforge-factory` that no
install made; a Nix too old (a stand-in `nix-store` that prints an old
version, on a machine with a daemon's socket), one without a daemon, the
remains of one (an empty `/nix`), one that would trust the account, and
one whose daemon admits a group that is not `nix-users`; a
person who is no administrator; a person whose rule lets them act as the
administrator alone; a `sudo` told not to put a terminal between
(`Defaults !use_pty`); a second install; too little room (a small file system mounted over
`/nix`'s parent for the check to read); no terminal without `--yes`; and no
terminal without `--identity` where an identity is found.

`boundary.sh`, group `boundary` (the spec's item "The boundary, on a new
key"), on an installed machine: through `weforge run`, the person's home
cannot be entered; `sudo -n true` fails and the account is in no group
but its own (and `nix-users` where the system's Nix asks it);
`weforge status --all` exits 0, and then exits 1 and names the rule
after the scenario writes, in turn, a rule of `sudo`'s for the account
that asks for no password, one that asks for one, and one for a single
command, each also under `Defaults listpw=always`, which hides a rule
from the account's own listing; `nix store info` prints `Trusted: 0`, and
a build that needs trust is refused by Nix as for any account it does not
trust; the environment inside holds the terminal's
type and the language settings and nothing else of the person's, with a
marker variable, an agent's socket and a token set outside; a program left
running inside by `run` and by `shell`, which tries to write to the
terminal it had and to read from it, has neither after they end, shown by
what the person's terminal then holds; with `Defaults !use_pty` written
after the install, `weforge run` and `weforge shell` exit 97 with the
line's sentence and run nothing, `weforge status --all` reports it, and
`setsid weforge run`, which has no controlling terminal and the person's
terminal as its streams, is refused likewise with `use_pty` on;
with the account's profile pointed
at a program a worker made, and then at an older release the receipt
lists, `status`, `upgrade` and `uninstall` run nothing of the first (it
would write a marker) and the command is not replaced by the second's
copy.

Verify: detached and under the lock, `nix build
.#machine-proof-ubuntu-new-key .#machine-proof-ubuntu-refusals
.#machine-proof-ubuntu-boundary`; the other systems in Task 8.8.

Commit: `Prove an install on a new key from a clean machine, each refusal, and the boundary`.

- [ ] **Step 1: write `lib.sh` and the scratch city.**
- [ ] **Step 2: write the three scenarios.**
- [ ] **Step 3: build the three groups on Ubuntu**; expected: pass. A failure that is the product's is fixed in the product, with a test against the stand-in that would have caught it.
- [ ] **Step 4: commit.**

#### Task 8.4: on the person's own identity, and beside it

**Covers:** 4

**Files:**
- Create: `nix/proof/scenarios/own-identity.sh`, `nix/proof/scenarios/own-identity-refusals.sh`, `nix/proof/scenarios/beside-identity.sh`, `nix/proof/scenarios/radicle-compare.sh`
- Modify: `nix/proof/default.nix`

**Brief:**

The second form runs the factory as the person, on their own Radicle
identity and node, and the proof has to show both that it works and that
the install changed nothing of theirs (the spec's items "On the person's own
identity", "On a new key beside an identity of the person's own" and "What
of the person's Radicle is compared"). The person's Radicle is made for the
test with the factory's own Radicle tools, copied to the machine as files
before the install: a profile with a key, a node started as the person's
own user service with settings that dial nobody, a repository in it.

`radicle-compare.sh` is shared. A running node writes to its own databases
without anyone's act, so it is not compared byte for byte. Compared are:
the two key files and `config.json`, byte for byte; the node's identity
(`rad node status --only nid`); and every ref of every repository in its
storage, by `git for-each-ref`, as the person left them.

`own-identity.sh`, group `own-identity`, with a `~/.dolt` put there before
the install: the install asks which the factory runs on, names the
identity it found, offers no default (an empty answer asks again), and
takes the answer; no account is made and the person's lingering is as it
was; the scratch city comes up; the factory signs with the person's key,
once with a key that has no passphrase, and once with one that has, held
in an agent of the person's session and passed by `weforge start` (a
session of the scratch city runs `rad` to open an issue on the test
repository, and the issue is there, signed by the person's identity); with
the key locked, `weforge status` says the factory cannot sign and exits 1;
with a rule that lets `tester` take administrator's rights without a
password, the install names the rule and what it allows and goes on, and
with only a remembered password (a `sudo -v` just before) it does not say
so; with `Defaults listpw=always` and a rule that frees one command of
the password, which `sudo` lists only once it has the password, the
install shows the rule after the password and asks again before it
changes anything; `weforge stop` leaves the person's node running; after a restart the
factory is down until `tester` logs in; the upgrade, the rollback, and an
install and an uninstall cut short and finished (three cuts of each, the
full table being Task 8.6's on a new key) hold on this form; uninstall; the
`~/.dolt` is as it was, byte for byte; the record equals the first but for
the kept directory and what the node gained while the factory worked; and
the Radicle comparison holds across the install and across the uninstall.

`own-identity-refusals.sh`, same group: with a `~/.gc` put there first the
install on this form refuses and offers the new key, the record unchanged;
with the node stopped it goes on and the closing words say so; with a node
the factory's tools do not work with (a stand-in listening on the control
socket that answers a status request and garbles a settings request) it
undoes itself, the record unchanged.

`beside-identity.sh`, group `beside-identity`: the same profile and node,
the other answer; the factory's node and the person's both run, each on its
own port and socket; the Radicle comparison holds across install and
uninstall; uninstall; record.

Verify: detached and under the lock, `nix build
.#machine-proof-ubuntu-own-identity .#machine-proof-ubuntu-beside-identity`.

Commit: `Prove the install on the person's own identity, and on a new key beside it, with the person's Radicle unchanged`.

- [ ] **Step 1: write the comparison and the Radicle made for the test.**
- [ ] **Step 2: write the three scenarios.**
- [ ] **Step 3: build the two groups on Ubuntu**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.5: Nix already there, a Gas City of the person's own, and the command already there

**Covers:** 5

**Files:**
- Create: `nix/proof/scenarios/nix-present.sh`, `nix/proof/scenarios/beside-gas-city.sh`, `nix/proof/scenarios/command-present.sh`
- Modify: `nix/proof/default.nix`, `nix/proof/pins.json`

**Brief:**

Three things the install may find on a person's machine and must leave as
it found them (the spec's items "With Nix already there", "Beside a Gas
City of the person's own" and "Where the person already has the command").

`nix-present.sh`, group `nix-present`. Twice: with the system's own Nix
package, installed offline from the pinned package files, on the systems
where that package runs a daemon (Ubuntu and Debian as installed; Arch
once the scenario has started its socket, as a person would; not Fedora,
where the scenario asserts only that the one line refuses that Nix as one
without a daemon; What the trials settled), and with Nix as the Nix
project's installer leaves it, installed from the pinned installer before
the test's own record. In each: a path of the person's own is in the store
with a root, and Nix's settings are recorded; install; uninstall; that Nix,
its settings file byte for byte, and every path and root it held are as
they were, and no root of the factory's is left (`nix-store --gc
--print-roots` equals the first); the receipt named only the paths the
install added. Then: a package of the factory's that the person has come to
use (a root of the person's on one of the factory's paths, made after the
install) is left by the uninstall and named in its closing words. And on a
machine where the install put Nix there: a profile of the person's own
added afterwards; the uninstall leaves Nix, says what it found, and names
the Nix installer's own command that removes it.

`beside-gas-city.sh`, group `beside-gas-city`: the person's own Gas City,
from the release's own `gc` copied into the person's account as files,
with a city registered and its supervisor running on the usual port; the
install on a new key comes up beside it on a port of its own; `gc
supervisor status` in each account answers for its own supervisor; the
person's `~/.gc` and city are compared as files before the install, after
it and after the uninstall, apart from the logs and locks a running
supervisor writes, which the scenario names.

`command-present.sh`, group `command-present`: with the present `weforge`
installed first, by the layout its own release's installer leaves (the
command's file at `~/.local/bin/weforge`, from the commit before this
feature's verbs, built by the proof; and what it keeps in the person's
home), the install updates that file where it is and places no other; `hub
status` and `hub tools` answer as before; what the present command keeps
in the person's home is unchanged; after the uninstall the file is still
there, at the version the factory brought, its factory's verbs say that no
factory is installed, and the record equals the first but for that file.
With no `weforge` on the machine, the install places
`/usr/local/bin/weforge` and the uninstall removes it.

Verify: detached and under the lock, `nix build
.#machine-proof-ubuntu-nix-present .#machine-proof-ubuntu-beside-gas-city
.#machine-proof-ubuntu-command-present`.

Commit: `Prove that a Nix, a Gas City and a weforge command the install finds are left as they were`.

- [ ] **Step 1: pin each system's own Nix package and what it needs.**
- [ ] **Step 2: write the three scenarios.**
- [ ] **Step 3: build the three groups on Ubuntu**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.6: the chain of trust, and every cut

**Covers:** 6

**Files:**
- Create: `nix/proof/scenarios/trust.sh`, `nix/proof/scenarios/cut-install.sh`, `nix/proof/scenarios/cut-nix-installer.sh`, `nix/proof/scenarios/cut-uninstall.sh`
- Modify: `nix/proof/default.nix`

**Brief:**

Two claims that only a real machine can carry: that nothing unsigned ever
runs, and that a run killed at any point is finished by running it again
(the spec's items "The chain of trust" and "Cut short").

`trust.sh`, group `trust`, each case from clean against one of Task 8.2's
wrong layouts, each asserting the refusal's sentence and a record equal to
the first: a bad signature; another namespace; a statement older than the
script; on an installed machine, a statement older than the release in
use, at an upgrade; an installer whose hash differs, refused before it
runs (it would write a marker); a path whose contents differ from the
statement's hash though the cache signed them, refused before anything of
it runs, with every path this run fetched gone from the store afterwards;
a path whose record is the statement's and whose contents are others,
which Nix itself refuses; a path the cache says the factory refers to,
which the statement does not list, which never reaches the store
(`nix-store --query --hash` fails for it); after each of these the
administrator's copy of the cache is gone; and the script cut short at
each of five points, which does nothing.

`cut-install.sh`, group `cut-install`. The proof's builds kill themselves
at the cut whose number they are given (Decisions, The code's shape): the
script counts from the variable `WEFORGE_PROOF_CUT` and hands what is left
of the count to the program in `/var/lib/weforge-factory/cut`. So the
scenario needs no list of acts: for N from 1 upward, from clean, run the
one line with the count N and see it killed; run the one line again and see
the install finish, `weforge status` exit 0 and the scratch city come up;
and in a separate run from the same cut, run the one line with
`--uninstall` and compare the record with the first. It ends at the first N
at which the install finishes without being killed, and records how many
cuts there were. For the cuts after the key is made, the uninstall hands
the key back: the kept directory holds a key whose identity is the one the
receipt named.

`cut-nix-installer.sh`, same group: the Nix project's installer killed
during the one line, at each of six points the trial's table covers. A
watcher the scenario starts in the guest beforehand kills it (`pkill
-KILL -x nix-installer`) the moment the thing that marks the point
appears: `/nix/temp-install-dir`; the group `nixbld`; the account
`nixbld17`; `/etc/nix/nix.conf`; the link
`/etc/systemd/system/nix-daemon.socket`; and `/nix/receipt.json`. From
each: the one line run again finishes, with `/nix/nix-installer` there
and no `/etc/nix/nix-installer-tmp.*`; and, in a separate run from the
same cut, the one line with `--uninstall` leaves the record equal to the
first but for what the system's file admits. And the installer's own
undoing killed the same way during a `weforge uninstall`, at two points
(when the group `nixbld` is gone, and when `/etc/nix` is gone): `weforge
uninstall` again, or the one line with `--uninstall` where the command
is gone, finishes, and the record equals the first but for what the
system's file admits and the kept directory.

`cut-uninstall.sh`, group `cut-uninstall`: the same for the uninstall, the
count written to the file by the scenario before `weforge uninstall`, and
carried from the installer program to the command's copy in the same file.
For each cut: see it killed; `weforge
uninstall` again finishes, or, for the cuts after the command is gone, the
one line with `--uninstall`; the record equals the first but for the kept
directory; and there is exactly one kept directory, checked.

These groups are long: one install for each cut, twice. The driver
restores the snapshot between runs and the scenarios run in sequence in
one machine; give the derivations `meta.timeout` of twelve hours.

Verify: detached and under the lock, `nix build .#machine-proof-ubuntu-trust
.#machine-proof-ubuntu-cut-install .#machine-proof-ubuntu-cut-uninstall`.

Commit: `Prove that nothing unsigned runs, and that an install and an uninstall killed after any act are finished by running them again`.

- [ ] **Step 1: write the trust cases.**
- [ ] **Step 2: write the three cut scenarios.**
- [ ] **Step 3: build the three groups on Ubuntu**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 8.7: the handover, the key and the upgrade

**Covers:** 7

**Files:**
- Create: `nix/proof/scenarios/handover.sh`, `nix/proof/scenarios/key.sh`, `nix/proof/scenarios/upgrade.sh`
- Modify: `nix/proof/default.nix`

**Brief:**

What the person gets back, and what an upgrade does, on a real machine (the
spec's items "The handover", "The key" and "The upgrade").

`handover.sh`, group `handover`. On an installed machine, made through
`weforge run` as the factory's workers would: a city that holds records
and is itself a repository; a clone that holds a commit on no forge; a
worktree with changes uncommitted and files untracked; a repository with no
commit; a repository that only the node holds, with a patch on it; a hub of
the bridge's; a liaison's notebook. Planted beside them: a link in the city
that points outside the account's home, at a file the scenario made as
root; a named pipe; a hook and a setting in a repository, each of which
would write a marker; a user unit in the account, enabled, that would
write a marker when it starts; and, on a system whose image has `cron`
or `at`, a job of the account's for each, due every minute and in two
minutes, that would write a marker and a file into the handover's
directory. Uninstall, cut by the proof's count just after the stop; the
scenario waits three minutes, past both jobs' times, sees that no
program of the account's ran meanwhile, and runs the uninstall again to
its end. Then: every one of the things is
in the person's kept directory, the manifest checks, and each is taken up
from there as the page says: the bundle cloned and its commits read, the
working files unpacked with the uncommitted change and the untracked file
in them, the city's archive unpacked with its records, the hub's refs, the
notebook's text; a node started on the handed-back Radicle home, as
`tester`, has the identity the install's closing words gave and serves the
repository, and after the two cache commands of the page the patch is
listed; the link is in the archive as a link and the file it pointed at is
not; the pipe is named in the list of what was left; no marker exists,
the scheduled jobs' among them, and no schedule of the account's is left
on the machine;
nothing named `.git` and no repository's own directory is anywhere in the
kept directory outside the Radicle home's storage. With the handover made
to fail (the person's home made too small for it, on a file system the
scenario mounts), the uninstall stops, says what failed, and the account is
whole: `weforge start` brings the city up again. A second uninstall on the
same day, after a new install, makes a second kept directory and changes
nothing in the first.

`key.sh`, group `key`: the identity in the install's closing words is the
identity of the handed-back key; a repository of which it was a delegate
still lists it; with the account's copy of the key overwritten before the
uninstall, through `weforge run`, the key handed back is still the one the
install made, and the page says the two differed.

`upgrade.sh`, group `upgrade`: from the test's first release to its second,
`weforge upgrade` prints the statement's date, switches, and `weforge
--version`, the receipt and `status` name the second, and the profile
holds the second's marker file; `weforge upgrade --rollback` returns and
they name the first; a rollback that waits for a build in flight says so,
and `weforge upgrade` takes it up once it is finished inside the
factory; an upgrade that waits (a
stand-in build in flight in the scratch city, as the definition's seam
reads one) says so, and after the switch is finished inside the factory
(the build ended and the definition's upgrade run again through `weforge
run`), `weforge upgrade` takes it up; while it waits, `nix-collect-garbage`
as administrator leaves the pending release's paths; `weforge upgrade`
on a stopped factory changes nothing, starts nothing and names `weforge
start`; and an uninstall after an upgrade leaves the record equal to the
first.

Verify: detached and under the lock, `nix build
.#machine-proof-ubuntu-handover .#machine-proof-ubuntu-key
.#machine-proof-ubuntu-upgrade`.

Commit: `Prove the handover, the key handed back, and the upgrade with its wait and its rollback`.

- [ ] **Step 1: write the three scenarios.**
- [ ] **Step 2: build the three groups on Ubuntu**; expected: pass.
- [ ] **Step 3: commit.**

#### Task 8.8: the four systems

**Covers:** 8

**Files:**
- Create: `nix/proof/systems/ubuntu.sh`, `nix/proof/systems/debian.sh`, `nix/proof/systems/fedora.sh`, `nix/proof/systems/arch.sh`
- Modify: `nix/proof/default.nix`, `nix/proof/allowed/*.txt`, `nix/proof/README.md`, and whatever of the product a system shows wrong

**Brief:**

Tasks 8.3 to 8.7 were built on Ubuntu. This task runs every group on
Debian, Fedora and Arch, and puts what differs between systems in one
place for each, `nix/proof/systems/<system>.sh`, which `lib.sh` reads:
the administrator's group, the prompt `sudo` prints (Ubuntu's is another
program with another prompt), the packages a scenario needs that the image
lacks, the system's own Nix package where it has one, and where its
access control differs (Fedora's is enforcing, and every Fedora group also
asserts that the audit log holds no denial for the factory's account). No
scenario holds a system's name outside those files. A difference that is
the product's is fixed in the product, with a test against the stand-in
that would have caught it, and named in the commit.

Each group on each system is built detached, under the city's lock, one at
a time, its log kept under `/var/mnt/scratch/light-install/proof/`.
`nix/proof/README.md` then says, for the Mayor and for the release, how to
run one system's proof, how long each group took on the build's machine,
how the pins are refreshed, and what a failure's evidence looks like.

Verify: `nix build .#machine-proof-ubuntu .#machine-proof-debian
.#machine-proof-fedora .#machine-proof-arch`, each detached and under the
lock; each passes, and its evidence file lists every assertion of every
group as `ok`.

Commit: `Run the whole proof on Ubuntu, Debian, Fedora and Arch, with each system's differences in one place`.

- [ ] **Step 1: write the four systems' files and run each group on Debian, Fedora and Arch.**
- [ ] **Step 2: fix what a system shows wrong, in the product or in the proof, each with its reason.**
- [ ] **Step 3: build the four whole proofs**; expected: pass.
- [ ] **Step 4: write the README and commit.**

### Part 9: weforge-method, the runs, the documents and the roadmap

Repository weforge-method, rig `weforge-method`, as part 3. Worked by a
hand the Mayor charges, since two of its tasks wait on a person or on a
day's time and none of it is a build: Tasks 9.1 to 9.4 in that order, after
part 8's merge and after `factory-definition`'s part 6, whose README steps
and delivery document this part rewrites. A document may
claim only what a run has shown (the spec's "The proof" and "Completion").
So this part makes the runs first and writes the documents from what they
showed. The two runs that need a login come first, since the second of
them puts its figure into the install's closing words; the machine proof
then runs from the commit that holds that last change. The part is done when the evidence of
the two layers is in the repository, the liaison has the idle factory's
figure, and the README and the delivery document describe the install, the
uninstall and the upgrade as the runs showed them.

**Requirements**

1. A city with a Mayor and nothing in flight is left for a full day, what it
   spent is read from the provider's own meter, and the figure is in the
   evidence, in the install's closing words, and with the liaison before
   any claim about it is called shown.
2. On a machine of a system on the release's list, a factory that this
   installer installed runs a city whose Mayor answers, and the run is
   recorded.
3. Layer 2's proof passes on each of the four systems from the commit on
   `main` after which nothing of the program changes, and its evidence is
   in the repository.
4. The README, the delivery document and the roadmap describe the install,
   the uninstall and the upgrade as the runs showed them, and claim no
   system the runs did not cover.

#### Task 9.1: what an idle factory spends

**Covers:** 1

**Files:**
- Create: `docs/evidence/light-install/idle-day.md`
- Modify: `install/src/words.rs` and `install/tests/words.rs` (the figure in the closing words)

**Brief:**

On a new key the factory runs from boot, and the liaison's reading that
allows it rests on the person never being surprised by what the factory
spends while they are not looking (the spec's "Answered from silence", 4,
and Layer 3, second run). So the figure is measured before anything states
it.

What an idle city spends depends on its periodic checks and not on the
road the factory came by, so a scratch city of the definition on WeForge's
own machine serves: a city made from the template, under a Gas City home
and a supervisor's port of its own, with a real Mayor on one provider and
nothing in flight.

The spec asks for the provider's own meter, and nothing else serves: a
harness's own count of its sessions is not what the provider charges. So
the measurement needs a day in which nothing else draws on the provider
account the city's Mayor uses. Ask the Mayor for such a window, or for an
account that has one, before starting; where the city cannot give one,
this task waits and says so, and no figure from another source is written
anywhere. In the window: read the provider's meter for the account, leave
the city for 24 hours, and read it again. `idle-day.md` holds the city's
settings, the checks that ran and how often, the two readings with where
and when each was read, and the figure as tokens and as a share of the
subscription's window.

Send the figure to the Mayor in one mail for the liaison, whatever it is,
before the closing words or any document state it. A figure the liaison
finds material returns the reading to the liaison and is not settled here:
this task then waits on the Mayor's word. Once the figure stands, write it
into the install's closing words (Task 4.7 left the sentence without a
number, saying only that an idle factory keeps a few periodic checks
running) and into its test. This is the feature's last change to the
program, so it comes before the machine proof's final runs (Task 9.3).

Verify: `cargo test -p weforge-install --test words`; `idle-day.md` names
both readings and where each was read.

Commit: `Record what an idle factory spends in a day, and say it in the install's closing words`.

- [ ] **Step 1: ask the Mayor for the window; start the city and take the first reading.**
- [ ] **Step 2: after 24 hours, take the second, and write the evidence.**
- [ ] **Step 3: mail the Mayor the figure for the liaison, and wait for its word.**
- [ ] **Step 4: write the figure into the closing words and its test, and commit.**

#### Task 9.2: a Mayor answers on an installed factory

**Covers:** 2

**Files:**
- Create: `docs/evidence/light-install/first-city.md`

**Brief:**

Layer 2 shows that an installed factory runs a city with stand-in agents.
It cannot show a real agent answering, since no clean machine holds a
harness login. This run shows it once: on a machine of a system on the
release's list, on a factory this installer installed, a city's Mayor
answers (the spec's Layer 3, first run). A city on a factory that came by
another road would show nothing of the install.

The machine is one of the plan's rig, at
`/var/mnt/scratch/light-install/trial/` (its `RIG.md` says how to start
one), Ubuntu, started with its network on and under the city's lock,
installed from the proof's release served as files, on a new key. The
login is the one thing a hand cannot supply: a harness is logged in inside
the factory's account, through `weforge shell`, by a person who holds the
subscription. Ask for it through the Mayor before starting the machine, in
one mail that says what is needed (a login of one harness, made once, in a
machine that is destroyed afterwards), and wait; where the operator decides
that no login may enter such a machine, the Mayor's answer is recorded on
this task and the run is made the way that answer gives.

With the login made: make a city from the template by the definition's
steps, in the factory, start it, and send the Mayor one message, with
`gc`'s own command for nudging a session, run through `weforge run`; record
the Mayor's answer, the factory's version, the form, the system, `weforge
status`, and the supervisor's log for the city's start. Then `weforge
uninstall`, and confirm that the kept directory holds no file of the
harness's login (the contract does not mark it as kept). Destroy the
machine. `first-city.md` holds the record, with no token and no account
name of the subscription in it.

Verify: `first-city.md` names the commit installed, and its recorded
`weforge status` output ends with exit status 0.

Commit: `Record a Mayor answering on a factory the installer installed`.

- [ ] **Step 1: ask the Mayor for the login, and wait.**
- [ ] **Step 2: install, log in, make the city, record the answer.**
- [ ] **Step 3: uninstall, destroy the machine, write the evidence, commit.**

#### Task 9.3: layer 2's runs, from `main`

**Covers:** 3

**Files:**
- Create: `docs/evidence/light-install/machine-proof.md`, `docs/evidence/light-install/<system>.txt` for the four systems

**Brief:**

Build `machine-proof-ubuntu`, `-debian`, `-fedora` and `-arch` from the
commit at the head of `main`, each detached, under the city's lock, one at
a time (`nix/proof/README.md` says how). A pin that has gone is refreshed
by `nix/proof/refresh-pins.sh` in a commit of its own first, and the runs
are then made from that commit. Copy each proof's evidence file into
`docs/evidence/light-install/<system>.txt`, and write `machine-proof.md`:
the commit, the date, each system's image by name and SHA-256, the
kernel, systemd and `sudo` each ran, how long each took, and for each item
of the spec's Layer 2 the group that shows it. A failure is not recorded
as evidence: it goes to the Mayor in one mail with the group and the
failing line, and this task waits for the fix on `main` and runs again.
The list of systems this file names is the list the documents and the site
may state.

These are the feature's final runs: Tasks 9.1 and 9.2 come before them so
that nothing of the program changes afterwards. What was proven is what
the release ships, so `machine-proof.md` also names the store paths of
the two things a release is made of, built from that commit: `nix build
.#factory .#install-script --print-out-paths`. Should a later commit
before the feature closes build either to another path, whatever it
changed (the installer program, the command, the definition, a pin of
the flake's), the four are run again from it and this evidence replaced.

Verify: each evidence file's every line begins `ok:`; the commit named
in `machine-proof.md` is an ancestor of `main`'s head; and the two store
paths it names are what `main`'s head builds. Where a later commit of
documents alone has moved a path, because the factory ships a document,
the two outputs are compared with the proven ones file by file (`diff
-r`), and the evidence stands only where nothing but documents differs.

Commit: `Record the machine proof's runs on the four systems`.

- [ ] **Step 1: build the four proofs from `main`.**
- [ ] **Step 2: write the evidence.**
- [ ] **Step 3: commit.**

#### Task 9.4: the README, the delivery document and the roadmap

**Covers:** 4

**Files:**
- Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `nix/proof/README.md` (a link from the README)

**Brief:**

`factory-definition` wrote, in the README, the steps by which a person
installs the factory by hand: build the definition with Nix, set a profile,
link a unit, set identities. For an adopter those steps are now one line
and one command, and the README says so in their place (the spec's
"Parts" and "Completion"). Write for a person who has never seen the
factory and is deciding whether to run one line as administrator on their
own machine; the documentation skill governs the writing.

The README's account of installing gives, in this order: what the install
is for and what it asks of the machine (the prerequisites as the script
checks them: x86-64 Linux with systemd, an administrator through `sudo`,
room on the disk, a network connection; for a new key a home closed to
other accounts; for one's own identity no Gas City of one's own); the four
systems the proof ran on, by the names in `docs/evidence/light-install/machine-proof.md`,
and what happens on another system; the two forms, each with what its
workers can reach, in the words of the spec's "Beside the choice"; what the
install leaves on the machine and what it does not touch; what the
separation on a new key does not cover, the spec's list whole; the
commands `weforge start`, `stop`, `status`, `run`, `shell`, `upgrade` and
`uninstall`, each with what it does; what the uninstall hands back and
what remains on the machine afterwards; and the one line itself only as
the release publishes it, with the plain statement that no release exists
until the release's feature makes one. The steps by hand stay, moved under
a heading for a person who builds the definition themselves or runs NixOS,
with the machine module.

`docs/delivery.md` gains how the installer reaches a person: the script and
a release's statement are published on the seed by weforge-infra's
procedure, the factory itself is in the release's cache, and both are the
release's feature's to make; and how this feature is proven, the two
layers, with the commands. `docs/roadmap.md` moves the light install from
direction to capability, in its own form, and names what still stands
between it and a person: the first run, the release, the site's page.

Every claim of the three documents is one of: a line of the machine
proof's evidence, the first city's record, the idle day's figure, or a
test at a merge. Before committing, list each claim with its evidence in
the commit's body. A claim with none is cut.

Verify: `cargo test --test links --test pack` (the documents' links and
the pack's files), and the list in the commit's body.

Commit: `Describe the light install, its uninstall and its upgrade as the runs showed them`.

- [ ] **Step 1: write the README's account, the delivery document's and the roadmap's.**
- [ ] **Step 2: list every claim with its evidence, and cut what has none.**
- [ ] **Step 3: run the tests and commit.**

## What this plan asks of `one-command`

The feature `one-command` moves the `weforge` command into this repository
before this feature's build (the spec's seam 8). Its design has not begun,
so this plan fixes nothing of it and names what parts 3 and 7 build on, for
that feature's handover to inherit:

- the command's crate is in this repository, in one Cargo workspace with the
  pack's crate, so that it can depend on `install/` by path;
- the Hub's verbs are under `hub`, the present top-level `remove` and `init`
  answer by a line that names the new verb, and the top-level `status` says
  where the Hub's went, as the spec's reading 17 gives them. This feature
  replaces that `status` with the factory's and adds the other six verbs;
- the command still builds as one self-contained file for x86-64 Linux.
  This feature builds that file in the flake (Task 3.4) and uses that
  feature's output where it already has one;
- its tests of the Hub's verbs can be run by name, since Task 7.1 runs them
  to show that the Hub's verbs answer as before;
- on macOS the factory's verbs say that the factory is a Linux release;
  Task 7.1 writes that line in the frame every verb shares.

The research for this plan found that the command's crate does not build
outside the Hub's workspace today: it needs three of the Hub's crates and a
build script that reads the workspace's root. How the move meets that is
that feature's.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1, weforge-commons | this plan merged |
| 2, weforge-infra | this plan merged |
| 3, weforge-method | this plan merged; `factory-definition`'s part 5 merged; `one-command`'s build merged |
| 4 to 8, weforge-method | the part before it, each in turn |
| 9, weforge-method | part 8 merged; `factory-definition`'s part 6 merged |
| The deploy | parts 2 and 6 merged |

The edges to add in the store are the build's: on `factory-definition`'s
part 5, and, for part 9 alone, on its part 6. The edge on `one-command` is
placed.

## What each part needs before the sling

| Part | On the rig's `main` before the sling |
| --- | --- |
| 1 | this plan and the spec |
| 2 | nothing of this feature's; the briefs carry what they need |
| 3 | `factory-definition`'s part 5; `one-command`'s build |
| 4 to 8 | the part before it |

Each rig part's beads and build inputs are made from this plan by `gc
weforge-method derive <plan> --part <n>`, which also prints the variables
the Mayor slings with.

**The names to settle before part 3 is slung.** The briefs of parts 3 and
7 write the command's crate as `<command>/` and its package as `<the
command's package>`, and the briefs of part 3 name files of
`factory-definition`'s part 5 as that plan names them
(`factory/manifest.toml`, `factory/weforge-supervisor.in`,
`nix/factory.nix`, `nix/checks/account.nix`, `tests/factory.rs`). Before
the Mayor derives part 3's beads, a hand reads `main` as those two features
left it and amends this plan in one patch: the command's real path and
package name in place of the two markers; any of the five files that was
named otherwise; whether `one-command` already gave the flake a static
build of the command (Task 3.4); and the tests of the Hub's verbs that Task
7.1 runs. The amendment changes names and nothing of the design. Where
either feature left something this plan's design cannot build on, the hand
takes it to the Mayor instead.

## The deploy

The feature's deploy is weforge-infra's, and the Mayor's to file and run,
as that repository's guide has a deploy: after part 2's merge, the seed's
guest is deployed with the path, the record's rules and the publisher,
which restarts the seed. Then, after part 6's merge, one candidate is
recorded and published by the procedure Task 2.3 wrote: the version is the
factory's `Cargo.toml` version with `-rc.1`, unless the release's feature
has by then named its first candidate, in which case the Mayor takes the
number from it; its one file is the script, built from weforge-method's
`main` by `nix build .#install-script`, with its SHA-256 in the record. A
candidate holds no statement, needs no signer, and moves neither the
pointer nor the unversioned script. The deploy is done when
`https://weforge.build/releases/weforge-factory/<version>/install.sh`,
fetched from the public address, is byte for byte the recorded file, and
`https://weforge.build/releases/weforge-factory/absent` answers 404. That
is the spec's Completion line for the seed; the first install from that
address is the release's, since no release exists before it.

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| on every system of the release's list, layer 2's runs pass from the commit that merges, and their evidence is published | Task 8.8 builds the four proofs; Task 9.3 runs them from `main`, after the program's last change, and commits their evidence |
| layer 3's two runs are made and recorded, and the liaison has the figure | Tasks 9.1 and 9.2; the figure reaches the liaison by the Mayor before any text states it |
| the seed's guest serves `/releases/weforge-factory/`, shown by a file published there by weforge-infra's procedure and fetched from the public address | part 2 and the deploy |
| the README and the delivery document describe the install, the uninstall and the upgrade as the runs showed them, and claim no system the runs did not cover | Task 9.4, each claim listed with its evidence |
| the two records are written, and each reading in the weforge-commons record is either confirmed by the operator or still marked as a reading | Task 1.1 and Task 4.9 |

## Left to the builder

Within the spec and the Decisions above:

- The wording of everything the person reads, given what each message must
  say (the spec's "What the person is told"), and the layout of `status`'s
  report.
- The library's internals below the interfaces the briefs give, and the
  stand-in's model beyond what the tests name.
- How the static build and the proof's cache are made in Nix, given what
  each must be and the checks that hold it.
- The fixtures' exact contents, given the cases.

## Left to the Mayor

- **The two edges of the build**, on `factory-definition`'s part 5 and, for
  part 9, its part 6; and the amendment of names before part 3's sling
  (What each part needs before the sling).
- **Two facts for `factory-definition`, found by this plan's trial of Gas
  City and outside this plan.** With the unit as that plan has it, a
  supervisor whose port is held exits with 1 and not 3, so
  `RestartPreventExitStatus=3` stops nothing and the unit retries every
  five seconds. And a `gc` in an account with no `supervisor.toml` answers
  from another account's supervisor on the usual port. This feature plans
  around both; whether the unit should change is that feature's.
- **The login for layer 3's first run** (Task 9.2): a harness login made by
  a person in a machine that is destroyed afterwards, which is the
  operator's act or the operator's decision.
- **A day for the idle measurement** (Task 9.1): a window in which nothing
  else draws on the provider account the measured city's Mayor uses, since
  the figure is read from the provider's own meter and from nothing else.
- **The idle factory's figure** (Task 9.1) goes to the liaison, whatever it
  is, before anything states it; a figure the liaison finds material
  returns the liaison's fourth reading to the liaison.
- **The deploy**, above, with the candidate's number.
- **The machine proofs after the build**: the Mayor runs the four when the
  build ends, and the release runs them as a gate of every release; each is
  a heavy job of hours.
- **The record numbers** in weforge-commons and in weforge-method's series,
  where another feature takes the next free one first.
- **For the first run's, the release's and the site's follow-up's
  handovers**, what this plan fixed that they build on: the receipt's keys
  (`key_identity`, the `supervisor-port` and `node-port` things); the
  statement's form and `weforge-install statement-from`; the signers' file
  `factory/signers` and that it is empty; the releases address's layout;
  the variable `WEFORGE_FACTORY_RELEASES`; and that the closing words name
  no next step until the first run exists.
- **Four places where the plan read the spec, for the liaison to confirm
  or correct**; each is marked as the plan's reading where it stands,
  and none changes what the spec decides:
  1. *When the password is asked for.* The spec's first step lists "the
     person can act as administrator through `sudo`" among the checks
     made before anything is fetched or asked, and its fifth step asks
     for administrator rights once. `sudo` cannot say whether a person
     is an administrator without their password. The plan asks for it
     once, after the consent, and makes those checks then, still before
     anything changes (What the trials settled, The checks of `sudo`).
  2. *What a system keeps on Fedora.* After Nix is installed and
     removed there, the compiled form of SELinux's policy has been
     rebuilt by the system's own tool and differs in its bytes, while
     the policy's sources are as they were. The plan counts those three
     files among the system's own records of the seventh reading, and
     the closing words name them.
  3. *The one group the account may join.* The spec has the account
     join the group the daemon admits. The plan joins `nix-users` and no
     group of another name, whose other rights it cannot know, and
     stops there with one sentence.
  4. *Store paths with no root.* The spec leaves Nix where the person
     has a profile or a root in it. Paths with no root go with Nix,
     since on a new key every worker's build leaves such paths; the
     uninstall counts them and says so before its one question.
- **A finding of the trials, for the definition or the first run**: on a
  machine whose Nix is the Nix project's installer's or a distribution's
  own, flakes are off but on Fedora's, and on Ubuntu's, Debian's and
  Arch's own Nix the new command line is off as well. A worker's `nix flake check` therefore
  fails in an installed factory until the two features are named. The
  trial showed that an account Nix does not trust may turn them on for
  itself: a `nix.conf` of the account's own took effect on three
  versions. Whether the definition's starter sets them for every machine
  or the first run's city does is not this feature's, and this plan
  writes no such file.
- **The plan's rig**, `/var/mnt/scratch/light-install/trial/`, and the
  trials' records beside it are scratch. Task 9.2 uses the rig, and part
  8's builder may read it as the driver's prototype, so they are kept
  until part 9 ends.
- **A finding this feature does not meet**: that a factory installed
  elsewhere gets Dolt's default log level. The setting is each city's
  store's, and the install makes no city, so it is the city template's or
  the first run's.
- **What the spec leaves to the Mayor** stands as the spec lists it.

## Library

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
