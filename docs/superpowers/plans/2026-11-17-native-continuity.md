# Native continuity: implementation plan

Date: 2026-11-18. Status: planned by a hand the Mayor charged on 2026-11-18,
from the approved spec, after the spike the spec asks for was run and the
spec revised from its readings. Slug: `native-continuity`.
Home: weforge-method, with one part in the city's repository.

**Spec:** `docs/superpowers/specs/2026-11-17-native-continuity-design.md`
(weforge-method).

> **For agentic workers:** parts 1 and 2 are weforge-method rig parts, built
> by the dispatched path (`superpowers-build-from-convoy` over one convoy
> each, slung by the Mayor) from the build inputs `gc weforge-method derive`
> makes from this plan. A task's brief is what its bead carries, with this
> plan's Global Constraints and Decisions. Part 3 is the city's and the
> Mayor's: hands for its files and its proof, the Mayor for every delivery,
> and the operator, through the liaison, where a session they work in
> restarts. Steps use checkbox (`- [ ]`) syntax.

**Goal:** every start of every session of the city is a first start, with
what the session needs in the stores: a hand takes its charge from its
hook, starts fresh, named and in Remote Control, and is released when it is
closed; the Mayor and the liaison start fresh, the liaison keeping its own
note at every natural pause; and the city runs upstream's hooks unchanged.

**Architecture:** part 1 gives the hand agent the fresh wake mode and a
provider of the pack's, `hand`, whose command is a new program,
`weforge-launch`, that names the session from its alias and starts Remote
Control; states the charge's record once, as a template fragment that the
hand's prompt and the Mayor's role render and the handover skill copies;
rewrites the hand's prompt around upstream's start protocol; adds to `close
hand` the release of the alias's beads; re-pours the Mayor's role on
charging a hand; and writes the ledger of departures and the decision
record. Part 2 gives the liaison the fresh wake mode and its note at each
pause, by id, and gives the Mayor's role its claim at every start and its
practice of asking the liaison before a delivery. Part 3 proves in a
scratch city what the spike did not run, delivers parts 1 and 2 in the
order the spec gives, changes the city's own files, and records the
completion.

**Tech Stack:** Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2, pinned in
pentaxis93-nix-config; Gas City's source read at `v1.5.1`; gascity-packs at
`0b0d962`; Gas City's `text/template` prompts and fragments; Rust 1.98.1
for the new program and the close's step, with the crate's existing
dependencies and no new one (weforge-commons ADR 0014); TOML manifests; Nix
flakes; Radicle 1.10.3.

## The order

Part 1 is slung after this plan merges. Part 2 is slung after part 1's pin
has moved (Task 3.4), not at part 1's merge: both re-pour the Mayor's
fragment and part 2's texts read part 1's, and the pin waits while the
installed programs differ from the head, so a part 2 merged before part 1's
deploy would ride on that deploy's move and restart the liaison fresh before
it was asked. Part 3 is the city's part and runs beside them: its Task 3.1
waits on part 1's merge, its Tasks 3.2 to 3.5 deliver part 1, its Task 3.6
brings weforge-commons' sentence level with it, its Task 3.7 asks the
liaison before part 2's sling and records part 2's delivery, and its Task
3.8 delivers the city's own files. Its last task records the completion.

**The Mayor's acts are part 3's tasks.** The spec calls the assignment and
the change-over tasks of part 1. `gc weforge-method derive` makes every
task of a rig part a bead of the one convoy that the pool's builders run
before the merge (`src/derive.rs`), so a Mayor's act after the merge cannot
sit there. Every act of the Mayor's or the operator's is a task of part 3,
in the city's scope, each naming the part it delivers, in the order the
spec gives.

**The Mayor's prompt is where factory-definition leaves it.** The Mayor's
prompt is the city's today, `~/cities/weforge/agents/mayor/prompt.template.md`.
factory-definition's part 4 (its Task 4.1) moves it into the pack by
copying the city's prompt, and is open at this plan's writing. Whichever
lands second carries the other's result (the spec's "The pack's Mayor
carries both"):

- Where factory-definition's part 4 has not merged when this plan's Task
  3.8 starts, Task 3.8 edits the city's prompt and sets the Mayor's wake
  mode in the city's patch, as written; factory-definition's Task 4.1 then
  copies the one-Mayor prompt and sets `wake_mode = "fresh"` in the pack's
  `agents/mayor/agent.toml`, and the Mayor amends that task's brief to say
  so before its sling.
- Where it has merged first, the Mayor amends Task 3.8 before it starts:
  the prompt's re-pour and the wake mode go to a weforge-method change of
  the pack's `agents/mayor/`, which keeps the four `templateFirst` slots
  personal-pack names, `mayor-charter`, `strategy-tool`, `city-facts` and
  `weforge-methodology`, and Gas City's `mayor-slash-note` blocks; and the
  record of the copy of upstream's scaffolded prompt, with its test, covers
  the part the one-Mayor prompt keeps.

**The city's prompt says otherwise until Task 3.8.** Its section on this
city tells the Mayor to send a hand its charge "as the session's first
message", and its frame says that the specific governs. Before part 1's
pin moves (Task 3.4) the running role and hands are the old ones, and the
Mayor charges a hand by mail as today. From the move to Task 3.8 it charges
a hand by the role's three steps, which the spec approves; Task 3.8 removes
the sentence.

## Global Constraints

Every dispatched task of parts 1 and 2 carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges.
  A brief that names a passage of it, as "the spec's "The hands"", means
  that passage, read there whole; the brief and the Decisions win where
  they are more exact. The spec's Terms define upstream, Gas Town, a manual
  session, a named session, the wake mode, the hook, a handoff mail,
  priming, a hand's alias and the charge's record, and every text this
  plan writes uses them so.
- **Every start is a first start.** No text written here has a session
  depend on a resumed conversation, take its charge from a first message,
  or use the provider's own clear to begin again.
- **Nothing is routed to the hand agent.** No formula, order, route,
  command or text of the pack names the hand agent as a target of routed
  work, and every text that says how work reaches a hand says by
  assignment to its alias.
- **Every rule is given with its reason.** Each rule a prompt or a skill
  gains says why it holds, in the style of the texts it joins.
- **Nothing private, no store IDs.** Every bead, mail, patch, commit
  message, report and fixture is public text: it names the change by its
  slug, `native-continuity`, never by a store ID, and holds nothing of the
  operator's own record. The charge's record is public text on a bead.
- Each text is written with the pack's documentation skill
  (`weforge-method.documentation`), from the spec's declarations and this
  plan's, and nothing beyond them.
- The tests read files as written: they squash a file's text and assert
  phrases, in `tests/hand.rs`'s and `tests/fragment.rs`'s style; a program's
  tests run it through its command or by name, with the test double
  standing in for `gc` (`tests/support`). A test that asserts a re-poured
  passage changes in the same task as the passage, and a new test is seen
  failing before its text or code is written.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`. This change writes one, Task 1.8's; it is Proposed, and a
  test finds it by its title, so that a renumbering at integration changes
  no test (ADR 0001).
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. Its `radicle-node` 1.10.3 build fails at this plan's writing
  in that package's own test `rad_patch_merge_unauthorized_branch` on the
  remote builder, a known failure filed in weforge-method's scope and not
  this change's; a task's own verification runs the smaller checks it
  names, with `cargo clippy --all-targets -- -D warnings` and `cargo fmt
  --check` where it touches Rust, and reports the flake check's result as
  it stands.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/native-continuity/target`. A tool call
  ends after ten minutes, so `nix flake check` is started detached
  (`setsid -f nohup nix flake check < /dev/null >
  /var/mnt/scratch/native-continuity/<task>-check.log 2>&1`) and read from
  the log's end. One Nix command at a time; `free -m` first, stop below 1
  GiB available.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep
  their words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **The protocol's first step is the claim, and nothing before it.** The
   hand's prompt has a start run `gc hook --claim --json` before it loads a
   skill, lists or reads anything, and a hand that finds no work answers in
   one line and drains nothing (Task 1.4).
2. **Who drives.** A hand that works alone works on from its last note; a
   hand a person works in says in one line what charge it holds, where the
   last note left off, and that a fresh start is asked of the hand and the
   provider's clear would leave it without its instructions, then waits
   (Task 1.4).
3. **The record is one statement.** The charge's record has one home, and
   the prompt, the role and the skill give it as that home does; no text
   gives a fourth form of it (Tasks 1.1, 1.4, 1.6, 1.7).
4. **The launcher hides nothing from Gas City.** It passes every argument
   in the order given, adds the two flags only before Claude's program,
   writes nothing to the terminal, and replaces itself with the program
   (Task 1.2).
5. **The release is leased.** The close releases a bead only while the
   hand's alias still holds it, and never with `--force` (Task 1.5).
6. **The liaison's note is never shown at every prompt.** It is marked
   read as it is sent, and a start reads it by its id (Tasks 2.1, 2.2).
