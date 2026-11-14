# A person's own pack: implementation plan

Date: 2026-11-14. Status: planned by its planning hand on 2026-11-14,
through one outside review's round (The review's round), for the Mayor's
approval. Slug: `personal-pack`. Home: weforge-method, the factory's
repository (weforge-commons ADR 0024). Work beneath the capability of the
same name, planned from the approved spec in this repository, as revised on
2026-11-14 from this plan's spike.

**Spec:** `docs/superpowers/specs/2026-11-14-personal-pack-design.md`

> **For agentic workers:** part 1 is a weforge-method rig part built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy, slung by
> the Mayor) from the build inputs `gc weforge-method derive` makes from
> this plan. A task's brief is its section here, and the part's prose holds
> what binds every task. Parts 2 to 4 are worked by a hand, the operator and
> the Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** a city's owner enables a pack of their own with one line, its
Mayor opens every start with the owner's charter and serves the owner's
strategy tool at the named strategy hooks by the tool's own instructions,
from the record and never waiting on it, and a city with no such pack holds
no trace of the feature; WeForge's own city runs it, with its operator's
pack and tool.

**Architecture:** part 1 adds to the WeForge pack, after
`factory-definition`'s part 2 has given the pack the Mayor's agent, the
template and the template's checks: the section of the Mayor's fragment,
rendered only when a pack defines `strategy-tool`; the program
`weforge-own-pack`, which runs `gc weforge-method strategy` (`start`, `owed`,
`served`) on one standing bead in the city's scope and the doctor check
`mayor-prompt`; an example of a person's own pack under the pack's
`assets/`, which is also the checks' fixture; a comment in the template's
`pack.toml`; the checks; and the documents. Part 2 adds the operator's entry
to the private pack in weforge-internal. Part 3 is the operator's adoption,
in their own record, of their tool's passage on the strategy hooks. Part 4
brings WeForge's city level: its `AGENTS.md`, two epics cleared of the
tool's name, the record begun and first served, and the proofs.

**Tech Stack:** Rust 1.98.1 in the pack's crate with its existing
dependencies and no new one (weforge-commons' ADR 0014); POSIX `sh` for the
command's and the doctor check's scripts; Nix flakes for the check; Gas
City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2 as the factory pins them.

## What the spike settled

Run on 2026-11-14, 07:55Z to 08:25Z, from Babbie, by this plan's session, in
a scratch city under `/var/mnt/scratch/personal-pack/plan/`, on the city's
pins and with the factory laid out as `factory-definition`'s spike laid it
out, the Mayor in the WeForge pack. The log, item by item with each command
and its result, is `/var/mnt/scratch/personal-pack/plan/results.md`, the
outputs under `spike/trace/` and the forms that worked under `spike/kept/`.
Every `gc` call ran under `env -i` with its homes, runtime and temporary
directories inside the spike; no supervisor ran, nothing was registered, and
the running city's supervisor and stores were the same processes at the end.

- **The slots (run).** With no pack defining a name, the prompt begins at
  upstream's first line and the fragment reads as it did without the
  section; with the example's two names, the charter and one blank line
  come first and the section renders after The handoff. **Settled:**
  Decisions "The slots".
- **A template that fails (run).** One that does not parse shows only as `gc:
  shared template "<file's base name>": ...` on standard error and its names
  stay undefined; one that fails when rendered shows as `gc: prompt template
  "<prompt's path>": ...` and the session gets the prompt file's unrendered
  text. `gc prime --strict` exits 0 for both and `--json` reports `ok`.
  **Settled:** Decisions "The doctor check".
- **A name defined twice (run).** Packs' fragments load in the order of
  their imports' binding names: an owner's pack bound under a name that
  sorts after `weforge-method` replaces the factory's text, one that sorts
  before it does not. **Settled:** the warning names the rule.
- **A hand's `gc prime mayor` (run).** From outside the city with a hand's
  environment, `gc prime mayor` prints the Mayor's prompt, charter and
  section in it; the hand's own prompt holds no section. **Settled:** the
  section's sentence on a hand.
- **An absent import directory (run, and read).** The whole city's
  configuration fails to load: `gc prime` without `--strict` gives Gas
  City's default worker prompt, `gc doctor` fails its own
  `expanded-config-load` and runs none of the WeForge pack's checks, a
  supervisor's start records `city_config_failed`, and a running
  supervisor's reload keeps its old configuration. `~` is not expanded, a
  relative path is read from the city, and a `file://` URL is a remote
  import. This contradicted the spec, which is revised in one statement
  (`32d8617`). **Settled:** the README's advice, Task 1.7.
- **The example under the pack's `assets/` (run).** Gas City does not load a
  pack under a pack's `assets/`, and `factory-definition`'s Task 1.4 copies
  `assets/` into the installed factory. **Settled:** Decisions "The example".

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **The slots.** The charter's line is `factory-definition`'s, as its plan
  is amended (the change's other hand, before that part 2 is slung): the
  pack's Mayor prompt opens with `{{- with templateFirst . "mayor-charter"
  }}{{ . }}{{ "\n\n" }}{{- end -}}`, then a comment `{{- /* ... */ -}}`, then
  upstream's first line. This plan tests it rendered. The fragment's section
  opens `{{- $tool := templateFirst . "strategy-tool" }}` and `{{- if $tool
  }}` on the line after The handoff's last paragraph, then one blank line and
  `### The operator's strategy tool`, renders the entry with `{{ $tool }}`,
  and closes with `{{- end }}` before the blank line that precedes `### The
  briefing`, the form the spike kept.
- **The program** is `weforge-own-pack`, one program for the feature:
  `src/own_pack.rs` with `src/own_pack/{state,hooks,check}.rs` and
  `src/bin/own_pack.rs`, a `[[bin]]` in `Cargo.toml`. Its modes are
  `strategy start`, `strategy owed`, `strategy served` and `check`. The
  city is `--city`, else `GC_CITY`, as `weforge-capacity` takes it. Every
  outside call goes through `src/process.rs` with `gc --city <city>`.
