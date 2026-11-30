# Model policy: implementation plan

Date: 2026-11-19. Status: planned by a hand the Mayor charged on 2026-11-19,
from the approved spec, after the facts the spec leaves to the plan were
established on the host's harnesses and a scratch city. Slug: `model-policy`.
Home: weforge-method, with one part in the city's repository.

**Spec:** `docs/superpowers/specs/2026-11-19-model-policy-design.md`
(weforge-method).

> **For agentic workers:** parts 1 to 5 and 7 are weforge-method rig parts,
> built by the dispatched path (`superpowers-build-from-convoy` over one convoy
> each, slung by the Mayor) from the build inputs `gc weforge-method derive`
> makes from this plan. A task's brief is what its bead carries, with this
> plan's Global Constraints and Decisions. Part 6 is the city's and the
> Mayor's: a hand for the city's files and for the proof in a scratch city, the
> Mayor for every delivery and every act after a merge. Steps use checkbox
> (`- [ ]`) syntax; each carries only its step's title, and the step's
> instruction follows it.

**Goal:** which model does a piece of work is one policy each city sets in its
`capacity.toml`: a table of kinds, each with its tier and the reason for it,
which one program resolves to a provider, a model and an effort, and which
every door where a model is chosen asks. A session the city starts, an agent a
session starts and a build's roles each run on their kind's tier; a request for
more is refused; everything that ran is reported.

**Architecture:** part 1 gives `capacity.toml` its new shape (classes with
their efforts, the nine kinds, `[policy]`) beside today's, and a new program,
`weforge-policy`, run as `gc weforge-method policy`, that alone resolves a
kind. Part 2 has the program write the routes fragment the city already
includes for every agent of the resolved configuration, with what each
provider's sessions hold at their start; gives the hand command a kind and a
move and the launcher the record it starts a hand from. Part 3 ships the
pack's hooks and agent types in an overlay that Gas City stages into every
session, and the forms the hooks call: `policy admit`, `policy run` and
`policy move`, with the resolver's files. Part 4 teaches the route tool kinds
and adds `route assign`. Part 5 adds `policy audit`, its order and check, and
`policy moves`. Part 6 delivers each part, proves the whole in a scratch city,
and gives WeForge's own city its table. Part 7 rewrites the Mayor's fragment,
writes the decision record and brings the roadmap and the city template level.

**Tech Stack:** Rust (edition as `Cargo.toml` sets it) with the crate's
existing dependencies and no new one (weforge-commons ADR 0014): `toml` 0.8,
`serde`, `serde_json`, `clap`, `libc`; the pack's test double
(`src/bin/test_double.rs`) and fixtures as `tests/capacity_route.rs` uses them;
Gas City 1.5.1+7497 and its pack overlay; Claude Code 2.1.322 and Codex CLI
0.167.0 hooks; TOML manifests; Nix flakes; Radicle 1.10.3.

## The order