7. **The liaison answers once its note is current.** The Mayor's role and
   the liaison's prompt say the liaison answers the Mayor's ask once its
   own note is current, and asks the operator only when a conversation
   with them is under way; nothing waits for a leave-note (Tasks 2.2,
   2.3).

---

## Gas City at the city's pin

The spike the spec asks the plan to run first ran on 2026-11-18 from 00:58Z
in a scratch city kept apart from the live one, on the city's pins. Its
readings, with their evidence, are
`docs/superpowers/builds/native-continuity-spike/readings.md`; the scratch
city is gone, and its trace is archived at
`/var/mnt/scratch/native-continuity/plan/spike-evidence.tar.gz` beside
`results.md`. Three behaviours differed from the spec as first read, and the
spec now states each as it ran, with the operator's decisions on what the
readings put to them (the spec's "What the operator chose", 4 and 5, and
its first choice confirmed). What this plan takes from them:

1. **A closed hand's bead stays assigned to its alias, open or in
   progress**, since the orphan sweep keeps a bead a manual session claimed;
   a new hand of the slug takes it up at its first claim. The close's
   release (Task 1.5) is for a deliberate close.
2. **No hand's claim takes routed work.** A bead routed to the hand agent
   starts aliasless sessions of the hand agent; the invariant and its test
   (Task 1.6) stand on that.
3. **Any skill's change restarts both standing sessions** within a tick,
   and a hand with no assigned work is drained by a change of its
   provision and sleeps until something wakes it. Part 1 changes a skill,
   so its delivery restarts the Mayor and the liaison too (Task 3.4).
4. **The provider is named `hand`**, since under another name Gas City adds
   a pool-worker agent of it at the city and in every rig.
5. **`gc session reset <alias>`**, run from outside a hand, starts it fresh
   through the launcher on its bead: the change-over's form (Task 3.5).
6. **`always` with `fresh` prints two lines on standard error** for every
   `gc` command that loads the city, once both standing sessions are fresh.
   It stops nothing.

Read at this plan's writing, beside the spike:

- **The pin moves itself.** The `pin` order moves the city's pin to the head
  of weforge-method's default branch within ten minutes of the installed
  programs being the head's (`docs/delivery.md`, ADR 0031), and nothing
  holds it. So a delivery lands at the pin's move, and the Mayor's ask of
  the liaison comes before the act that brings it: for part 1, the deploy of
  its programs; for part 2, which changes no program, its sling, since its
  merge moves the pin at a time publish sets.
- **A pack declares a provider in `pack.toml`.** Gas City merges a pack's
  `[providers.<name>]` into the city's providers where the city declares no
  provider of that name (`internal/config/pack.go:235-245`), so a city that
  declares its own `[providers.hand]` replaces the pack's.
- **`gc bd release-if-current <id> <assignee>`** returns a bead in progress
  to open and unassigned only while its assignee is still the one named,
  and changes nothing else (`internal/beads/bdstore.go:1577-1610`); an open
  bead's assignment is cleared by `bd update <id> --assignee ''
  --if-assignee <alias>`, which writes nothing on a mismatch (exit 13), and
  `--unset-metadata <key>` removes a key.
- **The pin's route directories** are `formulas/`, `assets/`, `doctor/` and
  `agents/` (`src/pin.rs`'s `ROUTE_DIRS`), so the pin moves after parts 1
  and 2 each open a `route-audit` task, since each changes files under
  `agents/`.
- **The live city's `claude` provider names no command of its own**
  (`~/cities/weforge/city.toml`), so `claude` on the sessions' `PATH` is
  the program the launcher starts.

## Decisions this plan makes

Within the spec and its "Left to the planner and the builder", settled here
so that every brief can carry them.

- **The charge's record, stated once.** The one statement is a template
  fragment of the pack, `template-fragments/weforge-method-charge-record.template.md`,
  defining `weforge-method-charge-record`: a sentence that the record is a
  comment on the bead the work belongs to, then the form as a fenced
  `text` block, exactly

  ```text
  Charge for <alias>
  Works: alone | with a person
  Charge: at <path> | below | with the person
  ```

  then what each line means as the spec's "The charge's record" gives it,
  the newest such comment with the hand's own alias governing, and that a
  hand that finds none, or one it cannot read by this form, says so in one
  line and waits. The hand's prompt and the Mayor's fragment each render
  it with `{{ template "weforge-method-charge-record" . }}`; the handover
  skill, which Gas City does not render, holds the fragment's text between
  the lines `<!-- the charge's record, as weforge-method-charge-record states it -->`
  and `<!-- end of the charge's record -->`; `tests/charge.rs` holds the
  skill's copy equal to the fragment's body.
- **The launcher** is the program `weforge-launch` (`src/launch.rs`,
  `src/bin/launch.rs`, a `[[bin]]` in `Cargo.toml`). It is called as
  `weforge-launch <program> <arguments...>`. It reads `GC_ALIAS`: an alias
  `<rig>/weforge-method.<slug>` names the session `<slug> · <rig>`, and
  `weforge-method.<slug>` names it `<slug> · city`, where the rig is not
  empty and the slug is not empty and holds no `/`. Any other alias, an
  absent one included, names it `hand · slug unread`, and appends one line,
  `<UTC time> weforge-launch: cannot read a rig and a slug from alias
  '<alias>'`, to `<city>/.gc/runtime/packs/weforge-method/launch.log`, the
  city from `GC_CITY_PATH`, else `GC_CITY`, and no line where neither is set
  or the file cannot be written. When the program's file name is `claude`,
  it replaces itself with the program and the arguments `--name <name>
  --remote-control <name>` followed by every argument given, in order;
  before any other program it replaces itself with the program and the
  arguments alone. It writes nothing to standard output or standard error,
  except with no program at all, which prints one line of usage to standard
  error and exits 2, since there is nothing to start. A program it cannot
  start is exit 1 with the error on standard error. It creates the log's
  directory where it is missing, and a failure to do so is ignored. Its one
  argument of its own is `--version` given alone, which prints the version
  line every program of the pack prints (`src/version.rs`) and exits 0, so
  that `tests/version.rs` holds it with the others; it parses no other
  argument, since every argument after the program is Claude's.
- **The provider** is declared in `pack.toml`:

  ```toml
  [providers.hand]
  base = "claude"
  command = "weforge-launch"
  args = ["claude"]
  ```

  and the hand's agent names it, `provider = "hand"`, beside `wake_mode =
  "fresh"`. The base `claude` resolves to the city's own provider of that
  name, so a hand gets the city's model, effort and environment. A city
  whose `claude` provider names a command of its own declares its own
  `[providers.hand]` with that command as the argument, which replaces the
  pack's, and the README says so.
- **The close's release** is a step of `close hand` after the session's
  close and before the worktree, in both scopes the hand's beads can be
  in: for a rig's hand the rig's (`gc --city <city> bd --rig <rig>`) and
  the city's (`gc --city <city> bd`), for a hand at the city the city's
  alone. It lists the beads assigned to the alias with `list --assignee
  <alias> --status open,in_progress --json`; for a bead in progress it runs
  `gc bd release-if-current <id> <alias>`, and for an open one `update <id>
  --assignee '' --if-assignee <alias>`; then, for either, `update <id>
  --unset-metadata weforge.charge.hand --unset-metadata weforge.charge.at`
  when the bead carries either key. `list` is called with `-n 0`, since bd
  returns fifty rows by default. Each released bead prints `released: bead
  <id>`. A lease that no longer holds, `skipped` on the standard output of
  `release-if-current` (which exits 0 either way) or exit 13 from the
  leased `update`, prints `left: bead <id> held by another` and changes it
  no further. A failed call is the step's failure, printed while the later
  steps run, as every step of the close. The step runs only once the
  session is closed or gone, since a live hand may still be working its
  bead; where the session's step failed it prints `left: beads of <alias>,
  its session did not close`. It runs under `--discard` too, since a
  discarded hand holds nothing either.
- **The change-over's restart** is `gc session reset <alias>`, run by the
  Mayor from outside the hand, since the old prompt forbids a hand to
  request one.
- **The liaison's note** is kept by `leave-note`'s new section `## Keeping
  the note`, which the liaison's prompt names, since the prompt names skills
  and no path or command of its own. It is sent with `gc mail send liaison -s "The
  liaison's note, <YYYY-MM-DD HH:MM UTC>" -m "<note>"`, its id read from
  the command's output, marked read with `gc mail mark-read <id>`, and the
  id written as the one line of `$GC_DIR/.liaison-note`, beside the
  notebook's `$GC_DIR/.liaison-notebook`. A start reads the line and the
  note with `gc mail read <id>`. The note a start writes first has the
  subject `The liaison's note, <time>, at a start`; a start that finds such
  a note as the newest knows that the session before it wrote none of its
  own, and says so in its first line to the operator with the time the
  subject gives. A start that finds no line, or a line whose note `gc mail
  read` cannot find, says that.
