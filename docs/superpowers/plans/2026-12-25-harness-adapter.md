# harness-adapter's common layer: implementation plan

Date: 2026-12-25. Slug: `harness-adapter`. Home: weforge-method, with one part
in weforge-commons.

**Spec:** `docs/superpowers/specs/2026-12-25-harness-adapter-design.md`
(weforge-method), cited as "the spec".

> **For agentic workers:** parts 11 and 12 are rig parts, built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each) from the
> inputs that `gc weforge-method derive` makes from this plan. Part 13 is a
> hand's or the Mayor's.

**Goal:** everything the pack knows of one coding harness is in one file, so
that WeForge moves between the companies whose models it runs on by editing the
city's table, and at most that file.

**Architecture:** `src/harness/mod.rs` holds one struct, `Harness`, whose fields
are the spec's ten items, and the list of harnesses. Claude Code, Codex and
Antigravity each have one file with one value of it. A field a file leaves out
is `NONE`'s. The pack's commands ask the value and no longer compare a name.

**Tech Stack:** Rust (`src/`, `tests/`); Markdown; Nix (`nix flake check`).

## The order

The feature's parts 1 to 10 are taken in the city's store by the plan of
2026-12-11, so these are numbered from 11.

| Part | The spec's | What | Waits on |
| --- | --- | --- | --- |
| | 1 | The city's line `allowance = "gemini"`, the Mayor's own, in no part here | nothing |
| 11 | 2 | weforge-method: the layer | workflow-deep-dive's part 5 |
| 12 | 3 | weforge-commons: ADR 0050 amended | part 11 |
| 13 | 4 | The delivery and the live proof | part 11, and the Mayor's line |

**workflow-deep-dive's part 5 merges first.** It rewrites the routes' proofs and
the newer-model check in `src/capacity/models.rs`, `routes.rs` and `readers.rs`,
which the layer moves. This plan was written against `main` at `c39e5462`, and
names what that part leaves by that part's own plan.

**The small form's parts 6 and 1 come after part 11,** and shrink:

- **Task 6.1** becomes `agents/hand-antigravity/`, `[providers.hand-antigravity]`
  in `pack.toml`, and the `hand` field of `src/harness/antigravity.rs`, with
  their tests. It touches no other source: the launcher, the fragment and the
  templates ask that field. The provider follows `hand-codex` and has no `args`,
  since `args = ["agy"]` would replace the builtin's own; the field says
  `program_given: false`. `tests/pack.rs` and `tests/hand.rs` list the hands.
- **Task 6.2** folds into 6.1 as its tests in `tests/hand_command.rs` and the
  line of the hand's help. `src/hand.rs` needs no change.
- **Task 1.1** closes. Task 11.1 here makes its fix and its tests.

The small form's part 5, the wake, goes on beside this and shares no file with
it.

## Its size

The source may grow by 450 lines and the tests by 400, and the spec's Completion
says why growth is what is counted. The layer's new lines were written out in full
in scratch, against the source of `c39e5462`, and counted. What they replace was
taken by reading the same source:

| | Lines |
| --- | --- |
| Lines written that do not stand in the source today | about 685 |
| Lines of today's dispatch by name that they replace, and that go | about 360 |
| Growth of the source | about 325, and about 400 once formatted and joined |

So the source's bound holds with little to spare. The tests were not written out,
and their bound is first tested at the build.

The contract is a struct of values because a trait would need about 130 lines
more for the same items, by estimate: three lines instead of one for each item
in each file.

The part goes back to its design where it passes either bound. Task 11.8 counts
both, before the part merges, in lines that are not blank:

```sh
# At a commit: the lines of the source without its tests, then all lines.
count() { d=$(mktemp -d); git archive "$1" src tests | tar -x -C "$d"
  find "$d/src" -name '*.rs' ! -path '*/tests/*' ! -name tests.rs -exec \
    awk 'FNR==1{t=0} /^#\[cfg\(test\)\]/{t=1} !t && NF' {} + | wc -l
  find "$d" -name '*.rs' -exec awk NF {} + | wc -l; rm -r "$d"; }
git fetch origin main && count "$(git merge-base origin/main HEAD)" && count HEAD
```

The first line's growth is the source's. The second's, less the first's, is the
tests'. The count starts at the commit of `main` that the branch last took in, and
not at the one the part began at. Whatever others cut or added on `main` meanwhile
is then on both sides, and only the layer's own changes are counted.

## Global Constraints

Every brief sends its worker here first. These bind every task.

- **What moves is unchanged.** In tasks 11.1 to 11.3 a function's body goes to
  its new file as it stands, and the present tests pass as they are. Only three
  kinds of edit are made to a present test: a path to a module that moved, a
  table that names Antigravity and now needs `allowance = "gemini"`, and an
  output this plan says changes. A unit test inside a source file moves with
  what it tests.
- **What a session is given at its start stays byte for byte the same** for
  Claude Code and Codex: the routes fragment, the launcher's arguments, and
  `policy run`'s arguments and environment. So does what the meter writes.
- **A move and a change are never in one commit.** A task that needs both makes
  two, the move first, so that a reviewer reads the first with
  `git show --color-moved` and the second alone (library record, 1).
- **No item for later.** `Harness` gains a field only with the caller that asks
  for it in the same task. Nothing is added because a harness offers it.
- **A harness's name is written in its own file alone.** Elsewhere code asks
  `harness::named`, `harness::hand_of` or, from task 11.4, `Table::runs_on`.