Parts 1 to 5 are weforge-method's and inert in a city whose table has today's
shape (the spec's "How the policy takes effect"). They are slung in order, each
after the one before it merges, since each builds on the last's code: part 2's
fragment reads part 1's table, part 3's doors read part 2's records, part 4's
assignment writes part 2's fragment, and part 5's audit reads every file the
others write. Each that changes a program is delivered to Babbie after its
merge (Task 6.1). Part 6 is the city's: its proof in a scratch city follows
part 5's merge, its files follow the proof, and the policy takes effect in
WeForge's city when they merge. Part 7 is slung the moment part 6's table is in
force, and its derivation is made ready beforehand so that the sling waits on
nothing.

**Part 4 goes before declared-wiring, and the seam between them is one
function.** Both change the route tool. declared-wiring is queued in the
road's cleanup stage with no brainstorm yet, so no design of it exists to
build against, and the operator's correction of 2026-11-18 holds that work
waits only for what it depends on: part 4 depends on nothing of
declared-wiring's. Ordered the other way, part 4, and with it the city's table
and part 7, would wait on a design not begun, and declared-wiring would rewrite
a proof rule keyed by groups that part 4 then rekeys by kinds. So part 4 rekeys
the route tool by kinds under the route rule in force (ADR 0027 as route-rule
left it) and puts every question of whether a model may take a kind behind one
function, `routes::usable(kind, model)` (Decision 21), which `route assign`,
`route show` and the card call and nothing else decides. declared-wiring then
replaces that function's body with its smoke test on a change of harness,
model, version or effort, and retires `route prove`, `route proved`, `route
failed`, the route audit and the card's proof words; the assignment, the kinds
and the fragment stand. No epic of declared-wiring's is touched by this plan;
the Mayor carries the seam to it (Left to the Mayor).

**factory-definition's open parts touch two of the same files, and whichever
lands second carries the other's result.** factory-definition's part 4
(weforge-method, "the city's side") makes the city template,
`factory/template/`, with a `capacity.toml` and `routes.toml` in today's shape
and `factory/defaults/` with the Mayor's and the liaison's patches naming their
models; its part 8 (the city's files and the cutover) rewrites WeForge's city's
`city.toml` and `capacity.toml` as the template plus WeForge's choices. Both
are open at this plan's writing.

- Where factory-definition's part 4 has merged before this plan's part 7 is
  slung, Task 7.3 writes the template's `capacity.toml` in the new shape with
  the pack's default tiers and removes the models from `factory/defaults/`'s
  patches, as written. Where it has not, the Mayor amends factory-definition's
  Task for the template before its sling so that it writes the new shape and
  names no model in a patch, from this plan's Decisions 2 to 6 and 12, and
  drops the template's step from Task 7.3. factory-definition's part 4 also
  moves where the route tool writes `routes.toml` and changes
  `src/capacity/routes.rs` and `tests/capacity_route.rs`: this plan's parts 2
  and 4 write the fragment through the route tool's one function for its path
  (Decision 11), so whichever of the two lands second rebases onto that
  function and changes nothing else of the other's.
- Where factory-definition's part 8 lands before this plan's Task 6.3, Task
  6.3 edits the city's files as that part left them; where after, the Mayor
  amends part 8's brief so that it keeps the city's table in the new shape and
  names no model in `city.toml`.

**The days between parts 6 and 7 are the hours of part 7's build.** From the
moment the city's table takes the new shape (Task 6.4) until part 7 merges,
the Mayor's fragment still describes groups, `route set` and the swap; `route
set` is refused in that city by then (Decision 22), with its refusal naming
`route assign`. Part 7 is derived before Task 6.4 and slung at once after it,
so the gap is one build of three tasks, not days. During it the Mayor works
from the spec's "The convoy", "An agent's start" and "The record", and from the
help of `gc weforge-method route` and `gc weforge-method policy`, which parts 2
to 5 carry; its handoff note names those, since a handoff in the gap starts a
Mayor whose prompt still describes the swap. The prompt also still says that a
hand given its next bead is restarted, which would start it on its old kind:
in the gap the Mayor gives a hand its change's next phase by `gc session close
<alias>` and the hand command again (Decision 12). Part 7 cannot come first: the
Mayor's instructions are the one text that cannot hold both shapes, and the pin
follows the pack within ten minutes of a merge whose programs are installed
(ADR 0031).

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The answer"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact. The facts the plan established are in
  `docs/superpowers/builds/model-policy-plan/readings.md`, cited as "fact
  <n>".
- **No test freezes approved text** (the operator's decision of 2026-11-19).
  No new or changed test compares prose with a stored copy or asserts a
  sentence, a phrase or a heading of a help file, the README, the roadmap, a
  record, a fragment or a prompt. A test of the machinery that carries text is
  wanted: that a fragment renders, that a help file exists for each command
  form a program parses, that a program's output carries a fact (a kind, a
  tier, a path) as a field. A test that today pins the words of a passage this
  change rewrites (in `tests/pack.rs`, `tests/fragment.rs` and the capacity
  tests) is turned into a machinery test or removed in the task that rewrites
  the passage, never given the new words.
- **A city whose table has today's shape works as today.** Until a city's
  `capacity.toml` holds `[policy]`, every program behaves as before this
  change: the route tool with `route set`, the card, the meter, the hand
  command and the launcher. The hooks print nothing and let everything
  through. The commands a person or the Mayor runs say once that the city has
  no policy yet.
- **The live city is untouched by parts 1 to 5.** No test, step or
  verification runs `gc`, `bd`, `weforge-capacity`, `weforge-policy` or a
  harness against the city on Babbie or its stores, or edits its
  `capacity.toml`, `city.toml`, routes state or settings. Tests use the test
  double and temporary directories.
- **Nothing private, no store IDs.** Every commit message, text, fixture,
  bead comment and mail is public: it names the change by its slug,
  `model-policy`, never by a store ID, names no host path of the operator's
  home, and holds nothing of the operator's own record. A reason a program
  writes to a store names a meter and its word, never its figures.
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's declarations and this plan's, and nothing beyond them.
- **One resolver.** No code outside `src/policy/` turns a kind into a model or
  an effort; the route tool, the launcher, the hand command and the audit call
  it.
- **The hook never stops a city.** `policy admit` lets a call through, as the
  session made it, whenever it cannot answer (Decision 17), and reads files
  only, never the store.
- Tests follow `tests/capacity_route.rs`'s and `tests/hand_command.rs`'s
  style: a program runs by its binary with the test double linked as `gc`
  (and as `claude` and `codex` where a test reaches a harness), answering
  from a fixture keyed `["<program>", [<args>]]`. Hook tests feed
  `weforge-policy admit` the JSON each harness gives (facts 9, 12) and read its
  standard output as JSON. A new or changed test is seen failing before its
  code changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`. This change writes one, Task 7.2's.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/model-policy/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached (`setsid -f
  nohup nix flake check < /dev/null >
  /var/mnt/scratch/model-policy/<task>-check.log 2>&1`) and read from the log's
  end. One Nix command at a time; `free -m` first, and stop below 1 GiB
  available.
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

1. **One resolver.** Nothing outside `src/policy/` maps a kind, a class or a
   short name to a model or an effort (every task).
2. **Today's shape is untouched.** In a table with groups and no `[policy]`,
   every program's standard output and every write is what it was before the
   change, the commands a person runs adding one line on standard error that
   the city has no policy yet;
   the capacity tests that ran before the change pass unchanged except where a
   task names them (Tasks 1.1, 2.1, 4.1).
3. **The hook fails open and fast.** `policy admit` reads no store, has a
   bound, and on any failure lets the call through and writes the failure
   where it can (Task 3.2).
4. **Nothing names a model above its kind.** No path admits a call whose model
   or effort is above the kind's tier unless the Mayor's move for that kind is
   pending and consumed by that call (Tasks 3.2, 3.3).
5. **The fragment never names an absent agent.** Every agent entry the program
   writes comes from the live `gc agent list --json` of the same run, and the
   program writes the fragment again when an agent has gone (fact 3; Task 2.1).
6. **The hand starts where its kind says.** The launcher replaces the model
   and effort Gas City passed, adds nothing else and writes nothing to the
   terminal (Task 2.3).
7. **The assignment is a pair, chosen together.** Two different providers
   before one, the provider with most room implementing, a stale meter last,
   and an assignment that stands while a build runs in its rig (Task 4.2).
8. **The audit reads only the city's sessions.** Every record it reads is
   found from a session `gc session list` lists (Task 5.1).

---

## What the plan established

The spec's "Left to the plan" names nine questions about the harnesses and Gas
City. Each was established by experiment before the part that depends on it was
planned, on the host's Claude Code 2.1.322 and Codex CLI 0.167.0 and in a
scratch city on Gas City 1.5.1+7497, never in WeForge's city. The record, with
how each was run and its evidence, is
`docs/superpowers/builds/model-policy-plan/readings.md`; beside it are the
evidence on roles (`evidence-on-roles.md`) and the inventory of the harnesses'
controls (`harness-controls.md`), brought into the repository so that the
builds and the record can read them. The answers:

| The spec's question | The answer | Fact |
| --- | --- | --- |
| How the overlay gives a hook and an agent type to each provider's sessions; whether two patches of one agent merge | A pack's `overlay/per-provider/<provider>/` reaches that provider family's sessions; settings and hooks files are merged, other files keep their own names. Two patches of one agent merge field by field, the fragment's last | 1, 2 |
| Whether a provider's default model can leave `city.toml` | Yes, if the fragment names each provider's model and effort: Codex otherwise gets Gas City's builtin `gpt-5.5` | 5 |
| Codex's hook: change or only refuse; the default sub-agent model's key; whether a call names its agent file | It can change the call (`allow` with `updatedInput`) or refuse it; `agents.default_subagent_model` and `agents.default_subagent_reasoning_effort`; a call names its agent by `agent_type`, and the file outranks the call. The hook runs only under `--dangerously-bypass-hook-trust` | 12, 13 |
| Claude Code's short names and how each resolves; whether a class names its short name | `sonnet`, `opus`, `haiku`, `fable`, one for each class, each set by `ANTHROPIC_DEFAULT_<NAME>_MODEL`; the call carries an effort, so no agent type need carry one | 8 |
| The identifiers joining the resolver's lines to what ran | Claude: `session_id` and `tool_use_id`, and `PostToolUse` gives `resolvedModel`. Codex: `session_id` and `tool_use_id`, the call's `task_name` joined to the child's `agent_path` | 9, 12, 14 |
| Where Claude Code records the model that ran; whether a hook sees a workflow's agents | Every assistant line's `message.model` and `effort`; a workflow's agents are not seen at their start, only the script and their files | 10 |
| Whether a rig carries more than one build | Yes, and in this city it often has | 7 |
| How the launcher learns a hand's kind without the store | A file the hand command writes in the table's directory (Decision 13) | 16 |
| The agent types' names, and each provider's efforts | Named by the pack: `weforge-method-<kind>`; `low`, `medium`, `high`, `xhigh`, `max` for both | 1, 8, 15 |

Four readings bear on the design beyond its questions, and the plan takes each
in (Decisions 9, 15, 19 and 23):

- **Codex runs the pack's hook only under `--dangerously-bypass-hook-trust`.**
  A hook in a project's `.codex/hooks.json` runs only when the user's
  configuration holds a hash trusting it or the session takes that flag; a
  hand's worktree is a new path each time, so no hash can cover it (fact 13).
- **Codex's agent types are declared by `-c`**, since a project's agent files
  load only for a trusted project (fact 12).
- **Claude Code's advisor runs Opus in every session today** (fact 10), a
  second model that `second = "none"` switches off.
- **A fragment entry for an agent the configuration lacks stops the city**
  (fact 3).

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

### The table

1. **The new shape is marked by `[policy]`.** A table with `[groups.*]` and no
   `[policy]` and no `[kinds.*]` is today's shape and is read as today. A table
   with `[policy]` is the new shape and may hold `[kinds.*]`; a kind it does not
   set takes the pack's default. A table with groups beside `[policy]` or
   `[kinds.*]`, or with `[kinds.*]` and no `[policy]`, is refused, and so is
   one with neither groups nor `[policy]`. Reason: `[policy]` is the one table
   the new shape always holds, since it carries the two city-wide settings, and
   the spec refuses a table in neither shape.
2. **A class's entry gains `effort`, required in the new shape.**
   `claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }`. In
   today's shape an `effort` on a class is ignored, so that a city can write
   its efforts before it writes its kinds. An effort is one of `low`, `medium`,
   `high`, `xhigh`, `max`, in that order, for both providers: the five Claude
   Code takes (fact 8) and the five Codex's catalog lists for every model the
   city names (fact 15). `ultracode` and Codex's `ultra` are not on it, nor
   Codex's `none` and `minimal`. Reason: one list for the city and one order
   for "lower" and "higher"; Codex accepts any effort at load and fails at the
   first request, so the table's check is the only early one.
3. **A class names no short name.** Claude Code's agent tool takes four short
   names and they are the four classes: `fable` premium, `opus` heavyweight,
   `sonnet` middleweight, `haiku` lightweight (fact 8). The pack holds that
   mapping in `src/policy/`, and every Claude session starts with each
   `ANTHROPIC_DEFAULT_<NAME>_MODEL` set to its class's Claude model (Decision
   9). Reason: the harness offers exactly one name per class, so a key for it
   could only repeat the class.
4. **A kind is `[kinds.<kind>]` with `tier`, `why`, `provider`, `roles` and
   `formula`.** `tier` and `why` each take the pack's default where the table
   leaves them out; `provider` (the tie), `roles` and `formula` come from the
   table alone. The vocabulary is the spec's nine: `design`, `plan`,
   `critique`, `orchestrate`, `implement`, `review`, `research`, `upkeep`,
   `deploy`. The Mayor and the liaison are listed as `orchestrate`'s roles,
   `roles = ["mayor", "weforge-method.liaison"]`, so that every agent of the
   configuration is placed by one rule. A role matches an agent whose
   qualified name, with its rig removed, is the role, or is the role once its
   binding is removed too: `dog` matches `bd.dog`, as Gas City matches a
   patch's bare name (fact 4). A role that matches two agents of one scope is
   refused by `policy show` and `policy apply`, and one that matches no listed
   agent is a warning of the `policy` check. `weforge-method.hand` may be no
   kind's role, since a hand's kind is its charge's (Decision 12). Reason: the
   spec's table shape, with the standing sessions placed by the same lists as
   every role, which the template carries; the janitor's agent is listed as
   `bd.dog` and today's fragment names it `dog`.
5. **`[policy]` holds `speed` and `second`.** `speed` is `"standard"` or
   `"fast"`; `second` is `"none"` or a tier. Both are required. Reason: the
   spec's two settings, named in the file where a reader of the table sees
   them.
6. **The pack's defaults are a file of the program.**
   `src/policy/defaults.toml`, read with `include_str!`, holds a `tier` and a
   `why` for each of the nine kinds: the spec's "The pack's default" column,
   design heavyweight, each `why` the spec's reason for the row in the
   policy's own words. It names no model and no role. Reason: the program is
   the pack's and is installed with it, so its defaults move with the pack's
   pin and no city can lose them.
7. **A table the program cannot read whole is refused with the line at
   fault.** The refusals, each `capacity.toml:<line>: <what>`, the line found
   from `toml`'s spans: a kind outside the vocabulary; a kind whose tier no
   provider of the table holds a model for; an effort off the list, or a
   class entry with none in the new shape; a tie to a provider the table does
   not name or that has no model at the kind's tier; a role listed by two
   kinds; the hand's agent listed by a kind; `speed` or `second` off their
   values; and the shapes of Decision 1. Nothing is substituted. Reason: the
   spec's list, and a refusal that a person can act on without reading code.
8. **The city's own provider is the workspace's.** Where a session or a role
   of an untied kind starts before any assignment, it runs on the provider
   `city.toml`'s `[workspace] provider` names, which is the one Gas City gives
   an agent that names none. Reason: it is Gas City's own answer to the same
   question, and a city made from the template has it from its first day.

### A session's start

9. **The fragment holds what every session of a provider is given at its
   start.** In the new shape, the program writes the routes fragment
   (`<dir>/routes.toml`, the file `city.toml` already includes) with, for each
   provider the table and the city both name:
   - Claude: `[providers.claude]` with `option_defaults = { model = <research
     tier's Claude model>, effort = <its effort> }` and `env` holding
     `CLAUDE_CODE_SUBAGENT_MODEL` and `CLAUDE_CODE_SUBAGENT_EFFORT` at the
     research tier (the floor), `ANTHROPIC_DEFAULT_FABLE_MODEL`, `_OPUS_MODEL`,
     `_SONNET_MODEL` and `_HAIKU_MODEL` each at its class's Claude model (the
     short names), `CLAUDE_CODE_DISABLE_FAST_MODE = "1"` where `speed =
     "standard"`, and `CLAUDE_CODE_DISABLE_ADVISOR_TOOL = "1"` where `second =
     "none"`.
   - Codex: `[providers.codex]` with `option_defaults` at the research tier,
     and a `[[patches.providers]]` for `codex` whose `args_append` holds `-c
     agents.default_subagent_model=<research tier's Codex model>`, `-c
     agents.default_subagent_reasoning_effort=<its effort>`, and `-c
     features.fast_mode=false` where `speed = "standard"`; part 3 adds the hook
     trust flag, the pack's hooks and the agent types (Decisions 15 and 16).
     `review_model` is never set, so that Codex's review runs on the session's
     own model.
   A provider section is written only for a provider the resolved
   configuration has, since a patch of an absent provider is an error (fact 2).
   Amended 2026-11-29 by model-policy-repair and ADR 0038: Gas City 1.5.1
   drops an included file's `option_defaults` for a provider `city.toml` also
   declares, so the fragment declares Claude and Codex itself, each the table
   names, on its builtin base, whatever the configuration had, and `city.toml`
   gives its own settings for them as `[[patches.providers]]`.
   Reason: facts 2, 5, 8, 10 and 15. The fragment is the one file the city
   includes that the program owns, a fragment's provider settings merge with
   `city.toml`'s, and the provider's defaults are the floor for every agent the
   fragment does not name. A second tier named in `second` writes no switch:
   the check holds a configuration's second models to it (Decision 26).
10. **Every agent of the resolved configuration has an entry, and only those
    the live listing shows.** The program reads `gc agent list --json` and
    writes one `[[patches.agent]]` for each agent the listing names, keyed as
    the route tool keys a role: a city-scoped agent by its qualified name with
    no `rig`, a rig-scoped agent once with `rig = "*"` and its name with the
    rig removed. Each entry carries `option_defaults = { model, effort }` of its
    kind's tier: a kind's role by its kind, an agent no kind lists at the
    research tier, the hand's agent at the research tier. Every entry names its
    `provider`, worked out from the table and never from the listing: the
    kind's tie, else the rig's assignment (part 4), else the city's own
    provider; the model is that provider's. The one exception is the hand's
    agent, whose entry names no provider, so that it keeps the pack's `hand`
    provider and its launcher, and whose model is Claude's, the `hand`
    provider's base. The listing says only which agents exist: its `provider`
    field is what earlier fragments set (the review's finding 3). Reason: the
    spec's "Every agent of the city's configuration", and fact 3: an entry for
    an absent agent stops the city, so every write starts from the live
    listing.
    Amended 2026-11-30 by model-policy-repair: a second exception is Gas
    City's agent for a provider, which it adds at the city and in every rig,
    named for each provider of the configuration, so that `gc session new
    <rig>/codex` starts Codex. Where no kind lists it, its entry names that
    provider, at the research tier, and no assignment or proof moves it;
    where the table names no model on that provider, it has no entry and
    keeps the provider's own defaults (model-policy-repair's readings, 4).
11. **`policy apply` writes the fragment and reloads, and mends a fragment
    that names a gone agent.** `gc weforge-method policy apply` renders the
    fragment from the table, the route state and the live listing, writes it
    by rename under the routes lock, and runs `gc reload --soft`. Where `gc
    agent list` fails because a patch names an agent the configuration lacks,
    it first writes the fragment with the provider sections alone, lists again
    and then writes it whole. A city's owner runs it after editing the table;
    every route form that writes (part 4) renders the same fragment; and the
    `pin` order runs it after every move of the pin in a city whose table has
    the new shape, since a move can bring or remove a role. The fragment's path
    is the one function the route tool already writes it by, so that a change
    of where the fragment lives (factory-definition's part 4) changes one
    place. Each run appends an `applied` line to the resolver's file with the
    time and, for each agent, the provider, model and effort it wrote, which the
    audit reads (Decision 27). Reason: the completion asks that one line of the
    table, and nothing else of the pack, change what the next start of a kind
    runs on; a pack update that removes a role would otherwise leave the city
    unable to load, the case fact 3 shows.
    Amended 2026-11-29 by model-policy-repair and ADR 0038: Gas City 1.5.1
    loads a city that failed to load again at every tick, so the mend reads
    the configuration and the agents from a shadow of the city, whose
    `city.toml` includes the provider sections alone in place of the
    fragment, and writes the fragment once, whole; and since gc finds a pack's
    commands by loading the city, the mend runs as `weforge-policy apply
    --city <path>`.
    Amended 2026-11-30 by model-policy-repair: Gas City's watch on its files
    ignores everything under a `.gc` directory, where the fragment is, so
    only a reload loads it. A soft reload is answered at the end of the
    controller's tick, so it is waited for as long as gc waits, its own five
    minutes, and asked for again while another reload holds it back, for up
    to ten minutes, as after gc's wait ends while the reload goes on. Since
    `gc session new` reads the fragment from the files at once, the
    `applied` line is written whatever the reload does, with the time the
    fragment was written where its text changed, the time the reload was answered or given up, and
    whether one was answered; where none was, `apply` exits `1`. The route
    tool's reload is the same (model-policy-repair's readings, 4).
12. **A hand's kind is read from the phase of the bead its alias holds.** The
    hand command lists the open and in-progress beads assigned to the alias, in
    the city's scope and, for a rig's hand, the rig's, as the rest of the pack
    reads the store (`gc --city <city> bd list --assignee <alias> --status
    open,in_progress --json -n 0`, and the same with `bd --rig <rig>`). One
    bead: its `phase:<name>` label gives the kind, `brainstorm` design, `plan`
    plan, `build` implement, `deploy` deploy; any other phase, or none, needs
    `--kind`. Two or more beads: refused, naming how many, since a hand works
    one charge. None: `--kind` is needed. `--kind` takes any kind but
    `orchestrate` and `upkeep`, which are the standing sessions' and the
    janitor's, and is refused against a bead with a phase; a kind beyond
    research, implement, review and critique is taken only from the Mayor or a
    person (Decision 18), so that no other session starts a premium hand by
    naming design. With neither, the command refuses and starts nothing. An
    open session for the alias whose recorded kind differs from its bead's
    phase is refused, naming `gc session close <alias>`, after which the
    command starts the hand on the new kind in the same worktree: a hand that
    takes its change's next phase is started again by this command, never
    restarted on its old record. Reason: the spec's "A hand", and the charge's
    record, which assigns the bead to the alias before the hand starts; one
    alias carries a change's successive phases, and the Mayor's fragment today
    restarts a hand on its next bead.
13. **The record of a hand's kind is `hands.json` in the table's directory.**
    A map from the alias to `{ "kind", "provider", "move", "at" }`, written
    under its own lock by rename, before the session is started; `close hand`
    removes the alias's entry. The provider is the kind's tie or the city's
    own; a hand tied to a provider other than Claude's is refused, since a hand
    starts in Claude Code until the filed change lets it start on Codex. The
    model and effort are not recorded: the launcher resolves the kind at each
    start. Reason: the launcher must start a hand without the store (fact 16);
    a restart takes the same kind and provider, and a table changed by one line
    takes effect at the next start of that kind, which the completion asks.
14. **The launcher replaces the model and the effort Gas City passed, and
    nothing else.** In a city whose table has the new shape, for a program
    called `claude` it replaces the word after `--model` and after `--effort`
    with the resolved model and effort, inserting the pair before the other
    arguments where Gas City passed none (fact 6); for `codex`, `--model` and
    `-c model_reasoning_effort=`. With no record for the alias it starts the
    program as Gas City passed it, at the research tier that the hand's
    fragment entry gives (Decision 10), and writes a line naming the alias to
    `launch.log`. A table that exists and cannot be read, or a kind it cannot
    resolve, starts the program as passed, with a line to `launch.log`; a city
    with no `capacity.toml` has no policy, and the launcher says nothing. It
    writes nothing to the terminal. Reason: the spec's "A hand"; the launcher already stands in front
    of every hand and must never keep one from starting.

### An agent's start

15. **The pack's agent types are `weforge-method-<kind>`, one for each kind.**
    For Claude Code, files `overlay/per-provider/claude/.claude/agents/weforge-method-<kind>.md`,
    whose frontmatter gives the `name` and a `description` and no `model` and
    no `effort`. For Codex, a declaration on the provider's arguments, `-c
    agents.weforge-method-<kind>.description="<text>"`, which the fragment
    writes, since a project's agent files load only for a trusted project (fact
    12). The fragment also adds `--dangerously-bypass-hook-trust` and the
    pack's Codex hooks to Codex's arguments (Decision 16, fact 13). Reason: Gas City gives a pack's agent files no prefix
    (fact 1), so the pack names them; the hyphen is the separator the harnesses
    take in a type's name. The trust flag lets every project hook of the
    session's directory run untrusted; the city's sessions already run with
    approvals and the sandbox bypassed, and the flag is the only way the pack's
    hook runs in a Codex session at all.
16. **One hook command, `weforge-policy admit`, wherever a hook is written.**
    Claude's `overlay/per-provider/claude/.claude/settings.json` registers it
    for `SessionStart`, for `PreToolUse` with the matchers `Agent`, `Bash` and
    `Workflow`, for `PostToolUse` with `Agent`, and for `PreModelSwitch`.
    Codex's hooks are not an overlay file: the fragment gives them on the
    provider's arguments, `-c 'hooks.SessionStart=[...]'`, `-c
    'hooks.PreToolUse=[...]'` with the matchers `.*spawn_agent` and `Bash`, and
    `-c 'hooks.SubagentStart=[...]'`, beside `--dangerously-bypass-hook-trust`,
    which is the one way such a hook runs (fact 13). Each carries a timeout of
    ten seconds. The program reads the event from its standard input and
    answers in the harness's form. Reason: Claude Code runs a command named in
    two settings files once only if its text is the same (facts 1, 11); a Codex
    hook runs with the login `PATH`, on which the pack's programs are installed
    (fact 12). Giving Codex its hooks by the fragment means that nothing of the
    policy reaches a Codex session, its existing hooks' trust and its pane
    among them, until a city's table takes the new shape, and that the hooks
    and the flag that lets them run always arrive together (the review's
    finding 18).
17. **`policy admit` fails open.** Where the table cannot be read, the
    program fails, or its own bound of five seconds passes, the call goes
    through as the session made it: the program answers with no decision and
    exits 0, says on standard error that the policy did not answer and why,
    and writes a `failure` line to the resolver's file where the file can be
    written. In a table of today's shape, or a city with no `capacity.toml`,
    it prints nothing, writes nothing and exits 0. Reason:
    the spec's "When the hook itself fails": a hook that stopped every agent of
    the city, the Mayor's among them, would be the worse failure, and the floor
    still holds a call that named no model. A refusal decided within the
    bound is answered at once, before its line is written, and stands
    whatever the record then takes; the session is told when its line could
    not be written. One decided once the hook has stopped listening, at the
    bound, is not answered, so its line is not written either. No hook waits for the log while it holds back another
    hook's decision: the Mayor's calls are decided under the moves lock, and
    only an admission that uses a move writes its line under it, so that no
    move is used by a call without a line. It appends that line alone,
    leaving the log's pruning to the next record, and while the log is busy
    it lets the lock go and decides again; `policy run` does the same. Only
    a stall of that one append can still hold back another Mayor's
    decision. An admission is answered only once its line is written. A call the hook has not decided when the bound passes fails open
    like any other failure. Reason: a harness lets through a call its hook
    does not answer, so a refusal that waited for its record, or for another
    hook's, became a call that ran once the record outlasted the bound
    (model-policy-repair's readings, 3).
18. **Whose session it is comes from `GC_ALIAS`.** Both harnesses give a hook
    the session's environment (facts 6, 12). The Mayor's session is the one
    whose `GC_ALIAS` is `mayor`; a person at a terminal is a process with no
    `GC_ALIAS`. The Mayor and a person may give an agent any kind and make a
    move; any other session may give research, implement, review and critique,
    and is refused a move. Claude Code's `fork` type runs on the session's own
    model whatever the call names (readings, fact 8): a fork is research, and
    is refused where the session's own model, read from the newest assistant
    line of the hook's `transcript_path`, is above the research tier, the
    refusal naming the pack's types. Reason: the spec's "Which kinds a session
    may give its own agents" and "The move"; a fork from a design hand would
    otherwise run research on the premium model.
19. **The hook reads a workflow's script as written.** A `Workflow` call's
    `tool_input.script` is read for a `model:` or `effort:` given as a quoted
    literal; a model above the research tier, or an effort above its effort,
    is refused from any session but the Mayor's or a person's, and the refusal
    says that work of another kind is started by the Agent tool with that
    kind's type. From the Mayor or a person it is let through, since they may
    give any kind, and recorded as a `workflow` line naming the models the
    script names. A script that names neither is let through and its agents run
    at the floor. Reason: a
    workflow's agents are not seen at their start (fact 10), but the script is a
    door the harness shows, and a workflow's agents have no kind to name. Like
    the shell's, the reading goes no further than the text.
20. **The resolver's files are in the table's directory.** `policy.jsonl`, the
    file of what the resolver let through and refused, one JSON object a line
    with `at`, `door` (`session`, `agent`, `run`, `workflow`, `switch`, `ran`,
    `refused`, `failure`, `applied`), `session`, `call`, `alias`, `template`,
    `work_dir`, `kind`, `tier`, `provider`, `model`, `effort` and `moved` where
    they apply. A `session` line is written at each session's start by the
    `SessionStart` hook, from the hook's input and `GC_ALIAS` and `GC_TEMPLATE`,
    so that the audit can read a session after Gas City no longer lists it; a
    `refused` line names the kind, its tier and the alias; appended under a lock and pruned by the rule
    `src/capacity/readings.rs` prunes the readings by. `moves.jsonl`, the
    Mayor's moves for its own agents, with `made`, `used` and `lapsed` lines,
    never pruned. `hands.json` (Decision 13). Reason: the spec's "The file" and
    "The record", beside the capacity readings, outside git and the store.

### The convoy

21. **The route tool's proof test is keyed by kind behind one function.**
    In the new shape a proof's pair `<name>=<model>@<effort>` is read as the
    kind of that name, `janitor` as `upkeep`; its effort is compared with the
    effort of the model's class in the table, and harness and version as
    route-rule left them. The routes state of a city that held groups, such as
    WeForge's (`city` and `rigs` entries naming `implement` and `review`, and
    `roles`), is not refused in the new shape: those entries are not read, a
    `route` form says once that it dropped them, and the first write leaves
    them out; open proofs keyed by a group name are read as its kind's, the
    janitor's as upkeep's. `routes::usable(table, standing, kind, model)`
    returns proven, due (with what differs) or unproven, and is the only place
    the route tool, the assignment and the card ask. Reason: the spec's
    "Proofs", and the seam with declared-wiring (The order).
22. **In the new shape `route set` is refused, and `route prove` takes kinds.**
    `route set` answers that the city's table names kinds and names `route
    assign`. `route prove --rig <rig> <kind>=<model> ...` takes the convoy's
    kinds, each pair's effort the effort of the model's class; only `upkeep`
    proves in `--rig city`, ending on `--run` as the janitor's does today.
    `route show` lists each convoy kind, its tier, each provider's model at it
    with its standing, each rig's standing assignment and open proofs. Reason:
    the spec's "What retires" and "Proofs".
23. **A build runs in a rig while the rig's scope holds a slung, open convoy
    that was not stopped.** That is a convoy with `gc.plan.kind = convoy` and
    `gc.execution_routed_to` set (fact 7), and an open drain unit naming it in
    `gc.parent_convoy_id`; a build `weforge-stop` stopped leaves its convoy
    open (`commands/stop/help.md`), and the builder confirms from
    `src/stop.rs` what of its drain the stop closes, so that a stopped build is
    not counted. `route assign` for a part in a rig where an assigned build
    runs changes nothing, prints the standing assignment, and says the new
    build runs on it; a rig with no assignment yet is assignable whatever runs
    there, and builds slung before the policy took effect take the fragment's
    entries at their next session's start. The part's own convoy, derived and
    not yet slung, carries no route and does not count. Reason: a rig carries
    several builds (fact 7), and the spec's rule is that a build's later
    sessions run where its first did; a convoy open for days after its build
    ended must not hold a rig.
24. **A provider's room is the least spare of its own meters.** The meter's
    rows, with their `spare` and freshness, are computed in
    `src/capacity/burn.rs`; a provider's room is the smallest `spare` among
    its meters, leaving out a meter declared within another (`claude:Fable`).
    A provider whose rows are fresh and early, with no `spare` yet, ranks after
    every provider with a known room and before any with no fresh reading; a
    provider has no room when its room is zero or less. `route assign` calls
    those functions, ranks by room, and prints each provider's word, never its
    figures. Reason: the spec's "the most points to spare, by the card's
    reading"; the scarcest window is the one a build can exhaust.
25. **The assignment lives in the routes state and on the part.** `routes.json`
    gains `assignments`, by rig or `city`, each `{ implement, review, upkeep,
    part, at }` with providers; the fragment writes each assigned rig's
    entries for the convoy kinds' roles, with `rig = "<rig>"`, after the
    `rig = "*"` entries, and a proof's entries after those, as today. On the
    part's bead the form adds one comment, `Assigned: implement <model>@<effort>
    on <provider>, review <model>@<effort> on <provider>`, with the time, and a
    comment for each move with its reason, and sets
    `weforge.policy.moved=<kind>:<up|down>` where it moved one. Reason: the
    spec's "What it leaves on the part": each assignment adds and replaces
    nothing, and the mark lets `policy moves` list the moves without reading
    every comment.

### The audit and the check

26. **The pack's check `policy` reports what the table and the configuration
    disagree on.** A doctor check of the pack (`doctor/policy/`) that warns,
    one line each: the city has no policy yet; an agent no kind lists, which
    runs at the research tier; a role that matches no listed agent; a fragment
    older than the table, or different from what `policy apply` would write;
    and, as failures, a fragment entry naming an agent the listing lacks (fact
    3), a second model in
    the city's configuration above `second`'s tier, and
    `CLAUDE_CODE_SUBAGENT_MODEL_FORCE` set anywhere in the configuration
    (fact 9). Reason: the spec's "the pack's check warns of it" and its holding
    of second models; the force variable would make the floor outrank the
    hook's choice.
27. **The audit reads the sessions the city started, by the key each one's
    harness holds.** Gas City lists only sessions that are open: `gc session
    list --json --state all` returned four, all active, in WeForge's city on
    2026-11-19, though the harnesses' records hold many more that have closed
    (the review's finding 1). So the audit's sessions are the union of that
    listing and the resolver's `session` lines (Decision 20), each with its
    key, `work_dir`, provider, alias and template. Claude's record is the
    `<key>.jsonl` under `~/.claude/projects/`, with its `subagents/`; Codex's is
    the rollout whose name ends in the key under `$CODEX_HOME/sessions/`
    (default `~/.codex`), with the rollouts whose `parent_thread_id` is it. A
    session is compared with what stood at its start: the newest `applied`
    line before it, and the assignment or proof whose `at` is before it. A
    session that started before the policy's first `applied` line is not
    audited. A session whose record is not found is reported as unread, not as
    a finding. Reason: the spec's "It reads no session on the machine that is
    not the city's" (facts 10, 14); the key is the one id both Gas City and the
    harness hold, and a session is held to the policy it was started under.
    Amended 2026-11-30 by model-policy-repair: a session's start is when its
    conversation began, its first `session` line or else the first time its
    record holds, never the `created_at` of Gas City's bead, which a named
    session keeps across its restarts, and one that started in an `applied`
    line's window, from its write to its reload's answer and two minutes
    more, or where no reload was answered to the next line that wrote a
    fragment or that a reload loaded, is `unread`; a listed session is read on the
    harness its `session` line names, a hand on Claude where it has none; a
    Codex agent's turns leave out the copy of the history of the thread that
    started it, by that thread's turn ids; and a session Gas City lists with
    no key is `unread` unless the newest `session` line of its alias and
    provider names a session the audit read or reported with work in the
    window, or left out as older than the policy (model-policy-repair's
    readings, 4).
28. **The audit's order mails each finding once.** A city-scoped order of the
    pack, `policy-audit`, every hour, runs `weforge-policy audit --mail`, which
    mails the Mayor one mail for each finding not mailed before, remembered in
    `audit-mailed.jsonl` in the table's directory by its key, the session's key,
    what was found (above its model, above its effort, nothing let it through,
    a second model, a faster tier) and the model, and names the session, the
    kind it was let through as and the model that ran. The doctor check
    `policy-audit` shows the same findings, from the last day. Reason: the
    spec's "as the pack's other sweeps do", and a mail per finding that the
    Mayor does not get twice.

## The efforts proposed

The spec leaves each class's efforts to the plan, for the Mayor to propose
with the table's patch. **This plan proposes `high` for every class on both
providers.** Reason: the operator's decision of 2026-11-06 set `high` for every
session the city starts, judging the harness's `max` more than the work needs;
one effort across the providers makes the two models of a tier differ in model
and not in how hard they think, which is what the review on another provider
is for; and the evidence on roles finds that a review's quality follows its
reasoning more than its tier, which argues against lowering the effort of the
tier that now reviews.

What each choice keeps of the city's passing proofs, read from the store on
2026-11-19: seven closed proofs, implement on Sonnet at high with review on
Opus at high (five), implement on Sol at high with review on Opus at high
(one), and implement on Sol at high with review on Sol at medium (one). None
proves the janitor's role.

| Class | Proposed | Keeps | Drops, or would keep under another effort |
| --- | --- | --- | --- |
| middleweight, Claude (Sonnet) | high | implement on Sonnet, five proofs: implementing on Claude needs no proving run | `medium` would drop them, leaving no convoy kind proven on either provider |
| middleweight, Codex (Terra) | high | nothing: no proof has Terra | nothing either way; `medium` would spend less and has no proof to keep |
| heavyweight, Claude (Opus) | high | review on Opus, for a review the Mayor moves one tier up | `medium` would drop it |
| heavyweight, Codex (Sol) | high | implement on Sol, for implementing moved one tier up | `medium` would keep review on Sol at medium, for a review moved up, and drop implementing on Sol |
| premium (Fable, Astra) | high | no convoy kind runs at premium | none |
| lightweight (Haiku, Luna) | high | no default takes it | none |

So whatever the efforts, review at the middleweight tier is unproven on both
providers, Terra is unproven, and upkeep has no proof: the proving runs below.

## The proving runs

The new table calls for three, which the spec names, and the store shows a
fourth. Each is slung by the Mayor with `route prove` under the route rule in
force, on work the city was going to do, alone in its rig while its proof is
open (ADR 0027), and never in a rig where another proof is open.

| Run | The pairs | Carried by |
| --- | --- | --- |
| Terra implementing, and a review on Sonnet | `implement=gpt-6.1-terra review=claude-sonnet-5-5` | the first convoy part the Mayor slings after Task 6.4 in a rig where no other build runs |
| A review on Terra | `implement=claude-sonnet-5-5 review=gpt-6.1-terra` | the next such part, in such a rig |
| Upkeep on Sonnet | `upkeep=claude-sonnet-5-5` in `--rig city` | a completed janitor's order run, which costs no part |

By the road today the first two fall to factory-definition's weforge-method
parts or a weforge-commons part, whichever the Mayor slings first; weforge-
method often carries two builds at once (fact 7), so a weforge-commons part is
the likelier first carrier. The first run is a pair of two providers, so the
build that carries it is also the completion's build on two providers.

**Part 7 is not a proving run.** It is the Mayor's instructions, and the days
between parts 6 and 7 should not wait on an untried model. It is slung on a
proven pair: implementing on Sonnet at high (five passing proofs) and the
review moved one tier up to Opus at high (`--move review=up`, with that
reason), two models of one provider.

**Until a review at the middleweight tier passes,** every assignment names a
proving run for its review. At each sling the Mayor slings the part as that
run where its rig has no other build or proof open; elsewhere it moves the
review one tier up with `route assign --move review=up`, giving the reason that
no middleweight review is proven yet. Each such move is recorded and counted by
`policy moves`, so the transition is visible and ends with the first passing
run. Until Terra's implementing passes, implementing fills Claude's meter
alone, as the spec says.

---

## Parts, in order

### Part 1: weforge-method, the table and the resolver

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.3 in order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge. It adds a program, `weforge-policy`, so its
delivery is the programs' on Babbie before the pin moves (Task 6.1). Inert in a
city whose table has today's shape. The part is done when the table's new shape
with its refusals, the resolver with `policy show` and `policy resolve`, the
program's command, its help and the README's passage are on `main`.

**Requirements**

1. `capacity.toml` may take the new shape: classes with each provider's effort,
   kinds of a fixed vocabulary with their tier, reason, tie, roles and
   formula, and `[policy]` with `speed` and `second`; a kind the table does not
   set takes the pack's default; a table in today's shape is read as today;
   a table that cannot be read whole is refused with its line.
2. One program, `weforge-policy`, run as `gc weforge-method policy`, alone
   resolves a kind to a provider, a model and an effort, and `policy show` and
   `policy resolve` print the resolved table.
3. In a table of the new shape, the capacity program's card, meter and models
   check work, and the route tool says it does not yet read kinds.

#### Task 1.1: the table's new shape and its refusals

**Covers:** 1

**Files:**
- Modify: `src/capacity/table.rs`
- Test: `tests/capacity_table.rs`

`Table` today requires `groups`. This task makes `groups` optional and adds
`policy: Option<Policy>`, `kinds: BTreeMap<String, KindEntry>` and an optional
`effort` on `ModelName`, and a `Shape` the rest of the crate asks for
(`Shape::Groups` or `Shape::Policy`), by Decisions 1, 2, 4, 5 and 7. The kinds'
vocabulary, the efforts' list and order, and the class of each Claude short
name are constants of `src/policy/` (Task 1.2), so that the table's check reads
them from there; this task makes `src/policy/mod.rs` with those constants and
nothing else.

- [ ] **Step 1: Write the failing tests.**
  In `tests/capacity_table.rs`, beside `TABLE`, add `POLICY_TABLE`: the same
  head, providers and meters, the four classes each with `effort = "high"`, a
  `[policy]` with `speed = "standard"` and `second = "none"`, and kinds
  `design` (premium, tied to `claude`), `orchestrate` (roles `mayor` and
  `weforge-method.liaison`, tied to `claude`), `implement` and `review` (the
  roles and formula of today's groups) and `upkeep` (role `dog`, formula
  `the dog's orders`). Tests, each named for what it holds:
  `a_table_of_today_s_shape_is_read_as_today` (the existing tests' table loads
  with `Shape::Groups`, and an `effort` added to a class changes nothing);
  `a_table_with_policy_is_the_new_shape`; and one test per refusal of Decision
  7 and Decision 1, each writing a table with the fault on a known line and
  asserting that the error names `capacity.toml:<that line>` (the line as a
  number, not the message's words).
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test capacity_table`.
- [ ] **Step 3: Write the shape.**
  Deserialize the kinds and the classes with `toml::Spanned` where a refusal
  must name a line, and turn a span into a line by counting newlines before
  its start. Keep every existing check and the `gated` carry as they are; the
  groups' checks run only in `Shape::Groups`.
- [ ] **Step 4: Run them and see them pass,** with the existing capacity tests
  (`cargo test --test capacity_table --test capacity_route --test
  capacity_card --test capacity_meter --test capacity_models`), unchanged.

Verify: `cargo test --test capacity_table` passes, every capacity test that
passed before passes unchanged, and `cargo clippy --all-targets -- -D warnings`
and `cargo fmt --check` pass.

#### Task 1.2: the resolver, `policy show` and `policy resolve`

**Covers:** 2

**Files:**
- Create: `src/policy/mod.rs` (beyond Task 1.1's constants), `src/policy/defaults.toml`, `src/policy/resolve.rs`, `src/bin/policy.rs`
- Modify: `src/lib.rs`, `Cargo.toml` (a `[[bin]]` named `weforge-policy`)
- Test: `tests/policy.rs`

The resolver: `resolve(table, city, kind, provider, moved) -> Resolved {
kind, tier, why, tie, provider, model, name, effort, short }`, by Decisions 3,
6 and 8 and the spec's "Which provider" and "The move". `provider` is the
session's own where the caller gives one (an agent runs on its session's
provider, whatever the tie), else the tie, else the city's own provider from
`city.toml`'s `[workspace] provider`. `moved` is `Some(Up | Down)`: the next
class up or down from the kind's tier that has a model for that provider, or a
refusal where there is none. A kind with no model at its tier for the provider
is refused, naming the kind, the tier and the provider. `short` is the Claude
short name of the resolved class.

The program, with `clap` as `src/bin/capacity.rs` uses it, takes `--city
<path>` or `GC_CITY` as the capacity program does, and two forms here:

- `policy show` prints, for each of the nine kinds: its tier, whether the tier
  is the table's or the pack's default, its tie, its reason, its roles and
  formula, and each provider's model and effort at its tier; then the two
  settings; then each agent of `gc agent list --json` that no kind lists and
  that is not the hand's, as `unlisted: <agent> runs at the research tier`.
  Where `gc` cannot list the agents it says so and prints the rest.
- `policy resolve <kind> [--provider <provider>]` prints one line,
  `<kind> <tier> <provider> <model> <effort>`.

In a table of today's shape both print one line saying the city has no policy
yet and exit 0. A refused table exits 2 with its error.

- [ ] **Step 1: Write the failing tests.**
  In a new `tests/policy.rs`, with a temporary city holding `city.toml`
  (`[workspace] provider = "claude"`) and Task 1.1's `POLICY_TABLE`, and the
  test double as `gc` answering `["gc", ["--city", <city>, "agent", "list",
  "--json"]]` with a listing that has `mayor`, `weforge-method.liaison`,
  `weforge-method.hand`, `bd.dog`, `alpha/gc.implementation-worker` and
  `alpha/gc.design-author`, upkeep's role `dog` matching `bd.dog`: each kind's resolution (design to Fable at high on
  Claude, research to Sonnet, plan to Opus by the pack's default), a tie
  (design asked for Codex is answered on Codex for an agent, and on Claude for
  a session), a kind with no model at its tier on a provider, a move up and a
  move down, the refusal of a move where no class lies beyond, `policy show`
  naming `gc.design-author` as unlisted and not naming the hand, and `policy
  show` in a table of today's shape. Assert fields of the output lines, not
  their words.
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test policy`.
- [ ] **Step 3: Write `src/policy/defaults.toml`, the resolver and the two forms.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test policy` passes, with clippy and fmt.

#### Task 1.3: the program's place in the pack

**Covers:** 2, 3

**Files:**
- Create: `commands/policy/run.sh`, `commands/policy/help.md`
- Modify: `src/capacity/routes.rs` (the refusal in the new shape, and one line on standard error in today's shape saying the city has no policy yet), `src/capacity/card.rs` (no Routes line in the new shape), `README.md`, `docs/roadmap.md`'s list of programs, and the flake's and the documents' lists of programs that `tests/version.rs` compares
- Test: `tests/capacity_route.rs`, `tests/capacity_card.rs`, `tests/version.rs`

`commands/policy/run.sh` is `exec weforge-policy "$@"`, as
`commands/route/run.sh` is. The help states the two forms, `--city`, and the
exit status, and grows with each part. Until part 4, the route tool in a table
of the new shape refuses every form with `refused: the city's table names
kinds, which this route tool does not read yet` in substance, and the card
leaves out its Routes line and says nothing of routes; the meter and the
models check read only the classes and work as today. `weforge-policy` answers
`--version` as every program of the pack does. The README's passage on the
capacity program gains the policy: the table's new shape, the program, its two
forms, and that a city's policy takes effect when its table holds `[policy]`.

- [ ] **Step 1: Write the failing tests.**
  `tests/capacity_route.rs`: `route show` and `route set` in a new-shape table
  exit 2 and change no file. `tests/capacity_card.rs`: the card of a new-shape
  table has no Routes line and its JSON no routes. `tests/version.rs`: the
  program lists hold `weforge-policy`, by its existing comparison of the
  crate's `[[bin]]`s with the lists.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the command, the refusal, the card's omission, the help and the passages.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`, detached.

Verify: the named tests pass; `nix flake check` passes from its log's end.

### Part 2: weforge-method, a session's start

Repository and path as part 1's. One convoy over Tasks 2.1 to 2.4, slung after
part 1 merges. It changes `weforge-policy`, `weforge-hand`, `weforge-launch`
and `weforge-close`, and adds a doctor check, so its delivery is the
programs' on Babbie (Task 6.1); the check's directory opens a route audit at
the pin's move. Inert in a city of today's shape. The part is done when `policy
apply`, the fragment for every agent with what each provider holds at a start,
the hand command's kind and move, the launcher's replacement, the record's
removal at a close, the `policy` check, their help and the README's passages
are on `main`.

**Requirements**

1. In a city whose table has the new shape, `policy apply` writes the routes
   fragment with an entry for every agent the live listing shows at its kind's
   tier, and each provider's floor, short names, speed tier and second models
   as the table says; it mends a fragment that names an agent the
   configuration lacks; it reloads.
2. The hand command reads a hand's kind from the phase of its bead or from
   `--kind`, refuses where neither tells, takes the Mayor's move with its
   reason as a comment on the bead, accepts no model by name, and records the
   kind for the launcher; `close hand` removes the record.
3. The launcher starts a hand on its recorded kind's model and effort in place
   of the ones Gas City passed, and on what Gas City passed where there is no
   record or no policy.
4. The pack's `policy` check warns of a city with no policy, an agent no kind
   lists and a fragment out of date, and fails a second model above its tier
   and the subagent model's force variable.

#### Task 2.1: the fragment for every agent, and `policy apply`

**Covers:** 1

**Files:**
- Create: `src/policy/fragment.rs`
- Modify: `src/capacity/routes.rs` (render in the new shape calls `policy::fragment`; the lock and the atomic write are shared), `src/bin/policy.rs`, `commands/policy/help.md`
- Test: `tests/policy_fragment.rs`

By Decisions 9, 10 and 11. `render(table, state, agents, providers) -> String`
writes the header comment, the provider sections, the agent entries and, from
part 4 on, the rig assignments and the proofs' entries; in today's shape
`routes::render` is unchanged. `agents` is the parsed listing; `providers` the
resolved configuration's providers with their `base`, from `gc config show
--json` (`.config.Providers`, PascalCase as fact 4 reads it). `policy apply`
takes the routes lock, lists, renders, writes by rename, reloads softly and
prints `wrote: <path>`, `reloaded: soft` and `unlisted: <agent>` lines; the
mending pass of Decision 11 prints `mended: the fragment named an agent the
configuration lacks`.

- [ ] **Step 1: Write the failing tests.**
  In `tests/policy_fragment.rs`, parse the rendered fragment as TOML and
  assert its values, not its text: an entry for each listed agent and none
  for an agent not listed; `mayor` at Opus and high, `rig = "*"`
  `gc.implementation-worker` at Sonnet, `gc.design-author` at the research
  tier, each with its `provider` from the table, and `weforge-method.hand` at
  the research tier with no `provider`; a listing whose rows carry mixed
  providers for one role (as earlier fragments leave them) changes no entry's
  provider; `bd.dog` matched by upkeep's role `dog`; the Claude provider's `env` holds the four
  short names' models, the floor's model and effort, and the two switches as
  `speed` and `second` set them, and no switch where `speed = "fast"`; the
  Codex patch's `args_append` holds the floor's keys and `features.fast_mode`;
  no provider section for a provider the configuration lacks; and `policy
  apply` against the double where the first listing fails with `not found in
  merged config` writes the provider sections, lists again and writes the
  whole, in that order of calls. A table of today's shape renders exactly
  what `routes::render` rendered before (compare with the old function's
  output on the existing fixture, which is machinery, not prose).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the renderer and `policy apply`.**
- [ ] **Step 4: Run them and see them pass,** with `cargo test --test capacity_route`.

Verify: `cargo test --test policy_fragment --test capacity_route` passes, with
clippy and fmt.

#### Task 2.2: the hand command's kind and move, and the record

**Covers:** 2

**Files:**
- Create: `src/policy/hands.rs` (the record: read, write under a lock, remove)
- Modify: `src/hand.rs`, `src/bin/hand.rs`, `src/close/hand.rs` (remove the alias's record), `commands/hand/help.md`, `commands/close/help.md`
- Test: `tests/hand_command.rs`, `tests/close_hand.rs`

The command's form becomes `gc weforge-method hand <rig|city> <slug> [--repo
<path>] [--no-attach] [--kind <kind>] [--move <up|down> --reason <text>]`, by
Decisions 12, 13 and 18 and the spec's "A hand". In a table of today's shape
it starts as today, says once on standard error that the city has no policy
yet, and refuses `--kind` and `--move` with that reason. In the new shape, in
this order, before any worktree is made: an open session for the alias refuses
`--kind` and `--move` and otherwise attaches as today; the bead and its phase
give the kind, or `--kind` does; `--move` needs `--reason`, a bead, and a
caller that is the Mayor or a person; the move's class must exist for the
provider. Then the worktree, the move's comment on the bead (`Policy move:
<kind> one tier <up|down>: <reason>`) and its mark
(`weforge.policy.moved=<kind>:<up|down>`), the record, and the session. A new
output line, `kind: <kind> <tier> <model>@<effort>`, with ` moved <up|down>`
where it was, follows `branch:`. `close hand` removes the alias's record after
the session closes and prints `released: kind record` where it did.

- [ ] **Step 1: Write the failing tests.**
  In `tests/hand_command.rs`, with the double answering the store's listings:
  a kind read from each of the four phases; `--kind` with a bead that has no
  phase, and its refusal against a bead with one; the refusal where neither
  tells, with no worktree made and no session started; two beads refused; the
  move's comment and mark written before `session new`, and its refusal from a
  session whose `GC_ALIAS` is not `mayor`; `--kind design` refused from a
  session whose `GC_ALIAS` is not `mayor` and taken from one that is; a second
  run for an open slug with `--kind` refused; an open session whose record is
  design while its bead's phase is plan refused, naming `gc session close`; the record holding the kind and provider; and a city of
  today's shape starting as today. In `tests/close_hand.rs`: the record
  removed.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the record, the command's reading and the close's removal.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test hand_command --test close_hand` passes, with clippy
and fmt.

#### Task 2.3: the launcher starts a hand on its kind

**Covers:** 3

**Files:**
- Modify: `src/launch.rs`, `pack.toml`'s comment on the hand's provider
- Test: `tests/launch.rs`

By Decision 14. The launcher finds the city from `GC_CITY_PATH` or `GC_CITY`,
as its log does, reads the table, and in the new shape the record for
`GC_ALIAS`; resolves the kind on the recorded provider with the recorded move;
and replaces the two values in the arguments it passes on. The unit tests of
`arguments` stay; a new pure function, `with_policy(program, args, model,
effort) -> Vec<OsString>`, does the replacement and is tested beside them.

- [ ] **Step 1: Write the failing tests.**
  Unit tests of `with_policy`: Claude's `--model` and `--effort` replaced
  where present and inserted where absent, every other argument kept in its
  order, the prompt last; Codex's `--model` and `-c model_reasoning_effort=`.
  In `tests/launch.rs`, the launcher run with the test double as `claude`
  recording its arguments: a hand with a record starts on its kind's model and
  effort; a restart with the same record starts on the same; a start with no
  record starts as passed and writes one line to `launch.log`; a table that
  cannot be read starts as passed with a line; a city of today's shape starts
  as passed with no line; and nothing is written to standard output or error.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the replacement.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test launch` and `cargo test --lib launch` pass, with
clippy and fmt.

#### Task 2.4: the pack's `policy` check, the help and the README

**Covers:** 4

**Files:**
- Create: `doctor/policy/doctor.toml`, `doctor/policy/help.md`, `doctor/policy/run.sh`, and a `policy check` form in `src/bin/policy.rs`
- Modify: `src/pin.rs` (`policy apply` after a move in a city of the new shape), `commands/pin/help.md`, `commands/policy/help.md`, `commands/hand/help.md`, `README.md`
- Test: `tests/policy.rs`, `tests/doctor.rs`, `tests/pin.rs`

By Decision 26, in the form of the pack's other checks
(`doctor/models-current/`): `run.sh` execs `weforge-policy check --city
"${GC_CITY_PATH:?}"`; exit 0 level, 1 a warning, 2 a failure; the first line
counts each, the rest name them. The help and the README say what `policy
apply` writes and when an owner runs it, what the hand command reads and
refuses, and what the launcher does.

- [ ] **Step 1: Write the failing tests.**
  `policy check` with each warning and each failure alone, and level; the
  doctor's directory has the three files the pack's other checks have
  (`tests/doctor.rs`'s existing mechanism); the pin's move in a city of the new
  shape runs `weforge-policy apply` after it and in one of today's shape does
  not (`tests/pin.rs`, with the double).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the check, the help and the passages.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`, detached.

Verify: the named tests pass; `nix flake check` passes from its log's end.

### Part 3: weforge-method, an agent's start

Repository and path as part 1's. One convoy over Tasks 3.1 to 3.4, slung
after part 2 merges. It changes `weforge-policy` and adds the pack's overlay,
so its delivery is the program's on Babbie before the pin moves (Task 6.1),
and from the move every Claude session the city starts is staged the hooks and
agent types at its next start. In a city of today's shape those hooks print
nothing and let every call through, and nothing reaches a Codex session, whose
hooks, agent types and trust flag the fragment writes only in the new shape. The part is done when the resolver's files, `policy move`,
`policy admit` for each harness's agent tool, the shell, the workflow and the
model switch, `policy run`, the overlay, the fragment's additions, their help
and the README's passages are on `main`.

**Requirements**

1. The resolver keeps its file of what it let through and its file of the
   Mayor's moves, and `policy move` records a move from the Mayor or a person
   and refuses one from any other session.
2. `policy admit`, given each harness's agent call, sets the kind's model and
   effort, lets a lower one through, refuses a higher one or one the table
   does not hold with the kind, the tier and the table's path, admits the
   Mayor's move once and lets an unused one lapse after ten minutes, and fails
   open.
3. `policy admit` refuses a shell command that starts a harness's session and
   a workflow's script naming a model or an effort above the research tier, and
   records a change of the session's own model; `policy run` starts a second
   harness on a kind's model and effort.
4. Every session the city starts is given the hooks and the agent types, in
   Claude Code by the overlay and in Codex by the overlay and the fragment.

#### Task 3.1: the resolver's files and `policy move`

**Covers:** 1

**Files:**
- Create: `src/policy/record.rs` (`policy.jsonl`, `moves.jsonl`: append under a lock, prune, read)
- Modify: `src/bin/policy.rs`, `commands/policy/help.md`
- Test: `tests/policy_record.rs`

By Decisions 18 and 20 and the spec's "The Mayor's move at this door". `policy
move <kind> <up|down> --reason <text>` checks the caller, the kind and that a
class lies beyond on the caller's provider, writes a `made` line, and prints
`moved: <kind> <up|down> for the next agent, within ten minutes`. A function
`take(kind, now)` returns the oldest `made` move of that kind not used and not
older than ten minutes, writing `used` with the call; reading the file writes a
`lapsed` line for each `made` move older than ten minutes and not used. The
append and the pruning reuse `src/capacity/readings.rs`'s locked append.

- [ ] **Step 1: Write the failing tests.**
  A move from `GC_ALIAS=mayor`, from no `GC_ALIAS`, and its refusal from
  `GC_ALIAS=liaison`; one move taken once and a second take finding none; a
  move at nine minutes taken and at eleven lapsed, with its `lapsed` line
  written once; two moves taken in order; `policy.jsonl` pruned by the readings'
  rule and `moves.jsonl` never.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the files and the form.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test policy_record` passes, with clippy and fmt.

#### Task 3.2: `policy admit` at each harness's agent tool

**Covers:** 2

**Files:**
- Create: `src/policy/admit.rs`
- Modify: `src/bin/policy.rs`, `commands/policy/help.md`
- Test: `tests/policy_admit.rs`, with fixtures `tests/fixtures/policy/` holding each harness's hook input as facts 9 and 12 record it

By the spec's "The answer", "Which kinds a session may give its own agents"
and "When the hook itself fails", and Decisions 15 to 18. `policy admit` reads
one JSON event on standard input and dispatches on it:

- Claude `PreToolUse` with `tool_name` `Agent`: the kind from `subagent_type`
  (`weforge-method-<kind>`, else research); refused if the kind is beyond the
  four and the caller is not the Mayor or a person; a pending move taken for
  the Mayor; the call's `model` read as its short name's class and its
  `effort` by the list's order; then the five cases of "The answer". Allowed:
  `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","updatedInput":<tool_input with model set to the class's short name and effort set>}}`,
  where a call that named a lower model keeps it with its class's effort.
  Refused: `permissionDecision: "deny"` with a reason that carries the kind,
  its tier, the table's path and that the Mayor has the one-tier move.
- Codex `PreToolUse` with `tool_name` ending in `spawn_agent`: the same, with
  `agent_type` for the kind, the call's `model` read by the table's Codex
  models and `reasoning_effort` for the effort, and `updatedInput` the whole
  `tool_input` with `model` and `reasoning_effort` set, the encrypted `message`
  kept. Where `agent_type` is not the pack's and names a file found in
  `$CODEX_HOME/agents/`, the hook's `cwd`'s `.codex/agents/`, or `[agents.<name>]
  config_file` in `$CODEX_HOME/config.toml`, the file's `model` and
  `model_reasoning_effort` are read as the call's own (fact 12).
- Claude `PostToolUse` on `Agent` and Codex `SubagentStart`: a `ran` line with
  the session, the call or the child, and the model that ran
  (`tool_response.resolvedModel`; the event's `model`). No output.
- `SessionStart` in either harness: a `session` line (Decision 20). No output.
- Claude's `fork` type: Decision 18's reading of the session's own model.

Each admitted call writes an `agent` line with `session_id`, `tool_use_id`,
`GC_ALIAS`, the kind, provider, model, effort and the move, and each refused
call a `refused` line with the kind, its tier and the alias; a Codex line adds
`task_name`. In today's shape: no output, exit 0. On any failure: Decision 17.

- [ ] **Step 1: Write the failing tests.**
  For each harness, from the fixtures: a call with no model (set to the
  kind's), with the kind's model, with a lower one (kept, its class's effort),
  with a higher one (refused), with a model the table does not hold
  (refused), with a lower and a higher effort; an unknown type read as
  research; a type beyond the four from `GC_ALIAS=mayor` (admitted at its kind)
  and from `GC_ALIAS=liaison` (refused); the Mayor's move admitted once, a
  second agent not moved, a lapsed move not applied; a Codex agent file naming
  a model above its kind refused; the refusal's JSON carrying the kind, the
  tier and the path as values the test finds; a table that cannot be read (no
  output, exit 0, a `failure` line); a table of today's shape (no output, no
  line); no `capacity.toml` at all (no output, no line); a `PostToolUse`
  writing a `ran` line under the call's id; a `SessionStart` writing a
  `session` line; a `fork` from a session whose transcript's newest line ran
  Fable refused, and one from a session on Sonnet admitted. Each admitted
  call's `agent` line and each refused call's `refused` line read back.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write `admit`.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test policy_admit` passes, with clippy and fmt.

#### Task 3.3: the shell, the workflow, the model switch, and `policy run`

**Covers:** 3

**Files:**
- Create: `src/policy/run.rs`, `src/policy/shell.rs`
- Modify: `src/policy/admit.rs`, `src/bin/policy.rs`, `commands/policy/help.md`
- Test: `tests/policy_run.rs`, `tests/policy_admit.rs`

By the spec's "A second harness started from the shell" and Decision 19.

- **The shell.** A `PreToolUse` on `Bash` (both harnesses name it so) reads
  `tool_input.command` as written: split at `;`, `&&`, `||`, `|`, `&` and
  newlines; in each command skip leading `NAME=value` words; the program is
  the next word's last path segment. Where it is `claude` or `codex` and the
  rest of that command is not one of the forms that start no session
  (`--version`, `-v`, `-V`, `--help`, `-h`, Claude's `auth status`, Codex's
  `login status`), the command is refused, naming `gc weforge-method policy
  run <kind> --provider <provider> -- <arguments>`. Nothing inside a quoted
  argument or another program's arguments is read. Every other command gets
  no output.
- **The workflow.** A `PreToolUse` on `Workflow` reads `tool_input.script` for
  `model:` and `effort:` followed by a quoted literal; one above the research
  tier's class or effort is refused; otherwise no output.
- **The model switch.** A `PreModelSwitch` writes a `switch` line with the
  session, `from_model` and `to_model`, and lets it through.
- **`policy run <kind> --provider <provider> -- <arguments>`** offers the
  same kinds as the agent tool, takes the Mayor's pending move, refuses a
  provider with no model at the kind's tier, and refuses arguments that name a
  model or an effort (`--model`, `-m`, `--effort`, a `-c` setting
  `model`, `model_reasoning_effort` or `review_model`). It writes a `run` line,
  It also refuses the arguments by which a harness would take another model
  or settings: Claude's `--fallback-model`, `--settings` and `--agents`,
  Codex's `--profile` and `-p`. Then it replaces itself with `claude --model
  <id> --effort <e> <arguments>`, with the environment the fragment gives a
  Claude session (the floor, the short names and the two switches, Decision
  9), or `codex <the fragment's Codex arguments, Decisions 9, 15 and 16>
  --model <id> -c model_reasoning_effort=<e> <arguments>`, its own options
  before the arguments, since Codex takes its global flags before a subcommand
  such as `exec` (fact 13). In today's shape it
  says the city has no policy and starts nothing (exit 2).

- [ ] **Step 1: Write the failing tests.**
  Shell: `codex exec hi`, `claude -p x`, `cd /tmp && codex`, `FOO=1 claude`
  refused; `codex --version`, `claude --help`, `codex login status`, `grep
  codex notes.md`, `echo claude`, `bash -c 'codex exec hi'` let through.
  Workflow: a script with `model: 'opus'` refused, with `model: 'sonnet'` and
  with none let through. Switch: a line written. `policy run`, with the double
  as `claude` and `codex` recording arguments and environment: each provider's
  command line and environment; a kind beyond the four from a session that is
  not the Mayor's refused; a provider with no model refused; `-- --model x`,
  `-- --fallback-model x` and `-- --profile x` refused; a Codex command line
  whose global options precede `exec`; a `run` line written.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the doors and the form.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test policy_run --test policy_admit` passes, with clippy
and fmt.

#### Task 3.4: the overlay, the fragment's additions, the help and the README

**Covers:** 4

**Files:**
- Create: `overlay/per-provider/claude/.claude/settings.json`, `overlay/per-provider/claude/.claude/agents/weforge-method-<kind>.md` for each of the nine kinds
- Modify: `src/policy/fragment.rs` (Codex's trust flag, hooks and agent types), `commands/policy/help.md`, `README.md`
- Test: `tests/pack.rs`, `tests/policy_fragment.rs`

By Decisions 15 and 16 and fact 1. The settings file holds `hooks` only. Each
agent file's frontmatter holds `name` and `description` and no `model` or
`effort`; its body says, in two sentences, that it is work of that kind and
that the city's policy sets its model. The Codex declarations' descriptions
are the same words, from one list in `src/policy/mod.rs` that the fragment and
a test read; the agent files are written from it by hand and a test checks
that each file's `name` is the list's. The README's passage says what reaches
a session and the doors' refusals, and that a Codex session takes the trust
flag, with its reason.

- [ ] **Step 1: Write the failing tests.**
  `tests/pack.rs`: the overlay's settings file parses; every hook command in
  it is byte-identical (fact 11); it registers the events and matchers of
  Decision 16; one agent file for each kind, each `name`
  `weforge-method-<kind>`, none with a `model` or `effort`; no
  `overlay/per-provider/codex/` file. `tests/policy_fragment.rs`: Codex's
  `args_append` holds `--dangerously-bypass-hook-trust`, the three hooks' `-c`
  settings, each parsing as TOML and naming the same command as Claude's, and
  one `agents.weforge-method-<kind>.description` for each kind; none of it in a
  table of today's shape.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the overlay, the fragment's additions and the passages.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`, detached.

Verify: the named tests pass; `nix flake check` passes from its log's end.

### Part 4: weforge-method, the convoy

Repository and path as part 1's. One convoy over Tasks 4.1 to 4.3, slung after
part 3 merges, before any design of declared-wiring's is built (The order).
It changes `weforge-capacity`, so its delivery is the program's on Babbie
(Task 6.1). In a city of today's shape the route tool and the card work as
today, `route set` included. The part is done when the route tool reads kinds
behind `usable`, `route assign`, what it leaves on the part, the card's Routes
line for kinds, the refusal of `route set` in a table of kinds, their help and
the README's passage are on `main`.

**Requirements**

1. In a table of the new shape the route tool reads a proof as its kind's,
   decides whether a model may take a kind in one function, refuses `route
   set`, proves kinds, shows each convoy kind with its providers and each
   rig's assignment, and writes every rig's assignment and proof into the
   fragment.
2. `route assign` chooses, for a part's rig, which provider implements and
   which reviews, as a pair, by the meters' room and the proven models; leaves
   an assignment standing while a build runs in the rig; names the proving run
   where the chosen pair is unproven; and writes on the part what was
   assigned and each move with its reason.
3. The card's Routes line shows each convoy kind's tier, the providers that
   can take it with their proof, and each rig's standing assignment.

#### Task 4.1: the route tool reads kinds

**Covers:** 1

**Files:**
- Modify: `src/capacity/routes.rs`, `src/policy/fragment.rs` (the assignments' and proofs' entries)
- Test: `tests/capacity_route.rs`

By Decisions 21, 22 and 25. `standing` gains its new-shape reading; `usable`
is new; `State` gains `assignments`, defaulted so an old `routes.json` loads;
`show`, `set` and `prove` take their new-shape paths; every writing form in the
new shape renders the fragment through `policy::fragment`, listing the agents
as `policy apply` does.

- [ ] **Step 1: Write the failing tests.**
  In the new shape: a proof `implement=claude-sonnet-5-5@high` read as
  implement's and proven at middleweight `high`; `janitor=...` read as
  upkeep's; a proof at `medium` due where the class's effort is `high`;
  `usable` for each of its three answers; `route set` refused naming `route
  assign`; `route prove --rig alpha implement=gpt-6.1-terra
  review=claude-sonnet-5-5` opening its task with the pairs at the classes'
  efforts and writing its entries; `route prove --rig city upkeep=...` alone
  allowed in the city; `route show` listing each convoy kind and an
  assignment; a routes state of WeForge's shape on 2026-11-19 (`city` with
  `implement` and `review`, `rigs` with one rig's `implement`, no proofs)
  loaded in the new shape, its entries dropped with one line said and left out
  at the first write. Every existing test of today's shape passes unchanged.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the kinds' paths.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test capacity_route --test policy_fragment` passes, with
clippy and fmt.

#### Task 4.2: `route assign`

**Covers:** 2

**Files:**
- Create: `src/capacity/assign.rs`
- Modify: `src/capacity/routes.rs` (the `Assign` subcommand), `src/capacity/card.rs` (the room and freshness functions made public where `assign` calls them)
- Test: `tests/capacity_assign.rs`

`gc weforge-method route assign <part|city> [--implement <provider>]
[--review <provider>] [--move <kind>=<up|down>] [--reason <text>]`, by the
spec's "The assignment", "How long it stands" and "What it leaves on the part",
and Decisions 23 to 25. The part's rig is the rig whose prefix its id carries
(`gc rig list --json`); `city` assigns upkeep. `--reason` is required with a
named provider or a move. The rule, in this order: the providers that can take
each kind (a model at the kind's tier, moved where `--move` says); among pairs
of two different providers, implementing on the one
with most room, a provider with no fresh reading after every fresh one, a
provider with no room not chosen while another can take the kind; with three
or more, the two with most room; with one, both kinds on it; with no fresh
reading at all, nothing chosen and the Mayor asked to name the providers. A
rig with an assigned build running keeps its assignment. Only then are the
chosen pair's models read through `usable`: where one is unproven or due, the
form prints the `route prove` to run for that pair and changes nothing, so
that the meters choose the pair and the proof decides only whether it runs as
a proving run. Output,
one line each: `assigned: <rig|city> implement <model>@<effort> on <provider>,
review <model>@<effort> on <provider>`, `meter: <provider> <word>` for each
provider, `stands: <rig> runs <part's build>; the new build runs on it`,
`one model: <why>`, `prove: route prove --rig <rig> <pairs>`, `recorded: <part>`,
`reloaded: soft`. Store IDs appear only in this output, which is the Mayor's.

- [ ] **Step 1: Write the failing tests.**
  With the double answering the meter's readings, the rig list, the convoy
  listing and the bead writes: one provider; two; three; a provider that can
  take only one of the two kinds, so that the pair of two providers is still
  found; one meter stale; all stale; a meter with no room; a rig with a build
  slung and running, and one parked (open and slung); a derived, unslung
  convoy not counted; a provider with no proven model, naming the proof; a
  named provider; a move; what is written on the part, and a second
  assignment of the same part adding a comment and replacing nothing; `city`
  for upkeep.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the assignment.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test capacity_assign` passes, with clippy and fmt.

#### Task 4.3: the card's Routes line, the help and the README

**Covers:** 3

**Files:**
- Modify: `src/capacity/card.rs`, `commands/route/help.md`, `commands/capacity/help.md`, `README.md`
- Test: `tests/capacity_card.rs`

By the spec's "What retires": in the new shape the Routes line shows each
convoy kind's tier, each provider's model at it with its standing from
`usable`, and each rig's standing assignment; the card's JSON carries the same
as fields. The route help gains `assign` and the new shape's refusals; the
README's passage on the route tool says the assignment and the retirement of
the swap in a city whose table names kinds.

- [ ] **Step 1: Write the failing tests.**
  The card's JSON in the new shape carries each convoy kind, its tier, the
  providers with their standing and the assignments; the text card's Routes
  line is present. Today's shape's card tests pass unchanged.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the line, the help and the passage.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`, detached.

Verify: the named tests pass; `nix flake check` passes from its log's end.

### Part 5: weforge-method, the audit

Repository and path as part 1's. One convoy over Tasks 5.1 to 5.3, slung after
part 4 merges. It changes `weforge-policy` and adds an order and a check, so
its delivery is the program's on Babbie (Task 6.1). In a city of today's shape
the audit says the city has no policy and finds nothing. The part is done when
`policy audit`, its order and check, `policy moves`, a person's change read as
theirs, their help and the README's passage are on `main`.

**Requirements**

1. `policy audit` reads the city's sessions as Gas City lists them and each
   harness's record of what ran in them and in their agents, compares the model
   and effort with what the table, the fragment, the hand's record, the
   assignment and the resolver's file let through, and reports what matches
   nothing, what ran above it, a second model, a faster tier, a person's change
   and a change made inside a session.
2. `policy moves` lists the moves with their kind, direction and reason, how
   the work of a moved bead ended, and a count by kind and direction.
3. An order runs the audit every hour and mails the Mayor once for each
   finding, and a check of the pack shows the findings.

#### Task 5.1: `policy audit`

**Covers:** 1

**Files:**
- Create: `src/policy/audit.rs`, `src/policy/records.rs` (reading Claude's and Codex's records)
- Modify: `src/bin/policy.rs`, `commands/policy/help.md`
- Test: `tests/policy_audit.rs`, with fixtures `tests/fixtures/policy/` holding a Claude session file and its subagent files and Codex rollouts as facts 10 and 14 record their fields

By the spec's "The audit" and "A person's change", and Decision 27. `policy
audit [--since <duration>]`, by default the last day. For each listed session:
what it may run (an agent of the configuration: its entry in the fragment as
`policy::fragment` renders it for its rig, a proof's or an assignment's entry
included; a hand: its record; nothing found: the research tier), then each
assistant line or turn of the session's record compared with it; each
subagent compared with the `agent` line joined by `tool_use_id` (Claude: the
subagent's `.meta.json` `toolUseId`; Codex: `task_name` and the child's
`agent_path`), a workflow's agents with the research tier; an `advisorModel`
on a line where `second = "none"`, a `usage.speed` other than `standard` or a
`service_tier` where `speed = "standard"`. A `switch` line makes the session's
later lines a person's choice, reported as such; a change of model in a
session's record with no `switch` line is reported as made inside the session.
Output, one line each: `finding: <alias> <what> let through as <kind> ran
<model>@<effort>`, `person: <alias> changed to <model>`, `unread: <alias>`, and
a last line counting each.

- [ ] **Step 1: Write the failing tests.**
  Work that matches; a session with nothing that lets it through; a model
  above and an effort above; an advisor line; a subagent above its admitted
  line; a workflow agent above research; a session of the machine that Gas
  City does not list (never read: the double's listing leaves it out and the
  test checks the file was not opened, by giving it no read permission); a
  person's switch and the agent started after it (still its kind's); a
  record not found (`unread`); a session Gas City no longer lists, read from
  its `session` line; a session started before the first `applied` line, not
  audited; a session compared with the `applied` line before its start and not
  a later one.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the readers and the comparison.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test policy_audit` passes, with clippy and fmt.

#### Task 5.2: `policy moves`

**Covers:** 2

**Files:**
- Modify: `src/policy/record.rs`, `src/bin/policy.rs`, `commands/policy/help.md`
- Test: `tests/policy_record.rs`

By the spec's "How the Mayor learns from its moves". `policy moves` lists the
moves of the file of moves and of the beads that carry
`weforge.policy.moved` (`gc bd list --all --json -n 0` filtered by the key, in
the city's scope and each rig's), each with its kind, direction, reason and
time, and for a bead how its work ended: its status, a part's merge where the
bead records one, its review rounds and its parks as the store holds them. It
ends with a count of the moves by kind and direction.

- [ ] **Step 1: Write the failing tests.**
  Moves from the file and from beads in two scopes, each with its fields; the
  count; a lapsed move listed as lapsed.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the listing.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test policy_record` passes, with clippy and fmt.

#### Task 5.3: the order, the check, the help and the README

**Covers:** 3

**Files:**
- Create: `orders/policy-audit.toml`, `doctor/policy-audit/doctor.toml`, `doctor/policy-audit/help.md`, `doctor/policy-audit/run.sh`
- Modify: `src/policy/audit.rs` (`--mail`), `commands/policy/help.md`, `README.md`
- Test: `tests/policy_audit.rs`, `tests/order.rs`, `tests/doctor.rs`

By Decision 28. The order is as `orders/capacity-meter.toml`: city scope, no
work gate, cooldown, one hour, a timeout of two minutes, `exec = 'weforge-policy
audit --mail'`. `--mail` sends `gc mail send mayor` once for each finding not
in `audit-mailed.jsonl`, then records it there. The check runs the audit over
the last day and warns with its findings. The README's passage says what the
audit reads and whom it tells.

- [ ] **Step 1: Write the failing tests.**
  `--mail` sends one mail per finding and none for a finding mailed before; the
  order's manifest parses with its fields (`tests/order.rs`'s mechanism); the
  check's directory has its three files.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the mail, the order, the check and the passage.**
- [ ] **Step 4: Run them and see them pass,** then `nix flake check`, detached.

Verify: the named tests pass; `nix flake check` passes from its log's end.

### Part 6: weforge, the city: the deliveries, the proof and the city's table

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `model-policy`. The Mayor's,
in the city's scope beneath the change's epic. Tasks 6.2 and 6.3 are hands',
each started by the Mayor with `--no-attach` and charged by its three steps;
the deploys are the Mayor's under the operator's standing decision on deploys;
the rest are the Mayor's, with the operator through the liaison where a session
they work in restarts. Done when the change's completion, the spec's
"Completion", is recorded on the epic.

**Requirements**

1. Each of parts 1 to 5 is delivered: its programs on Babbie, the pin moved,
   and in the city nothing changed.
2. A scratch city shows the whole policy working with the real harnesses
   before WeForge's city takes it.
3. WeForge's city's table takes the new shape with its tiers, reasons, ties
   and the efforts proposed; `city.toml` names no model; `AGENTS.md` says how
   a hand gets its model; the policy takes effect.
4. The proving runs the table calls for are slung on work the city was going
   to do.
5. The completion is recorded, and what the spec leaves to the Mayor is filed
   or done.

#### Task 6.1: each part's delivery (the Mayor; the deploy)

**Covers:** 1

After each of parts 1 to 5 merges: deliver its programs by `docs/delivery.md`,
beside other changes' deliveries where the timing allows, so that the pin,
which follows the pack only once its programs are installed (ADR 0031), is not
held behind it. Parts 2 and 5 add doctor checks and part 3 the overlay, so a
move opens a route audit, which is information under the route rule. Part 3's
move stages the hooks into every session at its next start; in a city of
today's shape they print nothing. Record on the epic, for each part, the merge
delivered, the installed build (`/run/current-system/sw/bin/weforge-forge
--version`), the pin's commit, and that `gc weforge-method policy show` says
the city has no policy yet.

Verify: `packs.lock` names part 5's merge or later, and `gc weforge-method
policy show` in the city says it has no policy.

#### Task 6.2: the proof in a scratch city (a hand)

**Covers:** 2

After part 5's delivery, a hand in weforge-method makes a scratch city as the
plan's readings ran theirs ("How it ran"), under
`/var/mnt/scratch/model-policy/proof/`, on the city's pins, importing the pack
at part 5's merge with its programs first on the scratch city's `PATH`, a
stand-in in front of the hand's provider, and a table in the new shape with
this plan's efforts. It shows, recording each with its evidence:

1. `policy apply` writes a fragment the city loads, and `gc config show` gives
   each agent its kind's model and each provider the floor, the short names
   and the switches; an agent removed from the configuration is mended by a
   second `policy apply`.
2. A hand started with `--kind plan` reaches the stand-in with Opus at the
   plan tier's effort, and one with no record with the research tier's.
3. In a print-mode Claude session started with the settings Gas City writes
   for the scratch city (as the readings ran theirs, Haiku as the parent): an
   Agent call for `fable` from a session whose `GC_ALIAS` is not `mayor` is
   refused with its kind, tier and table; a call with no model runs at the
   research tier; a `weforge-method-design` call from `GC_ALIAS=mayor` is
   admitted at design's tier (the call only, ended before it spends: the
   `PostToolUse` line or the subagent's first line suffices); the advisor is
   absent from the transcript.
4. In a Codex session started as Gas City starts one, with the fragment's
   arguments: the hook runs, a spawn above its kind is refused, and a
   `weforge-method-research` spawn runs at the research tier.
5. `policy audit` over those sessions reports what the runs make it report,
   a session that has closed and that Gas City no longer lists among them.
6. A soft reload after `policy apply` changes a running named session's, a
   running hand's and a running pool worker's model: which of them Gas City
   keeps running and which it drains or restarts, so that Task 6.4 can choose
   its moment.

Every harness run uses the lightweight or middleweight tier for its parent and
asks for the word `ok`. The hand records the readings in
`docs/superpowers/builds/model-policy-proof/readings.md` on a branch
`model-policy-proof` of weforge-method, pushed with `git push -o no-sync rad
refs/heads/model-policy-proof:refs/heads/model-policy-proof`, stops and
removes the scratch city, records that it is gone, and mails the Mayor once
with `--notify`. A behaviour that differs stops the part: the mail names it
with its evidence, and it is filed as a finding of this change before Task 6.3.

Verify: the readings hold each of the six with its evidence and the scratch
city's removal; the Mayor merges the branch by the form for a hand's branch.

#### Task 6.3: the city's files (a hand)

**Covers:** 3

On the city's branch `model-policy`, in the city's files as they stand when the
hand starts (The order, for factory-definition's part 8):

- `capacity.toml`: the header's comment says what the table now holds; each
  class's entries gain `effort = "high"` (The efforts proposed); `[policy]`
  with `speed = "standard"` and `second = "none"`; the kinds of the spec's "The
  kinds' tiers", this city's column, each `why` the reason that column gives,
  design and orchestrate tied to `claude`, orchestrate's roles `mayor` and
  `weforge-method.liaison`, implement's and review's roles as today's groups'
  with their formula, upkeep's role `dog` with `the dog's orders`; the groups
  removed. `mayor_provider` and the meters stay.
- `city.toml`: `[providers.claude]` and `[providers.codex]` are removed, and
  the settings they held beside their model, effort and `env` (today
  `ready_delay_ms = 0` for each) become a `[[patches.providers]]` entry each
  (amended 2026-11-29 by model-policy-repair and ADR 0038: Gas City 1.5.1
  drops the fragment's `option_defaults` for a provider `city.toml` also
  declares, so the fragment declares both); the Mayor's and the liaison's
  patches lose `option_defaults`; the comments that named a model
  say instead that the city's table sets every agent's model through the
  fragment `policy apply` writes, and why.
- `AGENTS.md`: the paragraph on a hand's model says that a hand starts on its
  kind's tier, read from the phase of its bead or named with `--kind`, and
  that the Mayor's move is `--move` with its reason.

Before committing, the hand runs `gc weforge-method policy show --city
<the branch's worktree>` and records that it reads the table whole. It commits
in two commits, the table first with the subject `Give the city its model
policy`, then `city.toml` and `AGENTS.md` with the subject `Name no model in
the city's configuration, which its table now sets` (Task 6.4 takes them one
at a time), and pushes with `git push -o
no-sync rad refs/heads/model-policy:refs/heads/model-policy`, and mails the
Mayor once with `--notify`.

Verify: on the branch, `grep -c 'model =' city.toml` prints `0`, and `policy
show` against the worktree prints every kind with its tier.

#### Task 6.4: the policy takes effect (the Mayor)

**Covers:** 3

Labelled `deploy`. With part 7 derived and ready to sling, and after asking the
liaison with `--notify` that the city's table will change every session's
model at its next start, and going ahead when it answers, at a moment when no
build runs that the change would drain (Task 6.2, item 6): merge the city's
branch by the form for a hand's branch in its two commits' order. First the
table: pull the commit that changes `capacity.toml` alone into
`~/cities/weforge` and run `gc weforge-method policy apply`, so that the
fragment names every agent's model while `city.toml` still names its own; then
the commit that removes `city.toml`'s models, pulled with a second `policy
apply`, so that no session starts in a window with neither. The first apply
exits 1 and names `city.toml`'s provider declarations, which the second commit
removes; the second apply passes, and `policy check` then has no `floor`
failure (amended 2026-11-29, ADR 0038). Record the routes
state before and after the first apply (Decision 21). Run `route assign` for
part 7 and sling it at once (The order). Record
on the epic the merge, the fragment written, `policy show`'s line for each
kind, that `gc weforge-method policy check` is level or what it names, and the
time the policy took effect. The Mayor and the liaison take the policy at
their next fresh start; the Mayor takes its handoff at the next seam, its note
naming the spec's passages it works from until part 7 merges, and asks the
liaison to take its own fresh start. Running hands keep their model until they
start again.

Verify: `gc config show` in the city gives `mayor` the orchestrate tier's
model, and the fragment holds an entry for every agent `gc agent list --json`
lists.

#### Task 6.5: the proving runs (the Mayor)

**Covers:** 4

The Mayor opens each run of "The proving runs" with `route prove` as the route
rule in force says, each alone in its rig: upkeep's in `--rig city`, ended on
the janitor's next completed order run; Terra implementing with a review on
Sonnet on the first convoy part slung after Task 6.4 in a rig where no other
build runs; and a review on Terra on the next. Until a middleweight review
passes, other slings move the review up, as The proving runs says. Each run's
close (`route proved` or `route failed`) is recorded on the epic with its merge
or run, and, for the first, that its part's bead carries what was assigned and
that the audit found each ran so.

Verify: `gc weforge-method route show` lists each pair proven or names its
failed task, and each is recorded on the epic.

#### Task 6.6: the completion (the Mayor)

**Covers:** 5

The Mayor records on the epic, against the spec's "Completion", each condition
with its evidence (The spec's completion, mapped), files what the spec and this
plan leave to it, and closes the build's phase bead when every part has merged.

Verify: the epic holds the record.

### Part 7: weforge-method, the words that assume it

Repository and path as part 1's. One convoy over Tasks 7.1 to 7.3, derived
before Task 6.4 and slung by it on a proven pair, Sonnet implementing and the
review moved up to Opus (The proving runs). It changes no program and the Mayor's fragment, so
its merge moves the pin at a time publish sets and restarts no session but by
the fragment's re-pour, which each session takes at its next start. The part
is done when the Mayor's fragment, the decision record, the amendments of ADRs
0007, 0026 and 0027, the roadmap and, where factory-definition's part 4 has
merged, the template's table are on `main`.

**Requirements**

1. The Mayor's fragment gives the policy: the table as its guidance, the move
   and when it is for, the assignment in place of the swap, the reading of its
   moves and the proposal to the operator; its paragraph on premium models is
   replaced by the table and its section on standing proofs is written for
   kinds.
2. A record states the decision and amends ADRs 0007, 0026 and 0027.
3. The roadmap and the pack's template for a city carry the change.

#### Task 7.1: the Mayor's fragment

**Covers:** 1

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md` (its Capacity, From the approved plan to a build, Hands and work that stops, and Standing proofs sections)
- Test: `tests/fragment.rs`

By the spec's "Records and documents" and "How the Mayor learns from its
moves". The Capacity section: the table is the Mayor's guidance on which model
does which work, read with `policy show`; a piece of work that does not fit
its kind is moved one tier with `policy move` for the Mayor's own agent,
`--move` on the hand command, or `--move` on `route assign`, each with its
reason, and the move is for rare cases, designing on the premium tier being
the normal case and spending none; before a move the Mayor reads `policy
moves` for that kind, and where moves of one kind in one direction recur, it
proposes to the operator, through the liaison, that the kind's default or its
reason change, since the operator changes the table and the Mayor does not.
The paragraph on premium models gives way to the table. From the approved plan
to a build: `route assign` at each sling, in place of the swap. Hands and work
that stops: a hand takes its change's next phase by `gc session close` and the
hand command again, never a restart on its old record. Standing proofs:
a proof belongs to a kind on a model at its tier's effort, read through `route
show`, and a proving run is named by the assignment. The audit's mail is what
the Mayor acts on when a session ran otherwise. Every rule with its reason.

- [ ] **Step 1: Change the tests that pin these sections' words.**
  In `tests/fragment.rs`, a test that asserts a phrase of the four sections
  is turned into a check that the fragment renders with the pack's other
  fragments without error, or removed where such a check exists; no test
  asserts the new words.
- [ ] **Step 2: Rewrite the four sections.**
- [ ] **Step 3: Run the fragment tests.**

Verify: `cargo test --test fragment` passes, and `gc`'s rendering of the
fragment, as the test does it, gives no error.

#### Task 7.2: the decision record and its amendments

**Covers:** 2

**Files:**
- Create: `docs/adr/<the series' next number>-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-refused-at-the-harness-s-doors-and-reported.md`
- Modify: `docs/adr/0007-capability-tiers-separate-work-from-models.md`, `docs/adr/0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md`, `docs/adr/0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md`

The record, Proposed, in the series' form (ADR 0001), states the decision of
the spec's "Records and documents" with its context (the intent and the gap it
names), the options the spec's "Approaches" weighed, and its consequences:
the doors and what each refuses, the audit, what the policy does not claim,
the trust flag Codex sessions take. Each of the three amended records gains an
"Amended" line under its status, as ADR 0007's existing amendment reads, saying
what the spec's list says of it, with a link to the new record. No record is
proposed in weforge-commons: its `CONTRIBUTING.md`, read at `6f34f1c`, has no
sentence on which model does which work, and its ADR 0027 leaves capacity's
steering to the Mayor, which this change keeps.

- [ ] **Step 1: Write the record and the amendment lines.**
- [ ] **Step 2: Check every link resolves** (`tests/links.rs`).

Verify: `cargo test --test links` passes.

#### Task 7.3: the roadmap and the template

**Covers:** 3

**Files:**
- Modify: `docs/roadmap.md`'s capacity, route tool and standing proofs entries; where factory-definition's part 4 has merged, `factory/template/capacity.toml`, `factory/template/routes.toml` and `factory/defaults/`'s patches
- Test: the template's own test, where it exists (`tests/template.rs`)

The roadmap's entries say the policy as a current capability. The template's
table, where it exists, takes the new shape with the pack's default tiers and
reasons (design heavyweight), the efforts of this plan, `[policy]` as Task 6.3
writes it, and the roles of the methodology the template imports; its
`routes.toml` holds the provider sections alone, the mended form of Decision
11, since an agent entry for an agent a new city lacks would stop it (fact 3),
and the city's owner runs `policy apply` after `gc init`, which the template's
instructions say; no patch in `factory/defaults/` names a model. Where factory-definition's part 4
has not merged, the Mayor has amended its task instead (The order), and this
task changes the roadmap alone.

- [ ] **Step 1: Write the roadmap's entries and, where it exists, the template's table.**
- [ ] **Step 2: Run the template's test where it exists, and the link test,** then `nix flake check`, detached.

Verify: `cargo test --test links` passes, and `tests/template.rs` where it
exists; `nix flake check` passes from its log's end.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1 | this plan's branch merged: the spec, this plan and the plan's readings | what `gc weforge-method derive` prints for part 1 |
| 2 | part 1 merged | what derive prints for part 2 |
| 3 | part 2 merged | what derive prints for part 3 |
| 4 | part 3 merged | what derive prints for part 4 |
| 5 | part 4 merged | what derive prints for part 5 |
| 7 | the city's table in force (Task 6.4), and its assignment made with `route assign` | what derive prints for part 7 |

## The beads

The Mayor makes the parts' beads at each sling: parts 1 to 5 and 7 with `gc
weforge-method derive docs/superpowers/plans/2026-11-19-model-policy.md --part
<n> --city ~/cities/weforge` in weforge-method's scope, each an epic labelled
`model-policy` and `member:weforge-method` at the change's priority, its tasks
chained in plan order; part 7's derivation before Task 6.4. Part 6 is the
Mayor's in the city's scope, a child of the change's epic labelled
`model-policy` and `member:weforge`, with its tasks as children chained in plan
order, Tasks 6.1 and 6.4 also labelled `deploy`. This planning session makes
none of them, by its charge.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 to 5 | the part before it merged |
| 6 | Task 6.1 on each part's merge; Task 6.2 on part 5's delivery; Task 6.3 on Task 6.2's readings, and on factory-definition's part 8 only as The order says which of the two carries the other; Tasks 6.4 and 6.5 on Task 6.3's merge-ready branch and part 7's derivation |
| 7 | Task 6.4 |

Task 6.6's last condition, the scratch city from the template, waits on
factory-definition's part 4 and this plan's Task 7.3, or on the amended
template task (The order).

declared-wiring waits on nothing of this change; whichever of its design and
part 4's merge comes second builds on the other, and the seam is `usable`.

## The spec's completion, mapped

| The spec's condition | Evidence |
| --- | --- |
| `policy show` prints every kind with its tier, reason and each provider's model and effort; every agent resolves to its kind's model, none to a provider's default | Task 6.4's record and `gc config show`; Task 6.2, item 1 |
| A hand charged with a plan started on the heavyweight tier and one charged with a brainstorm on the premium tier, nobody moving either | the next plan's and brainstorm's hands after Task 6.4, their `kind:` lines and the audit (Task 6.6) |
| A hand's or the liaison's agent asking for a premium model was refused in words naming its kind, tier and table; an agent naming no model ran at the research tier; an agent the Mayor gave the kind design ran at design's tier | Task 6.2, item 3, and the resolver's file in the city after Task 6.4 (Task 6.6) |
| A session of each harness started with its faster tier off and no second model | Task 6.2, items 3 and 4; the audit after Task 6.4 |
| A part built with implementing and reviewing on two providers by `route assign`, its bead naming each, the audit finding each ran so | the first proving run's part (Task 6.5), its bead and the audit |
| The Mayor moved one piece of work a tier, and `policy moves` lists it | the Mayor's first move after Task 6.4 (Task 6.6) |
| One kind's tier changed by one line of the table and changed back, `policy show` and the next start of that kind following each time | Task 6.6, with `policy apply` after each line |
| The audit's order ran 24 hours in a row and what it found reached the Mayor | the order's runs after Task 6.4 (Task 6.6) |
| A person changed the model of a session they worked in, and the audit reported it as theirs | the operator's change in a session through the liaison, after Task 6.4 (Task 6.6) |
| The architecture record is in the series | Task 7.2 on `main` |
| A scratch city made from the pack's template, with one provider, starts with a policy in which no kind takes the premium tier | once factory-definition's part 4 and this plan's Task 7.3 (or the amended template task) are on `main`, a scratch city made from the template's copy for one provider, its `policy show` (Task 6.6) |

## Left to the builder

- **The wording of every text,** from the spec's declarations and this plan's,
  by the documentation skill.
- **Each output line's words** beyond the fields this plan names, so long as
  each fact a test reads is a field it can find.
- **The harness's form for a notice to the session** where a hook lets a call
  through and the policy did not answer: a field of the hook's output that the
  harness shows the session, where one exists; where none does, standard error
  and the `failure` line stand.
- **The code,** within the Decisions: what each program reads, writes and
  prints is fixed, and how it is written is the builder's.

## Left to the Mayor

- The sling of each part in order, the derivation of part 7 before Task 6.4,
  and the amendment of whichever of this plan's and factory-definition's
  tasks lands second (The order).
- **The seam with declared-wiring:** when declared-wiring's brainstorm opens,
  its handover names `routes::usable` as the one function its rule replaces,
  and says that the kinds, the assignment and the fragment stand. This plan
  touches no epic of declared-wiring's.
- The efforts in the city's classes: this plan proposes `high` for every class
  (The efforts proposed), and the Mayor puts that, with what it keeps and drops,
  to the operator with Task 6.3's patch.
- The proving runs (Task 6.5) and their carriers, each alone in its rig, and
  the moves of the review one tier up until a middleweight review passes.
- **Overlapping builds keep a rig's assignment.** weforge-method often carries
  two builds at once (fact 7), so its assignment changes only when no build
  runs there; the Mayor reads the card's assignments to see how far the
  rotation reaches each meter, and slings to another rig where one rig's
  standing pair would leave a meter idle.
- **The cut of the release:** this plan proposes none. Every part is needed for
  the city's table to take the new shape: the route tool cannot read a table
  of kinds without part 4, the claim of reporting everything that ran is part
  5's, and part 7 is the Mayor's instructions. The parts are separable for
  building and delivery, which is how the size is carried.
- Filing, from the brainstorm's triage, ADR 0026's citation of weforge-commons'
  capacity record by the wrong number, which Task 7.2's amendment does not
  correct, since it is outside this change.

## The review's round

One review on Opus, the critique tier the spec's table gives a plan's outside
review, by a fresh reader given the spec, this plan, the plan's readings, the
plan's charge, a plan of the same form and the code, read only, with read-only
access to the live city. It found twenty points. Each was checked against the
code, the readings or the live city before it was taken; seventeen were taken
as given, one was met another way, and two were already established and only
missing from the readings, which now carry them. The weightiest:

- Gas City lists only open sessions, so the audit reads the sessions the
  hooks recorded at their start as well (Decisions 20 and 27).
- WeForge's routes state names groups, which the new shape now drops instead
  of refusing (Decision 21).
- The fragment works out every entry's provider from the table, not from a
  listing that earlier fragments set (Decision 10).
- A hand takes its next phase by a new start of the hand command, not a
  restart on its old record (Decision 12).
- Claude Code's `fork` type is read as research on the session's own model
  (Decision 18).
- `--kind` beyond the four is the Mayor's or a person's (Decision 12).
- The city's table takes effect in two commits, the table first, at a moment
  the proof's soft-reload reading chooses (Tasks 6.2 and 6.4).
- The audit holds a session to the policy it started under, and a finding is
  mailed once by its key (Decisions 27 and 28).
- The meters choose the pair before the proofs are read. Part 7 runs on a
  proven pair, and the proving runs each run alone in their rigs on other parts
  (The proving runs).
- The pin's move rewrites the fragment, and a fragment naming a gone agent
  fails the check (Decisions 11 and 26).

Met another way: the review asked that Codex's hooks file be tried in a scratch
session before part 3's delivery, lest it disturb the core pack's trusted
hooks or hold an interactive pane. Codex's hooks now come by the fragment,
beside the trust flag, and reach no Codex session until a city's table takes
the new shape (Decision 16). Already established: Codex's shell tool and its
command field, and `CLAUDE_CODE_SUBAGENT_EFFORT`, both run by the researchers
and now in the readings.