- **Standard error.** Two of the pack's programs read a `gc` command's
  standard error: the capacity program's routes match one reload phrase in
  it (`src/capacity/routes.rs`), which the warning does not touch, and
  `move-parts` gives it as a failure's message (`src/move_parts.rs`), where
  the warning's two lines will show beside the failure. Neither needs a
  change, and none is made.
- **The Mayor's wake mode** is set in the city's existing patch of the
  Mayor in `city.toml`, `[[patches.agent]] name = "mayor"`, beside its
  `args`, where the Mayor is still the city's (The order).
- **The ledger** is `docs/upstream/departures.md`, a table with the
  columns What departs, Where it lives, Reason, and What retires it, and
  its five rows from the spec's "The ledger of departures", each row's
  "Where it lives" `the pack` or `WeForge's city`. `docs/upstream/README.md`
  links it in one line.
- **The record** is the next number in `docs/adr/`, titled `A session's
  continuity is Gas City's, and the city lists each departure from upstream
  with its reason`.
- **weforge-commons** describes a hand's charge as a first message in one
  sentence, `AGENTS.md`'s "The session reads its charge from its first
  message." It changes in Task 3.6, by a hand in weforge-commons, after part
  1's delivery and before its record is closed. Its `CONTRIBUTING.md` says
  nothing of a hand's first message.

## Parts, in order

### Part 1: weforge-method, the hands

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.8 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge, the Mayor slinging and touching nothing
until the merge. Slung after this plan merges. It adds a program, so its
delivery is the programs' on Babbie before the city's pin, and its pin's
move restarts every hand without assigned work and both standing sessions:
part 3's Tasks 3.2 to 3.5 deliver it. The part is done when the hand's
manifest and the pack's provider, the launcher, the charge's record, the
hand's prompt, the close's release, the Mayor's role on hands, the handover
skill, the documents, the ledger and the record are on `main`.

**Requirements**

1. The pack states the charge's record once, as a template fragment.
2. The program `weforge-launch` names a hand's session from its alias and
   starts Remote Control before Claude's program, and adds nothing before
   another.
3. The hand's agent starts fresh through the pack's provider `hand`, which
   inherits from the city's `claude`.
4. The hand's prompt begins every start with the claim, gives the charge's
   record, and holds what a hand keeps, a compaction, a fresh start on
   purpose and a clear as the spec says.
5. `close hand` releases every unclosed bead assigned to the hand's alias,
   in the hand's scope and the city's, and removes the charge's metadata.
6. The Mayor's role charges a hand through the hook, states the invariant
   with a test that nothing of the pack routes to the hand agent, starts a
   hand reported gone by the same steps, and closes a bead a hand holds
   only by its owner.
7. The handover skill gives the charge's record and no line to paste.
8. The pack's documents say how a hand gets its charge, the ledger exists
   with its first entries, and the record decides a session's continuity.

#### Task 1.1: the charge's record, stated once

**Covers:** 1

**Files:**
- Create: `template-fragments/weforge-method-charge-record.template.md`, `tests/charge.rs`

**Brief:**

The spec's "The charge's record is the interface between whoever charges a
hand and the hand", whole, and the comment chosen over the description and
the metadata (Decisions "The charge's record, stated once"; Review Focus
3). The fragment opens with `{{ define "weforge-method-charge-record" -}}`
and ends with `{{- end }}`, as `template-fragments/weforge-method-operator-intent.template.md`
does. Its body: one sentence that the charge's record is a comment on the
bead the work belongs to, which tells a hand what it is charged with and
whether it works alone; the form, as the Decisions give it; one sentence
each for the three lines (the fixed first line, by which a reader finds the
record among the bead's notes; `Works:`, in one of two fixed phrases; and
`Charge:`, in one of three, with `at <path>` a file on the city's host,
`below` the charge's text from the next line to the comment's end, and
`with the person` a charge held where public text cannot point, which the
person who works in the hand brings); that the comment is public text and
holds nothing private; that the newest comment opening with `Charge for`
and the hand's own alias governs; and that a hand that finds no such
comment, or one it cannot read by this form, does not guess but says so in
one line and waits. It names no path, host, person or tool.

Tests in the new `tests/charge.rs`: `the_record_is_a_named_template` (the
file opens with the define line and ends with the end line);
`the_record_has_its_three_lines` (the fenced `text` block holds exactly the
three lines of the Decisions, in order); `the_record_says_what_governs`
(squashed: `newest`, `own alias`, `public text`, `does not guess`,
`waits`); `the_record_names_no_place` (none of `/var/`, `/home/`, `~/`,
`Babbie`).

Verify: `cargo test --test charge --test links`.

Commit: subject `State the charge's record once, as a fragment of the pack`.

- [ ] **Step 1: write the tests**; expected: they fail, the fragment missing.
- [ ] **Step 2: write the fragment.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: the launcher

**Covers:** 2

**Files:**
- Create: `src/launch.rs`, `src/bin/launch.rs`, `tests/launch.rs`
- Modify: `src/lib.rs` (`pub mod launch;`), `Cargo.toml` (one `[[bin]]`, `weforge-launch`, `src/bin/launch.rs`), `tests/version.rs` (`PROGRAMS`), `README.md` and `docs/delivery.md` (the lists of programs and the `command -v` line), `docs/roadmap.md` (its list of programs)

**Brief:**

The spec's "Every hand starts named and in Remote Control" and its four
conditions (Decisions "The launcher"; Review Focus 4). `src/launch.rs`
holds the logic as functions the binary calls: `pub fn name(alias:
Option<&str>) -> Result<String, String>`, which gives the name or, for an
alias it cannot read, the reason; `pub fn arguments(program: &OsStr, name:
&str, rest: &[OsString]) -> Vec<OsString>`, which puts `--name <name>
--remote-control <name>` before `rest` when the program's file name is
`claude` and returns `rest` unchanged otherwise; and `pub fn run(args:
Vec<OsString>, env: &HashMap<OsString, OsString>) -> i32`, which logs a
failure to read the alias as the Decisions say and replaces the process
with the program by `std::os::unix::process::CommandExt::exec`, returning
only on failure. The binary reads its arguments and environment and exits
with `run`'s status. The name's separator is ` · ` (a space, U+00B7, a
space). The module's comment says what the launcher is for and why it
writes nothing to the terminal: Gas City's guide asks a wrapper to keep its
diagnostics out of the interactive terminal, and the hand's pane is one.
The binary uses no argument parser, since every argument after the program
is Claude's and a parser would take Claude's flags for its own; it answers
`--version` alone as the Decisions say. The program joins the documents'
lists in this task, since `tests/pack.rs`'s
`the_documents_name_every_program_the_package_installs` fails otherwise:
`README.md`'s list and `docs/delivery.md`'s, with its count, fifteen, and
its `command -v` line, and `docs/roadmap.md`'s.

Tests in the new `tests/launch.rs`, each running the built
`weforge-launch` (`env!("CARGO_BIN_EXE_weforge-launch")`) with a temporary
directory holding a stand-in program, a shell script that writes its
`$0`, its arguments one per line, `GC_ALIAS` and its working directory to
a file and exits 0, named `claude` for the Claude cases and `codex`
otherwise:

- `a_rig_hand_is_named_by_its_slug_then_its_rig`: `GC_ALIAS=alpha/weforge-method.twin`,
  program `claude`, arguments `--permission-mode x --settings s --session-id
  i 'the prompt'`: the stand-in received `--name 'twin · alpha'
  --remote-control 'twin · alpha'` then the seven arguments in order, the
  prompt last; standard output and standard error are empty.
- `a_city_hand_says_it_is_the_city_s`: `weforge-method.twin` gives `twin ·
  city`.
- `an_adhoc_alias_reads_as_a_slug`: `alpha/weforge-method.hand-adhoc-3f2a`
  gives `hand-adhoc-3f2a · alpha`.
- `an_alias_it_cannot_read_starts_the_program_all_the_same`: for each of an
  absent alias, `''`, `mayor`, `alpha/weforge-method.` and
  `weforge-method.a/b`, with `GC_CITY_PATH` a temporary city: the stand-in
  received `--name 'hand · slug unread' --remote-control 'hand · slug
  unread'` and every argument; `.gc/runtime/packs/weforge-method/launch.log`
  under the city gained one line naming the alias; nothing on standard
  output or standard error.
- `no_city_means_no_log_and_no_failure`: an unreadable alias with neither
  `GC_CITY_PATH` nor `GC_CITY`: the program starts, nothing is written.
- `another_program_gets_nothing_added`: program `codex`: the stand-in
  received exactly the arguments given, whatever the alias.