- **The live city is untouched.** No test or step runs `gc`, `bd`, `agy`,
  `claude` or `codex` against a real city, or reads or edits a harness's files on
  the host. Tests use the test double (`tests/support/`) and temporary
  directories.
- **Public text** names the feature by its slug and never by a store ID, names no
  home directory, and holds no prompt or answer from a harness's record and no
  credential.
- A new test is seen failing before its code is written. No test freezes the list
  of fields, a refusal's wording or a skill's text. No em-dashes.
- On Babbie `cargo` is the compute pool's client. Every task ends with
  `cargo test`, `cargo clippy --all-targets -- -D warnings` and
  `cargo fmt --check`, whatever else its `Verify:` names.

### Part 11: weforge-method, the harness layer

**Waits on:** workflow-deep-dive Part 5 merged

Seven tasks move and change the source, and the eighth brings the texts level.
Tasks 11.1 to 11.3 only move; tasks 11.4 to 11.7 each add one thing the spec
asks for. It is complete when it is merged, a harness's name decides nothing in
`src/` outside its own file but in the two places the names test gives, and both
bounds hold.

**Requirements**

1. The program's name, the directories left behind, the meter readers, whether a
   run is paid for, and the newer models are asked of `src/harness/`, one file to
   a harness (items 1, 7, 8, 9).
2. So are the start, the refused arguments, whether a command starts a session,
   and the hand (items 2, 3, 4, 10).
3. So are what the hooks tell and what a session ran (items 5, 6).
4. `harness` and `allowance` in `[providers.<name>]` say what a provider rests
   on, and a provider inside another's harness is routed, run, admitted and
   looked at as itself.
5. Antigravity's file answers items 2 to 6.
6. `policy look` takes the city's session id, works for every harness with a
   record, gives the meter's difference, and takes `--provider` for a run that
   left no line.
7. A person's hand, and an open one that comes to name a person, turn on whether
   a harness can be reached away from the terminal, and not on Claude.
8. One test keeps harness names in their files.
9. The ADR, the skill, the help, the reference, the roadmap and the factory's
   template say what is now true.

#### Task 11.1: the contract, with what the meters and the closes ask

**Covers:** 1

**Files:**
- Create: `src/harness/mod.rs`, `src/harness/claude.rs`, `src/harness/codex.rs`, `src/harness/antigravity.rs`
- Modify: `src/lib.rs`, `src/litter.rs`, `src/close.rs`, `src/close/hand.rs`, `src/close/sweep.rs`, `src/capacity/readers.rs`, `src/capacity/models.rs`, `src/capacity/table.rs`, `src/capacity/card.rs`, `src/capacity/harness.rs`, `src/capacity/routes.rs`, `src/policy/room.rs`, `src/policy/run.rs`, `src/hand.rs`, `tests/capacity_harness.rs`, `tests/product_free.rs`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`, and "The contract" in its
spec. This task moves code and changes no behavior but one: Antigravity's
program is `agy`.

`src/harness/mod.rs` is this, and later tasks add fields to it:

```rust
//! What the pack needs of a coding harness, and the harnesses it knows.
//!
//! Each harness is one file here. An item its file leaves out is `NONE`'s, and
//! the command that needed it says what is missing. A harness with no file
//! still takes the work that Gas City routes to it.

pub type Read = fn(&Env, &str, Utc, Option<Instant>) -> Result<Vec<Reading>, Failure>;

pub struct Harness {
    /// Gas City's name for its family, and the provider that is the harness itself.
    pub name: &'static str,
    /// The program that starts it.
    pub program: &'static str,
    /// The directories its sessions leave in a worktree.
    pub leaves: &'static [&'static str],
    /// The meter readers it provides, by the names the table uses.
    pub readers: &'static [(&'static str, Read)],
    /// Asks whether its allowance is used up, where a run past it is paid for.
    pub paid: Option<fn(&Env) -> Option<UsedUp>>,
    /// The family in one of its models' ids.
    pub family: fn(&str) -> Option<&str>,
    /// Its models newer than the table's.
    pub newer: Option<Newer>,
}

const NONE: Harness = Harness {
    name: "", program: "", leaves: &[], readers: &[],
    paid: None, family: |_| None, newer: None,
};

/// Every harness the pack knows.
pub static HARNESSES: [&Harness; 3] =
    [&claude::CLAUDE, &codex::CODEX, &antigravity::ANTIGRAVITY];

/// The harness of this name, or the one this program starts.
pub fn named(name: &str) -> Option<&'static Harness> {
    HARNESSES
        .into_iter()
        .find(|harness| name == harness.name || name == harness.program)
}
```

A harness's file is its value and the functions that value names:

```rust
pub static CODEX: Harness = Harness {
    name: "codex",
    program: "codex",
    leaves: &[".agents", ".codex"],
    readers: &[("codex-session-files", usage)],
    paid: Some(used_up),
    family: |id| Some(family(id)?.0),
    newer: Some(newer),
    ..NONE
};
```

Claude Code leaves `.claude`, reads `claude-oauth-usage`, and has a family and
newer models. Antigravity is `antigravity`, its program `agy`; it leaves
`.agents` and `.gemini` and reads `agy-usage`.

What moves, with its private helpers:

- From `src/capacity/readers.rs`: `claude`, `claude_get` and `claude_get_within`
  to `claude.rs`; `codex` and `codex_used_up` to `codex.rs`; `gemini` and `quota`
  to `antigravity.rs`. A helper two of them use stays and becomes `pub(crate)`.
  `CodexUsedUp` becomes `harness::UsedUp`. `read_within` keeps `none` and
  `credit-ledger` and asks `provided(name) -> Option<Read>`, which searches every
  harness's `readers`; `table.rs` refuses an unknown reader by the same function.
- From `src/capacity/models.rs`: the family parsers and the two list readers.
  workflow-deep-dive's part 5 leaves there `line_key` and `newer`, with one
  finding or one failure for each provider. Give `Newer` the signature that its
  code for one provider has. `models::newer`, `models::run` and `line_key` then
  go over `HARNESSES` and name none. A provider is asked for newer models only
  where it is the harness itself, since another company's list is not read there.

What asks instead of naming:

- `src/litter.rs`: `LITTER` becomes `names() -> BTreeSet<&'static str>`, `.gc` and
  every harness's `leaves`, each once. `only_litter` and the three closes ask it:
  `close.rs` tests a path's first part, and `close/sweep.rs` also writes the names
  into `.git/info/exclude`.