- **The command** is `commands/strategy/`: `run.sh` is `exec
  weforge-own-pack strategy "$@"`, and `help.md` states the forms:

  ```sh
  gc weforge-method strategy start [--since <time>] [--again --reason <text>]
  gc weforge-method strategy owed [--change <slug>] [--json]
  gc weforge-method strategy served --through <time> [<key>...]
  ```

  Times are UTC in RFC 3339 to the second. Exit `0` done; `1` a store could
  not be read, after which nothing is written; `2` invalid arguments or a
  refusal.
- **The standing bead** is the one open bead in the city's scope labelled
  `strategy`, a task at P2 titled `weforge: the record of what the operator's
  strategy tool has been served`. Its state is metadata, each value one
  string: `weforge.strategy.begun` and `weforge.strategy.before` (times);
  `weforge.strategy.done` (a JSON array of `{"key", "at", "as"}`, `as` one of
  `served` and `passed`, holding only entries whose record's time is at or
  after `before`); `weforge.strategy.pipeline` (a JSON object of each line's
  slug to its stage, absent until the first serving of `position`); and
  `weforge.strategy.changes` (a JSON object of each open change epic's slug
  to its `status`, `priority` and the sorted slugs of the change epics it
  depends on, as last served or passed over). A beginning again is a comment
  on the bead, `begun again at <time>: <reason>`. Nothing of any tool's
  content is on it.
- **A key** is `<target>:<hook>:<record>`: the target is the change's slug,
  or `city` for `position`; the record is a bead's ID, a comment's ID, a
  mail's ID, or for a change of an epic's fields or of the pipeline, the
  first 12 hex of the SHA-256 of its new value (by `sha256sum` through the
  process seam, as `src/wake.rs` takes one, since the crate has no hash
  dependency).
- **The reads.** All from the stores; the program reads no event log.
  `bd list --all --json -n 0` in the city's scope; `bd list --all
  --include-ephemeral --type message --json -n 0` there for mail; `bd
  comments <epic> --json` for each change epic whose `comment_count` is not
  zero and whose `updated_at` is at or after `before`, or every one for
  `--change`; and for `position`, the crate's own
  `capacity::pipeline::read` and `pipeline`, the functions the card prints
  from, so that the two agree and no `capacity.toml` is needed. A change
  epic is a bead of type `epic` with no parent that carries a label no other
  epic carries; its phase beads are its children labelled `phase:<name>`.
- **The strategy hooks' records.** For each change epic:
  - `change-opened`: the epic, at its `created_at`.
  - `spec-approved`: its `phase:brainstorm` bead's close, at its
    `closed_at`; `plan-approved`, its `phase:plan` bead's close.
  - `change-closed`: the epic's close when every phase bead beneath it is
    closed, at its `closed_at`.
  - `decision`, each a candidate: a comment on the epic, at its
    `created_at`; a proposal's bead (one with `weforge.escalation.proposal`)
    closed, at its `closed_at`, its target the change epic's slug among its
    labels or the city; and a mail whose `assignee` is `mayor` and whose
    `metadata.from` is a hand's alias (`weforge-method.<name>` or
    `<rig>/weforge-method.<name>`, other than the Mayor's), at its
    `created_at`, its target the change of the bead in the city's scope whose
    `weforge.charge.hand` is that alias (the slug it carries, or its change
    epic's when it is beneath one), else the `<name>` when a change epic
    carries it, else the city.
  - `course-changed`, each a candidate: a proposal's bead opened, at its
    `created_at`; the epic closed while a phase bead beneath it is open; and
    each change of the epic's `status` to `deferred`, of its `priority` or of
    the change epics it depends on, against `weforge.strategy.changes`, at
    the epic's `updated_at`.
  - `position`, the city's: owed when the pipeline's stages differ, in any
    line, from `weforge.strategy.pipeline`, and once when none is recorded,
    at the time of the read.

  Nothing else is listed: no task or part, no rig's bead, no workflow or
  order bead, no other phase bead's close, no metadata change such as a park
  or `weforge.capacity.hold`, no comment on a bead that is not a change
  epic, and no mail from an order, a wake, a build or the controller.
- **`owed`.** Lists every key whose record's time is at or after `before`
  and that `done` does not hold, oldest first, as `owed: <key> <time>
  <what>` or, for a candidate, `candidate: <key> <time> <what>`, after a
  first line `record: begun <time>, done before <time>` and before a last
  line `through: <time of the read>`. `<what>` is a few words read from the
  record (`epic made`, `brainstorm closed`, `comment by <author>`, `mail from
  <alias>`, `pipeline: <n> lines moved`), never its text. With no standing
  bead it prints `record: not begun; the Mayor begins it with gc
  weforge-method strategy start`, lists nothing and writes nothing. With
  two open beads labelled `strategy` it refuses, naming the count.
  `--change <slug>` lists every strategy hook of that change's whole record,
  whatever `done` and `before` hold and whether or not a bead exists,
  `course-changed` from the epic's present `status`, `priority` and
  dependencies as one record. `--json` prints one object with `begun`,
  `before`, `through` and `owed`, each entry `key`, `target`, `hook`,
  `record`, `at`, `what` and `candidate`.
- **`served`.** Reads the stores again; refuses a key that the listing at
  that moment does not hold, writing nothing; records each named key as
  `served`, and every candidate whose time is at or before `--through` and
  that it was not given as `passed`; leaves every other owed key as it was.
  When `position` is among the named keys, `weforge.strategy.pipeline`
  becomes the pipeline read; for each epic whose `course-changed` change is
  served or passed, its entry in `weforge.strategy.changes` becomes its
  present fields. It then moves `before` to the time of the oldest record
  still listed, or to `--through` when none is, never backwards, drops from
  `done` what lies before it, and writes the state in one `bd update` with
  each `--set-metadata`. It prints `served: <key>` and `passed: <n>`.
- **`start`.** Makes the standing bead with `begun` and `before` set to the
  time it is run or `--since`, `weforge.strategy.changes` from the epics as
  they are, and no pipeline, so that `position` is owed once. With an open
  bead it refuses, naming its `begun`; with `--again --reason <text>` it sets
  `begun` and `before` again, empties `done`, removes the pipeline, takes
  `changes` anew and comments the reason. A reason that names a store ID or
  a URL is refused, since the bead is public.
- **The doctor check** is `doctor/mayor-prompt/` (`weforge-method:mayor-prompt`,
  described `The Mayor's prompt renders whole from every pack the city
  imports`); `run.sh` is `exec weforge-own-pack check --city
  "${GC_CITY_PATH:?GC_CITY_PATH is not set}"`. The check runs `gc --city
  <city> prime --strict mayor`, its output discarded, and reads its
  standard error: each line beginning `gc: shared template "` is a template
  that does not parse, named by the import's binding and the file's base
  name, found among the imported packs' `template-fragments/` and
  `prompts/shared/`; a line beginning `gc: prompt template ` is a render
  that failed, named by each template name quoted after `executing` in it.
  Either is exit 2. It then reads the city's `pack.toml` imports and theirs,
  path sources only, each relative to its importing pack's directory, and
  takes each `{{ define "<name>" }}` (with or without `-`) in those
  directories: a pack whose directory is under the real path of
  `<city>/factory` is the factory's, every other pack and the city's own
  root are the owner's. A name both define, other than `mayor-charter`,
  `strategy-tool`, `city-facts` and `weforge-methodology`, is a warning,
  exit 1: `<owner's binding> defines <name>, which <factory's binding>
  defines; the binding that sorts last replaces the other`. Otherwise exit
  0, `the Mayor's prompt renders whole (<n> packs)`. The check prints no line
  of any template's text, nor the rest of Gas City's error line.