- `the_launcher_is_replaced_by_the_program`: the stand-in also writes its
  own process id, `$$`, which equals the id of the child the test spawned
  as `weforge-launch` (the process Gas City checks is the program's own).
- `the_version_is_the_launcher_s_own`: `weforge-launch --version` alone
  exits 0 with the version line, and starts nothing.
- `no_program_is_usage`: no arguments: exit 2, one line on standard error.

Unit tests of `name` in `src/launch.rs` cover the same aliases.

Verify: `cargo test --test launch --test version --test pack --lib`, clippy and fmt.

Commit: subject `Add weforge-launch, which names a hand's session from its alias and starts Remote Control`.

- [ ] **Step 1: write the tests**; expected: they fail, the program missing.
- [ ] **Step 2: write `src/launch.rs`, the binary and the `[[bin]]`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: the hand's agent and the pack's provider

**Covers:** 3

**Files:**
- Modify: `agents/hand/agent.toml`, `pack.toml`, `tests/hand.rs`, `tests/pack.rs`

**Brief:**

The spec's "Every hand starts fresh" and the provider's declaration in
"Every hand starts named and in Remote Control" (Decisions "The provider").
`agents/hand/agent.toml` gains `wake_mode = "fresh"` and `provider =
"hand"`; its `description` loses "claims nothing, never drains" and reads
`A session for a person, or for a part no rig can take: interactive, it
takes its work from its hook and never drains`; `prompt_mode` and
`work_dir` stand. `pack.toml` gains the `[providers.hand]` table of the
Decisions, with a comment above it that says why the provider is named for
the hand agent (Gas City makes an implicit pool-worker agent of every
provider's name at the city and in each rig, except where an agent of that
name exists) and why its base is `claude` (the city's own provider of that
name, so a hand has the city's model, effort and environment).

Tests: in `tests/hand.rs`, `the_manifest_has_exactly_three_keys` becomes
`the_manifest_has_exactly_five_keys` (`description`, `prompt_mode`,
`provider`, `wake_mode`, `work_dir`; the new description; `provider` is
`hand`; `wake_mode` is `fresh`; `prompt_mode` and `work_dir` as they are).
In `tests/pack.rs`, `the_pack_imports_nothing` becomes
`the_pack_declares_only_itself_and_the_hand_s_provider` (the keys of
`pack.toml` are `pack` and `providers`, and `providers` holds `hand`
alone), and new `the_pack_declares_the_hand_s_provider` (the table
`providers.hand` has exactly `base = "claude"`, `command =
"weforge-launch"` and `args = ["claude"]`, and its name is the hand
agent's directory name under `agents/`).

Verify: `cargo test --test hand --test pack`.

Commit: subject `Start every hand fresh through a provider of the pack's that launches it by name`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: edit the manifest and `pack.toml`.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.4: the hand's prompt

**Covers:** 4

**Files:**
- Modify: `agents/hand/prompt.template.md`, `tests/hand.rs`, `tests/operator_intent.rs`

**Brief:**

The spec's "Every start of a hand is the same", "No mail carries the
charge", "What a hand keeps, and where", "A clear is not a way to begin
again", "A hand holds one bead" and the hand's part of "Nothing is routed
to the hand agent" (Review Focus 1 and 2). The prompt keeps its title, its
first paragraph, its headings, the operator-intent template call, the note
at each step, `## The store`, `## Mail` and `## Secrets and names`, and
names the Mayor once, in the mail sentence. These change:

- **`## Your charge`** keeps its heading, and its first paragraph becomes
  the start protocol of the spec, in its three numbered steps, the first
  one `gc hook --claim --json`, done before anything else, with the reason
  (a session told to do one thing first does it, so a hand starts lean).
  Step 2 renders `{{ template "weforge-method-charge-record" . }}` and then
  the two cases, alone and with a person; the person's case gives the one
  line, where the last note left off at a start that follows earlier work,
  and the line that a fresh start is asked of the hand and that the
  provider's clear would leave it without its instructions. Step 2 has the
  hand read any mail an earlier session of the hand left, a `HANDOFF` mail
  among them, and mark each read once read, with the reason (an unread mail
  is shown at every prompt and three keep newer mail out). Step 3 answers
  in one line that the hand is waiting for its charge, says that
  upstream's `drain` result means only an empty hook and the hand drains
  nothing, and that the hand claims again when a nudge or a message
  arrives; and that a charge a person speaks that names a bead is recorded
  by the hand itself (the record, the assignment to its own alias, then the
  claim) before the work starts, while one that names no bead carries
  nothing across an end, which the hand says once. The sentences on owning
  the work and on working from `pwd -P` stay, in this section, as does the
  operator-intent call, alone between blank lines.
- **The rule's reach for a hand:** "a hand charged by mail records no
  decision as the operator's and tells the operator nothing" becomes "a
  hand that works alone records no decision as the operator's and tells
  the operator nothing", since no mail carries a charge.
- **The phase bead.** The instruction to set a phase bead in progress goes,
  since the claim does it; the hand still leaves the bead's close to
  whoever the loop names.
- **`## What a hand keeps`**, new, after `## Your charge`: the note on the
  bead at each step is the whole of a hand's continuity across an end
  nobody called; when a mail titled `context cycle` arrives, run `gc prime`
  and read the bead's notes again; for a fresh start on purpose, write the
  note on the bead and run `gc handoff "HANDOFF: <where it stands>"`; a
  hand never uses the provider's own clear, and one asked to clear or begin
  again offers the handoff or a requested restart instead; a person who has
  cleared a hand recovers it by telling it to run `gc prime`. A second
  bead assigned after the first closes is a new start, which whoever
  assigns it chooses as they would a restart.
- **`## What you do not do`**: "seeks no work and claims nothing on start"
  and "It does not run `gc hook`, nor the `gc runtime` commands that
  acknowledge a drain or request a restart" go. It says instead that a hand
  takes work only from its hook, which holds what is assigned to its alias,
  and never asks for routed work; that it never acknowledges a drain; and
  that it runs no formula and sends nothing to `human`, as now. Its
  sentences on how a hand ends stand.

Tests, re-poured with the passages. In `tests/hand.rs`:
`the_prompt_names_the_hands_duties` loses `first message`, `claims
nothing`, `seeks no work` and `does nothing`, and gains `gc hook --claim
--json`, `weforge-method-charge-record`, `gc prime`, `context cycle` and
`gc handoff "HANDOFF:`; `the_prompt_keeps_to_what_a_hand_may_do` no longer
forbids `gc hook --claim`, still forbids `drain-ack` and `gc mail send
human`, forbids `gc runtime request-restart` as a command the hand runs
(it may name a requested restart it offers), holds `never acknowledges a
drain`, keeps its store-ID and one-`Mayor` checks, and raises its bound to
`text.lines().count() < 110`, with its message saying the prompt stays
lean, since the protocol and what a hand keeps are its new duties;
`the_hand_sets_its_phase_bead_in_progress` becomes
`the_claim_sets_the_bead_in_progress` (the prompt holds no `update <bead>
--status in_progress` and holds `whoever the loop names`);
`the_rule_s_reach_for_a_hand_is_its_own_sentence` holds `a hand that works
alone records no decision` in place of `a hand charged by mail`. The tests
that split on `## Your charge` keep splitting on it. New:
`the_claim_comes_before_anything_else` (in `## Your charge`, `gc hook
--claim --json` occurs before the first of `skill`, `gc bd show`, `gc
mail`); `a_hand_with_a_person_waits_and_warns_of_the_clear` (squashed:
`where the last note left off`, `clear`, `without its instructions`,
`wait`); `an_empty_hook_drains_nothing` (squashed: `drain`, `empty`,
`claims again`); `a_spoken_charge_is_recorded_before_the_work` (squashed:
the record, `its own alias`, `before the work`). In
`tests/operator_intent.rs`, `the_hand_renders_the_rule_in_its_charge`
stands, the call still alone between blank lines in `## Your charge`.

Verify: `cargo test --test hand --test charge --test operator_intent --test links`,
and `gc prime --strict weforge-method.hand` in a scratch city made as
ADR 0031's move makes one prints no `gc: prompt template` line on standard
error.

Commit: subject `Have every hand begin with its hook and the charge's record, and keep its work across any end`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the prompt.**
- [ ] **Step 3: run the tests and the render**; expected: pass, no template line.
- [ ] **Step 4: commit.**

#### Task 1.5: the close's release of the alias's beads

**Covers:** 5

**Files:**
- Modify: `src/close/hand.rs`, `commands/close/help.md`, `tests/close_hand.rs`

**Brief:**

The spec's "Closing a hand releases its beads" (Decisions "The close's
release"; Review Focus 5). In `Plan::steps`, after the session's step and
before the worktree's, a step `beads` runs the release as the Decisions
give it, with `self.target.alias` and, for a rig's hand, the rig's name as
`resolve_target` finds it; its failure is printed as `close hand: beads:
<error>` and the later steps still run. The step reads what it needs
through the existing `call` and `call_json` helpers with `--city
<city>`. `commands/close/help.md`'s `close hand` gains a numbered step
after the session's, in its style: it names the two scopes, the two forms
of release with their leases, the metadata removed, the two lines it
prints, and the reason (upstream's close leaves a bead assigned to a closed
session's alias, and its orphan sweep keeps a bead in progress a hand
claimed, so after a deliberate close a bead would name a hand that no
longer exists); the later steps are renumbered.

Tests in `tests/close_hand.rs`, with the double answering the release's
calls. The double fails a call it has no answer for, so `whole_close` and
`whole_calls`, and each test that sets up its own answers (as
`a_second_run_finishes_what_the_first_left` does), answer the two `list`
calls; `a_merged_hand_is_closed_whole` holds them between the session's
close and the worktree, for a rig hand with none assigned. New
`the_release_waits_for_the_session` (the session's close fails: no `list`
call, the `left: beads of` line, exit 1); `a_lost_lease_is_left` (for
`release-if-current`, `skipped` on its standard output with exit 0); new
`the_close_releases_the_alias_s_beads_in_both_scopes` (one bead in
progress in the city's scope carrying both charge keys and one open bead in
the rig's: the calls are `release-if-current` for the first and the leased
`update --assignee ''` for the second, then each one's `--unset-metadata`
pair where it carries a key; the output holds `released: bead <id>` for
each, after `closed: session` and before `removed: worktree`);
`a_bead_another_holds_is_left` (the leased update exits 13: `left: bead
<id> held by another`, no metadata call for it, exit 0);
`a_failed_release_is_printed_and_the_close_goes_on` (the list fails: the
error is printed as `close hand: beads:`, the worktree and branches are
still removed, exit 1); `discard_releases_too`. A city hand's close lists
the city's scope once (`a_city_hand_s_release_reads_one_scope`).

Verify: `cargo test --test close_hand`, clippy and fmt.

Commit: subject `Release a closed hand's beads and its charge's metadata in both scopes`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: add the step and the help.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.6: the Mayor's role on hands, and the invariant's test

**Covers:** 6

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md` (`### Hands and work that stops`), `tests/fragment.rs`, `tests/pack.rs`

**Brief:**

The spec's "The Mayor charges a hand through the hook", "The charge is on
the hook before the hand starts", "Nothing is routed to the hand agent",
"A hand that Gas City closed is started again by the same three steps", "A
hand holds one bead" and the close of a bead a hand holds (the spec's "What
the operator chose", 4). `### Hands and work that stops` re-pours its first
paragraph and its first bullet; the bullets on a park and on when work
stops stand, but for the two sentences named below.

- **The first paragraph:** start a hand for work outside a pool's build by
  the three charging steps, in their order: write the charge's record on
  the bead the work belongs to, and, for a hand that works alone, the
  charge's metadata with it; assign the bead to the hand's alias with `gc
  --city <city> bd [--rig <rig>] update <bead> --assignee <alias>`; start
  the hand with `gc weforge-method hand ... --no-attach`. Then
  `{{ template "weforge-method-charge-record" . }}`. The two conditions on
  the bead, ready and carrying no route, each with its reason. A hand
  already running with an empty hook is nudged once it is given a bead,
  and is not given one while a person is working in it, since a second
  bead after a first has closed restarts it. The sentences on a session not
  started within the lease and on the handover skill stand.
- **The invariant**, a sentence of its own after that paragraph: nothing is
  ever routed to the hand agent, since no hand's claim takes routed work
  and a route to it starts sessions of the hand agent with no alias and no
  person; work reaches a hand by assignment to its alias alone.
- **The charge's record bullet** becomes the charge's metadata bullet:
  written with the record in the first step, as today's command gives it;
  it stands until the bead closes or the hand is closed, and `gc
  weforge-method close hand` now removes it with the hand's release, so the
  sentence that asks the Mayor to drop it by hand goes. "A hand a person
  works in gets no charge record" becomes that a hand a person works in
  gets the record and no metadata.
- **A hand gone**, in the bullet on when work stops: a hand reported gone
  is started again by the same three steps, its record and assignment
  still on the bead and the assignment made again as a check; the
  instruction to close it before another is started on the same bead
  stands.
- **A bead a hand holds**, one sentence beside the close: it is closed by
  the hand, or after the hand's close has released it, and never with
  `--force`, which would override a claim that may still be live; `bd`
  refuses the close otherwise.

Tests in `tests/fragment.rs`: `the_fragment_records_a_charge_before_its_mail`
becomes `the_fragment_charges_a_hand_through_its_hook` (squashed, in order:
the record's template call, `--assignee <alias>`, `gc weforge-method
hand`; and `ready`, `no route`, `nudge`); new
`nothing_is_routed_to_the_hand_agent` (squashed: `routed to the hand
agent`, `no alias`, `assignment to its alias`); new
`a_bead_a_hand_holds_is_closed_by_its_owner` (squashed: `after the hand's
close has released it`, `--force`); the old test's assertion of
`--unset-metadata weforge.charge.hand` in the role goes, since the command
does it. In `tests/pack.rs`, new
`nothing_of_the_pack_routes_work_to_the_hand_agent`: no file under
`formulas/`, `orders/`, `methodologies/superpowers/formulas/` and
`methodologies/superpowers/orders/`, and no line of `commands/*/run.sh` or
`src/**/*.rs` outside tests, names `hand` or `weforge-method.hand` as the
value of `gc.routed_to`, of a `target`, `pool` or `routes` key, or as the
target of `gc sling`; the test lists the patterns it reads, and is seen
failing on a fixture order that routes to `weforge-method.hand`.

Verify: `cargo test --test fragment --test pack --test charge --test liaison --test operator_intent`.

Commit: subject `Have the Mayor charge a hand through its hook, and hold that nothing routes to the hand agent`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the section.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.7: the handover skill

**Covers:** 7, 1

**Files:**
- Modify: `skills/handover/SKILL.md`, `tests/skills.rs`, `tests/charge.rs`

**Brief:**

The spec's "The charge's record is the interface ...", for the handover's
part, and "With the charge on the hook, the operator needs no line to
paste" (Decisions "The charge's record, stated once"; Review Focus 3).
`## Where it is written` gains a paragraph: the handover becomes the
hand's charge through the charge's record on the bead the work belongs to,
which the Mayor writes when it opens the change; where the handover is in
the strategy tool, the record's third line is `Charge: with the person`,
and otherwise the brief the mail carries is the charge, `Charge: below`;
the record says `Works: with a person` for a brainstorm. The operator opens
the hand by its name in Remote Control and speaks, and needs no line from
the Mayor to begin it.
Then the record's form, between the two marker lines of the Decisions,
copied from the fragment's body as it stands. The skill's other text
stands.

Tests: in `tests/charge.rs`, new `the_handover_skill_copies_the_record`
(the text between the markers equals the fragment's body between its
define and end lines, byte for byte after trimming each end) and
`the_prompt_and_the_role_render_the_record` (the hand's prompt and the
Mayor's fragment each hold the template call exactly once, and neither
holds the line `Charge for <alias>` of its own); in `tests/skills.rs`, new
`the_handover_needs_no_line_to_paste` (squashed: `Remote Control`,
`Charge: with the person`, `Charge: below`; and no `paste`).

Verify: `cargo test --test charge --test skills --test links`.

Commit: subject `Have a handover reach its hand through the charge's record, with no line to paste`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: write the paragraph and the copy.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.8: the documents, the ledger and the record

**Covers:** 8

**Files:**
- Create: `docs/upstream/departures.md`, the record named in the Decisions
- Modify: `README.md` (the hand's passage), `AGENTS.md` (`## Sessions`), `docs/upstream/README.md`, `docs/roadmap.md` (the hand's line), `tests/pack.rs`

**Brief:**

The spec's "The ledger of departures" and "The record of this decision"
(Decisions "The ledger", "The record", "The provider"). `README.md`'s
passage on the hand: a hand takes its work from its hook, starts fresh
through the pack's provider `hand` and `weforge-launch`, appears in Remote
Control as `<slug> · <rig>` or `<slug> · city`, and is released by `close
hand`; a city whose `claude` provider names its own command declares its
own `[providers.hand]`. `AGENTS.md`'s `## Sessions`: "claims nothing, never
drains and waits for its charge in its first message" becomes that it takes
its charge from its hook and never drains. The ledger
holds its five rows. The record, in Nygard's form, Status `Proposed`,
dated the day of the commit: its context is the spec's sections 1 and 2 in
brief, the operator's decision of 2026-11-17 and its reason; its decision
is the spec's one sentence, the hook, the note in mail, priming at every
start and fresh starts, and that a departure from upstream is kept only
with its reason in the ledger; its consequences name the launcher, the
close's release, the liaison's note and the ledger. It supersedes and
amends no record.

Tests in `tests/pack.rs`: new `the_continuity_record_and_its_ledger_stand`
(the record found by its title through `record_section`: Status begins
`Proposed `; it links `docs/upstream/departures.md`; the ledger has the four
column headings and five rows). No test of the pack asserts the README's
or `AGENTS.md`'s old words; the documents' list of programs is Task 1.2's.

Verify: `cargo test --test pack --test links --test hand`, then `nix flake
check` detached, read from its log's end, its known failure named as the
Global Constraints say.

Commit: subject `Record that a session's continuity is Gas City's, and start the ledger of departures`.

- [ ] **Step 1: write the tests**; expected: they fail.
- [ ] **Step 2: write the documents, the ledger and the record.**
- [ ] **Step 3: run the tests and the flake check**; expected: pass but the known failure.
- [ ] **Step 4: commit.**

### Part 2: weforge-method, the standing sessions

Repository weforge-method, as part 1. Built by the dispatched path: one
convoy over Tasks 2.1 to 2.3, as part 1's. Slung after part 1's pin has
moved (The order), once the Mayor has asked the liaison (Task 3.7). It
changes no program, so the pin follows its merge within ten minutes, at a
time publish sets. It changes the liaison's wake mode and skills, so its
delivery restarts both standing sessions, the liaison fresh. The part is
done when the two skills, the liaison's manifest and prompt, and the
Mayor's role on its start and on a delivery are on `main`.

**Requirements**

1. `leave-note` says how the liaison keeps its note at any pause, marked
   read as it is sent and found at a start by its id, and writes its own
   note so; `fresh-start` describes a start as a first start.
2. The liaison starts fresh, keeps its note at each natural pause by
   `leave-note`'s section, and says when the last session left it nothing.
3. The Mayor's role begins every start with the claim, reads a `context
   cycle` mail as a hand does, and asks the liaison before the act that
   brings a delivery that restarts a standing session.

#### Task 2.1: `leave-note` and `fresh-start`

**Covers:** 1

**Files:**
- Modify: `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `tests/skills.rs`

**Brief:**

The spec's "The liaison keeps its own note at each natural pause", "A
start says what it begins from" and "The operator's two commands stay"
(Decisions "The liaison's note"; Review Focus 6). `leave-note` gains a
section after its four steps, `## Keeping the note`, which the liaison
reads at every natural pause as well as at step 4: what the note holds (as
step 4 says now, moved here); the commands of the Decisions, send, mark
read at once and write the id as the one line of `$GC_DIR/.liaison-note`,
each with its reason (a note left unread is shown again at every prompt and
three keep newer mail out; a read mail leaves every listing after 60
minutes but is read by its id; an end nobody called gives no warning);
that the liaison archives no note of its own, since an archived mail
cannot be read by its id; that a start reads the line, then the note by
`gc mail read <id>`, and writes its own first note with the subject that
marks it written at a start; and that a start that finds such a note as
the newest, no line, or a line whose note is gone, tells the operator so in
its first line, with the time where it has one. The section's guard is the
skill's own. Step 3 marks handled mail read as now, and no longer has the
next start choose between notes; step 4 writes the note by `## Keeping the
note`; the sentence on a handoff's mail stands. `## When the note stands`:
its first bullet says that the note the liaison keeps at each pause is
newer than a leave-note when the conversation went on.

`fresh-start`: the new liaison starts with its whole prompt, reads the
notebook's index and then the note by its id, writes its first note and
waits; every start is a first start, this command's own included. "Place
nothing and write no note" becomes that the command itself places nothing
and writes nothing, since the liaison's note is current at each pause; the
bullet that advises the leave-note first says it is for the longer
goodbye, since the note at each pause already carries the threads.

Tests in `tests/skills.rs`: `leave_note_writes_a_mail_to_itself_and_restarts_nothing`
reads step 4 and `## Keeping the note` together and gains `gc mail
mark-read` and `.liaison-note`; new `the_note_is_kept_by_its_id`
(in `## Keeping the note`, squashed: `natural pause`, `by its id`, `gc
mail read`, `at a start`, `archive`); new
`fresh_start_reads_the_note_by_its_id` (squashed: `by its id`, `first
note`). `fresh_start_requests_a_restart_and_writes_nothing` stands, the
skill still naming no `mail send`. The rest stand.

Verify: `cargo test --test skills --test links`.

Commit: subject `Have leave-note say how the liaison keeps its note by its id, and a fresh start read it so`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the passages.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.2: the liaison's manifest and prompt

**Covers:** 2

**Files:**
- Modify: `agents/liaison/agent.toml`, `agents/liaison/prompt.template.md` (`## What you keep`, and `## Your mail` for the Mayor's ask), `tests/liaison.rs`

**Brief:**

The spec's "The liaison starts fresh", "The liaison keeps its own note at
each natural pause", "A start says what it begins from", "What a restart
costs the operator", and the operator's fifth choice for the liaison's
answer (Review Focus 6 and 7). The prompt names the skill and no path or
command of the note's, as `the_prompt_names_no_tool_host_person_or_path`
holds. `agents/liaison/agent.toml` gains `wake_mode = "fresh"`. In `##
What you keep`:

- The sentence that the conversation ends at a fresh start or a crash
  gains a host's restart and a delivery that changes the liaison's launch
  configuration, which any change to a skill it has is.
- The table's last row: what is in motion goes in your note, which you
  keep at each natural pause by `weforge-method.leave-note`'s `Keeping the
  note`, not only when the operator calls the command.
- **The note at each pause**, a new paragraph: at the end of each turn in
  which what is in motion changed (a thread with the operator opened, moved
  or closed, or something went to the Mayor or came back), you keep your
  note as that section says, so that an end nobody called costs at most
  the turn in flight.
- **The start**, re-poured: every start is a first start. Read the
  notebook's index, then your note as that section says, take up what it
  points at, write the new session's first note, and wait for the
  operator; where the last session left you nothing, or the note is gone,
  your first line says so. The `context cycle` sentence and the
  empty-notebook sentence stand.
- **The Mayor's ask**, in `## Your mail`: when the Mayor asks before a
  delivery that will restart you, answer once your own note is current,
  which it is at every natural pause; ask the operator first only when a
  conversation with them is under way; do not wait for a leave-note. The
  reason: the note is already current, and waiting on the operator would
  hold every delivery while they are away.

Tests in `tests/liaison.rs`: `the_liaison_is_city_scoped_in_its_own_directory`
holds `wake_mode = "fresh"` beside what it holds; new
`the_liaison_keeps_its_note_at_each_pause` (in `## What you keep`,
squashed: `natural pause`, `weforge-method.leave-note`, `Keeping the
note`, `turn in flight`); `a_start_reads_its_note_and_writes_its_own` (the
index occurs before the note, which occurs before `first note`; and the
phrase as written for a last session that left nothing);
`the_liaison_answers_the_mayor_once_its_note_is_current` (in `## Your
mail`: `note is current`, `under way`, `leave-note`). The test
`the_start_reads_the_index_before_the_note` is re-poured to the new start;
the others stand, `the_prompt_names_no_tool_host_person_or_path` among
them.

Verify: `cargo test --test liaison --test notebook --test pack --test links`,
and the prompt's render prints no `gc: prompt template` line, as Task 1.4's.

Commit: subject `Start the liaison fresh, keeping its note at each pause`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: edit the manifest and re-pour the passages.**
- [ ] **Step 3: run the tests and the render**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.3: the Mayor's role on its start and on a delivery

**Covers:** 3

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md` (`### The handoff`, `### The liaison`), `tests/fragment.rs`

**Brief:**

The spec's "Its start and its handoff are upstream's" and "A delivery that
restarts a standing session", with the operator's fifth choice (Review
Focus 7). `### The handoff`: "Every start is the same: read the stores,
read the note, give the briefing" gains a first step, `gc hook --claim
--json`, so that work slung to the Mayor in upstream's way is found, with
the reason; and a sentence that a mail titled `context cycle` from itself
means its context was compacted, so it runs `gc prime` and reads the
stores again. `### The liaison` gains a paragraph: a delivery that changes
a standing session's launch configuration, as any delivery that changes a
skill does, restarts it within about 30 seconds of the pin's move, and the
pin follows within ten minutes the act that makes the programs level, the
deploy of a part that changes a program or the merge of one that changes
none, which publish times. So before that act, the deploy or the part's
sling, the Mayor mails the liaison with `--notify`, says what will restart
and when, goes ahead when the liaison answers that its note is current, and
takes its own handoff at a seam before the restart, keeping its records
current while a build runs whose merge will restart it. The liaison answers
once its own note is current and asks the operator first only when a
conversation with them is under way. The rest of both sections stands.

Tests in `tests/fragment.rs`: `the_handoff_and_the_briefing_are_unchanged`
becomes `the_handoff_and_the_briefing_begin_with_the_claim` (in `### The
handoff`, `gc hook --claim --json` occurs before `read the stores`; and
`context cycle`, `gc prime`); new
`the_mayor_asks_the_liaison_before_a_delivery_that_restarts_it` (squashed:
`launch configuration`, `skill`, `sling`, `deploy`, `note is current`,
`under way`, `handoff`). The rest stand.

Verify: `cargo test --test fragment --test liaison --test operator_intent`.

Commit: subject `Have the Mayor claim its hook at every start, and ask the liaison before a delivery restarts it`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the two passages.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: weforge, the city: the proof, the deliveries and the city's files

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `native-continuity`. The
Mayor's, in the city's scope beneath the change's epic. Tasks 3.1 and 3.6
are hands', Task 3.8's files a hand's, each started by the Mayor with
`--no-attach` and charged by its three steps once part 1 has delivered
(before it, by mail as today); the deploy is the Mayor's from a
workstation; the rest are the Mayor's, with the operator through the
liaison where a session they work in restarts. Done when the change's
completion, the spec's "Completion", is recorded on the epic.

**Requirements**

1. A scratch city shows the three behaviours the spike did not run.
2. Part 1 is delivered: every running hand's bead assigned, the liaison
   asked, the programs on Babbie, the pin moved with its route audit, and
   each hand changed over at a seam.
3. weforge-commons says how a hand gets its charge as the pack now does.
4. Part 2 is delivered: the liaison asked, the pin moved with its route
   audit, the liaison and the Mayor started on it.
5. The city runs one Mayor, which starts fresh, and upstream's hooks
   unchanged, and its instructions say how a hand gets its charge.
6. The completion is recorded, and what the spec leaves to the Mayor is
   filed or done.

#### Task 3.1: the proof in a scratch city (a hand)

**Covers:** 1

After part 1's merge, a hand in weforge-method runs the three behaviours of
the spec's "What the build's tests hold beyond the spike" in a scratch city
kept apart from the live one as the spike's was (its readings' "How it
ran": its own directory under `/var/mnt/scratch/native-continuity/proof/`,
every `gc` call under `env -i` with `HOME`, `GC_HOME`, `XDG_RUNTIME_DIR`,
`TMUX_TMPDIR` and `TMPDIR` inside it, its own supervisor and tmux socket,
nothing registered with Babbie's supervisor), on the city's pins, with
part 1's merged pack and its programs built from the merge into
`/var/mnt/scratch/native-continuity/target` and first on the scratch
city's `PATH`, and the spike's stand-in for Claude. Its rigs are plain git
repositories, so `weforge-forge`, which `close hand` asks for the default
branch before any step and which reads a Radicle identity, is the pack's
test double built from the same merge (`weforge-test-double`, linked as
`weforge-forge` first on the `PATH`, in its answers mode as
`tests/support` uses it), answering `default-branch`, `branches` and
`delete-ref` for each scratch rig:

1. A hand closed with `gc weforge-method close hand`, holding a bead in
   progress and an open one with the charge's metadata, leaves both open
   and unassigned with no metadata; each, assigned again to the alias, is
   returned by the claim of a new hand of the slug.
2. A manual session holding no assigned work, whose agent's `args` alone
   change, is started again in place and not drained.
3. A named session in `always` mode whose restart for a changed launch
   configuration is held off by an attached terminal is restarted within
   about five minutes of the detach.

Beside them, as part 1 runs there: a hand charged by the three steps
claims its bead in its first turn and appears under `<slug> · <rig>`, and
`gc config show` lists no agent named `hand` but the hand's own. The hand
records each reading in `docs/superpowers/builds/native-continuity-proof/readings.md`
on a branch `native-continuity-proof` of weforge-method, pushed with `git
push -o no-sync rad refs/heads/native-continuity-proof:refs/heads/native-continuity-proof`,
stops and removes the scratch city, records that it is gone, and mails the
Mayor once with `--notify`. A behaviour that differs stops the part: the
mail names it with its evidence, and it returns to the spec before Task
3.2.

Verify: the readings on the branch hold each behaviour's reading and the
scratch city's removal; the Mayor merges the branch by the form for a
hand's branch.

#### Task 3.2: each running hand's bead, and the liaison asked (the Mayor)

**Covers:** 2

Before part 1's programs are deployed, since the pin follows them within
ten minutes and its move drains every hand that holds no assigned work, and
since the deploy of `.#metal-1` may restart Babbie, after which every
session starts in a new conversation under the old pack, whose hands wait
for a first message:
for each running hand (`gc --city ~/cities/weforge session list --json`,
template ending `weforge-method.hand`), write the charge's record on the
bead its work belongs to, in the fixed form, with `Works:` as the hand
works and `Charge:` where its charge is, and assign the bead to the hand's
alias, leaving it open; a hand whose work has no bead, or that need not
outlive the move, is closed first with `gc weforge-method close hand`, or
left to sleep where nothing is lost by it. Mail each running hand to
write its note on its bead, since a restart of the host would end its
conversation. Then mail the liaison with `--notify`: the deploy of part
1's programs will move the pin within ten minutes and restart the Mayor and
the liaison, each resuming, or, if it restarts Babbie, every session in a
new conversation; go ahead when it answers that its note is current, and
ask through it the operator's word for each hand the operator works in.
Record on the epic each hand by
its alias and slug with its bead's state (assigned, closed or left), and
the liaison's answer with its time.

Verify: `gc --city ~/cities/weforge bd list --assignee <alias>` in each
hand's scopes lists its bead for every hand recorded assigned.

#### Task 3.3: part 1's programs on Babbie (the Mayor; the deploy)

**Covers:** 2

Labelled `deploy`. Take the Mayor's own handoff at a seam first, since the
pin's move restarts the Mayor within a tick. Then deliver part 1's merge by
`docs/delivery.md`, steps 1 and 2: pentaxis93-nix-config's `weforge-method`
input to the merge, and weforge-infra's `pentaxis93-nix-config` input and
the deploy of `.#metal-1`, run from Oreb or Mani as the city's prompt
says for a deploy that restarts Babbie. The Mayor orchestrates it as a
deploy task under the operator's standing decision on deploys. Record on
the epic the merge delivered and the installed build
(`/run/current-system/sw/bin/weforge-forge --version`), and that
`weforge-launch` is on Babbie's system path.

Verify: the installed build names part 1's merge or later.

#### Task 3.4: part 1's pin and its route audit (the Mayor)

**Covers:** 2

The `pin` order moves the pin once the programs are level; part 1 changes
files under `agents/`, so the move opens a `route-audit` task, which is the
Mayor's under its standing proofs. Once the pin has moved, record on the
epic: the pin's commit; the route audit's task by its formula and pins and
that it is open; that the Mayor and the liaison were restarted on the new
pin (each one's start in `gc --city ~/cities/weforge session list --json`
later than `packs.lock`'s `fetched`); that each hand recorded assigned in
Task 3.2 was not restarted (`Skipping config-drift drain` in the
controller's log, or its start unchanged); and that a new hand started on
the pin by the three steps claimed its bead in its first turn and appears
in Remote Control under `<slug> · <rig>`, which the operator confirms
through the liaison.

Verify: `packs.lock` names part 1's merge or later for both WeForge packs;
`gc bd --city ~/cities/weforge list --label route-audit --status open`
lists the audit.

#### Task 3.5: the hands' change-over (the Mayor)

**Covers:** 2

Where the deploy restarted Babbie, each hand recorded assigned in Task 3.2
came back in a new conversation under the old pack and waits for a first
message, its conversation already lost: the Mayor resets each at once after
the pin's move. Otherwise each runs as it was launched until it changes
over. At a seam the Mayor picks with whoever works in it (the
operator through the liaison for a hand a person works in), the hand
writes its note on its bead, and the Mayor runs `gc --city
~/cities/weforge session reset <alias>`; the hand comes up fresh through
the launcher, claims its bead and goes on, or, with a person, says what it
holds and waits. Record on the epic each hand's change-over with its time,
and that it claimed its bead.

Verify: the epic holds a change-over for every hand recorded assigned.

#### Task 3.6: weforge-commons's sentence on a hand's charge (a hand)

**Covers:** 3

A hand in weforge-commons, on a branch `native-continuity`, changes
`AGENTS.md`'s "The session reads its charge from its first message." to
say that the session takes its charge from its hook, where whoever charges
it has assigned the bead with the charge's record, as the WeForge pack's
hand prompt says; nothing else of the file changes. It commits with the
subject `Say that a hand takes its charge from its hook`, pushes with `git
push -o no-sync rad refs/heads/native-continuity:refs/heads/native-continuity`,
and mails the Mayor once with `--notify`; the Mayor merges it by the form
for a hand's branch.

Verify: `git -C ~/src/weforge-commons log -1 --format=%s main` names the
subject after the merge, and `grep -c 'first message'
~/src/weforge-commons/AGENTS.md` prints `0`.

#### Task 3.7: part 2's delivery (the Mayor)

**Covers:** 4

After part 1's pin has moved (Task 3.4), and before part 2's sling, since
part 2 changes no program and the pin follows its merge within ten minutes
at a time publish sets, which the Mayor does not hold: mail the liaison
with `--notify` that the part's merge will move the pin and restart the
liaison fresh and the Mayor resuming, at a time the build sets, and sling
the part when the liaison answers that its note is current. While the
build runs the Mayor keeps its records current, since its restart follows
the merge, and takes its handoff at the seam nearest it. After the move,
record on the epic the liaison's answer with its time, and: the pin's commit; the route
audit's task, open; that the liaison started fresh on the pin, wrote its
first note marked as written at a start, and has `$GC_DIR/.liaison-note`;
and that the Mayor's start ran `gc hook --claim --json` before its
briefing (its session's log, read by peek).

Verify: `packs.lock` names part 2's merge or later; the route audit is
listed open.

#### Task 3.8: the city's files, and their delivery (a hand, then the Mayor)

**Covers:** 5

On the branch, in the city's files as they stand when the hand starts (The
order, for the Mayor's prompt):

- `city.toml`: the Mayor's patch gains `wake_mode = "fresh"`, with a
  comment that says why (every start is a first start; the warning Gas City
  prints for `always` with `fresh` is accepted, as Gas Town's own Mayor
  raises it).
- `agents/mayor/prompt.template.md`, as one Mayor: its charter line and
  comment, a short frame, the command reference the role does not give
  (the `/gc-*` skills and the `mayor-slash-note` blocks, and the warnings
  against inventing commands), the city's section, and the role. The
  scaffold's "How to work", "Working with rig beads", "Handoff" and
  "Environment" go, and the comment that says the copy is made again at
  every pin bump goes, since it no longer is. One sentence says that the
  `gc.mayor` skill describes Gas City's own planning flow, that this city
  plans by the role, and that the Mayor does not load the skill. In the
  city's section, the sentence on sending a hand its charge as its first
  message becomes the role's three charging steps, named.
- `AGENTS.md`'s Sessions section: a hand takes its charge from its hook;
  a brainstorm's hand is opened by the operator by its name in Remote
  Control, with no line to paste; the rest of the passage stands.
- `README.md`: the passage that records the two exclusions and their
  commands is removed.

The hand commits with the subject `Run one Mayor that starts fresh, and
upstream's hooks unchanged`, pushes with `git push -o no-sync rad
refs/heads/native-continuity:refs/heads/native-continuity`, and mails the
Mayor once with `--notify`. Then the Mayor mails the liaison that the city's
merge restarts the Mayor fresh, and goes ahead when the liaison answers,
as the spec's part 3 asks, though the merge restarts the liaison not at
all; it takes its handoff at a seam, merges the branch by the form for a hand's branch and pulls it into
`~/cities/weforge`. In `~/cities/weforge/.gc/settings.json`, which the
repository ignores, the two prefixes `case "$GC_TEMPLATE" in
*weforge-method.hand) exit 0;; esac; ` are removed, so that both commands
read as upstream's (`internal/hooks/config/claude.json`); each session
takes the file at its next start. Record on the epic the merge, that the
Mayor started fresh (its whole prompt on the command line, its handoff
mail at the start) with the two warning lines, and the settings file's
state.

Verify: `grep -c 'weforge-method.hand) exit 0' ~/cities/weforge/.gc/settings.json`
prints `0`; `gc --city ~/cities/weforge prime --strict mayor` prints no
`gc: prompt template` line and holds the role's charging steps once and no
`gc agent add`.

#### Task 3.9: the completion (the Mayor)

**Covers:** 6

The Mayor records on the epic, against the spec's "Completion", each
condition with its evidence: Tasks 3.1, 3.4, 3.5, 3.7 and 3.8's records;
a hand whose pane is killed started again by itself and went on from its
last note (one hand that works alone, by `gc session kill`, after Task
3.5, never a hand a person works in); a hand closed by
the pack's command leaving no bead and no metadata naming it (the
command's `released:` lines and a `list --assignee`); the pack's test of
the invariant on `main`; the ledger and the record on `main`; `nix flake
check` at the parts' publishes. The host's restart is proved at the next
deploy that needs one, and the Mayor records it then. It closes the
restart investigation with its test unrun, files the requests to upstream
in the order the alignment reaches them, and checks that the folded
findings are closed and the new ones stand in their scopes with their
stages.

Verify: the epic holds the record.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec, this plan and the spike's readings | what `gc weforge-method derive` prints for part 1 |
| 2, weforge-method | part 1 merged and its pin moved (Task 3.4); the liaison's answer (Task 3.7) | what `gc weforge-method derive` prints for part 2 |

## The beads

This planning session makes parts 1 and 2 with `gc weforge-method derive
docs/superpowers/plans/2026-11-17-native-continuity.md --part <n> --city
~/cities/weforge` in weforge-method's scope, each an epic labelled
`native-continuity` and `member:weforge-method` at the change's priority,
its tasks chained in plan order; the Mayor re-runs it at the sling, which
reuses them. In the city's scope it makes part 3 as a child of the change's
epic, labelled `native-continuity` and `member:weforge`, at P1, with its tasks as children carrying
`native-continuity`, chained in plan order, Task 3.3 also labelled
`deploy`. The build's phase bead names the three parts.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | part 1's pin moved (Task 3.4), and the liaison's answer to Task 3.7's mail |
| 3 | Task 3.1 on part 1's merge; Tasks 3.2 to 3.5 on Task 3.1; Task 3.7's record on part 2's merge; Task 3.8 on factory-definition's part 4, only as The order says which of the two carries the Mayor's prompt and wake mode |

factory-definition's part 4 waits on nothing of this change; whichever of
the two lands second carries the other's result, and the Mayor amends that
one's brief.

## The route audits the pin's moves open

Part 1's move and part 2's move each open a `route-audit` task, since each
changes files under `agents/` (the hand's prompt and manifest; the
liaison's prompt and manifest). Part 3 moves no pin. Each audit is the
Mayor's under its standing proofs, and Tasks 3.4 and 3.7 record it open.

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| A hand assigned before it starts works in its first turn with no mail; killed, it starts again and goes on | Task 3.4's new hand; Task 3.9's killed pane |
| A hand a person works in appears under its own name, says what it holds and where it left off, and waits | Tasks 3.4 and 3.5, the operator's confirmation |
| A hand closed by the pack's command leaves no bead or metadata naming it | Task 3.1, item 1; Task 3.9 |
| Nothing in the pack routes to the hand agent, and a test holds it | Task 1.6's test on `main` |
| The settings file is what Gas City generates | Task 3.8's grep |
| After a host's restart the Mayor and the liaison begin fresh, whole | the next deploy that restarts the host, recorded then (Task 3.9) |
| The liaison's note is shown in no prompt after the turn that wrote it | Task 2.1's section, Task 2.2's prompt and Task 3.7's record |
| The Mayor's prompt states one Mayor | Task 3.8's render |
| The ledger exists and the record is merged | Task 1.8 on `main` |
| The folded findings closed, the new ones standing | Task 3.9 |

## Left to the builder

- **The wording of every text,** from the spec's declarations and this
  plan's, by the documentation skill.
- **The tests' phrases,** as the briefs name them by declaration; a phrase
  follows the text as written, so long as each declaration is held.
- **The launcher's code,** within the Decisions: what it prints, logs and
  passes is fixed, and how it is written is the builder's.

## Left to the Mayor

- The sling of each part, and the amendment of whichever of this plan and
  factory-definition's lands second (The order).
- The charging steps in place of the city's sentence on a first message,
  from part 1's merge to Task 3.8.
- Every task of part 3 but the hands' writing, and the seams of the
  change-overs, with whoever works in each hand.
- Filing the requests to upstream, in the order the alignment reaches them,
  and closing the restart investigation with its test unrun.
- **A finding to file:** the pin moves within ten minutes of the programs
  being level, and nothing holds it, so the Mayor cannot hold a delivery
  that restarts a standing session until the liaison answers; for a part
  that changes no program the moment is publish's merge. This plan asks
  the liaison before the act that brings the move, the deploy or the sling (Tasks 3.2 and 3.7). A
  hold on the pin, or a step of publish that waits on it, is a change of
  its own, for the Mayor to file in weforge-method's scope.

## The review's round

One review on Opus, by a fresh reader given the spec, this plan, the
spike's readings, the plan's charge, a plan of the same form and the code,
read only. It found sixteen points, each checked against the code before it
was taken, and all were taken. The weightiest: a part 2 merged before part
1's deploy would ride on its pin's move, so part 2 now waits on part 1's
pin and the liaison is asked before its sling; the deploy may restart
Babbie, so every running hand writes its note first and is reset at once
after the move where the host restarted; the launcher answers `--version`
and joins the documents' lists in its own task, which `tests/version.rs`
and `tests/pack.rs` hold; the close's release reads `release-if-current`'s
`skipped`, lists with `-n 0` and waits for the session's close; the proof
in a scratch city has a stand-in for the forge; the hand's prompt keeps
its heading and the tests that read it are named; the note's commands live
in `leave-note`, since the liaison's prompt names no command or path; and
the Mayor's acts after a merge are part 3's, since every task of a rig
part is a bead of its convoy.
