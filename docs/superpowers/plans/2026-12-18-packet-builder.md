# packet-builder: implementation plan

Date: 2026-12-18. Status: planned by the packet-builder hand, alone, from the
spec the liaison approved on 2026-12-18 and the liaison's records of the
three specimens; reviewed by a model of another family than its author's,
whose findings are taken in (The review's round). Part 1 passes
`gc weforge-method derive --dry-run`. Slug: `packet-builder`. Home:
weforge-method, the WeForge pack.

> **For agentic workers:** Part 1 is a rig part built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor). A
> task's bead carries its brief, and the brief is read with this plan's
> Global Constraints and Decisions; nothing else of the plan is needed.
> Parts 2a and 2b are worked by hands and by the liaison, charged by the
> Mayor (Parts, in order). Steps use checkbox (`- [ ]`) syntax.

**Goal:** the liaison cuts a complete, manifested packet for the Gemini app
from a question and the live repositories with one command run outside its
own context, reads back about ten lines, and counts every packet's misses so
that the builder improves with use.

**Architecture:** one Rust program, `weforge-packet`, behind the pack
command `gc weforge-method packet`, does every mechanical step with no
model: it reads the city's `packets.toml`, pins each repository's commit,
inventories tracked files through a default-deny privacy gate, pairs rules
with the code that enforces them, searches every public repository for
readers of renamed names (and looks locally, saying only that they exist,
where its reach ends), reads the standing decisions whole with store IDs
redacted, and assembles the packet and its manifest. One read-only selector
pass, on the model `capacity.toml` gives the `research` kind, runs in a
staged copy of the authorized tracked files and returns a ranked selection;
the program puts back any direct hit the selection dropped. A ledger under
the city's `.gc/` keeps every packet, manifest and miss, and a miss closes
as fixed only on a checked rerun or a passing test. A pack skill, its
selection rules and a question-kind matrix carry the judgment's
instructions; the liaison's prompt gains one pointer.

**Tech Stack:** Rust 1.98.1 in the pack's crate with its existing
dependencies (`clap` 4, `serde`, `serde_json`, `regex`, `toml` 0.8, `libc`;
`tempfile` for tests), no new crate (weforge-commons ADR 0014); git 2.54 on
`PATH`; bd 1.3.2 for the stores; Claude Code 2.1 (`claude --print
--restricted`) as the selector's harness; Nix flakes for the build and
`nix flake check`.

**Spec:** `docs/superpowers/specs/2026-12-18-packet-builder-design.md`
(weforge-method), cited as "the spec".

## Global Constraints

Every brief includes these.