- **The example** is `assets/own-pack/`: `pack.toml` (`name = "own-pack"`,
  `schema = 2`); `template-fragments/mayor-charter.template.md`, defining
  `mayor-charter` as one placeholder line; `template-fragments/strategy-tool.template.md`,
  defining `strategy-tool`: the tool is the Markdown file `strategy.md`
  beside the pack's `pack.toml`, at `<the absolute path this pack is
  imported from>/strategy.md`, kept by its first section's rules, read
  before each serving; and `strategy.md`, whose first section, `How this
  file is kept`, says for each strategy hook what is written where, and
  whose other sections are the changes it holds by slug. It is a file, not
  a service or an outline, unlike the operator's. A city reaches it as
  `factory/packs/weforge-method/assets/own-pack/`, and an owner copies it to
  a directory of their own.
- **The template's comment.** `factory/template/pack.toml`, after the
  factory's imports: `# A person's own pack is imported here, by an absolute
  path, under a binding of the owner's: see "A person's own pack" in the
  factory's README.`
- **The record** is ADR 0028, proposed beside the spec and already in the
  series; Task 1.7 keeps its number unless another record took it at the
  build, and adds the spike's consequence.

### Part 1: weforge-method, the factory's side of a person's own pack

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 1.1 to 1.7 in that order, slung after
`factory-definition`'s part 2 has merged, `nix flake check` at publish's
preflight. The part is done when the fragment's section, the program with
its command and doctor check, the example, the template's comment, the
checks and the documents are on `main`.

What binds every task, since each brief is read alone:

- The spec is `docs/superpowers/specs/2026-11-14-personal-pack-design.md`
  and this plan's Decisions, in
  `docs/superpowers/plans/2026-11-14-personal-pack.md` on `main`, carry the
  forms each brief names. A brief that changes a file names its change by
  content, and the task applies it to the text it finds, since
  `factory-definition`'s parts change the same files.
- The factory names no tool. No file this part writes names a person's
  tool, a product, a service, a host or a person, and the example is a
  Markdown file. Nothing of the operator's charter or entry is in this
  repository, and no test or fixture reads weforge-internal.
- A city with no pack of its owner's renders a Mayor's prompt with no
  charter, no section and no word of the feature.
- Every bead, mail, patch, commit message, report and fixture is public
  text: it names the change by its slug, `personal-pack`, never by a store
  ID, and carries no secret.
- Commit subjects are one imperative sentence with no prefix. No em-dashes.
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode), in `tests/doctor.rs`'s and `tests/capacity_pipeline.rs`'s
  style; fragment and document tests read the text and assert phrases, in
  `tests/fragment.rs`'s style. Each task runs the tests it names, with
  `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where
  it touches Rust, and `nix build .#checks.x86_64-linux.<check>` where it
  touches Nix. On Babbie set
  `CARGO_TARGET_DIR=/var/mnt/scratch/personal-pack/target`; `nix flake
  check` is started detached and read from its log's end.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

**Requirements**

1. The Mayor's fragment holds the section on the operator's strategy tool,
   after The handoff, rendered only when a pack defines `strategy-tool`,
   with the entry, every strategy hook and the duties the spec gives it.
2. `gc weforge-method strategy start` makes the one standing bead in the
   city's scope and begins the record, and refuses a second.
3. `gc weforge-method strategy owed` lists each owed strategy hook once from
   the stores, marks the candidates of `decision` and `course-changed`,
   never lists the frequent records, lists a change's whole record with
   `--change`, and with no standing bead lists nothing and writes nothing.
4. `gc weforge-method strategy served` records the named strategy hooks and
   passes over the listing's other candidates up to a time, keeps a hook
   left owed listed, and makes `position` owed when a stage differs from the
   pipeline last served.
