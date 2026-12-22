---
schema: gc.build.plan.v1
workflow:
  id: factory-definition-6
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: plan
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:768ae3939325325a9eeddf62c6303951366bb0aaeef8d0e17b017e80649f3952
      ids: [R1, R2, R3, R4, R5]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
    - id: R4
      status: covered
    - id: R5
      status: covered
---

# weforge-method implementation plan: the word, the loop and the documents (factory-definition, part 6)

## Summary

5 tasks in one chain: the skill `weforge-method.loop`, and the prompts that cite it; the cuts, and what a released factory does said as it does it; the word; what the product is free of; the README, the delivery document, the roadmap and the records. Each task's bead carries its complete brief from the feature's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 6, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. A city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's integrations are set as order overrides in its `[orders]`; the forge program merges every proposal it is asked to, the watchdog passes a proposal at silence after 72 hours, and the bridge publishes the scopes a variable or an argument names; clean close's `weforge-pin` and its order move the city's pin by rewriting versions and committing to the city's `main`; the Mayor's text and the card give a feature a deploy phase; the prompts cite weforge-commons for how the work runs.

## Proposed Implementation

1. Task 6.1 (R1): Create: `skills/loop/SKILL.md`, `tests/loop.rs`; Modify: `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md` and the shared `agents/hand-codex/prompt.template.md` entry, `agents/liaison/prompt.template.md`, `skills/README.md`, `tests/fragment.rs`, `tests/hand.rs`, `tests/liaison.rs`, `tests/skills.rs`; commit `Add the skill weforge-method.loop, and cite it from the Mayor's, the hand's and the liaison's text`. Render both launch bindings and check that each first page starts with the hook claim and cites the loop skill.
2. Task 6.2 (R2): Modify: `template-fragments/weforge-method-mayor.template.md`, `orders/watchdog.toml`, `orders/wake-sweep.toml`, `src/bin/channel.rs` (the long help), `src/upgrade.rs` if any string names a machine, `src/pin.rs` (its line on an override of `PATH`), `tests/pin.rs` if it pins that line, `tests/fragment.rs`; commit `Cut what names the operator's machine from the Mayor's text, the orders' comments and the programs' help`.
3. Task 6.3 (R3): Create: `tests/retired_word.rs`; Modify: every text the test finds under `agents/`, `assets/`, `commands/*/help.md`, `doctor/`, `formulas/`, `orders/`, `skills/`, `template-fragments/`, `factory/`, `methodologies/superpowers/` (but its `docs/`), and the string literals of `src/` that the programs print; `methodologies/superpowers/upstream.toml` with the recorded copies it holds; `tests/*` that assert the old phrases; commit `Say feature for the unit of work in every text the pack ships and its programs print, and test that the retired term stays out`.
4. Task 6.4 (R4): Create: `tests/product_free.rs`; Modify: whatever the test finds in the pack's text or the programs' strings; commit `Test that the pack, its programs' strings, the template and the defaults name no path, host, secret's path, provider, repository or person`. Check both rendered hand paths for inherited machine paths, contribution links, and delivery guidance that the configured forge cannot use.
5. Task 6.5 (R5): Create: three records in `docs/adr/`; Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md`, `tests/pack.rs` (its reading of the pin's record and the README's links), `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`, `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`, `docs/adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md`, `docs/adr/0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md`; commit `Describe the factory, its install, its autonomy and its upgrade, and record that the pack is installed with the factory, a city's settings are its own, and the factory upgrades at its owner's command`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No new crate dependency; no rewording of accepted records, past specs, plans or evidence; no renames of repositories; no change to the city's files or Babbie.

## Verification

Task 6.1: `cargo test --test loop --test fragment --test hand --test liaison --test skills`. Task 6.2: `cargo test --test fragment --test channel_command --test order --test pin`. Task 6.3: `cargo test`, the whole suite, since phrases asserted by other tests move, `cargo test --test upstream --test superpowers_pack` among them. Task 6.4: `cargo test --test product_free --test fragment --test skills --test publish --test retired_word`. Task 6.5: `cargo test --test links --test pack --test product_free --test retired_word`, then `nix flake check` detached with its log under `/var/mnt/scratch/factory-definition/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute pool's client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