- `src/capacity/card.rs`: `, and a run would be paid` is said where the meter's
  provider has `paid`.
- `src/policy/room.rs`: `codex_allows(env)` becomes `allows(env, provider)`, which
  goes on where the harness has no `paid` or it answers none, and `room` asks the
  same of each provider. The messages keep their words with the provider's name
  in them. `run.rs` and `src/hand.rs` call it by its new name.
- `src/capacity/harness.rs`, `command`: the name after `builtin:`, or the
  provider's own, is looked up with `named` and its `program` taken; a name with
  no file stands as it is, and a `command` in `city.toml` still wins.
- `src/capacity/routes.rs`: the note on a command override in a proof's
  description is asked of each provider in the proof, with `burn::label` for its
  name, so that Codex's text does not change.

`tests/product_free.rs` allows `src/harness/`, "What the pack knows of each
harness", and loses each entry it then reports as allowing nothing.

New tests, in `tests/capacity_harness.rs`: Antigravity's command is `agy` from
its base and from its own name, and a `command` in `city.toml` is kept; a table
with no model on it says nothing where `agy` is absent; a configured one whose
version cannot be read still warns.

Verify: `cargo test`, clippy and fmt. `git show --color-moved` of the move shows
only moved bodies and the callers' lines.

- [ ] **Step 1: write the contract and the three values, move the bodies, turn the callers; run the present tests; commit `Put what the pack knows of each harness in its own file`.**
- [ ] **Step 2: see the new tests fail, give Antigravity its program; verify; commit `Read Antigravity's version from agy`.**

#### Task 11.2: the start, the refusals, the shell and the hand

**Covers:** 2

**Files:**
- Modify: `src/harness/mod.rs`, `src/harness/claude.rs`, `src/harness/codex.rs`, `src/policy/mod.rs`, `src/policy/run.rs`, `src/policy/shell.rs`, `src/policy/fragment.rs`, `src/policy/hands.rs`, `src/policy/program.rs`, `src/policy/admit.rs`, `src/policy/look.rs`, `src/capacity/table.rs`, `src/benchmark/reading.rs`, `src/wake/sweep.rs`, `src/launch.rs`, `src/hand.rs`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`. This task moves code and
changes no behavior. `src/harness/mod.rs` gains:

```rust
/// What a start carries beside its model.
#[derive(Default)]
pub struct Floor {
    pub env: Vec<(String, String)>,
    pub args: Vec<String>,
}

/// How a hand runs on a harness.
pub struct Hand {
    /// The pack's agent for it, whose provider has the same name.
    pub agent: &'static str,
    /// Whether a person can reach it away from the terminal.
    pub reachable: bool,
    /// Whether it can start without a record, on Gas City's defaults.
    pub defaults: bool,
    /// Whether the launcher's first argument is the program.
    pub program_given: bool,
    /// The first argument of a resume, which drops the floor's arguments.
    pub resume: Option<&'static str>,
    /// The arguments that name its session.
    pub titled: fn(&str) -> Vec<String>,
    /// Gas City's arguments with this model and effort in their place.
    pub with_model: fn(&[OsString], &str, &str) -> Vec<OsString>,
}

// In `Harness`, and in `NONE` as none, and as false of `starts_session`:
    /// What every start on a provider carries, to hold the agents its sessions
    /// start to the research tier.
    pub floor: Option<fn(&Table, &str, &Resolved) -> Floor>,
    /// The arguments that start it on a model and an effort.
    pub start: Option<fn(&str, &str) -> Vec<String>>,
    /// The id of the session a run starts, and whether the run must pass it.
    pub session_id: fn(&[OsString], &str) -> Option<(String, bool)>,
    /// The argument by which a run would choose its own model or effort.
    pub overrides: fn(&[&str]) -> Option<String>,
    /// Whether arguments start a session.
    pub starts_session: fn(&[&str]) -> bool,
    pub hand: Option<Hand>,
