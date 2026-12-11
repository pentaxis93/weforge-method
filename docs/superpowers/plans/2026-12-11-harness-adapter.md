# The harness contract: implementation plan

Date: 2026-12-11. Status: planned by the hand `harness-adapter` the Mayor
charged on 2026-12-11, from the approved spec, after the facts the spec leaves
to the plan were read on the host. Slug: `harness-adapter`. Home:
weforge-method, with one part in weforge-commons and two in the city's
repository.

**Spec:** `docs/superpowers/specs/2026-12-11-harness-adapter-design.md`
(weforge-method).

> **For agentic workers:** parts 1, 2, 4, 6, 7, 8 and 9 are rig parts built
> by the dispatched path (`superpowers-build-from-convoy` over one convoy
> each, slung by the Mayor) from the build inputs `gc weforge-method derive`
> makes from this plan. A task's bead carries its brief alone (`derive`
> writes no more into it), and each brief opens by sending its worker to this
> plan's Global Constraints and Decisions on `main`, which bind it. Part 5 is a weforge-method part
> worked by a hand in a scratch city, since it diagnoses, patches Gas City and
> runs live probes. Parts 3 and 10 are in the city's own repository, which
> is not a rig `derive` reaches: a hand for the city's files and the
> proofs, the Mayor for every delivery and every act after a merge. Steps use checkbox (`- [ ]`) syntax; each carries only its step's
> title, and the step's instruction follows it.

**Goal:** Claude Code, Codex and Antigravity each stand behind one adapter of
one harness contract, so that a role moves from one harness to another by one
line of a city's settings, a line a harness cannot honor is refused where it is
written, and what ran is read from the harness's own record after the run.

**Architecture:** a new library module, `src/harness/`, holds the contract's
types, one adapter per harness behind one trait, the seats and their needs, the
waivers, the check and the record of what ran; a new program,
`weforge-harness`, run as `gc weforge-method harness`, answers the contract's
eleven verbs from it, one JSON line each, as `weforge-forge` answers the forge
contract's. The capacity program, the route tool, the policy, the launcher and
the hand command call the library instead of deciding by harness themselves. A
session's mechanics stay in Gas City's provider layer; where its Antigravity
builtin falls short, two patches join the pack's Gas City series. Part 1
builds the interface and Antigravity's city half; part 4 the live probes;
part 5 proves Antigravity's session half in a scratch city; part 6 adds the
Antigravity hand; part 7 moves Claude Code and Codex fully behind their
adapters; part 8 adds the doctor check; part 9 the record of what ran and the
publish formula's check.

**Tech Stack:** Rust (edition 2024, `rust-version` 1.98) with the crate's
existing dependencies and no new one (weforge-commons ADR 0014): `clap`,
`serde`, `serde_json`, `toml`, `toml_edit`, `regex`, `libc`; the pack's test
double (`src/bin/test_double.rs`, answers mode) linked as `agy`, `claude`,
`codex` and `gc`; Gas City 1.5.1 with the pack's series (`nix/gascity-series.txt`,
and the main line's `nix/gascity-main/series.txt`), its provider options
schema and its `gc config show`; agy 1.5.20, Claude Code and Codex CLI as
pinned in `nix/tools.nix`; Nix flakes; Radicle 1.10.

## The order

The parts are slung one at a time, in their numbers' order, each after the one
before it has merged and, where it changes a program, been delivered to Babbie
(Task 10.1), since each builds on the code or the facts of the one before:

1. **Part 1, weforge-method, the interface and Antigravity's city half.**
   Nothing in a city changes until part 3 writes the city's keys: the route
   tool writes the same routes for Claude Code and Codex as before, through
   the adapters, and refuses an Antigravity worker route.
2. **Part 2, weforge-commons, the record.** One task; slung once part 1 has
   merged, so that the record describes a program that exists.
3. **Part 3, weforge, the city's keys.** A hand, after part 1's delivery: the
   table's two keys, the Claude-and-GPT allowance's entry and the
   `antigravity` provider's effort option. From here the card shows both of
   Antigravity's allowances and a print-mode review on Antigravity is run
   through `run` and shown to count (Task 3.2), inside a budget read from the
   meter.
4. **Part 4, weforge-method, `prove`.** The live probes' program, built and
   tested with stand-ins.
