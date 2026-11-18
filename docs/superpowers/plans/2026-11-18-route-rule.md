# Route rule: implementation plan

Date: 2026-11-18. Status: planned by a hand the Mayor charged on 2026-11-18,
from the expedited finding of the same name and the operator's decision it
carries out. Slug: `route-rule`. Home: weforge-method, one part.

**Spec:** `docs/superpowers/specs/2026-11-18-route-rule-design.md`
(weforge-method). The spec is the finding and the operator's decision of
2026-11-18, at about 22:30Z, recorded on `declared-wiring`'s epic in the
city's scope; the short spec beside this plan holds their Intent and
Non-goals in the form `gc weforge-method derive` reads, and nothing more.

> **For agentic workers:** part 1 is a weforge-method rig part, built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy, slung by
> the Mayor) from the build inputs `gc weforge-method derive` makes from this
> plan. A task's brief is what its bead carries, with this plan's Global
> Constraints and Decisions. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the capacity program's proof test follows the operator's decision:
a pair stays proven across pin moves once a proof of it passed, and is due a
smoke test only when its harness, the harness's version or its effort
differs from what its newest passing proof recorded; a different model is a
different pair.

**Architecture:** a new module, `src/capacity/harness.rs`, reads each
provider's harness (its command as `city.toml` names it, and that command's
`--version`) and writes and parses the record a proof keeps of it. In
`src/capacity/routes.rs`, `proven` becomes `standing`, which reads no audit
and no pins and returns each pair's standing against the current harness and
the table's effort; `route prove` records the harness; `route show` and
`route set` read the standing. The card in `src/capacity/card.rs` reads the
same standing. The `pin` order's audit description says that the audit holds
nothing back. The Mayor's fragment's Standing proofs section, the route and
pin help, the README, the roadmap and ADR 0027 say the new rule.

**Tech Stack:** Rust (edition as `Cargo.toml` sets it), `serde_json`, `toml`,
the pack's test double (`src/bin/test_double.rs`) and harness
(`tests/support`), `nix flake check`.

---

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges.
  Its Intent and Non-goals bind; this plan's Decisions are more exact where
  they speak.
- **A pin move marks no pair.** No code or text written here makes a pair
  unproven, or due a smoke test, because the pin moved or a `route-audit`
  task exists. The pins a proof records stay recorded and are not compared.
- **Nothing is held back by the audit.** The `pin` order still opens its
  `route-audit` task and mails the Mayor, unchanged in when and how; the
  task is information, and no program reads it to decide a pair's standing.
- **The live city is untouched.** No test, step or verification runs a
  `route set`, `route prove`, `route proved`, `route failed` or `gc reload`
  against the city on Babbie, or edits its `capacity.toml`, `city.toml` or
  routes state. Tests use the test double and temporary cities.
- **Nothing private, no store IDs.** Every commit message, text and fixture
  is public: it names the change by its slug, `route-rule`, never by a store
  ID, and names no host path of the operator's.
- Each text is written with the pack's documentation skill
  (`weforge-method.documentation`), in the style of the text it joins, and
  says nothing beyond this plan and the spec.
- Tests follow `tests/capacity_route.rs`'s and `tests/capacity_card.rs`'s
  style: the program runs by its binary, `weforge-capacity`, with the test
  double linked as `gc` and, from this change, as `claude` and `codex`,
  answering from a fixture keyed `["<program>", [<args>]]`; fragment and
  document tests squash text and assert phrases, as `tests/fragment.rs`
  does. A new or changed test is seen failing before its code or text
  changes. The double logs every program's calls in one log, so a test
  that counts or indexes calls reads the `gc` calls alone, and every test
  that runs `weforge-capacity` links `claude` and `codex` to the double,
  since `Harness::env` appends the host's `PATH`.
- Each task ends with `cargo test` for its named tests, `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check` passing; the last
  task runs `nix flake check`.

## Decisions this plan makes

Each with its reason. The operator decided the rule; these are the hand's
choices of how the program carries it.

1. **The harness is the provider's command and that command's version.** A
   provider's command is the `command` of `[providers.<provider>]` in the
   city's `city.toml`; without one, the name after `builtin:` in its `base`;
   without either, or without a `city.toml`, the provider's own name. Its
   version is read from what `<command> --version` prints on standard
   output: the first line that holds a word beginning with an ASCII digit
   gives that word, with trailing characters that are not ASCII letters or
   digits removed (`codex-cli 0.167.0` gives `0.167.0`; `2.1.322 (Claude
   Code)` gives `2.1.322`; a notice line with no such word before it is
   passed over; `v1` alone gives none). The call is bounded at ten seconds
   and runs in the city with the program's environment. Reason: the
   decision names a change of harness and of its version as occasions for a
   smoke test, and these are the two the city can see without a new store
   or file; Gas City's resolved configuration names no command for a
   builtin provider. On Babbie the providers' programs come from the
   supervisor's Nix path, so a version changes only by a deliberate change
   of the host's configuration, not by an update of its own; that change is
   what the decision gives a smoke test. A command holding whitespace, `=`
   or `@` cannot be recorded and is refused at `route prove`; the city's
   providers today are builtins (`claude`, `codex`) and name no command.