```

and `hand_of(template: &str) -> Option<(&'static Harness, &'static Hand)>`, which
matches a template's last part with `matches_role`, and two helpers the files
share: `flagged(args, flags)`, the first argument that is one of `flags` alone or
before an `=`, and `asks_only(args)`, a help or version query in first place.
`policy::quote` becomes `pub(crate)` for Codex's file.

| | Claude Code | Codex |
| --- | --- | --- |
| `floor` | the environment that `fragment::sections` and `run::launch` each build today, once | `codex_policy_args` |
| `start` | `--model`, `--effort` | `--model`, `-c model_reasoning_effort=<quoted>` |
| `session_id` | `claude_session` | none |
| `overrides`, `starts_session` | its half of `validate_arguments`; not `auth status` | its half; not `login status` |
| `hand` | `hand`, reachable, starts on defaults, program given, `--name` and `--remote-control` | `hand-codex`, neither, no program given, `resume` |
| `with_model` | its half of `launch::with_policy` | its half, with `set_codex_effort` |

The callers:

- `run.rs` looks the harness up once and names none. The floor's environment and
  arguments go before the start's, as Codex's do now. The research tier is
  resolved only where the harness has a `floor`: a provider on another may have no
  model there, and its run must not fail for it.
- `shell.rs`, `harness(command)` returns the harness whose `program` the command
  runs, where `starts_session` says yes, and `admit.rs` takes its `name`.
  Antigravity's commands pass, as now, until task 11.5 gives it that item.
- `fragment.rs`, `sections` writes for each harness with a `floor` the provider
  of its name: the section, `[providers.<name>.env]` where the environment is not
  empty, and the patch where the arguments are not. `DECLARED` becomes
  `declarable()`, the harnesses with a `floor`, in the list's order. `route_of`
  takes the hand's provider from `Hand::agent`.
- `launch.rs` asks `hand_of(GC_TEMPLATE)` for two things. Where that hand's
  `program_given` is false, it starts the harness's program with every argument.
  Where its `defaults` is false, it refuses a start without a record, in today's
  words with `burn::label(harness.name)`. Everything else, `policy_for`, `with_policy` and
  `arguments`, asks `named(program_name(program))`, since a start may have no
  `GC_TEMPLATE`, as in `tests/launch.rs`. `hands::for_launch` is given that
  harness's `name`, or the program's where no file has it. The floor's arguments
  go back where the first argument is `resume`'s, and the floor is resolved only
  then.
- `hands.rs` passes a stale record over where the hand starts on `defaults`.
- `is_hand_template` and `hand_base` go: `hand_of` answers both, in
  `benchmark/reading.rs`, `wake/sweep.rs`, `look.rs`, `program.rs` and `table.rs`
  too. `HAND` stays as the agent a city with no table starts.

`src/hand.rs` still chooses `claude` for a person, which task 11.7 changes; here
it takes the template from `Hand::agent`, with `weforge-method.` before it, and
refuses a provider with no hand.

Verify: `cargo test`, clippy and fmt.

- [ ] **Step 1: move the bodies and turn the callers; verify; commit `Ask each harness how it starts and what its hand is`.**

#### Task 11.3: what the hooks tell and what a session ran

**Covers:** 3

**Files:**
- Modify: `src/harness/mod.rs`, `src/harness/claude.rs`, `src/harness/codex.rs`, `src/policy/mod.rs`, `src/policy/admit.rs`, `src/policy/look.rs`, `src/policy/records.rs`, `src/policy/resolve.rs`, `tests/policy.rs`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`. This task moves code and
changes no behavior but the words of one refusal, given below.
`src/harness/mod.rs` gains:

```rust
/// What a message of a harness's hook tells the admission hook.
pub enum Act {
    /// A shell command is about to run.
    Shell,
    /// A workflow is about to run.
    Workflow,
    /// The agent tool is about to run.
    Agent,
    /// An agent ran, with what its line says.
    Ran(Value),
    /// A person changed the session's model.
    Switch,
    /// A session began, with its id and model.
    Start { session: Value, model: Value },
}

/// The words of a harness's agent tool.
pub struct AgentTool {
    pub kind: &'static str,
    pub effort: &'static str,
    /// The efforts it takes, lowest first.
    pub efforts: &'static [&'static str],
    /// Its names for the tiers' models, where it takes those and no ids.
    pub short_names: &'static [(Class, &'static str)],
    /// The model and effort that an agent type fixes itself.
    pub fixed: fn(&str, &Value, &Env) -> Result<(Option<String>, Option<String>), String>,
}

/// Reads what a session ran, given the agents the policy's log has for one.
pub type Records = fn(&Env, &str, &dyn Fn(&str) -> Vec<String>) -> io::Result<Option<Record>>;

// In `Harness`, and in `NONE` as none:
    /// What a message of one of its hooks tells.
    pub act: fn(&Value) -> Option<Act>,
    pub agent_tool: Option<AgentTool>,
    /// What a session ran, by the harness's own record.
    pub record: Option<Records>,
```

and `shared_act(event)`, for the two messages Claude Code and Codex send alike:
`PreToolUse` of `Bash`, and `SessionStart` with `session_id` and `model`.

- **Claude Code's `act`:** `Workflow` and `Agent` before their tools, `Ran` with
  `model` from `tool_response.resolvedModel` after `Agent`, `Switch` at
  `PreModelSwitch`, else `shared_act`. Its tool's words are `subagent_type` and
  `effort`, with `EFFORTS` and `SHORT_NAMES`, which moves here. `fixed` gives a
  `fork` the session's newest model (`fork_model`).
- **Codex's `act`:** `Agent` before a tool whose name ends in `spawn_agent`, `Ran`
  with `model`, `child` and `agent_path` at `SubagentStart`, else `shared_act`. Its
  words are `agent_type` and `reasoning_effort`, with `CODEX_EFFORTS`. `fixed` is
  the agent's own file (`codex_agent`).