5. **Part 5, weforge-method, Antigravity's session half.** A hand in a scratch
   city, after part 4's delivery: why an idle Antigravity session is not woken
   and the series patch that wakes it, the series patch for declared tools,
   every item the spec marks to try, each settled by `prove`, and the
   adapter's declarations brought to what was proved. When this part is
   delivered and its probes have passed on the delivered build, the route tool
   writes a worker route on Antigravity, and a Gemini build is a regular route
   (the spec's "The parts, in order": not before).
6. **Part 6, weforge-method, the Antigravity hand.**
7. **Part 7, weforge-method, Claude Code and Codex.** The rest of their
   adapters moved, `ran` for them, the Codex hand, the hand's default harness
   and the dispatch test.
8. **Part 8, weforge-method, the check everywhere.** The doctor check.
9. **Part 9, weforge-method, the record of what ran,** and the publish
   formula's check that a part's reviews count.
10. **Part 10, weforge, the deliveries and the proof of done.** The Mayor's
    deliveries after each part, and the three proofs.

**The open Escape Wheel work comes first where work competes** (the operator's order of the city's work, its point 3). The order of the
builds is the Mayor's; this plan sets only what each part needs before it.

**Between part 5 and part 9 the Mayor reads both sides of a Gemini build's
review by hand** (the spec's "Verification follows the run"): the Antigravity
side with `gc weforge-method harness ran --harness antigravity`, a Claude Code
or Codex side from the city's `.gc/usage.jsonl` (fact 6). Part 9's check then
holds the rule at publish's first step.

**No agy run of this change starts during a crafting circle, and none on
2026-12-12 from 13:30Z until that day's circle closes** (circle-quota's
reading). Every task that runs agy for real states its budget, read from
Gemini's meter first, and stops when the meter shows it spent.

## Global Constraints

Every task's brief opens by sending its worker here; these and the
Decisions bind every dispatched task.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The contract"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact. The facts this plan established are in
  `docs/superpowers/builds/harness-adapter-plan/readings.md`, cited as "fact
  <n>", with the reduced fixtures beside it.
- **One path to a harness.** After the task that moves a place behind the
  adapters, no code outside `src/harness/` builds a harness's command line,
  reads a harness's own files or decides by which harness it is; it asks the
  library. A harness's name as data (in packaging, in a city's
  configuration, in the city move's list of kinds of file) is allowed.
- **The live city is untouched by every dispatched task.** No test, step or
  verification runs `gc`, `bd`, `agy`, `claude`, `codex` or any pack program
  against the city on Babbie or its stores, or edits its `capacity.toml`,
  `city.toml`, routes state, readings or settings, or a harness's saved
  settings on the host. Tests use the test double and temporary directories.
  Parts 3, 5 and 10 say what of the city they touch.
- **No test freezes approved text** (the operator's decision of 2026-11-19).
  No new or changed test compares prose with a stored copy or asserts a
  sentence, a phrase or a heading of a help file, the README, the roadmap, a
  record, a fragment or a prompt. A test of the machinery that carries text is
  wanted: that a help file exists for each command form a program parses, that
  an answer carries a fact as a field.
- **Today's answers do not change for an old caller.** Every verb, argument
  and field a caller uses today keeps its meaning and shape: the capacity
  card's and meter's lines, the route tool's forms and the routes it writes
  for Claude Code and Codex, the hand command's forms. A field is only added.
  The tests that ran before a task pass unchanged, except where the task names
  a test whose module moved.
- **Nothing private, no store IDs.** Every commit message, text, fixture,
  comment and mail is public: it names the change by its slug,
  `harness-adapter`, never by a store ID, names no path of the operator's
  home, holds no prompt, answer or thought from a harness's record, and holds
  nothing of the operator's own record. No credential, token or the contents of a sign-in file appear in any
  argument, fixture, log or answer. An adapter looks at a sign-in file's
  presence and reads nothing in it, with one exception kept as it is today:
  Claude Code's adapter keeps the meter's one narrow authenticated reader
  (`readers::claude_get`, moved), which reads the access token only to send
  it in that request's header and never prints, logs or returns it.
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's declarations and this plan's, and nothing beyond them.
- Tests follow `tests/capacity_meter.rs`'s and `tests/forge.rs`'s style: a
  program runs by its binary with the test double linked as each external
  program it calls, in answers mode (`STUB_FIXTURE`, answers keyed by the
  program's name and its exact arguments, popped per call, and the call log),
  `HOME` a temporary directory holding the harness's files a test needs. A new
  or changed test is seen failing before its code changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`, Proposed until a release contains it (ADR 0001), naming no
  model or version; its number is the next free one at the build (0041 at this
  plan's writing). A record another one changes gains `Amended <date> by [ADR
  NNNN](<file>): <what>.` under its Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/harness-adapter/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached and under the
  host's lock for heavy jobs (`setsid -f nohup flock
  /var/mnt/scratch/heavy-run.lock nix flake check < /dev/null >
  /var/mnt/scratch/harness-adapter/<task>-check.log 2>&1`) and read from the
  log's end; a Gas City build or test of the series runs under the same lock.
  `free -m` first, and stop below 1 GiB available. A single `cargo test`
  needs no lock.
- Each task ends with `cargo test` for its named tests, `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check` passing; a part's last
  task runs `nix flake check`, weforge-method's `Checks:` line.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **No form a harness would replace.** For Antigravity no form, route,
   provider declaration or `run` ever writes `--effort`, an effort option that
   renders a flag, or a model `agy models` does not list; a recipe is never
   started with a leaf left to the host's saved settings (Tasks 1.2, 1.6, 1.8).
2. **What ran is the record's, never the request's.** `run` and `ran` report
   only models a harness's record names; nothing copies the asked model into a
   field of what ran (Tasks 1.5, 1.6, 7.3).
3. **A gap is never silent.** Every refusal names its gap; a waived gap is
   listed in `check`'s answer; an unverified run is said to be one and why
   (Tasks 1.7, 9.1).
4. **The absent harness is quiet.** With `agy` not installed or never signed
   in, the card, the meter, the doctor and the route tool print no line and no
   warning for it unless a line names it (Tasks 1.3, 1.4, 8.1).
5. **Today's routes are byte for byte today's.** For a table with no
   Antigravity model, the route tool's `routes.toml` is what it was before
   part 1 (Task 1.8).
6. **The operator's settings and list are the operator's.** No program writes
   `settings.json` or any saved setting of a harness; only `run` and the
   record's pass remove a city run from agy's list of conversations, and only
   one whose line is final and whose id they started or recorded (Tasks 1.6,
   9.2).
7. **The pass acts on no session.** The record's pass reads, writes its own
   file and mails the Mayor; it closes, nudges or restarts nothing
   (Task 9.1).

---

## What the plan established

The spec's "Left to the plan" names questions about the harnesses and Gas
City. Those that a reading of the host could settle were settled before the
parts were planned; those that need a live session are tasks of the part that
first needs them. The record is
`docs/superpowers/builds/harness-adapter-plan/readings.md`.

| The spec's question | The answer | Where |
| --- | --- | --- |
| The interface's signatures and each verb's fields; the stand-ins | Decisions 1 to 4; the test double linked as each harness, with fixtures reduced from the host's records | Decisions |
| How the `antigravity` provider's effort option is declared to write no flag, in a city of each table shape | An options schema entry merged by key whose choices render no argument; in `city.toml` in today's shape, in the policy's fragment in the new | Decision 6 |
| The hand's templates' names | `weforge-method.hand` stays Claude Code's; `hand-antigravity` and `hand-codex` beside it | Decision 12 |
| The record's file, the route's time, the quiet period, the meter's frequency | `ran.jsonl` beside the readings; `routes-history.jsonl` beside the routes state; ten minutes; hourly, as today, with three samples for agy | Decisions 7, 8, 13 |
| Each formula's mapping to a verdict, and which steps are reviews | The steps whose run target is a role of the table's review group or kind; the code-review loop's beads give the round and the lanes | Decision 15, fact 7 |
| Where the history of a session's conversations, starts and options is read | Gas City's event log and the session bead for starts, the route history and the bead for what was asked, each harness's own record for conversations | Decision 10, facts 4, 5, 8 |
| Part 1's reading of agy's state directory for a memory | Task 1.5, from the leads of fact 9 | Task 1.5 |
| Part 2's first task and its probes | Part 5 of this plan, in a scratch city, by `prove` | Part 5 |
| Which kind of read-only Claude Code's print mode gives | `enforced`, by naming only the tools that read, confirmed by a run in Task 10.3 | Decision 5 |
| Each live probe's budget | Decision 14 | Decision 14 |

Readings that correct or sharpen the spec's facts, and the plan takes each in:

- **A recipe's steps do not name their role** (fact 3). The plan reads the
  role from the steps' order and leaves a run unverified wherever the order
  and the models disagree (Decision 9), which keeps the spec's rule that a
  call whose role the record does not tell leaves the run unverified.
- **Directory and time do not establish which session ran a conversation.**
  The spec reads a session's conversations from the key Gas City records and
  from agy's own records for the session's directory; the plan keeps both,
  with the key's history first (fact 5) and a directory match counted only
  where no other session could have made it (Decision 10).
- **The transcript counts no cache written** for Antigravity (fact 2). `ran`
  reports that kind as absent for this harness, not as zero.

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

### The program

**1. The module and the program.** `src/harness/mod.rs` holds the contract's
types and the trait; `src/harness/claude.rs`, `codex.rs` and `antigravity.rs`
one adapter each; `src/harness/contract.rs` the nineteen items and their
parts; `src/harness/needs.toml` the seats, their needs and the waivers (read
with `include_str!`); `src/harness/check.rs` the check; `src/harness/record.rs`
the record of what ran; `src/harness/prove.rs` the probes (part 4).
`src/bin/harness.rs` is the binary `weforge-harness`, added to `Cargo.toml`
beside `weforge-forge`, and `commands/harness/run.sh` (`exec weforge-harness
"$@"`) with `commands/harness/help.md` makes it `gc weforge-method harness`.
Reason: the forge contract's shape (the spec's "`weforge-harness`"), and one
module that the dispatch test can name as the only place that knows a
harness.

**2. The trait.** One adapter per harness, chosen by the name:

```rust
pub trait Adapter {
    /// Gas City's name for the harness: `claude`, `codex`, `antigravity`.
    fn name(&self) -> &'static str;
    /// The harness's program, which Gas City looks for: `claude`, `codex`, `agy`.
    fn program(&self) -> &'static str;
    fn version(&self, ctx: &Ctx) -> Result<Version, HarnessError>;
    fn login(&self, ctx: &Ctx) -> Result<Login, HarnessError>;
    fn models(&self, ctx: &Ctx) -> Result<Vec<Entry>, HarnessError>;
    fn meters(&self, ctx: &Ctx, allowance: Option<&str>) -> Result<Vec<Window>, HarnessError>;
    fn form(&self, ctx: &Ctx, ask: &Ask) -> Result<Form, HarnessError>;
    fn run(&self, ctx: &Ctx, request: &RunRequest) -> Result<RunAnswer, HarnessError>;
    fn ran(&self, ctx: &Ctx, query: &RanQuery) -> Result<Ran, HarnessError>;
    fn declares(&self) -> Declarations;
    fn channels(&self, ctx: &Ctx) -> Result<Vec<Channel>, HarnessError>;
    /// The arguments that name a session for a hand's start; part 6 and 7.
    fn hand_start(&self, name: &str, args: &[OsString]) -> Vec<OsString>;
}

pub fn open(name: &str) -> Result<Box<dyn Adapter>, HarnessError>;
pub const HARNESSES: [&str; 3] = ["claude", "codex", "antigravity"];

pub struct Ctx<'a> {
    pub env: &'a crate::capacity::Env,
    pub city: Option<&'a Path>,
    pub now: crate::clock::Utc,
}

pub enum HarnessError {
    Failed(String),
    Refused { reason: String, message: String },
    NotYet { verb: &'static str },
}
```

`check` and `prove` are not methods: they are the library's own, over every
adapter's answers. A verb an adapter does not yet give answers
`HarnessError::NotYet`, printed as `{"error": "<verb> is not yet built for
<harness>"}`, until its part. Reason: the spec's interface, with `check` and
`prove` generic so that no adapter can answer them its own way.

**3. The program's answers.** `weforge-harness <verb> --harness <name>
[--city <path>]` prints one line of JSON and exits 0 with a result, 1 with
`{"error": <message>}`, 3 with `{"refused": <reason>, "message": <message>}`,
as `src/bin/forge.rs` prints. `--city` defaults to `GC_CITY`; a verb that
needs a city and has none is an error. Every answer is an object whose fields
grow only by addition, and carries `harness` and `version` where the verb read
the harness. The verbs' fields:

| Verb | Arguments | Answer's fields |
| --- | --- | --- |
| `version` | | `harness`, `program`, `version` |
| `login` | | `state` (`signed-in`, `configured`, `signed-out`, `absent`), `verified_at` where `signed-in`, `lapses_at` where the harness tells it, `lapse_told` (true or false, the adapter's word) |
| `models` | | `models`: `name`, `display`, `family`, `allowance`, `efforts`, `effort_form` (`flag`, `name`, `setting`), `effort` where the name carries one; `recipes`: `name`, `display`, `leaves` (`planner`, `executor`, each a list of the display names the adapter knows it to permit) |
| `meters` | `[--allowance <name>]` | `windows`: `allowance`, `window` (`weekly`, `five-hour`), `remaining` (as the harness gives it), `resets_at`, `measured_at`, `samples` (each `remaining` with its `at`), `spread` |
| `form` | `--model <name> [--effort <e>] [--planner <display>] [--executor <display>] [--provider]` | `model`, `effort` as the harness takes them, `option_defaults` (what a Gas City agent's option defaults hold), `args`, `env`; with `--provider`, `provider` (the TOML of the provider's declaration) |
| `run` | `--model <name> [--effort] [--planner] [--executor] --prompt-file <path> --timeout <seconds> --read-only <enforced\|instructed> [--not-family <family>] --asked-by <alias> [--piece <bead>]` | `result` (the harness's answer text), `asked`, `ran` (as `ran` gives it), `verification` (`verified`, `not-as-asked`, `unverified`, with `why`), `conversation`, `line` (the record's key) |
| `ran` | `--session <gc session id> --since <t> --until <t>`, or `--conversation <id>`, or `--host --since <t> --until <t>` | `conversations` (each id with its first and last step's time), `models`: `name`, `effort` (where the harness's record shows one; one model run at two efforts is two entries), `family`, `allowance`, `role` where a recipe's, `tokens` (`input`, `output`, `cache_read`, `cache_written`, each absent where the harness does not count it), `calls`; `gaps` (what could not be found) |
| `declares` | | `version_checked`, `items`: `item` (`1`, `7a` and so on), `word` (`native`, `other`, `absent`), `means`, `evidence` |
| `channels` | | `channels`: `name`, `lives`, `disposition` (`kept-from`, `inherits`), `how`, `holds` where inherited |
| `check` | `[--route <rig>/<role>=<model>] [--hand <harness>] [--seat <seat>]` | `refused` (each `line`, `gap`), `waived` (each `line`, `gap`, `waiver`), `due` (harnesses due the probes) |
| `prove` | `--city <scratch> --seat <seat> --budget <points> [--item <item>]` | `items`: each `item`, `result` (`proved`, `failed`, `skipped`), `evidence`; `spent` |

Reason: the forge contract's one line and exit codes, so that a prompt or a
script reads one shape; the fields are those the spec's table names.

**4. Families and allowances.** A family is the maker: `anthropic`, `openai`,
`google`. An allowance is named after the harness's own name for the quota:
`claude` and `codex` for the two subscriptions, `gemini` and `3p` for
Antigravity's two groups (their bucket ids, fact-checked in the meter's
fixture). The Antigravity adapter's own table gives each listed model its
family and allowance by its slug's prefix (`gemini-` is Google's on `gemini`,
`claude-` Anthropic's on `3p`, `gpt-` OpenAI's on `3p`); a listed slug the
table cannot place is listed with `family` and `allowance` absent and can be
routed to by no line, which `check` names. Reason: a family compares makers
across harnesses (principle 6), and a model the adapter cannot place cannot be
counted.

**5. Read-only kinds.** Antigravity's `run` gives `instructed` (`--mode
plan`); Codex's gives `enforced` (`codex exec --sandbox read-only`). Claude
Code's form restricts the tools the run has, not only those it may use
without asking: `--tools Read,Grep,Glob` names the whole available set, and
`--strict-mcp-config` with no `--mcp-config` keeps every inherited tool server
out (`claude --help`, Claude Code as `nix/tools.nix` pins it). It is declared
`enforced` only once a live run under permissive saved settings, asked to
write a file, has left none (Task 10.3); until then Claude Code's adapter
declares it unproved and refuses `--read-only enforced`. A request for
`enforced` of Antigravity is refused. Reason: the spec's two kinds; the
review of this plan showed that allowing three tools does not make the
others unavailable, and that a kind is declared from evidence.

### Forms and the city's lines

**6. Antigravity's effort option.** Antigravity's `form --provider` gives:

```toml
[providers.antigravity]
base = "builtin:antigravity"
options_schema_merge = "by_key"
env = { AGY_CLI_FORCE_FILE_TOKEN_STORAGE = "true" }

[[providers.antigravity.options_schema]]
key = "effort"
label = "Effort"
type = "select"
choices = [
  { value = "low", label = "Low", flag_args = [] },
  { value = "medium", label = "Medium", flag_args = [] },
  { value = "high", label = "High", flag_args = [] },
  { value = "xhigh", label = "XHigh", flag_args = [] },
  { value = "max", label = "Max", flag_args = [] },
]
```

The field names are Gas City 1.5.1's `ProviderOption` and `OptionChoice`
(`internal/config/provider.go`). The entry has no `flag_template`: the
builtin's effort option is open, rendering `--effort <value>` for any value,
and an entry merged by key takes its template from the overlay alone and its
choices by value (`mergeProviderOptionByKey` in
`internal/config/resolve.go`), so the option becomes closed and each of the
builtin's three choices, overridden by value, renders no argument. Task 3.1 proves it with `gc config show` and
a start in a scratch city whose command carries no `--effort`. In a city of today's shape it is written in
`city.toml`, where WeForge's city declares the provider; in a city of the
policy's shape the policy's fragment declares the provider with it (Task 7.4).
A form for a single model writes `option_defaults = { model = "<slug>" }`
alone, with no effort. The `env` line is the spec's item 18, the sign-in:
every agy the city starts, a session among them, saves a refreshed token to
the sign-in's file, the form in which a reading left the sign-in whole. Reason: the spec's "The Antigravity adapter", item 1:
Gas City drops a whole set of overrides that names an option the provider
lacks, so the option stays declared, and renders nothing.

**7. The route's time.** The route tool appends a line to
`<dir>/routes-history.jsonl` for each route it writes into `routes.toml`, in
the same lock and before the rename: `at`, `rig` (`*` for the city), `role`,
`provider` (Gas City's name), `harness`, `model`, `effort` (as the form wrote
it, absent for Antigravity), `entry` (the table's key), `by` (`set`, `assign`,
`prove`, `default`), `reason`. A rendering that changes no role's route writes
no line. Reason: what was asked for a piece is the route in force when its
session started (the spec's "Verification follows the run"), and today's state
keeps no time for a group's route.

**8. The record's file.** `<dir>/ran.jsonl`, where `<dir>` is the capacity
table's `dir`, beside `readings.jsonl`, written under `<dir>/ran.jsonl.lock` as
the readings are. It is append-only; each line carries a `key`, and a reader
takes the last line of each key: a line is upserted by appending its newer
form (library record, 1, 3). Kinds of line: `run` (a piece's attempt, or a
print-mode run), `verdict`, `standing` (a standing session's day). Keys:
`run:<bead>:<session id>:<claimed at>`, `print:<asked at>:<random hex>`
(minted by `run` before it starts the harness and kept to the final line),
`verdict:<piece bead>`, `standing:<alias>:<date>`. A line holds `final`
(true or false) and, where a later finding changes a final line, `revised_at`.
Reason: one file, rebuilt from its sources, written once per key by
whichever writer gets there, with no position to lose (library record, 2).

### What ran

**9. A recipe's roles.** The steps of a recipe's conversation are the
planner's up to and including the step that calls `exit_plan_mode`, and the
executor's from the first model step after it; with no such call, all are the
planner's (fact 3). Each step is compared with its leaf: a step whose model is
neither leaf's is not as asked; a planner's step whose model is the executor's
leaf, or an executor's step whose model is the planner's, where the two leaves
differ, leaves the run unverified, since the record then does not tell its
role. The first model step must be the planner's leaf, or the run is not as
asked. Until the live probe of Task 5.4, which runs a recipe with non-default
leaves, has shown this reading on the installed agy, the adapter declares it
unproved and every recipe run ends unverified; Task 5.4 switches it on where
the probe passes, and the probe is due again on each agy version. Reason: the spec's
rule, read on the record agy actually keeps.

**10. A session's conversations and starts.** What was asked for a piece
is collected over the claim's span. The starts are the session's last start
at or before the claim, since a worker starts before it claims, and every
start within the span: `session.woke` events in Gas City's event log
(archives included) and the session bead's creation. A start is *fresh* where
it begins a new conversation (the session's wake mode is fresh, or the
session's key was cleared at it) and a *resume* otherwise. For each start,
what was asked is the route in force for the session's role and rig at that
time (`routes-history.jsonl`), the session bead's `template_overrides` and the
work bead's `opt_model` and `opt_effort`, from the bead's history in the store
as they stood then: a work bead is an issue, whose every version Dolt keeps
(`gc bd sql` on `dolt_history_issues`, its `metadata` column), while a
session bead is a wisp, which Dolt does not version, so the session's
`template_overrides` are read from the pack's own observation of them (below).

What ran is read from the conversations the session *owns* over the span. A conversation is owned where a key the session held names it. Gas City
writes the key on the session bead from the harness at a conversation's
first call, clears it at a fresh wake, a drain or a reset and writes it again
at the next (fact 5), and keeps no history of it, since a session bead is a
wisp, which the store does not version (`bd history` reads no metadata, and
`dolt_history_wisps` holds nothing). So the pack keeps its own: every run of
the record's pass, and every hourly meter run, appends to
`<dir>/session-keys.jsonl` each open session's current `session_key`,
`template_overrides`, `work_dir`, provider and template, read from its session
bead (`gc bd show <id> --json`), with the time, once per change. `ran` reads
the keys from there and the current one from the bead. And,
for Antigravity, where agy's `history.jsonl` puts it in the session's
directory, it began in one of this session's fresh segments, and no other
session listed over the span had that directory. A conversation found by
directory alone that another session could have made, or one in the
directory that no session's key names while it overlaps the span, is a gap,
never counted (the review of this plan: two sessions, or a person's CLI, can
share a directory). For Claude Code the transcripts under
`~/.claude/projects/` and for Codex the rollouts under `$CODEX_HOME/sessions`
are found the same way, by key first and directory second (Task 7.2). A
fresh start with no owned conversation beginning after it and before the
next start is a gap; a resume is met by its conversation continuing after
it. A gap leaves the run unverified. Reason: a claim can outlast a
conversation (the spec's "Verification follows the run"), a worker's launch
precedes its claim, and only ownership, not a shared directory, ties a call
to a piece.

**11. Tokens.** By kind: `input`, `output`, `cache_read`, `cache_written`.
Antigravity counts no cache written (fact 2), so its `cache_written` is
absent. Claude Code's counts are each completed assistant message's `usage`,
counted once by message id, with the effort its record shows; Codex's are the
differences of its cumulative `token_count` events within one rollout, with
the model and effort of the turn context in force. An effort the record shows
is compared with the effort asked; a model run at two efforts is two
entries. An agent a session started is counted
with the session, its record found as the policy's readers find it today
(`src/policy/records.rs`). Reason: the spec's "Extended", one reading that
counts a session's use and the host's alike.

### Seats, hands and the probes

**12. The hands.** `agents/hand/` stays Claude Code's hand, with provider
`hand`. Part 6 adds `agents/hand-antigravity/` with provider
`hand-antigravity` and part 7 `agents/hand-codex/` with provider `hand-codex`,
each provider named for its agent so that Gas City makes no pool worker of it
(`pack.toml`'s note on `[providers.hand]`), each `command = "weforge-launch"`,
`args = ["<program>"]` and `path_check = "<program>"`, and `base` the city's
own provider of the harness (`antigravity`, `codex`). The hand command's
`--harness <name>` chooses the template `weforge-method.hand` for `claude` and
`weforge-method.hand-<name>` for another; the alias stays
`weforge-method.<slug>`. Reason: Gas City gives a session its provider from
its template alone (the spec's "A hand").

**13. Frequencies and bounds.** One function, `record::is_final`, decides
a line's finality for every writer. A print-mode run's line is final when the
harness's process has exited and its record has been read, since nothing
writes to it after. A session's line is final ten minutes after the run ended
with no write to any of its conversations' records in that time, since a
close inside a tool call comes before the last usage is written. A record
that changes after its line is final makes the pass append a revised line,
never drop the change (library record, 4). The meter reads hourly, as the
capacity-meter order does today; Antigravity's `meters` takes three samples
per reading, two seconds apart, since agy answers from one of two snapshots
at random. `login`'s `signed-in` holds for two hours after the call that
verified it, the table's `stale_hours` in WeForge's city. Reason: the spec
leaves these to the plan.

**14. The probes' budget.** `prove` refuses to start on Antigravity without
`--budget <points>`. A point is one percentage point of the weekly window of
the allowance the probes draw on. `prove` reads that window before its first
item; `spent` is the share used now less the share used then, read after
each item. Before each item, where `spent` plus the item's reserve (half a
point; one point for a recipe) exceeds the budget, that item and every one
after are `skipped` with the arithmetic. The budget belongs to one
invocation; a task that runs several states each one's on the bead and keeps
their sum within the task's. A full set of probes for one seat on
Antigravity is budgeted at one point, a recipe probe at one. On Claude Code
and Codex the probes run only in Task 10.3, at one point of the weekly meter
each. No probe starts during a crafting circle. Reason: the spec's "The live
probes", run "inside a budget stated from the meter before they start", and
the Mayor's rule of 2026-12-08.

**15. Which steps are reviews, and the verdict.** A part's reviews are the
closed beads of its workflow (`gc.root_bead_id`) whose `gc.run_target` is a
role of the capacity table's review group, or of the `review` kind in the
policy's shape. For `superpowers-build-from-convoy` the verdict is read from
the code-review loop's beads (fact 7): the round is `gc.attempt` of the
attempt whose `code_review.verdict` is `done`; each lane's verdict is
`code_review.review_verdict` and `code_review.gap_verdict` of that attempt;
*accepted in the first round* where that attempt is 1, *accepted after n
returns* with n the attempt less one, *not accepted* where the workflow closed
with no `done`. The revision a round judged is `unavailable` for a build, since neither the
store nor the review report names it (fact 7), and the line says so rather
than borrow the proposal's later head. A hand's charge takes its verdict
from the forge contract's `reviews` of its proposal, which names the head it
judged. Any other formula yields `unavailable` until a mapping is written for
it. Reason: the spec's "Review's verdict", on the fields the store holds.

**16. Waivers on the day the check is switched on.** `needs.toml` carries, for
part 1: `claude` and `codex`, every seat, item `16`, reason "`ran` for this
harness is built in part 7; until then the Mayor reads Gas City's own record
of model calls", dated 2026-12-11; and every other item that Task 1.1's
declarations give as absent for a seat Claude Code or Codex serves in WeForge's
city today, each with its reason. No waiver is written for Antigravity. Part 7
removes the item-16 waivers. Reason: the spec's "A gap the city already lives
with is declared, not enforced".

## Parts, in order

### Part 1: weforge-method, the interface and Antigravity's city half

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 1.1 to 1.9 in that order. The part gives the pack the
program `weforge-harness` and its library: the trait and three adapters, with
`version`, `login`, `models`, `form` and `declares` for all three harnesses,
Claude Code's and Codex's being their present readings and forms moved, and
Antigravity's `meters`, `run`, `ran` and `channels`; the capacity table's two
keys; the check of a line, with the seats' needs and the waivers for what the
city's harnesses do today; and the route tool writing and checking every route
through the adapters, with families in its pairing (the spec's "The parts, in
order", part 1). It is inert in a city whose table names no Antigravity model:
the routes, the card and the meter's lines for Claude Code and Codex are what
they were. After it the route tool can express an Antigravity route and
refuses to write one for a worker, since item 4 is not yet proved; the meter
reads both of Antigravity's allowances once a city's table names them (part
3); and a print-mode review on Antigravity can be run and shown to count
through `run`.

**Requirements**

1. `weforge-harness <verb> --harness <name>`, run also as `gc weforge-method
   harness`, answers one line of JSON with the forge contract's exit codes, by
   one adapter per harness behind one trait; each adapter answers `version`
   and `declares`, the nineteen items each with its word, its means and the
   version it was checked on.
2. `models` lists each harness's models and recipes with family, allowance and
   how an effort is written; `form` builds a start only from a listed model, in
   that harness's own way, and refuses anything else with the reason; for
   Antigravity it never writes an effort flag and declares the provider's
   effort option so that it renders nothing. The doctor's model-list check
   asks `models`.
3. `login` tells four states for each harness and treats a stored credential
   as `configured`, never `signed-in`; an absent harness is `absent` and makes
   no line or warning anywhere.
4. A table's provider entry may name `harness` and `allowance`; an entry with
   neither reads as before, `reader` is still read and implies its harness,
   and keys that disagree are refused. The meter reads an Antigravity entry
   through the adapter's `meters`, each of the two groups with its weekly and
   five-hour window, in agy's fractions, with its samples and their spread.
5. Antigravity's `ran` reports, for a session, a conversation or the host over
   a span, each model that ran with its family, allowance, role in a recipe
   and tokens by kind, from agy's own records, and names what it could not
   find; `channels` gives each of agy's own channels with its disposition.
6. Antigravity's `run` runs one prompt in print mode on a model or a recipe
   with every leaf named, bounded and with its input closed, writes a pending
   line in the record of what ran before it starts, makes it final from agy's
   record, refuses a run in which a model of the family it was told to avoid
   ran, refuses `enforced` read-only, and takes the conversation out of the
   operator's list once its line is final.
7. `check` refuses each line of a city's configuration that cannot be
   honored, naming its gap, against the seats' needs and a session's own
   configuration, lists each waived gap, and names a harness due the probes.
8. The route tool writes every route through the adapters' `form`, naming
   Gas City's provider, runs `check` before it writes, keeps each route it
   writes with its time, and compares families in its pairing; for a table
   with no Antigravity model its `routes.toml` is byte for byte what it was.
9. An ADR records the two halves and `weforge-harness`, amending the capacity
   record; the commands' help, the roadmap and the harnesses skill say what
   the program does.

#### Task 1.1: the program, its trait, `version` and `declares`

**Covers:** 1

**Files:**
- Create: `src/harness/mod.rs`, `src/harness/contract.rs`, `src/harness/claude.rs`, `src/harness/codex.rs`, `src/harness/antigravity.rs`, `src/bin/harness.rs`, `commands/harness/run.sh`, `commands/harness/help.md`, `tests/harness.rs`, `tests/fixtures/harness/`
- Modify: `src/lib.rs`, `Cargo.toml`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The program's frame (the spec's "`weforge-harness`" and "The contract"; this
plan's Decisions 1 to 3). `src/harness/mod.rs` defines `Adapter`, `open`,
`HARNESSES`, `Ctx` and `HarnessError` as Decision 2 gives them, and the answer
types each verb returns, each `Serialize` with fields named as Decision 3's
table names them. `src/harness/contract.rs` names the nineteen items and their
parts as constants (`1`, `2`, `3`, `4`, `5`, `6`, `7a`, `7b`, `7c`, `8a` to
`8e`, `9` to `19`), each with a one-line description taken from the spec's
list, and `Declarations { version_checked: &'static str, items: Vec<Item> }`
with `Item { item, word: Word, means, evidence }` and `Word::{Native, Other,
Absent}`.

Each adapter gives `name`, `program`, `version` (`<program> --version` through
`crate::process::run_bounded` with a ten-second bound, parsed by
`crate::capacity::harness::version_of`, moved here and re-exported from its
old place so its callers do not change) and `declares`. Every other verb
answers `NotYet` in this task. The declarations are the spec's word on each
item, as data in each adapter:

- Antigravity, checked on `1.5.20`: the spec's "The Antigravity adapter", item
  by item; 1, 2, 3, 5, 7a, 8a, 8b native, with the series patches named as
  their means where the spec names them; 4, 6, 7b, 7c, 8c, 8d, 8e, 9 absent
  (to try, part 5); 10 to 16 and 18 `absent` until each task builds its
  verb; 17 `native` (this verb); 19 as the spec's item 19 gives it, the
  daemon's browser view, with its flag's effect on a start's prompt.
- Claude Code and Codex, checked on the versions `nix/tools.nix` pins: the
  session's half as Gas City's builtins give it (the spec's "No special case
  in either direction": Claude Code's item 4 native, Codex's `other`, "Gas
  City queues the nudge and its dispatcher types it"), 16 absent until part 7,
  and the city's half `absent` until each verb is built.

`src/bin/harness.rs` parses `<verb>` and `--harness`, `--city` (default
`GC_CITY`), opens the adapter, prints the answer as one line and exits 0, 1 or
3 as `src/bin/forge.rs` does (copy its printing, not its verbs). `check` and
`prove` parse and answer `NotYet` until Tasks 1.7 and 4.1. Add the `[[bin]]`
to `Cargo.toml`, `pub mod harness;` to `src/lib.rs`, and
`commands/harness/run.sh` (`exec weforge-harness "$@"`, mode 0755) with a
`help.md` giving every verb's form and fields in the style of
`commands/route/help.md`.

Tests, in `tests/harness.rs`, the shared cases' file, with a harness after
`tests/capacity_meter.rs`'s linking the test double as `agy`, `claude` and
`codex`: `every_harness_answers_its_version` (each of the three, from a canned
`--version` answer), `an_unknown_harness_is_an_error`,
`an_unbuilt_verb_says_so_and_names_the_harness`,
`every_adapter_declares_every_item` (each adapter's `declares` names all
nineteen items and their parts, none twice, each with a word and, where not
`absent`, a means), `a_refusal_exits_three_with_its_reason` (a unit test of
the printing), `the_help_names_every_verb` (the help file exists and the
program's parser has a form for each verb it names, by reading the clap
command, not the prose). Each case runs over `HARNESSES`, so a harness added
later is held to the same cases.

Verify: `cargo test --test harness`, clippy, fmt.

Commit: `Add weforge-harness, the harness contract's program, with each adapter's version and declarations`.

- [ ] **Step 1: write the tests**; expected: `harness` fails to build.
- [ ] **Step 2: write the module, the three adapters' frames, the program and the command.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: `models` and `form` for the three harnesses

**Covers:** 2

**Files:**
- Modify: `src/harness/claude.rs`, `src/harness/codex.rs`, `src/harness/antigravity.rs`, `src/harness/mod.rs`, `src/capacity/models.rs`, `src/capacity/readers.rs`, `tests/harness.rs`, `tests/capacity_models.rs`
- Create: `tests/fixtures/harness/agy-models.txt` (from the plan's `fixtures/agy-models.txt`; a `.out` name is ignored by the host's git)

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`models` and `form` (the spec's table of verbs, its first rule, "`form` never
emits a form the harness would replace"; Decisions 4 and 6).

Claude Code's and Codex's `models` are today's readings moved: Claude's from
the models API through `readers::claude_get`, which moves to `claude.rs` with
the token's reading (it stays the sole reader of Claude's token) and is
re-exported for the meter until Task 7.1, and Codex's from `models_cache.json`
(`capacity::models::codex_models` and its helpers). Each entry gets `family`
(`anthropic`, `openai`), `allowance` (`claude`, `codex`), `efforts` (`low`,
`medium`, `high`, `xhigh`, `max`, as the launcher accepts them today) and
`effort_form` `flag`. `capacity::models::run`, the doctor's `models-current`
check, asks the adapters' `models` and keeps its output and exit status as
they are; `tests/capacity_models.rs` passes unchanged.

Antigravity's `models` runs `agy models` with its input closed and a thirty-second bound and reads
each `slug<TAB>display` line of its standard output (fact 1; the line
`Fetching available models...` goes to standard error, and a line without a
tab is skipped), and places each by Decision 4: a single model's `effort` is the
name's last word where it is one of `low`, `medium`, `high`, `xhigh`, and its
`efforts` is that one effort with `effort_form` `name`; an orchestrator slug
(`gemini-pro-orchestrator*`) is a recipe, with the leaves the adapter's own
table names for it (for Orchestrator (Neon), the skill's table: planners
Gemini 4 Neon, Gemini 4 Carbon, Claude Opus 5.5; executors Gemini 4 Hydrogen,
Gemini 4 Neon, Claude Sonnet 5.5; each with its efforts, as display names).
A recipe the table does not know is listed with no leaves.

`form` takes `Ask { model, effort: Option, planner: Option, executor: Option,
provider: bool }`. It first asks `models`; a model not listed is refused
`unknown-model`, an effort the model does not take `unknown-effort`. Claude
Code's form is `option_defaults = { model, effort }` and the args `--model
<m> --effort <e>`, as `launch::with_policy` writes them today; Codex's is
`option_defaults = { model, effort }` and `--model <m> -c
model_reasoning_effort=<e>`; both move here from `launch.rs` and the route
tool's rendering, which call the form from Task 1.8 and Task 7.4 on. For
Antigravity: a single model is `option_defaults = { model = "<slug>" }` and
args `--model <slug>`, never `--effort`; an effort given that differs from the
name's is refused `effort-in-name`, one equal to it is accepted and written
nowhere; a recipe needs `--planner` and `--executor`, each a display name its
leaves list with an effort, else refused `unnamed-leaf` or `unknown-leaf`, and
its args are `--model <slug> --settings
{"orchestrator":{"planner":"<p>","executor":"<e>"}}` (the skill's form); a
recipe asked with `--provider` is refused `recipe-session` (a session's model
is a single model under this change). `--provider` adds the provider's
declaration: for Antigravity Decision 6's TOML, for Claude Code and Codex
`base = "builtin:<name>"`. Read Gas City 1.5.1's `ProviderOption` and
`OptionChoice` before writing Antigravity's (`/var/mnt/scratch/gascity-src/gascity/internal/config/provider.go`
on Babbie); Decision 6's names are theirs.

Tests in `tests/harness.rs`, shared over the three: `models_lists_each_with_family_and_allowance`,
`form_refuses_a_model_not_listed`, `form_refuses_an_effort_the_model_does_not_take`;
for Antigravity: `agy_models_are_read_from_the_free_listing` (the fixture; the
call log holds `agy models` and nothing that starts a conversation),
`an_effort_in_the_name_is_never_written_as_a_flag` (over every listed single
model and every effort: no `--effort` in any form's args, and a differing
effort refused), `a_recipe_needs_both_leaves_named`, `a_recipe_is_not_a_session`,
`a_model_the_table_cannot_place_has_no_family`, `the_provider_declaration_renders_no_effort`
(parse the TOML: the effort option has no `flag_template` and every choice's
`flag_args` is empty, and the builtin's three choices are among its values).

Verify: `cargo test --test harness --test capacity_models --test launch`,
clippy, fmt.

Commit: `Give each harness's adapter its models and the one form that starts exactly a listed model`.

- [ ] **Step 1: write the tests and copy the fixture**; expected: fail.
- [ ] **Step 2: move the two readings, write Antigravity's listing and the three forms.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: `login` for the three harnesses

**Covers:** 3

**Files:**
- Modify: `src/harness/claude.rs`, `src/harness/codex.rs`, `src/harness/antigravity.rs`, `tests/harness.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`login`'s four states (the spec's "`login` tells four states"; Decision 13's
two hours). Each adapter first looks for its program on `PATH` and for its
stored sign-in's presence: no program, or no sign-in ever stored, is `absent`.
A stored sign-in is `configured` until a call that generates nothing shows it
working:

- Claude Code: the usage call the meter makes today (`readers::claude_get` on
  the OAuth usage endpoint, the one narrow reader the Global Constraints keep);
  200 is `signed-in` at now, 401 `signed-out`, anything else, an unreadable
  credentials file among them, `configured`.
- Codex: Codex has no call that generates nothing, which the spec's
  `signed-in` asks for. The adapter reads the newest completed model call in
  its session files (as `readers::codex` finds them): one within two hours is
  `signed-in` at its time, else `configured`; `codex login status` saying it is
  not logged in is `signed-out`. This departs from the spec's definition, and
  the plan says so (Answered from the spec's silence): a sign-in revoked after
  such a call reads `signed-in` for up to two hours. Without it no Codex route
  could ever be written. The adapter declares item 11 `other`, naming this
  means.
- Antigravity: the reading of the meter (`agy --output-format json --log-file
  /dev/null -p /usage` with `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true` and the
  meter's bound), whose `SUCCESS` is `signed-in` and whose authentication
  error is `signed-out`; a run that times out is `configured`. Where `--city`
  names a city whose readings hold a successful Antigravity reading within two
  hours, that reading's time is `verified_at` and no call is made.

`lapses_at` is given only where the harness tells it (none of the three tells
it plainly; each declares item 11's lapse `absent`). The sign-in files are
looked at for presence alone, never read, as the meter's readers do.

Tests: shared `login_is_absent_without_the_program_or_a_stored_sign_in`,
`a_stored_sign_in_alone_is_configured`, `no_answer_or_call_carries_a_sign_in_s_contents`
(a made-up token in each sign-in file appears in no answer, no argument of the
call log and no line written; for Antigravity and Codex the file is mode 000
and the answers are unchanged); per harness, the
call that verifies and the answer for each of its outcomes, from canned
answers (`claude` through a stand-in for `curl` as `tests/capacity_meter.rs`
does, `agy` from `tests/fixtures/capacity/agy-usage.json` and its error form).

Verify: `cargo test --test harness --test capacity_meter`, clippy, fmt.

Commit: `Tell each harness's sign-in in four states, a stored credential never counting as a working one`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the three `login`s.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.4: Antigravity's `meters`, and the table's two keys

**Covers:** 4

**Files:**
- Modify: `src/harness/antigravity.rs`, `src/capacity/table.rs`, `src/capacity/readers.rs`, `src/capacity/readings.rs`, `src/capacity/meter.rs`, `tests/capacity_meter.rs`, `tests/capacity_table.rs`, `tests/harness.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The meter of each allowance (the spec's item 13 for Antigravity and "The
capacity table's two keys"; Decision 13).

Antigravity's `meters` makes the reading `readers::gemini` makes today (moved
into `antigravity.rs`; `readers::read`'s `agy-usage` arm calls it) three times,
two seconds apart, and answers, for each group (`gemini`, `3p`) or the one
`--allowance` names, its `weekly` and `five-hour` windows: `remaining` as agy's
`remaining_fraction`, unrounded; `resets_at`; `measured_at`; each sample with
its time; and `spread`, the largest less the smallest remaining. A five-hour
window agy shows disabled or cannot be read is left out, as today. The test
bound `WEFORGE_CAPACITY_AGY_TIMEOUT_MS` keeps working.

`table::Provider` becomes `{ reader: Option<String>, harness: Option<String>,
allowance: Option<String> }`. An entry with `reader` alone reads as today;
`reader` implies its harness (`claude-oauth-usage` → `claude`,
`codex-session-files` → `codex`, `agy-usage` → `antigravity`, `none` → no
meter); an entry with neither `reader` nor `harness` is refused, as an unknown
reader is today; `harness` names one of `HARNESSES`, and `allowance` one of
that harness's allowances (`claude`; `codex`; `gemini` or `3p`); an entry with
`harness` and no `allowance` takes the harness's first; `reader` and `harness`
that disagree are refused `entry <name>: reader <r> is <h1>'s and harness is
<h2>`. Add `table.harness_of(entry) -> Option<&str>` and
`table.allowance_of(entry) -> Option<&str>`.

The meter (`capacity/meter.rs`) reads each entry whose harness is
`antigravity` through the adapter's `meters` for its allowance, and records,
as today, a reading named for the entry (its weekly window) and
`<entry>:Five-hour` (its five-hour window), with `percent` as today's rounded
share used, so the card is unchanged, and, added to each reading line,
`remaining_fraction`, `samples` and `spread`. An entry on Claude Code or Codex
reads through its `reader` exactly as today until Task 7.1.

Tests in `tests/capacity_table.rs`: `an_entry_with_reader_alone_reads_as_before`,
`harness_and_allowance_are_read`, `reader_and_harness_that_disagree_are_refused`,
`an_unknown_harness_or_allowance_is_refused`. In `tests/capacity_meter.rs`:
the existing agy cases pass, plus `both_antigravity_allowances_are_read`
(entries `gemini` and `antigravity-3p` with `harness = "antigravity"`, each
with its two meter lines from one fixture holding both groups),
`each_sample_and_the_spread_are_recorded` (three canned answers differing by
half a point), `the_share_is_not_rounded_in_the_new_fields`. In
`tests/harness.rs`: `meters_answers_each_window_with_its_samples`.

Verify: `cargo test --test capacity_meter --test capacity_table --test
capacity_card --test harness`, clippy, fmt.

Commit: `Read both of Antigravity's allowances through its adapter, and let a table name an entry's harness and allowance`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: move the reading into the adapter, add the samples, the keys and the meter's dispatch.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.5: Antigravity's `ran` and `channels`

**Covers:** 5

**Files:**
- Modify: `src/harness/antigravity.rs`, `src/harness/mod.rs`, `tests/harness.rs`
- Create: `tests/fixtures/harness/agy/` (from the plan's `fixtures/agy-transcript-*.jsonl` and `fixtures/agy-history-shapes.jsonl`)

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

What ran, from agy's own record (the spec's item 16 and "What ran is reported
from the harness's own record"; Decisions 9, 10 and 11; facts 2 to 5, 9).

`ran` takes a `RanQuery` of three forms. `--conversation <id>`: read
`~/.gemini/antigravity-cli/brain/<id>/.system_generated/logs/transcript_full.jsonl`
and count each step with a `model` once: its model, family and allowance (by
Decision 4), its role where the conversation is a recipe's (Decision 9), and
its `input`, `output` and `cache_read` tokens, `cache_written` absent.
`--session <gc session id> --since --until`: read the session bead's
metadata (`gc bd show <id> --json`: `work_dir`, `provider`, `template`,
`session_key`; the listing the supervisor serves omits some of these, so it is
not the source), the keys the session held from `<dir>/session-keys.jsonl`
where the city's table names a `dir` (Decision 10), and the other sessions
listed over the span with their directories (`gc session list --state all
--json`, for their ids, then each one's bead); reduce every fixture from a
real answer, never write one by hand; the conversations are those the session owns
by Decision 10, each read as above, its steps within the span, and every
other conversation of `history.jsonl` in the directory over the span is
named in `gaps`. `--host
--since --until`: every conversation of `history.jsonl` with a line in the
span, and every `brain/` directory whose transcript has a step in the span,
counted once. A conversation named and not found, or a transcript that cannot
be parsed, is a `gap` with its id and what is missing; `ran` names gaps and
never fills them. Whether a session is an Antigravity one is its `provider`'s builtin, read
from its bead's `provider` and the provider's `base` in `gc config show`; another is an error naming its harness.

`channels` gives the spec's item 18 for agy, each with its disposition and
how: the sign-in (`inherits`; every agy the adapter starts carries
`AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true`), the saved default model and an
orchestrator's saved leaves (`kept-from`: every form names them), the global
configuration directory (`~/.gemini/antigravity-cli/`'s `mcp/`, `builtin/`,
`settings.json`; `inherits` until part 5's probe says otherwise, with `holds`
listing the names of the tool servers and skills found there, never their
contents), the daemon (`kept-from`: a city session is its own agy), the
operator's conversation history (`inherits`, taken out by `run` and the
record's pass, Decision 8 and Task 1.6), and a memory across conversations.
For that last, read the state directory as fact 9 leads: establish from agy's
own documentation as installed (`agy --help`, the built-in `conversations`
and `antigravity-guide` skills' text under `builtin/`) and from the files'
names and times, without opening their contents, whether `implicit/` holds a
memory carried into new conversations; record the answer and how it was
established in `skills/harnesses/agy.md`, and declare the channel `inherits`
with its means, or name it absent.

Tests, from the fixtures in a temporary `HOME`: `a_single_model_conversation_reports_its_model_and_tokens`
(the single fixture's sums, by kind; `cache_written` absent),
`a_recipe_attributes_each_step_by_its_order` (the recipe fixture: planner
`gemini-4-neon-high`, executor `gemini-4-hydrogen-high`),
`a_step_out_of_its_role_leaves_the_recipe_unverified` (the fixture edited so a
step before `exit_plan_mode` names the executor's model),
`a_session_s_conversations_are_those_it_owns` (two keys in `session-keys.jsonl`, one conversation outside the span, one
for another directory),
`a_directory_shared_with_another_session_is_a_gap_not_a_count` (two sessions
listed with one directory over overlapping spans),
`a_resume_is_met_by_its_conversation_continuing`,
`one_model_at_two_efforts_is_two_entries`, `a_missing_transcript_is_a_gap`, `the_host_reading_counts_each_conversation_once`,
`ran_reports_no_model_it_did_not_read` (no field of the answer holds a model
absent from the fixture), and `channels_names_every_channel_without_reading_a_secret`.

Verify: `cargo test --test harness`, clippy, fmt.

Commit: `Report what ran in Antigravity from agy's own record, and declare its channels`.

- [ ] **Step 1: copy the fixtures and write the tests**; expected: fail.
- [ ] **Step 2: write `ran`, its three queries and the recipe's reading, and `channels`.**
- [ ] **Step 3: establish the memory channel and record it in the agy file.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 1.6: Antigravity's `run`, and the record's file

**Covers:** 6

**Files:**
- Create: `src/harness/record.rs`
- Modify: `src/harness/antigravity.rs`, `src/harness/mod.rs`, `tests/harness.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

A print-mode run that is shown to count (the spec's "`run` is how a review by
another family is run and shown to count", item 15 and "The record of what
ran"; Decisions 5, 8 and 9).

`src/harness/record.rs` owns `ran.jsonl` (Decision 8): `append(dir, line)`
under the lock, `latest(dir) -> BTreeMap<key, Value>` taking the last line of
each key, and the `run` line's fields as the spec lists them (the piece, the
session, harness and version, what was asked, what ran with tokens by kind,
`verification` with `why`, how it ended, `final`). Part 9 adds the other kinds
and the pass; this task writes only `print:` lines. The record's directory is
the capacity table's `dir` of `--city`'s table; `run` without a city is
refused `no-record`, since a run that leaves no record cannot be shown to
count.

`run` (Antigravity): read the prompt from `--prompt-file`; check the form with
`form` (a recipe's leaves named); mint the key; append a pending line (`final: false`, `asked`, `asked_by`,
`piece`, `asked_at`, `pid`, and `prompt_sha256`, the prompt's hash, which
ties the line to its conversation durably: the pass of Task 9.1 finds a
pending print run's conversation, where `run` died before its end, as the
transcript begun in the run's window whose first user step hashes the same,
reading that step only to hash it; where more than one transcript in the
window hashes the same, as two runs of one prompt at once, none is taken and
the line ends unverified); run `agy --mode plan
--output-format json --print-timeout <seconds>s <form args> -p <prompt>` with
stdin from `/dev/null`, `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true`, its working
directory the caller's, bounded by the timeout and thirty seconds more; read
`conversation_id` and `response` from its answer; read `ran --conversation`;
compare with what was asked (Decision 9 for a recipe; a single model's every
step its slug); append the line, final by `record::is_final` (Decision 13)
since agy has exited. The answer gives `result` only where
the run is `verified` and no model of `--not-family`'s family ran; a model of
that family ends as a refusal `same-family` naming the models, a differing
model as `not-as-asked` naming both, an unread record as `unverified`, each
with the final line written. `--read-only enforced` is refused before the run.
Once the final line is written, `run` takes the conversation out of the
operator's list with `agy conversations clean --yes <id>`, after the same
command with `--dry-run` has listed exactly that id, and leaves the run's
files where they are (the operator's decision of 2026-12-11; the skill's
"Conversations"); where either command fails, the line says so in
`list_removed: false` and the run's answer is unchanged.

Tests, with `agy` as the test double: `a_run_writes_a_pending_line_before_it_starts`
(the record's lines at the moment the double is called, read by the double's
answer hook or by the call order in the log), `a_verified_run_answers_its_result`,
`a_run_of_the_family_to_avoid_is_refused_and_recorded`, `a_run_that_ran_another_model_is_not_as_asked`,
`a_recipe_run_is_compared_leaf_by_leaf`, `an_unreadable_record_leaves_the_run_unverified`,
`enforced_read_only_is_refused_for_antigravity`, `no_run_without_a_record`,
`the_conversation_is_taken_out_of_the_list_only_after_its_line_is_final` (call
order: final line, `--dry-run`, then the clean, with exactly the run's id),
`no_run_ever_passes_effort` (no `--effort` in any call),
`the_pending_line_carries_what_finds_its_conversation_later`.

Verify: `cargo test --test harness`, clippy, fmt.

Commit: `Run a print-mode review in Antigravity that counts only where agy's record shows it`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the record's file and `run`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.7: the check, the seats' needs and the waivers

**Covers:** 7

**Files:**
- Create: `src/harness/check.rs`, `src/harness/needs.toml`, `tests/harness_check.rs`
- Modify: `src/harness/mod.rs`, `src/bin/harness.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`check` (the spec's "What a seat needs, and the check"; Decisions 12 and 16).

`needs.toml` holds the four seats and their needs as the spec's table gives
them (worker: 1, 2, 3, 4, 5, 8a, 8b, 8c, 8d, 16; hand: those and 7a; standing:
1 to 6, 7a, 7c, 8a to 8d, 16; run: 15, 16), the additions a session's own
configuration makes (a declared tool server: 6; the context advisory on: 7c;
`wake_mode = "resume"` or a formula step kept in its predecessor's
conversation (`gc.continuation_group`): 7a; a table with `[policy]`: 9), and
`[[waiver]]` entries `{ harness, seat, item, reason, since }` as Decision 16
gives them. Before writing the waivers, run `check`'s logic in a test over a
configuration shaped as WeForge's city's (the `city.toml` providers, the
Mayor's and liaison's agents on Claude Code, the routes' agents on Claude Code
and Codex, the hands): every refusal it gives is a gap the city lives with
today, and each gets its waiver with its reason; the city's files themselves
are not read by the test.

`check::run(ctx, request) -> Answer` reads the city's resolved configuration
(`gc config show` through `ctx`, as TOML: its JSON form drops a provider's
`options_schema`, `flag_template` and `flag_args`, which Gas City tags
`json:"-"`, and the check needs them; reduce the fixtures from a real
`gc config show` of a scratch city) and its capacity table,
and for each agent and provider, or only the line `--route`, `--hand` or
`--seat` names, gives the seat (an agent of a provider named `hand*` is a
hand; the Mayor's and the liaison's are standing; any other agent a worker),
the harness (its provider's builtin), and refuses, naming the gap:

- a need its harness's `declares` gives `absent`, unless waived (then listed
  in `waived` with its waiver);
- a harness whose `login` is not `signed-in`;
- a model the harness does not list, or an effort it does not take (by
  `form`);
- an argument, option or environment setting another harness's adapter owns
  (each adapter lists its own flags and variables: Claude Code's
  `--remote-control`, `--name`, `--settings`, `CLAUDE_CODE_*`; Codex's `-c`,
  `CODEX_HOME`; agy's `--settings`, `--mode`, `AGY_CLI_*`), on a line of
  another harness;
- an Antigravity provider or agent whose arguments name `--settings` (the
  spec's item 1: the trust flag is then left out);
- a provider whose declaration would let Gas City write a form `form` refuses
  (for Antigravity: an effort option that is open or has a choice that renders
an argument, read from the declared provider merged by key over what the
adapter knows of the builtin, whose effort option is open);
- an agent with a `start_command` of its own, which stands outside the
  contract.

A harness `absent` to `login` that no line names is not mentioned. A harness
whose installed `version` differs from its `declares`' `version_checked` is
listed in `due` and refused nothing for it.

Tests in `tests/harness_check.rs`, each from a canned `gc config show`, a
table and canned harness answers: one per refusal above, `a_waived_gap_is_listed_not_refused`,
`a_waiver_never_covers_antigravity`, `a_route_line_is_checked_for_its_seat_and_its_agents_own_needs`
(an agent with `mcp` declared needs 6), `an_absent_harness_no_line_names_is_silent`,
`a_new_version_is_due_the_probes_and_refuses_nothing`, `the_worker_seat_on_antigravity_is_refused_for_item_4`,
`a_configuration_shaped_as_today_s_city_passes_with_its_waivers`.

Verify: `cargo test --test harness_check --test harness`, clippy, fmt.

Commit: `Check every line of a city's configuration against what its harness can give, waiving only what the city lives with today`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the needs, the waivers and the check.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.8: the route tool through the adapters

**Covers:** 8

**Files:**
- Modify: `src/capacity/routes.rs`, `src/capacity/assign.rs`, `src/capacity/table.rs`, `src/capacity/harness.rs`, `tests/capacity_route.rs`, `tests/capacity_assign.rs`
- Modify: `commands/route/help.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The lines that move a role (the spec's "A build's roles" and "Another
family"; Decisions 6 and 7).

`routes::render` writes each entry's provider as Gas City's name, the entry's
harness (`table.harness_of`), and its `option_defaults` from the adapter's
`form` for the model and the group's effort for that entry, or none where the
group gives none and the harness writes its effort in the name. An
Antigravity entry needs no key in a group's `effort`; a key there that differs
from the model's name is refused at the table's load, naming the group and
the entry. `capacity::harness::command` asks the adapter's `program` for an
entry's harness, so an Antigravity entry's harness version is `agy --version`.
For a table with no Antigravity model the rendering is unchanged byte for
byte; the existing tests hold it.

Before `set`, `prove` and `assign` write, they run the check (Task 1.7) for
each route the write would put in force, for the worker seat and each of the
route's agents' own needs, through the library (not a child process); a
refusal changes nothing and answers the check's gap, exit as a refusal is
today. Every route written appends its line to `routes-history.jsonl`
(Decision 7) in the same lock, before the rename; the first write of a city
with no history appends a line for every role in force, `by = "default"`.

Families: `route assign`'s choice and any pairing the tool checks compare the
models' families from `models`, where today they compare providers: a pair of
an implementing and a reviewing model whose families overlap is refused, and
`choose` never offers one. In the policy's shape, an assignment to an entry
whose harness is `antigravity` is refused `the policy's fragment declares no
antigravity provider until the harness contract's part 7`, since the
fragment's per-harness sections move in Task 7.4.

Tests in `tests/capacity_route.rs`: `the_routes_of_a_table_without_antigravity_are_unchanged`
(today's fixtures' outputs compared byte for byte),
`an_antigravity_route_names_the_provider_gas_city_knows` (provider
`antigravity`, model the slug, no effort),
`a_worker_route_to_antigravity_is_refused_for_its_gap` (item 4 absent),
`a_refused_route_changes_nothing` (state, fragment, history and the call log
hold no write or reload), `every_route_written_is_kept_with_its_time`,
`an_effort_in_a_group_that_differs_from_the_name_is_refused`,
`the_harness_version_of_an_antigravity_entry_is_agy_s`. In
`tests/capacity_assign.rs`: `a_pair_of_one_family_is_refused_whatever_the_entries_are_called`
(entries `gemini` and `antigravity-3p` with Neon and Neon refused; Neon and
`claude-opus-5-5-high` passes), and the existing third-provider cases pass.

Verify: `cargo test --test capacity_route --test capacity_assign --test
capacity_card --test capacity_table`, clippy, fmt.

Commit: `Write and check every route through the harness adapters, keeping each with its time and pairing by family`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: render through `form`, check before writing, keep the history, compare families.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.9: the record, the help and the skill

**Covers:** 9

**Files:**
- Create: `docs/adr/<next>-the-harness-contract-has-two-halves-and-the-pack-s-half-is-one-program-with-an-adapter-per-harness.md`
- Create: `docs/upstream/gascity-antigravity-effort.md`
- Modify: `docs/adr/0026-*.md` (an amendment line), `docs/upstream/README.md`, `docs/roadmap.md`, `README.md`, `skills/harnesses/SKILL.md`, `skills/harnesses/agy.md`, `commands/route/help.md`, `commands/capacity/help.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The pack's record of the decision (the spec's "The records", "The pack"), in
the series' form: the contract's two halves, the session's in Gas City's
provider layer and the city's in `weforge-harness` with one adapter per
harness; the eleven verbs; the refusal at a line's check; verification after
the run; the three words harness, allowance and family. It amends ADR 0026, in
which a reader belongs to a provider: an entry now names its harness and
allowance, and the reader is the adapter's. The roadmap and the README gain
the program among the pack's capabilities. The harnesses skill says that a
print-mode review is run through `gc weforge-method harness run`, which
counts it only where the record shows it; its agy file gains the forms the
adapter uses and the memory channel's answer from Task 1.5. The route and
capacity help name the two keys, the refusal of a route the check refuses,
and the route history. `docs/upstream/gascity-antigravity-effort.md` prepares
the upstream report, not filed (the spec's "Upstream Gas City"): the builtin
`antigravity` provider writes `--effort` beside a model whose name carries
its effort, and a set of overrides with one option the provider lacks is
dropped whole, starting the session on the harness's default model; with
what the pack does meanwhile (Decision 6), and its entry in
`docs/upstream/README.md`'s list.

No test asserts the prose; `tests/links.rs`, `tests/skills.rs` and
`tests/pack.rs` pass.

Verify: `cargo test --test links --test skills --test pack`, clippy, fmt;
then `nix flake check` (detached and locked, Global Constraints), which
passes.

Commit: `Record the harness contract's two halves and its program`.

- [ ] **Step 1: write the record and its amendment line.**
- [ ] **Step 2: write the roadmap, README, skill and help passages.**
- [ ] **Step 3: run the tests and the flake check**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: weforge-commons, the harness contract's record

Repository weforge-commons, rig `weforge-commons`. Built by the dispatched
path, one convoy over Task 2.1, slung once part 1 has merged. The decision
binds the pack, a city, the packaging of the harnesses and weforge-internal,
so it is recorded where the forge contract's is (the spec's "The records",
"weforge-commons").

**Requirements**

1. A record in weforge-commons' series says that a session runs on the
   harness its city names and that the factory reaches each harness through
   the harness contract, counting the contract's items and the program's
   verbs as the forge contract's record counts its verbs.

#### Task 2.1: the record

**Covers:** 1

**Files:**
- Create: `docs/adr/<next>-a-session-runs-on-the-harness-its-city-names-and-the-factory-reaches-each-harness-through-the-harness-contract.md`
- Modify: `docs/adr/README.md` or the series' index, where the series keeps one

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Write the record in the series' form, beside ADR 0020 (the forge contract)
and after ADR 0040 (a piece of work is reviewed by a model of another family),
which it cites: the three words (harness, allowance, family), the nineteen
items in their two halves, the eleven verbs of `weforge-harness`, the refusal
at a line's check, verification after the run with a review counting only
where the run's own record shows the model that ran, and a harness not being
one vendor (principle 6). It names weforge-method's ADR from Task 1.9 as the
pack's half. It names no model and no harness version. Its number is the next
free one in `docs/adr/` (0041 at this plan's writing).

Verify: `cargo test`, weforge-commons' `Checks:` line, passes.

Commit: `Record that the factory reaches each harness through the harness contract`.

- [ ] **Step 1: write the record.**
- [ ] **Step 2: run the checks**; expected: pass.
- [ ] **Step 3: commit.**

### Part 3: weforge, the city's keys and Antigravity's effort option

Repository weforge, the city's own, which is its headquarters and not a rig
`derive` can reach (its store answers `rig "weforge" not found`): this part is
not derived, and is worked by a hand charged by the Mayor, after part 1 is
delivered to Babbie (Task 10.1), since it edits the
live city's files and proves what they do. It gives WeForge's city the
table's two keys, the entry for Antigravity's Claude-and-GPT allowance, and
the `antigravity` provider's effort option that writes no flag; and it runs
the first print-mode review on Antigravity through `run`, shown to count (the
spec's "The lines that move a role" and part 1's "After it"). No class gains
an Antigravity model here: which model a class holds for an Antigravity entry
is the Mayor's (the spec's "Left to the Mayor").

**Requirements**

1. The city's `capacity.toml` names `harness` and `allowance` for its `gemini`
   entry, keeping the entry's name so its readings carry on, and has a second
   entry for the Claude-and-GPT allowance with its own five-hour meter; its
   `city.toml` declares the `antigravity` provider with the effort option the
   adapter gives; the card shows both allowances and `check` passes with only
   its waivers.
2. A print-mode review on Antigravity is run through `gc weforge-method
   harness run` and shown to count from the record of what ran, inside a
   budget read from the meter.

#### Task 3.1: the keys, the second allowance and the effort option (a hand)

**Covers:** 1

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

In the city's repository, on a branch of the change: in `capacity.toml`, the
`gemini` entry gains `harness = "antigravity"` and `allowance = "gemini"`
(its `reader` stays, and agrees); a new entry `[providers.antigravity-3p]`
with `harness = "antigravity"` and `allowance = "3p"`, and `[meters."antigravity-3p:Five-hour"]
within = "antigravity-3p"`; each with a comment giving its reason in the
file's style. In `city.toml`, the `[providers.antigravity]` table gains what
`gc weforge-method harness form --harness antigravity --model
gemini-4-neon-high --provider` prints beyond what it already holds, with a
comment that the effort option renders nothing because the effort is in the
model's name and Gas City drops a set of overrides naming an option the
provider lacks.

Prove it before it merges, in a scratch city on Babbie under
`/var/mnt/scratch/harness-adapter/city-keys/` holding a copy of the two files'
provider and table sections, with no agy turn: `gc config show` resolves the
`antigravity` provider's effort option with no template and no choice that
renders an argument; and a session started there on `antigravity` with an
effort override (`--opt effort=high`, or the form `gc session new --help`
gives) and a stand-in `agy` first on the city's `PATH` that writes its
arguments to a file and exits, records arguments with `--model
gemini-4-neon-high` and no `--effort`. Tear the scratch city down.

Then in the city: `gc weforge-method capacity meter` once, and the card
(`gc weforge-method capacity`) shows `gemini`, `gemini:Five-hour`,
`antigravity-3p` and `antigravity-3p:Five-hour`; `gc weforge-method harness
check` answers no refusal, its waivers listed. Record on the epic the files'
commit, the scratch proof's two results and the card's four lines (their
names and that each read, never their figures).

Verify: the card lists the four meters; `check` answers `refused: []`; the
scratch city's stand-in recorded no `--effort`.

- [ ] **Step 1: edit the two files.**
- [ ] **Step 2: prove the effort option in a scratch city with a stand-in agy.**
- [ ] **Step 3: merge, then read the meter, the card and the check in the city.**
- [ ] **Step 4: record on the epic.**

#### Task 3.2: the first review that counts through `run` (a hand)

**Covers:** 2

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Read Gemini's meter (the card's `gemini` and `antigravity-3p` lines) and state
on the epic the budget: one point of the weekly window of the allowance the
run draws on. Not during a crafting circle, and not on 2026-12-12 from 13:30Z
until that day's circle closes. Run a real review with `gc weforge-method
harness run --harness antigravity --model gemini-4-neon-high --read-only
instructed --not-family <the family of part 1's build> --asked-by
<the hand's alias> --piece <part 1's part epic> --prompt-file <a review
brief of part 1's merged change> --timeout 1800`, where part 1's build's
family is read from Gas City's record of model calls for its sessions (fact
6). The answer is `verified` and its result is the review; the record's line
for it is final, names the model that ran, and the run's conversation has
left agy's list while its `brain/` directory stays. Record on the epic the
line's key, the verification, the models and the meter after.

Verify: the record's final line shows `gemini-4-neon-high` alone and
`verified`; `agy conversations list` (or the form its help gives) no longer
lists the run's id, and its `brain/` directory exists.

- [ ] **Step 1: read the meter and state the budget.**
- [ ] **Step 2: run the review through `run`.**
- [ ] **Step 3: read the record, the list and the meter, and record on the epic.**

### Part 4: weforge-method, `prove`

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 4.1 to 4.3, after part 1. The live probes (the spec's
"Tests", 3): `prove` starts, in a scratch city, a real session of a seat on
one harness, checks each item its adapter declares, and reads what ran from
the record. It is built and tested here with stand-ins; part 5 runs it for
real.

**Requirements**

1. `prove --city <scratch> --seat <seat> --harness <name> --budget <points>
   [--item <item>]` refuses a city not marked as a scratch city, refuses to
   start on Antigravity without a budget, stops before an item that would
   spend past it, starts one session of the seat on the harness and closes it
   at the end, and answers each item `proved`, `failed` or `skipped` with its
   evidence and what was spent.
2. Its probes settle each item a session can show in its own turns: the start
   on exactly the model named (1), the prime (2), mail and nudges into a turn
   (3), skills (5), a declared tool (6), resume (7a), what ran (16) and the
   channels it was meant to have (18).
3. Its probes settle the controller's reading and the waking of a session: a
   nudge opening a turn in an idle session (4), the states ready, busy, idle
   with its last activity, waiting on a prompt and out of quota (8a to 8e), a
   hook before compaction and the context advisory where the harness has them
   (7b, 7c), and a hook on an agent the session starts (9).

#### Task 4.1: the frame, the scratch city and the budget

**Covers:** 1

**Files:**
- Create: `src/harness/prove.rs`, `tests/harness_prove.rs`
- Modify: `src/bin/harness.rs`, `src/harness/mod.rs`, `commands/harness/help.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The probes' frame (Decision 14). A scratch city is one whose root holds the
file `.weforge-scratch`, which the person who makes it writes; `prove`
refuses any other city `not-scratch`, and refuses one that `gc supervisor`'s
listing (or `GC_CITY` of the caller) names as the city the caller runs in.
The help says how to make one: `gc init` under `/var/mnt/scratch/<slug>/`,
the pack imported as WeForge's city imports it, the marker written, the
supervisor started for it, and how to tear it down.

`prove` reads the seat's needs (Task 1.7's `needs.toml`) and the adapter's
`declares`; the items to probe are the needs, or `--item`'s alone. On Antigravity it refuses without `--budget` and keeps the budget by
Decision 14's arithmetic: the allowance's weekly window read through `meters`
before the first item and after each, `spent` the difference in points, and
an item skipped, with every one after, where `spent` plus its reserve would
exceed the budget.
It starts one session of the seat (`gc session new <template> --alias
prove-<harness>-<seat> --no-attach` in the scratch city, the template the
pack's for the seat on that harness: a pool worker's for `worker`, the hand's
for `hand`; where the pack has none yet for that harness, as for the
Antigravity hand before part 6, `--template <name>` names an agent the
scratch city declares with the seat's provider and the hand's prompt), runs the items in the order of `contract.rs`, and closes the
session (`gc session close`) at the end, even after a failure. An item asks
the session for a mechanical result: the probe's instruction is a nudge or a
mail naming a file under the session's directory, `.weforge-prove/<item>.json`,
for the session to write, and `prove` reads the file, the store, the event
log or `ran`, never the session's prose. Each item has a bound (five minutes
by default) and ends `failed` with what was missing when it passes.

The answer: `items` (each `item`, `result`, `evidence`), `spent` (the meter's
reading before and after, as fractions), `version` (the harness's), and the
session's id; `prove` also writes it to `<scratch city>/.weforge-prove/<harness>-<seat>-<time>.json`,
the evidence `declares` cites.

Tests in `tests/harness_prove.rs`, with `gc`, `agy` and `bd` as the test
double over a temporary scratch city: `a_city_without_the_marker_is_refused`,
`the_caller_s_own_city_is_refused`, `antigravity_needs_a_budget`,
`an_item_past_the_budget_is_skipped_with_every_one_after` (readings of 40.0,
40.4 and 40.9 percent with a budget of one point skip the third item and
after), `a_recipe_item_reserves_a_whole_point`,
`the_session_is_closed_after_a_failure`, `an_item_that_outlasts_its_bound_fails_naming_what_was_missing`,
`the_answer_is_written_beside_the_scratch_city`.

Verify: `cargo test --test harness_prove --test harness`, clippy, fmt.

Commit: `Add prove's frame: one session of a seat in a scratch city, inside a budget read from the meter`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the frame.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.2: the probes a session shows in its own turns

**Covers:** 2

**Files:**
- Modify: `src/harness/prove.rs`, `tests/harness_prove.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

One function per item, each giving its evidence:

- **1, the start.** `ran --session` over the session's first minute after its
  first model call names exactly the model the seat's route or the hand's line
  asked, and, where the harness's record shows an effort, that effort.
- **2, the prime.** The session's first prompt asks it to copy into
  `.weforge-prove/2.json` the first line of the context it received before the
  prompt; `prove` compares it with the first line `gc prime` prints for the
  session's agent in the scratch city.
- **3, mail and nudges into a turn.** `prove` sends the session a mail
  (`gc mail send`) whose subject holds a fresh token, then a nudge that asks
  it to write into `.weforge-prove/3.json` any token it has seen in a mail
  without running a command; the token must be there, and the session's
  record must show no `gc mail` call in that turn.
- **5, skills.** The session writes the names of the skills its harness loaded,
  with no command and no file read (the agy file's "Skills"); the list must
  hold every skill the scratch city gives the agent, and the harness's own
  are listed apart.
- **6, a declared tool.** The probe's agent declares the pack's channel server
  (`agents/liaison/mcp/weforge-channel.template.toml`'s form) with a target
  that records a ring in the scratch city (the test form `tests/channel_mcp.rs`
  uses); the session is asked to ring it with a token; the target shows it.
- **7a, resume.** The session is told a token and asked to write nothing; it
  is stopped and woken with its conversation resumed (`gc session` forms for
  the provider's resume), and asked to write the token; it must.
- **16, what ran.** `ran --session` over the whole probe names every model
  call, none outside the session's directory, and no gap.
- **18, the channels.** The tools and skills the session reports it has are
  compared with the set the scratch city gave it; any extra is listed by name
  as an inherited channel's, with where it came from.

Tests with stand-ins: for each item, `<item>_is_proved_by_its_evidence` and
`<item>_fails_naming_what_is_missing` (the double answers without the token,
or with another model), and `no_probe_reads_the_session_s_prose` (every
`proved` rests on a file, the store, the event log or `ran`).

Verify: `cargo test --test harness_prove`, clippy, fmt.

Commit: `Probe what a session shows in its own turns: its start, prime, mail, skills, tools, resume, record and channels`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the probes.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.3: the probes of the controller's reading and the wake

**Covers:** 3

**Files:**
- Modify: `src/harness/prove.rs`, `tests/harness_prove.rs`, `commands/harness/help.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

- **4, a nudge opens a turn in an idle session.** `prove` waits until the API's `activity` shows the session idle and the listing's `last_active`
is at least ninety seconds old, and `ran` shows no model call since, then sends a nudge
  (`gc session nudge`) asking for a token in `.weforge-prove/4.json`, and
  sends nothing else: within five minutes a new model call must appear in
  `ran` and the file must hold the token. It records the delivery Gas City
  reported (live or queued).
- **8a to 8e, the controller's reading.** `gc session list --json`'s `state`
  is the session's lifecycle (`active`, `closed`), not its turn, so the probe
  reads the controller's own reading of a turn from the supervisor's API
  session resource (its `activity` field, through `src/supervisor_api.rs`'s
  client; confirm the field and its values from Gas City 1.5.1's
  `internal/api` before writing, and reduce a fixture from a real answer),
  with the listing's `last_active`, at the moments the probe makes; the API's `activity` gives `idle`, `in-turn`
or nothing, so ready and a waiting prompt are read from what the controller
does on them: ready (the controller's own record of having observed the session ready;
read Gas City 1.5.1's start path first, `internal/runtime/tmux/adapter.go`,
whose readiness probe may fail without failing the start and whose prompt is
attached before launch, so a delivered prompt is no evidence; where Gas City
records the observation, in an event, a session metadata key or the API, the
probe reads it, and where it records none the item is `skipped` with that
reason and never proved from a proxy), busy (`in-turn` during the
turn item 4 opens), idle with its last
  activity (item 4's wait), waiting on a prompt (a second session of the same template started with the
provider's trust or approval dialog left to answer, as the agy file's "Trust"
shows for Antigravity, read from the supervisor's list of pending interactions, which the pack's
watcher reads (`src/wake.rs`), and close the session after; the probe needs a
prompt Gas City's interaction parser recognizes
(`internal/runtime/tmux/interaction.go`), so it names the prompt it provokes
for each harness, and where none of a harness's prompts is recognized, as
agy's trust question is not by the parser's pattern, the item fails with that
reason),
  and out of quota, which no probe can cause: `skipped` with the reason, and
  the meter's stopped-meter mail named as what tells the Mayor.
- **7b and 7c.** Where the adapter declares them other than absent, the
  probe compacts the conversation (the harness's own command) and reads the
  hook's effect in the event log, and reads Gas City's context advisory in
  the session's context by item 2's means; where absent, `skipped`.
- **9, a hook on an agent's start.** The session is asked to start one agent
  of its own with the harness's agent tool; the hook's line must be in the
  policy's record (or the probe's own hook log where the city has no policy).

Tests with stand-ins: each item's proved and failed cases, `a_waiting_session_is_closed_after_its_reading`,
`out_of_quota_is_skipped_with_its_reason`, `item_4_sends_nothing_but_the_nudge`
(the call log after the wait holds one `gc session nudge` and no other call
to the session).

Verify: `cargo test --test harness_prove --test harness`, clippy, fmt; then
`nix flake check` (detached and locked), which passes.

Commit: `Probe the controller's reading of a session and whether a nudge wakes an idle one`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the probes and the help's passage.**
- [ ] **Step 3: run the tests, clippy, fmt and the flake check**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 5: weforge-method, Antigravity's session half (a hand, in a scratch city)

Repository weforge-method, rig `weforge-method`. Worked by a hand the Mayor
charges, after part 4 is delivered, since it diagnoses Gas City's behaviour,
writes and builds patches of the pack's Gas City series, and runs live agy
sessions in a scratch city, none of which a dispatched worker can judge. Its
tasks are written so that `derive` reads them; the Mayor charges the hand
with the part instead of slinging a convoy. The part lands as one patch.

It settles the session's half on Antigravity (the spec's "The Antigravity
adapter", items 1 to 9, and part 2): why an idle Antigravity session is not
woken and the series patch that wakes it; declared tools as a series patch;
every item the spec marks to try; and the adapter's declarations brought to
what `prove` showed, with the evidence. Its last task's declarations are what
let the route tool write a worker route on Antigravity, so a Gemini build
becomes a regular route when this part is delivered and its probes pass on the
delivered build (Task 10.2), and not before.

Every live run is inside a budget stated on the part's bead from Gemini's
meter before it starts (Decision 14), never during a crafting circle, and
never on 2026-12-12 from 13:30Z until that day's circle closes. The scratch
city is under `/var/mnt/scratch/harness-adapter/prove/`; the live city is not
touched. Where a probe that the proof of done rests on fails (items 4 and 6),
the hand writes the finding on the part's bead and mails the Mayor, who
returns it to the liaison as a collision (the spec's "The Antigravity
adapter", first paragraph); the part does not land a waiver in its place.

**Requirements**

1. A scratch city on the pack's delivered build runs `prove` for the worker
   and the hand seat on Antigravity, and its first answers are recorded as the
   baseline.
2. An idle Antigravity session is woken by a nudge: the cause is established,
   a series patch fixes it with Gas City's own test, and `prove --item 4`
   passes for both seats.
3. A tool the city declares for an agent on Antigravity is callable in its
   session, by a series patch that writes agy's plugin form, and `prove --item
   6` passes.
4. Every item the spec marks to try is settled by a probe and recorded with
   how and on which version: `skills.json`, the controller's idle and
   prompt readings and out of quota, the hook on an agent's start, the global
   configuration directory, agy's own way to name a session, a way to keep a
   city run out of the operator's list from its start, and the recipe's
   reading of roles.
5. The Antigravity adapter's declarations say what was proved, each with its
   evidence and the version it was checked on; the departures record and the
   contributions prepared for upstream carry the two new patches.

#### Task 5.1: the scratch city and the baseline

**Covers:** 1

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Make the scratch city by `gc weforge-method harness prove --help`'s recipe,
on the pack's delivered build, with the `antigravity` provider declared as
WeForge's city declares it after part 3 and the worker's and the hand's
templates on it. Read the meter and state on the part's bead the part's whole budget (six points of Gemini's
weekly window at most) and this task's (two, one for each seat). Run `prove
--seat worker --harness antigravity --budget 1` and `prove --seat hand
--harness antigravity --template <the scratch city's hand agent on
antigravity> --budget 1`. Record on the bead each item's result and the evidence file's path,
and keep the evidence files under the scratch city until the part merges.

Verify: two evidence files exist, each naming agy 1.5.20 and every item of its
seat, item 4 among them.

- [ ] **Step 1: make the scratch city and state the budget.**
- [ ] **Step 2: run `prove` for both seats and record the baseline.**

#### Task 5.2: the wake of an idle Antigravity session

**Covers:** 2

**Files:**
- Create: `nix/gascity-antigravity-wake.patch`, `docs/upstream/gascity-antigravity-wake.md`
- Modify: `nix/gascity-series.txt`, and `nix/gascity-main/series.txt` with its own copy where the patch applies to the main line's base; `docs/upstream/departures.md`, `docs/upstream/README.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Establish why neither Gas City's queued nudge nor its execution backstop
wakes an idle Antigravity session (the spec's item 4; the surveys:
`/var/mnt/scratch/harness-adapter/surveys/gascity-provider-layer.md` and
`gascity-claims-telemetry-launch.md`, which name the dispatcher's quiescence
wait, the unverified submit for this harness, and the backstop's need of the
session's last activity). Use the systematic-debugging skill: reproduce with
`prove --item 4` in the scratch city, read the dispatcher's and the backstop's
decisions from Gas City's own logs and the event log, and name the cause with
its evidence on the part's bead before writing any patch. Then write the
smallest patch to Gas City 1.5.1 (`/var/mnt/scratch/gascity-src/gascity`) that
wakes such a session, with a Go test of its own beside the code it changes,
add it to the series by `nix/gascity-series.sh`'s routine, and build the
pack's `gc` with it (`nix build .#weforge-gc`, locked). Run Gas City's test
baseline as `nix/gascity-test-baseline.txt` records it, locked. Install the
build in the scratch city only, and run `prove --item 4` for both seats until
it passes. Write the upstream filing (the issue's text, prepared, not filed)
in `docs/upstream/gascity-antigravity-wake.md`, and the departure's line in
`docs/upstream/departures.md` with what retires it.

Verify: `prove --item 4` answers `proved` for the worker and the hand seat
on the patched build, twice each; the series builds and its baseline holds;
`cargo test --test upstream` passes.

Commit: `Wake an idle Antigravity session with a nudge, by a patch of the series prepared for upstream`.

- [ ] **Step 1: reproduce and name the cause on the bead.**
- [ ] **Step 2: write the patch and its Go test, add it to the series and build.**
- [ ] **Step 3: prove item 4 for both seats; write the filing and the departure.**
- [ ] **Step 4: run the checks and commit.**

#### Task 5.3: declared tools on Antigravity

**Covers:** 3

**Files:**
- Create: `nix/gascity-antigravity-tools.patch`, `docs/upstream/gascity-antigravity-tools.md`
- Modify: `nix/gascity-series.txt`, `nix/gascity-main/series.txt` where it applies, `docs/upstream/departures.md`, `docs/upstream/README.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Gas City projects an agent's tool servers for Claude Code (`.mcp.json`) and
Codex (`.codex/config.toml`) and not for Antigravity
(`internal/materialize/mcp_project.go`). agy's own form is a plugin in the
session's directory carrying the server's configuration (agy 1.5.20's
documentation as installed; read it first and record the form in the agy
file). Write the series patch that writes that plugin for an agent on the
antigravity provider, at the start of each session, from the same declaration
the other two read, with a Go test; build as in Task 5.2; run `prove --item 6`
for the hand seat with the channel server declared. Write the filing and the
departure as in Task 5.2.

Verify: `prove --item 6` answers `proved`; the series builds and its baseline
holds; `cargo test --test upstream` passes.

Commit: `Give an Antigravity session the tools its city declares, by a patch of the series prepared for upstream`.

- [ ] **Step 1: read agy's plugin form and record it.**
- [ ] **Step 2: write the patch and its Go test, add it to the series and build.**
- [ ] **Step 3: prove item 6; write the filing and the departure.**
- [ ] **Step 4: run the checks and commit.**

#### Task 5.4: the items to try

**Covers:** 4

**Files:**
- Modify: `skills/harnesses/agy.md`, `nix/gascity-antigravity-session.patch` (only where `skills.json` serves), `src/harness/antigravity.rs` (the session's naming form for `hand_start`, and the recipe table's leaves where the probe corrects them)

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Settle each, in the scratch city, inside the task's budget (two points), and
write each fact into `skills/harnesses/agy.md` with how it was established
and on agy 1.5.20, as the skill's rule says:

- `skills.json`: whether a skill path declared there outside the workspace is
  found by a session; where it is, the `antigravity-session` patch stops
  making copies and declares the path instead, and `prove --item 5` passes on
  that build.
- The controller's readings 8c, 8d and 8e: `prove --item 8c --item 8d --item
  8e` for the worker seat on the patched build. Gas City's interaction parser
  does not recognize agy's trust question; where it recognizes none of the
  prompts an agy session can show, a third small series patch teaches it
  agy's, with a Go test, the filing and the departure as Task 5.2's, and the
  Mayor files it with the others (Task 10.7); where no agy prompt can arise
  in a city session started as the provider starts it (trust given for the
  run, permissions unrestricted), the item is declared `other` with that
  reason and its evidence.
- The hook on an agent's start (9): agy's hook before each tool, whether it
  sees a sub-agent's start and can refuse or rewrite it; `prove --item 9`.
- The global configuration directory: whether a session can be started
  without `~/.gemini/antigravity-cli/`'s tool servers and skills reaching it
  (an environment or flag agy documents), compared by item 18's probe.
  Where it cannot, the channel stays `inherits`, and the rule the operator set
  on 2026-11-29 holds: what a city session must not see is not kept there.
- agy's own way to name a session, for the hand's start (Decision 12): the
  flag or setting that gives a conversation a title in agy's list, or that
  there is none.
- A way to keep a city run out of the operator's list from its start with its
  files kept as they are; where one serves, it replaces the removal after the
  line is final (the spec's "A city run and the operator's history"), in
  `run` and in the record's pass from part 9.
- The recipe's roles (Decision 9): a print-mode run of Orchestrator (Neon)
  with planner Gemini 4 Carbon (Medium) and executor Claude Sonnet 5.5 (Low),
  which are not the defaults, through `run`; its record must attribute each step to its leaf by Decision 9's reading.
Where it does, switch the adapter's reading of a recipe on, its declaration
citing the evidence; where it does not, it stays off and every recipe run
ends unverified.

Verify: each fact is in the agy file with its version; the probes named
answer as the file says.

Commit: `Settle what the Antigravity adapter was to try, and record each fact with how it was established`.

- [ ] **Step 1: run each probe and record each fact.**
- [ ] **Step 2: change the session patch and the adapter only where a fact asks it.**
- [ ] **Step 3: run the checks and commit.**

#### Task 5.5: the declarations

**Covers:** 5

**Files:**
- Modify: `src/harness/antigravity.rs`, `tests/harness.rs`, `tests/harness_check.rs`, `docs/upstream/departures.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Bring the Antigravity adapter's `declares` to the evidence: each item `native`
or `other` with its means and the evidence file's name, or `absent` where its
probe failed, `version_checked` agy 1.5.20. Rerun `prove` for both seats in
full on the patched build, within what remains of the part's budget, and keep
the two evidence files in the commit under
`docs/superpowers/builds/harness-adapter-plan/evidence/`. With items 4, 8c and
8d proved, `check` passes the worker and the hand seat on Antigravity, and the
route tool writes a worker route there; `tests/harness_check.rs`'s
`the_worker_seat_on_antigravity_is_refused_for_item_4` becomes
`the_worker_seat_on_antigravity_is_allowed_once_item_4_is_proved`, and a test
holds that the standing seat stays refused (items 6 and 7c, the context
advisory still absent). Run `nix flake check`, locked.

Verify: `cargo test --test harness --test harness_check --test
capacity_route`, clippy, fmt, and `nix flake check` pass; the evidence files
show every need of the worker and hand seats proved.

Commit: `Declare what Antigravity's session half was proved to give, with its evidence`.

- [ ] **Step 1: rerun both seats' probes in full.**
- [ ] **Step 2: write the declarations and change the tests.**
- [ ] **Step 3: run the checks and commit.**

### Part 6: weforge-method, the Antigravity hand

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 6.1 and 6.2, after part 5 merges. A hand is started on
Antigravity by its line (the spec's "A hand"; Decision 12).

**Requirements**

1. The pack declares a hand on Antigravity, on that harness's own provider
   through the launcher, which names the session in agy's own way and passes
   nothing of another harness's; a missing `agy` is noticed as a missing
   harness.
2. `gc weforge-method hand <rig|city> <slug> --harness antigravity` checks the
   hand's seat on Antigravity before it starts and starts it there; a refused
   line names the harnesses that can serve the seat; with no `--harness` a
   hand starts on Claude Code as today.

#### Task 6.1: the hand's agent, provider and launcher on Antigravity

**Covers:** 1

**Files:**
- Create: `agents/hand-antigravity/agent.toml`, `agents/hand-antigravity/prompt.template.md` (the hand's prompt, rendered from the same template as `agents/hand/`)
- Modify: `pack.toml`, `src/launch.rs`, `src/harness/antigravity.rs`, `src/harness/claude.rs`, `tests/launch.rs`, `tests/pack.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`pack.toml` gains `[providers.hand-antigravity]` with `base = "antigravity"`,
`command = "weforge-launch"`, `args = ["agy"]`, `path_check = "agy"`, and a
comment in the style of `[providers.hand]`'s on why it is named for its agent
and why its base is the city's own provider. `agents/hand-antigravity/agent.toml`
is `agents/hand/agent.toml` with `provider = "hand-antigravity"` and without
`prompt_mode`, so that the session takes the builtin's own way of passing a
prompt (`--prompt-interactive`). Its prompt is the hand's own: the agent's `prompt_template` names `agents/hand/prompt.template.md`, since
Gas City resolves an explicit `prompt_template` from the pack's root
(`internal/config/pack.go`, the pack loader).

The launcher's naming moves behind the adapters: `launch::arguments` asks the
program's adapter (`harness::open` by the program's name, `agy` mapping to
`antigravity`) for `hand_start(name, rest)`. Claude Code's gives today's
`--name` and `--remote-control` exactly; Antigravity's gives the naming form
Task 5.4 established, or nothing where agy has none, and never a Claude Code
flag. The launcher's model and effort rewrite (`with_policy`) stays Claude
Code's and Codex's until Task 7.4; for `agy` it changes nothing.

Tests in `tests/launch.rs`: `an_antigravity_hand_gets_agy_s_naming_and_no_claude_flag`,
`a_claude_hand_is_started_as_today` (today's cases, unchanged), and in
`tests/pack.rs`: `every_hand_provider_is_named_for_its_agent_and_checks_its_program`,
`the_hands_share_one_prompt_file` (both agents' prompt resolves to the same
path; no test compares the prompt's words).

Verify: `cargo test --test launch --test pack --test hand`, clippy, fmt.

Commit: `Declare the hand on Antigravity, started through the launcher in agy's own way`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the provider and the launcher's naming through the adapters.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 6.2: the hand command's `--harness`

**Covers:** 2

**Files:**
- Modify: `src/hand.rs`, `src/bin/hand.rs`, `commands/hand/help.md`, `tests/hand_command.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`Args` gains `harness: Option<String>`. `resolve_target`'s template is
`weforge-method.hand` for `claude` or no `--harness`, and
`weforge-method.hand-<harness>` for another, at the city or `<rig>/` as now;
the alias does not change. Before it starts a session (not before it attaches
to one already open), the command runs the check for the hand seat on that
harness through the library (`check --hand <harness> --seat hand`); a refusal
stops it with exit 2 and the gap, and names the harnesses whose check passes
for the seat. `--harness` with a session already open on another harness is
refused: a session keeps its harness for its life. Where the city's table has
the policy's shape, the kind's line decides the harness, and `--harness`
against it is refused as `--kind` against a phase is; the refusal at today's
`plan_start` that a hand starts in Claude Code becomes "the kind's line names
<harness>, and `--harness` was <other>" only where they differ, and a kind whose line names Antigravity is refused, naming the harness
contract's Task 7.4, until the policy's fragment declares the Antigravity
provider and the launcher rewrites its model there; Task 7.4 lifts it. The help gives the
form and the refusal.

Tests in `tests/hand_command.rs`: `a_hand_starts_on_antigravity_by_its_line`
(the `gc session new` call names `weforge-method.hand-antigravity`),
`a_refused_hand_names_the_harnesses_that_can_serve`, `no_harness_starts_claude_code_as_today`,
`an_open_session_keeps_its_harness`, `the_kind_s_line_decides_in_the_policy_s_shape`,
`a_kind_on_antigravity_is_refused_until_the_policy_declares_it`.

Verify: `cargo test --test hand_command --test hand --test launch`, clippy,
fmt; then `nix flake check` (detached and locked), which passes.

Commit: `Start a hand on the harness its line names, after checking the hand's seat there`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the argument, the template's choice and the check.**
- [ ] **Step 3: run the tests, clippy, fmt and the flake check**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 7: weforge-method, Claude Code and Codex

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 7.1 to 7.6, after part 6. For these two harnesses
starting and metering are moved and observing is extended (the spec's "The
Claude Code and Codex adapters"): what the pack already does for each goes
behind the interface unchanged, `ran` is new work, Codex gets its hand, a
hand's default becomes the city's own harness, and the dispatch test holds
that nothing outside the adapters decides by harness. A move changes where
code lives and not what it does: the tests the pack has for each moved place
pass unchanged, except where a test names the module that moved.

**Requirements**

1. Claude Code's and Codex's meters are their adapters' `meters`, the
   capacity readers asking the adapters, with the card and the meter's lines
   unchanged.
2. `ran` for Claude Code and Codex reports completed model calls only, by
   kind, cumulative counters as differences, each call once, an agent a
   session started with its session, and a reading that takes up where its
   last ended; the item-16 waivers are gone, and the departure is recorded.
3. `run` and `channels` for Claude Code and Codex, each `run` with its kind of
   read-only, and each harness's channels declared with their dispositions.
4. The policy's fragment, its doors on an agent's start, its second-harness
   run, its shell guard and the launcher's flags ask the adapters; the
   fragment declares an Antigravity provider where the table names one, and
   the route tool's refusal of an Antigravity assignment in the policy's shape
   is lifted.
5. The pack declares the Codex hand, and with no `--harness` a hand starts on
   the harness of the city's own provider.
6. A test fails where the pack's code outside the adapters builds a harness's
   command line, reads a harness's own files or decides by which harness it
   is.

#### Task 7.1: the two meters moved

**Covers:** 1

**Files:**
- Modify: `src/harness/claude.rs`, `src/harness/codex.rs`, `src/capacity/readers.rs`, `src/capacity/meter.rs`, `src/capacity/table.rs`, `tests/harness.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`readers::claude` and `readers::codex` move into the two adapters as their
`meters` (windows as Decision 3 gives them, with `remaining` and the windows
each harness reports today), and `readers::read` becomes the meter's call of
the entry's adapter's `meters`, reader names read only to imply a harness
(Task 1.4). The readings the meter writes are unchanged byte for byte, the
new fields of Task 1.4 added where the harness gives them;
`tests/capacity_meter.rs` and `tests/capacity_card.rs` pass unchanged. Add the
shared case `meters_answers_each_window_with_its_time` for the two.

Verify: `cargo test --test capacity_meter --test capacity_card --test harness`,
clippy, fmt.

Commit: `Read Claude Code's and Codex's meters through their adapters`.

- [ ] **Step 1: add the shared case**; expected: fail for the two.
- [ ] **Step 2: move the readers.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.2: `ran` for Claude Code and Codex

**Covers:** 2

**Files:**
- Modify: `src/harness/claude.rs`, `src/harness/codex.rs`, `src/harness/needs.toml`, `src/policy/records.rs`, `docs/upstream/departures.md`, `docs/upstream/README.md`
- Create: `tests/fixtures/harness/claude/`, `tests/fixtures/harness/codex/`, `docs/upstream/gascity-antigravity-usage.md`
- Test: `tests/harness.rs`, `tests/harness_check.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`ran`'s three queries for the two harnesses (Decisions 10 and 11; the spec's
"Extended"). Claude Code: the transcripts under `~/.claude/projects/` whose
first line's `cwd` is the session's directory, and for `--host` every one
with a line in the span; each assistant message's `message.model` and
`message.usage` (`input_tokens`, `output_tokens`, `cache_read_input_tokens`,
`cache_creation_input_tokens`), counted once by `message.id`, a message
without `stop_reason` not counted; a sub-agent's files (as
`policy::records::agent_files` finds them) counted with the session. Codex:
the rollouts under `$CODEX_HOME/sessions` (`~/.codex/sessions` by default)
whose `session_meta`'s `cwd` is the directory; each `token_count` event's
cumulative totals read as differences from the one before in the same
rollout, assigned to the model of the turn context in force, a spawned
agent's rollout counted with its parent as `records::codex` joins them. A reading keeps a cache, `<city>/.gc/weforge-harness/ran-cache/<harness>.json`:
for each file read, its byte offset, its length and modification time, the
parser's state at the offset (for Codex the last cumulative counters and the
model and effort of the turn context in force), and every call parsed from
it (its id, time, model, effort and tokens by kind). A reading parses only
what lies past each file's offset, adds the new calls, and answers any span
from the cached calls, so a second or an overlapping query answers the same
as the first; the cache is written by one atomic rename with everything it
holds (library record, 2). A file shorter than its offset, or changed below
it, is parsed again from its start, its cached calls replaced. A call is
keyed by its message or event id, so a file read twice counts it once. `policy::records` keeps its
present functions for the audit, calling the adapters' readers where they
are the same reading.

The fixtures are reduced from the host's records as the plan's were (no
prompt, answer, thought, path or argument), at least one transcript per
harness with a sub-agent, and Gas City's own record for the same session
(fact 6). The two harnesses' item-16 waivers are removed from `needs.toml`,
and `declares` gives 16 `native` with its means. The departure is recorded in
`docs/upstream/departures.md`: `ran` reads each harness's own record where
Gas City keeps one of model calls for two harnesses, with the spec's reason
and what retires it (upstream's record holding print-mode runs, sessions it
did not start and Antigravity). `docs/upstream/gascity-antigravity-usage.md`
prepares the upstream report, not filed: Antigravity's place in Gas City's
record of model calls (its transcript's model and tokens, fact 2), with the
note that nothing durable records what a session was finally started with.

Tests: shared `ran_counts_each_call_once_by_kind`, `a_sub_agent_is_counted_with_its_session`,
`a_reading_takes_up_where_the_last_ended`,
`a_repeated_or_overlapping_query_answers_the_same`,
`a_truncated_file_is_read_again_from_its_start`, `an_incomplete_call_is_not_counted`;
for Codex `cumulative_counters_are_read_as_differences`; and
`ran_agrees_with_gas_city_s_record_for_the_same_session` (the fixtures: equal
models and tokens by kind, or the difference named).

Verify: `cargo test --test harness --test harness_check --test policy_audit
--test policy_record`, clippy, fmt.

Commit: `Report what ran in Claude Code and Codex from each harness's own record`.

- [ ] **Step 1: reduce the fixtures and write the tests**; expected: fail.
- [ ] **Step 2: write the two readers, the cursor and the declarations.**
- [ ] **Step 3: remove the waivers and record the departure.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

#### Task 7.3: `run` and `channels` for Claude Code and Codex

**Covers:** 3

**Files:**
- Modify: `src/harness/claude.rs`, `src/harness/codex.rs`, `tests/harness.rs`, `skills/harnesses/codex.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`run` as Task 1.6 built it for Antigravity, with each harness's print form:
Claude Code `claude -p --model <m> --effort <e> --output-format json
--session-id <uuid> --tools Read,Grep,Glob --strict-mcp-config <prompt>` with
stdin from `/dev/null`, the session id minted before the run and kept in the
pending line, which ties the line to its transcript durably; its read-only
`enforced` refused until Task 10.3 has proved it (Decision 5), so a run asks
`instructed` until then; Codex `codex exec --model <m> -c model_reasoning_effort=<e>
--sandbox read-only --json <prompt>` with stdin from `/dev/null` (the codex
file's form), its conversation the rollout it names. Each writes the pending
line first and the final line from `ran --conversation`, refuses a run of the
family to avoid, and gives `result` only where verified. `channels`, item 18 in full for each, every channel with its disposition and
how. Claude Code: the sign-in (`inherits`, the city has no other); the saved
default model and effort (`kept-from`: every form names them); its own memory
(`inherits`, turned off for the liaison by `CLAUDE_CODE_DISABLE_AUTO_MEMORY`);
its saved settings and permissions, global skills, agents and tool servers
under `~/.claude/` (`inherits`, with the names they hold; a print-mode run
keeps tool servers out by `--strict-mcp-config`); its conversation history
(`inherits`); remote control's process (`kept-from`: a city session is its
own). Codex: the sign-in (`inherits`); the saved default model and effort in
`config.toml` (`kept-from`: every form names them); the rest of its saved
configuration, profiles and tool servers (`inherits`, with names); its
session files under `CODEX_HOME` (`inherits`).

Tests: shared `a_run_writes_a_pending_line_before_it_starts`,
`a_run_of_the_family_to_avoid_is_refused_and_recorded`,
`a_verified_run_answers_its_result`,
`channels_gives_every_channel_a_disposition` (the sign-in, the saved default
model, memory, global configuration and history each present with a
disposition, for each harness), `channels_names_every_channel_without_reading_a_secret`
over all three harnesses, and for Claude Code `enforced_is_refused_until_proved`.

Verify: `cargo test --test harness`, clippy, fmt.

Commit: `Run a print-mode review in Claude Code or Codex that counts only where its record shows it`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the two runs and the channels.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.4: the policy's doors and the launcher's forms

**Covers:** 4

**Files:**
- Modify: `src/harness/mod.rs`, `src/harness/claude.rs`, `src/harness/codex.rs`, `src/harness/antigravity.rs`, `src/policy/fragment.rs`, `src/policy/admit.rs`, `src/policy/run.rs`, `src/policy/shell.rs`, `src/policy/mod.rs`, `src/policy/audit.rs`, `src/launch.rs`, `src/capacity/routes.rs`, `src/hand.rs`
- Test: `tests/policy_fragment.rs`, `tests/policy_admit.rs`, `tests/policy_run.rs`, `tests/policy.rs`, `tests/launch.rs`, `tests/capacity_route.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The trait gains `fn policy(&self) -> PolicyForm`, the data each policy door
needs and nothing else:

```rust
pub struct PolicyForm {
    /// The tool a session starts an agent with, and its model and effort fields.
    pub agent_tool: Option<AgentTool>,
    /// What every session on the harness is given at its start for a floor.
    pub floor: fn(&Floor) -> SessionSettings,
    /// The harness's command names, as a shell line would start them.
    pub commands: &'static [&'static str],
    /// The words after a command that start no session (`--version`, `auth status`).
    pub no_session: &'static [&'static [&'static str]],
}
```

with `AgentTool { name, model_key, effort_key, efforts }` and
`SessionSettings { env, args_append, patches }`. Claude Code's is the
`Agent` tool, `CLAUDE_CODE_SUBAGENT_MODEL` and the env the fragment writes
today (`ANTHROPIC_DEFAULT_<NAME>_MODEL`, the fast mode and advisor switches);
Codex's is `spawn_agent`, its `-c` settings and `--dangerously-bypass-hook-trust`
as `fragment::sections` writes them today; Antigravity's has no agent tool
until part 5's finding on item 9 gives one, and its floor is Decision 6's
declaration with the floor's model. `fragment::DECLARED` and the per-name
`match` in `sections` go: the fragment declares each provider the table's
entries name through their harness, asking `form --provider` and `policy()`;
the output for a table of Claude Code and Codex is byte for byte today's. The
shell guard's `claude | codex` match asks every adapter's `commands` and
`no_session`; `admit`'s branches on `provider == "claude"` ask the adapter's
`agent_tool`; `policy run` keeps what it does today, a launch that validates its trailing
arguments, sets the policy's defaults and replaces itself with the harness,
keeping the harness's exit status: its argument validation and launch
construction move behind `PolicyForm` as `launch: fn(&Resolved, &[OsString])
-> Result<Vec<OsString>, String>`, and it is not the print-mode `run`.
`policy audit`'s choice of reader by harness and its reading of `CODEX_HOME`
(`src/policy/audit.rs`) ask the adapters' `ran` readers; the route tool's
reading of a Codex resume command's model flag (`routes::override_model` and
`override_check`) asks the Codex adapter. The launcher's
`with_policy` asks `form` for the model and effort arguments. The route
tool's refusal of an Antigravity assignment in the policy's shape (Task 1.8)
is removed.

Tests: every existing test of these modules passes unchanged; added:
`a_policy_table_naming_antigravity_declares_its_provider_with_no_effort_flag`
(`tests/policy_fragment.rs`), `the_shell_guard_knows_agy` (`tests/policy.rs`,
an `agy -p` line is a session; `agy models` and `agy --version` are not),
`an_assignment_to_antigravity_is_written_in_the_policy_s_shape`
(`tests/capacity_route.rs`).

Verify: `cargo test --test policy_fragment --test policy_admit --test
policy_run --test policy --test launch --test capacity_route --test fragment`,
clippy, fmt.

Commit: `Ask the harness adapters at every door of the policy and the launcher`.

- [ ] **Step 1: write the added tests**; expected: fail.
- [ ] **Step 2: add the policy form and move each door's harness knowledge behind it.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.5: the Codex hand, and the hand's default harness

**Covers:** 5

**Files:**
- Create: `agents/hand-codex/agent.toml`
- Modify: `pack.toml`, `src/hand.rs`, `src/harness/codex.rs`, `commands/hand/help.md`, `tests/hand_command.rs`, `tests/launch.rs`, `tests/pack.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`[providers.hand-codex]` and `agents/hand-codex/` as Task 6.1 made the
Antigravity hand's, with `args = ["codex"]`, `path_check = "codex"`, the
prompt passed as Codex's builtin passes it, and Codex's `hand_start` naming
the session where Codex has a way (none known; it gives nothing). With no
`--harness`, a hand starts on the harness of the city's own provider, the
builtin of the provider its `[workspace]` names (read from `gc config show`);
for a city on Claude Code nothing changes. The help says so, and that this
is a change from "every hand starts on Claude Code".

Tests: `a_city_on_codex_starts_its_hands_on_codex`, `a_city_on_claude_starts_its_hands_as_today`,
`a_codex_hand_gets_no_claude_flag`, and `tests/pack.rs`'s
`every_hand_provider_is_named_for_its_agent_and_checks_its_program` now over
three hands.

Verify: `cargo test --test hand_command --test launch --test pack --test
hand`, clippy, fmt.

Commit: `Declare the Codex hand, and start a hand on the city's own harness when no line names one`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the provider and the default.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 7.6: the dispatch test, and the documents

**Covers:** 6

**Files:**
- Create: `tests/one_harness_path.rs`
- Modify: `src/city_move/observe.rs` (where a hit is a read, not a name), `docs/roadmap.md`, `README.md`, `skills/harnesses/SKILL.md`, `commands/harness/help.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The dispatch test (the spec's "Tests", 2; library record, 5): it walks
`src/` outside `src/harness/` and `src/bin/test_double.rs` and fails, naming
the file and line, on (a) a string literal that is a harness's program name
(`"claude"`, `"codex"`, `"agy"`) passed to a process call (`process::run`,
`run_bounded`, `Command::new`) or compared with a provider or program name
(`== "claude"`, `matches!(..., "claude" | ...)`); (b) a path into a
harness's own files (`.claude/`, `.codex/`, `.gemini/`, `CODEX_HOME`); (c) a
harness's own flag (`--effort`, `--model`, `--remote-control`, `-c
model_reasoning_effort`). A harness's name as data is allowed by an explicit list of expressions, each
with its file, line pattern and reason: the city move's list of kinds of file
(`HarnessKind`'s names in `src/city_move/journal.rs` and the file names
`src/city_move/observe.rs` lists), the capacity table's reader names in
`src/capacity/table.rs`, and nothing else; a read of a harness's file in
`observe.rs` beyond naming it is moved behind the adapters in this task.
Before writing the list, run the scan over `src/` and inventory every hit,
each either moved in this part or listed with its reason. The test's header says what it cannot see (a command built at run
time from pieces) so a reader does not take it for more. Run it first on
`main` before this part's other tasks to see it fail on today's places, then
pass now.

The documents: the roadmap and the README say all three harnesses stand
behind the contract; the harnesses skill's index names the program as the
way to run another family's review; the help gives `ran`, `run` and `channels`
for all three.

Verify: `cargo test --test one_harness_path --test links --test skills
--test pack`, clippy, fmt; then `nix flake check` (detached and locked),
which passes.

Commit: `Hold with a test that only the harness adapters know a harness`.

- [ ] **Step 1: write the test**; expected: it fails on a place this part moved, if one remains.
- [ ] **Step 2: write the documents.**
- [ ] **Step 3: run the tests, clippy, fmt and the flake check**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 8: weforge-method, the check everywhere

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Task 8.1, after part 7. The pack's doctor runs the check on
the city's configuration as it stands (the spec's "What a seat needs, and the
check" and part 4).

**Requirements**

1. A doctor check runs `check` over the city's whole resolved configuration,
   the standing sessions' lines among it, and reports each refused line as a
   failure, each waived gap and each harness due the probes as a warning, in
   the form the pack's doctor checks share; it says nothing of a harness no
   line names.

#### Task 8.1: the doctor check

**Covers:** 1

**Files:**
- Create: `doctor/harness/doctor.toml`, `doctor/harness/help.md`, `doctor/harness/run.sh`
- Modify: `src/harness/check.rs`, `src/bin/harness.rs`, `tests/harness_check.rs`, `tests/doctor.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`weforge-harness check --doctor` prints the doctor's form, as `weforge-policy
check` prints it (`doctor/policy/help.md`): a first line `warnings: <n>,
failures: <n>`, then one line per finding beginning with its kind
(`refused`, `waived`, `due`), failures first, `level` where there are none;
exit 0 level, 1 a warning, 2 a failure. `doctor/harness/run.sh` runs it with
`--city "${GC_CITY_PATH:?GC_CITY_PATH is not set}"`; its `doctor.toml`'s
description says what it checks; its help lists each finding's kind and what
to do. The standing sessions' lines are checked as every other (the spec's
"The standing sessions": a provider line that would leave a model, an
argument or a need behind on the wrong harness is refused).

Tests: `the_doctor_form_counts_and_orders_its_findings`, `a_city_that_names_no_antigravity_line_hears_nothing_of_it`
(no `agy` installed, no line: level), `a_standing_session_moved_without_its_arguments_is_refused`
(the Mayor's line on `antigravity` with `--remote-control` in its args), and
`tests/doctor.rs`'s case that every doctor check has its three files.

Verify: `cargo test --test harness_check --test doctor`, clippy, fmt; then
`nix flake check` (detached and locked), which passes.

Commit: `Check the city's whole configuration against its harnesses in the pack's doctor`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the doctor's form and the check's files.**
- [ ] **Step 3: run the tests, clippy, fmt and the flake check**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 9: weforge-method, the record of what ran

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 9.1 to 9.3, after part 8. Principle 5's record (the
spec's "The record of what ran") and the publish formula's check that a
part's reviews count (its "A review counts only where the record shows it").
From its delivery the Mayor no longer reads a Gemini build's reviews by hand.

**Requirements**

1. A pass of the pack's writes, for each attempt at a piece, one line of what
   was asked, what ran, whether it is verified, not as asked or unverified,
   and how it ended, rebuilt from its sources, final only when its records
   have been quiet, revised and never dropped when a record changes after;
   it tells the Mayor once of each run that ends not as asked or unverified
   and of a line it could not write; it acts on no session.
2. The pass writes a verdict line for each piece by the formula's mapping, a
   line a day for each standing session, and takes a city run on Antigravity
   out of the operator's list once its line is final; the record's file is
   described in the pack's documentation as a contract that grows by
   addition.
3. The publish formula's first step fails its check where a review of the
   part does not count: its own record and the reviewed work's must both be
   readable and show families that share none.

#### Task 9.1: the pass and its run lines

**Covers:** 1

**Files:**
- Create: `src/harness/pass.rs`, `orders/ran-record.toml`, `tests/harness_record.rs`, `tests/fixtures/harness/events/`
- Modify: `src/harness/record.rs`, `src/bin/capacity.rs`, `src/capacity.rs`, `commands/capacity/help.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The pass is `weforge-capacity record`, which also appends the session keys
Decision 10 keeps (and the meter does the same at each hourly run), run by its
own order every fifteen
minutes (`orders/ran-record.toml`, after `capacity-meter.toml`'s form, with a
five-minute timeout), since it reads the meter's series and writes beside it.
Each run finds its work in three places: every claim still open in the
store, whatever its age, from the beads in progress with an assignee, so a
long run has a pending line from its first pass; every claim the event log
shows closed or released since the oldest line not yet final, or the last
day, whichever is earlier; and every pending `print:` line, whose
conversation it finds by its `prompt_sha256` and window (Task 1.6) where `run`
did not live to finish it. For a final line it reads again only where one of its recorded
conversations' files changed after the line was written, by the file's
modification time; every final line's files are looked at, with no horizon,
since a look is one `stat` of each recorded file. For the claims
it reads
the claims, from Gas City's event log and its archives (fact 8; name the
claim and release events from `gc events --help` and a reduced fixture of
the city's log, kept under `tests/fixtures/harness/events/`), each with its
bead, session and time; the bead's close or release, or the session's close,
for how it ended; and builds each attempt's line as Task 1.6's form gives it,
with Decision 10's what was asked and what ran (`ran --session` through the
library, over the claim's span), Decision 9 for a recipe, and the tokens
split at each reading of the allowance's meter inside the span
(`readings.jsonl`). A line is final by Decision 13; a final line whose
sources then change is appended again with `revised_at` (library record, 4).
The key is Decision 8's, so a pass that died mid-run, or two passes, write
each line once in effect (library record, 3).

For a line that ends not as asked or unverified, and for a line it could not
write, the pass mails the Mayor once (`gc mail send mayor`), naming the
piece by its slug and step, what was asked, what ran and what evidence is
missing, and marks the line `told_at`. It closes, nudges, restarts or
releases nothing.

Tests in `tests/harness_record.rs`, with the test double as `gc` and `bd` and
the harnesses' fixtures: `a_closed_claim_gets_its_line`, `a_claim_that_outlasts_a_conversation_is_read_over_every_one`,
`a_start_without_a_conversation_leaves_the_run_unverified`, `a_line_is_final_only_after_its_records_are_quiet`,
`a_record_that_changes_after_its_line_is_final_revises_it`,
`two_passes_write_each_line_once_in_effect`,
`an_open_claim_older_than_a_day_gets_a_pending_line`,
`a_late_change_to_an_older_final_line_revises_it`,
`a_print_run_whose_runner_died_is_finished_by_the_pass`,
`two_runs_of_one_prompt_at_once_leave_the_orphan_unverified`,
`the_keys_each_session_holds_are_kept_once_per_change`, `the_mayor_is_told_once`,
`the_tokens_are_split_at_each_reading`, `the_pass_acts_on_no_session` (the
call log holds no `gc session` call but `list`, and no `bd` write).

Verify: `cargo test --test harness_record --test harness --test
capacity_meter`, clippy, fmt.

Commit: `Write the record of what ran for each attempt at a piece, rebuilt from its sources`.

- [ ] **Step 1: reduce the event fixture and write the tests**; expected: fail.
- [ ] **Step 2: write the pass, its lines and its order.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 9.2: the verdicts, the standing sessions and the operator's list

**Covers:** 2

**Files:**
- Modify: `src/harness/pass.rs`, `src/harness/record.rs`, `tests/harness_record.rs`
- Create: `docs/record-of-what-ran.md`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

Verdict lines by Decision 15 (fact 7): for each part with a workflow, open or
closed, one `verdict:<part>` line (`pending` while open) with the piece, the
revision judged where the store or the forge names it and `unavailable`
otherwise, each lane's
verdict, the round, the reviewing runs' keys with whether each counts (Task
9.3's rule), and the state (`accepted in the first round`, `accepted after n
returns`, `not accepted`, `pending`, `unreviewed`, `unavailable`); a hand's
charge from `weforge-forge reviews` of its proposal. Standing lines: for the
Mayor and the liaison (the agents the configuration marks standing, Task
1.7's seats), one `standing:<alias>:<date>` line a day, from `ran --session`
over the day, its tokens split at the meter's readings, no verdict. Once an Antigravity session has ended (the listing shows it closed) and
every run line of its conversations is final, the pass takes each of those
conversations out of agy's list as Task 1.6's `run` does (dry run first,
exactly those ids), unless Task 5.4 found a way that keeps a city run out of
the list from its start, in which case nothing is removed.

`docs/record-of-what-ran.md` describes the file: each kind of line and its
fields, the keys, finality and revision, the share's method and its limits
as the spec's "A line holds facts; the share is the reader's estimate" gives
them (intervals between readings, the host's other use kept under its own
name, the upper estimate from another machine, the unavailable share, tokens
as a rough weight and cache reads), that the file holds no price, and that it
is a contract that grows only by addition.

Tests: `a_first_round_acceptance`, `acceptance_after_returns_counts_rounds_not_lanes`,
`a_formula_without_a_mapping_is_unavailable`, `a_standing_session_gets_one_line_a_day`,
`an_antigravity_session_leaves_the_list_only_after_it_ends_and_its_lines_are_final`,
`a_finished_claim_in_a_live_session_leaves_nothing_from_the_list`,
`an_open_workflow_is_pending`.

Verify: `cargo test --test harness_record --test links`, clippy, fmt.

Commit: `Record each part's verdict and each standing session's day, and describe the record's file`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the verdicts, the standing lines, the list's removal and the description.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 9.3: publish's check that a part's reviews count

**Covers:** 3

**Files:**
- Create: `assets/scripts/checks/reviews.sh`
- Modify: `formulas/publish.toml`, `src/harness/pass.rs`, `src/bin/capacity.rs`, `commands/capacity/help.md`, `tests/publish.rs`, `tests/harness_record.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

`weforge-capacity reviews --bead <publish step>` finds the build the publish
helper serves: the step's root is the helper's own, and preflight records the
calling build's root on it as `weforge.publish.caller_root`
(`assets/workflows/publish/preflight.md`), which the check follows and
validates as preflight does; a missing or invalid pointer fails the check.
From the caller's root it finds the review steps and the other steps
(Decision 15): every attempt of the code-review loop and its lanes, and, for each review attempt, the work it judged: the build's steps whose
run target is a role of the table's implement group, or of the `implement`
kind in the policy's shape, closed before that attempt began. Setup,
finalizing and the publish helper's own steps are neither side. A build that should have reviews by its formula's mapping and has
none fails the check, never passes it empty. It
writes now any of their run lines the pass has not yet made final (the pass's
own function, in-process), and answers whether every review counts: a review
counts where its own lines and the reviewed work's lines are verified or not
as asked but readable, and the families that ran on the two sides share none
(the operator's rule of 2026-12-11; a mixed-family recipe gets no
relaxation). It exits 0 when every review counts and 1 naming each that does
not and why. `assets/scripts/checks/reviews.sh` runs it with `$GC_BEAD_ID`;
`formulas/publish.toml`'s `preflight` step gains `[steps.check]` with
`max_attempts = 1` and `[steps.check.check]` `mode = "exec"`, that path and
a five-minute timeout, so a failed count goes at once the way the formula's
failed checks go, to the Mayor.

Tests: `tests/harness_record.rs`'s `a_review_by_another_family_counts`,
`a_review_by_the_same_family_does_not_count`, `an_unreadable_side_does_not_count`,
`a_mixed_family_recipe_cannot_review_either_family`,
`the_check_follows_the_caller_root_from_the_helper`,
`a_build_without_its_expected_reviews_fails`; `tests/publish.rs`'s
`preflight_checks_that_the_reviews_count` (the formula parses with the check
on its first step, by the TOML's fields).

Verify: `cargo test --test harness_record --test publish`, clippy, fmt; then
`nix flake check` (detached and locked), which passes.

Commit: `Fail a publish whose part was not reviewed by a model of another family, as its record shows`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the check, its script and the formula's step.**
- [ ] **Step 3: run the tests, clippy, fmt and the flake check**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 10: weforge, the deliveries and the proof of done

Repository weforge, the city's own, which is its headquarters and not a rig
`derive` can reach. Not derived and not slung: its tasks are the Mayor's and the hands' the Mayor charges, placed by the Mayor under the
change's proof-and-deploy bead, each blocked by the part it follows. Task
10.1 carries the label `deploy`. Every proof reads the model that ran from the
record of what ran, never from the route (the spec's "How it is proven"), and
runs inside a budget stated from the meter first.

**Requirements**

1. Each weforge-method part is delivered to Babbie after its merge, and the
   pin follows.
2. After part 5's delivery, `prove` passes the worker and the hand seat on
   Antigravity on the delivered build, and from then a Gemini build is a
   regular route.
3. After part 7's delivery, `prove` passes Claude Code's and Codex's seats,
   with Claude Code's read-only shown enforced and `ran` agreeing with Gas
   City's record.
4. A rig's implementation group is routed to an Antigravity model by its one
   line, builds one real part, is reviewed by a run of another family that
   counts, and is routed back by the same line.
5. A hand that works alone is started on Antigravity for one real charge and
   carries it out with mail into its turns, its skills and a nudge that wakes
   it; its next charge starts on Claude Code.
6. A session in a scratch city on Antigravity, holding the channel's tool and
   the set of tools it was meant to have, rings the alert to a test target.
7. The records the spec names are closed or filed.

#### Task 10.1: each part's delivery (the Mayor; the deploy)

**Covers:** 1

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

After each of parts 1, 4, 5, 6, 7, 8 and 9 merges, deliver its programs by
`docs/delivery.md`, beside other changes' deliveries where the timing allows,
so that the pin, which follows the pack only once its programs are installed
(ADR 0031), is not held behind it. Part 5's delivery carries two new patches
of the Gas City series, so it rebuilds the city's `gc` and restarts the
supervisor by the delivery's procedure; plan its time with the city's work.
Record on the epic, for each part, the merge delivered, the installed build
(`/run/current-system/sw/bin/weforge-harness --version`) and the pin's commit.

Verify: `packs.lock` names part 9's merge or later, and
`gc weforge-method harness version --harness antigravity` answers in the city.

#### Task 10.2: Antigravity's session half in force (a hand)

**Covers:** 2

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

After part 5's delivery: in a scratch city on the delivered build, state the
budget (two points of Gemini's weekly window), run `prove` for the worker and
the hand seat on Antigravity, and record on the epic each item's result and
the evidence's path. Where every need of the worker seat is proved, write on
the epic that a Gemini build is a regular route from now (the spec's part 2);
where one is not, the finding goes to the Mayor and no Antigravity worker
route is written.

Verify: both evidence files show every need of their seat proved on the
installed `gc` and agy.

#### Task 10.3: Claude Code's and Codex's probes (a hand)

**Covers:** 3

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

After part 7's delivery, in a scratch city, inside a budget of one point of
each harness's weekly meter: `prove` for the worker and the hand seat on
Claude Code and on Codex; a `run` on Claude Code asked to write a file in a
scratch directory, which must leave none (Decision 5); and for one session
on each, `ran` compared with the city's Gas City record of model calls for
the same session (fact 6), a difference recorded as a finding. Where Claude Code's run left no file, the hand switches its read-only to
`enforced` by a one-line patch of weforge-method (Claude Code's adapter's
declaration, its test changed from refused to allowed), shipped as a hand's
patch, and writes the fact with how and on which version in a new
`skills/harnesses/claude.md`, linked from the skill's index (the spec: the
skill gains a file for Claude Code when the first fact is written there).
Record on the epic each result and the evidence's path.

Verify: the evidence files show every need of each seat proved, the file
absent, and `ran` and Gas City's record agreeing or the difference named;
the patch is merged and `skills/harnesses/claude.md` exists.

#### Task 10.4: the proof by a build group (the Mayor)

**Covers:** 4

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

After part 9's delivery, the Mayor chooses one real part of a rig and the
model a class holds for the Antigravity entry (the spec's "Left to the
Mayor"), states the budget from Gemini's meter, routes the rig's
implementation group to that model by its one line (`gc weforge-method route
set implement <model> --rig <rig> --reason <text>`, or `route assign` in the
policy's shape), and slings the part. The part builds, its reviews run on a
model of another family, publish's check passes, and the group is routed back
by the same line. Record on the epic the part, the routes' history lines, the
record's run lines of the implementation steps (the Antigravity model that
ran) and of the reviews, the verdict line, and the meter before and after.

Verify: the record shows the implementation steps run on the Antigravity
model, the reviews on another family and counting, and the route back in
`routes-history.jsonl`.

#### Task 10.5: the proof by a hand (the Mayor)

**Covers:** 5

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

After part 9's delivery, the Mayor charges a hand that works alone with one
real charge, started by `gc weforge-method hand <rig|city> <slug> --harness
antigravity`, inside a budget stated from the meter. The hand carries it out;
the Mayor sends it a mail while it works and nudges it once while it is idle.
Its next charge is started with no `--harness` and runs on Claude Code.
Record on the epic the two charges' run lines (the models that ran), the
mail's arrival in a turn with no command of the hand's own, the nudge's wake,
and the skills the hand used.

Verify: the record shows the first charge run on Antigravity's model and the
second on Claude Code's, and the hand's session record shows the mail in its
context and a model call within minutes of the nudge.

#### Task 10.6: the proof of the alert (a hand)

**Covers:** 6

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

In a scratch city on the delivered build, inside a budget of one point, a
session on Antigravity whose agent declares the channel's tool server rings
the alert to a test target, and `prove --item 6 --item 18` shows the tool
there and the set of tools it was meant to have, any extra named with its
channel. The operator's Antigravity sign-in is placed in no guest, so the
proof runs on Babbie. Record on the epic the target's record of the ring and
the evidence's path.

Verify: the test target recorded the ring; item 18's evidence lists no tool
the city did not give the session, or names each with its channel.

#### Task 10.7: the records (the Mayor)

**Covers:** 7

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`); they bind
this task.

The Mayor files the four upstream reports prepared in `docs/upstream/` by
parts 1, 5 and 7 (the effort flag beside a model whose name carries its
effort, and the overrides dropped whole for one unknown option; the wake of an
idle Antigravity session; the projection of an agent's tool servers for Antigravity; agy's prompts in
the interaction parser, where Task 5.4 prepared one; Antigravity's place in Gas City's record of model calls, with
the note that nothing durable records what a session was finally started
with), and the finding in weforge-internal that its sign-in watch read
`login`; closes gemini-harness's open pieces as the spec's "The records"
says; and files on the workflow-deep-dive line's record the evidence the
spec's "The boundary" lists. Record each on the epic.

Verify: each filing's address or bead is on the epic.

## Left to the Mayor

- The order of the builds among the city's work, the open Escape Wheel work
  first where work competes (the operator's order of the city's work, its
  point 3); this plan sets only what each
  part needs before it.
- Charging a hand with parts 3 and 5 and with Tasks 10.2, 10.3 and 10.6, and
  placing part 10's tasks under the change's proof-and-deploy bead, Task 10.1
  labelled `deploy`.
- The model a class holds for an Antigravity entry in the city's table, for
  the proof (Task 10.4).
- Between part 5 and part 9, reading that a Gemini build's review ran a model
  of another family: the Antigravity side with `gc weforge-method harness
  ran`, a Claude Code or Codex side from the city's `.gc/usage.jsonl`.
- Filing the four upstream reports and the finding in weforge-internal,
  closing gemini-harness's open pieces, and filing the evidence for the
  workflow-deep-dive line (Task 10.7).
- A probe of part 5 that the proof of done rests on and that fails (items 4
  and 6) goes back to the liaison as a collision.
- Before part 1 is slung, the liaison's word on Codex's `signed-in` (Task 1.3,
  Answered from the spec's silence), which departs from the spec's definition;
  where the liaison refuses it, Task 1.3's Codex adapter answers `configured`
  at best, and Codex routes wait on a verifying means agreed with them.

## Answered from the spec's silence

What the plan chose where neither the spec nor a decision of the operator's
settles it, each with what it rests on:

- **Ten parts where the spec has six.** The spec's part 1 is this plan's part
  1, with the weforge-commons record (part 2) and the city's keys (part 3) as
  parts of their own, since they are other repositories; the spec's part 2 is
  parts 4, 5 and 6 (`prove` built and tested first, then the session half
  proved by a hand in a scratch city, then the Antigravity hand), since the
  probes are code a dispatched build can write and the diagnosis is not; the
  spec's parts 3 to 6 are parts 7 to 10. The spec's order is kept.
- **A Gemini build becomes a regular route when part 5 is delivered and its
  probes pass on the delivered build** (Task 10.2), which is the spec's "in
  part 2 and not before" read on this plan's parts.
- **Part 5 is a hand's though its repository is a rig**: it diagnoses Gas
  City, patches the series and runs live sessions, which a convoy's worker
  cannot judge. Its tasks still derive.
- **A recipe's roles are read from the order of its steps** (Decision 9),
  since agy's record does not name them (fact 3); the spec's rule that a call
  whose role the record does not tell leaves the run unverified is kept.
- **A session's conversations are those it owns**: named by its key's history
  in the store, or found in its directory where no other session could have
  made them; anything else in the directory is a gap (Decision 10).
- **Families are named by their makers** (`anthropic`, `openai`, `google`),
  and the allowances by the harnesses' own names (Decision 4).
- **An Antigravity form writes the model alone**, and a group's effort map
  needs no key for an Antigravity entry (Decision 6, Task 1.8).
- **The record's pass is `weforge-capacity record` on an order of its own
  every fifteen minutes, and publish's check is `weforge-capacity reviews`**,
  since the record sits beside the meter's readings and splits at them; the
  record is one append-only file read as the last line of each key
  (Decision 8).
- **A build's verdict gives its revision as unavailable**, since nothing the
  store or the report holds names the revision a round judged (Decision 15,
  fact 7); a hand's charge names it, from the forge's review.
- **Codex's `signed-in` is read from its newest completed call within two
  hours**, where the spec's definition asks for a call that generates nothing,
  which Codex does not have (Task 1.3); without it no Codex route could be
  written. The departure is stated here for the liaison and the operator.
- **A scratch city is marked by a file**, `.weforge-scratch`, and `prove`
  refuses any other city (Task 4.1).
- **The probes' budgets** (Decision 14), and **`login`'s two hours**, the
  city's staleness (Decision 13).
- **Claude Code's and Codex's live probes run in part 10**, after their
  delivery, by a hand, since no dispatched task runs a harness for real
  (Global Constraints).

## Library

The need: how to build a derived record that is rebuilt idempotently from
several source logs, and how to state an architectural rule as an automated
test, to settle the record pass's keys and finality and the dispatch test's
form. The spec's own reading ([its Library](../specs/2026-12-11-harness-adapter-design.md#library))
already settles the contract's shape and its conformance tests, and this plan
keeps it.

**Citations.** A delegated reader read passages at the depth of a technique.
The record holds them:
`pentaxis93-library: citations/weforge-method/2026-12-11-harness-adapter.md`.
The record of what ran is a keyed view of its sources, upserted by key and
rebuilt from them rather than migrated (library record, 1, 2); its keys are
made where a line is written, from the line's own identity, so a writer that
dies and retries writes no duplicate (library record, 3); a line is final
after a quiet period, and a source that changes after is merged and the line
re-emitted, never dropped (library record, 4); and the dispatch test is a rule
about what code may call, run as an ordinary test that names the file that
breaks it, with what a source scan cannot see said in the test (library
record, 5). The library held nothing on a file-based single-writer log's
recovery or on Rust architecture tests; those are this plan's own. The record
lists one correction to the catalogue.

## The outside review

The plan was reviewed on 2026-12-11 by Codex (GPT-6.1 Sol, high effort,
read-only), a model of another family than its author's, the model read from
the run's own header. It read the plan, the spec, the readings, the code, Gas
City's source and the CLIs' help, and did not approve, on twenty-six
findings. Each was checked against what it cites before it was taken; all
are taken, two in part, and the revision is this plan.

- **Taken.** `policy run` keeps its launch and exit status, moved behind the
  adapters apart from the print-mode `run` (1, Task 7.4). A conversation
  counts for a session only where the session owns it, by its key's history
  or by a directory no other session shares; anything else is a gap (2,
  Decision 10). The start before a claim is part of what was asked, and a
  resume is met by its conversation continuing (3). `ran` reports the effort
  each call ran at (4). A pending print run carries its prompt's hash, and the
  pass finishes one whose runner died (5, Tasks 1.6, 9.1). An Antigravity
  session leaves the operator's list only once it has ended and all its lines
  are final (7). The check reads `gc config show` as TOML, since its JSON drops
  the options schema (8). The probes read a turn's state from the API's
  activity, not the listing's lifecycle (9, in part). Publish's check follows
  the caller's root and fails on missing reviews (10). `ran`'s cache keeps its
  calls and parser state, so a repeated query answers the same (11). Open
  claims of any age and late changes to older lines are found (12). A
  policy-shaped kind on Antigravity stays refused until Task 7.4 (13). Each
  brief opens by sending its worker to the Global Constraints and Decisions,
  since `derive` carries the brief alone (14). The one narrow reader of
  Claude's token is kept and named (15). Codex's sign-in reading is stated as
  a departure (16). Claude Code's print run restricts its tools and keeps tool
  servers out, and is declared enforced only once Task 10.3 proves it (17,
  Decision 5). Fact 5 is corrected: Gas City clears and rewrites the key (18).
  The models fixture was dropped by the host's ignore of `.out` and is now
  `agy-models.txt` (19). The dispatch test's inventory and exemptions are
  narrowed, and `audit.rs`, the route tool's flag reading and the city move's
  reads are moved (20). Recipe reading and Claude Code's enforced read-only
  are off until their probes pass (21). Channels are declared in full for
  each harness, and the Claude Code file is written with its first fact (22).
  The shared prompt uses `prompt_template` and no test compares its words
  (23). Open workflows are `pending`, and a build's revision is unavailable
  rather than borrowed (24). The budget's arithmetic is defined (25). No
  store ID is named (26).
- **Declined in part.** Finding 6 asked for the ten quiet minutes on every
  line. One function now decides finality for every writer (Decision 13), but
  a print-mode run's line is final when the harness's process has exited and
  its record is read, since a process that has exited writes nothing more;
  the quiet period answers a session's close inside a tool call, which a
  print run does not have. Finding 9 said the listing the supervisor serves
  omits `provider` and `session_key`; WeForge's city's own listing on
  2026-12-11 carried both, so the briefs keep reading them there, from a
  fixture reduced from a real listing, and take the finding's point on the
  lifecycle `state`.

A second review by Codex (GPT-6.1 Sol, high, read from its header) checked
the revision against the first review's findings, found sixteen answered and
nine in part, and did not approve on two new problems; all are taken. The
store keeps no history of a session bead's metadata, since a session bead is
a wisp, which Dolt does not version (checked on the city's store), so the
record's pass and the meter keep each session's keys and overrides as they
see them (Decision 10). The thirty-day horizon on revisiting a final line is
removed (Decision 13). Two runs of one prompt at once leave an orphaned run
unverified rather than guess. A session's provider and key are read from its
bead, which carries them, not from the listing; ready and a waiting prompt
are read from what the controller and the pack's watchers do on them. A
review is compared with the implementation steps closed before it, not every
step. agy's banner goes to standard error. The hand's shared prompt is named
from the pack's root. Codex's `signed-in` departure goes to the liaison
before part 1 is slung (Left to the Mayor).

A third, narrow review by Codex (GPT-6.1 Sol, high) found both of the second
review's problems and its partly answered findings answered but one, and did
not approve on two problems in Task 4.3's new evidence; all are taken. A
delivered prompt does not show that Gas City observed the session ready,
since the prompt is attached before launch and the readiness probe may fail
without failing the start, so the probe reads the controller's own record of
the observation or skips the item, never proves it from a proxy. Gas City's
interaction parser does not recognize agy's trust question, so the waiting
probe names a prompt the parser recognizes, and Task 5.4 settles agy's case
by a small patch or a declaration with its reason. A session's provider is
read from its bead, not the listing.