2. **The model and the effort are already in the pair.** A pair is a group
   on a model id, so a new model or a new version of a model (a new id in
   the table) is a new pair with no proof: `unproven`, as now. The effort is
   recorded in `weforge.capacity.proof.pairs` as `<group>=<model>@<effort>`,
   and a passing proof whose effort is not the table's current effort for
   the group and the model's provider now makes the pair due a smoke test
   instead of being skipped. Reason: the decision lists the effort beside
   the harness; reading the difference says why the pair is held instead of
   calling it unproven.
3. **A proof records the harness of each provider its pairs use.** `route
   prove` writes `weforge.capacity.proof.harness`, the space-separated,
   sorted tokens `<provider>=<command>@<version>`, one per provider among
   its pairs, inserted in the metadata JSON directly after
   `weforge.capacity.proof.pins` (the crate's `serde_json` keeps insertion
   order, and the tests' fixture keys hold it), and adds `Harness:
   <tokens>.` after the pins in its description. It refuses, before the
   lock and any change, when a provider's harness cannot be read, with
   `cannot read <provider>'s harness version`. Reason: a smoke test that
   does not record what it ran cannot be compared later.
4. **The newest passing proof of a pair governs.** Among closed
   `route-proof` tasks with `weforge.capacity.proof.result=proved`, valid
   evidence (a forty-hex merge, or the janitor's city run, as now) and the
   pair's model within its group's range, the one created last is read,
   whatever its effort. The pair is `proven` when nothing differs from it,
   `due` with the list of what differs when something does, and absent
   (`unproven`) when no passing proof names it. No `route-audit` task and no
   pin is read. Reason: the newest run is the latest evidence of how the
   pair works; a failed proof changes no pair's standing, as now, and the
   Mayor judges a model's failures from their record, which is the
   decision's measure of a model.
5. **A proof that records no harness is read by its effort alone.** Proofs
   from before this change, the one of 2026-11-17 among them, hold no
   `weforge.capacity.proof.harness`. Their harness and version are not
   compared, for any such proof, not only that one; `route show` marks them
   `(harness not recorded)`. The next passing proof of the pair records its
   harness and governs, so the gap closes with the next real run. Reason: the
   operator's decision states that nothing of harness, model, version or
   effort has changed for that model since its proof, and the program
   cannot compare a version it never recorded; reading such a proof as due
   would hold the model back again, which the decision ends.
6. **A harness that cannot be read now is a warning, not a hold.** When a
   provider's current harness cannot be read, its pairs are compared by
   effort alone, `route show` prints `warning: cannot read <provider>'s
   harness version; its pairs are read by effort alone`, and the card puts
   the same warning on its Routes warning lines. Reason: the decision holds
   a pair back only for a seen change; an unreadable version is not one.
7. **The words.** A difference reads `effort <old> to <new>`,
   `<provider> harness <old command> to <new command>` or `<provider>
   version <old> to <new>`, joined by `, `, in that order. `route show`
   prints a model in range as `proven by <merge's first 12>` or `proven by
   run`, with ` (harness not recorded)` under Decision 5; as `smoke test
   due: <differences>, since <merge's first 12 | run>`; or as `unproven`.
   `route set` refuses a due pair with `<group>=<model> is due a smoke test
   (<differences>); run route prove --rig <rig> <group>=<model>`, with the
   rig as the unproven refusal gives it, and keeps that refusal's words for
   an unproven pair. The card's Routes line reads `(<alternate> proven)`,
   `(<alternate> smoke test due)` or `(<alternate> unproven)`; its JSON
   keeps `"proven"` (true only for proven) and adds `"proof"`, one of
   `"proven"`, `"smoke test due"`, `"unproven"`. Reason: the card should
   not tell the operator a model is unproven when nothing holds it back,
   and a held pair should say what to do.
8. **The current harness is read once per command, before the lock.**
   Every `route` form reads the harness of every provider in the table
   once, directly after the local refusals and before taking the routes
   lock; `prove` is refused right after that read when one of its pairs'
   providers was not read. The card reads it when it shows a Routes line,
   that is, when the table has more than one provider. Reason: the
   versions are needed by `show`, which every form prints, and reading them
   outside the lock keeps the lock as short as it is.
9. **ADRs 0027, 0024 and 0031 are revised in place.** They are Proposed,
   and no release holds them, so by ADR 0001 each is revised in place
   rather than amended by a new ADR: 0027 states the rule, and 0024's and
   0031's sentences on the audit stop saying that it holds slings back.
   Reason: one release publishes one coherent set of decisions.

## Review Focus

1. No path from a `route-audit` task or a pin to a pair's standing remains
   in `routes.rs` or `card.rs`.
2. A proof of 2026-11-17's form (pairs at their current efforts, a merge,
   no harness record) with a newer `route-audit` task reads as proven in
   `route show`, `route set` and the card.
3. A recorded version or effort that differs makes the pair due, and `route
   set` refuses it naming the prove.
4. The fragment's Standing proofs section and ADRs 0027, 0024 and 0031 say
   the same rule as the program.
5. No test runs a host program: every test that runs `weforge-capacity`
   links `claude` and `codex` to the double, and counts or indexes `gc`
   calls alone.

## Parts, in order

### Part 1: weforge-method, the route rule

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.6 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge, the Mayor slinging and touching nothing
until the merge. It changes the `weforge-capacity` program, so its delivery
is the programs' on Babbie before the city's pin, by the delivery procedure
(`docs/delivery.md`). Expedited: it holds back a whole subscription. The
part is done when the harness module, the standing test in `route` and the
card, the audit's description, the Mayor's fragment, the help, the README,
the roadmap and ADR 0027 are on `main`.

**Requirements**

1. The program reads a provider's current harness, its command and that
   command's version, and a proof's record of it.
2. `route prove` records the harness of each provider its pairs use.
3. `route show` and `route set` read a pair's standing from its newest
   passing proof against the current harness and effort, reading no audit
   and no pin; a proven pair is accepted, a due pair is refused with what
   differs and the prove to run.
4. The card shows the standing alternate as proven, due a smoke test or
   unproven by the same test.
5. The `pin` order's route audit says it is information for the Mayor that
   holds no pair back.
6. The Mayor's fragment's Standing proofs section, the route and pin help,
   the README, the roadmap and ADR 0027 state the rule.

#### Task 1.1: the harness

**Covers:** 1

**Files:**
- Create: `src/capacity/harness.rs`
- Modify: `src/capacity.rs` (add `pub mod harness;` in its module list)
- Test: `tests/capacity_harness.rs`

**Brief:**

Decisions 1, 3 (the record's form) and 6. The module holds:

```rust
//! The harness a provider's sessions run on: its command and the command's
//! version, read now or from a proof's record.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use super::Env;
use super::table::Table;
use crate::process;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Harness {
    pub command: String,
    pub version: String,
}

/// The provider's command: `command` in `city.toml`, else the name after
/// `builtin:` in its `base`, else the provider's own name.
pub fn command(city: &Path, provider: &str) -> Result<String, String> {
    let config: toml::Value = match fs::read_to_string(city.join("city.toml")) {
        Ok(text) => toml::from_str(&text).map_err(|_| "cannot parse city.toml")?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => toml::Value::Table(Default::default()),
        Err(_) => return Err("cannot read city.toml".into()),
    };
    let entry = config.get("providers").and_then(|p| p.get(provider));
    let field = |key: &str| entry.and_then(|e| e.get(key)).and_then(toml::Value::as_str);
    let named = field("command")
        .or_else(|| field("base").and_then(|b| b.strip_prefix("builtin:")))
        .unwrap_or(provider);
    if named.is_empty() || named.contains(|c: char| c.is_whitespace() || c == '=' || c == '@') {
        return Err(format!("{provider}'s command cannot be recorded"));
    }
    Ok(named.to_owned())
}

/// The first word that begins with an ASCII digit, on the first line that
/// holds one, without trailing characters that are not ASCII letters or
/// digits.
pub fn version_of(text: &str) -> Option<String> {
    text.lines()
        .find_map(|line| {
            line.split_whitespace()
                .find(|word| word.starts_with(|c: char| c.is_ascii_digit()))
        })
        .map(|word| word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric()).to_owned())
}

/// The provider's harness now, by its command's `--version`.
pub fn read(city: &Path, env: &Env, provider: &str) -> Result<Harness, String> {
    let command = command(city, provider)?;
    let unread = || format!("cannot read {provider}'s harness version");
    let output = process::run_bounded(
        command.as_ref(),
        &[OsString::from("--version")],
        city,
        env,
        &[],
        None,
        Duration::from_secs(10),
    )
    .map_err(|_| unread())?;
    let version = version_of(&output.stdout).ok_or_else(unread)?;
    Ok(Harness { command, version })
}

/// Every provider's harness in the table, and the warning for each that
/// cannot be read.
pub fn current(table: &Table, city: &Path, env: &Env) -> (BTreeMap<String, Harness>, Vec<String>) {
    let mut found = BTreeMap::new();
    let mut warnings = Vec::new();
    for provider in table.providers.keys() {
        match read(city, env, provider) {
            Ok(harness) => {
                found.insert(provider.clone(), harness);
            }
            Err(_) => warnings.push(format!(
                "cannot read {provider}'s harness version; its pairs are read by effort alone"
            )),
        }
    }
    (found, warnings)
}

/// One provider's token in `weforge.capacity.proof.harness`.
pub fn token(provider: &str, harness: &Harness) -> String {
    format!("{provider}={}@{}", harness.command, harness.version)
}

/// A proof's record, by provider; a malformed token is skipped.
pub fn parse(record: &str) -> BTreeMap<String, Harness> {
    record
        .split_whitespace()
        .filter_map(|token| {
            let (provider, rest) = token.split_once('=')?;
            let (command, version) = rest.rsplit_once('@')?;
            (!provider.is_empty() && !command.is_empty() && !version.is_empty()).then(|| {
                (
                    provider.to_owned(),
                    Harness { command: command.to_owned(), version: version.to_owned() },
                )
            })
        })
        .collect()
}
```

If `super::Env` is not the type `process::run_bounded` takes, convert as
`routes.rs`'s `Gc::call` does. Tests in the new `tests/capacity_harness.rs`,
calling the library (`weforge_method::capacity::harness`) and, for `read`,
the test double linked as `codex` in a `tests/support` `Harness` with a
`STUB_FIXTURE` answer for `["codex", ["--version"]]`. `read` passes only
the environment it is given, so the test builds its `Env` from
`Harness::env()` (a `HashMap<String, String>`), converting each key and
value to `OsString`, and adds `STUB_FIXTURE` and `STUB_LOG` before calling
it. The tests:
`a_builtin_base_names_the_command` (`base = "builtin:codex"` gives
`codex`); `a_command_wins_over_the_base`; `no_city_toml_names_the_provider`;
`a_command_with_a_space_cannot_be_recorded`;
`the_version_is_the_first_word_that_begins_with_a_digit` (both examples of
Decision 1, a notice line without a digit before `codex-cli 0.167.0`
still gives `0.167.0`, and `v1` gives none); `read_runs_the_command_with_version`
(stdout `codex-cli 0.167.0\n` gives `codex` at `0.167.0`, and the call is
logged as `codex --version`); `a_failed_version_call_is_an_error`;
`token_and_parse_are_inverse` (two providers, and a malformed token
skipped).

Verify: `cargo test --test capacity_harness`, clippy and fmt.

Commit: subject `Read a provider's harness, its command and version, for the route proof`.

- [ ] **Step 1: write the tests**; expected: they fail, the module missing.
- [ ] **Step 2: write the module and add it to `src/capacity.rs`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: the proof records its harness

**Covers:** 2

**Files:**
- Modify: `src/capacity/routes.rs` (`execute`, the `Command::Prove` arm and the local refusals)
- Test: `tests/capacity_route.rs`

**Brief:**

Decisions 3 and 8. In `execute`, directly after the local refusals' `match
&command { … }` ends and before `let dir = table.dir(city);`, read `let
(harness, harness_warnings) = harness::current(table, city, env);`, and
then, for `Command::Prove`, refuse with `cannot read {provider}'s harness
version` when a provider of any of its pairs' models has no entry in
`harness` (the refusal returns `Err`, so the exit is 2 and nothing is
locked, written or called after it). In the `Command::Prove` arm that
creates the task, build `let recorded = <the sorted, deduplicated
providers of the pairs' models>.map(|p| harness::token(p, &harness[p])).join(" ");`,
add `"weforge.capacity.proof.harness": recorded` to the task's metadata
JSON directly after `"weforge.capacity.proof.pins": pins`, and append `
Harness: {recorded}.` to the description directly after `Pins: {pins}.`.
Keep `harness_warnings` for Task 1.3, which prints them; until then, bind
it as `_harness_warnings`.

In `tests/capacity_route.rs`:

- `Routes::new` links the double as `claude` and `codex`, and
  `Routes::command` adds to every fixture it writes the answers
  `["claude", ["--version"]]` with stdout `2.1.322 (Claude Code)\n` and
  `["codex", ["--version"]]` with stdout `codex-cli 0.167.0\n` (each
  `command` call writes its own fixture; a test that wants a failed
  version call replaces that answer). The test city's `city.toml` keeps
  its codex `resume_command`.
- Every test that builds its own `support::Harness` for the program links
  `claude` and `codex` too: `Harness::env` appends the host's `PATH`, and a
  missing link would run the host's real program.
- Add a helper `gc_calls(&self) -> Vec<Value>` that keeps the logged calls
  whose program is `gc`, and use it wherever a test counts, indexes or
  empties the calls: `set_writes_reloads_soft_and_records_on_the_capacity_bead`
  (`calls[0]`, `calls[3]`), `proved_closes_removes_and_reloads`
  (`calls()[2]`, `calls()[3]`),
  `run_is_refused_for_an_implementation_proof_before_any_command` and
  `missing_effort_in_the_table_is_refused_instead_of_panicking`
  (`calls().is_empty()` becomes `gc_calls().is_empty()`, since a refusal
  made after the harness read leaves the version calls in the log), and
  `an_absent_routes_file_is_written_from_the_defaults_before_any_gc_call`
  (its own harness: link `claude` and `codex`, answer their versions, and
  make its every-call-is-`gc` and snapshot assertions over `gc` calls
  alone; its count of `gc` calls stays the proof and audit reads until
  Task 1.3 removes the audit read).
- `proof_create` adds the new metadata key, after the pins, and the
  `Harness:` sentence to the `bd create` answer it keys, so that
  `janitor_proof_opens_city_entries_with_its_group_s_rig`,
  `an_unrelated_provider_override_is_not_named_on_a_codex_proof`,
  `invalid_rig_targets_are_refused_before_state_proof_or_reload_changes`
  and the tests through it match.
- Update `prove_opens_its_task_with_its_keys_and_writes_the_rig_s_entries`
  and `codex_proof_names_the_override_and_the_current_pins` for the key and
  sentence (`codex=codex@0.167.0` for a Sol proof, `claude=claude@2.1.322`
  for a Sonnet one).
- New: `a_proof_of_two_providers_records_both_harnesses` (implement on
  Sonnet and review on Sol in one proof records `claude=claude@2.1.322
  codex=codex@0.167.0`); `prove_is_refused_when_a_harness_cannot_be_read`
  (the codex answer fails: the exit is 2 with `refused: cannot read codex's
  harness version`, no `gc` call is made and no state file is written).

Run the whole of `tests/capacity_route.rs` and `tests/capacity_card.rs`:
the card does not read the harness yet, so its tests pass unchanged.

Verify: `cargo test --test capacity_route --test capacity_card --test capacity_harness`, clippy and fmt.

Commit: subject `Record the harness each proof ran on`.

- [ ] **Step 1: change and add the tests**; expected: the new ones fail.
- [ ] **Step 2: read the harness and record it at the prove.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: the standing of a pair, in show and set

**Covers:** 3

**Files:**
- Modify: `src/capacity/routes.rs` (`proven` replaced by `standing`; `show`; `execute`'s listings and `Command::Set`), `src/capacity/card.rs` (`build`'s call and its `audits` argument, so the library compiles)
- Test: `tests/capacity_route.rs`, `tests/capacity_card.rs`

**Brief:**

Decisions 2, 4, 5, 6 and 7. Replace `proven` with:

```rust
/// A pair's standing: its newest passing proof and what differs from it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// That proof's merge; None for the janitor's city run.
    pub merge: Option<String>,
    /// What differs from that proof, in words; empty when the pair is proven.
    pub due: Vec<String>,
    /// Whether that proof recorded its harness.
    pub recorded: bool,
}

/// Every pair a passing proof names, by its newest such proof. No audit and
/// no pin is read: a pin move alone marks no pair.
pub fn standing(
    table: &Table,
    proofs: &[Value],
    harness: &BTreeMap<String, Harness>,
) -> BTreeMap<(String, String), Standing>
```

It keeps `proven`'s filters (closed, `route-proof`, result `proved`, the
token's group and model in the table, the model within the group's range,
the evidence rules for a merge and the janitor's run), drops the newest
audit's filter, and no longer skips a token whose effort is not the table's.
For each pair it keeps the newest proof by `created_at` with that token's
effort and the proof's `harness::parse` of
`weforge.capacity.proof.harness`. Then `due` holds, in order: `effort
<recorded> to <current>` when the recorded effort is not
`group.effort[&model.provider]`; and, when the record has the model's
provider and `harness` has it too, `<provider> harness <old> to <new>` when
the commands differ and `<provider> version <old> to <new>` when the
versions differ. `recorded` is whether the record has the model's provider.

`show(table, state, proofs, harness, warnings)` takes the harness map and
the harness warnings in place of the audits, and prints each model in range
by Decision 7 (`proven by …`, `(harness not recorded)`, `smoke test due: …,
since …`, `unproven`); after the existing closed-proof warnings it prints
`warning: <text>` for each harness warning. `execute` drops
`gc.list("route-audit")` and passes `&harness` and `&harness_warnings`
through. `Command::Set` refuses an absent pair with the existing words and
a pair with a nonempty `due` with `{group}={model} is due a smoke test
({due joined ", "}); run route prove --rig {rig} {group}={model}`, `{rig}`
chosen as the unproven refusal chooses it.

The card calls `routes::proven` today, so this task changes it just enough
to compile and to drop the audit: `build` loses its `audits` argument and
computes `let standing = routes::standing(table, proofs, &BTreeMap::new());`,
an alternate being proven when its entry is present with an empty `due`;
`run` drops its `route-audit` filter and the argument. Task 1.4 gives the
card the harness and the three words. In `tests/capacity_card.rs`, replace
`a_newer_audit_leaves_the_standing_alternate_unproven` with
`a_newer_audit_leaves_the_standing_alternate_proven` (the same rows; the
JSON's `routes[0]["proven"]` is true). The card's other tests pass
unchanged.

In `tests/capacity_route.rs`: `Routes::reads` takes the proofs alone and
answers no `route-audit` listing; every caller drops its audits argument.
Replace `a_proof_after_the_newest_audit_proves_and_one_before_does_not`
with `a_newer_audit_leaves_a_proven_pair_proven` (a proof of
`implement=claude-sonnet-5-5@high` with a merge and no harness record, and
no audit read at all, prints `claude-sonnet-5-5@high  proven by
cccccccccccc (harness not recorded)`). New:
`the_proof_of_2026_11_17_still_proves_sol` (closed proof, pairs
`implement=gpt-6.1-sol@high review=gpt-6.1-sol@medium`, a merge, no harness
record: both print proven, and `set implement gpt-6.1-sol` succeeds);
`a_recorded_harness_that_matches_proves` (record `codex=codex@0.167.0`:
`proven by` with no note); `a_new_version_makes_the_pair_due`
(record `codex=codex@0.166.0`: `smoke test due: codex version 0.166.0 to
0.167.0, since cccccccccccc`, and `set` exits 2 with `is due a smoke test
(codex version 0.166.0 to 0.167.0); run route prove --rig <rig>
implement=gpt-6.1-sol`); `a_new_effort_makes_the_pair_due` (pair recorded
`@medium` for implement: `smoke test due: effort medium to high`);
`a_new_command_makes_the_pair_due` (record `codex=codex-old@0.167.0`:
`codex harness codex-old to codex`); `the_newest_passing_proof_governs`
(an older matching proof and a newer one at another version: due);
`an_unreadable_harness_warns_and_holds_nothing` (the codex version call
fails: the pair recorded at `0.166.0` prints `proven by`, and the output
holds `warning: cannot read codex's harness version; its pairs are read by
effort alone`). Update `proven_contains_only_proven_pairs_and_a_city_run_has_no_merge`
and `a_proof_requires_its_current_effort_closed_status_and_evidence` to call
`standing` (the second: a token at another effort is now present with a
nonempty `due`, not absent; closed status and evidence still decide
presence). `an_absent_routes_file_…` counts the proof read as its only `gc`
call, and every test that indexed the calls by `gc_calls()` loses the audit
read from its indices.

Verify: `cargo test --test capacity_route --test capacity_card`, clippy and fmt.

Commit: subject `Keep a proven pair proven across pin moves, and name what makes one due`.

- [ ] **Step 1: change and add the tests**; expected: the new ones fail.
- [ ] **Step 2: write `standing`, and change `show`, `execute` and `set`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.4: the card

**Covers:** 4

**Files:**
- Modify: `src/capacity/card.rs` (`Route`, `build`, `json`, `text`, `run`)
- Test: `tests/capacity_card.rs`

**Brief:**

Decisions 6, 7 and 8. Replace `Route`'s `proven: bool` with
`proof: Proof`, where

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    Proven,
    Due,
    Unproven,
}
```

`build` gains `harness: &BTreeMap<String, Harness>` after `proofs` (Task
1.3 removed `audits`), calls `routes::standing(table, proofs, harness)`,
and sets an alternate's
`proof` from its entry: absent `Unproven`, empty `due` `Proven`, else `Due`.
`text` prints `({other} proven)`, `({other} smoke test due)` or `({other}
unproven)`. `json` keeps `"proven": route.proof == Proof::Proven` and adds
`"proof"` as `"proven"`, `"smoke test due"` or `"unproven"`. `run`, when
`table.providers.len() > 1`, reads
`harness::current(table, city, env)`, passes the map to `build` and
extends `card.warnings` with its warnings; with one provider it passes an
empty map and adds nothing.

In `tests/capacity_card.rs`: `CardCity::new` links the double as `claude`
and `codex`, and every fixture the card's tests write answers their
`--version` calls as Task 1.2's do (no `city.toml` is needed: Decision 1
names the provider's own command). Add a `gc_calls` helper as Task 1.2's,
and use it in the tests that count or index the calls:
`the_card_has_the_spec_s_blocks_in_order`,
`an_unreadable_rig_is_named_and_exits_1` and
`unreadable_readings_do_not_hide_the_store_facts` (3 calls), and
`a_running_build_is_resolved_without_relisting_a_scope` (4 calls, each
`argv[0] == "--city"`). `a_newer_audit_leaves_the_standing_alternate_proven`
also asserts `"proof"` is `"proven"`. New:
`a_changed_version_shows_the_alternate_due` (the proof records
`claude=claude@2.1.300`: the text reads `(Sonnet smoke test due)` and the
JSON's `"proof"` is `"smoke test due"`, `"proven"` false);
`an_unreadable_harness_is_a_routes_warning` (the claude version call
fails: a `Routes    warning:` line names claude's harness version, and the
alternate still reads proven). `routes_show_proof_validity_…` keeps its
assertions and adds `"proof": "proven"`.

Verify: `cargo test --test capacity_card --test capacity_route`, clippy and fmt.

Commit: subject `Show a standing alternate as proven, due a smoke test or unproven`.

- [ ] **Step 1: change and add the tests**; expected: the new ones fail.
- [ ] **Step 2: change the card.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.5: the audit is information

**Covers:** 5

**Files:**
- Modify: `src/pin.rs` (`route_audit_description`), `commands/pin/help.md`
- Test: `tests/pin.rs`

**Brief:**

The spec's Intent and the Global Constraint "Nothing is held back by the
audit". `route_audit_description` ends, after the gascity packs' pin, with
a paragraph: `This audit is information for the Mayor: it holds no pair
back and nothing slung. A pair stays proven across a pin move; its smoke
test is due only when its harness, its model's version or its effort
changes.` The pin help's sentence on the move (`opens a route-audit task
when the move changes a formula, a prompt, a check or the worker role`)
gains `, which is information for the Mayor and holds no route back`.
Nothing else of `pin.rs` changes: when the audit opens, its title, labels,
metadata and mail stay.

New test in `tests/pin.rs`:
`the_route_audit_says_it_holds_nothing_back` (the description, squashed,
holds `information for the mayor` and `holds no pair back`, and names no
`unproven`). The existing audit tests pass unchanged.

Verify: `cargo test --test pin`, clippy and fmt.

Commit: subject `Say that the pin's route audit is information and holds no pair back`.

- [ ] **Step 1: write the test**; expected: it fails.
- [ ] **Step 2: change the description and the help.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.6: the Mayor's role, the documents and the record

**Covers:** 6

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md` (Capacity's paragraph on a meter ahead; Standing proofs), `commands/route/help.md`, `README.md`, `docs/roadmap.md`, `docs/adr/0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md`, `docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md`, `docs/adr/0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md`
- Test: `tests/fragment.rs`

**Brief:**

The whole rule, as Decisions 1 to 7 give it, in each text's style.

*The fragment.* In Capacity, the sentence `Where the standing alternate is
unproven and its audit is read, do not wait for a proof: sling the next
smallest ready part as that alternate's proving run, moving the work and
proving the pair at once.` becomes `Where the standing alternate is
unproven or due a smoke test, do not wait for a proof: sling the next
smallest ready part as that alternate's proving run, moving the work and
proving the pair at once.` Standing proofs is rewritten whole as these
paragraphs, in order:

1. A proof belongs to a pair, a group on a model at its effort, through one
   formula, on a provider's harness, its command and that command's
   version. It covers the group's roles that the formula routes to and
   holds in every rig. Each group in the city's table names the formula
   whose proofs gate its swaps. A pair is proven by a closed city-scope
   `route-proof` task naming it, closed on a merge with
   `weforge.capacity.proof.result=proved`: the pair at its effort in
   `weforge.capacity.proof.pairs`, the merge in
   `weforge.capacity.proof.merge`, and each provider's harness in
   `weforge.capacity.proof.harness`. The janitor's city proof alone
   substitutes a completed order run with nothing escalated, recorded in
   `weforge.capacity.proof.run`, for a merge. A pair's newest such proof is
   the one read. This is the test `route show`, `route set` and the card
   read; being in the standing set does not itself prove a pair.
2. A proven pair stays proven across pin moves: a model's quality is
   measured by real builds' gates and your reading of its record of parks
   and failures, not proven again when the pin moves. A pair is due a
   smoke test when its effort in the table, or its provider's harness
   command or version, differs from its newest proof's; `route show` and
   the card say which, and `route set` refuses it, naming the prove. A
   model the table did not hold is a new pair, unproven until its first
   run. A proof from before the harness was recorded is read by its effort
   alone. This holds until `declared-wiring` replaces the rule; the
   operator decided it on 2026-11-18, so that an idle subscription is not
   held back by a pin move.
3. A pin move is the order's: the `pin` order opens the route audit for a
   pin move that changes the route, a task in the city's scope labelled `route-audit` naming the
   changed paths and the pins, and a mail to you. The audit is information
   for you and holds no pair back and nothing slung. Read it beside the
   builds that follow; where a build parks on wiring the move changed, the
   gates show it and the work goes to another model. A hand then audits
   that path: it reads every step against what its gate, check or
   successor reads and from where (which bead, which key, which file), and
   against whether the step's prompt and Gas City's worker role let a
   worker on each model write it, fixes what it finds and lists what it
   read in the task's notes.
4. A smoke test is a proving run: the smallest ready part of real work,
   slung alone in its rig with the named pairs. Open it with `gc
   weforge-method route prove`, which creates its `route-proof` task with
   the pins and each harness and installs the pairs' temporary route
   entries. The part's merge with no hand ends it through `route proved`,
   with the merge in the reason. One run proves a pair of each group it
   exercises: a build proves its implementing and reviewing pairs
   together. While a proof is open nothing else is slung in its rig; work
   in other rigs on proven pairs goes on, and builds already running
   continue.
5. End a failed proving run through `route failed`; it changes no pair's
   standing. Record a model that could not do the work on the proof's
   task; that record is what you judge the model by. A seam between a
   prompt and a role is a finding for the pack. Both ways of ending a proof
   remove its temporary entries and reload the routes beneath them. `route
   show` warns when a closed proof's entries remain.
6. The standing set is the city's table's one model on each provider for
   each group. Where its pairs are due a smoke test or unproven, prove them
   with the next smallest ready parts, one run at a time; these are parts
   the city was going to build, and the proof costs only that each is slung
   alone. Prove a model outside the standing set when you want it. A
   provider's command override can limit the usable set; record any
   difference between start and resume settings on the proof's task.

*The tests.* In `tests/fragment.rs`, `the_fragment_audits_a_new_route`
becomes `the_fragment_keeps_the_audit_as_information`, asserting (squashed,
lowercased, within Standing proofs): `the \`pin\` order opens the route
audit for a pin move that changes the route`, `` `route-audit` ``,
`information for you`, `holds no pair back`, `every step against what
its gate, check or successor reads`,
`which bead, which key, which file`, `step's prompt and gas city's worker
role`, `what it read in the task's notes`, `smallest ready part of real
work`, `slung alone`, `merge with no hand`, `merge in the reason`; and that
it holds none of `every pair unproven`, `leaves every pair unproven`,
`opened after the newest`, `nothing is slung through that route but its
proving run`, `the other two acts are yours`, `once per act`.
`standing_proofs_replace_the_new_route` keeps its phrases except `every
rig on those pins` (now `every rig`), `every pair unproven`, `opened after
the newest`, `first proving run`, `pairs in use`, `closes the audit's
task` and `leaves its pairs unproven`, and adds `stays proven across pin
moves`, `real builds' gates`, `due a smoke test`, `harness`,
`weforge.capacity.proof.harness`, `newest such proof`, `by its effort
alone`, `declared-wiring` and `changes no pair's standing`.
`the_fragment_carries_the_closure` passes unchanged.

*The help.* `commands/route/help.md`: in Choose a route, `show` lists each
model's standing as proven, due a smoke test with what differs, or
unproven, and warns of a harness it cannot read; `set` accepts a model the
table names, within the range, and proven: a pair stays proven across pin
moves and is refused only when it is unproven or due a smoke test, its
effort or its provider's harness command or version differing from its
newest passing proof's. In Run and end a proof, `prove` records each
provider's harness, its command and version, beside the pairs, formula and
pins, and is refused when one cannot be read. The Output block gains
`warning: cannot read <provider>'s harness version; its pairs are read by
effort alone`, and the exit status names `a pair unproven or due a smoke
test`.

*The README and the roadmap.* `README.md`'s capacity paragraph: `route`
moves a group or role to a proven model, and a proven model stays proven
across pin moves until its harness, the harness's version or its effort
changes.
`docs/roadmap.md`'s Standing route proofs entry is rewritten to the rule:
a proof belongs to a group on a model at its effort, on its provider's
harness and version; a pair stays proven across pin moves and is due a
smoke test when one of those changes; the `pin` order's `route-audit` task
is information for the Mayor and holds no pair back; the smallest ready
real part is the smoke test, alone in its rig; already running builds
continue; `declared-wiring` replaces the rule.

*ADR 0027* (Decision 9), revised in place, keeping its title, date and
Proposed status: Context gains a paragraph that the operator decided that
the rule no longer holds a model back ahead of `declared-wiring`, with the
reason and accepted cost the spec gives, in general terms: by ADR 0001 an
ADR names no detail routine change makes stale, so the paragraph names no
time, model or figure. In
Decision, item 1 says what makes a pair due a smoke test (Decision 2 and 1
of this plan: effort, the provider's harness command or version, and a new
model being a new pair) and that a pin move marks no pair; item 2 drops
"An act opens a city-scope task labelled `route-audit` and leaves every
pair unproven", says the `pin` order's audit is information for the Mayor
that holds no pair back, and keeps the hand's audit of a path where a
build parks on wiring the move changed; item 3 drops "The first run after
an act proves the pairs in use, and its close closes the audit task" and
says a failed run changes no pair's standing; item 4 proves standing pairs
that are due or unproven. The test of a proven pair becomes this plan's
Decision 4 with 5, and names `weforge.capacity.proof.harness`. "An act
invalidates every pair, including other groups' pairs. There is no per-file
impact list to maintain or silently omit from." becomes the statement that
no act invalidates a pair, and that the gates of real builds and the
Mayor's record of parks and failures stand where the invalidation stood.
Consequences: an alternate is no longer unproven after each pin move; the
wiring at a new pin is unchecked for a model until a build runs on it, so a
build may park where a model reads a prompt's wiring differently, and the
work goes to another model.

*ADRs 0024 and 0031* (Decision 9), revised in place. ADR 0024's route
paragraph (`Three acts make a route new: …`) keeps its acts and the hand's
audit, and its sentences `While open, only its proving run is slung
through that route; already running builds continue.` and `It fixes
findings before the sling` give way to: the audit is information for the
Mayor and holds no sling back, under ADR 0027 as revised; a hand audits a
path where a build parks on wiring the move changed and fixes what it
finds. Its Status line's amendment by ADR 0027 adds `, and a pin move
leaves a proven pair proven`. Its Consequences' last sentence (`… inherits
the audit rule: touching a route's files opens its audit task before
further slings.`) becomes: the pin's move opens the audit task, which
holds no sling back. ADR 0031's `so the route is proved again before
further slings` becomes `as information for the Mayor, which holds no
pair back (ADR 0027)`.

Verify: `cargo test --test fragment --test links` and then `nix flake check`.

Commit: subject `Say the route rule the operator decided: a pin move leaves a proven pair proven`.

- [ ] **Step 1: change the fragment's tests**; expected: they fail.
- [ ] **Step 2: rewrite Standing proofs and the Capacity sentence.**
- [ ] **Step 3: change the route and pin help, the README, the roadmap and ADR 0027.**
- [ ] **Step 4: run the tests, then `nix flake check`**; expected: pass.
- [ ] **Step 5: commit.**
