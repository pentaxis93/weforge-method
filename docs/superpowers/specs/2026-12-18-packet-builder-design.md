# packet-builder: design

Date: 2026-12-18. Slug: `packet-builder`. Home: `weforge-method`, the WeForge pack.

Status: derived on 2026-12-18 on Gemini 4 Neon through the Antigravity CLI on Babbie by the packet-builder hand, without the operator, from the liaison's handover of 2026-12-18T13:13Z and the sources read at commits `c7eb8788` (`weforge-method`), `fcdce16` (`weforge-commons`), `f19b708d` (`escapewheel.org`), and `692c145` (`sigil-craft`); not yet reviewed; to be reviewed against the live repository by a model of another family, and approved by the liaison.

Claims about parts of the repositories or host environment not established by direct reading in this session are marked `[unverified]` and gathered in [Unverified repository claims (for the plan)](#unverified-repository-claims-for-the-plan) so the plan verifies each one before building.

## Intent

When a design question goes to the Gemini app under the standing decision "how a design is made" (2026-12-16), or a morning crafting-circle formulation runs in the Gemini app under "when a casting's place is made" (2026-12-18), the app's designer reads through a plain-text packet assembled from the live repositories. The app's Import code passes only a directory listing with no file contents, holds one repository per chat, and names no commit (tested 2026-12-18), and interactive repository reading requires Tasks, which is unavailable for the coming months. The packet is therefore the designer's eyes for that period.

Until now, the liaison has cut packets by hand inside its own conversation (or from a private recipe kept in its notebook for morning formulations). Every drift that derivation designs needed correcting for in review came from context the hand-cut packet left out: rules and their enforcing code (`destination-metadata-schema`, 2026-12-15), outside readers of renamed paths and real ADR history (`wheel-architecture`, 2026-12-16), and the destination graph, Morphology, and a recent working (`formulation`, 2026-12-17). Cutting packets inside the liaison's session also spends Claude's tightest subscription pool and fills the conversation kept for the operator.

This change makes cutting a packet a reliable, cheap, repeatable act that the liaison invokes outside its own context whenever a design question or morning formulation goes to the Gemini app. A Rust program in `weforge-method` (`weforge-packet`, exposed as `gc weforge-method packet`) performs all deterministic work: live repository scanning, commit pinning, rule-and-enforcer pairing, mechanical cross-repository incoming-dependency search, repository-declared reading-list expansion, ADR and beads history gathering, privacy gating, packet assembly, and manifest generation. A cheap, read-only selector model (Sonnet-class tier, configured in city configuration and never hardcoded in the pack) performs only the judgment work: widening vocabulary from the repositories' own documents, spotting indirect references in prose or configuration that tools cannot see, and producing a ranked selection plan. Every packet is logged with its manifest, every recall miss and precision-waste signal is counted per packet and sliced by material kind, and every recall miss closes through a correction to the builder and a regression rerun confirming the missing item now appears. The morning formulation packet becomes one case of the builder, retiring the liaison's hand-kept notebook recipe.

## Decided and proposed

### Decided by the operator before this session

1. **Open `packet-builder` with its charge and route** (2026-12-18T13:11Z, carried in the liaison's handover of 2026-12-18T13:13Z). Make cutting a packet for the Gemini app a reliable, cheap act the liaison can do outside its own context whenever a design question goes to the app: derived fresh from the question and the live repositories (never from an earlier packet), complete before small, manifested with files, commits, and reasons, counting and correcting misses in the builder, keeping private material limited to what the operator has already put in the app's reach, and retiring the liaison's hand-kept morning formulation recipe. Reason (as recorded): the Gemini app is a premium allowance the city does not otherwise draw on, available for the heaviest design work over the coming months; derivation in the app has given very good designs and uses the operator's time well; what limits it is the packet, since every drift its designs needed correcting for came from context the packet left out; and Import code does not pass file text, so the packet is how the app's designer reads for that time.
2. **How a design is made** (standing decision, "how a design is made", 2026-12-16). A design whose principles are settled is made as a derivation-based design session on Gemini 4 Neon in the Gemini app, with the operator, from a packet carrying background, the operator's decisions with their reasons, the rules the design must obey and the code that enforces them, and the derivation instruction; a model of another family reviews the spec against the live repository and the liaison triages and approves. In a pinch, the same session runs on Babbie as a city hand on Neon through the Antigravity CLI, reading repositories directly without a packet. Reason (as recorded): Neon handles heavy design as well as Fable at no practical cost in the app; derivation from settled principles is done better in one pass; the operator is usually present for the few questions that are theirs; and the Anthropic allowance is kept for the Mayor and the liaison.
3. **Derivation method's single home** (2026-12-18T08:35Z, carried in `derivation-method`'s brief). No brainstorming skill is built inside the Gemini app; the derivation method gets one home in a repository (on `weforge-commons` ADR 0036's mirrored list), and packets carry that text from there until a mirror lets the designer read repositories itself. Reason (as recorded): the method lasts, while the packet is a stopgap transport the mirror will replace, so a skill inside the app would tie the method to the transport being replaced.
4. **Decisions made in a derivation session** (standing decision, "the operator's decisions made in a derivation session", 2026-12-16). Decisions recorded in the session's spec with question, options, choice, and reason stand as the operator's without post-session restatement, backed by cross-family review checking that the record says no more than the option chosen. Reason (as recorded): reasons are articulated in the flow of the session and cannot be reconstructed afterwards; trust is built into the process.
5. **Operator's preference on inference-intense work** (standing decision, "which model the operator works with on inference-intense work when they are in the loop", 2026-12-15). When the operator is in the loop on inference-intense work such as drafting a design, they prefer Gemini through the app's packet workflow; this chooses no model for work the city does without them. Reason (as recorded): Gemini runs on its own allowance and spares Claude, the city's tightest pool, and the packet workflow is usable.
6. **Models in Antigravity and `capacity.toml` as single model authority** (standing decisions, "the model of the city's runs in Antigravity", 2026-12-09 and 2026-12-10; "the city's use of the operator's Antigravity subscription (Gemini)", 2026-12-10; `capacity.toml` single-place decision, 2026-12-13; "which version of a model", 2026-12-11). Every Antigravity run names its model explicitly and never relies on Babbie's saved default. Gemini runs in Antigravity run on Neon (not Hydrogen, which is reserved for the operator's own lighter use). Claude models in Antigravity may be used for city work because the "Claude and GPT models" quota group is separate from Gemini's (verified in `skills/harnesses/agy.md`), so using it spends an already-paid allowance without touching Gemini's or Claude's own pool. `capacity.toml` is the one place that sets which model every kind of work runs on, with indexing and cataloging on light or middle models, and every model kept at the latest version of its line. Reason (as recorded): Hydrogen is for the operator's lighter use; a separate Antigravity quota costs nothing extra; centralizing model choices prevents arbitrary drift.
7. **Cross-family review verified by run record** (standing decision, "who reviews a piece of work", 2026-12-11; `weforge-commons` ADR 0040). Every review of a spec, plan, or complex change is by a model of another family than its author's, verified from the run's own record rather than the model requested.
8. **Rust for WeForge programs** (`weforge-commons` ADR 0014, 2026-11-03). Rust, not Python, for every program WeForge writes; shell is only for thin glue between tools.
9. **Quick fixes found in use** (standing decision, "a quick fix to something that has just landed, found in using it", 2026-11-16). Small refinements to a skill, prompt, or city machinery found while using it need no operator approval; they are filed with the Mayor and dispatched promptly.
10. **What may stop work and pacing** (standing decisions, "pacing a subscription's burn", 2026-11-22; "what may stop work", 2026-11-28). Only a real dependency stops work; pacing steers by order and provider, never by holding ready work.
11. **Public text, craft, spelling, and library privacy** (standing decisions: "the spelling of the operator's public text", 2026-11-27, and `weforge-commons` ADR 0037; "what public text may say of the operator's library", 2026-12-03; "what of the craft enters public text", 2026-12-09; "what public text says of the operator", 2026-12-12). Public text uses American English spelling, names no store IDs, names no book of the operator's library, keeps private working folders (`sigil-workings`) and the liaison's notebook private, states choices in engineering terms, and keeps `escapewheel.org`'s craft public in `escapewheel.org/craft/`.
12. **Rules bind only by load-bearing reasons, and tests do not freeze prose** (standing decisions, 2026-11-19 on frozen-copy tests; "a rule in the city's records that binds how work is done", 2026-12-14). Tests verify machinery, invariants, layout, pointers, and non-repetition, never frozen prose wording. Every rule carries a load-bearing reason and reaches no further than that reason.
13. **No advance preparation of crafting-circle workings** (standing decision, "when a casting's place is made", 2026-12-18). No working folder is laid before the circle; formulation in the Gemini app continues without a pre-laid working folder.

### Proposed by this design (for liaison approval)

1. **Home (`weforge-method`).** Build the mechanical tool (`weforge-packet`), pack command (`commands/packet/`), pack skill and evolvable rules (`skills/packet/`), tests, and ADR in `weforge-method`, keeping all city-specific paths, private repository allowlists, and model choices in city configuration (`<city>/packets.toml`).
2. **Builder's form (split mechanics and judgment).** A Rust binary `weforge-packet` (`gc weforge-method packet`) with seven subcommands (`scan`, `deps`, `build`, `assemble`, `audit`, `miss`, `stats`) paired with the pack skill `weforge-method.packet` (`skills/packet/SKILL.md`), evolvable selection rules (`skills/packet/selection-rules.md`), a question-kind-against-selection-steps matrix (`skills/packet/matrix.toml`), and an interim derivation-method text (`skills/packet/derivation-method-interim.md`) that retires when `derivation-method` merges. Add one provider-agnostic pointer bullet to `agents/liaison/prompt.template.md` (`## What you do`).
3. **Selection pipeline.** Every cut derives fresh from the question and live checkouts: mechanical reconnaissance (`scan`), rule-and-enforcer pairing, mechanical cross-repository incoming-dependency search (`deps`), repository-declared reading-list expansion (reading `escapewheel.org/craft/` directly for formulations), ADR and beads/standing-decision gathering, followed by one read-only selector pass that widens vocabulary from the repositories' own documents, keeps every direct hit, orders by relatedness, and outputs a structured selection plan that `assemble` verifies against live git `HEAD`, checks against the privacy gate, and formats into a manifested plain-text packet.
4. **Miss counting and improvement loop.** Keep an append-only ledger outside public git and outside scratch cleanup at `<city>/.gc/weforge-packet/` (`packets.jsonl`, `misses.jsonl`, `manifests/<packet-id>.json`). Count recall misses (`designer-unverified`, `review-missing`, `recipe-diff`) separately from precision waste (unused manifest files), slice every record by material kind, trace each miss to one or more builder steps, and close each recall miss only with a concrete builder fix (quick-fix in `weforge-method` or reading-list fix in the target repo) plus a rerun test proving the item now appears.
5. **Model routing.** Name no model or provider in `weforge-method`; map packet selection to `weforge-policy`'s existing `research` kind (middleweight tier). In Babbie's `<city>/packets.toml`, configure `claude-sonnet-5-5-medium` via `agy` (drawing on Antigravity's separate "Claude and GPT models" `3p` allowance, sparing Claude's pool, Codex's overrun week, and Gemini's crafting-circle hold window), with `gemini-4-neon-low` via `agy` as fallback, verifying the actual model from the run's transcript on every cut.
6. **Morning formulation recipe retirement.** Once `packet-builder` is live, the liaison runs its first morning formulation through `gc weforge-method packet build --kind formulation`, compares the manifest itself against its private notebook recipe (no other session reads the notebook), logs any gap as a `recipe-diff` miss and fixes it, and removes the recipe note from its notebook under ADR 0032's ladder once one live run matches cleanly.

## Design

### 1. Home

The change's home is **`weforge-method`** (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`).

Derived from `weforge-commons` ADR 0003 (the home is where most of the change lands), `weforge-method` ADR 0019 (the WeForge pack is the Method in the city), ADR 0029 and ADR 0044 (the liaison's skills, prompt, and `gc weforge-method item` live in `weforge-method`), and `weforge-commons` ADR 0014 (Rust programs live in the repository's Cargo workspace). Adding `[[bin]] name = "weforge-packet"` to `weforge-method`'s `Cargo.toml` installs the binary on Babbie through `flake.nix`'s `weforge-method` package with no change to `flake.nix` (verified at `flake.nix` lines 62–87: `postInstall` removes only `weforge-test-double`).

Because `weforge-method` is a public repository on `weforge-commons` ADR 0036's mirrored list, nothing in `weforge-method` hardcodes host paths, private repository names, private working contents, or specific model IDs. All city-local facts (repository paths outside rigs, private allowlists, selector harness and model, and the path to `derivation-method`'s text if homed elsewhere) live in city configuration (`<city>/packets.toml`).

