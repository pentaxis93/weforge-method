# workflow-deep-dive: what survives of Parts 3 to 8

Date: 2026-12-25. Status: plan for what survives of Parts 3 to 8 of
[the 2026-12-22 plan](2026-12-22-workflow-deep-dive.md), judged from
weforge-method at `2a724fcc` (`deep-dive-rest`). The smaller queue
([ADR 0055](../../adr/0055-ready-means-startable-and-no-open-change-is-passed-over.md))
covers Parts 1 and 2. Parts 3, 4, 6, and 8 are dropped. Parts 5 and 7 survive in
smaller form, keeping their original numbers so they do not collide with Parts 1
and 2 in the store. Slug: `workflow-deep-dive`. Home: weforge-method,
the WeForge pack.

**Goal:** delete retired `[groups]` code, adopt a model line's new release at
once through one line in `capacity.toml` and `policy apply`, with no serial
proving runs and one watch notice from `wake-doctor`.

**Architecture:** Part 7 deletes `Shape::Groups`, `route set`, and `gated`.
Part 5 reuses `src/capacity/models.rs`, `src/capacity/routes.rs`, and
`src/wake/doctor.rs`: route proofs match by model line rather than versioned
ID, and `wake-doctor` runs a fast `models::newer` check and notifies the Mayor
once per newer release so the Mayor can update `capacity.toml` and run `policy
apply`.

**Tech Stack:** Rust (`src/`, `tests/`); Markdown; Nix (`nix flake check`).

**Spec:** `docs/superpowers/specs/2026-12-22-workflow-deep-dive-design.md`
(weforge-method), cited as "the spec".

## Verdicts on Parts 3 to 8

Measure: no work falls through the cracks, and people and sessions find the
next piece without hunting; less internal machinery; allowances spent as stocks
up to reset with no steady speed asked; new releases taken at once.