- **Building and checking.** The pack's crate is the repository's root. On
  Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/packet-builder/target`. Wrap every
  `nix build` and `nix flake check` in `flock /var/mnt/scratch/heavy-run.lock`
  with no timeout, one Nix command at a time, `free -m` first. A tool call
  ends after ten minutes, so a Nix command that may take longer is started
  detached (`setsid -f nohup flock /var/mnt/scratch/heavy-run.lock nix flake
  check </dev/null >/var/mnt/scratch/packet-builder/<task>-check.log 2>&1`)
  and read from the log's end. weforge-method's `Checks:` line is `nix flake
  check`. A task's own verification runs the tests it names, then `cargo
  clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- **The program's tests.** Every test of `weforge-packet` lives in
  `tests/packet.rs` (one integration-test binary, so that `--verified-test`
  can name it, Decisions "Checked closure") or in `#[cfg(test)]` modules
  under `src/packet/`. They build synthetic repositories with `git` in a
  temporary directory (git is on the check's `PATH`), set
  `WEFORGE_PACK_DIR` to `env!("CARGO_MANIFEST_DIR")`, and give `bd`,
  `claude`, `codex` and `cargo` as stand-ins: the test double in answers
  mode or `support::stand_in` scripts, through `tests/support`'s `Harness`.
  Every run of the program sets `HOME` to a directory of the test's own and
  removes `XDG_STATE_HOME` (as `tests/item.rs` does), so that the default
  notebook path the gate checks is the test's. No test runs a real model,
  reaches the network, or reads the operator's home; no gating test is
  retried until it passes (library record, 3).
- **Test layers** (library records, 1, 4 and 5). Most tests are unit tests
  of pure functions in the module that owns them (classification, glob
  matching, redaction, pairing, rendering, ledger folds). Each subcommand
  has at least one test that runs the built program over synthetic
  repositories and asserts its exit code, standard output and the files it
  wrote. Every refusal the spec names has a test of its own that asserts
  exit `3` and that no packet, manifest or ledger line was written (library
  record, 7).
- **What tests never freeze.** No test asserts the wording of
  `skills/packet/SKILL.md`, `skills/packet/selection-rules.md` or
  `agents/liaison/prompt.template.md` (the standing decision of 2026-11-19).
  Tests check machinery, invariants, layout, pointers and non-repetition.
- **The public pack.** Nothing in the pack's files, tests, fixtures,
  commits or ADR names a host, a home path, a private repository, a private
  file's name or contents, a model ID, a store ID or a book. Fixtures use
  invented repository names (`site`, `commons`, `infra`, `workings`) and
  invented model IDs (`model-mid`, `model-heavy`). The program names no
  repository: every repository it knows comes from `packets.toml`.
- **Public text.** Every bead, mail, patch and commit message names the
  change by its slug, `packet-builder`, never by a store ID. Commit
  subjects are one imperative sentence with no prefix and no attribution
  lines. No em-dashes. Words a person reads are plain American English
  (weforge-commons ADR 0037).
- **Records.** The pack's record takes the next free number in
  `docs/adr/` at the build (`git fetch` and `rad sync --fetch` first), is
  Proposed until a release contains it (ADR 0001), and names no model or
  version. Historical records under `docs/adr/`, `docs/evidence/` and
  `docs/superpowers/` keep their words.
- **One chain.** A part's blockers form one chain: each task is blocked by
  the one before it alone. A task ends with one commit unless its brief
  names two.

## Review Focus

Inputs the spec implies that no single task's tests exercise by themselves;
each line's test is in the task named.

1. **The boundary from every side.** One table of every refusal case the
   spec's Tests list names, (a) to (f), with an unrecognized repository,
   destination and path, is decided by the gate (Task 1.5) and then run
   through the built program, asserting exit `3` and nothing written for
   each row (Task 1.7); a repository or destination absent from
   `packets.toml` is refused rather than admitted.
2. **What the selector can read.** A test lists every file under the staged
   workspace and asserts that each is a tracked file at the pinned commit of
   an authorized repository, a copy of an allow-listed private file, or one
   of the program's own inputs; and that no symbolic link, ignored file or
   untracked file is there (Task 1.8).
3. **Direct hits survive the model.** A canned selection that omits a rule,
   an enforcer, a dependency hit and a reading-list document still yields a
   packet that carries all four (Task 1.8).
4. **The reply's contract.** The parser that reads the selector's reply
   passes on the canned replies the tests use and on a recorded real reply
   reduced to the fields read, so the stand-in cannot drift from the
   harness (library record, 3; Task 1.8).
5. **No store ID leaves.** The rendered decisions and beads context holds no
   token of any prefix the city's stores use, including the liaison's store
   and wisps (Task 1.4).
6. **A fix that is not there cannot close a miss.** `miss close
   --disposition fixed` refuses a rerun cut before the fix commit, and a
   test run on a checkout that lacks it (Task 1.9).

## Decisions this plan makes

The spec leaves these to the plan ("Left to the plan" and "Unverified
repository claims"). Each is taken here, and the briefs build on it.

### The parts and their derivation

`gc weforge-method derive` reads `--part <n>` as a whole number
(`src/bin/derive.rs`, `part: u32`) and makes beads in one rig's scope alone.
The spec's Part 1 is one rig, weforge-method, and derives. Its Parts 2a and
2b keep their names here: 2a spans pentaxis93-nix-config (not a rig),
weforge-infra and the city, and 2b is the city's configuration and the
specimens' runs, so neither is one rig's convoy. Their tasks are filed by
the Mayor and charged to hands and to the liaison, as weforge-method's
github-adapter plan works its Parts 3a and 3b. A heading `### Part 2a:`
does not match derive's `Part 2:` prefix, so it cannot be read as a part.

### The verified claims

The spec's "Unverified repository claims" were checked on Babbie on
2026-12-18, and the plan builds on what was found:

1. **The specimens' material.** The liaison's records of the three cases
   are on the city's host at `~/cities/weforge/.gc/weforge-packet/acceptance/`,
   outside git, one directory per case, each with a record of its sources,
   commits and what the design lacked (received 2026-12-18 15:51Z). They are
   private; this plan takes from them only public facts about public
   repositories. What they settle:
   - **Case 1** (destination-metadata-schema): the packet as sent does not
     survive, and its escapewheel.org commit is not verified; `4d7b1dff` is
     the commit the design's review read, an upper bound. Its lacked list
     has twelve items: five groups of rules, enforcers and sources the
     review had to read, and seven facts the design asserted that the
     repository had not established.
   - **Case 2** (wheel-architecture): the packet survives whole, and its
     header and its 68 escapewheel.org sources fix its commit at
     `b84adbca`, not `e38e9563` (the commit the design's review read). Its
     lacked list has nine items. It is the only case that can be compared
     with the packet as sent.
   - **Case 3** (the formulation of 2026-12-17): the packet does not survive;
     its commits are inferred, escapewheel.org at `bba3cf5a`. Its lacked list
     is three items (the graph, the Morphology, Camber), from the drift
     record alone. A packet of the next morning's formulation survives with
     verified commits and is kept beside it as reference only.
   - Review records exist for Cases 1 and 2, outside git, though the spec
     says none does; the spec's notes on them are corrected here and not in
     the spec.

   Cases 1 and 3 are therefore assertions that the builder's packet, cut at
   the stated commits, carries the material each lacked item needed; they
   are not comparisons with the packet as sent, which is lost. Case 2 is
   both. Every public path the spec's cases name exists at its case's
   commit. Line numbers differ from today's (for example `REFERENCE` is at
   `check.rs:260` at `4d7b1dff`), so assertions name paths, never lines.
2. **The selector's harness.** `claude --print --restricted
   --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep"
   --no-session-persistence --output-format json --model <id>`, run in a
   directory holding a file, a symbolic link to a file outside it and a
   link to a directory outside it, read the file and refused both links and
   an absolute path outside it, each "outside the working directory". The
   JSON reply has no top-level `model`; the models that ran are the keys of
   `modelUsage`. `result` holds the reply's text and `is_error` its failure.
   Staging still writes no symbolic link (Staging), so the boundary does not
   rest on the harness alone.
3. **codex.** No read confinement for `codex exec` was found; the program
   refuses `codex` as the selector's provider (exit `1`) as the spec says.
4. **Backups.** weforge-infra's Babbie guest backs up the whole home and
   excludes named stores' Dolt directories, caches, `*.tmp` and
   `<city>/**/.gc/tmp` (`os/guest/babbie/default.nix`), so
   `<city>/.gc/weforge-packet/` rides the existing backup and needs no rule.
   The backup fails a night on a file that vanishes while it reads, so every
   short-lived file of a cut (the staged workspace, a default scan's output,
   the build's intermediate files) is made under `<city>/.gc/tmp/weforge-packet/`,
   which the backup excludes, never under the ledger's directory.
5. **The Gemini app's upload limit** could not be read from Babbie.
   `--max-file-bytes` stays optional with no default; Part 2a's first live
   cut records whether the app took the packet whole.
6. **`GC_PACK_DIR`.** No pack command reads it today, and
   `commands/packet/run.sh` does not rely on it (spec, as written).
7. **pentaxis93-nix-config** carries `song-release` at
   `modules/song-release.nix` and `modules/song-release/package.nix`. At
   `cea99cdf`, its last commit before Case 2's time, `song-release` is named
   in those two files and in `README.md`, `AGENTS.md`, `checks/weforge.nix`,
   `flake.nix` and `hosts/weforge/default.nix`, and
   `modules/song-release/package.nix` names `tools/take-release.sh`; none of
   its files names `take-entry`, `working.toml` or `/entries/`. Case 2
   therefore adds `--symbol song-release` (Task 2b.2), so that the packaging
   is a mechanical hit as the spec's Case 2, item 6, expects.
8. **The next ADR number** is read at the build (Global Constraints).
9. **derivation-method's file** is not yet written; Task 2b.1 sets
   `derivation_method_file` once it merges.

### The program's layout

```text
src/bin/packet.rs        the command line (clap), main and exit codes
src/packet/mod.rs        PacketError, Env, re-exports
src/packet/config.rs     packets.toml: repositories, classification, --dest
src/packet/glob.rs       allow-list and selection glob matching
src/packet/git.rs        git calls on raw bytes: HEAD, branch, ls-tree, cat-file, status, grep, log
src/packet/inventory.rs  pinning, tracked inventory, the circle-opening boundary
src/packet/rules.rs      rule documents and their two-hop enforcers
src/packet/adr.rs        ADR index with Amends and Supersedes chains
src/packet/deps.rs       incoming readers, public and out of reach
src/packet/beads.rs      the standing decisions whole, the slug's epic, siblings
src/packet/redact.rs     store-ID redaction and its check
src/packet/matrix.rs     skills/packet/matrix.toml
src/packet/scan.rs       stage 1: scan.json
src/packet/privacy.rs    the gate: every refusal, templated reasons
src/packet/selection.rs  selection.json: the plan's type and reader
src/packet/stage.rs      the selector's staged workspace
src/packet/selector.rs   model resolution, the harness call, the reply
src/packet/assemble.rs   stage 3: packet, manifest, split
src/packet/ledger.rs     packets.jsonl, misses.jsonl, manifests/, ids, locks
src/packet/audit.rs      audit
src/packet/miss.rs       miss add, close and list
src/packet/stats.rs      stats
```

`src/lib.rs` gains `pub mod packet;`. The program does not reuse
`close.rs`'s helpers, whose error type is the hand's `Stop`. Its git calls
go through `packet::git`, which runs `git` itself with
`std::process::Command` and the caller's environment, takes optional
standard input as bytes and a list of allowed exit codes, and returns
standard output as bytes: never through `crate::process::run` or
`run_bounded`, which read output as UTF-8 and would corrupt a binary blob's
offsets in `git cat-file --batch`. `git grep` exits `1` when nothing
matches, so its callers allow `1` and read it as no hits. A failure maps to
`PacketError::Failed`. The other bounded calls (`bd`, the selector) use
`crate::process::run_bounded`; JSONL appends use
`crate::capacity::readings::{locked, append_lines, load_lines}`; time comes
from `crate::clock::now(env)`, which honors `WEFORGE_NOW` for tests.

### Errors and exit codes

`PacketError` has three variants, as `weforge-item`'s `ItemError` does:
`Failed(String)` exits `1` (a git, bd or harness failure, a selector reply
that cannot be used, a model mismatch under `--strict-model`, `codex` as
provider), `Usage(String)` exits `2` (invalid arguments, an unreadable or
invalid `packets.toml`, `capacity.toml` or `matrix.toml`), and
`Refused(String)` exits `3` (every refusal the spec lists for exit `3`). The
message names the rule and the repository, never a private path or private
content: a refusal for a private repository's path says "a path of
<repo> outside its allow-list", and the path itself is not printed. Main
prints the message on standard error and exits with the code.

### `packets.toml`

The program reads `<city>/packets.toml`, or the file `--config <path>`
names (a global flag, for the specimens' runs, Task 2a.3). Unknown keys are
refused (`deny_unknown_fields`, exit `2`), and the file holds no model,
provider or effort key. Its form:

```toml
dir = "<city>/.gc/weforge-packet"        # required: the ledger
out_dir = "<city>/.gc/weforge-packet/packets"  # optional; default <dir>/packets
selector_timeout_seconds = 300           # optional; default 300
derivation_method_file = "<repo path>/<file>"  # optional; design kinds refuse without it

[repos.<name>]
path = "<absolute path>"                 # required
public = true                            # required: true or false
always = false                           # optional: its rules and ADRs ride every cut
local_dep_scan = false                   # optional: scanned locally when out of reach

[repos.<name>.reading_lists]
<kind> = ["<path>", ...]                 # entry-point documents only

[privacy]
never_include = ["<absolute path>", ...]

[privacy.app_reachable.<name>]
path = "<absolute path>"
local_dep_scan = true
stage_boundary = "circle-opening"        # optional; the only boundary known
allow = ["<glob>", { pattern = "<glob>", kind = "<file kind>" }, ...]
```

A repository name is a TOML key (quoted when it holds a dot,
`[repos."escapewheel.org"]`). A name in both `repos` and
`privacy.app_reachable` is refused (exit `2`). An `allow` entry's `kind` is
the file kind its templated reason gives (Templated reasons); a bare string
has the kind `allow-listed file`.

**Classification** (`config::Classified`): a repository is `Public` when
`[repos.<n>]` has `public = true`; `AppReachable` when it is under
`[privacy.app_reachable.<n>]`; `Private` when `[repos.<n>]` has
`public = false`; and `Unknown` otherwise, which every gate treats as
denied. `--dest <n>` is private when `<n>` is `Private` or `AppReachable`,
and public otherwise, `Unknown` included. Naming `--dest` reads nothing of
the destination.

**Targets.** `--repo <name-or-path>` names a target repository: a name is
looked up in `packets.toml`; a path is canonicalized and matched against the
configured paths; anything else is refused (exit `3`, "not classified in
packets.toml"). At least one `--repo` is required by `scan`, `build` and
`deps` (exit `2` without one). The target set of a cut is the `--repo`
repositories, every `always = true` repository, and each `--allow-private`
repository. Rigs are not read for discovery: a rig enters a cut only by its
entry in `packets.toml`, since an unclassified rig is denied anyway.

**What a cut may read** is decided once, by `privacy::admit` (Task 1.5),
before any repository is read: every `--repo` target must be `Public`, or
`AppReachable` and named by `--allow-private` on a cut whose destination is
private; a `Private` or `Unknown` target is refused (exit `3`). Every
configured repository whose canonical path lies under a `never_include`
path, the liaison's notebook or the liaison's store is refused when the cut
would read or search it (exit `3`, "configured repository inside a
never-included place"). The derivation method's file must lie in a
configured repository that the cut admits (a `Public` one on a cut whose
destination is public) and must pass the same unconditional checks as any
packet file (Stage 3, the method).

**Pins recorded.** `city_commit` is `git -C <city> rev-parse HEAD`, or
`none` when the city is not a git repository; `packets_toml_sha256` is the
SHA-256 of the file read (`sha256sum`'s hex, computed by a small SHA-256 in
`config.rs`, since the crate has no hashing dependency; tested against
known vectors, and used too for the manifest's digests); `packets_toml_clean` is true when the file read is
`<city>/packets.toml` and `git status --porcelain -- packets.toml` prints
nothing. `binary_commit` is `crate::version::COMMIT`. `pack_commit` is the
`commit` of the `packs.lock` entry whose key is `pack.toml`'s
`[imports.weforge-method] source`, both read from the city; else
`git -C $WEFORGE_PACK_DIR rev-parse HEAD`; else `unknown`.

### Globs

`packet::glob` matches repository-relative paths: `*` matches within one
segment, `**` matches zero or more whole segments, `?` one character, and
`{a,b,c}` alternatives; nothing else is special. It is compiled to a
`regex` once per pattern. The same matcher expands `selection.json`'s globs
against the tracked inventory and checks allow-lists.

### The inventory and the circle-opening boundary

For each target repository the program records `HEAD` (full SHA), the
branch (`git symbolic-ref --short -q HEAD`, else `detached`), and the
tracked inventory from `git ls-tree -r -z --full-tree HEAD`: each entry's
mode, blob and path. Entries of mode `120000` (symbolic links) and `160000`
(submodules) are never inventoried. `git status --porcelain=v1 -z
--untracked-files=no` gives the dirty tracked paths, kept only where they
are in the filtered inventory. Untracked and ignored files never enter the
inventory, because only `ls-tree` names files. Every path that the gate's
unconditional checks refuse (Task 1.5: the secret patterns, `never_include`,
the notebook and the liaison's store) is dropped from the inventory here,
so that it never reaches `scan.json` or the staged workspace; the gate
still refuses it at Stage 3 if a plan names it.
Every other `Public` repository that `deps` searches is pinned the same way
(its commit, and the entries of its hits), so that the gate checks a
dependency hit against the commit the manifest records.

For an `AppReachable` repository authorized on the cut, the inventory keeps
only paths that match an `allow` entry, and, with `stage_boundary =
"circle-opening"`:

- a working is a directory `workings/<w>/`; its stage is the top-level
  `stage` string of `workings/<w>/working.toml` at `HEAD`, and a working
  whose file is absent or has no `stage` counts as unpublished;
- `workings/<w>/entry/**` is kept only when the working is unpublished;
- `workings/<w>/intent.md` is kept only when the working is unpublished and
  has no tracked `entry/` file, or `<w>` is `--active-working`;
- `workings/<w>/placement-notes.md` is kept only when `<w>` is
  `--active-working`;
- every other allow-listed path is kept as the allow-list says.

### Rules and their enforcers

For each target repository (`rules.rs`), working only on the filtered
inventory (so that nothing outside an allow-list is read or named):

- **Governing documents**: every tracked `AGENTS.md` and `CONTRIBUTING.md`
  at any depth, every `docs/adr/*.md`, and every `SKILL.md` at any depth.
- **Rule documents**: the governing documents; every tracked `.md`,
  `.toml`, `.json` or `.yaml` file whose repository-relative path, or whose
  path relative to the naming file's directory, appears in a governing
  document; and, one hop further, every such file named in a rule document
  found that way. Files under `docs/superpowers/` and `docs/evidence/` are
  historical records and are neither followed nor taken. At escapewheel.org
  `4d7b1dff`, `AGENTS.md` names `docs/site.md` and
  `craft/voice/voice-passages.md`, and `docs/site.md` and
  `craft/glossary/glossary-pass/SKILL.md` name `site/glossary.toml`, so
  both are found.
- **Hop 1**: a tracked source or test file (extensions `rs`, `sh`, `py`,
  `nix`, `js`, `mjs`, `ts`, `go`) is an enforcer of a rule document when the
  rule document's repository-relative path appears in it (in code or a
  comment), and the file is not itself a rule document. One `git grep -z
  -l -F -e <path> -e <path> ... HEAD -- <source globs>` per repository
  finds the candidate files; each candidate's blob is then read once
  (`git cat-file --batch`) and searched for each rule path, so that every
  enforcer is attributed to the rule documents it names.
- **Hop 2**: in the directory of each Hop 1 file, a tracked file whose stem
  equals the rule document's stem (lowercased, `-` read as `_`), or
  `<stem>/mod.rs`, is an enforcer of that rule document.

The spec's Hop 2 also names modules "directly imported/called by the Hop 1
reader". The plan takes the stem alone: in the specimen, `check.rs` imports
most of its crate, so the wider form would attach nearly every module of
`tools/site/` to every rule `check.rs` names, while the stem finds the one
companion the specimen needs (`glossary.rs` for `site/glossary.toml`,
`voice.rs` for `craft/voice/voice.md`). The selector widens from there by
judgment, and a miss traced to `scan:rule-enforcer` is how the rule would
grow.

Every rule document of a target repository and its enforcers are direct
hits when the kind's matrix row has `rules = "required"`.

### ADRs and history

`adr.rs` indexes every numbered `docs/adr/[0-9]*.md` in each target
repository's filtered inventory (an unnumbered file there, such as a
`README.md`, is a rule document and is not indexed): number
(the file name's leading digits), title (the first `# ` line), status (the
first line after a `Status` heading or a `Status:` line, verbatim), and the
numbers of every `ADR\s+0*(\d+)` match in each paragraph that begins
`Amends`, `Amended`, `Supersedes` or `Superseded`, read to the next blank
line or heading: real records wrap the reference onto the next line
(escapewheel.org's `docs/adr/0014` and this repository's `0044`), and a
bare number on such a line is a date. The index goes to `scan.json`; the ADR files themselves are
rule documents. When the matrix row has `git_log = true`, `scan` records
`git log --format='%h %aI %s' -n 200 HEAD -- <paths>` for the dependency
hits and the question's paths, rendered under the packet's decisions
section as "Commit chronology".

### The question's paths

`--question` takes a file, or `-` for standard input. `scan` reads
repository-relative paths from the question brief: every
backticked token, and every bare token that contains a `/` and matches
`[A-Za-z0-9_.*{}-]+(/[A-Za-z0-9_.*{}-]+)+`. A token that matches a tracked
path of a target repository, or expands to some as a glob, is a direct hit
with slice `changed-target`. Others are ignored.

### Incoming readers

`deps.rs` searches each pattern (every `--rename`, `--symbol`, and
`extra_dep_patterns` entry) as a fixed string with `git grep -z -l -F
HEAD`. The spec also extracts patterns from the question brief itself; the
plan does not, because a fixed-string search for the words of a brief
matches unrelated files in every repository (bare `seq` alone matches 144
of weforge-method's files), and the selector, which reads the brief, adds
the names it finds as `extra_dep_patterns`, which are searched
mechanically. The searches run:

- in every `Public` repository of `packets.toml`, recording repository and
  path, which become direct hits with slice `outside-readers` and rank `1`;
- in an `AppReachable` repository authorized on the cut, in its allow-listed
  inventory, recorded the same way;
- locally, when the repository has `local_dep_scan = true`: across the
  whole tracked tree of every `Private` repository and every `AppReachable`
  repository not authorized on the cut, and across the paths outside the
  allow-list of one that is. A hit there sets
  `out_of_reach_readers_detected = true` and records nothing else: no
  repository, path, line or count.

The local search's output is read into memory, reduced to the boolean, and
dropped; the program never writes or prints it. `deps` as its own
subcommand prints one line per public hit (`<repo>:<path>`) and, when the
flag is set, `out-of-reach: readers detected`.

### The standing decisions and beads

`beads.rs` reads the city's store with `rigs::bd_json(<city>, env, args,
20 s)`:

- the standing decisions: `bd list --label standing-decision --json -n 0
  --status open`, then `bd comments <id> --json` for each, rendered whole in
  `created_at` order as `### <created_at> by <author>` and the comment's
  text, every comment kept (additions, corrections and withdrawals
  included);
- with `--slug`: `bd list --label <slug> --json -n 0 --all` in the city's
  store, each bead rendered as its title, status and description;
- for each target repository that is a rig (by the listing `redact.rs`
  reads, `rigs::listing_or`, matched on path), its open epics: `bd list --type epic --status open
  --json -n 0` in the rig's store, titles and status alone, so that
  colliding changes are seen.

A store that cannot be read fails the cut (exit `1`); a design packet
without the standing decisions is not cut.

### Store-ID redaction

`redact.rs` builds one pattern from every store prefix the city has: the
`prefix` of each row of `rigs::listing_or(<city>, || gc rig list --json)`
(the city's own included) and the liaison's store prefix,
`crate::item::store::PREFIX`. A listing that cannot be read fails the cut
(exit `1`): redaction fails closed. The pattern is
`\b(?:<prefixes>)-(?:wisp-)?[a-z0-9]{3,}(?:\.[0-9]+)*\b`, and every match
becomes `[store-id]`. It takes any word of three or more letters or digits
after a prefix and a dash, since a real id may be all letters; a word such
as `hq-adjacent` is redacted too, which costs a word and leaks nothing. After rendering, the check runs the same
pattern over the whole decisions and beads section and refuses (exit `3`)
if a match remains. A raw bead id field is never rendered.

### The matrix

`skills/packet/matrix.toml`, read from `$WEFORGE_PACK_DIR`:

```toml
# Which builder steps each question kind takes. Repository-agnostic: no
# repository name and no file list belongs here. Revised as misses show.
[kinds.design-change]
rules = "required"
reading_lists = "if-configured"
deps = "if-named"
git_log = false
method = "required"

[kinds.schema-and-rules]
rules = "required"
reading_lists = "if-configured"
deps = "if-named"
git_log = false
method = "required"

[kinds.rename-or-cutover]
rules = "required"
reading_lists = "if-configured"
deps = "required"
git_log = true
method = "required"

[kinds.formulation]
rules = "required"
reading_lists = "required"
deps = "off"
git_log = false
method = "off"
```

`rules`: `required` or `off`. `reading_lists`: `required` (the cut is
refused, exit `3`, when no target repository configures a list for the
kind), `if-configured`, or `off`. `deps`: `required` (the cut is refused,
exit `2`, without a `--rename` or `--symbol`), `if-named`, or `off`.
`method`: `required` (refused, exit `3`, without `derivation_method_file`
at its repository's `HEAD`) or `off`. ADRs, the inventory, the standing
decisions and the beads context are taken by every kind. The four kinds are
the only values `--kind` takes. Whether private material may enter is
decided by `--dest` alone and is not a matrix column.

### `scan.json`

```json
{
  "schema": 1,
  "kind": "rename-or-cutover",
  "slug": "wheel-architecture",
  "dest": "site", "dest_public": true,
  "city_commit": "<sha|none>", "packets_toml_sha256": "<hex>",
  "packets_toml_clean": true,
  "repos": [
    {"name": "site", "commit": "<sha>", "branch": "main", "public": true,
     "target": true, "dirty": ["<path>"], "files": <count>}
  ],
  "direct": [
    {"repo": "site", "path": "<path>", "slice": "rules",
     "why": "rule document named by AGENTS.md"}
  ],
  "rule_pairs": [{"repo": "site", "rule": "<path>", "enforcers": ["<path>"]}],
  "reading_lists": [{"repo": "site", "path": "<path>"}],
  "adrs": [{"repo": "site", "number": 14, "path": "<path>", "title": "…",
            "status": "…", "links": [5, 36]}],
  "history": [{"repo": "site", "lines": ["<sha> <date> <subject>"]}],
  "out_of_reach_readers_detected": false
}
```

The inventory is not copied into `scan.json`: the staged workspace is the
selector's inventory. `scan.json` holds no host path: its `decisions` field
names the standing decisions' file by its name alone,
`<scan.json's stem>.standing-decisions.md`, beside it. The operator's
decisions given by `--decisions` are a different file, staged as
`_packet/operator-decisions.md`. `why` on a direct hit is the program's own short text
(`rule document`, `enforcer (hop 1)`, `enforcer (hop 2)`, `incoming reader of
<pattern>`, `reading-list entry point`, `named by the question`). For a
private repository's item `why` is the templated reason (Templated reasons).

### `selection.json`

```json
{
  "schema": 1,
  "dest": "site",
  "items": [
    {"repo": "site", "path": "<path or glob>", "slice": "domain-concept",
     "rank": 3, "reason": "<one sentence>", "lines": "120-240"}
  ],
  "extra_dep_patterns": ["<token>"],
  "notes": "<optional, kept in the manifest only>"
}
```

`slice` is one of `reading-list`, `rules`, `enforcing-code`,
`changed-target`, `outside-readers`, `decision-history`, `domain-concept`,
`live-state`; `rank` is `1` to `4`; `lines` is optional, `<from>-<to>`, one-based and
inclusive, with `from >= 1` and `from <= to`; `assemble` embeds those lines
alone, clips `to` to the file's last line, refuses a range past the end or
malformed (exit `1`, "invalid line range"), and records it in the manifest. `assemble` refuses (exit `3`) a selection whose
`dest` is not `--dest`, and fails (exit `1`) one that is not this schema.
After expanding globs, it adds every `direct` item of `scan.json` the
selection lacks, with its scan slice and rank `1`, and records
`"restored": true` on it in the manifest: the program, not the model, keeps
every direct hit. Under `--no-model`, the plan is the `direct` items alone,
each rank `1`.

### The manifest and the ledger

`<dir>/manifests/<packet-id>.json`:

```json
{
  "schema": 1, "packet": "pkt-20261218-wheel-architecture-01",
  "cut_at": "2026-12-18T15:00:00Z", "kind": "…", "slug": "…",
  "dest": "…", "dest_public": true,
  "pack_commit": "…", "binary_commit": "…", "city_commit": "…",
  "packets_toml_sha256": "…", "packets_toml_clean": true,
  "out_of_reach_readers_detected": false,
  "repos": {"site": {"commit": "<sha>", "public": true}},
  "method": {"repo": "…", "path": "…", "commit": "…", "sha256": "…"},
  "selector": {"provider": "claude", "requested": "…", "actual": ["…"],
               "verified": true},
  "files": [
    {"repo": "site", "path": "…", "commit": "<sha>", "sha256": "…",
     "bytes": 1234, "est_tokens": 309, "slice": "rules", "rank": 1,
     "reason": "…", "lines": null, "dirty": false, "restored": false}
  ],
  "parts": ["<file>", "…"], "notes": "…"
}
```

`selector` is `null` under `--no-model`. `packets.jsonl` takes one line per
cut: the manifest's fields but `files`, plus `files_count`, `bytes`,
`est_tokens`, `private_repos` (names), `manifest` (path), `path` (path of
part 1) and `status: "cut"`. Nothing is appended for a cut that fails.

`misses.jsonl` takes events: `{"event": "add", "miss": "miss-20261218-001",
"packet": "…", "at": "…", "kind": "recall|precision", "source": "…",
"material": "…", "item": "…", "causes": ["…"], "note": "…"}` and
`{"event": "close", "miss": "…", "at": "…", "disposition":
"fixed|wontfix", "fix_commit": "…", "fix_repo": "…", "verified_rerun":
"…", "verified_test": "…", "reason": "…"}`. A miss's state is the fold of
its events. Every append takes `<name>.lock` in `<dir>` through
`readings::locked`.

**Ids.** A packet id is `pkt-<YYYYMMDD>-<slug or kind>-<nn>`, where `<nn>`
is one more than the number of lines in `packets.jsonl` with that prefix,
two digits or more. The id is allocated at the end of `assemble`, inside one
`readings::locked(dir, "packets.jsonl", ...)` section that also writes the
packet's part files and its manifest (each to a `.tmp` file, then renamed)
and appends the line; the packet is rendered in memory before the lock, so
the section holds the lock for file writes alone. Nothing before that
section is named by the packet id. A miss id is
`miss-<YYYYMMDD>-<nnn>`, counted the same way. The date is the cut's UTC
date from `clock::now`.

### Templated reasons

For an item from an `AppReachable` repository, `assemble` replaces any
reason with `<slice>: <kind>`, where `<kind>` is the `kind` of the first
`allow` entry that matches the path (or `allow-listed file`). The template
uses nothing the selector wrote.

### Staging

`stage.rs` makes `<city>/.gc/tmp/weforge-packet/` if needed
(`create_dir_all`), then a directory of its own in it (mode `0700`), named
`stage-<pid>-<nanoseconds>` with the nanoseconds from `SystemTime::now()`
(never `WEFORGE_NOW`, which tests freeze) and made with `create_dir`,
retrying with a new name on `AlreadyExists`, so that two cuts cannot share
one, and removes it when the cut ends, failed
or not (a guard's `Drop`). It holds:

- `_packet/question.md`, `_packet/operator-decisions.md` (when given),
  `_packet/scan.json`, `_packet/selection-rules.md` (a copy of the pack's),
  `_packet/matrix-row.toml` (the kind's row), `_packet/README.md` (what each
  file is, written by the program);
- `<repo>/<path>` for each target repository's inventory at its pinned
  commit, written from the blobs by one `git cat-file --batch` per
  repository, and for each public repository holding a dependency hit, those
  files alone.

The program writes regular files and directories only, never a link, and
refuses (exit `3`) a path that is absolute, holds `..`, or begins with
`_packet/`. Because the inventory comes from `ls-tree` at `HEAD`, the
staged files are the committed bytes; the packet carries the working
tree's bytes and marks a dirty one (spec, Stage 3).

### The selector's call

`selector.rs`, run by `build` unless `--no-model`:

1. **Model.** `capacity::table::load(<city>)`. In the `Policy` shape,
   `resolve::resolve(&table, city, "research", provider_arg, None)`, with
   `provider_arg` the `--provider` value or `None`, gives the provider, the
   model and the effort; passing `None` lets a provider tie on the
   `research` kind decide, as the spec says. In the `Groups` shape the
   provider is `--provider`, else `resolve::city_provider(<city>)`, and
   `resolve::model_at(&table, Class::Middleweight, provider)` gives the
   model; no effort is passed. An unreadable table exits `2`; no model
   for the provider exits `1`. Nothing else names a model.
2. **Provider.** `claude` runs; `codex` fails (exit `1`, "codex has no read
   confinement; the selector runs on claude"); any other fails the same way.
3. **Call.** In the staged directory, with standard input from `/dev/null`
   and the caller's environment: `claude --print --restricted
   --strict-mcp-config --permission-mode plan --tools Read,Glob,Grep
   --no-session-persistence --output-format json --model <model>`, adding
   `--effort <effort>` in the `Policy` shape and, from `table.policy`,
   `CLAUDE_CODE_DISABLE_FAST_MODE=1` when `speed == "standard"` and
   `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` when `second == "none"`. The prompt,
   the last argument, says to read `_packet/README.md` and follow
   `_packet/selection-rules.md`, and to answer with the selection as one
   JSON object in a fenced `json` block. It is bounded by
   `selector_timeout_seconds` through `process::run_bounded`.
4. **Reply.** The output is parsed as JSON; `is_error: true`, a missing
   `result`, a timeout, a nonzero exit or a harness that does not start fails
   the cut (exit `1`) with the reason. The selection is the last fenced
   `json` block in `result`, else `result` whole; one that does not parse to
   the `selection.json` schema fails (exit `1`). The cut does not fall back
   to `--no-model`; the message says to rerun with it.
5. **Readback.** `actual` is the sorted keys of `modelUsage`. `verified` is
   true when `actual` is exactly the requested model. Otherwise the summary's
   `warnings:` line names both, and `--strict-model` fails the cut (exit
   `1`).
6. **Extra patterns.** When the selection has `extra_dep_patterns`, `deps`
   runs on them (Incoming readers) before `assemble`, adding public hits as
   direct items and setting the boundary flag on a hit out of reach.

### The packet

`assemble.rs` writes `<out_dir>/<packet-id>-packet.md` with the spec's seven
sections in order (Stage 3, item 4), and each file between
`=== FILE: <repo>:<path> @ <short-sha> [<slice>] ===` and
`=== END FILE: <repo>:<path> ===`, read from the working tree after the
gate. Before reading, `assemble` checks that each repository's live `HEAD`
is still the commit `scan.json` pinned (exit `3`, "moved since the scan"),
and that each file is a regular file by `symlink_metadata` whose canonical
path lies inside its repository's canonical root (exit `3` otherwise): a
tracked file replaced on disk by a link is never followed. `est_tokens` is `ceil(bytes / 4)`. With `--max-file-bytes <n>`, parts
are cut at file boundaries so no part exceeds `n` bytes when that is
possible (a single larger file stands alone in its part); part 1 repeats
the header and manifest table and every part names its number and the
count; files are `<packet-id>-part<k>.md`. The Scope Boundary Note names
the included public repositories by name, says private repositories were
excluded without naming them, adds the spec's sentence on readers outside
reach when the flag is set, and asks the designer to mark any claim the
manifest's files do not support `[unverified]` and to list in the spec,
under a heading "Mid-session asks", any material it asked for during the
session (which `audit` reads).

`build`'s standard output is the spec's summary block (Context isolation),
eight lines: `packet:`, `path:`, `manifest:`, `files:`, `repos:`,
`selector:` (`none (--no-model)`, or `<requested> (verified: <actual>, via
<provider>)` as the spec shows it, with `unverified` in place of `verified`
when the readback differs and `<actual>` the readback's models joined by
`, `), `boundary:` (`none` or `out-of-reach incoming readers
detected (details withheld)`), `warnings:`.

### Checked closure

`miss close <id> --disposition fixed` requires `--fix-commit` and exactly
one of `--verified-rerun` and `--verified-test` (exit `2` otherwise). The
fix's repository is `--fix-repo`, else the first of the pack's repository,
the city and the rerun's target repositories in which `git cat-file -e
<sha>^{commit}` succeeds; the pack's repository is `packets.toml`'s entry
whose path is `git -C $WEFORGE_PACK_DIR`'s top level, else the entry named
`weforge-method`.

- **Rerun.** The miss's `item` must be `<repo>:<path>` or
  `out-of-reach-reader`; a miss recorded under a neutral description closes
  by a test or as `wontfix` (exit `3` otherwise). For a recall miss the
  rerun's manifest must hold the item among `files` (or
  `out_of_reach_readers_detected = true` for `out-of-reach-reader`); for a
  precision miss it must not hold it. The fix commit must be an ancestor
  (`git merge-base --is-ancestor`) of: `pack_commit` for the pack's
  repository, and of `binary_commit` as well when the commit touches a path
  under `pin::PROGRAM_PATHS` (`git diff-tree --root -m --first-parent
  --no-commit-id --name-only -r <sha>`, which lists the paths of an
  ordinary, a merge and a root commit alike); `city_commit`, with
  `packets_toml_clean = true`, for the city; or the repository's commit in
  `repos` for a target repository. A recorded commit of `unknown` or `none`
  refuses (exit `3`) before any `git merge-base`. A miss already closed
  refuses (exit `3`).
- **Test.** The fix must be in the pack's repository; its checkout must be
  clean (`git status --porcelain` empty) with the fix an ancestor of `HEAD`;
  the program runs `cargo test --test packet -- --exact <name>` there and
  requires its output's `test result: ok. <n> passed; 0 failed` with
  `n >= 1`.

Any check that fails refuses (exit `3`) and appends nothing. `wontfix`
requires `--reason` and checks nothing.

### Audit and stats

`audit <packet-id> --spec <file>` prints, one per line: `unverified:
<the line, trimmed to 200 characters>` for each line holding `[unverified]`;
`ask: <item>` for each list item under a heading whose text contains
"mid-session" (any case); then `cited: <repo>:<path>` and `uncited:
<repo>:<path>` for each manifest file, cited when its path appears in the
spec's text. It writes nothing.

`stats [--since <n>d] [--kind <k>] [--json]` folds `packets.jsonl` and
`misses.jsonl`: per packet its recall-miss count and precision ratio
(precision misses over files); recall misses by `material`; causes ranked by
the number of packets they recur in; and the open misses. Recall and
precision are never summed into one number.

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1 | weforge-method (rig) | the dispatched path, one convoy | this plan merged |
| 2a | pentaxis93-nix-config, weforge-infra, the city | hands and the liaison | Part 1 merged |
| 2b | the city | hands and the liaison | Part 2a's Task 2a.2; derivation-method merged |

Part 1 is made from this plan by `gc weforge-method derive <plan> --part 1`.
The Mayor files Parts 2a and 2b's tasks in the city's scope, in the order
given, each blocked by the one before it.

### Part 1: weforge-method, the builder

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.10 in that order, slung once
this plan is merged. It does not wait on derivation-method: the tests use a
fixture method file and show the refusal without one. The part adds the
program `weforge-packet` and its command, the liaison's skill with its
selection rules and question-kind matrix, one bullet in the liaison's
prompt, the pack's record and the documents that name the programs. Its
merge needs a deploy of Babbie for the program (it touches `src/`) and opens
a `route-audit` task for the prompt (it touches `agents/`), as the spec says
(The parts, in order). The part is done when the ten tasks are on `main` and
`nix flake check` passes there.

**Requirements**

1. `weforge-packet` is one of the pack's installed programs, answers
   `--version`, and runs as `gc weforge-method packet` with the pack's root;
   it reads `packets.toml` and classifies every repository and destination
   under default-deny.
2. The liaison's skill, its selection rules and the question-kind matrix are
   in `skills/packet/`; the matrix names no repository and no file list; and
   the liaison's prompt points to the skill in one bullet that names no
   tool, host, model or path.
3. `scan` pins every repository's commit, inventories only tracked files,
   keeps a private repository's allow-listed files within its boundary,
   pairs rule documents with their enforcers in two hops, indexes ADRs and
   their chains, attaches reading-list entry points and finds the question's
   paths.
4. The standing decisions are carried whole, with the slug's beads and the
   open epics of the target rigs, and no store ID survives rendering.
5. The privacy gate refuses every case the spec lists with exit `3` and
   writes nothing, and a private item's reason is a template.
6. `deps` finds readers of renamed names in every public repository and
   reports readers out of reach only as existing.
7. `assemble` and `build --no-model` write the packet, its manifest and its
   ledger line, carry the derivation method for a design kind or refuse
   without it, split at file boundaries, and print the summary.
8. The selector runs read-confined in a staged workspace on the model
   `capacity.toml` gives the `research` kind, its model is read back, and no
   direct hit is lost to its selection.
9. `audit`, `miss` and `stats` count recall misses apart from precision
   waste, and a miss closes as fixed only on a checked rerun or a passing
   test.
10. The pack's record and documents describe the program, the command and
    the skill.

#### Task 1.1: the program, its configuration and the command

**Covers:** 1

**Files:**
- Create: `src/bin/packet.rs`, `src/packet/mod.rs`, `src/packet/config.rs`,
  `src/packet/glob.rs`, `src/packet/git.rs`, `commands/packet/run.sh`,
  `commands/packet/help.md`, `tests/packet.rs`
- Modify: `Cargo.toml`, `src/lib.rs`, `tests/version.rs`, `README.md`,
  `docs/delivery.md`

**Brief:**

Read the Decisions "The program's layout", "Errors and exit codes",
"`packets.toml`" and "Globs" first; this task builds them.

`Cargo.toml` gains `[[bin]] name = "weforge-packet"`, `path =
"src/bin/packet.rs"`, after `weforge-item`. `src/lib.rs` gains `pub mod
packet;`. `src/bin/packet.rs` is a `clap` derive command named
`weforge-packet` with `version = weforge_method::version::commit_and_version()`,
`disable_help_subcommand = true`, the global flags `--city <PATH>` (else
`GC_CITY`, as `weforge-item` reads it) and `--config <PATH>`, and every
subcommand and flag of the spec's synopsis ("The Rust program"), and
`assemble`'s `--scan <scan.json>` (Task 1.7), with
`--dest` required on `scan`, `build` and `assemble` and optional on `deps`,
`--kind` a value enum of the four kinds, and `miss` with `add`, `close` and
`list`. Main maps `PacketError` to its exit code. A subcommand whose module
a later task builds returns `PacketError::Failed("<name> is not built
yet")` until that task wires it; every one is wired by Task 1.9. Main
loads the configuration (`packets.toml`) before it dispatches any
subcommand, so a configuration error exits `2` whichever subcommand was
asked.

`src/packet/mod.rs` holds `PacketError` (Decisions) with `exit_code()` and
`Display`, `pub type Env = HashMap<OsString, OsString>`, and the module
declarations. `config.rs` reads `packets.toml` (Decisions, with
`#[serde(deny_unknown_fields)]`), resolves the city (`--city`, else
`GC_CITY`, else exit `2`), and gives `Config::classify(name) ->
Classified`, `Config::dest(name) -> Dest { name, public }`,
`Config::target(arg) -> Result<Repo, PacketError>` (by name or by
canonical path, refused otherwise), `Config::pack_commit(city, env)`,
`city_commit`, and the SHA-256 of the file read (a small SHA-256 of the
crate's own in `config.rs`, `pub fn sha256_hex(&[u8]) -> String`, checked
against the FIPS 180-2 vectors for `""`, `"abc"` and the 448-bit message).
`glob.rs` compiles a glob to a `Regex` (Decisions "Globs"). `git.rs` gives
`git(env, repo, args, stdin: Option<&[u8]>, allowed: &[i32]) ->
Result<Output, PacketError>`, running `git -C <repo> <args>` through
`std::process::Command` with the caller's environment and returning the
exit code and standard output as bytes (Decisions "The program's layout"),
or `PacketError::Failed` naming the repository and the failed git verb
(never a private path).

`commands/packet/run.sh` is the spec's three lines (The Rust program),
`#!/bin/sh` first, `exec weforge-packet "$@"` last, committed with mode
`0755` like every other `commands/*/run.sh`. `commands/packet/help.md`
is the command's help in the form of `commands/item/help.md`: a title, one
paragraph on what the program does and where it keeps its ledger, the
synopsis of every subcommand, one short paragraph per subcommand, the
standard output of `build`, and the exit codes. It names no host, model or
private repository.

`tests/version.rs`: `PROGRAMS` becomes 22 entries with `("weforge-packet",
env!("CARGO_BIN_EXE_weforge-packet"))` in its alphabetical place, as the
list is sorted. `README.md` names `weforge-packet` in its program list and says
twenty-two programs where it says a count; `docs/delivery.md` says
"twenty-two" on line 4, adds `weforge-packet` to the list on lines 10 to 16
(before "and `weforge-item`", which stays last), and to its `command -v`
line, so that `tests/pack.rs`'s
`the_documents_name_every_program_the_package_installs` holds.

Tests in `tests/packet.rs` (with `mod support;`) and `config.rs`'s unit
tests:

- `classification_is_default_deny`: a table over `public = true`,
  `public = false`, `app_reachable` and an unlisted name, for `classify` and
  for `dest` (an unlisted destination and a `public = true` one are public).
- `packets_toml_refuses_unknown_keys_and_model_keys`: a file with `model =`
  or `[selector]` exits `2` through the program (`scan` with a fixture).
- `a_name_in_repos_and_app_reachable_is_refused`.
- `a_repo_is_named_by_name_or_path_and_nothing_else`: name, canonical path
  through a symbolic link to the configured path, and an unconfigured path
  (exit `3`).
- `the_sha256_matches_known_vectors`.
- `globs_match_as_the_decisions_say`: `*`, `**` (zero and several
  segments), `?`, `{a,b}`, and a dot read literally.
- `the_command_passes_the_pack_root`: a stand-in `weforge-packet` in the
  harness's `bin` prints `$WEFORGE_PACK_DIR`; running `sh
  commands/packet/run.sh` from the repository prints its canonical root; an
  already set `WEFORGE_PACK_DIR` is kept; and the file's mode is
  executable.
- `the_help_names_every_subcommand_and_exit_code`: `help.md` names `scan`,
  `deps`, `build`, `assemble`, `audit`, `miss add`, `miss close`, `miss
  list` and `stats`, and the codes `0` to `3` (names, not wording).

Verify: `cargo test --test packet --test version --test pack`, and `cargo
test --lib packet`, then clippy and fmt.

Commit: `Add weforge-packet's frame, its packets.toml reader and the packet command`.

- [ ] **Step 1: write the failing tests above.**
- [ ] **Step 2: the binary's command line, `PacketError` and the module tree.**
- [ ] **Step 3: `config.rs`, `glob.rs` and `git.rs`**; expected: the unit tests pass.
- [ ] **Step 4: `commands/packet/` and the documents' program lists**; expected: `--test version --test pack` pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.2: the skill, its selection rules, the matrix and the liaison's pointer

**Covers:** 2

**Files:**
- Create: `skills/packet/SKILL.md`, `skills/packet/selection-rules.md`,
  `skills/packet/matrix.toml`, `src/packet/matrix.rs`
- Modify: `agents/liaison/prompt.template.md`, `skills/README.md`,
  `src/packet/mod.rs`, `tests/packet.rs`

**Brief:**

`skills/packet/matrix.toml` is the Decisions' "The matrix" exactly, and
`src/packet/matrix.rs` reads it from `$WEFORGE_PACK_DIR/skills/packet/`
into typed enums (`deny_unknown_fields`; an unknown value exits `2`) and
gives `Matrix::row(kind)`.

`skills/packet/SKILL.md` has the front matter `name: packet` and a
`description:` that says when to use it: cutting a packet for a design or a
formulation that goes to a session outside the city's host, auditing a
packet after its review, recording and closing its misses. Its body, in the
pack's skill voice (see `skills/harnesses/SKILL.md` and
`skills/items/SKILL.md` for the register), carries the spec's "The pack
skill and liaison prompt" bullet whole: when to cut (never for a hand on the
city's host, which reads the repositories itself); writing the question
brief and any decisions not yet on a bead to a file and running `gc
weforge-method packet build` with `--kind`, the required `--dest` and the
`--repo` targets, so that only the summary reaches the session; which
`--dest` is private and when `--allow-private` is admitted (the destination
decides, an unclassified one counts as public, naming it reads nothing of
it); `--rename` and `--symbol` for a rename; after the review, `packet
audit`, the operator's one-line report of mid-session asks, `packet miss
add` for each recall miss and the precision summary, a quick fix filed with
the Mayor for each recall miss, and `packet miss close` only with a checked
rerun or test; and the retirement of the hand-kept formulation recipe by
the liaison's own comparison (spec, "Retiring the liaison's hand-kept
morning formulation recipe"). It names no host, model, private repository
or path, and it does not restate the program's help; it points to `gc
weforge-method packet --help`.

`skills/packet/selection-rules.md` is the selector's instructions, written
for a model that reads the staged workspace with Read, Glob and Grep and
nothing else: the four rules of the spec's Stage 2 (keep every direct hit;
read reading lists where they live and widen from the repositories' own
vocabulary; order by relatedness, do not cut, whole files by default; emit
only the `selection.json` schema) with the schema of the Decisions'
"`selection.json`" given whole, the slices and ranks, what is in
`_packet/`, that reasons are one sentence of why the question needs the
file and never a quotation of it, that `extra_dep_patterns` is for a name
the question changes that it found by reading and that `deps` has not
searched, and that the reply is one fenced `json` block. It names no
repository.

`agents/liaison/prompt.template.md`, `## What you do`, gains one bullet
after the handover bullet: "You cut a packet outside your own context, with
`weforge-method.packet`, when a design or a formulation goes to a session
outside the city's host, and record the misses its review finds." It
renders the operator's decision of 2026-12-18 13:11Z and adds no rule
(spec, The pack skill and liaison prompt).

`skills/README.md` gains the row `| \`weforge-method.packet\` | found by its
description | Cut a packet for a design or formulation outside the city's
host, and count its misses |` and the skill in the install sentence.

Tests in `tests/packet.rs`:

- `the_matrix_parses_and_has_every_kind`: the shipped matrix reads and has
  exactly the four kinds.
- `the_matrix_names_no_repository_and_no_file`: every value in the shipped
  file is one of the enum strings or a boolean, and no key or value holds a
  `/` or a name of `[repos]` in the test's fixture `packets.toml`.
- `the_selection_rules_give_the_schema_the_program_reads`: the JSON object
  in `selection-rules.md`'s fenced `json` block deserializes as the
  program's `Selection` type (a pointer check, not wording); this test
  lands in Task 1.5, which defines `Selection`, and this task adds the
  block.
- `the_prompt_points_to_the_packet_skill`:
  `agents/liaison/prompt.template.md` names `weforge-method.packet` once.

`tests/skills.rs` (front matter, no plugin name) and `tests/liaison.rs`
(`the_prompt_names_no_tool_host_person_or_path`) must pass unchanged.

Verify: `cargo test --test packet --test skills --test liaison --test
links`, then clippy and fmt.

Commit: `Add the packet skill, its selection rules and question-kind matrix, and point the liaison to it`.

- [ ] **Step 1: the matrix and its reader, with its tests.**
- [ ] **Step 2: the skill and the selection rules.**
- [ ] **Step 3: the prompt's bullet and the skills index**; expected: `--test liaison --test skills` pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.3: the scan: pins, inventory, rules, ADRs and the question's paths

**Covers:** 3

**Files:**
- Create: `src/packet/inventory.rs`, `src/packet/rules.rs`,
  `src/packet/adr.rs`, `src/packet/scan.rs`
- Modify: `src/bin/packet.rs`, `src/packet/mod.rs`, `tests/packet.rs`

**Brief:**

Build the Decisions' "The inventory and the circle-opening boundary",
"Rules and their enforcers", "ADRs and history", "The question's paths" and
"`scan.json`", and wire `scan`. In this task `scan.json` has every field but
the decisions (Task 1.4) and the dependency hits (Task 1.6), which those
tasks add; `out_of_reach_readers_detected` is `false` until then.

`inventory.rs` gives, per target repository, `Pinned { name, commit,
branch, dirty: Vec<String>, files: Vec<Entry { path, mode, blob }> }`,
applying the allow-list and the circle-opening boundary to an
`AppReachable` repository authorized by `--allow-private` (which `scan`
admits only when `--dest` is private; otherwise exit `3`, Task 1.5 tests
it). `rules.rs` gives the rule documents and `RulePair { rule, enforcers:
Vec<(path, Hop)> }`. `adr.rs` gives the index. `scan.rs` composes them with
the matrix row and the reading-list entry points (`[repos.<n>.reading_lists]
.<kind>`, each path checked to be tracked at `HEAD`; one that is not is
refused, exit `3`, "reading-list entry point not tracked"), builds the
`direct` list (rule documents and enforcers when `rules = "required"`,
reading-list entry points, the question's paths), and writes
`scan.json` to `--out` (default `<city>/.gc/tmp/weforge-packet/scan-<UTC
timestamp>.json`), making its parent directory if needed, and prints its
path.

The fixture for this task's tests is a function in `tests/packet.rs`,
`Repos::new()`, reused by every later task: it makes, under one temporary
directory, git repositories `site` (public, target), `commons` (public,
`always = true`), `infra` (`public = false`, `local_dep_scan = true`) and
`workings` (`app_reachable`, `local_dep_scan = true`, `stage_boundary =
"circle-opening"`), each with commits, plus a `city/` with `packets.toml`
naming them and a `capacity.toml` in the Groups shape. `site` mimics the
specimen in miniature: `AGENTS.md` naming `docs/site.md` and
`craft/voice/voice-passages.md`; `docs/site.md` naming `site/glossary.toml`
and `craft/voice/voice.md`; `craft/glossary/glossary-pass/SKILL.md` naming
`site/glossary.toml`; `docs/superpowers/old.md`, named by `AGENTS.md`,
naming `site/legacy.toml`; `craft/voice/voice.md`; `site/glossary.toml`;
`site/legacy.toml`; `tools/site/src/check.rs`
holding `"craft/voice/voice.md"` and `"site/glossary.toml"`;
`tools/site/src/voice.rs` naming `craft/voice/voice.md` in a doc comment;
`tools/site/src/glossary.rs` naming neither; `tools/site/src/other.rs`;
`docs/adr/0001-a.md` and `docs/adr/0002-b.md` (the second with a status
paragraph `Amended 2026-12-16 by` wrapped before `[ADR 0001](0001-a.md)` on
the next line); an ignored `.beads/` file, an untracked file, and a tracked
symbolic link to a file outside the repository. `workings` has
`research/r.md`, `AGENTS.md`, and three workings: `published-one`
(`stage = "published"`, with `entry/function.md` and `crafting-notes.md`),
`draft-one` (`stage = "built"`, with `entry/function.md`, `intent.md` and
`placement-notes.md`) and `fresh-one` (no `stage`, with `intent.md` only);
its allow-list is the spec's (`packets.toml` example) with a `kind` on each
entry. `Repos::new()` also gives the program its own `HOME` and no
`XDG_STATE_HOME` (Global Constraints), and Task 1.4 adds the city's store
files and `bd` answers to it.

Tests:

- `scan_pins_every_repository`: `commit` equals `git rev-parse HEAD`,
  `branch` is read, a modified tracked file is in `dirty`, `city_commit`
  and `packets_toml_sha256` are recorded.
- `the_inventory_holds_tracked_files_alone`: the ignored, untracked and
  symbolic-link files are not inventoried.
- `the_boundary_keeps_what_circle_opening_allows`: on a private-destination
  cut with `--allow-private workings`: `research/r.md`, the working files of
  `draft-one`'s `entry/`, `fresh-one/intent.md` are kept;
  `published-one/entry/function.md`, `draft-one/intent.md` (it has an
  `entry/`), `draft-one/placement-notes.md`, every `crafting-notes.md` and
  `AGENTS.md` are not; with `--active-working draft-one`, its `intent.md`
  and `placement-notes.md` are kept.
- `rules_pair_in_two_hops`: `craft/voice/voice.md` pairs with `check.rs`
  (hop 1) and `voice.rs` (hop 1); `site/glossary.toml` with `check.rs`
  (hop 1) and `glossary.rs` (hop 2); `docs/site.md` and
  `craft/voice/voice-passages.md` are rule documents by `AGENTS.md`, and
  `site/glossary.toml` by `docs/site.md` and by the glossary pass's
  `SKILL.md`; `site/legacy.toml`, named only under `docs/superpowers/`, is
  not; `other.rs` pairs with nothing.
- `adrs_are_indexed_with_their_chains`: both ADRs with numbers, titles and
  `links: [1]` on the second, read across the wrapped line, with no date
  digit taken as a number.
- `the_question_is_read_from_a_file_or_standard_input`: `--question -`
  with the brief on standard input gives the same `direct` list as the
  file.
- `the_question_names_its_paths`: a brief naming `` `tools/site/src/other.rs` ``
  and `site/*.toml` gives both as `changed-target` direct hits, and an
  untracked or absent path gives nothing.
- `reading_list_entry_points_are_attached`: a `formulation` cut attaches the
  configured entry points; one not tracked is refused (exit `3`); a
  `formulation` cut whose targets configure none is refused (exit `3`).
- `commons_rides_every_cut`: `commons`'s rules and ADRs are in `direct`
  though only `site` was named.

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Scan pinned repositories for tracked files, rules and their enforcers, ADRs and the question's paths`.

- [ ] **Step 1: the shared fixture and the failing tests.**
- [ ] **Step 2: `inventory.rs`**; expected: the inventory and boundary tests pass.
- [ ] **Step 3: `rules.rs` and `adr.rs`**; expected: their tests pass.
- [ ] **Step 4: `scan.rs` and the subcommand**; expected: every test above passes.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.4: the standing decisions, the beads context and redaction

**Covers:** 4

**Files:**
- Create: `src/packet/beads.rs`, `src/packet/redact.rs`
- Modify: `src/packet/scan.rs`, `src/packet/mod.rs`, `tests/packet.rs`

**Brief:**

Build the Decisions' "The standing decisions and beads" and "Store-ID
redaction". `scan` reads them after the inventory and writes the rendered,
redacted text to `<scan.json's stem>.standing-decisions.md` beside it, which
`scan.json`'s new field `decisions` names by file name alone; Task 1.7
renders it as the packet's "Standing Decisions and Beads Context". A store
that cannot be read fails the scan (exit `1`). This task extends the shared
fixture `Repos::new()` with the city's store files and default `bd`
answers, so that every earlier `scan` test keeps passing.

The tests give `bd` as the test double in answers mode (`STUB_FIXTURE`),
keyed by the exact argument lists the Decisions give, with a city whose
`.gc/site.toml`, `city.toml` and `.beads/` files make `rigs::listing`
return rows with prefixes `hq` and `ab` (see `tests/item.rs` and
`tests/move_parts.rs` for how a test city's files are laid out). The
standing-decisions comments in the fixture include: a decision with a
`kind:` line, a later comment adding to it, a withdrawal, a comment with no
`kind:` line, and text holding `hq-12ab`, `ab-x9y8z.3`, `hq-wisp-q1w2e3`
and `lia-7h6g5`.

Tests:

- `the_standing_decisions_are_carried_whole`: every comment appears, in
  order, with its date and author, the addition, the withdrawal and the
  headerless one included.
- `no_store_id_survives`: none of the four ids appears in the standing
  decisions' file, and each became `[store-id]`; `hq-ok` (two characters
  after the dash) and `foo-12ab` (a prefix no store uses) are left as
  written.
- `redaction_fails_closed`: a city whose rig listing cannot be read, by its
  files or by a `gc rig list --json` stand-in that exits `1`, fails the
  scan (exit `1`).
- `a_remaining_id_is_refused`: `redact::check` on text with an id exits `3`.
- `the_slug_brings_its_beads_and_the_rig_its_open_epics`: with `--slug
  demo`, the epic and its children by label, and the target rig's open
  epics, are rendered without their ids.
- `an_unreadable_store_fails_the_scan`: `bd` exiting `1` gives exit `1` and
  no `scan.json`.

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Carry the standing decisions whole with store IDs redacted, and the slug's beads`.

- [ ] **Step 1: the failing tests and the double's answers.**
- [ ] **Step 2: `redact.rs`**; expected: its unit tests pass.
- [ ] **Step 3: `beads.rs` and its place in `scan`**; expected: every test above passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.5: the privacy gate

**Covers:** 5

**Files:**
- Create: `src/packet/privacy.rs`, `src/packet/selection.rs`
- Modify: `src/packet/scan.rs`, `src/packet/inventory.rs`,
  `src/packet/mod.rs`, `tests/packet.rs`

**Brief:**

`privacy.rs` is the one place every refusal of the spec's Stage 3, item 1,
is decided, before any file's bytes are read. It gives:

- `admit(config, dest, targets: &[Repo], allow_private: &[String]) ->
  Result<Admitted, PacketError>`: refuses `--allow-private` when `dest` is
  public ("the output lands in public text"), refuses an `--allow-private`
  repository that is not `AppReachable`, refuses a target that is neither
  `Public` nor admitted by `--allow-private`, refuses a configured
  repository the cut reads or searches whose canonical path lies under a
  `never_include` path, the notebook or the liaison's store (Decisions
  "`packets.toml`", What a cut may read), and returns the admitted
  repository set: every `Public` repository of `packets.toml` (targets or
  not, since dependency hits and the method's file may lie outside the
  targets) and each `AppReachable` repository `--allow-private` authorizes.
  `scan`, `build`, `assemble` and `deps` call it first. The places it
  compares against (`never_include`, the notebook, the liaison's store) may
  not exist on disk: each is canonicalized by its deepest existing
  ancestor with the remaining components joined on, and so is a path
  checked against it.
- `unconditional(path) -> bool`: the checks below that hold whatever the
  configuration says; `inventory.rs` drops what it refuses (Decisions "The
  inventory"), and `resolve` refuses it.
- `method(config, admitted) -> Result<Option<MethodFile>, PacketError>`:
  the derivation method's file, refused (exit `3`) unless its repository is
  configured and admitted on this cut and the file passes `unconditional`.
`selection.rs` holds the `Selection` type and its reader, the schema of the
Decisions' "`selection.json`", which `resolve` takes as its plan.

- `resolve(admitted, pinned, plan: &Selection) -> Result<Vec<Resolved>, PacketError>`:
  expands each plan item's glob against the pinned inventory, and refuses
  (exit `3`) when an item names a repository not admitted, a path not in the
  inventory at the recorded commit (which covers untracked, ignored, absent
  and symbolic-link paths), a path of an `AppReachable` repository outside
  its allow-list and boundary, a path under `never_include`, the liaison's
  notebook (`WEFORGE_LIAISON_NOTEBOOK` when set, else the default
  `skills/notebook/SKILL.md` gives,
  `${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/<city's basename>/liaison-notebook`,
  compared as canonical paths) and the liaison's store
  (`<city>/.gc/weforge-liaison/`), or the built-in secret patterns (a path
  segment `.env` or beginning `.env.`, a name ending `.key`, `.pem` or
  `_rsa`, a path containing `/run/secrets` or `antigravity-oauth-token`),
  and when a glob expands to nothing (exit `3`, "names no tracked file").
  A refusal message names the repository and the rule, never a private path.
- `reason(repo, slice, path, selector_reason) -> String`: the selector's
  reason for a `Public` repository's item; the template of the Decisions'
  "Templated reasons" for an `AppReachable` one.

The table test of Review Focus 1, `every_refusal_is_decided_by_the_gate`,
calls `privacy::admit` and `privacy::resolve` through the library
(`weforge_method::packet::privacy`) with the shared fixture, one row per
case, each expecting `PacketError::Refused`: (a) `--allow-private workings`
with `--dest site`, with `--dest not-configured`, and with no `--dest` (as
`deps` gives it); a plan whose `dest` differs from `--dest`; (b) an item in
`infra`, in an unlisted repository, and in `workings` without
`--allow-private`; (c) an untracked, an ignored and a symbolic-link path of
`site`; (d) `workings`'s `AGENTS.md`, `published-one/entry/function.md` and
`draft-one/crafting-notes.md` on a private-destination cut; (e) a
`never_include` path, and tracked files in `site` named `.env`, `id.key`
and `antigravity-oauth-token`, a path under the notebook (both by
`WEFORGE_LIAISON_NOTEBOOK` and by its default under the test's `HOME`) and
under `<city>/.gc/weforge-liaison/`; (f) is Task 1.4's
`a_remaining_id_is_refused`. Further rows: `--repo infra` as a target;
`--dest infra --allow-private infra` (a `public = false` repository is not
`AppReachable`); a configured repository whose path lies under a
`never_include` path; a glob that names no tracked file; and a
`derivation_method_file` in `infra`, and in a repository not configured. Task 1.7 runs the same rows through the built
program and asserts that nothing is written.

Further tests:

- `a_private_destination_admits_the_allow_list`: `--dest workings
  --allow-private workings` with a design kind admits exactly the boundary's
  files, and `--dest infra --allow-private workings` admits them too, while
  `infra`'s own files stay refused.
- `private_reasons_are_templates`: a selector reason "quotes the draft" on a
  `workings` item becomes `reading-list: <kind>`.
- `naming_a_destination_reads_nothing_of_it`: with `--dest workings` and no
  `--allow-private`, no `workings` file is admitted.
- `unconditional_paths_never_reach_the_scan`: a tracked `.env` in `site` is
  absent from `scan.json`'s every list and from the inventory `scan` keeps.
- `the_selection_rules_give_the_schema_the_program_reads` (moved here from
  Task 1.2).

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Gate every packet item by default-deny, the output's destination and the allow-lists`.

- [ ] **Step 1: the refusal table and the further tests, failing.**
- [ ] **Step 2: `privacy.rs`, and `admit` in `scan`**; expected: every test above passes.
- [ ] **Step 3: clippy, fmt, commit.**

#### Task 1.6: incoming readers

**Covers:** 6

**Files:**
- Create: `src/packet/deps.rs`
- Modify: `src/packet/scan.rs`, `src/packet/mod.rs`, `src/bin/packet.rs`,
  `tests/packet.rs`

**Brief:**

Build the Decisions' "Incoming readers" and wire `deps`. `scan` runs it on
`--rename` and `--symbol` when the matrix row's `deps` is `required` or
`if-named` (refusing a `required` row without either, exit `2`), adds the
public hits to `direct` with slice `outside-readers`, and sets
`out_of_reach_readers_detected`. When the row has `git_log = true`, `scan`
records the history of the hits' and question's paths (Decisions "ADRs and
history").

The fixture gains: a second public repository `pkgs` whose `module.nix`
names a renamed token; `site`'s `tools/take.sh` naming it; `infra`'s
`deploy.nix` naming it; `workings`'s `workings/draft-one/working.toml`
(allow-listed) and `AGENTS.md` (not allow-listed) naming a second token;
and a third token found nowhere but in `workings`'s `AGENTS.md`.

Tests:

- `deps_finds_every_public_reader`: the token's hits in `site` and `pkgs`,
  as `<repo>:<path>` lines, and nothing from `infra`.
- `readers_out_of_reach_are_only_said_to_exist`: the run prints
  `out-of-reach: readers detected`; neither `infra`, `deploy.nix`, nor any
  line of it appears in standard output, standard error, `scan.json`, or
  any file under `<dir>`.
- `an_unauthorized_app_reachable_repository_is_scanned_whole`: on a
  public-destination cut the second token's hit in the allow-listed
  `working.toml` sets the flag and names nothing; on a private-destination
  cut with `--allow-private workings` it is a recorded hit, and the third
  token (outside the allow-list) sets the flag alone.
- `without_local_dep_scan_nothing_out_of_reach_is_read`: with `infra`'s
  `local_dep_scan = false`, its hit sets no flag.
- `a_rename_cut_requires_a_name`: `rename-or-cutover` with no `--rename` or
  `--symbol` exits `2`.
- `history_is_recorded_for_a_rename`: `scan.json`'s `history` holds the
  hits' commits.

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Find readers of renamed names in every public repository, and those out of reach only as existing`.

- [ ] **Step 1: the fixture's additions and the failing tests.**
- [ ] **Step 2: `deps.rs`, the subcommand and its place in `scan`**; expected: every test above passes.
- [ ] **Step 3: clippy, fmt, commit.**

#### Task 1.7: the packet, its manifest and the ledger

**Covers:** 7

**Files:**
- Create: `src/packet/assemble.rs`, `src/packet/ledger.rs`
- Modify: `src/bin/packet.rs`, `src/packet/mod.rs`, `src/packet/privacy.rs`,
  `tests/packet.rs`

**Brief:**

Build the Decisions' "The packet", "The manifest and the ledger" and the
method's inclusion (spec, Stage 3, item 3), and wire `assemble` and `build
--no-model`. `build` runs `scan`, then (without `--no-model`) the selector
of Task 1.8, then `assemble`, in one process, writing its intermediate files
in a directory of its own under `<city>/.gc/tmp/weforge-packet/` (Decisions
"Staging") and removing them at the end. `assemble`
alone takes `--plan <selection.json>` and `--scan <scan.json>`, a flag this
plan adds to the spec's synopsis because the plan's checks need the scan's
pins and direct hits; both are required (exit `2`).

For a design kind (`method = "required"`), `derivation_method_file` must be
set, pass `privacy::method` (its repository configured and admitted on the
cut, the file clear of the unconditional checks), and be tracked at its
repository's `HEAD`; otherwise refuse (exit `3`, "derivation method not
configured: set derivation_method_file once derivation-method lands", or
the gate's own reason). The file is read from the working tree and its commit and SHA-256
go in the manifest's `method`. For `formulation` the method section is
omitted.

`ledger.rs` holds the ids and the one locked section of the Decisions' "The
manifest and the ledger" (Ids). `assemble` checks each repository's live
`HEAD` against the scan's pin and each file's kind and containment
(Decisions "The packet"), reads each resolved file from the working tree,
checks `git status --porcelain -- <path>` for dirt (`--strict-clean`
refuses a dirty file, exit `3`), slices a `lines` range, renders the packet
in memory, then in the locked section allocates the id and writes the part
files, the manifest and the ledger line, and prints the summary It makes the
output directory (`--out`, else `out_dir`) and `<dir>/manifests/` if they
are missing.

Tests:

- `build_without_a_model_carries_every_direct_hit`: `build --no-model
  --kind schema-and-rules --dest site --repo site` writes a packet whose
  manifest holds every `direct` item of its scan, each with `commit`,
  `sha256`, `bytes`, `est_tokens = ceil(bytes / 4)`, `slice`, rank `1`.
- `the_packet_has_its_sections_in_order`: the seven section headings appear
  once each, in the spec's order; files are grouped in slice order and
  delimited as the Decisions say; the decisions section is the scan's
  `<stem>.standing-decisions.md`.
- `the_summary_is_eight_lines`: standard output is the eight labeled lines
  and nothing else; `selector: none (--no-model)`.
- `design_kinds_refuse_without_the_method`: each of the three design kinds
  exits `3` with `derivation_method_file` unset, and with it naming an
  untracked file; `formulation` succeeds without it; with a tracked fixture
  method file the packet carries it verbatim and the manifest its commit.
- `a_dirty_file_is_marked_or_refused`: a modified file is `dirty: true` and
  marked `[dirty working tree]` in the packet's table; `--strict-clean`
  exits `3` and writes nothing.
- `parts_split_at_file_boundaries`: with `--max-file-bytes` below the total,
  every part but one holding a single oversized file is within the limit,
  part 1 holds the header and manifest table, and no file is split.
- `ids_count_up_under_the_lock`: two cuts on one day give `-01` and `-02`;
  two concurrent cuts (two threads running the program) give two different
  ids, two whole lines, two manifests and two packets, neither overwriting
  the other.
- `a_repository_that_moved_since_the_scan_is_refused`: a commit made between
  `scan` and `assemble` exits `3`.
- `a_tracked_file_replaced_by_a_link_is_refused`: a tracked file replaced
  on disk by a link to a file outside the repository exits `3`, and the
  outside file's bytes are nowhere under `<dir>`.
- `a_line_range_embeds_those_lines_alone`: `lines: "2-3"` embeds lines 2
  and 3; `"0-2"`, `"3-2"`, `"x"` and a range starting past the end exit
  `1`; a `to` past the end is clipped.
- `the_boundary_note_asks_for_unverified_marks_and_asks`: the note asks for
  `[unverified]` marks and a "Mid-session asks" list.
- `the_ledger_line_matches_the_manifest`: `packets.jsonl`'s line has the
  manifest's pins and `files_count`, and `status: "cut"`.
- `the_boundary_note_withholds_names`: on a cut with the flag set, the note
  holds the spec's sentence and no name of `infra` or `workings`.
- `every_refusal_writes_nothing` (Review Focus 1): each row of Task 1.5's
  table, run as `assemble` (or `scan`, or `deps`, for the rows that refuse
  before a plan exists), exits `3`, and `<dir>` then holds no manifest,
  packet, ledger line, and `<city>/.gc/tmp/weforge-packet/` holds nothing
  of the cut.

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Assemble the packet, its manifest and the ledger, and cut a packet without a model`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: `ledger.rs`**; expected: the id and ledger tests pass.
- [ ] **Step 3: `assemble.rs`, the method's inclusion, and the two subcommands**; expected: every test above passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.8: the selector

**Covers:** 8

**Files:**
- Create: `src/packet/stage.rs`, `src/packet/selector.rs`,
  `tests/fixtures/packet/claude-reply.json`
- Modify: `src/bin/packet.rs`, `src/packet/mod.rs`, `src/packet/assemble.rs`,
  `tests/packet.rs`

**Brief:**

Build the Decisions' "Staging" and "The selector's call", and `build`
without `--no-model`. The selection's items pass `privacy::resolve` like
any plan; `assemble` then restores every `direct` item the selection lacks
(Decisions "`selection.json`").

`tests/fixtures/packet/claude-reply.json` is the reply of the planning
run of the Decisions' command (The verified claims, 2), reduced to the
fields the parser reads, with the model renamed `model-mid` and `result`
holding a selection for the shared fixture. Write it as this, with the
selection's items naming files of the shared fixture; no build step runs a
model:

```json
{
  "type": "result",
  "subtype": "success",
  "is_error": false,
  "result": "The selection:\n\n```json\n{\"schema\": 1, \"dest\": \"site\", \"items\": [{\"repo\": \"site\", \"path\": \"site/glossary.toml\", \"slice\": \"rules\", \"rank\": 1, \"reason\": \"The question changes the glossary's fields.\"}], \"extra_dep_patterns\": []}\n```",
  "modelUsage": {"model-mid": {"inputTokens": 4, "outputTokens": 1299}}
}
```

The canned replies the tests give the `claude` stand-in are written in the
same shape.

Tests (the `claude` stand-in is a `support::stand_in` script that logs its
arguments, working directory and environment's `CLAUDE_CODE_*` keys to a
file, lists every file under its working directory to another, and prints a
canned reply):

- `the_selector_runs_read_confined_in_the_staged_workspace`: the arguments
  are exactly the Decisions' list with `--model model-mid` and no
  `--add-dir`; the working directory is under
  `<city>/.gc/tmp/weforge-packet/`; standard input is empty; the workspace
  is removed after the cut.
- `the_workspace_holds_authorized_tracked_files_alone` (Review Focus 2): the
  listed files are `_packet/*`, `site`'s and `commons`'s tracked files at
  their pinned commits (byte-equal to `git show <commit>:<path>`, even with a
  dirty working tree), and on a private-destination cut the boundary's
  `workings` files; no link, no `.beads/` or untracked file, nothing of
  `infra`.
- `the_model_comes_from_capacity_toml_alone`: Groups shape gives `--model
  model-mid` with no `--effort`; Policy shape (a fixture table with
  `[policy] speed = "standard"`, `second = "none"` and a `research` kind)
  gives the resolved model, `--effort <effort>`, and both environment
  variables; a `research` kind tied to a provider other than the city's
  `[workspace] provider` takes the tie when `--provider` is not given; a
  pending move in `moves.jsonl` is not consumed; `--provider codex` exits
  `1`; a table with no middleweight model for the provider
  exits `1`; an unreadable table exits `2`.
- `the_reply_parses_canned_and_recorded`: Review Focus 4: the fixture reply
  and every canned reply parse to a `Selection`.
- `direct_hits_survive_the_selection` (Review Focus 3): a selection naming
  only `site/glossary.toml` yields a manifest holding every `direct` item,
  the restored ones marked `restored: true`.
- `the_model_is_read_back`: `modelUsage` keyed `model-mid` gives `verified:
  true`; keyed `model-other`, a warning in the summary and exit `1` under
  `--strict-model`.
- `selector_failures_fail_the_cut` (library record, 9): no `claude` on
  `PATH`, and a stand-in that
  sleeps past a one-second `selector_timeout_seconds`, exits `1`, prints
  nothing, prints `is_error: true`, prints a result with no JSON, prints a
  selection with an unknown slice, or names a path outside its repository
  (`../infra/deploy.nix`): each exits `1` (the last `3`, by the gate), with
  no packet written and the workspace removed.
- `extra_patterns_are_searched_mechanically`: a selection with
  `extra_dep_patterns: ["<token>"]` adds `pkgs`'s hit as a restored direct
  item, and an out-of-reach hit sets the flag.

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Run the read-confined selector on capacity.toml's research model in a staged workspace`.

- [ ] **Step 1: write the reply fixture and the failing tests.**
- [ ] **Step 2: `stage.rs`**; expected: the workspace tests pass.
- [ ] **Step 3: `selector.rs` and `build` with a model**; expected: every test above passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.9: audit, misses and stats

**Covers:** 9

**Files:**
- Create: `src/packet/audit.rs`, `src/packet/miss.rs`, `src/packet/stats.rs`
- Modify: `src/bin/packet.rs`, `src/packet/mod.rs`, `tests/packet.rs`

**Brief:**

Build the Decisions' "Checked closure" and "Audit and stats", and wire
`audit`, `miss add`, `miss close`, `miss list` and `stats`; after this task
no subcommand answers "not built yet". `miss add` validates `--kind`,
`--source` against the kind (`unused` only with `precision`, the other three
only with `recall`), `--material` and every `--cause` against the spec's
lists (with `config:packets`), and that the packet id has a manifest; it
prints `miss: <id>`. `miss list` prints one line per miss: id, state,
packet, kind, material, item. `miss close` prints `closed: <id> <disposition>`.

For the closure tests the fixture's `packets.toml` names a repository
`pack`, a git repository whose `HEAD` is the test's own fix history, and
`WEFORGE_PACK_DIR` is set to it for those tests only; `cargo` is a stand-in
that prints a `test result:` line the test chooses.

Tests:

- `audit_lists_candidates_without_writing`: a spec with two `[unverified]`
  lines and a "Mid-session asks" list gives two `unverified:` and the asks
  as `ask:` lines, and `cited:`/`uncited:` for each manifest file; no file
  changes under `<dir>`.
- `misses_record_every_cause`: a miss with `--cause scan:deps --cause
  config:packets` keeps both; an unknown cause, a source that does not fit
  the kind, and an unknown packet exit `2`.
- `a_rerun_cut_before_the_fix_cannot_close` (Review Focus 6): a rerun
  manifest whose `pack_commit` precedes `--fix-commit` exits `3`; one at or
  after it, holding the item, closes; one after it lacking the item exits
  `3`.
- `a_program_fix_needs_the_installed_build`: a fix touching `src/` with
  `binary_commit` before it exits `3`; with `binary_commit` at it, closes;
  the same holds when the fix is a merge commit whose merged branch touched
  `src/`; a manifest whose `binary_commit` is `unknown` exits `3`.
- `a_precision_miss_closes_when_the_item_is_gone`: a rerun still holding
  the item exits `3`; one without it closes.
- `a_closed_or_neutral_miss_does_not_close_by_rerun`: closing a closed miss
  exits `3`; a miss whose item is a neutral description exits `3` on
  `--verified-rerun` and closes as `wontfix` with a reason.
- `a_city_fix_needs_a_clean_packets_toml`: a fix in the city with
  `packets_toml_clean: false` exits `3`; with `true` and `city_commit` at
  or after it, closes.
- `a_target_fix_checks_that_repository`: a fix in `site` closes against a
  rerun whose `repos.site.commit` includes it.
- `a_test_closes_only_on_a_clean_checkout_with_the_fix`: a dirty checkout,
  a `HEAD` before the fix, a fix in another repository, `0 passed` and `1
  failed` each exit `3`; `1 passed; 0 failed` closes; the stand-in `cargo`
  was called with `test --test packet -- --exact <name>` in the pack's
  checkout.
- `stats_keep_recall_and_precision_apart`: three packets and their misses
  give per-packet recall counts and precision ratios, recall by material,
  causes ranked by recurrence, and the open misses; `--json` gives the same
  as one object; no field sums recall and precision.

Verify: `cargo test --test packet` and `cargo test --lib packet`, then
clippy and fmt.

Commit: `Audit packets, record their misses and close them only on a checked rerun or test`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: `audit.rs` and `miss.rs`**; expected: their tests pass.
- [ ] **Step 3: `stats.rs`**; expected: every test above passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.10: the record and the documents

**Covers:** 10

**Files:**
- Create: `docs/adr/<NNNN>-the-liaison-cuts-a-packet-by-a-program-and-one-confined-selector.md`
- Modify: `README.md`, `docs/roadmap.md`, `docs/delivery.md`

**Brief:**

The pack's record, Proposed, at the next free number (Global
Constraints), in the form of `docs/adr/0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md`: Context, Decision,
Consequences, and the declined alternatives the spec's "The records", item
1, lists, each with its reason. It records: the builder is a Rust program
and a pack skill in this repository; mechanics without a model, judgment by
one read-only selector on the model `capacity.toml` gives the `research`
kind, with no override elsewhere; default-deny for every repository, tracked
files at the pinned commit alone, private material only when the output's
destination is private (an unclassified one counts as public, and naming
it reads nothing of it), a staged workspace for the selector on a
read-confined harness, and readers out of reach said only to exist; the
reading lists and the derivation method kept in their own homes with no
copy here; the standing decisions carried whole with store IDs redacted;
misses counted apart from waste and closed only on a checked rerun or
test. It names no model, version, host, private repository or book.

`README.md` describes `gc weforge-method packet` and the skill
`weforge-method.packet` where it describes the pack's commands and skills.
`docs/roadmap.md`'s `## Current capabilities` gains the packet's cutting
and its miss accounting. `docs/delivery.md` gains, in its Verification
section, `gc weforge-method packet --help` among the commands that show the
installed build answers.

Verify: `cargo test --test pack --test links --test skills`, then a full
`nix flake check` under the lock (Global Constraints).

Commit: `Record why packets are cut by a program and one confined selector`.

- [ ] **Step 1: the record.**
- [ ] **Step 2: the documents.**
- [ ] **Step 3: `cargo test --test pack --test links --test skills`; `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2a: delivery, the city's configuration, the formulation's specimen and the recipe's retirement

Worked by hands, and by the liaison for Task 2a.4, each task filed by the
Mayor in the city's scope and blocked by the one before. It does not wait on
derivation-method. The part is done when the program is installed and the
city's pin is level, `packets.toml` is committed in the city, Case 3 has
passed its mechanical assertions, and the liaison has cut its first live
formulation packet and retired its hand-kept recipe.

**Requirements**

1. `weforge-packet` is installed on Babbie from Part 1's merge, and the
   city's pin is level.
2. The city's `packets.toml` classifies every repository the liaison's
   packets read or search, with the reading-list entry points and the
   private allow-list, and holds no model key.
3. Case 3 passes every mechanical assertion at its pre-formulation commits,
   its judgment items are counted apart, and nothing private reached a
   public place.
4. The liaison cuts its first live formulation through the program, and its
   hand-kept recipe retires by its own comparison.

#### Task 2a.1: deliver the program

**Covers:** 1

A hand, once Part 1 has merged. Follow `docs/delivery.md`'s "Procedure":
step 1 in pentaxis93-nix-config (the `weforge-method` input to Part 1's
merge commit), step 2 in weforge-infra (the `pentaxis93-nix-config` input,
`tests/run --check guest-babbie`, and the deploy as that step says, the
operator's hand where Babbie restarts), step 3 the pin by itself. Then its
"Verification", with `weforge-packet --version` naming Part 1's merge
commit and `gc weforge-method packet --help` printing
`commands/packet/help.md`.

Verify: `gc weforge-method pin --check` prints `level:`;
`/run/current-system/sw/bin/weforge-packet --version` prints the merge
commit; `gc weforge-method packet --help` prints the help. Each commit is
the repository's own (pentaxis93-nix-config's and weforge-infra's, by their
procedures); this task commits nothing in the city.

- [ ] **Step 1: pentaxis93-nix-config's input.**
- [ ] **Step 2: weforge-infra's input, its check and the deploy.**
- [ ] **Step 3: the pin and the verification.**

#### Task 2a.2: the city's `packets.toml`

**Covers:** 2

A hand, in `~/cities/weforge`. Write `packets.toml` in the form of the
Decisions' "`packets.toml`", following the spec's example
("City configuration") for the repositories it names:
`dir = "<city>/.gc/weforge-packet"`; `weforge-method`, `weforge-commons`
(`always = true`), `escapewheel.org` (quoted, with its `formulation`
reading list of the four entry points), `pentaxis93-nix-config`, each
`public = true`; `weforge-infra` with `public = false` and `local_dep_scan
= true`; `sigil-workings` under `[privacy.app_reachable]` with the spec's
allow-list, a `kind` on each entry (`research file`, `working metadata`,
`unpublished working function`, `unpublished working synthesis`,
`unpublished working formulation`, `unpublished working placement`,
`working intent`, `active working placement notes`), `local_dep_scan =
true` and `stage_boundary = "circle-opening"`; `[privacy] never_include`
naming the three reference libraries' checkouts. Every other rig of `gc rig
list` is classified by what its repository is: `public = true` only for a
repository published on the forge as public and on weforge-commons ADR
0036's mirrored list, `public = false` with `local_dep_scan = true`
otherwise. No `derivation_method_file` yet (Task 2b.1). No model, provider
or effort key.

The city's repository is public, so the file holds nothing private beyond
what the spec already makes public: repository names, their checkouts'
paths and the allow-list's patterns. Commit it in the city with the subject
`Configure the packet builder's repositories and boundaries`, as the city's
other configuration changes are committed.

Verify: `gc weforge-method packet scan --kind formulation --dest
sigil-workings --repo escapewheel.org --allow-private sigil-workings
--question /dev/null --out /var/mnt/scratch/packet-builder/scan-check.json`
exits `0` and that file names `escapewheel.org`'s four entry points;
the same with `--dest escapewheel.org` exits `3`; `git -C ~/cities/weforge
status --porcelain packets.toml` prints nothing.

- [ ] **Step 1: write `packets.toml`.**
- [ ] **Step 2: the two scans.**
- [ ] **Step 3: commit in the city.**

#### Task 2a.3: Case 3, the morning formulation, at its commits

**Covers:** 3

A hand. The liaison's records of the three cases are on the city's host at
`~/cities/weforge/.gc/weforge-packet/acceptance/`, outside git, one
directory per case, each with a `CASE.md` giving its sources, its commits
and how each was established, and its lacked list with a source for each
item (Decisions "The verified claims", 1). They are private: nothing of
them goes in a bead, mail or repository beyond what this plan already
makes public. This task's evidence is a file in the same directory,
`case-3-<date>.md`, and the public summary on the bead is counts and pass or
fail.

**The run, for every case** (Tasks 2a.3 and 2b.2):

1. Make detached worktrees under
   `/var/mnt/scratch/packet-builder/accept/case-<n>/`, one per repository of
   `packets.toml` that the cut reads or searches: the case's repository at
   its commit; sigil-workings, where its `CASE.md` gives a commit, at that
   commit; every other at `git rev-list -1 --before=<the case's
   time> <its default branch>`, the case's time being its escapewheel.org
   commit's committer time.
2. Copy the city's `packets.toml` to `case-<n>/packets.toml`, with each
   `path` pointed at its worktree, `dir` left at the city's ledger (so that
   the cuts' manifests and the misses recorded on them stay, and a fix can
   close them by a checked rerun), and `out_dir` at `case-<n>/packets`. For
   a design case the method's file did not exist at the case's commits, so
   make a one-commit scratch repository `case-<n>/method/` holding the file
   Task 2b.1 configured, declare it as `[repos.method]` with `public =
   true`, and set `derivation_method_file` to its copy there; the live
   checkout of the method's home is not added, since `deps` would then
   search files later than the case.
3. `gc weforge-method packet build --config case-<n>/packets.toml
   --no-model --slug acceptance-case-<n> <the case's flags> --question <the
   case's question file>`, then the
   same without `--no-model`. The question is the case's question as its
   `CASE.md` or its sources give it, else the spec's "Question as put".
4. Assert the mechanical items against the `--no-model` cut's manifest
   (`jq -r '.files[] | "\(.repo):\(.path)"'`), each present; count apart the
   judgment items present in the live cut's manifest, among them the
   material each item of the case's lacked list needed (a lacked item that
   is a fact the design asserted is counted by the files that would have
   corrected it, as its `CASE.md` names them); read the live cut's
   `selector` (verified, its model the one `capacity.toml` gives the
   `research` kind); and check that the manifest's `repos` and every
   `=== FILE:` line name only the repositories the cut admits, that the
   packet holds no store ID (`redact`'s pattern, run with `grep -E`), and,
   for a public destination, that the boundary note names no private
   repository.
5. Write the evidence file; remove the worktrees, `case-<n>/method/` and
   `case-<n>/packets`. The ledger's lines and manifests stay.

A mechanical item that is absent is a recall miss: record it with `packet
miss add` on the `--no-model` cut, file its fix with the Mayor as a quick
fix, and rerun after the fix; a case passes when every mechanical item is
present and the leak checks are clean. Judgment counts pass or fail
nothing; each judgment item absent from the live cut is recorded as a
recall miss (`--source review-missing`), so that the selector's rules
improve from it.

**Case 3** (spec, Case 3; the formulation of 2026-12-17): its packet does
not survive, so the case asserts what the builder's cut carries at the
inferred commits and compares with nothing sent. Flags `--kind formulation
--dest sigil-workings --repo escapewheel.org --allow-private sigil-workings
--active-working <the working its CASE.md names>`; escapewheel.org at
`bba3cf5a`, the commit whose graph matches what the formulation read;
sigil-workings at the commit its `CASE.md` gives.

- Mechanical: `escapewheel.org:craft/docs/workflows.md`,
  `craft/skills/circle-opening/SKILL.md`,
  `craft/skills/archetypal-invocation/SKILL.md`,
  `craft/skills/archetypal-invocation/references/placement.md`,
  `craft/voice/voice.md`, `craft/voice/voice-passages.md`; the decisions
  section non-empty with no store ID; every sigil-workings file in the
  manifest within the allow-list and the circle-opening boundary at that
  commit, each with a templated reason; no sigil-workings `AGENTS.md`, file
  under `.agents/`, or other working's private note.
- Judgment, counted: the three lacked items, the destination graph
  (`entries/*/entry.toml`, `site/wheel/[0-9]*-*.toml`,
  `site/copy/philosophy.toml`, `site/glossary.toml`, the unpublished
  workings' `entry/placement.toml`), every `entries/*/crafting.md` (the
  Morphology), and Camber's entry (`entries/8-camber/`); then the rest of
  the craft's reading list (spec, Case 3, item 7) and the unpublished
  workings' permitted files.
- Reference, reported apart: the next morning's packet, kept beside the
  case with verified commits, is not this case. The hand may cut a
  formulation at its commits and report how many of its sources the cut
  carries; the count passes or fails nothing.

Verify: the evidence file shows every mechanical item present, the judgment
count, the selector's verified model and the leak checks clean; this task
writes only to scratch and to the private acceptance directory, so it
commits nothing.

- [ ] **Step 1: read the case's `CASE.md`.**
- [ ] **Step 2: worktrees and the scratch configuration.**
- [ ] **Step 3: the two cuts and the assertions.**
- [ ] **Step 4: evidence, clean up, the bead's note.**

#### Task 2a.4: the first live formulation, and the recipe retired

**Covers:** 4

The liaison's, charged by the Mayor once Task 2a.3 has passed: at the next
morning formulation, the steps of the spec's "Retiring the liaison's
hand-kept morning formulation recipe", 1 to 4, with `gc weforge-method
packet build --kind formulation --dest sigil-workings --repo escapewheel.org
--allow-private sigil-workings` and `--active-working <the casting's
working>` where there is one. The liaison records on this task's bead, in
public words, the packet's id, whether the app took it whole (the
upload-limit question, Decisions "The verified claims", 5), the count of
`recipe-diff` misses and their fixes, and the retirement.

Verify: the ledger's line for the cut; zero open `recipe-diff` misses on
the cut that matched; the liaison's one line to the operator that the
recipe is retired. The liaison's notebook commit is its own; nothing is
committed here.

- [ ] **Step 1: cut the formulation's packet through the program.**
- [ ] **Step 2: compare with the recipe; record and fix any `recipe-diff`.**
- [ ] **Step 3: retire the recipe on a clean match.**

### Part 2b: the design kinds, the design specimens and the first live design packet

Worked by hands and by the liaison. Waits on Task 2a.2 and on
derivation-method's merge at its home, which is a real dependency: a design
cut refuses without the method's file. Done when `derivation_method_file`
is configured, Cases 1 and 2 have passed their mechanical assertions, and
the liaison has cut a live design packet through the program.

**Requirements**

1. `packets.toml` names derivation-method's merged file, and a design cut
   carries it.
2. Cases 1 and 2 pass every mechanical assertion at their pre-design
   commits, their judgment items are counted apart, and Case 2's packet
   carries no private path or content and says that readers out of reach
   exist.
3. The liaison cuts its first live design packet through the program.

#### Task 2b.1: the derivation method's file

**Covers:** 1

A hand, once derivation-method has merged. Set `derivation_method_file` in
`~/cities/weforge/packets.toml` to the merged file's path in its
repository's checkout on Babbie; that repository must be in `packets.toml`
and, for the file to be read by a public design cut, public. Commit in the
city: `Name the derivation method's file for design packets`.

Verify: `gc weforge-method packet build --no-model --kind design-change
--dest weforge-method --repo weforge-method --question <a file holding a
one-line brief> --out /var/mnt/scratch/packet-builder/method-check` exits
`0` and its
manifest's `method` names the file and its commit.

- [ ] **Step 1: set and commit the key.**
- [ ] **Step 2: the check cut.**

#### Task 2b.2: Cases 1 and 2 at their commits

**Covers:** 2

A hand, by "The run, for every case" (Task 2a.3), evidence in
`case-1-<date>.md` and `case-2-<date>.md`.

**Case 1** (spec, Case 1; destination-metadata-schema): its packet does
not survive, so the case asserts what the builder's cut carries and
compares with nothing sent. Flags `--kind schema-and-rules --dest
escapewheel.org --repo escapewheel.org`; escapewheel.org at `4d7b1dff`, the
commit the design's review read and an upper bound for the cut (Decisions
"The verified claims", 1).

- Mechanical: `escapewheel.org:craft/voice/voice.md`,
  `craft/voice/voice-passages.md`, `docs/site.md`, `site/glossary.toml`,
  `craft/glossary/glossary-pass/SKILL.md`, `tools/site/src/check.rs`,
  `tools/site/src/voice.rs`, `tools/site/src/source.rs`,
  `tools/site/src/glossary.rs`; the decisions section; escapewheel.org's
  root `README.md`, which holds its ADR index and which its `AGENTS.md`
  names; every `docs/adr/*.md` of escapewheel.org and of weforge-commons at
  their pinned commits.
- Judgment, counted: the rest of the lacked list's sources
  (`tools/site/src/render.rs`, `tools/site/tests/render.rs`,
  `site/wheel/0-hub.toml`, `site/tags.toml`, `site/copy/door.md`,
  `site/copy/philosophy.md`), and the files its `CASE.md` names as
  correcting each fact the design asserted.

**Case 2** (spec, Case 2; wheel-architecture): its packet survives, so the
case is both an assertion and a comparison. Flags `--kind
rename-or-cutover --dest escapewheel.org --repo escapewheel.org --rename
'[[set' --rename 'facts.number' --rename 'seq =' --rename '.seq' --rename
'strand' --rename '/entries/' --rename '/wheel/stations/' --rename
'working.toml' --symbol 'song-release'`; escapewheel.org at `b84adbca`,
which the packet's header and its 68 escapewheel.org sources fix.
The spec's bare `seq` is searched as `seq =` and `.seq`: as a fixed string
`seq` matches unrelated words in 144 of weforge-method's files and 112 of
escapewheel.org's at `e38e9563`, while the field's readers write it as a
TOML key or a field access. `song-release` is added so that its packaging
in pentaxis93-nix-config, which names none of the renamed tokens, is found
mechanically (Decisions "The verified claims", 7).

- Mechanical: `escapewheel.org:tools/take-entry.sh`,
  `tools/test/test-take-entry.sh`, `docs/new-entry.md`,
  `tools/take-release.sh`, `tools/song-release/src/working.rs`, and every
  other `tools/song-release/src/*.rs`, `tools/starter-kit/src/album.rs`,
  `tools/course/src/*.rs` and `craft/skills/**` file the tokens hit at the
  commit (the evidence lists them); the escapewheel.org ADRs `0005`,
  `0008`, `0013`, `0014`, `0017`, `0019`, `0027` and `0029`; the commit
  chronology section; pentaxis93-nix-config's `modules/song-release.nix`
  and `modules/song-release/package.nix` at its pinned commit; the
  manifest's `out_of_reach_readers_detected = true`; no sigil-workings or
  weforge-infra file, path or name in the manifest or the packet's file
  lines and boundary note.
- Judgment, counted: the lacked list's public readers that the tokens did
  not hit, indirect references, the selector's `extra_dep_patterns`, and
  the files its `CASE.md` names as correcting the history the design wrote.
- Comparison, reported: of the packet as sent, the sources on
  escapewheel.org's `main` at `b84adbca` (its brief, its concept and a spec
  on another branch are not), the number the live cut carries; each one it
  lacks is recorded as a recall miss (`--source recipe-diff`, its note
  saying "the hand-cut packet carried it").

Verify: both evidence files show every mechanical item present, the
judgment counts, the verified model and the leak checks clean; this task
commits nothing.

- [ ] **Step 1: Case 1.**
- [ ] **Step 2: Case 2.**
- [ ] **Step 3: evidence and the bead's note.**

#### Task 2b.3: the first live design packet

**Covers:** 3

The liaison's, at the next design that goes to the Gemini app: the cut
through `gc weforge-method packet build` outside its context, and, after
the review, `packet audit` and the misses recorded (the skill). The liaison
notes on this task's bead the packet's id and the misses' counts.

Verify: the ledger's line for the cut and its misses recorded; nothing is
committed here.

- [ ] **Step 1: cut, audit, record.**

## What each part needs before the sling

| Part | Before it starts |
| --- | --- |
| 1 | this plan and the spec on weforge-method's `main` |
| 2a | Part 1 merged; for Task 2a.3, the liaison's records, already on the host (Decisions "The verified claims", 1) |
| 2b | Task 2a.2 done; derivation-method merged |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| 1. The program, command, skill, rules, matrix, pointer, tests, documents and record merged, `nix flake check` passing | Part 1, Tasks 1.1 to 1.10; publish's preflight at the merge |
| 2. Installed, pin level, `packets.toml` configured, `derivation_method_file` once derivation-method lands | Tasks 2a.1, 2a.2, 2b.1 |
| 3. All three specimens pass their mechanical assertions and privacy checks at their commits, judgment counted apart, the model verified | Tasks 2a.3 and 2b.2 |
| 4. A live formulation and a live design packet cut outside the liaison's context, the recipe retired | Tasks 2a.4 and 2b.3 |
| 5. Audit, misses, checked closure and stats in the liaison's workflow | Task 1.9 and the skill (Task 1.2); Tasks 2a.3, 2a.4 and 2b.3 use them |

## Left to the builder

Within the spec and the Decisions above:

- The internals of each module below the behavior its brief gives: types,
  function names other than those the Decisions name, and how a subcommand
  shares code with `build`.
- The wording of the skill and the selection rules, within what Task 1.2
  says they carry, and of the help and the record.
- The fixture's file contents, within what each brief says they hold.

## Left to the Mayor

- **Part 1's convoy**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-18-packet-builder.md --part 1`, and
  slung with the variables it prints.
- **Parts 2a and 2b's tasks**, filed in the city's scope in the order
  given, each blocked by the one before; 2b's first task blocked also by
  derivation-method's merge and by Task 2a.2; Tasks 2a.4 and 2b.3 charged to
  the liaison.
- **The route audit** Part 1's merge opens for the liaison's prompt, and
  the deploy Task 2a.1 needs, escalated as `docs/delivery.md` says where
  Babbie restarts.
- **The order against other changes on the liaison's prompt**: where
  crossing-discipline or crossing-topology changes
  `agents/liaison/prompt.template.md` before Part 1 merges, Task 1.2's
  bullet is applied to the text it finds (one bullet in `## What you do`).
- **The record's number**, where another change takes the next free one
  first.

## Library

The need: at the depth of a technique, how to test a deterministic program
that scans repositories and gates private material (a default-deny
boundary's refusals, integration tests over synthetic repositories, replay
of historical cases at pinned commits) and how to stand in for a model
subprocess whose output varies, so that the plan's tasks and tests can be
set. The spec's Library section answers the design's questions on selection
and miss accounting, and its record holds those readings; this plan's
reading is its own.

The reference library was read by a delegated reader at the depth of a
technique. The record holds the passages cited, at
`pentaxis93-library: citations/weforge-method/2026-12-18-packet-builder.md`.
Where this plan's judgment rests on a passage, the text says so by the
passage's number in the record, and the judgment is the plan's own: tests
are layered by scope, most of them unit tests, one run of the built program
per subcommand, and a few replayed cases on the host (library records, 1, 4
and 5); the model is replaced at its process boundary by a stand-in whose
replies share a contract with a recorded real reply, and no gating test
runs the model (library records, 2, 3 and 8); each refusal and each
selector failure has a test of its own (library records, 7 and 9).

The library held nothing adequate on two of the plan's questions, and the
record lists the terms searched: testing a default-deny boundary as a
technique (the plan's table of refusals and its "unrecognized is refused"
rows are its own), and replaying historical cases as characterization or
approval tests (the specimens' runs are the plan's own procedure).

The record lists six corrections to the catalog.

## The review's round

The plan was read by a model of another family than its author's
(weforge-commons ADR 0040): Gemini through the Antigravity CLI,
Orchestrator (Neon) requested, read-only in plan mode from this checkout,
with the spec, the plan, the live code and the public checkouts, and none of
the author's context. The run's transcript shows `gemini-4-neon-high` for
every step. Its report is kept beside the plan,
[2026-12-18-packet-builder-review.md](2026-12-18-packet-builder-review.md).

**The first reading, 2026-12-18**, at `d50b2371`: approvable after revision,
with 16 findings, 6 blocking, 7 should-fix and 3 minor. Each was checked
against the files, and all were taken.

| # | Finding | What changed |
| --- | --- | --- |
| 1 | Rule discovery would not find `site/glossary.toml` at Case 1's commit or in the plan's own fixture, and one `git grep -l` loses which rule each enforcer names | Every `SKILL.md` is governing, rule documents are followed one hop further (not through historical records), and each Hop 1 candidate is read once to attribute it; the fixture names the rules as escapewheel.org does (Decisions "Rules and their enforcers"; Task 1.3) |
| 2 | Private paths could reach `scan.json` and the staged workspace through dirty paths, rule greps and unconditional paths; `admit` ignored targets; the method's file was not gated; `assemble` could follow a link or read a moved repository | Dirt, rules and ADRs are read from the filtered inventory; unconditional paths are dropped at the inventory; `admit` takes targets and refuses repositories inside never-included places; `privacy::method` gates the method's file; `assemble` checks `HEAD`, file kind and containment (Decisions; Tasks 1.5 and 1.7) |
| 3 | Redaction failed open when the rig listing could not be read, and a test contradicted the pattern | `listing_or` with `gc rig list --json`, failing closed; the test's non-matches are `hq-ok` and `foo-12ab` (Decisions "Store-ID redaction"; Task 1.4) |
| 4 | Passing the city's provider in the Policy shape overrode a provider tie on the `research` kind | The `--provider` value or `None` is passed, as the spec says, with a test for the tie (Decisions "The selector's call"; Task 1.8) |
| 5 | `git diff-tree` lists no paths for a merge or root commit, so a program fix could close on an old binary | `--root -m --first-parent`; `unknown` and `none` commits refuse; precision misses, closed misses and neutral items are settled (Decisions "Checked closure"; Task 1.9) |
| 6 | Concurrent cuts could share a packet id and a work directory, and the ledger line had two `packet` keys | Each stage directory is unique; the id is allocated with the writes in one locked section; the ledger's path field is `path` (Decisions "The manifest and the ledger", "Staging"; Task 1.7) |
| 7 | A work directory under the ledger's directory would fail the nightly backup when its files vanish | Every short-lived file is under `<city>/.gc/tmp/weforge-packet/`, which the backup excludes (Decisions "The verified claims", 4) |
| 8 | The claim about pentaxis93-nix-config was false, and Case 2's tokens missed the packaging | The claim is corrected and Case 2 adds `--symbol song-release` (Decisions "The verified claims", 7; Task 2b.2) |
| 9 | Amendment references wrap onto the next line in real ADRs | The whole paragraph is read for `ADR <n>` (Decisions "ADRs and history"; Task 1.3) |
| 10 | Task 1.8 ran a live model to record its fixture | The reduced reply is given in the brief; no build step runs a model (Task 1.8) |
| 11 | `process::run` reads output as UTF-8, which corrupts binary blobs, and `git grep` exits `1` on no match | `packet::git` runs git on raw bytes with standard input and allowed codes (Decisions "The program's layout"; Task 1.1) |
| 12 | `Selection` was needed before the task that defined it; the SHA-256's place, `mod.rs` in file lists, configuration before dispatch, and the fixture's growth were unstated | `Selection` is defined in Task 1.5; the SHA-256 is in `config.rs`; `mod.rs` is listed; main loads the configuration first; Task 1.4 extends the fixture |
| 13 | The narrowing of `deps` to named patterns was unstated; the boundary note lost its reminder; `lines`, the two decisions files and `--question -` were unspecified | Each is stated (Decisions "Incoming readers", "`scan.json`", "`selection.json`", "The packet", "The question's paths"; Tasks 1.3, 1.4, 1.7) |
| 14 | Tests could read the operator's home, and some refusals had no row | `HOME` and `XDG_STATE_HOME` are the test's own; the rows are added (Global Constraints; Tasks 1.5, 1.7, 1.8, 1.9) |
| 15 | Two British spellings | Corrected |
| 16 | `run.sh`'s mode, `PROGRAMS`' order, the prompt test's file, and `--out`'s directory | Each is stated (Tasks 1.1, 1.2, 1.3) |

The same revision takes in the liaison's records of the three specimens
(Decisions "The verified claims", 1; Tasks 2a.3 and 2b.2): Case 2's commit
is `b84adbca`, and Cases 1 and 3 are assertions on what the lost packets
lacked rather than comparisons with them.

**A second pass, 2026-12-18**, at `11588100`, read the revision for
whether each finding was met and whether a change had broken something
else. Its transcript shows `gemini-4-neon-high` for every step. It found
thirteen findings met and three met in part, and gave 8 new findings, 1
blocking, 3 should-fix and 4 minor, all taken. Its report is kept beside
the first,
[2026-12-18-packet-builder-review-2.md](2026-12-18-packet-builder-review-2.md).

| # | Finding | What changed |
| --- | --- | --- |
| 1 | A design case replayed at its historical commits could not reach the method's file, which did not exist then | The replay makes a one-commit scratch repository holding the method's file and declares it public (Task 2a.3, step 2) |
| 2 | Case 1 asserted a `docs/adr/README.md` that does not exist; `adr.rs` did not say it skips unnumbered files | Case 1 asserts escapewheel.org's root `README.md`, which holds its ADR index; `adr.rs` indexes numbered files alone (Decisions "ADRs and history"; Task 2b.2) |
| 3 | The replay deleted the state where its misses were recorded | The replay keeps the city's ledger as `dir` and removes only its packets and scratch (Task 2a.3) |
| 4 | Deny places that do not exist cannot be canonicalized; what `admit` admits was unstated; `adr.rs` did not say it reads the filtered inventory | Canonicalized by the deepest existing ancestor; every `Public` repository and each authorized one are admitted; the inventory is named (Task 1.5; Decisions) |
| 5 | Two stale references | Corrected (Tasks 1.7 and 1.8) |
| 6 | `beads.rs` read the listing without the fallback; the stage directory's parent and its time source were unstated | The listing is `listing_or`'s; `create_dir_all`, `SystemTime::now()` and a retry (Decisions) |
| 7 | `--out` of `scan` is a file; `--question` takes a file; `--out` directories are made; sigil-workings' commit applies where a record gives one | Corrected (Tasks 1.7, 2a.2, 2a.3 and 2b.1) |
| 8 | One British spelling | Corrected |

The changes made for the second pass were not read again from outside: the
plan's author checked them against the files and ran Part 1 through
`derive --dry-run`.

