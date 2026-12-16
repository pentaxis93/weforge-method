# One command: implementation plan

Date: 2026-12-16. Status: planned by the planning hand, alone, from the spec
approved on 2026-12-16; reviewed three times by a model of another family,
whose findings are taken in (The review's round); each rig part passes
`gc weforge-method derive --dry-run`. Slug: `one-command`. Home: weforge-method, the
factory's repository (weforge-commons ADR 0024).

> **For agentic workers:** Parts 2, 4, 5 and 6 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries its brief, and the brief is
> read with this plan's Global Constraints and Decisions; nothing else of
> the plan is needed. Parts 1 and 3 are in the Hub's repository, which is
> not a rig, and are worked by a hand. The deploy is a chain of tasks
> labelled `deploy`, which the Mayor files and charges, with four acts that
> are the operator's. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the `weforge` command's source is in the factory's repository,
in one Cargo workspace with the pack's crate; the Hub's verbs answer under
`hub` exactly as they answer today, and each top-level word means one
thing; the Hub's 0.2.0 is released; and the moved command is released once
from its new home as the candidate `0.3.0-rc.1`, by the path every later
release takes, with no person's command broken at any moment of the move.

**Architecture:** the command's crate is copied from the Hub's repository at
the commit 0.2.0 is tagged on into `weforge/`, a member of a workspace
whose root stays the pack's crate. It takes the Hub's three libraries and
two test crates as Git dependencies on the Hub's repository at one pinned
commit, which a test holds to one commit across the manifest, the lock file
and the flake. The flake builds and tests it as a check of its own, and
lints it for macOS in the sandbox. The verbs move under a `hub` subcommand,
the old names are carried by one function that writes one line and then
runs the new verb, and the top-level `status` fails with a new code. The
release scripts and the version and tag checks come over from the Hub and
are pointed at the new home. The Hub then drops the command, runs the
command's two suites from a checkout of the factory's repository before it
releases, and keeps its tag check on a file of its own. weforge-infra
learns which repository each version's tag is in and accepts each
repository's delegates for its versions.

**Tech Stack:** Rust 1.98.1 (the factory's `rust-toolchain.toml`) in a
Cargo workspace, with Git dependencies on
`https://seed.weforge.build/zyT4ocmuv2yx1aT2B9CQVwtVoFzr.git`; `clap` 4 for
the verbs; Nix flakes with nixpkgs 26.05 and rust-overlay, whose
`importCargoLock` fetches a Git dependency by one hash per commit; POSIX
`sh` with `shellcheck` for the release scripts; Podman, `cargo zigbuild`
and the macOS 11.3 SDK for the four archives; `ssh-keygen -Y` signatures in
the namespace `file`; Radicle 1.10.3 and `rad-artifact` 0.20.0 for tags,
identities and release records; weforge-infra's Nix checks and Rust tests
for the record and the publisher.

**Spec:** `docs/superpowers/specs/2026-12-16-one-command-design.md` (weforge-method), cited as "the spec".

## Global Constraints

Every brief includes these.

- **The repositories.** The Hub's repository is `weforge` on the forge,
  `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, checked out on Babbie at
  `~/src/weforge`; its seed address is
  `https://seed.weforge.build/zyT4ocmuv2yx1aT2B9CQVwtVoFzr.git`, written
  `<hub>` below. The factory's repository is weforge-method,
  `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, whose one delegate is
  `did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`, the build
  host's key and one of the Hub's three. weforge-infra is
  `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`.
- **The pin** is the commit the Hub's tag `releases/0.2.0` points at,
  written `<pin>`: `git ls-remote <hub> 'refs/tags/releases/0.2.0^{}'`
  prints it once the tag is canonical. Should 0.2.0's qualification fail
  and the Hub cut a later version instead, the pin is that version's tag's
  commit, and every brief reads "0.2.0" as that version.
- **Building and checking.** On Babbie `cargo` is the compute-pool client;
  set `CARGO_TARGET_DIR=/var/mnt/scratch/one-command/target`. Wrap every
  `nix build` and `nix flake check` in `flock
  /var/mnt/scratch/heavy-run.lock` with no timeout, one Nix command at a
  time, `free -m` first. A tool call ends after ten minutes, so a Nix
  command that may take longer is started detached (`setsid -f nohup flock
  /var/mnt/scratch/heavy-run.lock <command> </dev/null
  >/var/mnt/scratch/one-command/<task>.log 2>&1`) and read from the log's
  end. weforge-method's `Checks:` line is `nix flake check` until Task 2.3
  and then `nix flake check`, then `cargo xtask check-versions`.
- **The command's suites.** Inside weforge-method, `cargo test -p weforge`
  is the everyday suite; the native suites stay `#[ignore]` and are run by
  name with Radicle's tools before a release. A test never reaches an
  operator's home or profile: temporary and explicit profiles only, as the
  Hub's contributors' guide states.
- **Podman** runs on Babbie itself. The Hub's guide says to set
  `PODMAN='ssh babbie-host podman'`; that name does not resolve on Babbie
  (2026-12-16), so leave `PODMAN` unset. Babbie has no ARM64 emulation
  (`/proc/sys/fs/binfmt_misc` is not mounted, 2026-12-16): a run checks
  with `podman run --rm --arch arm64 docker.io/library/alpine:3.22 uname
  -m` and says in its evidence whether ARM64 ran.
- **Nothing is left behind.** Every run that installs or runs a built
  command runs it in a container made for that run, with a home inside it,
  removed when the run ends; no run executes the command in Babbie's own
  account. Every repository such a run adds is added with `--no-startup`
  and removed by the run with `remove --yes` (or `hub remove --yes`), and
  the run fails if the seed still reports it. Each such run takes **the
  host readings** at its start and its end: `systemctl --user
  list-unit-files --no-legend 'weforge-node-*'`, `ls -1
  ~/.config/systemd/user/ | grep '^weforge-node-'`, `pgrep -a
  radicle-node` and `ss -Hltn`; it fails if a `weforge-node-*` unit or a
  `radicle-node` process is present at the end that was not at the start,
  and its evidence carries both readings.
- **No key, passphrase or token appears** in any argument, fixture, log,
  commit, bead, mail, issue or report. A test's key is made by the test.
  The allowed-signers lines are public keys and may be copied.
- **Public text.** Every bead, mail, patch, issue, commit message and
  report names the feature by its slug, `one-command`, never by a store ID,
  and gives choices and technical reasons only. No attribution lines on
  any commit or patch. Commit subjects are one imperative sentence with no
  prefix, except in weforge-infra, whose instructions ask for `<area>:
  <imperative summary>`. No em-dashes. Words a person reads are plain American English
  (weforge-commons ADR 0037).
- **Records.** A record takes the next free number in its series at the
  build (`git fetch` and `rad sync --fetch` first). Historical records under
  `docs/adr/`, `docs/evidence/` and `docs/superpowers/` keep their words.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no single task's tests exercise by
themselves; each line's test is in the task named.

1. **One word, one meaning.** Each carried verb, given the same arguments
   as its verb under `hub`, writes the same standard output and exits the
   same, and its standard error differs by exactly one line, or by none for
   help and a usage failure (Task 2.4).
2. **The units people have.** A unit and a launchd agent written by 0.2.0
   are recognized as the command's own by the moved command (Task 2.5).
3. **One pin.** No dependency on the Hub's repository, in the manifest, the
   lock file or the flake's hash, can name a second commit (Task 2.2).
4. **What a person's script accepts.** The moved install script accepts a
   signature by the factory's delegate and refuses one by either of the
   Hub's other two delegates (Task 2.7); weforge-infra's publisher refuses a
   factory version signed by a key the factory's repository does not have
   as a delegate, and still accepts every Hub version (Task 4.1).
5. **The boundary from both sides.** The Hub's command runs the factory's
   contract and native suites against the Hub's own tree, and leaves the
   factory checkout's lock file byte for byte as it was (Task 3.2).
6. **Old tags still verify.** The Hub's tag check verifies a tag made
   before the move against the install script at that tag's commit, and a
   later tag against the Hub's own file (Task 3.1).

## Decisions this plan makes

The spec leaves these to the plan ("Left to the plan"). Each is taken here
and the briefs build on it.

### The workspace and the flake

- **The workspace.** The root `Cargo.toml` keeps the pack's package and
  gains `[workspace]` with `members = [".", "weforge", "xtask"]`,
  `default-members = ["."]` and `resolver = "3"`, and
  `[workspace.package]` with `version = "0.3.0-dev"`; the pack's package
  takes `version.workspace = true`. `default-members` keeps `cargo build`,
  `cargo test` and the flake's package on the pack alone, so the pack's
  package never holds `weforge`, and `cargo test --include-ignored` at the
  root never reaches the command's native suites.
- **The command's manifest** is its own: the Hub's workspace dependencies
  it uses are written out in `weforge/Cargo.toml` with the versions the
  Hub's `[workspace.dependencies]` gives them, and the Hub's workspace lint
  levels (`unsafe_code = "deny"`; clippy `pedantic` at `warn` with priority
  -1, `unwrap_used = "deny"`) are its own `[lints]`. The pack's crate is held
  to nothing new. Resolving the command adds packages to `Cargo.lock` and
  changes no version the pack already resolves.
- **The pin's form.** In `weforge/Cargo.toml`:
  `conventions = { package = "weforge-conventions", git = "<hub>", rev = "<pin>" }`,
  the same under `[build-dependencies]`, `registry-api` and `status-api`
  likewise, `test-fixture = { git = "<hub>", rev = "<pin>" }` under
  `[dev-dependencies]` and `registry-testing` likewise under the Linux
  target's dev-dependencies. No version requirement on any of them
  (the spec's "The tests across the boundary"). Five crates are taken
  directly; through `registry-testing` the lock file carries eight from the
  Hub's repository (`weforge-conventions`, `weforge-registry-api`,
  `weforge-status-api`, `test-fixture`, `registry-testing`, `registry`,
  `registry-core` and `seed-radicle`), all at the pin.
- **The Hub's crates in the flake's vendored sources.** nixpkgs'
  `importCargoLock` copies each Git crate's directory alone and writes its
  inherited workspace dependencies verbatim, so `registry-testing`'s and
  `registry`'s `path = "crates/…"` dependencies would name directories the
  vendored copy does not have. `nix/hub-vendor.nix` takes the
  `importCargoLock` output and, in each vendored Hub crate's `Cargo.toml`,
  replaces every dependency's `path` by `git = "<hub>", rev = "<pin>"`, in
  every dependency table, so that each such dependency names the same Git
  source the lock file records for it and that `importCargoLock`'s
  `.cargo/config.toml` already redirects to the vendored crates (a
  `version` alone would name crates.io, a source the lock does not have);
  every build of the flake takes its `cargoDeps` from it. The derivation is
  named `cargo-vendor-dir`, the directory that `.cargo/config.toml` names
  and that nixpkgs' setup hook copies `cargoDeps` to; it keeps
  `Cargo.lock`, which that hook compares with the source's; and it copies
  the vendored tree with links dereferenced and its modes not kept (`cp
  -rL --no-preserve=mode`), since `importCargoLock` links each crate from a
  read-only store path. The flake reads `<hub>` and the pin from
  `weforge/Cargo.toml` (`(builtins.fromTOML (builtins.readFile
  ./weforge/Cargo.toml)).dependencies.conventions`'s `git` and `rev`),
  never as a literal of its own, so the pin's test needs to hold no
  further copy of the commit. The
  rewrite is a short Python script run with `pkgs.python3.withPackages (p:
  [ p.tomli-w ])`, reading with `tomllib` and writing with `tomli_w`.
- **The flake's version** is
  `(builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version`.
  One `importCargoLock` call, `{ lockFile = ./Cargo.lock; outputHashes."weforge-conventions-<v>" = "<hash>"; }`,
  where `<v>` is the version the lock records for `weforge-conventions` at
  the pin, feeds `nix/hub-vendor.nix`: `importCargoLock` keys a Git
  source's hash by its commit, so one entry covers the eight crates.
- **The command's check** is `checks.x86_64-linux.weforge`, placed after
  `programs` in `checks.${system}` (`tests/pack.rs` reads `programs` as the
  first entry): the same platform and vendored sources,
  `cargoBuildFlags = [ "-p" "weforge" ]`, `cargoTestFlags = [ "-p" "weforge" ]`,
  to which Task 2.3 adds `"-p" "xtask"`, `doCheck = true`, no
  `--include-ignored`, and no `HOME` set, so a test that reaches for a home
  fails. Its check inputs are what its tests need of the sandbox, found by
  running it: at the least `git` and `openssh`.
- **The commit the check's build names.** On a committed tree the build
  gets `WEFORGE_COMMIT = self.rev`. On a tree with uncommitted changes,
  where the flake has `self.dirtyRev` (`<commit>-dirty`) and no `self.rev`,
  the build writes `weforge/.cargo_vcs_info.json` as `cargo package` would,
  `{"git":{"sha1":"<commit>","dirty":true}}`, from which the conventions
  stamp records that commit and marks the build modified. So the
  conformance suite's expectation of a commit holds on both trees, and a
  build from a modified tree never claims to be clean.
- **The macOS lint runs in the sandbox**, as
  `checks.x86_64-linux.weforge-macos`: rust-overlay's `1.98.1` toolchain
  with `clippy` and the `aarch64-apple-darwin` target, the same vendored
  dependencies, and `cargo clippy --offline --locked -p weforge
  --all-targets --target aarch64-apple-darwin -- -D warnings`, with the
  Hub's stub for Apple's C compiler (it creates each requested object empty,
  since a type check never links) as `CC_aarch64_apple_darwin` and `ar` as
  `AR_aarch64_apple_darwin`. The factory's checks are one command that runs
  at every merge, and rust-overlay supplies the target's standard library
  for the flake's own toolchain, so nothing is downloaded and no pin of a
  standard library is kept by hand.

### The version and the tag

- **The checks that read Git** come over from the Hub's `xtask` as a member
  `xtask/` of the workspace, with the alias `xtask = "run --package xtask
  --"` in `.cargo/config.toml`: `check-versions` and `tag`, and the unit
  test that holds a build script's watched paths to its dependencies. They
  read the allowed signers from `weforge/release/install.sh`, between its
  `# BEGIN allowed signers` and `# END allowed signers` lines. The Hub's
  `check-seed`, `check-macos`, `registry-native` and the registry's
  fixture rules stay in the Hub. `xtask`'s tests run in the command's check.
- **The changelog** is `CHANGELOG.md` at the root, whose top heading is
  `## 0.3.0` and whose first line is `Not yet released.`

### The verbs

- **How a carried verb reaches its new verb.** `main.rs` reads the
  arguments before `clap` does: where the first argument that is not an
  option is `init`, `remove` or `tools`, it is replaced by `hub add`, `hub
  remove` or `hub tools`, and the old name is kept. `clap` then parses the
  new verb, so the carried verb's help, its usage failure, its report and
  its exit are the new verb's by construction, `Usage:` line included. The
  top-level `Init`, `Remove` and `Tools` subcommands exist only so that
  `weforge --help` lists them; a parse never reaches them.
- **The top-level `status`'s arguments.** It accepts a repository ID and
  `--timeout` only to refuse them, so both are `#[arg(hide = true)]`.
- **The line a carried verb writes**, on standard error, in every mode:
  `weforge init is now weforge hub add; use that name from now on.`, and
  for `remove` and `tools` the same sentence with `remove` and `hub remove`,
  `tools` and `hub tools`.
- **The top-level `status`'s messages:**
  - Linux, `no-factory`, exit 1: `No WeForge factory is installed on this
    machine. A repository's standing on the Hub is weforge hub status.`
  - macOS, `unsupported-environment`, exit 1: `The WeForge factory is a
    Linux release. A repository's standing on the Hub is weforge hub
    status.`
  - a repository ID or `--timeout`, `invalid-input`, exit 2: `weforge
    status reports this machine's factory and takes no repository. A
    repository's standing on the Hub is weforge hub status.`
- **The help.** `weforge --help` lists `hub` (`Act on the WeForge Hub: add,
  remove and report a repository, and keep the Radicle tools in order.`),
  `status` (`Report this machine's WeForge factory.`), and `init`, `remove`
  and `tools` each as `Now weforge hub add.` (and `hub remove`, `hub
  tools`). `weforge hub --help` lists `add`, `remove`, `status` and `tools`
  with today's help text.

### The Hub after the command leaves

- **The tag check's keys** are in `release/allowed-signers` in the Hub's
  repository, the three lines of today's block. The tag check and the
  tagging command read that file at a tag's commit, and the install
  script's block where the file is absent at that commit.
- **The Hub's native suite command** becomes `cargo xtask registry-native
  --factory <checkout> [ARGS]`. It archives the checkout's `HEAD` into a
  temporary directory under the Hub's target directory, runs the contract
  suite and the native suite there with the five Hub crates replaced by the
  Hub's own paths through Cargo's `--config 'patch."<hub>".<package>.path="..."'`,
  without `--locked`, and removes the directory at the end. The checkout is
  read and never written.
- **A Hub release still registers a record**, with no files:
  `rad-artifact create releases/<version> --repo
  rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr --no-input --json`. weforge.build's
  observatory counts every release record of a repository, with or without
  files, as the backfilled seed releases show, so the Hub's releases go on
  being counted.

### weforge-infra

- **The record names a version's repository** in a field of its own:
  each release under `weforge.releases` gains `"repository": "rad:z…"`.
- **The signers are kept per repository**, one file per repository in
  `os/guest/seed/downloads/signers/`, named by the RID without `rad:`:
  `zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, today's three lines, and
  `z2LuffJQq988nTwt4xePkdaD8kpYE`, the build host's line. The publisher
  verifies a version against the file of the repository its record names.

### Where the release scripts sit

Under the crate: `weforge/release/` holds `build`, `Containerfile`,
`install.sh`, `register`, `test-install`, `test-register`, `qualify` and
`macos-sdk-11.3.tar.xz`, and builds write to `weforge/release/artifacts/`,
which Git ignores. The release build archives the whole repository's
`HEAD`, since the workspace's manifest and lock file are at its root.

### How the release build's container reaches the pin

Cargo's own Git client fetches it over HTTPS inside the container, as it
fetches every other dependency: the Containerfile installs
`ca-certificates` and runs `cargo fetch --locked` as its own step before
the build, so a fetch that fails says so before anything compiles. The
container's base image follows `rust-toolchain.toml` (`1.98.1`), and
`build` refuses a Containerfile whose image does not.

### The order against `factory-definition`'s parts on the word

`factory-definition`'s part 6, in weforge-method (its Task 6.3, the word),
has not started, and waits on its parts 3 to 5. It lands after this
feature's Part 2 in any likely order. When it is slung, its Task 6.3 reads
the command's printed strings in `weforge/src/` beside the pack's `src/`;
the command uses "change" only as the ordinary word, so its test finds
nothing there. Its part 13, in the Hub's repository, changes the word in
the Hub's instructions and nothing of the command, so no edge is placed
between it and this feature's parts. If it lands after Part 3, it reads the
Hub's instructions without the command. If it lands before, Part 3 builds
on it. Either way it changes nothing under `crates/weforge/` or `release/`
between 0.2.0's tag and Part 3's merge (the spec's Anti-goals).

## The operator's acts

Four acts need a person's hand: the holder of the build host's Radicle key
signs tags, archives, an identity revision and release records, and a
check of the seed is run by the operator on Mani. Each act is prepared as
**one act file**: the Mayor writes the commands in the order given, with
the values filled in, for the operator to run by their own hand, stopping
at the first failure, and to send back the output named as expected. The
task before each act prepares its inputs and ends when the act file is
written; the task after it begins when the output comes back.

An act that tags and builds runs in a worktree made for the release, so
that the build's check for a clean tree holds and no checkout a session or
a rig uses is left on a detached tag: Task 1.3 makes
`/var/mnt/scratch/one-command/hub-release` from the Hub's `rad/main`, and
Deploy D4 makes `/var/mnt/scratch/one-command/factory-release` from
weforge-method's. Each stays until the release's registration (Acts B and
D) and is removed by the task after it.

**Act A, the Hub's release of 0.2.0** (Task 1.3). On Babbie, in the Hub's
release worktree, after Part 1's release patch has merged, from the Hub's
guide "Tags", "3. Tag and push" and "4. Build":

```sh
cd /var/mnt/scratch/one-command/hub-release
git config gpg.format ssh
git config user.signingKey "key::$(rad self --ssh-key)"
rad sync --fetch
git fetch rad
git checkout --detach rad/main
cargo xtask tag
git push rad releases/0.2.0
git ls-remote https://seed.weforge.build/zyT4ocmuv2yx1aT2B9CQVwtVoFzr.git 'refs/tags/releases/0.2.0^{}'
git checkout releases/0.2.0
release/build
ls release/artifacts/0.2.0/
```

Expected, sent back: `cargo xtask tag` prints `created releases/0.2.0` and
the push; the `ls-remote` prints the tagged commit; `release/build` ends
0 having checked every signature; the directory holds fifteen files.

**Act B, 0.2.0's publication** (Deploy D3). After weforge-infra has
deployed the record and published 0.2.0 (Deploy D2). First on Mani, in a
weforge checkout, from weforge-infra's "Deploy the seed" step 2. This
feature does not move the seed's pin, which on 2026-12-16 names no tag
(`os/guest/seed/tools.nix`: `tag = null`, version `0.1.2-dev`, a `rev`), so
the act runs the check without `--expect` and compares by hand, as that
step says for a pin without a tag; Deploy D2 fills in the `rev` and the
version from `tools.nix` as it then stands, and writes the `--expect` form
instead if a tag has been pinned by then:

```sh
git fetch --tags https://seed.weforge.build/zyT4ocmuv2yx1aT2B9CQVwtVoFzr.git
git checkout <the pin's rev>
cargo xtask check-seed
curl -fsS https://seed.weforge.build/registry
```

then on Babbie, in the Hub's release worktree, from the Hub's guide "8.
Register":

```sh
cd /var/mnt/scratch/one-command/hub-release
git checkout releases/0.2.0
release/register
```

then on Mani, from "9. Verify":

```sh
rad sync --fetch rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr
rad-artifact show releases/0.2.0 --repo rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr
```

Expected, sent back: `check-seed` passes, and the registry's discovery
document names the version and commit of the pin in `tools.nix`;
`release/register` ends 0 and prints the record with four archives; `show`
on Mani lists the four archives with their weforge.build locations.

**Act C, the candidate's release** (Deploy D5). On Babbie, in the
factory's release worktree, after the candidate's release patch has
merged (Deploy D4). The identity's rule for tags comes first, as the
spec's "The rule for tags" places it; then the tag and the build, from the
factory's release guide that Task 2.7 writes:

```sh
cd /var/mnt/scratch/one-command/factory-release
rad sync --fetch
git fetch rad
rad id update --title "Make a delegate's release tag canonical" \
  --description "A tag under refs/tags/ pushed by a delegate is canonical, as in the Hub's repository." \
  --payload xyz.radicle.crefs rules '{"refs/tags/*":{"allow":"delegates","threshold":1}}'
rad inspect --identity
git config gpg.format ssh
git config user.signingKey "key::$(rad self --ssh-key)"
git checkout --detach rad/main
cargo xtask tag
git push rad releases/0.3.0-rc.1
git ls-remote https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git 'refs/tags/releases/0.3.0-rc.1^{}'
git checkout releases/0.3.0-rc.1
weforge/release/build
ls weforge/release/artifacts/0.3.0-rc.1/
```

Expected, sent back: `rad inspect --identity` shows the `xyz.radicle.crefs`
rule beside the project; `cargo xtask tag` prints `created
releases/0.3.0-rc.1`; the `ls-remote` prints the tagged commit;
`weforge/release/build` ends 0; the directory holds fifteen files. The
payload's form is the one the Hub's identity carries: Deploy D4 reads it
with `rad inspect --identity rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr` and writes
the act's `rad id update` line from it exactly.

**Act D, the candidate's publication** (Deploy D8). As Act B, with
`weforge/release/register` run in the factory's release worktree at
`releases/0.3.0-rc.1`, and on Mani `rad sync --fetch
rad:z2LuffJQq988nTwt4xePkdaD8kpYE` and `rad-artifact show
releases/0.3.0-rc.1 --repo rad:z2LuffJQq988nTwt4xePkdaD8kpYE`. Expected as
for Act B.

## Parts, in order

| Part | Repository | Worked by | What it delivers |
| --- | --- | --- | --- |
| 1 | the Hub's (`weforge`) | a hand | 0.2.0, as far as its archives built and qualified |
| 2 | weforge-method | rig `weforge-method` | the command, its verbs, contract, checks, scripts and version line |
| 3 | the Hub's (`weforge`) | a hand | the command removed, and the Hub's release without it |
| 4 | weforge-infra | rig `weforge-infra` | each version's repository, and its signers |
| 5 | weforge-commons | rig `weforge-commons` | the record that amends ADR 0024 |
| 6 | weforge-explorer | rig `weforge-explorer` | one sentence of the Pages guide |

The rigs are those `gc rig list` shows on 2026-12-16: weforge-commons,
weforge-method, weforge-infra and weforge-explorer. The Hub's repository is
not a rig; its parts are in the city's scope, labelled
`member:weforge-hub` as `factory-definition`'s part 13 is, and each is
worked by a hand started with `gc weforge-method hand city <slug> --repo
~/src/weforge`, charged through the planning moment in weforge-commons'
`CONTRIBUTING.md`.

### Part 1: weforge-hub, 0.2.0

Repository `weforge`, `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, the Hub's, branch
`one-command-release`, worked by a hand. Waits on this plan's merge. The
Hub's `main` is thirteen commits past its last built release, and its
release guide asks for a rehearsal when the build has changed. This part
cuts 0.2.0 by that guide as it stands, through Act A, and qualifies the
built archives. It is done when the four archives are built from the tag,
qualified, and handed off to weforge-infra by an issue there. Nothing in
it changes the command: from the tag on, the Hub's copy of the command
takes no change.

**Requirements**

1. The release build is rehearsed from `main`, and the rehearsal's
   archives verify and run.
2. One patch sets the version to `0.2.0` and the changelog's date, passes
   the everyday checks, the native suites and the seed's check, and is
   merged.
3. `releases/0.2.0` is tagged, pushed and canonical, and the fifteen files
   are built from it and signed.
4. The Hub's `main` returns to `0.2.1-dev` at once after the tag, so that
   the Hub's version check passes for every later change.
5. The archives are qualified in a clean container against the live seed,
   leaving nothing behind, and weforge-infra holds a hand-off issue for
   them.

#### Task 1.1: rehearse the release build

**Covers:** 1

**Files:** none committed.

**Brief:**

From a clean checkout of the Hub's `main`, run `release/build --rehearse`
(the guide's "4. Build"). It signs with a throwaway key and writes to
`release/artifacts/rehearsal-0.2.0-dev/`. The install script refuses a
`-dev` version, so the rehearsal is checked without it: in a `debian:12`
container with the rehearsal's directory mounted, `sha256sum -c` each
`.sha256`, unpack `weforge-0.2.0-dev-x86_64-unknown-linux-musl.tar.gz`, and
run its `weforge --version`, expecting `weforge 0.2.0-dev (<main's
commit>)`; `release/build` has already verified each signature against the
throwaway key. Never publish the rehearsal. Take the host readings before
and after.

Verify: `release/build --rehearse` ends 0; the checksums hold; the version
line names `main`'s commit; the host readings match.

- [ ] **Step 1: rehearse**; expected: fifteen files under `rehearsal-0.2.0-dev/`.
- [ ] **Step 2: qualify the rehearsal**; expected: the version line.
- [ ] **Step 3: note the result on the part's bead.**

#### Task 1.2: the release patch

**Covers:** 2

**Files:**
- Modify: `Cargo.toml` (`[workspace.package]`), `Cargo.lock`, `CHANGELOG.md`

**Brief:**

By the guide's "1. Patch": set `version = "0.2.0"`, replace "Not yet
released." under `## 0.2.0` with the merge's date, and `cargo build` so the
lock follows. Before the merge the head passes the everyday checks (the
five commands of `AGENTS.md`'s checks block), the native suites (`cargo
xtask registry-native`, and `cargo test -p weforge --test native --
--ignored --test-threads=1` with Radicle's tools as `crates/weforge/docs/testing.md`
says), `cargo xtask check-seed`, and the install script's checks of the
guide's "Changing the install script" (`shellcheck`, `release/test-install`,
`release/test-register` and `release/test-install --image` in its five
distributions), since the script 0.2.0 serves at `/install.sh` has changed
since 0.1.0's. Open the patch, and merge it by the
repository's procedure, fast-forwarding the checked head onto `main` (the
guide's "2. Merge"). A fix found on the way is a new commit in the patch.
The patch changes nothing under `crates/weforge/` or `release/`. From this
merge until Task 1.4's merge, `main` carries a released form that `cargo
xtask check-versions` holds to its tag, so the Mayor holds every other
merge to the Hub's repository (`factory-definition`'s part 13 among them)
for that window.

Verify: the five everyday checks, the two native suites and `cargo xtask
check-seed` pass at the patch's head; `main` is that head after the merge.

Commit: `Release 0.2.0`.

- [ ] **Step 1: set the version and the date; build.**
- [ ] **Step 2: run the checks**; expected: pass.
- [ ] **Step 3: open the patch and merge it.**

#### Task 1.3: Act A, the tag and the build

**Covers:** 3

**Files:** none.

**Brief:**

Make the release worktree, `git -C ~/src/weforge worktree add --detach
/var/mnt/scratch/one-command/hub-release rad/main` after `git -C
~/src/weforge fetch rad`. Write Act A (The operator's acts) as one act file
for the Mayor to send to the operator, with nothing to fill in but what the
act names, and stop.
When the output comes back, check it against the act's expectations:
`git ls-remote <hub> 'refs/tags/releases/0.2.0^{}'` names the merged
commit, and `release/artifacts/0.2.0/` holds the fifteen files, each
`.sig` verifying against the install script's signers (`release/build`
checks this; read its output). Record the tag's commit on the part's bead:
it is the pin.

Verify: the tag answers on the seed at the merged commit; fifteen files.

- [ ] **Step 1: write the act file and hand it to the Mayor.**
- [ ] **Step 2: check the output**; expected: as the act names.
- [ ] **Step 3: record the pin on the bead.**

#### Task 1.4: `main` back to `-dev`

**Covers:** 4

**Files:**
- Modify: `Cargo.toml` (`[workspace.package]`), `Cargo.lock`, `CHANGELOG.md`

**Brief:**

A tagged commit is the last at its version, and the Hub's `cargo xtask
check-versions` fails any later change that has not raised it (the guide's
"Versions"). At once after Act A, one patch sets the version to
`0.2.1-dev`, `cargo build` for the lock, and opens `## 0.2.1` in the
changelog with "Not yet released." and no entry yet; it passes `cargo xtask
check-versions` and `cargo test`, and is merged. This ends the Mayor's
hold on the Hub's merges. Part 3 writes the entries under that heading.

Verify: `cargo xtask check-versions`; `cargo test`.

Commit: `Begin 0.2.1`.

- [ ] **Step 1: set the version and the heading; build.**
- [ ] **Step 2: run the checks**; expected: pass.
- [ ] **Step 3: open the patch, merge it, and tell the Mayor the hold can end.**

#### Task 1.5: qualify, and hand off

**Covers:** 5

**Files:** none committed.

**Brief:**

Run the guide's "5. Qualify" for `version=0.2.0` in `debian:12`, as
written but from the release worktree's `release/artifacts/0.2.0/`, against
the live seed: the installed command prints `weforge
0.2.0 (<pin>)`, `weforge init --alias qualify --no-startup --json`
succeeds and `weforge remove --yes --json` succeeds. Then confirm the seed
no longer reports the throwaway repository. Check ARM64 emulation (Global
Constraints); where it runs, qualify the ARM64 archive the same way. Take
the host readings before and after. Then open the hand-off issue in
weforge-infra (`rad issue open --repo rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`)
by the guide's "6. Hand off": the version, that it is final, its tag and
commit, whether ARM64 was qualified, and `sha256sum` of the fifteen files.

Verify: both reports succeed; the host readings match; the issue holds
fifteen digests.

- [ ] **Step 1: qualify**; expected: as the guide says.
- [ ] **Step 2: open the hand-off issue.**
- [ ] **Step 3: note the issue and the qualification on the bead, and tell the Mayor.**

### Part 2: weforge-method, the command in the factory's repository

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 2.1 to 2.8 in that order, slung
once this plan is merged and Part 1 is done (the archives built from the
tag and qualified), since the copy is made from the tag's commit. The
command moves into this repository by one copy that names where it came
from. It becomes a member of a workspace beside the pack's crate, builds
there against the Hub's libraries at one pinned commit, and is checked by
the flake. Then its verbs take their names under `hub`, its contract and
documents follow it, its release scripts and checks are pointed at this
repository, and the pack records the mechanism. The part's merge is what
`light-install`'s part 3 waits on: it closes the edge task the store holds
for that wait, titled "one-command part 2 merged". The part is done when
the eight tasks are on `main` and `nix flake check` and `cargo xtask
check-versions` pass there.

**Requirements**

1. The command's crate, documents, assets and license are in `weforge/`,
   copied by one commit from the Hub's repository at the pin, and the
   repository is one Cargo workspace whose default member is the pack's
   crate and whose version is `0.3.0-dev`.
2. The command takes the Hub's libraries and test crates by Git
   dependencies at one commit, which a test holds to one commit across the
   manifest, the lock file and the flake.
3. `nix flake check` builds the command and runs its everyday suite, lints
   it for macOS, and keeps it out of the pack's package; the build names
   its commit on a committed tree and on a modified one.
4. The version, tag and changelog checks hold this repository, and
   `AGENTS.md`'s `Checks:` line names them beside `nix flake check`.
5. The Hub's verbs answer under `hub` as they answer today, the carried
   verbs answer with their line, the top-level `status` fails with its
   code, and every text the command prints names the new verb.
6. A unit or a launchd agent written by 0.2.0 is the moved command's own.
7. The command's contract and documents are this repository's, describe
   the new verbs, and cite the Hub's repository where they rely on it.
8. The release scripts build, qualify, sign and register the command from
   this repository, the install script accepts this repository's delegate
   alone, and the release guide says how.
9. The pack records the mechanism in its series, and the repository's
   documents describe the command's place in it.

#### Task 2.1: the copy, and the workspace

**Covers:** 1, 2

**Files:**
- Create: `weforge/` (copied), `weforge/LICENSE`, `nix/hub-vendor.nix`
- Modify: `Cargo.toml`, `Cargo.lock`, `flake.nix`, `.gitignore`, `weforge/Cargo.toml`, `weforge/build.rs`, `weforge/README.md`, `weforge/docs/*.md` (their links)

**Brief:**

The Hub's repository holds the command's crate at `crates/weforge/`. Read
the pin from the Global Constraints. In two commits:

First, the copy. `git archive <pin> crates/weforge` from a clone of
`<hub>`, unpacked so that `crates/weforge/` becomes `weforge/`. In the
Hub, `crates/weforge/LICENSE` is a link to `../../LICENSE`, so the archive
gives a link that resolves to nothing: remove it (`rm weforge/LICENSE`)
before writing the Hub's root `LICENSE` at the pin as the regular file
`weforge/LICENSE`, so that nothing is written outside the directory.
Nothing else is changed in this commit, and the root manifest does not yet
name the directory, so the repository still builds. Commit subject: `Copy
the weforge command from the Hub's repository at <pin>`, and the body
names the Hub's repository's ID and the tag `releases/0.2.0`.

Second, the workspace (Decisions, "The workspace and the flake"). The
root `Cargo.toml` gains `[workspace]` with `members = [".", "weforge"]`
(Task 2.3 adds `xtask`), `default-members = ["."]`, `resolver = "3"`, and
`[workspace.package]` with `version = "0.3.0-dev"`; the pack's package
takes `version.workspace = true`. Rewrite `weforge/Cargo.toml`: keep
`name`, `description` and `version.workspace = true`; set `edition =
"2024"`, `rust-version = "1.98.0"`, `license = "MIT"`, `publish = false`,
`repository =
"https://weforge.build/nodes/seed.weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE"`;
write each `workspace = true` dependency out with the version and features
the Hub's root `[workspace.dependencies]` gave it at the pin; write the
five Hub crates as Git dependencies at the pin (Decisions, "The pin's
form"); and add the lint table. `weforge/build.rs` watches the new
workspace's manifest and lock file: `conventions::build::stamp(&["../Cargo.toml",
"../Cargo.lock"])`, with its comment saying so. `.gitignore` gains
`weforge/release/artifacts/`.

Before `cargo build -p weforge`, save `cargo tree -p weforge-method -e
normal,build --prefix none` to a file under the target directory; after,
the same output must be identical, since resolving the command changes no
version the pack resolves. In `flake.nix`, read the version from
`.workspace.package.version`; write `nix/hub-vendor.nix` (Decisions, "The
Hub's crates in the flake's vendored sources"), a function of `pkgs`, the
`importCargoLock` output, `<hub>` and the pin, which copies the vendored
directory as that decision says, `.cargo/config.toml` and `Cargo.lock`
included, and rewrites the eight Hub crates' manifests; and give the package
`cargoDeps` from it, with the one `outputHashes` entry (Decisions): set the
hash to `pkgs.lib.fakeHash`, run `nix build .#weforge-method`, and take the
real hash from the mismatch. Add to `tests/pack.rs`'s
`the_flake_reads_the_version_from_cargo_toml` an assertion that the flake
reads `workspace.package.version`.

The copied documents link to files that stay in the Hub, which the pack's
`tests/links.rs` refuses, since it walks every Markdown file. In this
commit, each such relative link in `weforge/README.md` and
`weforge/docs/*.md` (`../../contracts/…`, `../../../CONTRIBUTING.md`,
`../../../contracts/…`, `../../../docs/…`, `../../../CHANGELOG.md`)
becomes a citation, "the Hub's repository (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`),
`<path>`", with no link; Task 2.6 moves the contract and points its links
at it.

Verify: `cargo build -p weforge`; `cargo test -p weforge` (the everyday
suite, verbs as the Hub has them); `cargo clippy -p weforge --all-targets
-- -D warnings`; `cargo test --test pack --test links --test version`; the
pack's dependency tree unchanged; `nix build .#weforge-method`.

Commit: `Make the repository one workspace, with the weforge command taking the Hub's libraries at one commit`.

- [ ] **Step 1: copy, and commit the copy.**
- [ ] **Step 2: save the pack's dependency tree.**
- [ ] **Step 3: write the workspace, the command's manifest and its build script.**
- [ ] **Step 4: build and run the command's suite**; expected: pass.
- [ ] **Step 5: compare the pack's dependency tree**; expected: identical.
- [ ] **Step 6: the flake's version and hash; the pack's test**; expected: `nix build .#weforge-method` passes.
- [ ] **Step 7: commit.**

#### Task 2.2: the flake's check of the command, and the pin's test

**Covers:** 2, 3

**Files:**
- Create: `tests/hub_pin.rs`
- Modify: `flake.nix`, `tests/pack.rs`

**Brief:**

`tests/hub_pin.rs`, a test of the pack's crate, holds the pin to one commit
(Review Focus 3). It reads `weforge/Cargo.toml`, `Cargo.lock` and
`flake.nix` as text and TOML and fails, naming the place, when: a
dependency in any table of `weforge/Cargo.toml` names `<hub>` with a `rev`
other than the first one found, or with a `version`, `branch` or `tag`;
fewer than the five Hub crates are taken from `<hub>` directly; a
`[[package]]` in `Cargo.lock` whose `source` begins `git+<hub>` names a
commit other than the manifest's `rev` (the lock carries eight such
packages, Decisions); or `flake.nix` has not exactly one `outputHashes`
entry, or its key is not `weforge-conventions-<the lock's version of
it>`. Each case has a test that feeds the reader a modified copy of the
text and expects the failure, beside the one that reads the real files.

In `flake.nix` (Decisions, "The workspace and the flake"):
`checks.x86_64-linux.weforge`, the command's build and everyday suite,
with its commit given as the Decisions say, by `WEFORGE_COMMIT` on a
committed tree and by `weforge/.cargo_vcs_info.json` written in
`postPatch` on a modified one, with `cargoTestFlags = [ "-p" "weforge" ]`;
and `checks.x86_64-linux.weforge-macos`, the lint for macOS in the
sandbox, with the stub compiler written from the Hub's
`xtask/src/macos.rs` `CC_STUB` at the pin. Both go after `programs` in
`checks.${system}`, which `tests/pack.rs` reads as its first entry. Add to the pack's
package `postInstall` a check that fails when `$out/bin/weforge` exists.
Run the command's check; for each test that fails for a tool the sandbox
lacks, add that tool to the check's inputs; a test that fails for any
other reason is a defect to fix, and no test is skipped. Add to
`tests/pack.rs` a test that the flake builds the command's check with
`"-p" "weforge"` and without `--include-ignored`.

Verify: `cargo test --test hub_pin --test pack`; `nix build
.#checks.x86_64-linux.weforge .#checks.x86_64-linux.weforge-macos
.#weforge-method`, first on the committed tree and then with an
uncommitted change to a comment in `weforge/src/lib.rs`, reverted after;
`nix flake check`.

Commit: `Check the weforge command in the flake, lint it for macOS, and hold its pin on the Hub to one commit`.

- [ ] **Step 1: write `tests/hub_pin.rs`**, its failing cases first; expected: the real files pass.
- [ ] **Step 2: write the two checks and the package's guard.**
- [ ] **Step 3: build them on a committed and a modified tree**; expected: pass.
- [ ] **Step 4: `nix flake check`**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 2.3: the version, tag and changelog checks

**Covers:** 4

**Files:**
- Create: `xtask/` (from the Hub's), `.cargo/config.toml`, `CHANGELOG.md`, `weforge/release/install.sh` (the Hub's, unchanged)
- Modify: `Cargo.toml`, `Cargo.lock`, `flake.nix`, `AGENTS.md`, `tests/pack.rs`

**Brief:**

The Hub's `xtask/src/` at the pin holds the version rules (`versions.rs`),
the checks that read tags (`check_versions.rs`, `tags.rs`, `git.rs`), the
tagging command (`tag.rs`), a test helper (`testing.rs`) and the test that
holds each build script's watched paths to its dependencies (`stamp.rs`).
Bring these into `xtask/` as a member of the workspace (`members = [".",
"weforge", "xtask"]`), package `xtask`, `publish = false`,
`version.workspace = true`, with a `main.rs` that dispatches `check-versions
[--main REF]` and `tag [--commit C] [--main REF]` alone, and with the
dependencies those files use and no others. Leave out `check-seed`,
`check-macos`, `registry-native` and the registry's fixture rules. Point
`INSTALL_SCRIPT` at `weforge/release/install.sh` (Task 2.7 moves the
script there; until then the constant names a file that exists only after
Task 2.7, so in this task copy the Hub's `release/install.sh` to that path
unchanged, and Task 2.7 edits it). The stamp test expects the stamping
packages to be `["weforge"]` and the command's list to be the root
manifest and lock file. The Hub's test helpers and cases write
`"release/install.sh"` as a literal in places (`testing.rs`,
`check_versions.rs`, `tag.rs`); each becomes `INSTALL_SCRIPT` or the new
path. A function left unused by the files left out, such as
`check_versions::release_tag`, which only `check_seed.rs` called, is
removed, since `-D warnings` refuses dead code. `.cargo/config.toml` holds
`[alias] xtask = "run --package xtask --"`.

`CHANGELOG.md` at the root: a first paragraph saying it records the
changes of this repository's releases, newest first, and that before 1.0 a
change that breaks the `weforge` command's contract raises the minor
version and any other change the patch version; then `## 0.3.0`, `Not yet
released.`, and an entry for a person on the present command: the Hub's
verbs are now under `weforge hub` (`hub add` for `init`), the old `init`,
`remove` and `tools` still answer with a line naming the new verb, and
`weforge status` now reports this machine's factory.

Add `"-p" "xtask"` to the command's check's `cargoTestFlags` in
`flake.nix`, and `git` and `openssh` to its inputs if they are not there. `AGENTS.md`'s
`Checks:` line becomes ``Checks: `nix flake check`, then `cargo xtask
check-versions`.``, and the next sentence says that `cargo xtask
check-versions` reads the release tags and `rad/main` and so runs from a
checkout, not in the flake. Update any test of `tests/pack.rs` that reads
that line.

Verify: `cargo test -p xtask`; `cargo xtask check-versions` (it passes: no
release tag exists and the version is `-dev`); `cargo test --test pack`;
`nix build .#checks.x86_64-linux.weforge`.

Commit: `Bring the Hub's version, tag and changelog checks to this repository, with its changelog`.

- [ ] **Step 1: bring `xtask` over and point it here**; expected: `cargo test -p xtask` passes.
- [ ] **Step 2: the changelog and the alias.**
- [ ] **Step 3: the `Checks:` line.**
- [ ] **Step 4: run the checks**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 2.4: the verbs under `hub`

**Covers:** 5

**Files:**
- Modify: `weforge/src/cli.rs`, `weforge/src/main.rs`, `weforge/src/report.rs`, `weforge/src/init.rs`, `weforge/src/remove.rs`, `weforge/src/status.rs`, `weforge/src/tools.rs`, `weforge/src/toolchain.rs`, `weforge/src/local.rs`, `weforge/src/radicle.rs`, `weforge/tests/*.rs`
- Create: `weforge/tests/carried.rs`, `weforge/tests/factory_status.rs`

**Brief:**

The spec's "The verbs" table is the behavior; the Decisions give the
words. In `cli.rs`, the subcommands become `Hub { verb: HubCommand }`, with
`HubCommand` holding `Add` (today's `Init`, same arguments and help),
`Remove`, `Status` and `Tools`; the top-level `Init`, `Remove` and `Tools`,
each with the help line `Now weforge hub …`, there only for the top-level
help's list (Decisions, "How a carried verb reaches its new verb"); a
top-level `Status` that accepts `--json`, and a repository ID and
`--timeout`, both `#[arg(hide = true)]`, so that it can refuse them with
its own message; and the hidden `NodeRunner` unchanged.

In `main.rs`, before `clap` parses, the first argument that is not an
option, if it is `init`, `remove` or `tools`, is replaced by `hub` and the
new verb, and the old name is kept. After the parse, a run of the verb
(not help, not a usage failure) writes the carried verb's line to
standard error first, and then runs exactly the code its new verb runs, so
its standard output, its report and its exit are the new verb's. Help and
a usage failure are the new verb's, `Usage:` line included, with nothing on
standard error, since the parse never saw the old name. The
top-level `status` builds its report from a new `ErrorCode::NoFactory`
(`no-factory`, exit 1) on Linux and from `UnsupportedEnvironment` on
macOS, by the platform the command already detects, or `InvalidInput` when
given a repository ID or `--timeout`. `report.rs` adds the code to the
enum, its `ALL` list and `as_str`.

Every text that names a verb names the new one: the usage failure's
message (`Run weforge --help or weforge hub add --help for usage.`), every
"run weforge init", "weforge remove", "weforge status" and "weforge tools"
in the messages of `init.rs`, `local.rs`, `radicle.rs`, `remove.rs`,
`status.rs`, `toolchain.rs` and `tools.rs`, including those built from a
verb's name at run time, such as the `"remove"` and `"status"` that
`remove.rs` and `status.rs` pass to `checkout_rid`, which become `"hub
remove"` and `"hub status"`; and the `resume` argv in `init.rs`
(`["weforge", "hub", "add", …]`) and `remove.rs` (`["weforge", "hub",
"remove", …]`), whichever name was typed. Doc comments follow.

Every existing test that runs a verb runs it under `hub`, so that `cargo
test -p weforge` is the suite of the Hub's verbs; `conformance.rs` checks
help and usage failures for the `hub` verbs and for the carried ones.

`tests/carried.rs` is the parallel run (library record, 1): for each
carried verb and its new verb, the same arguments, each run in a fixture
of its own made the same way, so that a run that writes cannot change what
the other reads, with each fixture's root replaced by one placeholder in
the outputs before they are compared. The cases: help; a usage failure;
`init --no-install --json` in a directory that is not a Git repository
(it runs `git init` and stops for the first commit); `remove --json` in a
directory that is not a Git repository; `tools --json` where the fixture's
tools are already in order. It asserts equal standard output, equal exit
status, standard error empty for help and usage failures, and otherwise
standard error equal to the new verb's with exactly the one line added
first. It also asserts the line's words, and that `init`'s JSON report's
`resume` names `weforge hub add` when one is given.

`tests/factory_status.rs`: no argument and `--json` on Linux give the
`no-factory` report and exit 1, with both facts of the message; a
repository ID and `--timeout 1s` give `invalid-input` and exit 2; the
macOS form is a unit test in `main.rs` or `report.rs` of the function that
chooses the report, given the macOS platform.

Verify: `cargo test -p weforge`; `cargo clippy -p weforge --all-targets --
-D warnings`; `cargo fmt --check`; `nix build .#checks.x86_64-linux.weforge
.#checks.x86_64-linux.weforge-macos`.

Commit: `Put the Hub's verbs under weforge hub, carry the old names with a line, and give the top-level status to the factory`.

- [ ] **Step 1: write `carried.rs` and `factory_status.rs`**; expected: fail, no `hub` verb.
- [ ] **Step 2: restructure the verbs and add the code.**
- [ ] **Step 3: change the words and the resume argv; move the tests under `hub`.**
- [ ] **Step 4: run the suite and the checks**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 2.5: the units 0.2.0 wrote

**Covers:** 6

**Files:**
- Create: `weforge/tests/fixtures/node-unit-0.2.0.service`, `weforge/tests/fixtures/node-agent-0.2.0.plist`
- Modify: `weforge/src/node.rs` (its `#[cfg(test)] mod tests`)

**Brief:**

A person's node starts from a unit the present command wrote, and the
command recognizes its own unit by its exact text (the spec's
"`node-runner`"). The fixtures are those texts as 0.2.0 writes them,
committed, so a later change to how the command writes a unit cannot
change what this test reads: the systemd unit from the format string in
`node.rs` at the pin (the `[Unit]`, `[Service]` and `[Install]` sections
with `ExecStart=<executable> node-runner --profile <profile>`), with the
executable `/home/someone/.local/bin/weforge` and the profile
`/home/someone/.local/share/weforge/radicle`, written to a file named
`weforge-node-0123456789abcdef.service`; and the launchd agent from the
plist the macOS path writes at the pin, with the same paths. A unit test
in `node.rs` reads each with `include_str!` and asserts that
`compatible_name` for its platform, with that path, executable and
profile, returns the compatible name `weforge-node-0123456789abcdef` (or
the agent's label). The test reads text and starts nothing.

Verify: `cargo test -p weforge node::`.

Commit: `Test that the units and agents 0.2.0 wrote stay the command's own`.

- [ ] **Step 1: write the fixtures from the pin's format.**
- [ ] **Step 2: write the test**; expected: pass, since the command's line is unchanged.
- [ ] **Step 3: commit.**

#### Task 2.6: the contract and the command's documents

**Covers:** 7

**Files:**
- Create: `weforge/docs/contract.md`
- Modify: `weforge/README.md`, `weforge/docs/product-spec.md`, `weforge/docs/roadmap.md`, `weforge/docs/testing.md`

**Brief:**

The command's contract moves with the command (the spec's "The contract";
Answered from silence 3). Copy the Hub's `contracts/weforge.md` at the pin
to `weforge/docs/contract.md` and rewrite it for the verbs: the commands'
synopsis under `weforge hub`; a section on the carried verbs, their line
and how long each is carried (`init` until the factory's first run takes
the name; `remove` and `tools` through the moved command's first final
release); the top-level `status`, its three answers and the new code
`no-factory` in the closed table of error codes, with its exit status 1;
the report, how a command ends and the node runner as they are. The
section "The `.weforge` directory" is replaced by one paragraph that cites
the Hub's contract for it by the Hub's repository's ID and the path
`contracts/weforge-directory.md`, which Part 3 creates. Add a section on
the contract's version rule: before 1.0, a change that breaks this
contract raises the minor version and any other change the patch version.
The contract goes on citing the program conventions in the Hub's
repository.

In the README and the three documents, the verbs become the new ones; the
install section says the command is released from this repository; the
citations of the Hub's `contracts/weforge.md` that Task 2.1 wrote become
relative links to the moved contract, `docs/contract.md` from
`weforge/README.md` and `contract.md` from `weforge/docs/*.md`, except the
one to its section on the `.weforge` directory (the README's link to
`#the-weforge-directory`), which stays a citation of the Hub's repository,
naming `contracts/weforge-directory.md`; the README's absolute links into
the Hub on weforge.build (`https://weforge.build/nodes/seed.weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`,
with or without `/tree/main/…`) become relative links to the files in this
repository (`docs/contract.md`, `docs/product-spec.md`, `docs/roadmap.md`,
`docs/testing.md`, `../CHANGELOG.md`, `LICENSE`), and its paragraph on the
workspace and its Rust version names this repository's workspace and Rust
`1.98.1`; `cargo install --locked --path crates/weforge` becomes
`--path weforge`; `testing.md` says the everyday suite is `cargo test -p
weforge`, the native suites are run by name as before, and the macOS lint
is the flake's `weforge-macos` check.

Verify: `cargo test --test links`; `grep -rn 'weforge init\|crates/weforge\|contracts/weforge.md\|rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr' weforge/ --include='*.md'`
finds only the carried verb's description, the citations of the Hub's
repository this task means, and historical text.

Commit: `Make the weforge command's contract and documents this repository's, for the verbs under hub`.

- [ ] **Step 1: move and rewrite the contract.**
- [ ] **Step 2: the README and the documents; the links.**
- [ ] **Step 3: run the link test and the search**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.7: the release scripts and the release guide

**Covers:** 8

**Files:**
- Create: `weforge/release/` (from the Hub's `release/` at the pin), `weforge/release/qualify`, `weforge/docs/release.md`

**Brief:**

Bring the Hub's `release/build`, `Containerfile`, `install.sh` (already
copied by Task 2.3), `register`, `test-install`, `test-register` and
`macos-sdk-11.3.tar.xz` to `weforge/release/` and point them here:

- `install.sh`: the allowed signers block holds only the build host's
  line, the line among the Hub's three whose key is the factory's
  delegate's (Global Constraints), with its comment; the header says the
  archive must carry a signature by a delegate of weforge-method,
  `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`; `ISSUES` is
  `https://weforge.build/nodes/seed.weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE/issues`;
  the closing line is `Installed weforge $version in $dir. Next, run:
  weforge hub add`.
- `build`: reads the version from the root manifest's `[workspace.package]`;
  checks the Containerfile's image against `rust-toolchain.toml`
  (`1.98.1`); reads the signers from `weforge/release/install.sh`; archives
  the repository's `HEAD`; builds with `-f weforge/release/Containerfile`;
  writes to `weforge/release/artifacts/<version>/`.
- `Containerfile`: `FROM docker.io/library/rust:1.98.1-alpine3.21@sha256:<digest>`,
  the digest read with `podman pull` and `podman image inspect --format
  '{{.Digest}}'`; `RUSTUP_TOOLCHAIN=1.98.1`; `apk add ca-certificates`
  beside the packages it adds; `cargo fetch --locked` as a step of its own
  before the build (Decisions, "How the release build's container reaches
  the pin"); `cargo zigbuild --locked --release -p weforge` for the four
  targets as today; the SDK from `weforge/release/macos-sdk-11.3.tar.xz`;
  each archive's `LICENSE` from `weforge/LICENSE`.
- `register`: the repository is `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`.
- `test-install` and `test-register`: their paths, repository and expected
  closing line follow; `test-install` gains a case that a signature by
  either of the Hub's other two delegates' keys is refused, made with a
  test key put in their place in the test's copy (Review Focus 4).
- `qualify`, new, from the Hub's guide's qualification heredoc, as a
  script: `weforge/release/qualify --version <v> (--artifacts <dir> |
  --served) [--image <image>] [--live] [--over <present-version>]`, for a
  released form only (`X.Y.Z` or `X.Y.Z-rc.N`, which the install script
  accepts; it refuses a `-dev` version). It installs the archives from a
  local directory (`WEFORGE_DOWNLOAD_URL=file://…`) or from weforge.build by
  the version's own script, always with `WEFORGE_VERSION=<v>`, since the
  script installs `latest` without it, in a container of the
  image (`debian:12` by default; the package step chosen by the image's
  `/etc/os-release` for Debian, Ubuntu, Fedora and Alpine), and checks
  `weforge --version`. With `--live`, it makes a throwaway repository,
  runs `weforge hub add --alias qualify --no-startup --json` and `weforge
  hub remove --yes --json`, checks that `weforge hub status <rid> --json`
  reports the repository unregistered, and checks that `weforge status`
  exits 1 with `no-factory`. With `--over`, it first installs the present
  version by `https://weforge.build/install.sh`, adds the repository with
  the present `weforge init --alias qualify --no-startup --json`, then
  installs `<v>` by that same script with `WEFORGE_VERSION=<v>`, and checks
  that `weforge hub status --json` reports the repository and that the
  carried `init` and `remove --yes` answer with their line, the removal
  leaving the seed without it. It takes the host readings at its start and
  end (Global Constraints) and prints both. It never runs the command
  outside the container.

`weforge/docs/release.md` is the Hub's guide's account of building,
qualifying, handing off, publishing and registering the command (its
"Versions", "Tags", "Release candidates", "The release procedure" and
"Changing the install script"), rewritten as this repository's: the
version and the changelog at the root; the tag `releases/<version>` on
this repository, made by `cargo xtask tag`; the identity's rule for tags;
the scripts' new paths; `qualify` in place of the heredoc; the hand-off
issue in weforge-infra naming this repository; the native suites before a
release, run by name here: `cargo test -p weforge --test native --
--ignored --test-threads=1`, and `cargo test -p weforge --test registry_native -- --ignored
--test-threads=1` with `WEFORGE_REGISTRY_BIN` naming a `registry` built
with `cargo build -p registry --bin registry` in a checkout of the Hub's
repository at the pin, and `WEFORGE_RAD_BIN` and `WEFORGE_RAD_ARTIFACT_BIN`
as `weforge/docs/testing.md` gives them; and that the Hub's `cargo xtask
registry-native --factory <checkout>` runs this repository's two suites
before the Hub releases.

Verify: `shellcheck weforge/release/install.sh weforge/release/build
weforge/release/register weforge/release/test-install
weforge/release/test-register weforge/release/qualify`;
`weforge/release/test-install`; `weforge/release/test-register`;
`weforge/release/test-install --image <image>` for each of
`docker.io/library/debian:12`, `docker.io/library/ubuntu:22.04`,
`docker.io/library/ubuntu:24.04`, `registry.fedoraproject.org/fedora:44`
and `docker.io/library/alpine:3.22`;
`weforge/release/build --rehearse` (it fetches the pin in the container),
then the rehearsal checked as Task 1.1 checks the Hub's, without the
install script, which refuses its `-dev` version: in a `debian:12`
container, `sha256sum -c` each `.sha256`, unpack the x86-64 Linux archive,
and run `weforge --version` (`weforge 0.3.0-dev (<commit>)`) and `weforge
hub --help`, with the host readings before and after; `cargo test --test
links`. `qualify`'s first whole run is the candidate's, in Deploy D6.

Commit: `Release the weforge command from this repository: its scripts, its signers and its guide`.

- [ ] **Step 1: bring the scripts over and point them here.**
- [ ] **Step 2: write the refusal case and `qualify`.**
- [ ] **Step 3: shellcheck and the scripts' tests**; expected: pass.
- [ ] **Step 4: write the guide.**
- [ ] **Step 5: commit**, since `build` refuses a tree with uncommitted changes and builds from `HEAD`.
- [ ] **Step 6: rehearse the build from the clean commit and check the rehearsal**; expected: pass, host readings unchanged. A fix it needs is a further commit, and the rehearsal runs again from it.

#### Task 2.8: the pack's record, and the repository's documents

**Covers:** 9

**Files:**
- Create: `docs/adr/NNNN-the-weforge-command-is-a-member-of-this-repository-s-workspace-and-takes-the-hub-s-libraries-at-one-commit.md`, `NNNN` the next free number (0045 on 2026-12-16)
- Modify: `docs/adr/0002-release-with-semantic-versioning.md`, `README.md`, `AGENTS.md`, `docs/delivery.md`, `docs/roadmap.md`

**Brief:**

The record, in this series' form (`# N. Title`, `Date:`, `## Status` with
`Proposed`, then Context, Decision and Consequences, as ADR 0044 shows),
from the spec's "The records": the repository is one Cargo workspace, the
pack's crate its default member; the command takes the Hub's libraries by
one pin that this repository moves, and both repositories run the suites
that cross it; the version is the workspace's, beginning at `0.3.0-dev`,
and a release is one signed, annotated tag `releases/<version>`, which
amends ADR 0002's first version and tag form. Add the amendment line under
ADR 0002's Status, `Amended <date> by [ADR NNNN](<file>): the version is
the workspace's and a release's tag is releases/<version>.` The root
`README.md` links records inline in its prose, as `[ADR NNNN](docs/adr/<file>)`;
the paragraph below on the command links this one so.

`README.md` says that the repository also holds the `weforge` command in
`weforge/`, released to people by its own script, and links its README;
`AGENTS.md` says where the command's documents and release guide are and
that the command's native suites are run by name before a release;
`docs/delivery.md` says that the command is not part of Babbie's delivery
(the flake's package holds the pack's programs alone) and is released by
`weforge/docs/release.md`; `docs/roadmap.md` names the move among the
current capabilities.

Verify: `cargo test --test links --test pack`.

Commit: `Record that the weforge command is a member of this repository's workspace and takes the Hub's libraries at one commit`.

- [ ] **Step 1: read the next free number; write the record and the amendment line.**
- [ ] **Step 2: the documents.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: weforge-hub, the command removed

Repository `weforge`, the Hub's, branch `one-command-removal`, worked by a
hand. Waits on Part 2 merged and 0.2.0 published (Deploy D2), so that the
command's source always has a home and the Hub can mend what it served
until it is served whole. After this part a release of the Hub is its
signed tag, the seed's deploy from it and a record with no files, and the
Hub still runs the command's two suites against its own tree before it
releases. The part is done when the patch is merged and the Hub's checks
pass without the command.

**Requirements**

1. The tag check and the tagging command read the delegates' keys from
   the Hub's own file, and verify a tag made before the move against the
   install script at its commit.
2. `cargo xtask registry-native --factory <checkout>` runs the factory's
   contract and native suites against the Hub's own crates and leaves the
   checkout as it was.
3. The command's crate, release scripts, macOS check and contract are
   gone; the Hub keeps a contract for the `.weforge` directory; every
   document and check that named them is brought level; the changelog's
   `0.2.1` says the command left.
4. The release guide describes a release without the command, and the
   changelog and the guide record that 0.2.0 is the last release that
   carried it.

#### Task 3.1: the tag check's keys in a file of the Hub's own

**Covers:** 1

**Files:**
- Create: `release/allowed-signers`
- Modify: `xtask/src/check_versions.rs`, `xtask/src/tag.rs`, their tests

**Brief:**

`release/allowed-signers` holds the three lines between the install
script's markers, without the markers. `signers_at(commit)` reads that file
at the commit, and the install script's block at the commit where the file
is absent; the tagging command reads the same at the commit it tags. Tests:
a tag on a commit that has only the install script verifies against its
block; a tag on a commit that has the file verifies against the file and
refuses a key that is only in the old block; a commit with neither is
refused with a message naming both places (Review Focus 6).

Verify: `cargo test -p xtask`; `cargo xtask check-versions`.

Commit: `Read the release signers from a file of the Hub's own, and from the install script for tags made before it`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the file and the reading.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.2: the factory's suites run against the Hub's tree

**Covers:** 2

**Files:**
- Modify: `xtask/src/native.rs`, `xtask/src/main.rs`, `CONTRIBUTING.md`

**Brief:**

Decisions, "The Hub after the command leaves". `cargo xtask
registry-native --factory <checkout> [ARGS]` builds the Hub's `registry`
as today; reads `git -C <checkout> rev-parse HEAD`; archives that commit
into `target/factory-suites/<commit>/` (`git -C <checkout> archive HEAD |
tar -x`); runs there `cargo test -p weforge --test registry_contract` and
`cargo test -p weforge --test registry_native -- --ignored
--test-threads=1 ARGS`, each with one `--config` per Hub crate
(`patch."<hub>".weforge-conventions.path="<hub tree>/crates/conventions"`,
and so for `weforge-registry-api`, `weforge-status-api`, `test-fixture`
and `registry-testing`), the variables the native suite needs
(`WEFORGE_REGISTRY_BIN`, `WEFORGE_RAD_BIN`, `WEFORGE_RAD_ARTIFACT_BIN`), and
the Hub's target directory; and removes the directory at the end, also on
failure. It prints the factory commit it ran. Without `--factory` it
refuses, naming the option. Unit tests cover the arguments, the five
`--config` values, and that the command never names the checkout as a
working directory for Cargo. Then run it against a checkout of
weforge-method's `main` and compare `sha256sum` of that checkout's
`Cargo.lock` before and after (Review Focus 5).
`CONTRIBUTING.md`'s native suites section says how.

Verify: `cargo test -p xtask`; `cargo xtask registry-native --factory
<checkout of weforge-method main>` passes, the lock file's digest
unchanged.

Commit: `Run the weforge command's contract and native suites from a checkout of the factory's repository against the Hub's own crates`.

- [ ] **Step 1: write the unit tests**; expected: fail.
- [ ] **Step 2: write the command.**
- [ ] **Step 3: run it against weforge-method's `main`**; expected: pass, lock unchanged.
- [ ] **Step 4: commit.**

#### Task 3.3: the command removed, and what named it brought level

**Covers:** 3

**Files:**
- Delete: `crates/weforge/`, `release/build`, `release/Containerfile`, `release/install.sh`, `release/register`, `release/test-install`, `release/test-register`, `release/macos-sdk-11.3.tar.xz`, `xtask/src/macos.rs`, `contracts/weforge.md`
- Create: `contracts/weforge-directory.md`
- Modify: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `xtask/src/main.rs`, `xtask/src/stamp.rs`, `xtask/Cargo.toml`, `AGENTS.md`, `CONTRIBUTING.md`, `README.md`, `contracts/conventions.md`, `contracts/registry-api.md`, `.gitignore`

**Brief:**

Remove the files listed and the workspace member; drop the workspace
dependencies nothing else uses; remove `check-macos` from `xtask` and the
command from the stamping list (`stamping == ["observatory",
"registry"]`). `contracts/weforge-directory.md` is the removed contract's
section "The `.weforge` directory", as a contract of its own: the files in
a project that the Hub's services read. `contracts/conventions.md` keeps
its table of programs by mode and says, where it linked the command's
contract, that the command's verbs are in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), `weforge/docs/contract.md`;
`contracts/registry-api.md`'s table of tests names the client's contract
suite as weforge-method's `weforge/tests/registry_contract.rs`, run by
`cargo xtask registry-native --factory`. `AGENTS.md`'s checks lose
`check-macos`, and its delivery line says the Hub releases no program to
people; `CONTRIBUTING.md` and `README.md` lose the command's rows and
sections and say where it went. The version is already `0.2.1-dev` (Task
1.4); under the changelog's `## 0.2.1` add an entry: the
`weforge` command moved to weforge-method, where its releases are made
from `0.3.0-rc.1` on, and 0.2.0 is the last release of this repository
that carries it. The guides that tell a person how to use the released
command (`README.md`'s use of it, `docs/registry.md`, `docs/releases.md`)
keep today's verbs until the fold (the spec's "The seams", 1); only what
names the crate, its scripts, its check or its contract changes. Search
for `crates/weforge`, `release/install.sh`, `check-macos`, `contracts/weforge.md`
and `weforge.md#` across the tree, outside `docs/superpowers/` and
`CHANGELOG.md`'s past entries, and bring each place level.

Verify: the five everyday checks less `check-macos` (`cargo fmt --check`;
`cargo clippy --all-targets -- -D warnings`; `cargo test`; `cargo xtask
check-versions`); the search finds nothing outside history.

Commit: `Remove the weforge command, which weforge-method now holds, and keep the Hub's contract for the .weforge directory`.

- [ ] **Step 1: remove, and write the directory's contract.**
- [ ] **Step 2: bring every place level; the version and the changelog.**
- [ ] **Step 3: run the checks and the search**; expected: pass, nothing found.
- [ ] **Step 4: commit.**

#### Task 3.4: the release guide without the command

**Covers:** 4

**Files:**
- Modify: `docs/release.md`

**Brief:**

A release of this repository is one signed tag `releases/<version>` on a
`main` commit, the seed's deploy from it when ops chooses, and a release
record with no files (Decisions). Rewrite the guide to that: keep "Three
kinds of version", "Versions", "Tags" (reading `release/allowed-signers`),
"Release candidates" (a candidate is tagged and recorded and moves
nothing), "Deploying the seed", "Backfill" and "Field tests"; the
procedure becomes patch, merge, tag and push, register the record with
`rad-artifact create releases/<version> --repo
rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr --no-input --json`, and verify; before a
release is merged, `cargo xtask registry-native --factory <checkout of
weforge-method>` passes beside the everyday checks; "Changing the install
script" goes, with a sentence saying the command and its script are
weforge-method's. Say that 0.2.0 is the last release that carried the
command. Open the patch with Tasks 3.1 to 3.4 and merge it by the
repository's procedure.

Verify: every relative link in the guide resolves (`grep -o '](\.\./[^)#]*'
docs/release.md` and test each path); the everyday checks pass.

Commit: `Describe a release of the Hub without the weforge command`.

- [ ] **Step 1: rewrite the guide.**
- [ ] **Step 2: check the links and the checks**; expected: pass.
- [ ] **Step 3: commit, open the patch and merge it.**

### Part 4: weforge-infra, each version's repository and its signers

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, private,
rig `weforge-infra` (prefix `wi`). Built by the dispatched path: one
convoy over Tasks 4.1 and 4.2 in that order, slung once this plan is
merged; it waits on nothing of `light-install`'s, and `light-install`'s
part there waits on nothing of this one. The two change the same record
and publisher, and whichever merges second is built on the first: if
`light-install`'s second product is on `main` at the sling, the field and
the signers of this part are those of the `weforge` product beside it, and
its `factory-allowed-signers` file, which signs the factory's own files in
another namespace, is not touched. The record and the publisher know one
signers file for every version, and every version's tag in the Hub's
repository. This part gives each version its repository and verifies it
against that repository's delegates, so that the candidate from
weforge-method can be published by the procedure that exists. Its checks
are weforge-infra's: `tests/run --quick` at publish's preflight, and the
named checks each task gives. The part changes no machine; the deploy that
delivers it is Deploy D7. The part is done when the record's field, the
signers by repository, the publisher and the guide are on `main`.

**Requirements**

1. Every release in the record names the repository its tag is in, the
   Hub's for 0.1.0, 0.2.0-rc.1 and 0.2.0, and the record's check refuses a
   release that names none or a repository without signers.
2. The publisher verifies a version's files against the delegates of the
   repository its record names, the Hub's three for the Hub's versions and
   the factory's one for the factory's.
3. The operations guide says where a version's hand-off comes from, which
   address its tag answers at, and which script each signers file matches.

#### Task 4.1: the record's repository, and the signers by repository

**Covers:** 1, 2

**Files:**
- Create: `os/guest/seed/downloads/signers/zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, `os/guest/seed/downloads/signers/z2LuffJQq988nTwt4xePkdaD8kpYE`
- Delete: `os/guest/seed/downloads/allowed-signers` (moved to the first file)
- Modify: `os/guest/seed/downloads/releases.json`, `os/lib/releases.nix`, `tests/seed-releases.nix`, `os/checks.nix`, `os/guest/seed/publish.nix`, `tests/seed-publish.nix` (its literal `latest`, line 27, read from the record instead), `ops/src/release.rs`, `ops/src/release/publish.rs`, `ops/src/bin/seed-publish.rs`, `ops/tests/seed_publish.rs`

**Brief:**

Decisions, "weforge-infra". Each release in `releases.json` gains
`"repository": "rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr"`; 0.2.0 has it too if
Deploy D1 has recorded it. Move `allowed-signers` to
`signers/zyT4ocmuv2yx1aT2B9CQVwtVoFzr` unchanged, its header saying that
the Hub's install script at its last release carrying the command, and the
Hub's `release/allowed-signers` after it, carry the same keys. The second
file holds the line of those three whose key is the factory's delegate's,
its header saying that weforge-method's `weforge/release/install.sh`
carries the same key.

`os/lib/releases.nix`'s `recordHolds` requires every release's
`repository` to be `rad:` followed by base58, to name a file under
`signers/`, and for 0.1.0, 0.2.0-rc.1 and 0.2.0, where recorded, to be the
Hub's. `publish.nix` installs `signers/` beside `releases.json` and the
wrapper passes `--signers-dir <store>/signers`. In `ops`, `Release` gains
`repository`, `seed-publish` takes `--signers-dir`, and `publish()` checks
the version's files against `<dir>/<repository without rad:>`, refusing a
version whose file is missing with a reason that names it.

Tests in `ops/tests/seed_publish.rs`, beside the present ones moved to the
new flag: a factory version signed by the factory's key publishes; the same
version signed by a Hub delegate's key that is not the factory's is refused
(made with test keys standing in the two files' places); a Hub version
signed by any of the Hub's three test keys still publishes (Review Focus
4); a version whose repository has no file is refused. In
`tests/seed-releases.nix`: a release without `repository`, one naming an
unknown repository, and 0.2.0-rc.1 naming the factory's are each refused.
`tests/seed-publish.nix` compares the installed record's `latest` with the
record's own, not with a literal, so that moving `latest` needs no change
to the test (Deploy D1 makes the same change if it runs first).

Verify: `tests/run --check ops seed-releases seed-publish` (the `ops`
crate's tests need the variables its Nix package gives them, so they are
run through the check, not by `cargo test` in `ops/`); `tests/run --quick`.

Commit: `seed: record which repository each weforge version's tag is in, and publish it against that repository's delegates`.

- [ ] **Step 1: write the failing tests and checks**; expected: fail.
- [ ] **Step 2: the record's field, the two files, the rules.**
- [ ] **Step 3: the publisher and its wrapper.**
- [ ] **Step 4: run the checks**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 4.2: the procedure's document

**Covers:** 3

**Files:**
- Modify: `docs/operations.md` ("Publish a weforge release")

**Brief:**

"Publish a weforge release" says: the hand-off comes from the repository
the version's tag is in, the Hub's for versions up to 0.2.0 and
weforge-method's (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`) from 0.3.0-rc.1, by
the release guide there (`weforge/docs/release.md`); the task starts once
the tag answers at that repository's seed address (`git ls-remote
https://seed.weforge.build/<rid without rad:>.git
refs/tags/releases/<version>`); step 2 records `repository` with the
version; and the signers are kept per repository in `signers/`, each file
consistent with the script it names in its header, version by version, so
that the keys accepted for a repository's versions never narrow. Any other
place in the guide that names `allowed-signers` names `signers/`.

Verify: `tests/run --quick`.

Commit: `docs: say where a weforge version's hand-off comes from, and which signers file holds it`.

- [ ] **Step 1: write the section's changes.**
- [ ] **Step 2: run the check**; expected: pass.
- [ ] **Step 3: commit.**

### Part 5: weforge-commons, the record that amends ADR 0024

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Task 5.1, slung once this plan is merged;
it waits on nothing else, and no other part waits on it. The record tells
the next reader of ADR 0024 that the command moved ahead of the factory's
first run and that the rename is a feature of its own, and why, so it is
written from the spec. The part is done when the record, its amendment
line and the guide's example are on `main`.

**Requirements**

1. One record, Proposed, at the next free number, states the four readings
   the spec's "The records" lists for weforge-commons, each marked as the
   liaison's reading until the operator has read the spec's "Answered from
   silence", and ADR 0024 carries its amendment line.
2. The contributors' guide's example of a repository's checks on the forge
   no longer names the Hub's macOS check.

#### Task 5.1: the record, and the guide's example

**Covers:** 1, 2

**Files:**
- Create: `docs/adr/NNNN-the-weforge-command-moves-into-the-factory-s-repository-ahead-of-its-first-run.md`, `NNNN` the next free number (0042 on 2026-12-16)
- Modify: `docs/adr/0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md`, `README.md`, `CONTRIBUTING.md`

**Brief:**

The spec is in weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, at
`docs/superpowers/specs/2026-12-16-one-command-design.md`; read its "The
operator's decisions this feature carries", "Answered from silence" and
"The records". Write the record in this series' form (`# N. Title`,
`Date:`, `## Status` with `Proposed`, the `Amends` paragraph linking ADR
0024, then Context, Decision and Consequences), as ADR 0041 shows it. It
records: the `weforge` command moves into the factory's repository ahead
of the factory's first run; the factory's repository takes the name
`weforge` in a feature of its own, after `factory-definition`'s and
`light-install`'s builds and before the factory release's first final
release, and whether the pack keeps its name is brought to the operator by
that feature; the command's contract moves with the command, and the Hub
keeps the contracts of its own interfaces, among them one for the
`.weforge` directory; and the factory's repository takes up the command's
version line at `0.3.0-dev`, its candidate `0.3.0-rc.1`. Each of the four
is stated as the liaison's reading until the operator has read the spec's
"Answered from silence", in those words, with the reason the spec gives.
The operator's decisions of 2026-12-05 that the record rests on are cited
with their dates and reasons as the spec's table gives them.

Under ADR 0024's Status add `Amended <date> by [ADR NNNN](<file>): the
weforge command moves into the factory's repository ahead of the first
run, and the repository's rename is a feature of its own.` Add the record
to `README.md`'s index, newest first. In `CONTRIBUTING.md`'s example of a
repository's checks on the forge, the Hub's appended actions lose the
`aarch64-apple-darwin` target and the `cargo xtask check-macos` action;
`cargo xtask check-versions` stays.

Verify: `cargo test` (the repository's `Checks:` line).

Commit: `Record that the weforge command moves into the factory's repository ahead of its first run`.

- [ ] **Step 1: fetch, and read the next free number.**
- [ ] **Step 2: write the record, the amendment line, the index's row and the example.**
- [ ] **Step 3: run `cargo test`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 6: weforge-explorer, the Pages guide's sentence

Repository weforge-explorer, rig `weforge-explorer` (prefix `wx`). Built by
the dispatched path: one convoy over Task 6.1, slung once 0.2.0 is
published (Deploy D2): the publication is what makes the guide's sentence
false. The part is done when the sentence names 0.2.0 on `main`; the site
serves it once weforge-infra's pin of the Explorer moves to that commit,
which Deploy D7 does.

**Requirements**

1. The guide to Pages says that `weforge status` ships in the release
   0.2.0, which the site's install script installs.

#### Task 6.1: the sentence

**Covers:** 1

**Files:**
- Modify: `src/marketing/docs/pages.md`

**Brief:**

Under "Check your status", the sentence says that `weforge status` ships
only in the release candidate `0.2.0-rc.1`, installed with its own script,
and that the release `0.1.0` does not carry it. Replace it with:
``weforge status` reads it; it ships in the release `0.2.0`, which
`https://weforge.build/install.sh` installs.`` Nothing else changes: the
verbs on the site change with the factory release (the spec's "The seams",
1).

Verify: `rm -rf node_modules && scripts/weforge-check` (the repository's
`Checks:` line); `npm run test:e2e -- --project chromium`, which the
repository's instructions ask before a change to the site merges.

Commit: `Say that weforge status ships in the release 0.2.0`.

- [ ] **Step 1: change the sentence.**
- [ ] **Step 2: run the checks**; expected: pass.
- [ ] **Step 3: commit.**

## The deploy

The deploy is nine tasks, each labelled `deploy` and filed by the Mayor in
the scope named, one after another unless a line says otherwise, with four
of them the operator's acts. Each is charged to a hand, or to the rig's
dispatched path where it says so. A task that writes an act file ends when
the file is written; the act's task begins when its output comes back.

| Task | Scope | Who | Waits on |
| --- | --- | --- | --- |
| D1 | weforge-infra | its dispatched path, or a hand | Part 1 done (the hand-off issue) |
| D2 | weforge-infra | a hand | D1 |
| D3 | city | the operator, Act B | D2 |
| D4 | weforge-method | a hand | Part 2 merged; D3 |
| D5 | city | the operator, Act C | D4 |
| D6 | weforge-method | a hand | D5 |
| D7 | weforge-infra | a hand | D6; Part 4 merged; Part 6 merged |
| D8 | city | the operator, Act D | D7 |
| D9 | weforge-method | a hand | D8 |

**D1, 0.2.0's record.** By weforge-infra's "Publish a weforge release",
steps 1 to 4: the hand-off issue from Task 1.5 opens it; add 0.2.0 to
`releases.json` with its tag, commit and fifteen digests, `latest` moved
to it, and, if Part 4 has merged, `"repository":
"rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr"`; if Part 4 has not merged,
`tests/seed-publish.nix`'s literal `latest` (line 27) is changed to read the
record's own, as Task 4.1 has it; the seed's pin does not move; `tests/run`;
merge; deploy `metal-1` as "Deploy and roll back" says; "Deploy the seed"
step 1 in the guest. Done when the guest carries the record.

**D2, 0.2.0 published.** Step 5: copy the hand-off's fifteen files from
`/var/mnt/scratch/one-command/hub-release/release/artifacts/0.2.0/` on Babbie into a fresh staging
directory in the guest, and run `sudo weforge-seed-publish 0.2.0
<staging>`; expected `{"latest":"0.2.0","release":"published","version":"0.2.0"}`.
Step 6, from Babbie: `curl -fsS https://weforge.build/releases/weforge/latest`
reads `0.2.0`; `curl -fsS https://weforge.build/install.sh` is byte for
byte the release worktree's `release/artifacts/0.2.0/install.sh`; one archive and its `.sig`
match the record. Then write Act B as one act file, with the seed's pin
read from `os/guest/seed/tools.nix` as it then stands. Done when the act file
is with the Mayor. Part 6 may be slung from here.

**D3, Act B.** The operator's; expected output as the act names. When it
comes back, remove the Hub's release worktree (`git -C ~/src/weforge
worktree remove /var/mnt/scratch/one-command/hub-release`). Part 3 may
start from here, once Part 2 has merged.

**D4, the candidate's release patch, and Act C prepared.** In
weforge-method, on a branch of its own: set `[workspace.package]`'s
version to `0.3.0-rc.1` (the changelog keeps "Not yet released."), `cargo
build` for the lock; `nix flake check`; `cargo xtask check-versions`; the
command's native suites by name with Radicle's tools, as
`weforge/docs/release.md` gives them.
Open the patch and merge it by the dispatched path's procedure or the
Mayor's merge. Then make the factory's release worktree from the merged
commit (`git -C ~/src/weforge-method fetch rad` and `git -C
~/src/weforge-method worktree add --detach
/var/mnt/scratch/one-command/factory-release rad/main`). **The Mayor holds
every other merge to weforge-method from this merge until D6's merge**: between them `main` carries a released form
that `cargo xtask check-versions` holds to its tag, and every other
feature's preflight would fail. Read the Hub's identity's
`xyz.radicle.crefs` payload (`rad inspect --identity
rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`) and write Act C as one act file with
that payload exactly.

**D5, Act C.** The operator's.

**D6, the candidate qualified and handed off, and `main` back to `-dev`.**
Immediately after Act C: a patch that sets the version back to
`0.3.0-dev`, `cargo build` so that `Cargo.lock` follows, `nix flake check`
and `cargo xtask check-versions`, merged, which ends the Mayor's hold. Then,
in the factory's release worktree at the tag, `weforge/release/qualify
--version 0.3.0-rc.1 --artifacts weforge/release/artifacts/0.3.0-rc.1
--live` in `debian:12`, ARM64 as the Global
Constraints say; and the hand-off issue in weforge-infra as the factory's
release guide says, naming weforge-method as the repository.

**D7, the candidate's record and publication.** In weforge-infra, by
"Publish a weforge release" as Part 4 left it: record `0.3.0-rc.1` with
`"repository": "rad:z2LuffJQq988nTwt4xePkdaD8kpYE"`, `latest` unchanged;
and, in the same patch, move the Explorer's pin in
`os/guest/seed/explorer.nix` to Part 6's merged commit by the guide's
procedure for it, so the site serves the corrected Pages guide;
`tests/run`; merge; deploy `metal-1`; "Deploy the seed" step 1; publish
from `/var/mnt/scratch/one-command/factory-release/weforge/release/artifacts/0.3.0-rc.1/`,
expected `{"latest":"0.2.0","release":"published","version":"0.3.0-rc.1"}`;
`latest` reads `0.2.0` and `/install.sh` is 0.2.0's script, byte for byte;
`https://weforge.build/` serves the guide to Pages naming 0.2.0. Then write
Act D as one act file.

**D8, Act D.** The operator's. When it comes back, remove the factory's
release worktree (`git -C ~/src/weforge-method worktree remove
/var/mnt/scratch/one-command/factory-release`).

**D9, the delivery's checks.** The spec's "The delivery and its checks",
each a run whose evidence is kept in weforge-method's
`docs/evidence/2026-12-one-command.md`, committed with a patch:

1. 0.2.0 published: D2's readings, and the guide to Pages as D7 read it
   from the site.
2. The candidate released: D7's readings and Act D's record.
3. A clean install of the candidate by its own script: `weforge/release/qualify
   --version 0.3.0-rc.1 --served --image <image>` for `docker.io/library/debian:12`,
   `docker.io/library/ubuntu:22.04`, `docker.io/library/ubuntu:24.04`,
   `registry.fedoraproject.org/fedora:44` and `docker.io/library/alpine:3.22`,
   with `--live` in `debian:12`.
4. An install over the present command: `weforge/release/qualify --version
   0.3.0-rc.1 --served --over 0.2.0 --image docker.io/library/debian:12`.
5. The platforms, said as they are: Linux on x86-64 run; ARM64 run or not,
   as the check found; the macOS archives built, signed and linted and not
   run.

Each run's two host readings go in the evidence, and a run whose readings
differ fails the deploy. The deploy is done when the evidence is merged.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1, the Hub | this plan merged |
| 2, weforge-method | this plan merged; Part 1 done |
| 3, the Hub | Part 2 merged; D3 |
| 4, weforge-infra | this plan merged |
| 5, weforge-commons | this plan merged |
| 6, weforge-explorer | D2 |
| The deploy | as its table says |

The Mayor holds the Hub's other merges from Task 1.2's merge to Task
1.4's, and weforge-method's other merges from D4's merge to D6's: in each
window `main` carries a released form that the repository's version check
holds to its tag.

`light-install`'s part 3 waits on this feature's Part 2 merged, by the edge
task the store holds titled "one-command part 2 merged", which Part 2's
merge closes. Its part in weforge-infra and this feature's Part 4 wait on
nothing of each other.

## What each part needs before the sling

| Part | On the rig's `main` before the sling |
| --- | --- |
| 2 | this plan and the spec; Part 1's pin recorded on its bead |
| 4 | nothing of this feature's; the briefs carry what they need |
| 5 | this plan and the spec |
| 6 | nothing of this feature's |

Each rig part's beads and build inputs are made from this plan by `gc
weforge-method derive <plan> --part <n>`, which also prints the variables
the Mayor slings with. Each passed `--dry-run` before this plan merged.

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| the command builds and passes its everyday suite in the factory's repository at the commit that merges, and `nix flake check` passes there | Part 2, Tasks 2.1 to 2.4; publish's preflight at Part 2's merge |
| the Hub's repository holds no copy of the command, and its checks pass without it | Part 3, Task 3.3 |
| `latest` names 0.2.0, `/install.sh` is 0.2.0's script, and the site's guide to Pages names 0.2.0 | D2; Part 6, served by D7's move of the Explorer's pin |
| `0.3.0-rc.1` is served under its version, registered in the factory repository's release record, and `latest` and `/install.sh` are unchanged by it | D7; Act D |
| the delivery's five checks are run and their evidence is published, and each run's two readings of the host show nothing left | D9 |
| the two records are written, and each reading in the weforge-commons record is either confirmed by the operator or still marked as a reading | Task 5.1; Task 2.8 |

## Left to the builder

Within the spec and the Decisions above:

- The command's internals below the behavior the briefs give: how the
  carried verbs reach their new verb's code, and how the top-level
  `status` chooses its report.
- The exact form of the unit test hooks a task needs, within the files it
  names.
- Which tools the command's check needs in the sandbox, found by running it.
- The Containerfile's base image digest, read at the build.

## Left to the Mayor

- **The edges**: Part 2 on Part 1 done; Part 3 on Part 2 merged and D3;
  Part 6 on D2; D7 on Part 4 and Part 6 merged; the deploy's chain. The edge for `light-install`'s part 3
  is placed and is closed by Part 2's merge.
- **The two holds on merges**: the Hub's from Task 1.2's merge to Task
  1.4's, and weforge-method's from D4's merge to D6's.
- **The four act files**, written by the tasks before them, sent to the
  operator, and the output brought back to the task after.
- **The hands for Parts 1 and 3**, started in the Hub's repository with
  `gc weforge-method hand city <slug> --repo ~/src/weforge`, and the hands
  for the deploy's tasks.
- **For `light-install`'s hand that settles names before its part 3**:
  the command's crate is `weforge/`, its package `weforge`; this feature
  gives the flake no static build of the command, so its Task 3.4 builds
  one; its Task 7.1 runs the Hub's verbs' suite as `cargo test -p weforge`;
  the command's build script watches `../Cargo.toml` and `../Cargo.lock`,
  and gains `../install` when the command depends on `install/` by path,
  which the stamp test in `xtask` then requires; and weforge-method's
  `Checks:` line is `nix flake check`, then `cargo xtask check-versions`,
  where its Global Constraints say `nix flake check` alone.
- **For `factory-definition`'s part 6 at its sling**: its Task 6.3 reads
  `weforge/src/`'s printed strings beside `src/`'s (The order against
  `factory-definition`'s parts on the word); its Task 6.5 rewrites the
  README, the delivery document and the roadmap, which Task 2.8 also
  changes, so whichever merges second is built on the first.
- **The record numbers** in weforge-commons and in weforge-method's series,
  where another feature takes the next free one first.
- **What the spec leaves to the Mayor** stands as the spec lists it.

## Library

The need: at the depth of a technique, how to test that a command-line
program's renamed verbs and the old names it carries behave identically
except for one line, how to keep a consumer's suite runnable against a
pinned provider and against the provider's tree, and how to verify a first
release from a new pipeline before it is the default, answered as
techniques with their preconditions, to settle the plan's tests and
release steps. The spec's Library section answers the architecture's
questions, and its record holds those readings; this plan's reading is its
own.

The reference library was read, by a delegated reading at the depth of a
technique. The record holds the passages cited, at
`pentaxis93-library: citations/weforge-method/2026-12-16-one-command.md`.
Where this plan's judgment rests on a passage, the text says so by the
passage's number in the record, as "(library record, 1)", and the
judgment is the plan's own: the carried verbs are tested as a parallel run
through both names on paths that change nothing (library record, 1); the
candidate's runs are checks of a release that is served and not yet the
default, which writes to the live seed only by a throwaway repository the
run removes (library record, 2 and 3).

The library held nothing adequate on two of the plan's questions, and the
record lists the terms searched for each: a technique for comparing a
program's output, exit status and standard error across two names
(characterization, golden-master and approval tests); and replacing a
pinned dependency by a provider's working tree for one run. What this plan
says on those is its own.

The record lists three corrections to the catalogue.

## The review's round

The plan was read by a model of another family than its author's
(weforge-commons ADR 0040): Gemini through the Antigravity CLI, Orchestrator
(Neon) requested, read-only in plan mode from this checkout, with the spec,
the plan and read access to the four other repositories, and none of the
author's context. The run's transcript shows `gemini-4-neon-high`.

**The first reading, 2026-12-16**: 15 findings, 7 blockers, 6 major, 2
minor. All were checked against the files and taken.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | nixpkgs' vendoring copies a Git crate's inherited `path` dependencies verbatim, so `registry-testing` and `registry` would not resolve; the lock carries eight Hub crates, not five | `nix/hub-vendor.nix` rewrites those paths to version requirements, as `cargo package` does; the pin's test counts five direct and eight in the lock (Decisions; Tasks 2.1 and 2.2) |
| 2 | The install script refuses a `-dev` version, so a rehearsal cannot be qualified through it | a rehearsal is checked by its checksums and by running the unpacked command; `qualify` takes released forms only (Tasks 1.1 and 2.7) |
| 3 | The copied documents' links to the Hub fail the pack's link test before Task 2.6, and the README's absolute links point at files the Hub drops | Task 2.1 turns them into citations; Task 2.6 rewrites the absolute links |
| 4 | The command's check named `-p xtask` before `xtask` exists | Task 2.2 tests `-p weforge`; Task 2.3 adds `-p xtask` |
| 5 | The Hub's `main` stays at the tagged `0.2.0`, so every later Hub change fails its version check | Task 1.4 returns it to `0.2.1-dev` at once after the tag, with the Mayor holding the Hub's merges between |
| 6 | The seed's pin names no tag, so `check-seed --expect` cannot be filled in | Act B runs `check-seed` without `--expect` and compares the pin by hand, as weforge-infra's guide says for a pin without a tag |
| 7 | `ops`'s tests do not build outside Nix, and `tests/run --help` lists no checks | Task 4.1 verifies with `tests/run --check ops seed-releases seed-publish` |
| 8 | The site serves the Explorer at weforge-infra's pin, which nothing moved | D7 moves the Explorer's pin to Part 6's merge and reads the guide from the site; Task 6.1 runs the end-to-end suite |
| 9 | Tagging and building in the rig's checkout would fail its clean-tree check and leave it on a detached tag | each release is tagged and built in a worktree made for it and removed after its registration (The operator's acts; Tasks 1.3, D3, D4, D8) |
| 10 | weforge-infra's publish test reads `latest` as a literal `0.1.0` | it reads the record's own (Task 4.1; D1) |
| 11 | The carried verbs' help could not equal the new verbs', a write in a shared fixture changed what the other run read, and the top-level `status` would advertise arguments it refuses | the old name is rewritten to the new verb before the parse; each run has its own fixture; the refused arguments are hidden; the verbs built at run time are named (Decisions; Task 2.4) |
| 12 | `--served` would install `latest`, and the native suite runs one case at a time | `qualify` always passes `WEFORGE_VERSION`; `--test-threads=1` (Tasks 1.2 and 2.7) |
| 13 | The return to `-dev` left `Cargo.lock` at the candidate's version | D6 builds and checks before it merges |
| 14 | weforge-infra's commit subjects take an area prefix, and its `AGENTS.md` does not name the signers file | the prefix is the repository's; Task 4.2 changes the guide alone |
| 15 | A link in the Hub's crate, the order of the flake's checks, literals in `xtask`'s tests, and where the records are indexed | named in Tasks 2.1, 2.2, 2.3 and 2.8 |

**A second pass, 2026-12-16**, read only the revision, for whether each
finding was met and whether a change had broken something else. It found
twelve met and three met in part, and gave 6 findings, 1 blocker, 4 major,
1 minor, all in the revision. All were checked against the files and
taken. The run's transcript shows `gemini-4-neon-high`.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | A vendored Hub crate's dependency rewritten to a `version` alone names crates.io, a source the lock does not have | the rewrite gives `git` and `rev` at the pin, the source the lock records (Decisions) |
| 2 | The pack's Python has no TOML writer | the rewrite runs with `tomli-w` (Decisions) |
| 3 | nixpkgs' setup hook needs the vendored directory's name, its `Cargo.lock`, and writable copies of linked crates | the derivation is `cargo-vendor-dir`, keeps `Cargo.lock` and copies with links dereferenced (Decisions; Task 2.1) |
| 4 | From the command's README the contract is `docs/contract.md`; its link to the `.weforge` section points at what stays in the Hub; one link into the Hub had no `/tree/main` | the targets are given from each file; that link stays a citation of the Hub's new contract; every link into the Hub is found and the Rust version follows (Task 2.6) |
| 5 | The rehearsal ran before the scripts were committed, and the build refuses an unclean tree and builds `HEAD` | the scripts and guide are committed first, then rehearsed (Task 2.7) |
| 6 | The root README links records inline and has no list | the record is linked inline (Task 2.8) |

**A third pass, 2026-12-16**, read only the second revision. It found the
six met, one of them but for a detail, and no blocker and no major finding;
it gave 2 minor findings, both taken. The run's transcript shows
`gemini-4-neon-high`. The review has passed.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | A copy out of the store keeps its read-only modes, so the rewrite could not write | the copy does not keep modes (Decisions) |
| 2 | Where the flake takes the pin was not said, and a literal would be a copy the pin's test does not hold | the flake reads it from `weforge/Cargo.toml` (Decisions) |

The changes made for the third pass were not read again from outside: the
plan's author checked them against the files and ran the four rig parts
through `derive --dry-run`.