`admit.rs` takes the first harness of the list whose `act` answers, and matches
on the act. Every line keeps its fields. `Start`'s line takes `session` and
`model` from the act, and its provider from `GC_PROVIDER` as now, never from the
harness that answered: Claude Code and Codex send that message alike, so the
first of them answers for both. `workflow` is given the harness that answered, for
its efforts, its short names and the provider where the environment names none.
`admit` puts what `fixed` gives into the
call before it judges it, for a type that is no kind of the pack's, as Codex's
file is put there today; a model it gave may be an id where a call may only use a
short name. A refusal of such a model now has the same words for a fork and a
file: the type's own model is too high, and the `weforge-method-<kind>` types are
named.

`records.rs` keeps the shapes and the readers both files share (`lines`,
`listing`, `text`, `time`, `plain`), as `pub(crate)`. `claude` and `codex` move,
each finding its own home directory from the environment. `look.rs` asks the
harness's `record`, and says that a harness without one keeps no record it reads.

`Resolved::short` has no reader outside three assertions in `tests/policy.rs`.
It goes with them, and `short_name` with it.

Verify: `cargo test`, clippy and fmt.

- [ ] **Step 1: move the bodies and turn the callers; verify; commit `Ask each harness what its hooks and its records say`.**

#### Task 11.4: the two keys, and a provider inside another's harness

**Covers:** 4

**Files:**
- Modify: `src/capacity/table.rs`, `src/capacity/burn.rs`, `src/capacity/assign.rs`, `src/capacity/routes.rs`, `src/policy/mod.rs`, `src/policy/room.rs`, `src/policy/resolve.rs`, `src/policy/fragment.rs`, `src/policy/run.rs`, `src/policy/admit.rs`, `src/policy/look.rs`, `src/policy/program.rs`, `src/policy/check.rs`, `src/policy/lead.rs`, `src/hand.rs`, `tests/policy_fragment.rs`, `tests/policy_launch.rs`, `tests/policy_run.rs`, `tests/policy_admit.rs`, `tests/policy_look.rs`, `tests/policy_room.rs`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`, and "The two keys" in its
spec, which says what follows from them and why.

**The keys.** `Provider` in `table.rs` gains `harness: Option<String>` and
`allowance: Option<String>`. `Table` gains `harness_of(provider) -> &str` and
`allowance(provider) -> &str`, each the provider's own name without its key, and
`runs_on(provider) -> Option<&'static Harness>`. `burn::account` goes:
`burn::room(rows, allowance, now)` is given the allowance, and `room.rs` and
`assign.rs` ask the table for it. Everywhere the source now calls
`harness::named` with a provider of the table, it calls `runs_on`, with three
exceptions. A hand, and the newer models with `line_key`, ask only the provider
that is the harness itself. Whether a run is paid for is asked of
`named(allowance)`, since another company's provider inside Codex spends none of
Codex's credits: `room::allows` is given `table.allowance(provider)` by `run.rs`
and `src/hand.rs`.

**The name a session is given.** Gas City gives a session its harness's family as
`GC_PROVIDER`. `policy::PROVIDER_ENV`, `WEFORGE_POLICY_PROVIDER`, carries the
provider's own name, and `policy::provider_in(env)` reads it first and
`GC_PROVIDER` where it is absent. `admit.rs` and `make_move` in `program.rs` read
the provider so. For an agent's or a workflow's call, the provider is the one the
environment names where it runs on the harness whose hook this is, else the
harness itself. The line of an agent that ran has the same provider, and
`children_of` in `look.rs` keeps the lines of the session's own provider in place
of Codex's.

**The fragment.** For each provider of the table whose `harness` is another name
and which the configuration has (`providers.names`), `sections` writes, after the
others, what is below. Gas City refuses a patch of a provider it does not have.

```toml
[[patches.providers]]
name = "example"
args_append = ["<the city's own>", "<the floor's>"]
[patches.providers.env]
WEFORGE_POLICY_PROVIDER = "example"
```

with the floor's environment beside the name, and `args_append` only where the
floor has arguments. The floor is at the provider's own research tier, and a
table with no model there is refused with the provider's name. A harness with no
`floor` or no file gets the patch with the name alone, and no tier is resolved.

The city's own arguments come first because Gas City lets a patch's `args_append`
replace the provider's list, while it merges the environment. They are
`[providers.<name>] args_append` in the city's own files, read without the
fragment: `resolve::city_start(city, fragment, provider)`, built on `city_files`,
returns that section's `command`, `args`, `args_append` and `env`. `Providers`
carries the `args_append` alone to `render`, as a `BTreeMap<String, Vec<String>>`
by provider, which `Providers::new` leaves empty and `program.rs`, `check.rs` and
`routes.rs` fill. `program::render` is given the city and the fragment's path for
it, by `apply` its own and by `ahead` in `lead.rs` its `copy` and `named`, or the
routes written ahead of a pack's move would lose those arguments.

**`mismatches`** passes an agent where any provider that lists its model has, by
`harness_of`, the harness the configuration gives the agent.

**`policy run`** starts such a provider with `city_start`'s command, else the
harness's program; then its `args` and `args_append`, then the policy's. Its
environment is the caller's, then the section's, then the policy's, with
`GC_PROVIDER` as the harness's name and `PROVIDER_ENV` as the provider's. It sets
`PROVIDER_ENV` for every provider, since a run started from such a session would
inherit the other's. A provider with no harness file is refused: it names the
harness and says the pack cannot start it.

Tests, with a made-up provider `example` on Claude Code that has a variable of
its own in `city.toml`, and `sample` on Codex that appends an argument:

- `policy_fragment`: both patches hold what is above, the appended argument
  before the floor's, and Claude's and Codex's sections are unchanged by them.
- `policy_launch`: an agent on either provider of one model is no mismatch, and
  an agent on a third harness is one.