5. A doctor check renders the Mayor's prompt as a start would, fails on a
   template that does not parse or a render that fails, and warns on a
   name a person's pack shares with the factory's packs.
6. The example of a person's own pack ships in the installed factory, the
   template's `pack.toml` says where an owner's import goes, and the checks
   show the Mayor's prompt free of the feature with no pack and opening
   with the charter and the section with the example.
7. The README states the public surface and how an owner makes and enables
   a pack, the roadmap and the delivery document name the feature, and the
   record states the spike's consequence.

#### Task 1.1: the fragment's section on the operator's strategy tool

**Covers:** 1

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

The spec's "The fragment's section", whose text the task may tighten and
may not extend in meaning; Decisions "The slots". Insert the section after
The handoff and before The briefing, wrapped as the Decisions give it so
that with no `strategy-tool` the fragment renders exactly as it does
today. Its text, in the fragment's voice: the operator keeps what they make
of the work in a tool of their own, and says of it: the entry; the stores
stay the record of what happened and the tool holds what the operator makes
of it; serve the tool at the strategy hooks below, each by the tool's own
instructions for it, which the words above say how to find; interpret
nothing of the tool; where its instructions say nothing of a strategy hook
there is nothing to do. Then a table of the seven strategy hooks, each name
in backticks with what happened in the city, from the spec's table's
second column: `change-opened`, `spec-approved`, `plan-approved`,
`decision`, `course-changed`, `change-closed`, `position`. Then: at every
seam run `gc weforge-method strategy owed`; where it says the record is not
begun, begin it with `gc weforge-method strategy start`; serve each
strategy hook it lists and read the result back, then record what was
served with `gc weforge-method strategy served --through <the listing's
through time>`; which decisions and course changes are consequential is
the Mayor's to judge, and the same call passes over the rest. The two
states of `change-opened`, as the spec gives them, with the brief standing
on its own. How to serve is the Mayor's: a subagent of its own spares its
context and reaches only what its session reaches; a hand is a session of
its own, for when the Mayor's cannot reach the tool: record its charge on
the standing bead, and have it read this section with `gc prime mayor`,
since a hand's prompt does not hold it; the charge, the hand's notes and its
closing mail name changes by slug and strategy hooks by name, and hold
nothing of the tool, no word of its content and no identifier of its own.
The city never waits for the tool: if it cannot be reached, open the change
from what the operator said, record nothing as served, say once in the
briefing that the tool is out of reach and what is owed, and go on; the
command lists the same strategy hooks at the next seam. Nothing the tool
holds is copied into the city's scope, which is public. The section says
"the operator", as the fragment does, and names no tool, product or host.