Declined alternative: placing the builder in `weforge-internal` (private). Cutting design packets is general city craft usable by any WeForge city; putting it in a private repository would split the liaison's command and skill surface across two packs and hide reusable selection rules behind a private boundary for no privacy reason.

### 2. The builder's form

The builder separates deterministic mechanics from semantic judgment across three pieces: a Rust program (`weforge-packet`), a pack skill and its evolvable rule files (`skills/packet/`), and one city configuration file (`<city>/packets.toml`).

#### The Rust program: `weforge-packet` (`gc weforge-method packet`)

Declared in `Cargo.toml` as `[[bin]] name = "weforge-packet"` (`src/bin/packet.rs`, module `src/packet/`), exposed through `commands/packet/run.sh` and `commands/packet/help.md`.

`commands/packet/run.sh` passes the pinned pack root so `weforge-packet` always reads the rules, matrix, and interim method file from the exact pack revision the city runs, without depending on whether Gas City sets `GC_PACK_DIR` `[unverified]`:

```sh
#!/bin/sh
WEFORGE_PACK_DIR="${WEFORGE_PACK_DIR:-$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)}"
export WEFORGE_PACK_DIR
exec weforge-packet "$@"
```

Putting the evolvable rule files inside `skills/packet/` (`selection-rules.md`, `matrix.toml`, `derivation-method-interim.md`) rather than `assets/` has a concrete operational reason verified against `src/pin.rs`: `PROGRAM_PATHS` covers `src/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`, `nix/`, and `rust-toolchain.toml`, while `ROUTE_DIRS` covers `formulas/`, `assets/`, `doctor/`, and `agents/`. Keeping evolvable selection rules and the question-kind matrix under `skills/packet/` means a quick-fix updating a rule or matrix row after a miss triggers neither a NixOS host rebuild nor a `route-audit` task; `weforge-pin` moves the city's pin automatically within ten minutes of merge.

Subcommands:

```sh
gc weforge-method packet scan --question <file|-> --kind <kind> [--slug <slug>] \
  [--repo <name-or-path>]... [--rename <token>]... [--allow-private <repo>]... \
  [--city <path>] [--out <scan.json>]

gc weforge-method packet deps --repo <name-or-path>... [--allow-private <repo>]... \
  [--city <path>] <pattern>...

gc weforge-method packet build --question <file|-> --kind <kind> [--slug <slug>] \
  [--repo <name-or-path>]... [--rename <token>]... [--allow-private <repo>]... \
  [--decisions <file>] [--no-model] [--max-file-bytes <n>] \
  [--out <dir>] [--city <path>]

gc weforge-method packet assemble --plan <selection.json> --question <file|-> \
  [--decisions <file>] [--allow-private <repo>]... [--max-file-bytes <n>] \
  [--out <dir>] [--city <path>]

gc weforge-method packet audit <packet-id> --spec <file> [--city <path>]

gc weforge-method packet miss add <packet-id> --kind <recall|precision> \
  --source <designer-unverified|review-missing|recipe-diff|unused> \
  --material <rules|enforcing-code|outside-readers|decision-history|domain-concept|reading-list|live-state> \
  --item <path-or-name> --cause <step> [--cause <step>]... [--note <text>] [--city <path>]

gc weforge-method packet miss close <miss-id> --disposition <fixed|wontfix> \
  [--fix-commit <sha>] [--verified-rerun <packet-id|test-name>] [--reason <text>] [--city <path>]

gc weforge-method packet miss list [--open] [--packet <packet-id>] [--city <path>]

gc weforge-method packet stats [--since <duration>] [--kind <kind>] [--json] [--city <path>]
```

Exit codes follow `weforge-item` and `weforge-policy` conventions: `0` success, `1` runtime/tool/harness failure (including selector model mismatch or unreadable git/bd state), `2` invalid arguments or unreadable `packets.toml`, `3` rule refusal (privacy boundary violation, unapproved private repo, missing target file at `HEAD`, or dirty-tree refusal when strict).

#### Context isolation (keeping the liaison's context clean)

The liaison never reads candidate source files or the finished packet body into its own conversation. It writes the concise question brief (and any operator decisions not yet on a bead) to a small file, runs `gc weforge-method packet build ...`, and receives only a short structured summary on stdout:

```text
packet: pkt-20261218-wheel-architecture-01
path: /path/to/pkt-20261218-wheel-architecture-01-packet.md
manifest: /path/to/manifests/pkt-20261218-wheel-architecture-01.json
files: 42 (est. 118400 tokens, 473600 bytes)
repos: escapewheel.org@f19b708d, weforge-commons@fcdce16
selector: claude-sonnet-5-5-medium (verified: claude-sonnet-5-5-medium)
warnings: none
```

The liaison's context spends roughly ten lines per packet cut regardless of whether the packet carries 100,000 or 400,000 tokens.

#### The four-stage cutting pipeline

Every `packet build` derives its selection fresh from the question and live repositories, never by copying or editing an earlier packet.

```mermaid
flowchart TD
    Q["Question brief + kind + repos + optional decisions"] --> S["Stage 1: packet scan (Rust, deterministic)"]
    S --> S1["Git HEAD & dirty-tree check + file inventory"]
    S --> S2["Rule-and-enforcer pairing (rules + checking code)"]
    S --> S3["Mechanical cross-repo incoming deps (git grep / regex)"]
    S --> S4["Repository reading-list expansion (e.g. craft/)"]
    S --> S5["ADRs + live beads + standing decisions (bd direct)"]
    S1 & S2 & S3 & S4 & S5 --> D["scan.json (compact reconnaissance dossier)"]
    D --> M["Stage 2: Selector model (read-only CLI, Sonnet-class)"]
    R["skills/packet/selection-rules.md + matrix.toml"] --> M
    M -->|can call packet deps| S3
    M --> P["selection.json (ranked, reasoned, sliced file plan)"]
    P --> A["Stage 3: packet assemble (Rust, deterministic)"]
    A --> G["Privacy gate + live HEAD read + derivation-method text"]
    G --> O["Plain-text packet + manifest.json + packets.jsonl entry"]
```