- `policy_run`: `example` starts Claude's program on its own model with its
  variable, and `sample` keeps its argument; a run of `codex` from `example`'s
  session is given Codex's name; a provider on a harness with no file is refused.
- `policy_admit`: an agent that `example`'s session starts is admitted at
  `example`'s research tier. In `policy_look`, a session on `sample` finds the
  agent it started.
- `policy_room` and the unit test in `burn.rs` name `allowance = "gemini"`, and
  Antigravity's room is then Gemini's as before.
- A table that routes a kind to a provider on a harness with no file is applied,
  and the card, the meter and the policy check say no more of it than of a
  provider with no reader. A look at a session on it says that its harness keeps
  no record the look reads.

Verify: `cargo test`, clippy and fmt.

- [ ] **Step 1: the keys and the allowance, tests first; commit `Let the table say what a provider draws on`.**
- [ ] **Step 2: the harness key in the fragment, the run and the hook, tests first; verify; commit `Run another company's models inside a harness the pack knows`.**

#### Task 11.5: Antigravity's file

**Covers:** 5

**Files:**
- Create: `overlay/per-provider/antigravity/.agents/hooks.json`, `tests/fixtures/antigravity/transcript-single.jsonl`, `tests/fixtures/antigravity/transcript-recipe.jsonl`
- Modify: `src/harness/antigravity.rs`, `src/policy/mod.rs`, `src/policy/resolve.rs`, `src/policy/fragment.rs`, `src/capacity/table.rs`, `tests/policy_run.rs`, `tests/policy_admit.rs`, `tests/policy_look.rs`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`, "Antigravity's file" in
its spec, and `skills/harnesses/agy.md`. The value in
`src/harness/antigravity.rs` gains:

- **`start`**: `--model <id>`, and `--effort <effort>` only where the id does not
  name its own effort, since agy given both can take another model without
  complaint. `policy::carries_effort` becomes `effort_in(model) -> Option<&str>`,
  which gives the effort the id ends in, and its four callers ask `is_some()`.
- **`overrides`**: `--model`, `--effort` and `--settings`, whose value can name a
  model.
- **`starts_session`**: with a prompt flag (`-p`, `--print`, `--prompt`, `-i`,
  `--prompt-interactive`), yes, unless the word after it is `/usage`, the quota
  reading, which starts no turn. Without one, yes unless the command asks only for
  help or a version or names a subcommand of `agy --help` (1.5.20: `acp`,
  `agent`, `agents`, `changelog`, `conversations`, `help`, `install`, `mcp`,
  `mic-serve`, `models`, `plugin`, `plugins`, `remote-control`, `update`).
- **`act`**: `Start` alone. Its message is in camel case: `hookEventName` is
  `SessionStart`, with `conversationId`, `modelName`, `cwd` and `lastUserInput`.
  The hook runs once when a conversation begins and not when it is resumed. It
  runs for a subagent's conversation too, under the parent's environment, and
  there `lastUserInput` is empty: that one answers none, or a look by alias would
  find the subagent. A comment names ADR 0052 for why its hook before each tool is
  not used.
- **`record`**: the turns of
  `~/.gemini/antigravity-cli/brain/<id>/.system_generated/logs/transcript_full.jsonl`.
  Each line with a `model` is a turn, at `created_at`, with `effort_in` that model.
  No agents are given, since they run on their parent's model and no line admits
  them. A key that is no plain file name, and a missing file, is no record.

The hook file. Its group name is the pack's own, because Gas City merges the file
with its own by those names. The `echo` is there because agy asks a hook for a
JSON object on its standard output:

```json
{
  "weforge-policy": {
    "SessionStart": [
      { "type": "command", "command": "weforge-policy admit; echo '{}'", "timeout": 10 }
    ]
  }
}
```

The fixtures are copies of `agy-transcript-single.jsonl` and
`agy-transcript-recipe.jsonl` in
`docs/superpowers/builds/harness-adapter-plan/fixtures/`, which go when the
feature closes.

Tests: a run of `antigravity` starts `agy` with a model that carries its effort
and no `--effort`, and refuses each of the three flags; the shell hook passes
`agy models`, `agy --help` and `agy -p /usage`, and refuses `agy -p <words>`,
`agy --model <id> -p <words>` and `agy` alone; a conversation's start writes one
`session` line with its id, and a subagent's writes none; a look at that session
gives the models of each fixture.

Verify: `cargo test`, clippy and fmt, and `cargo test --test pack --test
product_free` for the overlay.

- [ ] **Step 1: tests first, then the file and the overlay; verify; commit `Run, admit and read back Antigravity as the other harnesses`.**

#### Task 11.6: the look joins a run to its step and its meter

**Covers:** 6

**Files:**
- Modify: `src/policy/admit.rs`, `src/policy/look.rs`, `src/policy/program.rs`, `tests/policy_look.rs`, `tests/policy_admit.rs`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`, and "What each run
reports" in its spec.

- **The city's id.** The `session` line gains `city_session`, from
  `GC_SESSION_ID`. The planning store names each step's session by it. `key_of` in
  `look.rs` takes it as it takes an alias: the newest `session` line of that
  `city_session` whose `run` is null, since a harness started by `policy run`
  inherits its caller's.