Tests in `tests/fragment.rs`: `the_strategy_section_is_rendered_only_when_a_pack_defines_the_tool`
(the opening and closing actions as the Decisions give them, with the
heading between them, after The handoff's text and before `### The
briefing`); `the_section_names_every_strategy_hook` (the seven names, each
once in the table, in the spec's order); `the_section_runs_the_command_at_every_seam`
(`strategy owed`, `strategy start`, `strategy served`, `--through`);
`the_section_serves_change_opened_in_both_states`;
`the_section_lets_a_hand_read_it_with_gc_prime_mayor`;
`the_city_never_waits_for_the_tool`;
`nothing_the_tool_holds_is_copied_into_the_city_s_scope`;
`the_section_names_no_tool` (no URL, no path, no `mcp`, and none of the
fragment's existing tests' forbidden names).

Verify: `cargo test --test fragment --test template_free`.

Commit: subject `Give the Mayor's fragment a section on the operator's strategy tool, rendered only when a pack defines one`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the section.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.2: `weforge-own-pack` and `strategy start`, on the standing bead

**Covers:** 2

**Files:**
- Create: `src/own_pack.rs`, `src/own_pack/state.rs`, `src/bin/own_pack.rs`, `commands/strategy/run.sh`, `commands/strategy/help.md`, `tests/strategy.rs`
- Modify: `src/lib.rs`, `Cargo.toml`, `README.md`, `docs/delivery.md`, `docs/roadmap.md` (each list of the pack's programs), `tests/pack.rs` if it counts the programs

**Brief:**

The program and its first form (the spec's "The command" and "The state";
Decisions "The program", "The command", "The standing bead", "`start`").
`src/own_pack/state.rs` reads and writes the standing bead's state: `find`
lists `bd list --label strategy --status open --json -n 0` in the city's
scope and returns none, one or a refusal for more than one; `State` holds
`begun`, `before`, `done`, `pipeline` and `changes` as the Decisions give
them, parsed from and written to the bead's metadata, an unreadable value
being a refusal that names the key. `strategy start` as the Decisions say,
the epics' fields read with `bd list --all --json -n 0`. `commands/strategy/run.sh`
and `help.md` as the Decisions give them; the help describes all three
forms, the state, the keys, what is listed and what never is, the exit
codes, and that the command calls no tool and knows of none. Add
`weforge-own-pack` to each list of the pack's programs in `README.md`,
`docs/delivery.md` and `docs/roadmap.md`, as `tests/pack.rs` requires,
changing each count in words to match.

Tests in `tests/strategy.rs`, with the test double in answers mode:
`start_makes_the_standing_bead_with_the_time_it_is_run`;
`start_since_sets_an_earlier_time`;
`start_makes_no_second_bead` (an open bead: exit 2, naming its `begun`, and
no `bd create` call); `start_again_with_a_reason_moves_the_time_and_comments_it`;
`start_again_without_a_reason_is_refused`;
`a_reason_naming_a_store_id_is_refused`;
`two_standing_beads_are_refused`; `an_unreadable_state_names_its_key`;
`start_takes_the_epics_fields_and_no_pipeline`.

Verify: `cargo test --test strategy --test pack`.

Commit: subject `Add weforge-own-pack and gc weforge-method strategy start, which begins the record on one standing bead`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the state, `start`, the binary, the command and the lists.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.3: `strategy owed`, the strategy hooks read from the stores

**Covers:** 3

**Files:**
- Create: `src/own_pack/hooks.rs`, `tests/fixtures/strategy/`
- Modify: `src/own_pack.rs`, `commands/strategy/help.md`, `tests/strategy.rs`

**Brief:**

What is owed, from the record (the spec's "The strategy hooks" and "The
command"; Decisions "A key", "The reads", "The strategy hooks' records",
"`owed`"). `src/own_pack/hooks.rs` turns the city scope's listing, the
mail's listing, the epics' comments and the pipeline into `Hook { key,
target, hook, record, at, what, candidate }` by the Decisions' rules, as a
function of those listings alone, so that its tests need no process.
`strategy owed` reads them, compares with the state, and prints as the
Decisions say; `--json` and `--change` as they say. A read that fails is
exit 1 with nothing printed but the line naming the scope, since a partial
listing would let `served` pass over what it never showed.

Fixtures in `tests/fixtures/strategy/`: a city listing with two change
epics and their phase beads, a proposal, a part and tasks, a workflow bead,
an epic with a park's and a hold's metadata, the standing bead and an
arc's epic; their comments; mail from a hand, from the controller, from an
order and from a build. Tests in `tests/strategy.rs`:
`each_strategy_hook_is_listed_once`;
`a_hook_served_or_passed_over_is_not_listed_again`;
`a_hook_before_the_record_s_start_is_not_listed`;
`decisions_and_course_changes_are_candidates`;
`a_comment_on_an_arc_s_epic_or_a_standing_bead_is_not_a_candidate`;
`mail_from_a_hand_is_a_candidate_and_from_an_order_a_wake_or_a_build_is_not`;
`a_hand_s_mail_is_the_change_its_charge_names`;
`an_epic_closed_with_a_phase_open_is_a_course_change_and_not_a_close`;
`a_change_of_priority_deferral_or_dependency_is_a_course_change`;
`a_task_transition_a_park_one_part_s_merge_and_a_hold_for_pace_are_never_listed`;
`change_lists_a_change_s_whole_record_with_no_bead`;
`no_standing_bead_lists_nothing_and_writes_nothing` (no `bd update` or
`bd create` call); `an_unreadable_scope_lists_nothing`;
`the_listing_holds_no_tool_and_no_text_of_a_record` (no comment's or
mail's body in the output).

Verify: `cargo test --test strategy`.

Commit: subject `Add gc weforge-method strategy owed, which lists the strategy hooks the stores hold that are not yet served`.

- [ ] **Step 1: write the fixtures and the tests**; expected: fail.
- [ ] **Step 2: write the hooks and `owed`.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.4: `strategy served`, and `position`

**Covers:** 4

**Files:**
- Modify: `src/own_pack.rs`, `src/own_pack/state.rs`, `src/own_pack/hooks.rs`, `commands/strategy/help.md`, `tests/strategy.rs`

**Brief:**

What the Mayor served is recorded, and the rest of a listing passed over
in the same call (the spec's "The command" and "The state"; Decisions
"`served`", and the rule of `position`). `strategy served` as the Decisions
say, its write one `bd update` of the standing bead. `position` is read
with `capacity::pipeline::read` and `pipeline`, each line's slug with its
stage's name as the card's `--json` prints it.

Tests in `tests/strategy.rs`: `served_records_the_named_hooks`;
`one_call_passes_over_the_rest_of_a_listing_s_candidates`;
`a_candidate_after_the_through_time_stays_listed`;
`a_hook_left_owed_while_later_ones_are_served_stays_listed` (a
`change-opened` not named while a later `spec-approved` is; `before` stays
at its record's time);
`before_moves_to_the_oldest_record_still_listed_and_never_back`;
`an_unknown_key_is_refused_and_nothing_is_written`;
`an_unreadable_scope_writes_nothing`;
`position_is_owed_once_when_none_is_recorded`;
`position_is_owed_when_a_stage_differs_from_the_pipeline_last_served`;
`a_served_position_records_the_pipeline`;
`a_passed_course_change_takes_the_epic_s_fields`;
`the_pipeline_is_the_card_s` (the stages for the fixture equal what
`capacity::pipeline::pipeline` gives the card).

Verify: `cargo test --test strategy --test capacity_pipeline`.

Commit: subject `Add gc weforge-method strategy served, which records what the Mayor served and passes over the rest of a listing`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `served` and `position`.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.5: the doctor check `mayor-prompt`

**Covers:** 5

**Files:**
- Create: `src/own_pack/check.rs`, `doctor/mayor-prompt/{doctor.toml,run.sh,help.md}`, `tests/fixtures/own-pack/{noparse,norender,collide}/`
- Modify: `src/own_pack.rs`, `tests/doctor.rs`

**Brief:**

The guard for a person's pack that cannot render (the spec's "What a faulty
pack can do"; Decisions "The doctor check"; this plan's spike, items 2 and
3). `weforge-own-pack check` and the check's files as the Decisions give
them, `run.sh` in `doctor/models-current/run.sh`'s manner. `help.md` says
what each failure means and what to do: a template that does not parse
drops the charter or the entry with no other sign; a render that fails
gives the Mayor its prompt file's unrendered text at its next start; a
shared name replaces the factory's text when the owner's binding sorts
after the factory's; and that an import whose directory is absent stops
the city's load before this check can run, which Gas City's own
`expanded-config-load` reports. The fixtures are three packs of one or two
template files each: one that does not parse, one whose `strategy-tool`
calls an undefined template, one that defines `weforge-method-mayor`; the
Nix check of Task 1.6 imports them.

Tests in `tests/doctor.rs`, the double answering `gc --city <city> prime
--strict mayor` with the standard error the spike recorded and the city a
temporary directory holding `pack.toml`, a `factory` link and the packs:
`a_whole_prompt_passes`; `a_template_that_does_not_parse_fails_naming_its_pack_and_file`;
`a_render_that_fails_fails_naming_the_templates`;
`no_template_text_is_printed` (the double's error line carries a marker
string; the output never holds it);
`a_shared_name_warns_naming_both_bindings`;
`the_four_slots_never_warn`; `the_city_s_own_fragments_are_the_owner_s`;
`a_city_with_no_pack_of_its_owner_s_passes`.

Verify: `cargo test --test doctor`.

Commit: subject `Add the mayor-prompt check, which renders the Mayor's prompt as a start would and names a person's pack that breaks it`.

- [ ] **Step 1: write the fixtures and the tests**; expected: fail.
- [ ] **Step 2: write the check.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.6: the example pack, the template's comment and the checks of a city

**Covers:** 6

**Files:**
- Create: `assets/own-pack/{pack.toml,strategy.md}`, `assets/own-pack/template-fragments/{mayor-charter,strategy-tool}.template.md`, `nix/checks/own-pack.nix`, `tests/own_pack.rs`
- Modify: `factory/template/pack.toml`, `flake.nix`, `tests/template.rs`, `tests/doctor.rs` (the `factory-remainder` check's tests)

**Brief:**

The example a stranger copies, which is also the checks' fixture (the
spec's "The example pack", "Enabling a pack" and "The checks"; Decisions
"The example", "The template's comment"). Write the example as the
Decisions give it, its placeholder charter one line, its `strategy.md`'s
first section naming each of the seven strategy hooks once, and add the
comment to `factory/template/pack.toml`. Add `checks.x86_64-linux.own-pack`
in `nix/checks/own-pack.nix`, made as `checks.x86_64-linux.template` makes a
city (the same stand-in factory linking `packs`, `template` and
`defaults`, the same environment and Dolt identity, `gc init --from
city/factory/template/claude --skip-provider-readiness --no-start city`),
with the programs' package on `PATH`, then:

- with no pack of an owner's, `gc --city city prime --strict mayor`'s
  output begins with the first line of upstream's template in the pack's
  Mayor prompt, read from that file, and holds none of `charter`,
  `strategy`, `### The operator's strategy tool` and the example's
  placeholder charter, and `weforge-own-pack check --city city` exits 0;
- with `[imports.own-pack]` added to `city/pack.toml`, `source` the
  absolute path of `city/factory/packs/weforge-method/assets/own-pack`:
  the output's first line is the example's charter, then one blank line,
  then upstream's first line, and the section holds the example's entry and
  each of the seven names; the check exits 0;
- with that import replaced in turn by each of Task 1.5's fixtures, the
  check exits 2, 2 and 1, its first line naming the failure;
- the store processes the check started are stopped before it ends.

Tests: in `tests/own_pack.rs`, `the_example_is_a_pack_that_defines_exactly_the_two_names`,
`the_example_s_charter_is_one_line`, `the_example_s_tool_says_how_it_is_kept_for_every_hook`
(the names equal the fragment's table's), `the_example_names_no_tool_host_or_person`,
`the_example_lies_where_the_installed_factory_copies_it` (under `assets/`);
in `tests/template.rs`, `the_template_s_pack_toml_says_where_an_owner_s_pack_is_imported`;
in `tests/doctor.rs`, `an_owner_s_import_is_never_named_by_factory_remainder`.

Verify: `cargo test --test own_pack --test template --test doctor --test template_free`, `nix build .#checks.x86_64-linux.own-pack`.

Commit: subject `Ship an example of a person's own pack, say in the template where one is imported, and check a city's Mayor with and without it`.

- [ ] **Step 1: write the tests and the check**; expected: fail.
- [ ] **Step 2: write the example and the comment.**
- [ ] **Step 3: test and build the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.7: the README's section, the roadmap, the delivery document and the record

**Covers:** 7

**Files:**
- Modify: `README.md`, `docs/roadmap.md`, `docs/delivery.md`, `docs/adr/0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md`, `tests/own_pack.rs`, `tests/template_free.rs`

**Brief:**

The public surface, stated where a person who installs the factory reads
(the spec's "The surface and its versions", "Enabling a pack" and "What a
faulty pack can do", as revised from the spike). The README gains `## A
person's own pack`, after the section that says how a city is made: what
a person's own pack is and that a pack may take either template or both;
the two template names, where each is rendered, and that each renders
nothing when no pack defines it; the seven strategy hooks with what happened
in the city at each, the list the fragment holds; that the pack's own words
say what is done at each, the factory interprets none of them, and a tool
whose instructions say nothing of a hook has nothing to do; how to make
one, by copying `factory/packs/weforge-method/assets/own-pack/` to a
directory of the owner's and editing it; how to enable it, one
`[imports.<binding>]` line in the city's own `pack.toml` with `source` an
absolute path, which no upgrade rewrites and removing turns off; that the
Mayor reads a change to the pack at its next start; to run `gc doctor`
after changing the pack, and what `weforge-method:mayor-prompt` reports; to
choose a binding and template names that the factory's do not use; that an
import whose directory is absent stops the whole city from loading, so the
line is removed before the pack is moved or removed, and that `~` is not
expanded and a relative path does not resolve in a copy of the city; that
the Mayor begins the record with `gc weforge-method strategy start`; the
rules of ADR 0028 on names and versions; and that a city with no such pack
is whole. `docs/roadmap.md`'s current capabilities gain the feature in one
item. `docs/delivery.md` says that the section and the check reach a city
with the pack and a Mayor at its next start, and that the city's part of
`personal-pack` waits on the program's delivery. ADR 0028 keeps its number
unless another record took it at the build, then the next free one with
every link brought level; it stays Proposed, and its Consequences gain:
an import whose directory is absent stops the city's load before the pack's
check can run, which Gas City's own check reports; the program is
`weforge-own-pack` and the check `mayor-prompt`.

Tests: in `tests/own_pack.rs`, `the_readme_states_the_two_templates_and_every_hook`
(the README's names equal the fragment's table's and the help's),
`the_readme_says_to_import_by_an_absolute_path_and_run_the_doctor`,
`the_readme_says_what_an_absent_directory_does`; `tests/template_free.rs`
reads the README's section `## A person's own pack` with the patterns it
holds for the pack's text.

Verify: `cargo test --test own_pack --test template_free --test links --test pack`, then `nix flake check` detached with its log under `/var/mnt/scratch/personal-pack/`.

Commit: subject `State a person's own pack in the README, the roadmap and the delivery document, and record what an absent import does`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the documents and the record's consequence.**
- [ ] **Step 3: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: weforge-internal, the operator's entry beside the charter

Repository weforge-internal, private, default branch `main`, branch
`personal-pack-internal`, which the hand's command makes. Not a rig: a hand the Mayor starts with `gc
weforge-method hand city personal-pack-internal --repo
~/src/weforge-internal`, charged once the operator has adopted the entry's
text in their own record. Its beads are made beneath the change's epic in
the city's scope, as CONTRIBUTING's planning moment says for a repository
that is not a rig. It waits on nothing else. Done when the branch is merged
by the Mayor's form for a hand's branch.

The entry and the charter are private: nothing of either goes into a bead,
a mail, a commit message or this plan's repository, and the hand's notes
name files by path and the change by slug.

**Requirements**

1. The private pack defines `strategy-tool` beside `mayor-charter`, its text
   copied whole from the entry the operator adopted, and the repository's
   README says the pack holds both.
2. `mayor-craft`'s spec says that its non-goal of a place for a charter in
   the public factory is superseded.
3. The reference of search terms for the operator's own record keeps only
   the tool's name and the pattern of its identifiers.

#### Task 2.1: the entry beside the charter, and the README's line

**Covers:** 1

Copy the entry the operator adopted, whole and unchanged, from the
operator's own record beneath the capability's item, into
`pack/template-fragments/strategy-tool.template.md` as `{{ define
"strategy-tool" }}...{{ end }}`, beside `mayor-charter.template.md`, its
first and last lines the actions alone. The repository's README, where it
describes `pack/`, says that the pack holds the Mayor's charter and the
entry of the operator's strategy tool, which the factory's Mayor prompt
renders, and names neither's text. Commit with a subject that names no word
of either.

Verify: in a scratch city made as this plan's spike made one, under
`/var/mnt/scratch/personal-pack/internal/`, with the pack imported by its
absolute path and the factory's section present (part 1's fragment, or the
spike's kept form before part 1 merges), `gc prime --strict mayor` prints
no `gc: shared template` line and its section holds the entry; the
scratch city is removed after; `git grep -c` over weforge-internal for the
entry's first sentence finds the one file.

#### Task 2.2: the line on `mayor-craft`'s spec

**Covers:** 2

`docs/superpowers/specs/2026-11-13-mayor-craft-design.md` gains one line
beside its non-goal "a place for a charter in the public factory": it is
superseded by the operator's decision of 2026-11-14 in the change
`personal-pack`, by which the place is the factory's and public and the
words stay private, with the path of `personal-pack`'s spec in
weforge-method. No other word of the spec changes.

Verify: `git diff` shows the one added line and nothing else in that file.

#### Task 2.3: the search terms cut to the name and the identifiers

**Covers:** 3

`operations/public-search-terms.md`, where it lists terms for references to
the operator's own record, keeps the tool's name and the pattern of the
tool's identifiers and drops the general words for the record's form, by
the operator's reading of 2026-11-14, which the line cites. Then the hand
commits, pushes with `git push -o no-sync rad
refs/heads/personal-pack-internal:refs/heads/personal-pack-internal`, and mails the Mayor once with
`--notify`, naming the branch, the three commits by subject and the
verification's results.

Verify: the terms that remain, run over this plan's repository at its
merge, find nothing in the spec or this plan; the hand records the count,
not the terms, in its note.

### Part 3: the operator's own record, the passage on the strategy hooks

The operator's, in their own record, which is private. No bead: a line on
the change's epic records that it is done, in the Mayor's words and naming
nothing of the record. It waits on nothing.

**Requirements**

1. The operator's tool's instructions hold a short passage that says, for
   each strategy hook, which of the tool's existing rules apply when the
   city's Mayor serves it, and the entry the private pack will define is
   adopted, both from the drafts in the operator's own record.

#### Task 3.1: the passage adopted, and the entry

**Covers:** 1

The operator reads the two drafts written for them in their own record
beneath the capability's item, the passage for their tool's instructions
and the entry, and adopts or changes each there. The Mayor records on the
change's epic, as its own call with the operator's word, that both are
adopted, with the date and no word of either, and then charges part 2's
hand.

Verify: the epic holds the comment; the operator's word is recorded before
part 2's hand is charged.

### Part 4: weforge, the city: its files, its record begun, and the proofs

Repository weforge, the city at `~/cities/weforge`, default branch `main`,
branch `personal-pack-city`, which the hand's command makes, and the city's
scope. The Mayor's: Task 4.1's files
are written by a hand the Mayor starts with `gc weforge-method hand city
personal-pack-city --repo ~/cities/weforge`, since the Mayor writes no
code; Tasks 4.2 to 4.4 are the Mayor's. After parts 1 to 3 and the delivery
of part 1's program and pack to Babbie. Done when the change's completion
condition is met and recorded on its epic.

**Requirements**

1. The city's `AGENTS.md` says how the charter reaches the Mayor through
   the city's owner's pack and how a session's brief is written, in terms
   of the strategy hook `change-opened` and the tool's own instructions,
   naming no tool.
2. This change's epic and the factory release's epic hold no use of the
   name of the operator's tool.
3. The record is begun and `city-capacity`'s whole record is served into
   the operator's strategy tool.
4. On Babbie the Mayor's prompt opens with the charter and renders the
   section with the operator's entry, the searches find nothing, and a
   change opened after the feature is live is served with no word from the
   operator.

#### Task 4.1: the city's `AGENTS.md`

**Covers:** 1

The hand, on the branch: the paragraph on the Mayor's charter says that it
is the operator's word to the Mayor, kept privately in weforge-internal's
pack, which the city imports as its owner's own pack, and that the
factory's Mayor prompt renders it through `mayor-charter`; it no longer
names a line of the city's own copy of the prompt, which
`factory-definition`'s cutover removes. The paragraph on how a session
begins and the sentence on a strategy session's outcome say that the Mayor
serves the operator's strategy tool at `change-opened` by the tool's own
instructions, and that the brief on the epic stands on its own, in place of
the form of one person's tool. Applied to the text the hand finds, since
`factory-definition`'s part 5 rewrites the same file. The hand commits,
pushes with `git push -o no-sync rad
refs/heads/personal-pack-city:refs/heads/personal-pack-city`, and mails the Mayor; the
Mayor merges by its form for a hand's branch.

Verify: the search terms weforge-internal keeps, run by the hand over the
city's `AGENTS.md`, find nothing; the hand records the count.

#### Task 4.2: the two epics cleared of the tool's name

**Covers:** 2

The Mayor searches this change's epic and the factory release's, their
descriptions, notes and comments, with the search terms weforge-internal
keeps for the tool's name. Each use found is rewritten in place to "the
operator's own record", in the manner of weforge-commons ADR 0013: a
description or notes with `bd update`, and a comment, which `bd` 1.3.2 has
no command to rewrite, with `bd sql` on that comment's row, read back with
`bd comments <epic> --json`. The store's history keeps the earlier text.
The Mayor files any other public use the search finds over the members'
repositories and the city's scope as a finding (Left to the Mayor).

Verify: the same search over both epics finds nothing; the Mayor records
the count on this change's epic.

#### Task 4.3: the record begun and `city-capacity` served

**Covers:** 3

With part 1 delivered and part 2 merged and in the city's import, the
Mayor reads its own next prompt with `gc prime mayor`, never pasting it,
and hands off so that its next start holds the section. Then `gc
weforge-method strategy start`; then `gc weforge-method strategy owed
--change city-capacity`, served into the operator's strategy tool by the
tool's own instructions, through a subagent or a hand as the section says,
and `gc weforge-method strategy served` with the listing's keys. The
operator reads `city-capacity`'s item in the tool as true to the store,
with its original brief kept and no task made twice, and the Mayor records
the operator's word on this change's epic.

Verify: `strategy owed` after the serving lists no `city-capacity` key; the
operator's word is on the epic.

#### Task 4.4: the proofs

**Covers:** 4

On Babbie, running from the installed factory: `gc prime mayor` opens with
the charter through the pack's own line and renders the section with the
operator's entry, read by the Mayor and recorded as read, never pasted. A
search of weforge-method, the city's repository and the city's scope for a
sentence of the charter and of the entry finds nothing, and
weforge-internal's search terms find nothing in what part 1 added to
weforge-method, in the city's `AGENTS.md`, or on the two epics. The next
change opened after the feature is live has `change-opened` and its next
two strategy hooks served with no word from the operator. The follow-up
check is dated in the operator's own record when this change completes:
when that change closes, the operator says whether any reconciliation fell
to them.

Verify: each read recorded on this change's epic as the completion's
evidence, with no text of the charter, the entry or the tool.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged; `factory-definition`'s part 2 merged, with that plan amended so its Mayor prompt opens with the charter's slot and the city keeps its owner's import |
| 2 | the operator's adoption of the entry's text (Task 3.1) |
| 3 | nothing |
| 4 | parts 1 to 3; part 1's program and pack delivered to Babbie |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| The checks pass, and the record is in this repository's series | Part 1's preflight; Task 1.7 |
| On Babbie the Mayor's prompt opens with the charter through the pack's own line, and the section renders with the operator's entry | Task 4.4's read |
| No sentence of the charter or the entry in this repository, the city's repository or the city's scope; the search terms find nothing in part 1's additions, the city's `AGENTS.md` or the two epics | Tasks 4.1, 4.2, 4.4 |
| `city-capacity`'s whole record served, and the operator reads it as true | Task 4.3 |
| One change opened after the feature is live served at `change-opened` and its next two strategy hooks with no word from the operator | Task 4.4 |

## Left to the builder

None: the spec's list is settled in Decisions, the program's name, the
command's forms, the state, the reads, the candidates' records, the check's
name and the example's place among them.

## Left to the Mayor

- **The two amendments to `factory-definition`'s plan**, before its part 2
  is slung. Part 1 tests the charter's line rendered; it does not write it.
- **The order against `factory-definition`**, and whether part 1's program
  reaches Babbie by the delivery procedure of the day or with the cutover.
  Part 4 waits on that delivery.
- **The route audit** part 1's merge opens: it adds a doctor check and
  changes the fragment.
- **The hands** for parts 2 and 4, part 2's charged once Task 3.1 is
  recorded.
- **The capability's wording in the operator's own record**, which still
  speaks of a separate pack moved out of weforge-internal.
- **Any other public text that gives the name of the operator's tool**,
  which Task 4.2's search finds, filed as a finding.
- **A connection `gc init` made to GitHub** in the spike, from `dolt
  version` under the three metrics opt-outs (the spike's log, "Beside the
  spike"), which is not this change's: `factory-definition`'s or a finding.

## The review's round

To be written after the outside review.