##### Stage 1: Mechanical reconnaissance (`packet scan`)

Runs deterministically in Rust with zero LLM tokens:

1. **Repository discovery and commit pinning.** Resolves candidate repositories from `--repo`, the city's rigs (read directly from city files via `src/rigs.rs`, skipping `gc rig list` overhead), and additional repositories declared in `<city>/packets.toml` (such as `pentaxis93-nix-config`, `weforge-infra`, `sigil-workings`, or `sales-page-builder`). Records each repository's live `HEAD` commit SHA, branch, and whether tracked files have uncommitted edits.
2. **Rule-and-enforcer pairing (library record, 3).** Identifies governing rule files in each target repository (`AGENTS.md`, `CONTRIBUTING.md`, `docs/site.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`, `craft/AGENTS.md`, `skills/*/SKILL.md`, `docs/adr/*.md`) and mechanically finds the code and tests that read or enforce them by scanning tracked source files (`src/`, `tools/`, `tests/`) for references to those rule file paths or domain-schema constants (for example, `tools/site/src/check.rs` and `tools/site/src/voice.rs` reading `craft/voice/voice.md`, `tools/site/src/glossary.rs` enforcing `site/glossary.toml`, and `tests/liaison.rs` enforcing `agents/liaison/prompt.template.md`). Whenever a rule document is selected, its paired enforcing code is attached automatically as a mandatory companion.
3. **Mechanical cross-repository incoming-dependency search (`packet deps`) (library record, 3).** For every `--rename` / `--symbol` argument (and for path, field, TOML table, or URL patterns extracted from the question brief), searches tracked files across **every** configured repository in scope (excluding unauthorized private repositories) using `git grep` or Rust `regex`. Groups hits by repository and top-level component (e.g., `tools/take-entry.sh`, `tools/song-release/src/`, `tools/starter-kit/src/`, `tools/course/src/`, `sigil-workings/.agents/plugins/keeper/`, Nix/infra consumer files). This computes incoming dependencies mechanically so no outside reader of a renamed or moved name depends on a model's memory.
4. **Repository-declared reading-list expansion.** Checks whether the target repository declares an authoritative reading list for the requested `--kind` (configured by repo-local reading-list rules in `skills/packet/matrix.toml` and `packets.toml`, grounded in live repository paths rather than static file lists). For `--kind formulation` on `escapewheel.org` + `sigil-workings`, `scan` reads `escapewheel.org/craft/` directly (not archived `sigil-craft`) and mechanically resolves every file set named by `craft/docs/workflows.md`, `craft/skills/circle-opening/SKILL.md`, `craft/skills/archetypal-invocation/SKILL.md`, `craft/skills/archetypal-correspondences/SKILL.md`, and `craft/skills/archetypal-invocation/references/placement.md`:
   - the craft skills and references themselves (`archetypal-correspondences/SKILL.md`, `archetypal-invocation/SKILL.md`, `references/placement.md`, `references/site_entry_standard.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`);
   - the published Wheel and site references (`site/wheel/[0-9]*-*.toml`, `site/wheel/*.md`, `site/wheel/apart.toml`, `site/copy/method.md`, `site/glossary.toml`, `site/copy/philosophy.toml`);
   - **the destination graph**: all `entries/*/entry.toml`, `site/wheel/[0-9]*-*.toml`, `site/copy/philosophy.toml`, and (in `sigil-workings`) `workings/*/entry/placement.toml`;
   - **all published entries and their Morphology**: every `entries/*/` prose section AND `entries/*/crafting.md` (which ADR 0031 hides from the rendered site, so reading only web pages misses it);
   - **unpublished workings in `sigil-workings/workings/`**: reads each `workings/*/working.toml`; for any working whose `stage` is not `published`, includes its `working.toml` and its permitted draft files (`entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`, `entry/placement.toml`, or `intent.md` when `entry/` is absent), strictly observing `circle-opening`'s boundary that private notes of *other* workings (`crafting-notes.md`, `song-notes.md`, `placement-notes.md`, `notes/`, `interviews/`, `private-field-notes.md`, `formulation-insights.md`) stay excluded;
   - `sigil-workings/research/*` (all files);
   - if resuming an existing working at stage `forming`, that specific working's `intent.md` and `placement-notes.md` (and `formulation-insights.md` for that station if present).
   Because `scan` expands live globs from `escapewheel.org` and `sigil-workings` at runtime, newly published entries, newly cast unpublished workings (such as Camber on 2026-12-17), and newly added graph or research files enter every packet automatically.
5. **Decision history (ADRs and beads).** Indexes every ADR in target repositories and `weforge-commons` (`docs/adr/`, parsing number, title, status, and `Amends`/`Supersedes` references). Reads the city's planning store and target rig store directly via `bd` (`src/rigs.rs::bd_direct`, avoiding `gc bd`'s pack-check overhead per `docs/delivery.md`):
   - the change's epic and children if `--slug` exists;
   - open/recent sibling epics in the target rig (surfacing colliding in-flight changes such as `working-placement` or `metadata-emergence`);
   - the standing-decisions bead (`label = standing-decision`), parsed into newest-comment-per-kind entries carrying kind, date, text, and reason, with raw bead IDs stripped.
   - For `rename-or-cutover` or ADR-amending questions, also collects a bounded `git log --oneline` summary of the relevant paths so the designer derives chronology from real commits rather than inventing history.

##### Stage 2: Vocabulary expansion and selection judgment (Selector model)