- **The meter.** Every look whose record was read ends with one more line. From
  the readings (`readings::load`) of the meter named as the provider's
  `allowance`, take the last at or before the first turn and the first at or
  after the last turn, agents' turns included. The line is
  `meter: at most <n> points of <allowance>'s week, from <a>% at <time> to <b>% at <time>`.
  `<n>` is never below 0, since a reading can fall by a point. Where no turn has a
  time, where one of the two is missing, where the first has no `resets_at`, or
  where that reset is not after the second reading, the line is
  `meter: unread: <why>`. "At most", because runs side by side draw on one meter.
- **A run that left no line.** `look <id> --provider <provider>` reads that
  provider's record of `<id>` itself, and gives `session:`, each `ran:` and the
  meter. It compares the model with nothing, and so says no finding and no count.

Tests in `tests/policy_look.rs`: a look by the city's id finds the session on
each of the three harnesses, and not the run it started; the difference of two
readings is given; none is given where the later reading is missing and where a
reset lies between; `--provider antigravity` reads a transcript with no line in
the log. In `tests/policy_admit.rs`: the line holds the id. A present test that
compares a look's whole output gains the meter's line.

Verify: `cargo test`, clippy and fmt.

- [ ] **Step 1: tests first, then the three changes; verify; commit `Look at a run by the city's id for it, with what its meter moved`.**

#### Task 11.7: a hand for a person asks what can be reached, and names stay in their files

**Covers:** 7, 8

**Files:**
- Modify: `src/hand.rs`, `src/harness/mod.rs`, `tests/hand_command.rs`, `tests/product_free.rs`, and any source the names test finds

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`, and "Leaving Claude" in
its spec.

A hand runs on the provider that is a harness itself:
`harness::hand_on(provider) -> Option<&'static Hand>` answers only for a provider
that is a harness's `name`. In `src/hand.rs`:

- `reachable(table, city)` gives the first provider of the table that has models
  and a reachable hand: `resolve::launch_provider`, whose `own` is
  `resolve::city_provider(city)`, empty where the city names none, then the others
  by name.
- `plan_start` chooses the provider before it resolves the kind, since `--move`
  must be judged on the provider the hand will have. That is the kind's own, its
  tie or else the city's. Where the hand is not `Works: alone` and that one has no
  reachable hand, it is `reachable`'s. Where that is none too, it stays the kind's
  own, `Started` carries `terminal_only`, and `start` prints that the hand can be
  reached only from a terminal, once the session has started.
- A provider with no hand is refused by name, as now.
- `check_recorded_kind` refuses an open hand whose charge now says
  `Works: with a person` where its own provider has no reachable hand and
  `reachable` has one. The message names the hand's provider and not Claude.

Tests in `tests/hand_command.rs`: with a table that has only Codex, a hand for a
person starts on it and says how it is reached, and an open one whose charge
comes to name a person is not refused; a kind on a provider whose harness has no
file is refused by that provider's name; the present cases stand.

**The names test**, in `tests/product_free.rs`, over what `shipped::files()`
gives: for each file under `src/` but `src/harness/`, no `name` or `program` in
`HARNESSES` stands in its printed text as a whole word, where a letter, a digit,
`_`, `-`, `.` or `/` beside it makes it part of a longer one. It allows
`src/city_move/`, which edits the files each harness keeps paths in, and
`src/packet/selector.rs`, which runs on the one harness whose confinement to
reading is verified, and gives those reasons. Where it finds a name, the code asks
the harness; a help text says `<provider>`. An entry of `ALLOWED` that then allows
nothing goes.

Verify: `cargo test`, clippy and fmt.

- [ ] **Step 1: the hand, tests first; commit `Choose a person's hand by what a person can reach`.**
- [ ] **Step 2: the names test, seen failing on a name put in by hand; verify; commit `Keep each harness's name in its own file`.**

#### Task 11.8: the records, and the whole part checked

**Covers:** 9

**Files:**
- Create: `docs/adr/<next>-each-harness-is-one-file-behind-what-the-pack-s-commands-ask.md`
- Modify: `docs/adr/0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-and-refused-at-the-harness-s-doors.md`, `skills/harnesses/SKILL.md`, `skills/harnesses/agy.md`, `commands/policy/help.md`, `commands/hand/help.md`, `docs/reference.md`, `docs/roadmap.md`, `factory/template/capacity.toml`

**Brief:** **Read first:** the Global Constraints of
`docs/superpowers/plans/2026-12-25-harness-adapter.md`, "The records" and "What a
move costs afterwards" in its spec, and `skills/documentation/SKILL.md`.

- **The ADR**, at the next free number: the pack's half of the harness contract
  is one file for each harness behind the items its own commands ask for, with no
  program of its own; a provider names its harness and its allowance; a harness
  with no file takes routed work through Gas City alone. It amends ADR 0052, whose
  sentence "a third harness has no hook" is corrected with a dated note:
  Antigravity has a hook before every tool, and the pack uses only the one at a
  session's start. An agent's call there names no model, and the agent runs on its
  parent's. A door on its shell would cost a hook before every command for a
  start of another harness that nobody has seen, and that `policy look` would
  show.
- **The harnesses skill** gains the table "What a move costs afterwards", for
  whoever takes a harness on or leaves one. A review through agy is run by
  `gc weforge-method policy run review --provider antigravity -- --mode plan
  --output-format json --print-timeout 40m -p "$PROMPT" </dev/null`, and the model
  that ran is read by `policy look <conversation id> --provider antigravity`, in
  place of the ways of its own the skill gives now. `agy.md` records, for 1.5.20,
  `SessionStart` and when it runs, and the hook before each tool, which the pack
  does not use, with the reason in one sentence and ADR 0052 named for the rest.