| Part | Verdict | Smallest form |
| --- | --- | --- |
| 3. The pools | Drop it | Nothing (`burn-target` carries the Mayor's prompt guidance) |
| 4. The figures | Drop it | Nothing (Mayor closes leftover pacing records in a turn) |
| 5. The lines | Keep, narrowed | Line-level route proofs and a `wake-doctor` newer-release notice; the Mayor updates `capacity.toml` and runs `policy apply` |
| 6. Table names lines | Drop it | Nothing (`capacity.toml` keeps its schema; `policy apply` patches every agent) |
| 7. Old shape removed | Keep, narrowed | Delete `[groups]`, `Shape::Groups`, `route set`, and retired `gated` |
| 8. The records | Drop it | Nothing (`skills/loop/SKILL.md` and the commands' help hold them) |

#### Verdict on Part 3 (the pools): drop it

The card already shows live stock readings, a 24-hour forecast (`used up by
<time>` or `<points>% unused then`), and machine load (`src/capacity/burn.rs`,
`src/capacity/card.rs`, `src/capacity/machine.rs`), and `route assign` and
`policy room` pick by raw points left (`src/capacity/assign.rs`,
`src/policy/room.rs`). Ranking by `share = free / (... * time_left)`
re-introduces steady-speed pacing and forces `keep`, `piece`, and `banked` to
guard low accounts; `memory_floor`, `capacity --windows`, and start-door wait
refusal duplicate `Machine`, `readings.jsonl`, and `src/capacity/queue.rs`. The
prompt guidance on expiring stock, stepping in after resets, and pressing
banked resets lives in the Mayor's prompt through the `burn-target` change, so
Part 3 has nothing left to build.

#### Verdict on Part 4 (the figures): drop it

With `keep` and `piece` dropped, no figures remain to set. `target`, `ahead`,
and `behind` do not exist in `src/capacity/table.rs` or
`factory/template/capacity.toml`. Closing leftover pacing records is a one-turn
Mayor chore.

#### Verdict on Part 5 (the lines): keep, narrowed to line proofs and a watch notice

Two gaps block taking new releases at once: `routes::standing`
(`src/capacity/routes.rs`) keys proofs by versioned `model.id`, forcing a
serial `route prove` before `route assign` uses a newer release in a proven
line; and no order runs `src/capacity/models.rs`, so newer releases go
unnoticed until someone runs `models-current` by hand (`orders/` has no model
order and `src/wake/doctor.rs` omits it). Everything else stays out: the Mayor
takes a new release at once by changing one line in the city's `capacity.toml`
and running `policy apply`, and Git is the way back; a second file or overlay
that can name a model would be one more place to disagree with `capacity.toml`.
New `capacity.toml` keys (`line`, `suffix`, `window`, `on`, `deep`), running
`policy apply` inside an order, and `weforge.plan.weight` stay out too:
`claude_family` and `codex_family` extract lines from IDs, `[1m]` marks the 1M
window, and `wake-doctor` runs a fast check and notifies the Mayor once per
newer release through its ledger (`src/wake/ledger.rs`, ADRs 0049 and 0068).

#### Verdict on Part 6 (the table names lines): drop it

No new `capacity.toml` keys means no table migration.
`src/policy/fragment.rs` already patches every listed agent, and
`models-current` (`src/capacity/models.rs`) catches any unknown resolved
default.

#### Verdict on Part 7 (the old shape removed): keep, narrowed

`factory/template/capacity.toml` uses `[policy]` and `[kinds.*]`, yet over 600
lines of dual-shape code (`Shape::Groups`, `table.groups`, `Command::Set`,
`routes::render`, `routes::execute`, `Card.routes`, retired `gated`) remain
across `src/capacity/`, `src/policy/`, `src/close/sweep.rs`, `src/hand.rs`, and
`src/packet/selector.rs`, while `commands/route/help.md` and `docs/reference.md`
still lead with `[groups]` and `route set`. Deleting that retired code and
updating help, docs, and ADRs 0026 and 0052 leaves one table shape once every
live city holds `[policy]`.

#### Verdict on Part 8 (the records): drop it

`CONTRIBUTING.md` in `weforge-commons` names `skills/loop/SKILL.md` as the one
place that says how parts wait and close. That skill holds `weforge-method wait`
and `Merged as <commit>`, and `commands/derive/help.md` holds `**Waits on:**`. A
second copy in `CONTRIBUTING.md` would be one more to keep true.

## Global Constraints

Named tests, `cargo clippy --all-targets -- -D warnings`, and `cargo fmt
--check` per Rust task; `nix flake check` before merge. No new order, program,
store, session, or label (ADRs 0049, 0068). Public text holds no store ID,
private account, host name, or meter figure; one imperative commit subject, no
prefix, no attribution lines, no em dashes, American English with the serial
comma. Tests check facts and absences, never prose. One commit per task.

## Parts, in order

| Part | Where | Worked by | Waits on | Live check |
| --- | --- | --- | --- | --- |
| 7. Old table shape removed | weforge-method (building on branch `groups-table-out`) | dispatched path | nothing | `capacity`, `route assign`, `policy check`, and template scratch city pass with no `[groups]` |
| 5. New model releases | weforge-method | dispatched path | Part 7 merged | Scratch city one release behind notifies the Mayor once in `wake-doctor`; updating `capacity.toml` and running `policy apply` assigns without `route prove`; live `models-current` shows no unknown model |

### Part 7: weforge-method, the old table shape removed

**Waits on:** nothing

Tasks 7.1 and 7.2, being built now on branch `groups-table-out`. No live city
holds a `[groups]` table or a `gated` list (read 2026-12-25). Done on `main` with `nix flake check` and a template scratch city passing.

**Requirements**

1. `table::load` requires `[policy]` and refuses `[groups]`; `Shape`, `Group`,
   and retired `gated` are deleted.
2. `route set`, `routes::render`, `routes::execute`, `Card.routes`, and all
   `Shape::Groups` branches across `src/` are deleted (retaining
   `kind_of_name("janitor")` and tolerant `routes.json` keys only if live
   cities still need them).
3. Help, `docs/reference.md`, `docs/roadmap.md`, ADRs 0026 and 0052, and tests
   reflect the single shape.

#### Task 7.1: remove `Shape::Groups`, `route set`, and `gated` from Rust code

**Covers:** 1, 2

**Files:** Modify `src/capacity/table.rs`, `src/capacity/routes.rs`,
`src/capacity/card.rs`, `src/policy/fragment.rs`, `src/policy/program.rs`,
`src/policy/check.rs`, `src/policy/admit.rs`, `src/policy/lead.rs`,
`src/policy/resolve.rs`, `src/close/sweep.rs`, `src/hand.rs`,
`src/packet/selector.rs`, and `[groups]` test fixtures.

**Brief:** **Read first:** Global Constraints and Verdict on Part 7. Delete
`Shape`, `Group`, `Table.groups`, `Table.gated`, `group_of_role`,
`Command::Set`, `routes::render`, `routes::execute`, `group_model`,
`validate_targets`, `proof_pairs`, `validate_state`, `Gc::record`,
`Card.routes`, and all `Shape::Groups` branches. Keep `kind_of_name("janitor")`
and tolerant `routes.json` loading only if live cities still hold them. Update
or drop `[groups]` tests.

Verify: `cargo test`, `rg -n 'Shape::Groups|Command::Set|table\.groups' src/`
prints nothing, clippy, fmt.

Commit: `Remove the retired groups table shape and route set`.

- [ ] **Step 1: delete retired code and update tests; run `cargo test`, clippy, fmt; commit.**

#### Task 7.2: update help and documents for the single table shape

**Covers:** 3

**Files:** Modify `commands/route/help.md`, `commands/capacity/help.md`,
`commands/policy/help.md`, `docs/reference.md`, `docs/roadmap.md`,
`docs/adr/0026-*.md`, `docs/adr/0052-*.md`.

**Brief:** **Read first:** Global Constraints and `skills/documentation/SKILL.md`.
Rewrite `commands/route/help.md` around `show`, `assign`, and `prove` (no
`route set` or `[groups]`). Remove `groups`, the `routes` JSON array, and
`gated` from `commands/capacity/help.md`, remove dual-shape prose from policy
help, reference, and roadmap, and add dated notes to ADRs 0026 and 0052.

Verify: `cargo test --test links --test pack --test product_free`, then `nix
flake check`, clippy, and fmt.

Commit: `Remove the retired groups table shape from help and documents`.

- [ ] **Step 1: update help, docs, and ADR notes; run checks and `nix flake check`; commit.**

### Part 5: weforge-method, new model releases

**Waits on:** Part 7 merged

Dispatched path (Tasks 5.1 to 5.3). Done on `main` with `nix flake
check`, a scratch-city check that `wake-doctor` notifies once and `route
assign` accepts a same-line version bump without `route prove`, and live
`models-current` passing.

**Requirements**

1. `routes::standing`, `routes::usable`, and `routes::show` match proofs by
   `(kind, line)` via `src/capacity/models.rs` family parsers (fallback
   `base_id`), resolving a proof bead whose versioned ID is older than the
   table's current ID in the same line while keeping effort and harness checks.
2. `wake-doctor` runs a fast `models::newer` check (without `gc config show`)
   and notifies the Mayor once per newer release via its ledger, telling the
   Mayor to update the model's line in `capacity.toml` and run `policy apply`.
3. Help, the Mayor's prompt fragment, `orders/wake-doctor.toml`,
   `docs/reference.md`, `docs/roadmap.md`, and a new ADR amending ADRs 0027 and
   0052 match.

#### Task 5.1: prove routes by model line

**Covers:** 1

**Files:** Modify `src/capacity/models.rs`, `src/capacity/routes.rs`,
`tests/capacity_route.rs`, `tests/capacity_assign.rs`.

**Brief:** **Read first:** Global Constraints and Verdict on Part 5. Expose
`claude_family`, `codex_family`, and `pub(crate) fn line_key(provider: &str,
id: &str) -> String` in `src/capacity/models.rs`, returning
`"<provider>:<family>"` when the provider's family parser matches and
`"<provider>:<base_id(id)>"` otherwise. In `routes::standing`, resolve each
proof bead's model ID against `table` first by `table.model_named(id)` and
otherwise by matching `line_key` against the table's current models so a proof
recorded on an older version in the same line still resolves once
`capacity.toml` bumps the ID. Key `routes::standing`, `routes::usable`, and
`routes::show`'s proof lookup by `(kind, line_key)`, keeping effort and harness
checks (`routes.rs`). Test a same-line version bump (`Proven`, including in
`route assign` and `route show`), a different line (`Unproven`), and an effort
or harness change (`Due`).

Verify: `cargo test --test capacity_route --test capacity_assign`, clippy, fmt.

Commit: `Match standing route proofs by model line rather than versioned ID`.

- [ ] **Step 1: add failing tests; implement `line_key` and line-level proof lookup; verify and commit.**

#### Task 5.2: notify the Mayor of newer releases in `wake-doctor`

**Covers:** 2

**Files:** Modify `src/capacity/readers.rs`, `src/capacity/models.rs`,
`src/wake/doctor.rs`, `tests/capacity_models.rs`, `tests/wake.rs`.

**Brief:** **Read first:** Global Constraints and Verdict on Part 5. Expose
`pub(crate) fn claude_get_within` in `src/capacity/readers.rs` so model checks
honor a caller's deadline. In `src/capacity/models.rs`, add a structured
`pub(crate) fn newer` (reusing the Claude `/v1/models?limit=100` and Codex
`models_cache.json` parsing shared with `models::run`, with no `gc config show`
call) that returns per-provider results: newer `(provider, family, newer_id,
current_id)` findings or a safe `Failure` kind. In `src/wake/doctor.rs`, beside
`wake-closed-cursor` and `scratch-share`, load `capacity.toml` (skipping
quietly when `capacity.toml` is absent), call `models::newer` bounded by
`self.deadline`, and post each finding under key
`doctor:model:<provider>:<family>` naming the newer ID, the current ID,
`capacity.toml`, and `gc --city <city> weforge-method policy apply`. Keep
`src/wake/doctor.rs` free of hardcoded provider names (`tests/product_free.rs`).
On a table or provider read error, hold prior matching `doctor:model:` notices
via `ledger.told_under` with `says: None` and record the safe fault without
failing other checks. Test `models::newer` in `tests/capacity_models.rs` and
notify-once, 6-hour reminder, clear once `capacity.toml` names the newer
release, and error isolation in `tests/wake.rs`.

Verify: `cargo test --test capacity_models --test wake --test product_free`,
clippy, fmt.

Commit: `Notify the Mayor from wake-doctor when a newer model release appears`.

- [ ] **Step 1: add `models::newer` and its tests; wire it into `src/wake/doctor.rs` with `tests/wake.rs` coverage; verify and commit.**

#### Task 5.3: help, prompts, reference, and ADR

**Covers:** 3

**Files:** Modify `commands/route/help.md`, `commands/policy/help.md`,
`doctor/models-current/help.md`, `orders/wake-doctor.toml`,
`template-fragments/weforge-method-mayor.template.md`, `docs/reference.md`,
`docs/roadmap.md`, `docs/adr/0027-*.md`, `docs/adr/0052-*.md`; create
`docs/adr/<next>-a-model-line-takes-its-newest-release-and-keeps-its-proof.md`.

**Brief:** **Read first:** Global Constraints and
`skills/documentation/SKILL.md`. Update `commands/route/help.md`,
`docs/reference.md`, and `docs/roadmap.md` to state that a route proof belongs
to a kind on a model's line (keeping effort and harness checks) and that
`wake-doctor` notifies the Mayor once per newer release. Update
`doctor/models-current/help.md` and `commands/policy/help.md` so taking a newer
release in a proven line means updating that model's ID in `capacity.toml`
(preserving `[1m]` where used) and running `gc weforge-method policy apply`
with no `route prove`. Update `orders/wake-doctor.toml`'s header comment to
include the newer-release check. In
`template-fragments/weforge-method-mayor.template.md`, add one paragraph for
answering a `wake-doctor` newer-release letter by editing that model's line in
`capacity.toml`, committing, and running `gc weforge-method policy apply`
(reverting in Git and re-applying if the new release misbehaves), while keeping
tier, kind, and policy changes with the operator and keeping the fragment free
of provider and model names. Write the next free ADR and add dated amendment
notes to ADRs 0027 and 0052.

Verify: `cargo test --test fragment --test links --test pack --test order --test product_free`,
then `nix flake check`, clippy, and fmt.

Commit: `Document line-level route proofs and wake-doctor release notices`.

- [ ] **Step 1: update help, prompts, docs, and ADRs; run checks and `nix flake check`; commit.**

## Left to the Mayor

- Close any leftover pacing records in the city's store (dropped Part 4).
- Land Part 7 before deriving Part 5, so Part 5 builds on the single table
  shape with no `[groups]` branches.