A single read-only print-mode invocation of the configured Sonnet-class selector model (outside the liaison's session context; skipped when `--no-model` is passed for deterministic mechanical tests).

The selector receives:
- the question brief and any supplied operator decisions;
- `skills/packet/selection-rules.md` and the active row of `skills/packet/matrix.toml`;
- `scan.json` (the full reconnaissance dossier);
- read-only access to the authorized live repositories (never unauthorized private repositories), plus the read-only command `weforge-packet deps` so it can run additional mechanical dependency searches for any newly discovered term, config key, or file pattern.

The selector enforces four rules (library records 1 and 3):

1. **Keep every direct hit.** Never drop a file named by the question, a file returned by a repository reading list, a matched rule or its paired enforcing code, or a mechanical incoming-dependency hit.
2. **Widen from the repositories' own vocabulary, never by guessing (library record, 1).** Read the relevant `AGENTS.md`, ADRs, glossary, and target source files to discover related concepts, synonyms, data structures, and indirect references in configuration, templates, or prose that literal grep could not see (library record, 3). Follow every ADR `Amends`/`Supersedes` chain so superseded history is read directly from the source record, preventing false history.
3. **Order by relatedness rather than cut (library record, 1).** Assign every selected item a slice (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`), a one-sentence reason why this question needs it, and an integer priority rank (`1` mandatory core through `4` widened context). Include whole files by default (since Gemini 4 Neon's ~1M-token window is not the limit and partial excerpts invite unverified assumptions); use line ranges only for generated or massive files where a whole file adds pure noise, and record that choice in the manifest.
4. **Emit `selection.json`.** Return only a validated JSON selection plan; never transcribe repository contents into the selection plan.

##### Stage 3: Mechanical assembly, privacy gate, and manifest (`packet assemble`)

`weforge-packet` takes `selection.json` and builds the packet without any model involvement:

1. **Privacy gate (hard fail, exit 3).** Before reading any file's bytes, validates every entry in `selection.json`:
   - Any repository not marked `public = true` in `packets.toml` (or not a public rig) is refused unless BOTH (a) listed under `[privacy.app_reachable]` in `packets.toml` as already placed in the app's reach by the operator, AND (b) explicitly passed via `--allow-private <repo>` on this invocation.
   - Even when a private repository is authorized, every path is checked against unconditional deny patterns: the liaison's notebook (`WEFORGE_LIAISON_NOTEBOOK` and default state path), the operator's reference library paths (configured in `packets.toml` `[privacy.never_include]`, plus default patterns for secret/key/credential files such as `/run/secrets`, `.env`, `*.key`, `antigravity-oauth-token`), and per-repository private-file deny rules (such as `sigil-workings`'s rule keeping other workings' private notes out of a formulation packet).
   - For public-only design packets (no `--allow-private`), verifies that rendered beads/standing decisions carry zero raw store IDs (citing standing decisions by kind and date, and changes by slug alone) so the designer cannot leak a store ID into a public spec.
2. **Live read and commit verification (`Nothing checks itself`).** Reads every selected file directly from disk at the verified repository checkout, checks `git rev-parse HEAD` and `git status --porcelain -- <path>`, refuses any nonexistent path (preventing hallucinated file paths from entering a packet), and marks any file with uncommitted edits explicitly as `[dirty working tree]` in the manifest (or refuses if `--strict-clean` is set).
3. **Method text inclusion.** For design-derivation kinds (`design-change`, `schema-and-rules`, `rename-or-cutover`), reads the derivation method's text from `packets.toml`'s `derivation_method_file` (pinned to its repository commit in the manifest). Until `derivation-method` lands at its home, falls back to `$WEFORGE_PACK_DIR/skills/packet/derivation-method-interim.md`, explicitly labeled `interim (until derivation-method lands)` in the manifest. For `formulation`, omits the design derivation method because the craft's formulation skills supply the method.
4. **Plain-text rendering and manifest.** Writes two files:
   - `<out>/<packet-id>-packet.md`: UTF-8 plain text structured in fixed order:
     1. **Packet Header** (packet ID, UTC timestamp, kind, repositories with full commit SHAs, total files/bytes/estimated tokens, requested and verified selector model).
     2. **Question and Operator Decisions** (the exact brief and decisions supplied, clearly demarcated from repository files).
     3. **Method** (`derivation-method` text, or interim fallback, for design derivations).
     4. **Manifest** (Markdown table: `# | Repo | Path | Commit | Slice | Est. tokens | Why it is here`).
     5. **Standing Decisions and Beads Context** (filtered by relevance, cited by kind/date and slug, no store IDs).
     6. **Repository Files**, grouped in slice order (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`) and sorted by rank within each slice, each wrapped in unambiguous delimiters:
        ```text
        === FILE: <repo>:<path> @ <short-sha> [<slice>] ===
        <verbatim file contents>
        === END FILE: <repo>:<path> ===
        ```
     7. **Scope Boundary Note**: lists every repository scanned, every private repository excluded, and reminds the designer to mark any claim outside the manifest `[unverified]`.
   - `<state-dir>/manifests/<packet-id>.json`: machine-readable manifest (schema version, packet metadata, full file list with SHA-256, bytes, estimated tokens, slice, rank, and reason).
   - If `--max-file-bytes` is exceeded (in case the Gemini app imposes a per-file upload limit `[unverified]`), splits cleanly at file boundaries into `-part1.md`, `-part2.md`, ..., repeating the manifest in Part 1 and noting part boundaries.
   - Appends one summary record to `<state-dir>/packets.jsonl`.

#### Question-kind against selection-steps matrix (`skills/packet/matrix.toml`)

Following library record 6, a small TOML matrix in `skills/packet/matrix.toml` maps question kinds to required builder steps, revised as miss records accumulate:

| Question kind | Inventory & commits | Repo reading lists | Rules + enforcing code | Mechanical incoming deps | ADRs & git history | Beads & standing decisions | Vocabulary expansion | Private working context |
| --- | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| `design-change` | Required | If present | Required | If renaming or moving | Required (target + commons) | Required | Required | Refused unless `--allow-private` |
| `schema-and-rules` | Required | If present | Required (all voice, schema, glossary rules + checkers) | If altering existing fields | Required | Required | Required | Refused unless `--allow-private` |
| `rename-or-cutover` | Required (all configured repos) | If present | Required | **Mandatory across all configured repos** | Required (full `Amends`/`Supersedes` chain + commit chronology) | Required (all colliding in-flight changes) | Required (strings, configs, prose refs) | Only if `--allow-private` |
| `formulation` | Required (Wheel + workings) | **Mandatory** (`craft/` workflow, skills, placement graph, Morphology, unpublished workings) | Required (`craft/voice/voice.md` + companion) | Off | Relevant Wheel ADRs | Standing decisions on circle/casting/Suno | Required (`research/`, new insights, recent workings) | Authorized (`sigil-workings` within `circle-opening` read boundary) |

#### City configuration (`<city>/packets.toml`)

Tracked in the city repository (like `capacity.toml`), never in `weforge-method`:

```toml
# State directory for packets.jsonl, misses.jsonl, and manifests/ (outside git and scratch).
dir = "/path/to/city/.gc/weforge-packet"
# Output directory for assembled plain-text packets delivered to the operator.
out_dir = "/path/to/city/.gc/weforge-packet/packets"

# Path to derivation-method's canonical file once merged (absent -> pack interim fallback).
# derivation_method_file = "/path/to/repo/path/to/derivation-method.md"

[selector]
# Used while capacity.toml has no [policy] or lacks Antigravity classes.
harness = "agy"
model = "claude-sonnet-5-5-medium"
fallback_harness = "agy"
fallback_model = "gemini-4-neon-low"
timeout_seconds = 300

# Additional local repositories beyond city rigs that mechanical dep scans may search.
[repos.pentaxis93-nix-config]
path = "/path/to/src/pentaxis93-nix-config"
public = true

[repos.weforge-infra]
path = "/path/to/src/weforge-infra"
public = false

# Private repositories the operator has explicitly put in the Gemini app's reach.
[privacy.app_reachable.sigil-workings]
path = "/path/to/src/sigil-workings"
read_boundary = "circle-opening" # enforces other-workings private-note exclusions

# Unconditionally blocked paths (in addition to built-in secret and notebook guards).
[privacy]
never_include = [
  "/path/to/src/pentaxis93-library",
  "/path/to/src/pentaxis93-library-originals",
  "/path/to/src/pentaxis93-marketing-library",
]
```

Notice `weforge-infra` is marked `public = false` and is NOT listed under `privacy.app_reachable`: for a public design packet, `scan:deps` may still report *only* whether a named consumer file in `weforge-infra` references a renamed binary/package (or the operator/city omits `weforge-infra` from public packets and lets the plan check it `[unverified]`), and `assemble` will never embed a file from `weforge-infra` into a Gemini app packet (consistent with `weforge-commons` ADR 0036's exclusion of `weforge-infra` from GitHub mirrors because it holds encrypted host secrets).

#### The pack skill and liaison prompt

- **`skills/packet/SKILL.md`** (`weforge-method.packet`): instructs the liaison on when to cut a packet (design derivations and morning formulations going to the external app; never for Babbie pinch-route hands that read live repos directly), how to invoke `gc weforge-method packet build` outside its context, how to pass `--allow-private` only for authorized repositories, how to run `packet audit` and `packet miss add` after a design returns from review, and how to file a quick-fix for every recall miss.
- **`agents/liaison/prompt.template.md`**: adds one provider-agnostic bullet to `## What you do` naming `weforge-method.packet` ("You cut a design packet outside your own context, with `weforge-method.packet`, when a design session runs outside the city's host, and record any misses its review finds"). Naming no provider, model, host, or path preserves `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path` and renders the operator's decision of 2026-12-18T13:11Z without adding a new rule (consistent with standing decision "what the liaison renders as envoy", 2026-11-20).

#### Retiring the liaison's hand-kept morning formulation recipe

No session other than the liaison may read the liaison's private notebook (ADR 0032). The hand-kept recipe therefore retires through the liaison's own ladder (`skills/notebook/SKILL.md`, "The ladder"):

1. After `packet-builder` is merged, installed, and pinned, the liaison runs its first morning formulation through `gc weforge-method packet build --kind formulation --repo escapewheel.org --allow-private sigil-workings ...`.
2. In that turn, the liaison compares the generated `manifest.json` against the items its own private notebook recipe calls for.
3. For every item the recipe included that the builder missed (if any), the liaison records a recall miss with `--source recipe-diff` (describing only the *kind* of file or public craft path, never quoting private notebook prose) and files a quick-fix in `weforge-method` (or `escapewheel.org/craft/` if the craft's reading list itself lacked it).
4. Once one live morning formulation runs through `packet build` with zero `recipe-diff` misses, the liaison removes the formulation-recipe note from its notebook and removes its line from `index.md` in a normal notebook commit (`repair` or `consolidation`), and tells the operator in one line that the recipe is retired.

### 3. How misses are counted and kept

#### Storage

Kept in `<city>/.gc/weforge-packet/` (configurable via `dir` in `packets.toml`), outside git, outside the public planning stores, and outside `/var/mnt/scratch/` so `weforge-close sweep` (ADR 0039) never deletes it when a change closes:

- **`packets.jsonl`**: append-only log of every packet cut (ID, UTC timestamp, slug, kind, repos and commit SHAs, private repo names if any, file count, byte count, estimated tokens, requested and verified selector model, manifest path, status).
- **`manifests/<packet-id>.json`**: exact manifest of every cut packet (files, commits, digests, slices, ranks, reasons, estimated tokens), retained for post-review precision auditing and regression reruns.
- **`misses.jsonl`**: append-only log of miss events and closure events (matching `weforge-policy`'s `moves.jsonl` pattern, never rewritten in place).
- **`packets/<packet-id>-packet.md`**: assembled packet files delivered to the operator (prunable after audit without losing `packets.jsonl`, `manifests/`, or `misses.jsonl`).

All appends take a file lock (`lock` inside `<city>/.gc/weforge-packet/`, matching `src/item/store.rs` and `src/capacity/`) so concurrent runs cannot interleave lines.

#### Separation of recall misses and precision waste (library record, 2)

Recall misses and precision waste have different causes and remedies and are never combined into a single score:

1. **Recall misses (`kind = "recall"`):** material the packet omitted that the design or formulation needed.
   - `source = "designer-unverified"`: a claim the designer marked `[unverified]` in the spec, or an artifact the designer had to ask for mid-session (as happened with the graph, Morphology, and Camber on 2026-12-17).
   - `source = "review-missing"`: a rule, enforcing file, outside reader, or historical fact that the cross-family review against the live repository caught as missing or contradicted.
   - `source = "recipe-diff"`: an item the retiring formulation recipe carried that the builder omitted.
2. **Precision waste (`kind = "precision"`):** material the packet carried that went unused in the resulting design or formulation (`source = "unused"`). Tracked per packet as a ratio and per-slice count so noisy globs or weak ranking are visible, while keeping completeness ahead of smallness.

#### Material slicing and multi-cause tracing (library records 2 and 4)

Every miss record carries:
- `miss_id` (`miss-<YYYYMMDD>-<nnn>`) and `packet_id`;
- `material_kind`: one of `rules`, `enforcing-code`, `outside-readers`, `decision-history`, `domain-concept`, `reading-list`, `live-state`;
- `item`: repository and path (or neutral file-kind description when referring to a private working file);
- `causes`: one or more contributing builder steps (`scan:inventory`, `scan:rule-enforcer`, `scan:deps`, `scan:beads`, `scan:reading-list`, `select:vocabulary`, `select:judgment`, `select:matrix`, `assemble:privacy`, `caller:brief`) so a multi-cause miss records every step that failed (library record, 4);
- `state`: `open` | `fixed` | `wontfix`, with `fix_commit` and `verified_rerun` required for `fixed`.

#### The improvement loop (library records 2, 4, and 5)

```mermaid
flowchart LR
    C["Cut packet (packet build)"] --> D["Design / formulation in app + cross-family review"]
    D --> A["Audit (packet audit --spec + review triage)"]
    A --> M["Record recall misses & precision waste (packet miss add)"]
    M --> F["Fix builder rules, matrix, or Rust scanner (quick-fix)"]
    F --> R["Rerun missed question & verify item now appears"]
    R --> X["Close miss (packet miss close --fix-commit --verified-rerun)"]
```

1. **Extract candidates mechanically (`packet audit <packet-id> --spec <file>`).** Parses `<file>` for every `[unverified]` marker (printing each as a candidate `designer-unverified` recall miss) and cross-checks `<file>` against `<packet-id>`'s `manifest.json` to list referenced vs. unreferenced manifest files (producing the packet's precision-waste count by slice).
2. **Record confirmed misses (`packet miss add`).** After the cross-family review returns and is triaged, the liaison records every recall miss from both the designer's `[unverified]` markers and the review's findings, plus the precision-waste summary.
3. **Prioritize recurring causes (`packet stats`).** `packet stats` prints per-packet recall-miss counts and precision-waste ratios, sliced by `material_kind` and ranked by recurring `causes`, plus the list of open misses. Causes that recur across packets are fixed first (library record, 4).
4. **No miss goes to waste (library record, 5).** Each open recall miss is filed with the Mayor as a quick-fix under the standing decision of 2026-11-16 ("a quick fix to something that has just landed, found in using it"). A fix that changes `skills/packet/selection-rules.md` or `skills/packet/matrix.toml` lands with no host deploy; a fix to `src/packet/` delivers normally. A fix is treated as a hypothesis until confirmed by rerunning the missed question (as a unit/integration test or live `packet build` rerun) and verifying the missed item now appears in the manifest (library records 2 and 5). Only then does `packet miss close` mark the miss `fixed`. A correction that closes most of a class of miss is kept even when not total (library record, 5).

### 4. Its model

#### In the public pack (`weforge-method`): model-independent

By ADR 0007 (amended by ADR 0022), ADR 0001, `tests/liaison.rs`, and the standing decision of 2026-12-13 (`capacity.toml` is the one place that sets which model every kind of work runs on), `weforge-method` names no model or provider in its Rust code, skill, prompt, or ADR.

Packet selection maps to `weforge-policy`'s existing **`research`** kind (`src/policy/defaults.toml`: `tier = "middleweight"`, "Surveys and searches fan out; breadth matters more than depth"), reusing the fixed 9-kind vocabulary in `src/policy/mod.rs` rather than adding a new kind.

Resolution order in `weforge-packet`:
1. If `<city>/capacity.toml` holds `[policy]` and defines a model for kind `research` on the selector's configured provider, resolve via `weforge-policy`'s resolver (`src/policy/resolve.rs`).
2. Otherwise (including today's legacy `capacity.toml` shape on Babbie, or while Antigravity models are not yet declared in `capacity.toml` classes), read `[selector]` from `<city>/packets.toml` (harness, model, optional effort, fallback harness/model).
3. Refuse to run if neither gives an explicit model: never fall back to a harness's saved host default (standing decision "the model of the city's runs in Antigravity", 2026-12-09).

#### Harness invocation and verification (`weforge-method.harnesses`)

Every selector run follows `skills/harnesses/SKILL.md`, `agy.md`, and `codex.md`:
- Always binds stdin to `/dev/null` and bounds execution with a timeout.
- Never edits `~/.gemini/antigravity-cli/settings.json` or `~/.codex/config.toml`.
- For `agy`: invokes the host `agy` wrapper (`AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true`), with `--mode plan --output-format json --model <slug>` (omitting `--effort` whenever the slug already includes its effort, avoiding the 1.5.20 override bug documented in `agy.md`), leaving slash-command expansion enabled so `--mode plan` holds, and placing `-p "$PROMPT"` last.
- For `codex`: invokes `codex exec -s read-only --ephemeral -m <model> -c model_reasoning_effort=<effort> "$PROMPT" </dev/null`.
- For `claude`: invokes through `weforge-policy run research --provider claude` when `[policy]` is active, or explicit `--model` in print mode otherwise.
- **Model readback (`Nothing checks itself`).** After the selector exits, `weforge-packet` reads the harness's own record (`~/.gemini/antigravity-cli/brain/<conversation_id>/.system_generated/logs/transcript_full.jsonl` for `agy`; stderr header for `codex`) and records both `selector_model_requested` and `selector_model_actual` in the manifest and `packets.jsonl`. If `agy` silently fell back to an unintended model (e.g., an expensive model or a wrong quota group), `packet build` emits an explicit warning (or fails under `--strict-model`) and logs the discrepancy.

#### Babbie's initial city configuration (`~/cities/weforge/packets.toml`)

Derived directly from the standing decisions and live pool state (2026-12-18):

- **Primary selector:** `claude-sonnet-5-5-medium` via `agy` (verified available in live `agy models` on Babbie).
  - **Why:**
    1. Matches the charge's "judgment at a Sonnet-class tier, or whatever proves enough".
    2. Draws on Antigravity's separate **"Claude and GPT models"** (`3p-weekly` / `3p-5h`) quota group, explicitly authorized for city work by the standing decision "the model of the city's runs in Antigravity" (2026-12-10: a separate allowance is already paid for, so using it costs nothing extra).
    3. Spends **zero** quota from Claude's own subscription (the city's tightest pool), **zero** from Codex (currently over its week), and **zero** from Gemini's quota, which is especially decisive for morning formulations cut right before the 06:00Z crafting circle, when `capacity.toml` holds Gemini idle from 05:00Z so the five-hour window stays clear for the circle.
- **Fallback selector (when `3p` quota is tight or unavailable, outside the circle's hold window):** `gemini-4-neon-low` via `agy` (verified available in live `agy models`).
  - **Why:** honors the standing decision "the model of the city's runs in Antigravity" (2026-12-09: all WeForge Gemini runs in `agy` run on Neon, never Hydrogen) while keeping cost low on Gemini's available weekly room.
- **Down-tier tuning:** Once the builder runs cleanly on the acceptance specimens and live packets, miss counts (`packet stats`) decide whether `claude-sonnet-5-5-low` or `gemini-4-neon-low` proves enough, or whether complex cutovers need `claude-sonnet-5-5-high` or `gemini-4-neon-medium`. Once `~/cities/weforge/capacity.toml` adopts `[policy]` and lists Antigravity models in its classes, `packets.toml` defers to `capacity.toml`'s `research` kind.

## Test cases

The three historical specimens of drift become the builder's acceptance tests. Each test runs `weforge-packet` against a pinned fixture or live repository revision (never against an earlier packet) and asserts that every item the hand-cut packet missed now appears in the manifest with a valid commit and reason.

### Case 1: `destination-metadata-schema` (2026-12-15, `escapewheel.org`)

- **Question as put:** Design multi-resolution metadata in typed TOML for every addressable destination on `escapewheel.org` (workings, stations with pages, domains meaning the Hub and the four Quarters, and Philosophy essays), resolved through one typed projection carrying authoritative facts, computing relationships from them, and recording through the site's glossary which concepts each destination is about, ahead of the home page's card design.
- **Builder invocation:** `--kind schema-and-rules --repo escapewheel.org`.
- **What the builder's packet must carry that the hand-cut packet left out:**
  1. `escapewheel.org:craft/voice/voice.md` (the rules the design must obey: observer stance, Clause 1 refusing second-person pronouns outside `door.md` which caught two Philosophy lines moved out of blockquotes, Clauses 4, 5, 8, 11, 12, and `## What the check holds`) and `craft/voice/voice-passages.md`.
  2. `escapewheel.org:tools/site/src/glossary.rs` (enforcing code: `LINEAGES`, `shaped()`, `seal()` showing `forms` are excluded from the seal and lineage is a closed identifier list).
  3. `escapewheel.org:tools/site/src/check.rs` (enforcing code: `texts()`, `voiced()`, `plain()`, Philosophy checks, tag checks).
  4. `escapewheel.org:tools/site/src/voice.rs` (enforcing code: reads `craft/voice/voice.md` rules block, skips blockquotes, enforces `Place::Elsewhere` vs `Place::Door` vs `Place::Witness`).
  5. Live source contracts preventing unverified claims: `tools/site/src/source.rs` (`#[serde(deny_unknown_fields)]`, `Essay::parent()`, `PartFacts::aspect()`, `Term::anchor()`), `site/glossary.toml`, `site/wheel/0-hub.toml`, and `site/copy/philosophy.md`.
- **Builder steps proved:** `scan:rule-enforcer` (pairing `craft/voice/voice.md` with `check.rs` and `voice.rs`, and `site/glossary.toml` with `glossary.rs`), `select:matrix` (`schema-and-rules`), and `select:vocabulary`.

### Case 2: `wheel-architecture` (2026-12-16, `escapewheel.org` + `sigil-workings`)

- **Question as put:** Separate `escapewheel.org`'s evolving Map (stations in mutable traversal order addressed by stable slugs with derived `№ n`) from its immutable chronological Thread (cast workings with permanent `#k` at `/entries/<face>/`), replace binary two-strand `[[set]]` passes with single-tradition `[[pass]]` passes across three tracks (Clearing, Charging, Third Force), publish `/wheel/thread/`, replace ADR 0014's per-entry gate with change-warranted editing, and migrate `sigil-workings` folders to unnumbered station-slug directories carrying `thread` in `working.toml`.
- **Builder invocation:** `--kind rename-or-cutover --repo escapewheel.org --allow-private sigil-workings --rename '[[set' --rename 'facts.number' --rename 'seq' --rename 'strand' --rename '/entries/' --rename '/wheel/stations/' --rename 'working.toml'`.
- **What the builder's packet must carry that the hand-cut packet left out:**
  1. **The intake tool:** `escapewheel.org:tools/take-entry.sh` (which enforces the `[0-9]+-...` numbered working-folder regex), `tools/test/test-take-entry.sh`, and `docs/new-entry.md`.
  2. **Song release and packages:** `escapewheel.org:tools/song-release/src/` (`feed.rs`, `site.rs`, `run.rs`, `working.rs`, `decide.rs`, `package.rs`, `ledger.rs`, `entry.rs`) and `tools/take-release.sh` (which depend on Atom feed IDs, entry addresses, and working folder shapes).
  3. **Other site consumers of numbered paths:** `escapewheel.org:tools/starter-kit/src/album.rs` and `escapewheel.org:tools/course/src/` (`author.rs`, `reader.rs`, etc.), plus `escapewheel.org:craft/skills/` (`circle-opening`, `circle-closing`, `archetypal-invocation`, `archetypal-correspondences`, `pujie-sigils`, `suno-sigils`, `references/youtube-package.md`).
  4. **Private plugins and metadata instructions in `sigil-workings`:** `sigil-workings:.agents/plugins/keeper/` (`keep.mjs`, `send.mjs`, `server.mjs`) and `sigil-workings:AGENTS.md` (with zero private working prose or private notes quoted or included).
  5. **Real decision history preventing a false ADR context:** `escapewheel.org:docs/adr/` records being superseded or amended whole (`0005`, `0008`, `0013`, `0014` with its actual 2026-12-02 17:23Z and 2026-12-05 decisions, `0017`, `0019`, `0027`, `0029`) plus real git chronology of entry publications so the designer writes no false history into an ADR's context.
  6. **Packaging/deploy consumer notice:** mechanical scan hit reporting `pentaxis93-nix-config` (where `song-release` is packaged `[unverified]`), while `assemble` keeps `weforge-infra` out of the public/app packet and lists it in the Scope Boundary Note as excluded.
- **Builder steps proved:** `scan:deps` (mechanical cross-repository incoming dependencies, library record 3), `scan:beads` + ADR chain following, `assemble:privacy` (allowing `sigil-workings` plugin/schema files under `--allow-private` while excluding private working notes and `weforge-infra`), and `select:vocabulary`.

### Case 3: Crafting circle morning formulation (2026-12-17, `escapewheel.org` + `sigil-workings`)

- **Question as put:** Cut the morning formulation packet for the Gemini app for the crafting circle's next casting on the Wheel, following `escapewheel.org/craft/`'s formulation procedure and the standing decisions on which casting comes next.
- **Builder invocation:** `--kind formulation --repo escapewheel.org --allow-private sigil-workings`.
- **What the builder's packet must carry that the hand-cut packet left out:**
  1. **The destination graph** (required by `craft/docs/workflows.md` and `craft/skills/archetypal-invocation/references/placement.md`): `escapewheel.org:entries/*/entry.toml`, `escapewheel.org:site/wheel/[0-9]*-*.toml`, `escapewheel.org:site/copy/philosophy.toml`, `escapewheel.org:site/glossary.toml`, and `sigil-workings:workings/*/entry/placement.toml`.
  2. **The Morphology of published entries** (required by `craft/skills/archetypal-invocation/SKILL.md` because ADR 0031 hides Morphology from the rendered site): every `escapewheel.org:entries/*/crafting.md`.
  3. **Recent / unpublished workings (Camber on 2026-12-17, and any current unpublished working):** every published entry in `escapewheel.org:entries/*/` at live `HEAD` (including `entries/8-camber/` once published at `bba3cf5a`), AND every working in `sigil-workings:workings/*/` whose `working.toml` stage is not `published` (carrying its `working.toml` and permitted draft files `entry/function.md`, `entry/synthesis.md`, `entry/formulation.md`, `entry/placement.toml`, or `intent.md`, while excluding other workings' private notes per `circle-opening`'s read boundary).
  4. **The craft's full formulation reading list:** `craft/skills/archetypal-correspondences/SKILL.md`, `craft/skills/archetypal-invocation/SKILL.md`, `craft/skills/archetypal-invocation/references/placement.md`, `craft/skills/archetypal-invocation/references/site_entry_standard.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`, `site/copy/method.md`, `site/wheel/*.md`, `sigil-workings/research/*`, and standing decisions on circle sequence and casting.
- **Builder steps proved:** `scan:reading-list` (following `escapewheel.org/craft/` live rather than a stale notebook recipe or archived `sigil-craft`), `assemble:privacy` (enforcing `circle-opening`'s per-working read boundary on `sigil-workings`), and `select:vocabulary`.

## Tests

Following the operator's standing decision of 2026-11-19, tests check machinery, invariants, privacy enforcement, manifest integrity, mechanical discovery, and pointers, and never freeze prose wording of `skills/packet/SKILL.md`, `selection-rules.md`, or `agents/liaison/prompt.template.md`.

1. **Unit and integration tests (`tests/packet.rs`, using synthetic temporary git repositories and `weforge-test-double`):**
   - **Scan & commit pinning:** verifies `packet scan` records exact `HEAD` SHAs, detects dirty files, pairs rule documents with their reading/enforcing code (`scan:rule-enforcer`), follows ADR `Amends`/`Supersedes` references, and reads beads/standing decisions without emitting raw store IDs on public packets.
   - **Mechanical incoming dependencies (`packet deps`):** creates multi-repo fixtures mimicking an intake script, a sibling Rust crate, a plugin script, and a test fixture referencing a renamed token; verifies `packet deps` returns every incoming reader deterministically across all configured repositories.
   - **Reading-list expansion:** builds a fixture with the `escapewheel.org/craft/` layout (including `entries/*/crafting.md`, `entries/*/entry.toml`, `site/wheel/0-hub.toml`, `site/glossary.toml`, and a mock `sigil-workings` with one published working and one unpublished working holding both `entry/function.md` and `private-field-notes.md`); verifies `scan --kind formulation` includes the graph, Morphology (`crafting.md`), and the unpublished working's permitted draft files while excluding the other working's private notes.
   - **Privacy gate (hard refusal):** verifies `assemble` exits `3` and writes no packet when (a) a private repo is included without `--allow-private`, (b) a private repo is passed with `--allow-private` but absent from `packets.toml`'s `[privacy.app_reachable]`, (c) any path hits `never_include`, the liaison's notebook, or built-in secret patterns, or (d) a public packet's rendered beads contain a store ID.
   - **Manifest & derivation-method handling:** verifies every file in the assembled packet matches its manifest entry (repo, path, commit, SHA-256, slice, reason), that interim derivation-method text is included and labeled interim when `derivation_method_file` is unset, and that a configured `derivation_method_file` replaces it verbatim with its commit SHA.
   - **Selector harness wrapper (with `weforge-test-double`):** verifies `packet build` passes stdin from `/dev/null`, passes `--model <slug>` without `--effort` for `agy`, keeps slash commands enabled for `--mode plan`, reads back `selector_model_actual` from a mock `transcript_full.jsonl`, and flags a mismatch when the transcript reports a different model than requested.
   - **Miss ledger, audit, and stats:** verifies `packet audit` extracts `[unverified]` markers and computes used vs. unused manifest counts without mixing recall misses and precision waste; verifies `packet miss add` accepts multiple `--cause` flags and enforces fixed `material_kind` values; verifies `packet miss close --disposition fixed` requires `--fix-commit` and `--verified-rerun`; verifies `packet stats` slices by `material_kind` and ranks recurring causes first.
2. **Pack, skill, and liaison tests (`tests/skills.rs`, `tests/liaison.rs`, `tests/pack.rs`, `tests/links.rs`):**
   - `every_skill_has_a_front_matter_naming_it` and `no_skill_names_the_plugin` pass with `skills/packet/SKILL.md`.
   - `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path` passes with the new pointer bullet in `agents/liaison/prompt.template.md`.
   - Command wrapper test verifying `commands/packet/run.sh` invokes `weforge-packet` with `WEFORGE_PACK_DIR` set and `commands/packet/help.md` documents every subcommand and exit code.
   - Full `nix flake check` (which runs `cargo test -- --include-ignored` with `bd` and Dolt on `PATH`, plus `python-bound` and `pins`).
3. **Live acceptance suite (run on Babbie in Part 2 against the three specimens):**
   - Runs `gc weforge-method packet build` live on Cases 1, 2, and 3 against the pinned commits (`f19b708d` and `sigil-workings` live `HEAD`), checking every required item in [Test cases](#test-cases) appears in the manifest, checking verified selector model in `packets.jsonl`, and confirming zero private-note or store-ID leakage.

## The records

1. **One new ADR in `weforge-method/docs/adr/`** (next free number after `0045` and any in-flight `crossing-discipline`/`crossing-topology` ADRs `[unverified]`): Proposed, recording why packet cutting lives in `weforge-method` as a Rust program plus pack skill (`weforge-packet`, `weforge-method.packet`), the separation of deterministic mechanics from Sonnet-class judgment, the privacy gate, the miss-counting ledger and improvement loop, and model independence via `capacity.toml` / city `packets.toml`. Records declined alternatives (`weforge-internal` as private home, cutting inside the liaison's Claude context, LLM-only selection without mechanical dependency search, copying earlier packets, mixing recall and precision counts). Names no model or version (ADR 0001).
2. **Pack documentation updates in `weforge-method`:**
   - `README.md`: add `weforge-packet` to the program list (twenty-two programs) and describe `gc weforge-method packet` and `weforge-method.packet`.
   - `docs/roadmap.md`: add packet cutting to `## Current capabilities`.
   - `docs/delivery.md`: add `weforge-packet` to the program list and verification command.
   - `skills/README.md`: add `weforge-method.packet` to the skills table and install list.
3. **No changes to `weforge-commons` ADRs or standing decisions.** This change works within existing `weforge-commons` ADRs (`0003`, `0014`, `0036`, `0037`, `0040`) and existing standing decisions without amending any of them.

## The parts, in order

1. **Part 1 (`weforge-method`): Rust tool, pack command, skill, rules, matrix, interim method text, prompt pointer, tests, docs, and ADR.**
   - Sequence coordination: if `crossing-discipline` or `crossing-topology` is open on `agents/liaison/prompt.template.md`, rebase cleanly on its merge (the liaison prompt edit is one bullet in `## What you do`, disjoint from the crossing fragments).
   - Closes on `cargo test`, `nix flake check` (under `flock /var/mnt/scratch/heavy-run.lock`), and cross-family review of the patch.
2. **Part 2 (delivery and live acceptance on Babbie: `pentaxis93-nix-config`, `weforge-infra`, `~/cities/weforge`):**
   - Advance `pentaxis93-nix-config`'s `weforge-method` input and `weforge-infra`'s `pentaxis93-nix-config` input, and deploy per `docs/delivery.md` so `/run/current-system/sw/bin/weforge-packet` is installed on Babbie.
   - Confirm `gc weforge-method pin --check` reports `level:` and `gc weforge-method packet --help` prints `commands/packet/help.md`.
   - Add `~/cities/weforge/packets.toml` configuring `claude-sonnet-5-5-medium` via `agy` (fallback `gemini-4-neon-low`), repository paths, and `[privacy.app_reachable.sigil-workings]`.
   - Run live acceptance tests on Cases 1, 2, and 3 (confirming every required item in [Test cases](#test-cases) appears, `selector_model_actual` matches requested, and privacy checks hold).
   - Liaison cuts its first live morning formulation via `gc weforge-method packet build --kind formulation`, compares against its private notebook recipe, logs and fixes any `recipe-diff` miss, and retires the notebook recipe under ADR 0032's ladder.
3. **Part 3 (follow-up quick-fix once `derivation-method` merges):**
   - Point `derivation_method_file` in `~/cities/weforge/packets.toml` (or `weforge-packet`'s default if `derivation-method` homes in `weforge-method`) to `derivation-method`'s canonical committed file, remove `skills/packet/derivation-method-interim.md`, and verify the next design packet's manifest cites `derivation-method`'s live commit.

## Completion

Done when:

1. `weforge-packet`, `commands/packet/`, `skills/packet/` (`SKILL.md`, `selection-rules.md`, `matrix.toml`, `derivation-method-interim.md`), the liaison prompt pointer, documentation updates, tests, and the new ADR are merged to `weforge-method` `main` and pass `nix flake check`.
2. `weforge-packet` is installed on Babbie, `gc weforge-method pin --check` reports `level:`, and `~/cities/weforge/packets.toml` is configured.
3. Live acceptance runs on all three drift specimens (`destination-metadata-schema`, `wheel-architecture`, and the crafting circle's morning formulation) pass every required inclusion and privacy assertion with verified selector model readback.
4. The liaison has cut a live packet through `gc weforge-method packet build` outside its own context, recorded its manifest in `<city>/.gc/weforge-packet/packets.jsonl`, and retired its hand-kept morning formulation recipe from its notebook.
5. `packet audit`, `packet miss`, and `packet stats` are active in the liaison's post-review workflow so every subsequent packet's misses are counted, sliced, and traced to builder fixes.

## Answered from silence

Every design choice where no operator decision spoke, with its reason:

1. **Home in `weforge-method` rather than `weforge-internal` or a new repository.** Matches `weforge-commons` ADR 0003 and `weforge-method` ADR 0019/0029/0044: the liaison's skills, commands, and Rust programs already live in `weforge-method`, and keeping city paths and private allowlists in `<city>/packets.toml` keeps the pack wholly public and reusable.
2. **Splitting mechanics (`weforge-packet` Rust binary) from judgment (read-only selector CLI) via `scan.json` and `selection.json`.** Derived from `weforge-commons` ADR 0014 (Rust for programs), the charge ("judgment at a Sonnet-class tier, or whatever proves enough, and the mechanics by a tool"), and library record 3 (mechanical dependency calculation vs. model judgment for indirect references); also allows deterministic unit testing of scan, deps, privacy gate, and assembly with zero LLM calls (`--no-model` / `assemble`).
3. **Placing `selection-rules.md`, `matrix.toml`, and `derivation-method-interim.md` under `skills/packet/` rather than `assets/`.** Verified from `src/pin.rs`: `skills/` is outside both `PROGRAM_PATHS` and `ROUTE_DIRS`, so quick-fix rule and matrix updates after a miss reach the liaison on the 10-minute `weforge-pin` tick without triggering a host rebuild or a `route-audit` task.
4. **Passing `WEFORGE_PACK_DIR` from `commands/packet/run.sh` via POSIX `dirname "$0"/../..`.** Ensures `weforge-packet` always finds the pinned pack's `skills/packet/` files cleanly without depending on an unverified Gas City environment variable.
5. **Adding one provider-agnostic pointer bullet to `agents/liaison/prompt.template.md` (`## What you do`).** Avoids relying solely on skill-description recall for a core liaison act (same reasoning as ADR 0040) while naming no provider, model, host, or path so `tests/liaison.rs` passes and no new rule is added beyond the operator's decision of 2026-12-18T13:11Z.
6. **Ledger location at `<city>/.gc/weforge-packet/` (`packets.jsonl`, `misses.jsonl`, `manifests/<packet-id>.json`).** Matches `weforge-capacity` (`<city>/.gc/weforge-capacity/`) and `weforge-item` (`<city>/.gc/weforge-liaison/`): survives pack pin moves, stays outside public git and public city beads (protecting private-working metadata), and stays outside `/var/mnt/scratch/` so `weforge-close sweep` never deletes miss history.
7. **Exact miss taxonomy (`material_kind` of seven values and `causes` of ten builder steps, with multi-cause support).** Extends library record 2's five material kinds (`rules`, `enforcing-code`, `outside-readers`, `decision-history`, `domain-concept`) with `reading-list` and `live-state` (directly needed by Specimen 3's Morphology and Camber misses), and implements library record 4's multi-cause tracing so recurring builder-step failures surface first in `packet stats`.
8. **Separating `packet audit` (mechanical extraction of `[unverified]` markers and used-vs-unused manifest counts) from `packet miss add` / `close` (human/liaison confirmation and fix verification).** Prevents noisy automated guesses from polluting miss records while keeping per-packet counting cheap and consistent (library records 2 and 5).
9. **Mapping packet selection to `weforge-policy`'s existing `research` kind (middleweight tier) instead of adding a tenth kind.** Preserves `src/policy/mod.rs`'s fixed 9-kind vocabulary and matches `defaults.toml`'s definition of `research` ("Surveys and searches fan out; breadth matters more than depth").
10. **Initial Babbie selector model: `claude-sonnet-5-5-medium` via `agy` (fallback `gemini-4-neon-low` via `agy`).** Uses Antigravity's separate `3p` ("Claude and GPT models") allowance authorized by the 2026-12-10 standing decision, delivering true Sonnet-class judgment while spending zero Claude subscription quota, zero Codex quota, and zero Gemini quota (avoiding any collision with the crafting circle's 05:00Z Gemini hold window). Uses `gemini-4-neon-low` rather than Hydrogen as fallback to stay strictly inside the 2026-12-09 Neon decision.
11. **Retiring the liaison's notebook recipe through the liaison's own comparison on the first live formulation run.** Respects ADR 0032's privacy wall (no other session ever reads the liaison's notebook) while ensuring zero silent regressions when the recipe retires.
12. **Interim derivation-method fallback file (`skills/packet/derivation-method-interim.md`) labeled interim in every manifest until `derivation-method` merges.** Unblocks immediate use of `packet-builder` without duplicating or usurping `derivation-method`'s permanent home, and makes the temporary fallback self-evident so Part 3 removes it cleanly (`A reason sets the reach`).
13. **Whole files by default, ordered by slice and rank, with optional `--max-file-bytes` splitting at file boundaries.** Honors "completeness comes before smallness" and Neon's ~1M-token window (library record 1) while protecting against any single-file upload size cap the Gemini app may enforce `[unverified]`.
14. **Fixed `=== FILE: <repo>:<path> @ <short-sha> [<slice>] ===` delimiters and explicit Scope Boundary Note at the packet's end.** Prevents the app's designer from confusing adjacent files, makes every commit verifiable in place, and gives the designer an explicit boundary for `[unverified]` marking.

## Non-goals

- Authoring the permanent derivation-method document (that belongs to `derivation-method`).
- Building any skill, prompt, or extension inside the Gemini app (explicitly rejected by the operator's decision of 2026-12-18T08:35Z).
- Changing any GitHub mirror, `weforge-commons` ADR, or standing decision.
- Replacing or altering the Babbie pinch route of "how a design is made" (a city hand on Neon in Antigravity reads live repositories directly and needs no packet).
- Reading or migrating the liaison's private notebook from outside the liaison's own session.
- Building an automated uploader into the Gemini app or browser automation for Google Docs.
- Adding a tenth kind to `weforge-policy`'s `KINDS` vocabulary or rewriting `~/cities/weforge/capacity.toml` into `[policy]` shape (tracked separately).

## Constraints

- **Public pack boundary:** `weforge-method` stays wholly public and general. No host names, paths, private repository contents, store IDs, book names, or hardcoded model IDs enter `weforge-method`'s pack files, prompt, skill, or ADR (verified against `tests/liaison.rs`, ADR 0001, ADR 0028, ADR 0032, and standing decisions of 2026-12-03, 2026-12-09, and 2026-12-12).
- **Private material wall:** Private files enter a packet only from repositories the operator has explicitly put in the app's reach (listed in `packets.toml` `[privacy.app_reachable]` AND passed via `--allow-private`), subject to per-repository read boundaries (such as `circle-opening`'s exclusion of other workings' private notes in `sigil-workings`). The liaison's notebook, the operator's reference library, and `weforge-infra` secrets are blocked unconditionally.
- **Outside the liaison's context:** Packet scanning, selector reasoning, and file assembly run in subprocesses outside the liaison's session; only the short summary returns to the liaison.
- **Fresh derivation every time:** No packet is constructed by copying or editing a previous packet.
- **Rust for programs:** All packet mechanics (scanning, dependency search, reading-list expansion, privacy gating, assembly, auditing, miss tracking) are written in Rust (`weforge-commons` ADR 0014); `commands/packet/run.sh` is thin POSIX shell glue.
- **Verified model readback:** Every selector run names its model explicitly (never using Babbie's saved default) and verifies the actual model from the harness's own record (`weforge-method.harnesses`, `Nothing checks itself`).
- **American English and no frozen-prose tests:** All new public text uses American English (`weforge-commons` ADR 0037), and no test asserts prose wording of a skill, rule file, or prompt (standing decision of 2026-11-19).
- **No em-dashes** in newly authored prompt or skill prose (`weforge-method.documentation` / `crossing-topology` convention).

## Library

Need: which techniques decide what context a change's designer must see
(change-impact analysis, dependency and reference tracing, relevance selection
and its completeness/precision trade-off) and how a repeated process learns
from its misses, in a form the builder's design can apply, to settle the
builder's selection procedure and its miss accounting.

Citations. The library was read by a delegated reader before the derivation,
and its six passages were given to the designer as judgments, which the design
cites by number above. The library covers the selection half by analogy and the
miss accounting thinly; it holds nothing on change-impact analysis, program
slicing or traceability as disciplines, and the record lists what was searched.
The record is at `pentaxis93-library: citations/weforge-method/2026-12-18-packet-builder-design.md`,
and it lists five corrections to the catalogue.

## For the operator

None. Confirming the liaison's judgment in its handover of 2026-12-18T13:13Z, every open question in `packet-builder` (its home, its form, how misses are counted and kept, and its model) is an engineering how settled from existing decisions, ADRs, and standing decisions.

Two boundaries stay the operator's if they ever arise later (neither is proposed or needed here): authorizing a lighter Gemini model such as Hydrogen for packet selection (which would narrow the standing decision "the model of the city's runs in Antigravity" of 2026-12-09), or adding any private repository beyond `sigil-workings` to the Gemini app's reach.

## Unverified repository claims (for the plan)

1. **Host backup coverage of `<city>/.gc/weforge-packet/` (`weforge-infra`).** Whether Babbie's backup rules back up `<city>/.gc/` whole (automatically covering `weforge-packet/`) or enumerate specific subdirectories (like `.dolt-backup/`), so the plan knows whether `weforge-packet`'s JSONL ledger needs a backup rule or already rides existing host backups.
2. **Gemini app single-file upload byte limit.** Whether the Gemini web/mobile app imposes a per-file size cap smaller than a ~1M-token plain-text packet, which determines whether `--max-file-bytes` needs a default split threshold in `packets.toml`.
3. **Gas City 1.5.1 `GC_PACK_DIR` environment variable.** Whether Gas City exports `GC_PACK_DIR` to `commands/<name>/run.sh`; the design uses POSIX `dirname "$0"/../..` in `commands/packet/run.sh` so it does not rely on it.
4. **`pentaxis93-nix-config` and `weforge-infra` consumer paths for `song-release` and `weforge-method`.** Verified from `escapewheel.org`'s `wheel-architecture` plan and `weforge-method`'s `docs/delivery.md`, not opened directly in `pentaxis93-nix-config` or `weforge-infra` during this session.
5. **Exact internal source lines of `sigil-workings/.agents/plugins/keeper/{keep.mjs,send.mjs,server.mjs}`, `escapewheel.org/tools/song-release/src/*.rs`, `tools/starter-kit/src/album.rs`, and `tools/course/src/*.rs`.** Directory layouts and file names were verified directly (and `tools/take-entry.sh` was read whole); exact symbol patterns inside those files should be checked when writing Case 2's acceptance assertions.
6. **Next free ADR number and post-merge layout of `agents/liaison/prompt.template.md`.** `weforge-method/docs/adr/` at `c7eb8788` ends at `0045` (with `0038` used twice); in-flight `crossing-discipline` and `crossing-topology` will claim ADR numbers and edit `agents/liaison/prompt.template.md` ahead of or beside `packet-builder`.
7. **Canonical home and path of `derivation-method`.** Not yet written; `packet-builder` ships `skills/packet/derivation-method-interim.md` until `derivation-method` merges.
8. **Live `agy` 1.5.20 run of `claude-sonnet-5-5-medium` in `--mode plan`.** `claude-sonnet-5-5-medium` was verified in `agy models` on Babbie, and separate `3p` quota was verified in `skills/harnesses/agy.md`; the plan should run one live smoke test verifying `transcript_full.jsonl` records `claude-sonnet-5-5-medium` and decrements `3p-5h`/`3p-weekly` rather than `gemini-5h`/`gemini-weekly`.
9. **Exact binary/command count assertions in `tests/pack.rs` (unread middle sections) and `tests/links.rs`.** Check whether any existing test in `tests/pack.rs` or `tests/links.rs` enumerates an exact list or count of pack binaries, commands, or skills that must be updated alongside `Cargo.toml`.

## Left to the plan

- Verifying every item in [Unverified repository claims (for the plan)](#unverified-repository-claims-for-the-plan) against live repositories and Babbie before writing code.
- Exact Rust module layout under `src/packet/` (`cli.rs`, `config.rs`, `scan.rs`, `deps.rs`, `reading_list.rs`, `beads.rs`, `selector.rs`, `privacy.rs`, `assemble.rs`, `audit.rs`, `ledger.rs`, `stats.rs`) and `clap` flag details.
- Exact JSON schemas for `scan.json`, `selection.json`, `manifests/<packet-id>.json`, `packets.jsonl`, and `misses.jsonl` (including schema version numbers for forward compatibility).
- Exact implementation of `scan:rule-enforcer` heuristics and `scan:reading-list` parser so `escapewheel.org/craft/`'s reading lists are followed dynamically rather than hardcoded as brittle file lists.
- Exact smoke test of `agy --mode plan --output-format json --model claude-sonnet-5-5-medium -p ... </dev/null` on Babbie (verifying `transcript_full.jsonl` model readback and `3p` quota accounting).
- Exact next ADR number and any updates required in `tests/pack.rs`, `tests/links.rs`, `README.md`, `docs/roadmap.md`, `docs/delivery.md`, and `skills/README.md`.
- Coordinating Part 1's single-bullet edit to `agents/liaison/prompt.template.md` with in-flight `crossing-discipline` / `crossing-topology`, and scheduling Part 2's host deploy and Part 3's `derivation-method` switchover.