- **The help** of `policy` has the city's session id, the meter's line and
  `--provider` for the look, and says that `policy run` passes a provider's
  variables as `city.toml` writes them. The help of `hand` says how a person's
  hand is chosen.
- **`docs/reference.md`** has the two keys in its paragraph on the capacity table,
  and `factory/template/capacity.toml` shows both in its comments.
  `docs/roadmap.md` says what stands.

Verify: `cargo test`, clippy and fmt; then `nix flake check`; then the
count under "Its size" in the plan, whose figures the report gives beside the
bounds of 450 and 400.

- [ ] **Step 1: write the texts; run every check; commit `Record the harness layer`.**

### Part 12: weforge-commons, the harness contract's record

**Waits on:** Part 11 merged

ADR 0050 describes the first design. It is amended to the one that was built, by
that repository's own rules for an amendment. It is complete when it is merged.

**Requirements**

1. ADR 0050 says what stands and what went.

#### Task 12.1: amend ADR 0050

**Covers:** 1

**Files:**
- Modify: `docs/adr/0050-*.md`, and the index that repository keeps of it

**Brief:** Read `CONTRIBUTING.md` first, for how a decision is amended, and "The
records" in weforge-method's
`docs/superpowers/specs/2026-12-25-harness-adapter-design.md`. What stands: a
session runs on the harness its city names and keeps it for its life; the words
harness, allowance and family; the session's half in Gas City; a review counted
by the model its record shows. What goes: the nineteen items, the program and its
verbs, the refusal where a line is written, the waivers, and the three results of
verification. In their place it names weforge-method's ADR by its title.

Verify: that repository's own check, as its `CONTRIBUTING.md` names it.

- [ ] **Step 1: amend, check, commit `Amend the harness contract to the layer that was built`.**

### Part 13: weforge-method, the delivery and the live proof

**Waits on:** Part 11 merged

The Mayor's, or a hand's by the Mayor's charge, on the live city. It waits also
for the Mayor's line `allowance = "gemini"` in the city's `capacity.toml`,
without which Antigravity's room is no longer read from Gemini's meter. It is
complete when the proof's figures are on the feature's epic.

**Requirements**

1. The delivered pack runs the city as before.
2. One real review on each harness is read back with its model.
3. One dispatched build's step is joined to its model and its meter.

#### Task 13.1: deliver, and prove it on real work

**Covers:** 1, 2, 3

**Files:** none in the repository.

**Brief:** Read `docs/delivery.md` and `skills/harnesses/SKILL.md` first.

1. See `allowance = "gemini"` in the city's `capacity.toml`. Keep a copy of
   `routes.toml`. Move the pack by the delivery's own procedure.
2. `routes.toml` is the same as the copy but for what the pack's other changes
   account for. The policy check is level. `policy room review --author claude`
   names Antigravity where Gemini's meter has room.
3. As real reviews come up, run one by `policy run review` on each harness, each
   when its subscription has room and none as a paid run. Read each back with
   `policy look`.
4. From one build dispatched after the delivery, take the session that wrote a
   part and the one that reviewed it from its steps in the store, and look at each
   by that id. Note the models and the meter's lines on the epic.

Verify: the epic's note holds the three reviews' models and the two looks.

- [ ] **Step 1: deliver and compare.**
- [ ] **Step 2: note the proof as each run comes up.**

## Library

The library was consulted for one need: how to move working code behind a new
interface, and add behavior beside it, in steps that a reviewer can check. The
record holds the passage, at pentaxis93-library:
`citations/weforge-method/2026-12-25-harness-adapter.md`. The plan takes from it
that restructuring and new behavior are read apart (library record, 1), and so
tasks 11.1 to 11.3 only move. How thick the interface should be is answered by
the spec's own Library section. The record lists no correction to the catalogue.

## The outside review

Three readings, 2026-12-25, by Gemini 4 Neon (`gemini-4-neon-high`, as every step of
each run's own record shows), reading only. The first read `64da0a6c`, held the
elegance gate and found thirteen faults, five of them blocking. The second read
only the revision, `d58931ea`, found the five cured, and brought five more, two
of them blocking. Both said approvable after revision. The third read what changed
after that, to `d1e2af2d`, with the bound's new measure in it, and said
approvable. Its two minor findings are cured: a city that names no provider
(11.7), and a fetch before the count ("Its size"). Every finding is settled in the
task it concerns.

**The gate.** Three cuts are made: a table that repeated the spec's three claims,
a share of lines for each task, and what `Providers` carried beyond the appended
arguments. The fourth was to leave the reason for not using Antigravity's hook
before each tool out of `agy.md`. The Mayor had asked that the skill give it, so
one sentence of it stays; the comment in the source now only names the ADR.

**What blocked:**

| Round | Finding | Cured in |
| --- | --- | --- |
| 1 | The default for "starts a session" would have refused every `agy` command | 11.2 |
| 1 | Callers of what is renamed were missing from three tasks | 11.1, 11.2, 11.5 |
| 1 | A hand's template lost its prefix, and the launcher needed a variable its tests lack | 11.2 |
| 1 | A provider with no research tier could not be run | 11.2, 11.4 |
| 1 | A patch could name a provider the city does not have, and a look missed the agents of a provider inside Codex | 11.4 |
| 2 | The choice of a reachable provider was not given the city, which holds the last default | 11.7 |
| 2 | The routes written ahead of a pack's move would have lost a provider's own arguments | 11.4 |

One minor finding needed no change: the count under "Its size" puts seven source
lines of `src/lib.rs` with the tests, at both commits alike, so neither growth
moves.
