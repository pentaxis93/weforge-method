# packet-builder: design

Date: 2026-12-18. Slug: `packet-builder`. Home: `weforge-method`, the WeForge pack.

Status: derived on 2026-12-18 on Gemini 4 Neon through the Antigravity CLI on Babbie by the packet-builder hand, without the operator; reviewed the same day by a model of another family against the live repositories (the review beside the spec) and revised to the liaison's triage of all eighteen findings; the revision to be reviewed again, and approved by the liaison.

Sources verified against live checkouts at commits `c7eb8788` (`weforge-method` `main`, with `packet-builder` at `02ca5a4a`), `fcdce16` (`weforge-commons`), `f19b708d` (`escapewheel.org`), `692c145` (`sigil-craft`), `a734fff` (`sigil-workings`, structure and commit history only), and `~/cities/weforge`. Claims about parts of the repositories or host environment not established by direct reading are marked `[unverified]` and gathered in [Unverified repository claims (for the plan)](#unverified-repository-claims-for-the-plan) so the plan verifies each one before building.

## Intent

When a design question goes to the Gemini app under the standing decision "how a design is made" (2026-12-16), or a morning crafting-circle formulation runs in the Gemini app under "when a casting's place is made" (2026-12-18), the app's designer reads through a plain-text packet assembled from the live repositories. The app's Import code passes only a directory listing with no file contents, holds one repository per chat, and names no commit (tested 2026-12-18), and interactive repository reading requires Tasks, which is unavailable for the coming months. The packet is therefore the designer's eyes for that period.

Until now, the liaison has cut packets by hand inside its own conversation (or from a private recipe kept in its notebook for morning formulations). Every drift that derivation designs needed correcting for came from context the hand-cut packet left out: rules and their enforcing code (`destination-metadata-schema`, 2026-12-15), outside readers of renamed paths and real ADR history (`wheel-architecture`, 2026-12-16), and the destination graph, Morphology, and Camber (`formulation`, 2026-12-17). Cutting packets inside the liaison's session also spends Claude's tightest subscription pool and fills the conversation kept for the operator.

This change makes cutting a packet a reliable, cheap, repeatable act that the liaison invokes outside its own context whenever a design question or morning formulation goes to the Gemini app. A Rust program in `weforge-method` (`weforge-packet`, exposed as `gc weforge-method packet`) performs all deterministic work: live repository scanning, commit pinning, two-hop rule-and-enforcer pairing, mechanical cross-repository incoming-dependency search (including local-only detection of out-of-reach readers reported without path or content), ADR and beads/standing-decisions gathering (carrying the standing-decisions record whole with store IDs redacted), default-deny path-allow-list privacy gating, confined selector workspace staging, packet assembly, manifest generation, and checked miss closure. A cheap, read-only selector model, resolved solely from `<city>/capacity.toml`'s middleweight class on a provider `capacity.toml` declares today, performs only the judgment work: reading repository-owned reading lists where they live, widening vocabulary from the repositories' own documents, spotting indirect references in prose or configuration that tools cannot see, and producing a ranked selection plan. Every packet is logged with its manifest, every recall miss and precision-waste signal is counted per packet and sliced by material kind, and every recall miss closes only after `miss close` verifies its rerun manifest (with the fix commit installed and pinned) or its passing test. The morning formulation packet becomes one case of the builder, retiring the liaison's hand-kept notebook recipe.

## Decided and proposed

### Decided by the operator before this session

1. **Open `packet-builder`** (2026-12-18T13:11Z, carried in the liaison's handover of 2026-12-18T13:13Z). Decision: open this change. Reason (as recorded): the Gemini app is a premium allowance the city does not otherwise draw on, available for the heaviest design work over the coming months; the derivation method in the app has given very good designs and uses the operator's time well; and what limits it is the packet, since every drift its designs needed correcting for came from context the packet left out. (The change's charge, "What must be true", and the Import-code test noting that the operator chose the packet route knowing Import code passes no file text are the liaison's handover of 2026-12-18T13:13Z, not words of the 13:11Z decision itself.)
2. **How a design is made** (standing decision, "how a design is made", 2026-12-16). A design whose principles are settled is made as a derivation-based design session on Gemini 4 Neon in the Gemini app, with the operator; the liaison sends a packet carrying the background, the operator's decisions with their reasons, the rules the design must obey and the code that enforces them, and the instruction to derive what can be derived and to list every answer that rests on no decision. A model of another family reviews the spec against the live repository, and the liaison triages the review and approves the spec. In a pinch, when the operator's window will not open before the design holds up work that waits on it, the same session runs on Babbie as a city hand on Neon through the Antigravity CLI. Reason (as recorded): Neon handles heavy design as well as Fable at no practical cost in the app; derivation from settled principles is the envoy's real work and is done better in one pass; the operator is usually present for the few questions that are theirs; and the Anthropic allowance is kept for the Mayor and the liaison.
3. **Derivation method's single home** (2026-12-18T08:35Z, carried in `derivation-method`'s brief). No brainstorming skill is built inside the Gemini app; the method gets one home in a repository; the packet carries it until a mirror lets the designer read repositories itself. Reason (as recorded): the method lasts, while the packet is a stopgap transport the mirror will replace, so a skill inside the app would tie the method to the transport being replaced. (Separately, the liaison's correction of 2026-12-18T08:43Z noted that `weforge-commons` ADR 0036 already mirrors ten repositories read-only to GitHub, so the home's constraint is only that it be on ADR 0036's list.)
4. **Decisions made in a derivation session** (standing decision, "the operator's decisions made in a derivation session", 2026-12-16). A decision the operator makes in a derivation session stands as theirs as the session's spec records it, with the reasons the spec records, without post-session restatement, backed by cross-family review checking that the record says no more than the option chosen. Reason (as recorded): reasons are discussed and articulated in the flow of the session and cannot be reconstructed afterwards; trust is built into the process.
5. **Operator's preference on inference-intense work** (standing decision, "which model the operator works with on inference-intense work when they are in the loop", 2026-12-15). When the operator is in the loop on inference-intense work such as drafting a design, they prefer Gemini through the Gemini app's packet workflow; it is a preference for their own loop and chooses no model for work the city does without them. Reason (as recorded): Gemini runs on its own allowance and spares Claude, the city's tightest pool, and the packet workflow is usable.
6. **`capacity.toml` as the single model authority and Antigravity model rules** (standing decisions: `capacity.toml` single-place decision, 2026-12-13; "which version of a model", 2026-12-11; "the model of the city's runs in Antigravity", 2026-12-09 and 2026-12-10; "the city's use of the operator's Antigravity subscription (Gemini)", 2026-12-10). `capacity.toml` is the one place that sets which model every kind of work runs on, every provider and every tier, with indexing and cataloging on light or middle models and **no override outside it**. Every model the city uses is always the latest version of its line. Every Antigravity run names its model explicitly and never relies on Babbie's saved default; Gemini runs in Antigravity run on Neon (never Hydrogen), and Claude models in Antigravity may be used if their quota group is separate from Gemini's. Reason (as recorded): model choices without one table looked almost randomized; falling a version behind is drift nobody chose; Hydrogen is for the operator's lighter use.
7. **Cross-family review verified by run record** (standing decision, "who reviews a piece of work", 2026-12-11; `weforge-commons` ADR 0040). Every review of a spec, plan, code, or handover is by a model of another family than its author's, verified from the run's own record rather than the model requested (relaxed for routine work only by the standing decision of 2026-12-13).
8. **Rust for WeForge programs** (`weforge-commons` ADR 0014, 2026-11-03). Rust, not Python, for every program WeForge writes; shell is only for gluing tools together.
9. **Quick fixes found in use** (standing decision, "a quick fix to something that has just landed, found in using it", 2026-11-16). When a session finds, while using something that has just landed (a skill, a prompt, a text of the city's), a small refinement it needs, the fix needs no operator approval; it is filed with the Mayor and dispatched without delay.
10. **What the liaison renders as envoy** (standing decision, "what the liaison renders as envoy, and what comes to the operator", 2026-11-20). The liaison turns a clear decision of principle, architecture, or design into its detailed technical form, including approving a change to the liaison's own prompt where the change only renders a decision of the operator's and adds no rule they have not decided. Reason (as recorded): the operator is capable of decisions of principle, architecture, and design, while rendering a clear decision is what the liaison does well; bringing every detail slows the work, while bringing each real trade-off gives what only they can.
11. **What may stop work and pacing** (standing decisions, "pacing a subscription's burn", 2026-11-22; "what may stop work", 2026-11-28). Only a real dependency stops work; pacing steers only by order and provider, never by parking ready work.
12. **Public text, craft, spelling, and library citations** (standing decisions: "the spelling of the operator's public text", 2026-11-27, and `weforge-commons` ADR 0037; "what of the craft enters public text", 2026-12-09; "what public text says of the operator", 2026-12-12; and the library skill `pentaxis93-library` `skills/library/SKILL.md`, "What may leave the library", which superseded the withdrawn 2026-12-03 standing decision of the same day). Public text uses American English spelling, names no store IDs, names no book of the operator's library, keeps private working folders (`sigil-workings`) and the liaison's notebook private, states choices in engineering terms, and keeps `escapewheel.org`'s craft public in `escapewheel.org/craft/`.
13. **Rules bind only by load-bearing reasons, and tests do not freeze prose** (standing decisions, 2026-11-19 on frozen-copy tests; "a rule in the city's records that binds how work is done", 2026-12-14). Tests verify machinery, invariants, layout, pointers, and non-repetition, never frozen prose wording. Every rule carries a load-bearing reason and reaches no further than that reason.
14. **No advance preparation of crafting-circle workings** (standing decision, "when a casting's place is made", 2026-12-18). No working folder is laid before the circle; formulation in the Gemini app continues without a pre-laid working folder.

### Proposed by this design (for liaison approval)

1. **Home (`weforge-method`).** Build the mechanical tool (`weforge-packet`), pack command (`commands/packet/`), pack skill and evolvable rules (`skills/packet/`), tests, docs, and ADR in `weforge-method`, keeping all city-specific paths, public/private repository declarations, per-repository path allow-lists, and `derivation_method_file` in city configuration (`<city>/packets.toml`), and keeping all model selection in `<city>/capacity.toml` alone.
2. **Builder's form (split mechanics and judgment, no method text in the pack).** A Rust binary `weforge-packet` (`gc weforge-method packet`) with seven subcommands (`scan`, `deps`, `build`, `assemble`, `audit`, `miss`, `stats`) plus `--version`, paired with the pack skill `weforge-method.packet` (`skills/packet/SKILL.md`), evolvable selection rules (`skills/packet/selection-rules.md`), and a repository-agnostic question-kind-against-selection-steps matrix (`skills/packet/matrix.toml`). Ship **no** derivation-method text in the pack; design kinds take the method exclusively from `derivation_method_file` (the file `derivation-method` delivers) and refuse to build until it is configured. Add one provider-agnostic pointer bullet to `agents/liaison/prompt.template.md` (`## What you do`).
3. **Default-deny privacy gate with path allow-lists, confined selector, templated private reasons, and local out-of-reach reader detection.** Deny every repository by default (city rigs included) unless `packets.toml` marks it `public = true`. Authorize private repositories only through explicit path allow-lists under `[privacy.app_reachable.<repo>]` (for `sigil-workings`, only the working files `circle-opening` and `archetypal-invocation` permit plus `research/`, keeping `sigil-workings`'s `AGENTS.md` and plugin sources out of design packets). Stage a temporary workspace for the selector holding only `scan.json`, public repositories, and copied allow-listed private files, with shell tools removed on confined harnesses (`claude --restricted`). Replace selector reasons on private items with deterministic slice-and-kind templates. Allow local-only incoming-dependency scanning on out-of-reach repositories (`local_dep_scan = true`) while emitting only a pathless, contentless notice in the packet that readers exist outside its reach.
4. **One reading list, read where it lives.** Keep zero copy of the formulation reading list in `weforge-method` or `packets.toml`. Point `packets.toml` only to the repository's live reading-list documents (`escapewheel.org/craft/`'s workflow, skills, and placement reference); the selector reads the prose where it lives, resolves the live source files (including the tag index and every entry's Morphology), and `assemble` expands globs mechanically against `HEAD`.
5. **Whole standing-decisions record and two-hop rule-enforcer pairing.** Carry the city's standing-decisions bead whole with store IDs redacted rather than parsing newest-per-kind. Pair rules with enforcing code using a two-hop scan (direct path references plus sibling module/symbol companions).
6. **Miss counting, checked closure, and improvement loop.** Keep an append-only ledger at `<city>/.gc/weforge-packet/` (`packets.jsonl`, `misses.jsonl`, `manifests/<packet-id>.json`, with `<name>.lock` files). Count recall misses separately from precision waste, slice by material kind, trace multi-cause steps, record mid-session asks via the spec or a one-line operator report to the liaison, and make `miss close --disposition fixed` verify either that the named rerun's manifest contains the item on a cut with the fix commit installed and pinned, or that the named test exists and passes.
7. **Model routing solely from `capacity.toml`.** Map packet selection to `weforge-policy`'s existing `research` kind (`middleweight` tier) and resolve the model exclusively from `<city>/capacity.toml` on a provider `capacity.toml` already declares today (`claude` or `codex`, metered by existing readers). Add no Antigravity route to `capacity.toml` or `weforge-policy` and no `3p` reader; when `harness-adapter` and `model-policy` add Antigravity there, `weforge-packet` follows `capacity.toml` with no change here.
8. **Morning formulation recipe retirement.** Once `packet-builder` is deployed on Babbie (independent of `derivation-method`), the liaison runs its first morning formulation through `gc weforge-method packet build --kind formulation`, compares the manifest itself against its private notebook recipe, logs and fixes any `recipe-diff` miss, and removes the recipe note from its notebook under ADR 0032's ladder once one live run matches cleanly.

## Design

### 1. Home

The change's home is **`weforge-method`** (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`).

Derived from `weforge-commons` ADR 0003 (the home is where most of the change lands), `weforge-method` ADR 0019 (the WeForge pack is the Method in the city), ADR 0029 and ADR 0044 (the liaison's skills, prompt, and `gc weforge-method item` live in `weforge-method`), and `weforge-commons` ADR 0014 (Rust, not Python, for every program WeForge writes). Adding `[[bin]] name = "weforge-packet"` to `weforge-method`'s existing `Cargo.toml` installs the binary on Babbie through `flake.nix`'s `weforge-method` package with no change to `flake.nix` (verified at `flake.nix` lines 62-87: `postInstall` removes only `weforge-test-double`).

Because `weforge-method` is a public repository on `weforge-commons` ADR 0036's mirrored list, nothing in `weforge-method` hardcodes host paths, private repository names, private file lists, private working contents, or specific model IDs. All city-local facts (repository paths, public/private flags, per-repository path allow-lists, reading-list document entry points, and `derivation_method_file`) live in `<city>/packets.toml`, and all model choices live exclusively in `<city>/capacity.toml`.

Declined alternative: placing the builder in `weforge-internal` (private). Cutting design packets is general city craft usable by any WeForge city; putting it in a private repository would split the liaison's command and skill surface across two packs and hide reusable selection rules behind a private boundary for no privacy reason.

### 2. The builder's form

The builder separates deterministic mechanics from semantic judgment across three pieces: a Rust program (`weforge-packet`), a pack skill and its evolvable rule files (`skills/packet/`), and city configuration (`<city>/packets.toml` for paths and privacy; `<city>/capacity.toml` for models).

#### The Rust program: `weforge-packet` (`gc weforge-method packet`)

Declared in `Cargo.toml` as `[[bin]] name = "weforge-packet"` (`src/bin/packet.rs`, module `src/packet/`), exposed through `commands/packet/run.sh` and `commands/packet/help.md`, and supporting `--version` printing `weforge-packet <commit> <version>\n` (`tests/version.rs`).

`commands/packet/run.sh` passes the pinned pack root so `weforge-packet` always reads its rules and matrix from the exact pack revision the city runs, without depending on whether Gas City sets `GC_PACK_DIR` `[unverified]`:

```sh
#!/bin/sh
WEFORGE_PACK_DIR="${WEFORGE_PACK_DIR:-$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)}"
export WEFORGE_PACK_DIR
exec weforge-packet "$@"
```

Putting the evolvable rule files inside `skills/packet/` (`selection-rules.md`, `matrix.toml`) rather than `assets/` has an operational reason verified against `src/pin.rs`: `PROGRAM_PATHS` covers `src/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`, `nix/`, and `rust-toolchain.toml`, while `ROUTE_DIRS` covers `formulas/`, `assets/`, `doctor/`, and `agents/`. Part 1's initial merge touches both `src/` (requiring a host deploy) and `agents/liaison/prompt.template.md` (which is under `ROUTE_DIRS` and opens a `route-audit` task, `src/pin.rs:931-950`). Keeping evolvable selection rules and the question-kind matrix under `skills/packet/` means **subsequent quick-fixes** that adjust only `skills/packet/selection-rules.md` or `skills/packet/matrix.toml` trigger neither a NixOS host rebuild nor a `route-audit` task, so `weforge-pin` moves the city's pin automatically within ten minutes of merge whenever no undeployed `PROGRAM_PATHS` change sits on `main` (`src/pin.rs:7-10`).

Subcommands:

```sh
weforge-packet --version

gc weforge-method packet scan --question <file|-> --kind <kind> [--slug <slug>] \
  [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... \
  [--allow-private <repo>]... [--active-working <name>] \
  [--city <path>] [--out <scan.json>]

gc weforge-method packet deps --repo <name-or-path>... [--allow-private <repo>]... \
  [--city <path>] <pattern>...

gc weforge-method packet build --question <file|-> --kind <kind> [--slug <slug>] \
  [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... \
  [--allow-private <repo>]... [--active-working <name>] [--decisions <file>] \
  [--provider <name>] [--no-model] [--strict-clean] [--strict-model] \
  [--max-file-bytes <n>] [--out <dir>] [--city <path>]

gc weforge-method packet assemble --plan <selection.json> --question <file|-> \
  [--decisions <file>] [--allow-private <repo>]... [--active-working <name>] \
  [--strict-clean] [--max-file-bytes <n>] [--out <dir>] [--city <path>]

gc weforge-method packet audit <packet-id> --spec <file> [--city <path>]

gc weforge-method packet miss add <packet-id> --kind <recall|precision> \
  --source <designer-unverified|review-missing|recipe-diff|unused> \
  --material <rules|enforcing-code|outside-readers|decision-history|domain-concept|reading-list|live-state> \
  --item <path-or-name> --cause <step> [--cause <step>]... [--note <text>] [--city <path>]

gc weforge-method packet miss close <miss-id> --disposition <fixed|wontfix> \
  [--fix-commit <sha>] [--verified-rerun <packet-id> | --verified-test <test-name>] \
  [--reason <text>] [--city <path>]

gc weforge-method packet miss list [--open] [--packet <packet-id>] [--city <path>]

gc weforge-method packet stats [--since <duration>] [--kind <kind>] [--json] [--city <path>]
```

Exit codes follow `weforge-item`'s convention (`src/item/mod.rs:62-68`): `0` success, `1` runtime/tool/harness failure (including selector model mismatch under `--strict-model` or unreadable git/bd state), `2` invalid arguments or unreadable `packets.toml` / `capacity.toml`, `3` rule refusal (privacy boundary violation, unapproved private repo or non-allow-listed path, unset or missing `derivation_method_file` for a design kind, missing target file at `HEAD`, dirty-tree refusal under `--strict-clean`, or unverified `miss close`).

#### Context isolation (keeping the liaison's context clean)

The liaison never reads candidate source files or the finished packet body into its own conversation. It writes the concise question brief (and any operator decisions not yet on a bead) to a small file, runs `gc weforge-method packet build ...`, and receives only a short structured summary on stdout:

```text
packet: pkt-20261218-wheel-architecture-01
path: /path/to/pkt-20261218-wheel-architecture-01-packet.md
manifest: /path/to/manifests/pkt-20261218-wheel-architecture-01.json
files: 42 (est. 118400 tokens, 473600 bytes)
repos: escapewheel.org@8442954b, weforge-commons@fcdce16
selector: claude-sonnet-5-5 (verified: claude-sonnet-5-5, via claude)
boundary: out-of-reach incoming readers detected (details withheld)
warnings: none
```

The liaison's context spends roughly ten lines per packet cut regardless of whether the packet carries 100,000 or 400,000 tokens.

#### The cutting pipeline

Every `packet build` derives its selection fresh from the question and live repositories, never by copying or editing an earlier packet.

```mermaid
flowchart TD
    Q["Question brief + kind + repos + optional decisions"] --> S["Stage 1: packet scan (Rust, deterministic)"]
    S --> S1["Git HEAD & dirty-tree check + gated file inventory"]
    S --> S2["Two-hop rule-and-enforcer pairing"]
    S --> S3["Mechanical cross-repo incoming deps (public + local-only out-of-reach check)"]
    S --> S4["Reading-list entry-point attachment (pointers from packets.toml)"]
    S --> S5["ADRs + live beads + whole standing-decisions record (store IDs redacted)"]
    S1 & S2 & S3 & S4 & S5 --> D["scan.json (allow-listed paths only; out-of-reach dep flag only)"]
    D --> W["Confined staged workspace (scan.json + public repos + copied allow-listed private files)"]
    W --> M["Stage 2: Selector model (read-only CLI, capacity.toml middleweight, no shell)"]
    R["skills/packet/selection-rules.md + matrix.toml"] --> M
    M --> P["selection.json (ranked plan + optional extra_dep_patterns)"]
    P --> X["Post-selector mechanical deps (Rust, if extra_dep_patterns present)"]
    X --> A["Stage 3: packet assemble (Rust, deterministic)"]
    A --> G["Default-deny allow-list gate + templated private reasons + live HEAD read + derivation_method_file"]
    G --> O["Plain-text packet + manifest.json + packets.jsonl entry"]
```

##### Stage 1: Mechanical reconnaissance (`packet scan`)

Runs deterministically in Rust with zero LLM tokens:

1. **Repository discovery, default-deny classification, and commit pinning.** Discovers local repositories from `--repo`, the city's rigs (read directly from city files via `src/rigs.rs`, skipping `gc rig list` overhead; note that `city.toml` `[[rigs]]` entries carry no public flag, and rigs include private/archived repos such as `weforge-infra` and `sigil-craft`), and additional repositories declared in `<city>/packets.toml` (such as `pentaxis93-nix-config`, `sigil-workings`, or `sales-page-builder`). Every repository, rigs included, is **denied by default** for packet inclusion unless `packets.toml` classifies it as either `public = true` or `[privacy.app_reachable.<repo>]` (with an explicit path allow-list and `--allow-private <repo>` on the command line). Records each in-scope repository's live `HEAD` commit SHA, branch, and tracked-file dirty state. Inventories **only** tracked files in authorized public repositories and files matching the allow-list in authorized `app_reachable` repositories.
2. **Two-hop rule-and-enforcer pairing (library record, 3).** Identifies governing rule files present in each authorized target repository (`AGENTS.md`, `CONTRIBUTING.md` when present such as in `weforge-commons`, `docs/site.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`, `craft/AGENTS.md`, `skills/*/SKILL.md`, `docs/adr/*.md`, `site/glossary.toml`) and mechanically pairs them with the code and tests that read or enforce them in two deterministic hops:
   - **Hop 1 (direct path reference):** scans tracked source and test files (`src/`, `tools/`, `tests/`) for literal string or comment references to each rule file's path (verified in `escapewheel.org`: `tools/site/src/source.rs:1426` and `tools/site/src/check.rs:241,1761` name `site/glossary.toml`; `tools/site/src/check.rs:320` defines `pub const REFERENCE: &str = "craft/voice/voice.md"`; `tools/site/src/voice.rs:3` names `craft/voice/voice.md` in its module doc comment; in `weforge-method`, `tests/liaison.rs` reads `agents/liaison/prompt.template.md`).
   - **Hop 2 (module and symbol companion):** for each Hop 1 file and rule-file stem (`glossary`, `voice`, etc.), attaches sibling modules in the same crate/directory whose module name matches the rule stem or that are directly imported/called by the Hop 1 reader/checker (for example, `tools/site/src/glossary.rs` does not hold the literal string `"site/glossary.toml"`, so Hop 2 pairs it with `site/glossary.toml` because `source.rs` and `check.rs` import and call `glossary` to validate and seal glossary terms).
   Whenever a rule document is selected, its Hop 1 and Hop 2 enforcing companions are attached automatically as mandatory companions.
3. **Mechanical cross-repository incoming-dependency search (`packet deps`) (library record, 3).** For every `--rename` and `--symbol` argument (and for path, field, TOML table, or URL patterns extracted from the question brief), searches tracked files using `git grep` or Rust `regex`:
   - Across **every public repository** configured in `packets.toml` (and across allow-listed paths of any `--allow-private` repository), recording exact repository, path, and grouped component hits into `scan.json`.
   - **Locally across out-of-reach repositories marked `local_dep_scan = true`** (and across non-allow-listed paths of `app_reachable` repositories when `local_dep_scan = true`, such as `weforge-infra` or `sigil-workings`'s `AGENTS.md` and plugin sources). When local scanning finds incoming references outside the packet's reach, **zero paths, zero file names, zero matched lines, and zero contents enter `scan.json`, `selection.json`, the manifest, or the packet**. `scan.json` records only a boolean flag (`out_of_reach_readers_detected: true`), which causes Stage 3 to emit a pathless, contentless notice in the packet's Scope Boundary Note so the designer knows readers exist outside its reach, marks that boundary `[unverified]`, and leaves the cross-family review against the live repositories to cover them.
4. **Repository-declared reading-list pointers (one list, read where it lives).** Keeps **no copy** of any repository's reading list in `weforge-method` (`skills/packet/matrix.toml` names no repository and no file list) and **no second copy** in `packets.toml` or anywhere else. Instead, `packets.toml` may list entry-point document pointers under `[repos.<name>.reading_lists]` (for `escapewheel.org`'s `formulation` kind, pointing to the live craft prose documents: `craft/docs/workflows.md`, `craft/skills/circle-opening/SKILL.md`, `craft/skills/archetypal-invocation/SKILL.md`, and `craft/skills/archetypal-invocation/references/placement.md`). Stage 1 attaches those entry-point documents directly to `scan.json` so Stage 2's selector reads the single authoritative reading list where it lives.
   - **Why prose read by the selector rather than replacing the craft's prose with a machine-readable file in `escapewheel.org`:** In `escapewheel.org/craft/`, the formulation's reading instructions live across four craft documents serving multiple circle acts (formulation, build, renderers, interview, reading) and written in positive craft prose under the operator's standing decision of 2026-12-08 ("how the Escape Wheel's craft instructions are worded"). Adding a machine-readable file beside the prose would create a forbidden second copy; replacing the prose across four active circle skills would widen this change into `escapewheel.org` and risk regressing daily circles. Letting the selector read the live prose where it lives (against the live public inventory and allow-listed private inventory, with Stage 3 expanding any returned globs mechanically against `HEAD`) preserves strictly one list in one home (`escapewheel.org/craft/`), picks up every future craft edit automatically (including the tag index `site/tags.toml`, all published entries and their `crafting.md` Morphology, the destination graph, `research/`, and unpublished workings' permitted draft files, and the >30-entries rule in `archetypal-invocation/SKILL.md:111-113`), and keeps `packet-builder` in one repository. If live miss logs later show the selector misreading the prose repeatedly, a follow-up change in `escapewheel.org` can replace the prose list there with one machine-readable file read by both the circle and `weforge-packet`.
5. **Decision history (ADRs, beads, and whole standing-decisions record).**
   - Indexes every ADR in authorized target repositories and `weforge-commons` (`docs/adr/`, parsing number, title, status, and `Amends`/`Supersedes` references).
   - Reads the city's planning store and target rig store directly via `bd` (`src/rigs.rs::bd_direct`, avoiding `gc bd`'s pack-check overhead per `docs/delivery.md:615-622`):
     - the change's epic and children if `--slug` exists;
     - open/recent sibling epics in the target rig (surfacing colliding in-flight changes);
     - **the standing-decisions bead (`label = standing-decision`) carried whole**, with store IDs redacted (replacing `<prefix>-<id>` tokens such as city/rig/liaison bead IDs with `[store-id]` and stripping raw bead-ID headers), preserving every comment's date, author, kind, additions, corrections, withdrawals, text, and reasons. Carrying the record whole (~1,700 lines, small against Neon's ~1M-token window) prevents dropping decisions that add to an earlier comment of the same kind (such as 2026-12-10 adding to 2026-12-09), losing withdrawals, or dropping decisions that carry no `kind:` header line (such as "which version of a model" and the `capacity.toml` decision).
   - For `rename-or-cutover` or ADR-amending questions, also collects a bounded `git log --oneline` summary of the relevant paths so the designer derives chronology from real commits rather than inventing history.

##### Stage 2: Vocabulary expansion and selection judgment (Selector model)

A single read-only print-mode invocation of the middleweight model resolved from `<city>/capacity.toml` (outside the liaison's session context; skipped when `--no-model` is passed for deterministic mechanical tests).

**Confined workspace staging (enforcing read boundaries on the selector):**
Before starting the selector, `weforge-packet` builds a temporary workspace directory containing:
- `scan.json` (which holds zero paths or content from non-allow-listed private files);
- the authorized public repositories (passed via `--add-dir` on `claude --restricted` or staged read-only);
- **only** the files from `--allow-private` repositories that pass `[privacy.app_reachable.<repo>]`'s path allow-list (and active-working rules), **copied** (never symlinked into the real private checkout) into `<staged>/<repo>/<path>`.

The selector is never pointed at the live checkout of a private repository, and on `claude` runs with `--restricted --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep"` so file tools are confined to the staged workspace and public `--add-dir` directories and shell execution is disabled. Because the selector cannot open non-allow-listed files, `circle-opening`'s read boundary (`craft/skills/circle-opening/SKILL.md:29-31`, keeping reads of other workings' `formulation-insights.md`, `crafting-notes.md`, `song-notes.md`, `placement-notes.md`, `notes/`, `interviews/`, and `private-field-notes.md` out of reach) is enforced on **reads** as well as assembly. (For `codex`, whose `-s read-only` sandbox restricts writes rather than arbitrary host reads, packets carrying `--allow-private` require either a read-confined harness such as `claude --restricted` or OS-level read confinement verified in the plan `[unverified]`.)

The selector receives:
- the question brief and any supplied operator decisions;
- `skills/packet/selection-rules.md` and the active row of `skills/packet/matrix.toml`;
- `scan.json` and the staged workspace.

The selector enforces four rules (library records 1 and 3):

1. **Keep every direct hit.** Never drop a file named by the question, a reading-list document or file it resolves, a matched rule or its Hop 1 / Hop 2 enforcing code, or a mechanical incoming-dependency hit.
2. **Read repository reading lists where they live and widen from the repositories' own vocabulary, never by guessing (library record, 1).** When reading-list entry points are present (such as `escapewheel.org/craft/`'s workflow, skills, and placement reference for `formulation`), read them whole and resolve every source they name against the staged inventory (including rendered-page sources such as the index, method, glossary, and tag index `site/tags.toml`, every published entry and its `crafting.md` Morphology, the destination graph, `research/`, and unpublished workings' permitted files). Read relevant `AGENTS.md`, ADRs, glossary, and target source files to discover related concepts, synonyms, data structures, and indirect references in configuration, templates, or prose that literal grep could not see (library record, 3). Follow every ADR `Amends`/`Supersedes` chain so superseded history is read directly from the source record, preventing false history.
3. **Order by relatedness rather than cut (library record, 1).** Assign every selected item a slice (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`), a one-sentence reason why this question needs it (for public items; Stage 3 replaces private-item reasons with deterministic templates), and an integer priority rank (`1` mandatory core through `4` widened context). Include whole files by default (since Gemini 4 Neon's ~1M-token window is not the limit and partial excerpts invite unverified assumptions); use line ranges only for generated or massive files where a whole file adds pure noise, and record that choice in the manifest.
4. **Emit `selection.json` (plus optional `extra_dep_patterns`).** Return only a validated JSON selection plan (paths or globs, slices, ranks, reasons, and optional `extra_dep_patterns` for any newly discovered tokens needing mechanical cross-repository dependency search); never transcribe repository contents into the selection plan.

**Post-selector mechanical dependency pass:** If `selection.json` lists any `extra_dep_patterns`, `packet build` runs `packet deps` mechanically in Rust on those patterns before Stage 3, appending authorized public hits to the plan (slice `outside-readers`, rank `1`) and setting the pathless `out_of_reach_readers_detected` flag if any hit falls outside reach.

##### Stage 3: Mechanical assembly, privacy gate, and manifest (`packet assemble`)

`weforge-packet` takes `selection.json` (or `scan.json` directly under `--no-model`) and builds the packet without any model involvement:

1. **Default-deny privacy gate and allow-list check (hard fail, exit 3).** Before reading any file's bytes, expands any globs in `selection.json` against live tracked files and validates every resolved `(repo, path)`:
   - **Default deny:** Every repository (rigs included) is refused unless either (a) marked `public = true` in `packets.toml`, OR (b) listed under `[privacy.app_reachable.<repo>]` in `packets.toml` AND explicitly passed via `--allow-private <repo>` on this invocation.
   - **Per-repository path allow-list:** For any `app_reachable` repository, every path MUST match `[privacy.app_reachable.<repo>].allow` (plus stage/active-working checks for `circle-opening` rules, e.g., `workings/*/entry/{function,synthesis,formulation}.md` and `entry/placement.toml` only when `working.toml`'s `stage != "published"`, `workings/*/intent.md` only when `entry/` is absent or when matching `--active-working`, and `workings/<active>/placement-notes.md` only when matching `--active-working`). Anything not matched by the allow-list (including `sigil-workings/AGENTS.md`, `sigil-workings/.agents/plugins/keeper/`, and other workings' private notes) is refused with exit `3`.
   - **Unconditional deny guards:** Even if misconfigured, every path is checked against unconditional deny patterns: the liaison's notebook (`WEFORGE_LIAISON_NOTEBOOK` and default state path), `[privacy].never_include` paths (the operator's reference libraries), and built-in secret/key/credential patterns (`/run/secrets`, `.env`, `*.key`, `antigravity-oauth-token`).
   - **Templated reasons on private items:** For every item from an `app_reachable` (non-public) repository, `assemble` discards any free-text selector reason and substitutes a deterministic template built solely from `(slice, file_kind)` (for example, `reading-list: unpublished working metadata`, `reading-list: unpublished working placement`, `reading-list: research file`), so private prose can never leak into the manifest table.
   - **Store-ID redaction check:** Verifies that rendered beads and standing-decisions text carries zero raw store IDs before writing the packet.
2. **Live read and commit verification (`Nothing checks itself`).** Reads every selected file directly from disk at the verified repository checkout, checks `git rev-parse HEAD` and `git status --porcelain -- <path>`, refuses any nonexistent path (preventing hallucinated file paths from entering a packet), and marks any file with uncommitted edits explicitly as `[dirty working tree]` in the manifest (or refuses with exit `3` when `--strict-clean` is set).
3. **Method text inclusion (no method text in the pack).**
   - For design-derivation kinds (`design-change`, `schema-and-rules`, `rename-or-cutover`), `assemble` reads the derivation method's text solely from `packets.toml`'s `derivation_method_file` (pinned to its repository's live git commit in the manifest). If `derivation_method_file` is unset or does not exist at its repository's `HEAD`, `packet build` and `packet assemble` **refuse with exit `3`** and state that `derivation-method`'s file must be configured before cutting a design packet. No copy or interim text of the derivation method ships in `weforge-method`.
   - For `formulation`, `assemble` omits `derivation_method_file` because `escapewheel.org/craft/`'s formulation skills supply the method.
4. **Plain-text rendering and manifest.** Writes two files:
   - `<out>/<packet-id>-packet.md`: UTF-8 plain text structured in fixed order:
     1. **Packet Header** (packet ID, UTC timestamp, kind, `pack_commit`, `binary_commit`, repositories with full commit SHAs, total files/bytes/estimated tokens, provider, requested and verified selector model).
     2. **Question and Operator Decisions** (the exact brief and decisions supplied, clearly demarcated from repository files).
     3. **Method** (`derivation_method_file` text with its repository and commit SHA, for design-derivation kinds).
     4. **Manifest** (Markdown table: `# | Repo | Path | Commit | Slice | Est. tokens | Why it is here`, with templated reasons on private items).
     5. **Standing Decisions and Beads Context** (the standing-decisions record carried whole with store IDs redacted, plus relevant epic/sibling context by slug with store IDs redacted).
     6. **Repository Files**, grouped in slice order (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`) and sorted by rank within each slice, each wrapped in unambiguous delimiters:
        ```text
        === FILE: <repo>:<path> @ <short-sha> [<slice>] ===
        <verbatim file contents>
        === END FILE: <repo>:<path> ===
        ```
     7. **Scope Boundary Note**: lists every public repository included, every out-of-reach repository excluded (by general boundary note without leaking private paths), states plainly when local `scan:deps` detected incoming readers outside the packet's reach (`Incoming readers of the changed names exist in repositories or paths outside this packet's reach; paths and contents are withheld, and the cross-family review against the live repositories covers them`), and reminds the designer to mark any claim outside the manifest `[unverified]` and to list any material requested mid-session.
   - `<state-dir>/manifests/<packet-id>.json`: machine-readable manifest (schema version, packet metadata including `pack_commit` and `binary_commit`, `out_of_reach_readers_detected`, full file list with SHA-256, bytes, estimated tokens, slice, rank, and reason).
   - If `--max-file-bytes` is exceeded (in case the Gemini app imposes a per-file upload limit `[unverified]`), splits cleanly at file boundaries into `-part1.md`, `-part2.md`, ..., repeating the manifest in Part 1 and noting part boundaries.
   - Appends one summary record to `<state-dir>/packets.jsonl` under `<state-dir>/packets.jsonl.lock`.

#### Question-kind against selection-steps matrix (`skills/packet/matrix.toml`)

Following library record 6, a small repository-agnostic TOML matrix in `skills/packet/matrix.toml` maps question kinds to required builder steps, revised as miss records accumulate. It names **no** repository (public or private) and holds **no** file list:

| Question kind | Inventory & commits | Repo reading-list pointers | Two-hop rules + enforcers | Mechanical incoming deps | ADRs & git history | Whole standing decisions & beads | Vocabulary expansion | Private allow-list context |
| --- | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| `design-change` | Required | If configured | Required | If renaming or moving | Required (target + commons) | Required | Required | Refused unless `--allow-private` |
| `schema-and-rules` | Required | If configured | Required | If altering existing fields | Required | Required | Required | Refused unless `--allow-private` |
| `rename-or-cutover` | Required (all public repos) | If configured | Required | **Mandatory across all public + `local_dep_scan` repos** | Required (full `Amends`/`Supersedes` chain + commit chronology) | Required (with colliding sibling epics) | Required (strings, configs, prose refs) | Refused unless `--allow-private` |
| `formulation` | Required | **Mandatory** (selector reads repo's live reading list) | Required | Off | Relevant target ADRs | Required | Required | Authorized only via `--allow-private` allow-list |

#### City configuration (`<city>/packets.toml`)

Tracked in the city repository (like `capacity.toml`), never in `weforge-method`. Holds **paths, reading-list pointers, and privacy rules only**; holds **zero** model, provider, or effort settings (those live exclusively in `<city>/capacity.toml`):

```toml
# State directory for packets.jsonl, misses.jsonl, and manifests/ (outside git and scratch).
dir = "/path/to/city/.gc/weforge-packet"
# Output directory for assembled plain-text packets delivered to the operator.
out_dir = "/path/to/city/.gc/weforge-packet/packets"
# Selector subprocess timeout (seconds); model and provider come from capacity.toml alone.
selector_timeout_seconds = 300

# Canonical file delivered by derivation-method. Required for design kinds;
# unset or missing -> design kinds refuse with exit 3.
derivation_method_file = "/path/to/repo/path/to/derivation-method.md"

# Default-deny: EVERY repository (city rigs included) is denied unless marked
# public = true here, or listed under [privacy.app_reachable.<repo>] with an allow-list.
[repos.weforge-method]
path = "/path/to/src/weforge-method"
public = true

[repos.weforge-commons]
path = "/path/to/src/weforge-commons"
public = true

[repos.escapewheel.org]
path = "/path/to/src/escapewheel.org-fresh-root"
public = true

# Reading-list entry points only (no copy of the reading list):
[repos."escapewheel.org".reading_lists]
formulation = [
  "craft/docs/workflows.md",
  "craft/skills/circle-opening/SKILL.md",
  "craft/skills/archetypal-invocation/SKILL.md",
  "craft/skills/archetypal-invocation/references/placement.md",
]

[repos.pentaxis93-nix-config]
path = "/path/to/src/pentaxis93-nix-config"
public = true

# Private rig: never embedded in a packet; local_dep_scan lets scan:deps detect
# incoming readers locally and emit only a pathless, contentless boundary notice.
[repos.weforge-infra]
path = "/path/to/src/weforge-infra"
public = false
local_dep_scan = true

# Private repository partially in the Gemini app's reach: explicit path allow-list ONLY.
# Non-allow-listed paths (such as AGENTS.md, plugin sources, and other workings' private notes)
# stay out of packets and out of the selector's staged workspace; local_dep_scan lets
# rename-or-cutover scans report only that out-of-reach readers exist.
[privacy.app_reachable.sigil-workings]
path = "/path/to/src/sigil-workings"
local_dep_scan = true
stage_boundary = "circle-opening"
allow = [
  "research/**",
  "workings/*/working.toml",
  "workings/*/entry/function.md",
  "workings/*/entry/synthesis.md",
  "workings/*/entry/formulation.md",
  "workings/*/entry/placement.toml",
  "workings/*/intent.md",
  "workings/*/placement-notes.md",
]
# stage_boundary = "circle-opening" further restricts the last three patterns:
# - entry/*.{md,toml}: only when that working's working.toml has stage != "published"
# - intent.md: only when that working is unpublished with no entry/ yet, or matches --active-working
# - placement-notes.md: only when that working matches --active-working

# Unconditionally blocked paths (in addition to built-in secret and notebook guards).
[privacy]
never_include = [
  "/path/to/src/pentaxis93-library",
  "/path/to/src/pentaxis93-library-originals",
  "/path/to/src/pentaxis93-marketing-library",
]
```

#### The pack skill and liaison prompt

- **`skills/packet/SKILL.md`** (`weforge-method.packet`): instructs the liaison on when to cut a packet (design derivations and morning formulations going to the external app; never for Babbie pinch-route hands that read live repos directly), how to invoke `gc weforge-method packet build` outside its context, how to pass `--allow-private` only for authorized formulation repositories (and never for public design packets), how to run `packet audit`, record mid-session asks reported by the spec or the operator, log misses with `packet miss add`, file quick-fixes for recall misses, and close misses only through checked `packet miss close`.
- **`agents/liaison/prompt.template.md`**: adds one provider-agnostic bullet to `## What you do` naming `weforge-method.packet` ("You cut a design packet outside your own context, with `weforge-method.packet`, when a design session runs outside the city's host, and record any misses its review finds"). Naming no provider, model, host, or path preserves `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path` and renders the operator's decision of 2026-12-18T13:11Z without adding a new rule (under the standing decision "what the liaison renders as envoy", 2026-11-20).

#### Retiring the liaison's hand-kept morning formulation recipe

No session other than the liaison may read the liaison's private notebook (ADR 0032). The hand-kept recipe therefore retires through the liaison's own ladder (`skills/notebook/SKILL.md`, "The ladder"):

1. After `packet-builder` is merged, installed, and pinned, the liaison runs its first morning formulation through `gc weforge-method packet build --kind formulation --repo escapewheel.org --allow-private sigil-workings ...` (this does not wait on `derivation-method`).
2. In that turn, the liaison compares the generated `manifest.json` against the items its own private notebook recipe calls for.
3. For every item the recipe included that the builder missed (if any), the liaison records a recall miss with `--source recipe-diff` (describing only the *kind* of file or public craft path, never quoting private notebook prose) and files a quick-fix in `weforge-method` (or `escapewheel.org/craft/` if the craft's reading list itself lacked it).
4. Once one live morning formulation runs through `packet build` with zero `recipe-diff` misses, the liaison removes the formulation-recipe note from its notebook and removes its line from `index.md` in a normal notebook commit (`repair` or `consolidation`), and tells the operator in one line that the recipe is retired.

### 3. How misses are counted and kept

#### Storage

Kept in `<city>/.gc/weforge-packet/` (configurable via `dir` in `packets.toml`), outside git, outside the public planning stores, and outside `/var/mnt/scratch/` so `weforge-close sweep` (ADR 0039) never deletes it when a change closes:

- **`packets.jsonl`**: append-only log of every packet cut (ID, UTC timestamp, slug, kind, `pack_commit`, `binary_commit`, repos and commit SHAs, private repo names if any, `out_of_reach_readers_detected`, file count, byte count, estimated tokens, provider, requested and verified selector model, manifest path, status).
- **`manifests/<packet-id>.json`**: exact manifest of every cut packet (`pack_commit`, `binary_commit`, `out_of_reach_readers_detected`, files, commits, digests, slices, ranks, reasons, estimated tokens), retained for post-review precision auditing and checked miss-closure reruns.
- **`misses.jsonl`**: append-only log of miss events and checked closure events (matching `weforge-policy`'s `moves.jsonl` pattern, never rewritten in place).
- **`packets/<packet-id>-packet.md`**: assembled packet files delivered to the operator (prunable after audit without losing `packets.jsonl`, `manifests/`, or `misses.jsonl`).

All appends take a `<name>.lock` file (`packets.jsonl.lock`, `misses.jsonl.lock` inside `<city>/.gc/weforge-packet/`, matching `src/capacity/routes.rs:800` and `src/policy/record.rs:125,318`) so concurrent runs cannot interleave lines.

#### Separation of recall misses and precision waste (library record, 2)

Recall misses and precision waste have different causes and remedies and are never combined into a single score:

1. **Recall misses (`kind = "recall"`):** material the packet omitted that the design or formulation needed.
   - `source = "designer-unverified"`: a claim the designer marked `[unverified]` in the spec, or an artifact the designer had to ask for mid-session. **Who records mid-session asks:** for design sessions, the packet's Scope Boundary Note and `derivation-method` ask the designer to record any mid-session asks in the spec beside `[unverified]` markers (extracted by `packet audit`); when the spec omits them or for morning formulations (which write no spec), **the operator tells the liaison in one line** what the app's designer asked for mid-session when returning the spec or closing the circle, and the liaison logs each ask via `packet miss add --source designer-unverified`.
   - `source = "review-missing"`: a rule, enforcing file, outside reader, or historical fact that the cross-family review against the live repository caught as missing or contradicted.
   - `source = "recipe-diff"`: an item the retiring formulation recipe carried that the builder omitted.
2. **Precision waste (`kind = "precision"`):** material the packet carried that went unused in the resulting design or formulation (`source = "unused"`). Tracked per packet as a ratio and per-slice count so noisy globs or weak ranking are visible, while keeping completeness ahead of smallness.

#### Material slicing and multi-cause tracing (library records 2 and 4)

Every miss record carries:
- `miss_id` (`miss-<YYYYMMDD>-<nnn>`) and `packet_id`;
- `material_kind`: one of `rules`, `enforcing-code`, `outside-readers`, `decision-history`, `domain-concept`, `reading-list`, `live-state`;
- `item`: repository and path (or neutral file-kind description when referring to a private working file, or `out-of-reach-reader` for a missing boundary notice);
- `causes`: one or more contributing builder steps (`scan:inventory`, `scan:rule-enforcer`, `scan:deps`, `scan:beads`, `scan:reading-list`, `select:vocabulary`, `select:judgment`, `select:matrix`, `assemble:privacy`, `caller:brief`) so a multi-cause miss records every step that failed (library record, 4);
- `state`: `open` | `fixed` | `wontfix`, with verified `fix_commit` and either `verified_rerun` or `verified_test` required for `fixed`.

#### The improvement loop and checked closure (library records 2, 4, and 5)

```mermaid
flowchart LR
    C["Cut packet (packet build)"] --> D["Design / formulation in app + cross-family review"]
    D --> A["Audit (packet audit --spec + operator mid-session asks + review triage)"]
    A --> M["Record recall misses & precision waste (packet miss add)"]
    M --> F["Fix builder rules, matrix, or Rust scanner (quick-fix)"]
    F --> R["Rerun missed question on fix commit OR add passing regression test"]
    R --> X["Checked close (packet miss close verifies manifest/commit or test)"]
```

1. **Extract candidates mechanically (`packet audit <packet-id> --spec <file>`).** Parses `<file>` for every `[unverified]` marker and any mid-session asks note (printing each as a candidate `designer-unverified` recall miss) and cross-checks `<file>` against `<packet-id>`'s `manifest.json` to list manifest paths cited vs. uncited in the spec text. Because path citation is a conservative proxy (a background file may inform a design without being cited by path), the liaison reviews the uncited list before recording precision waste and never treats uncited count as grounds to drop rules or enforcers.
2. **Record confirmed misses (`packet miss add`).** After the cross-family review returns and is triaged (and after any one-line mid-session ask report from the operator), the liaison records every recall miss and the precision-waste summary.
3. **Prioritize recurring causes (`packet stats`).** `packet stats` prints per-packet recall-miss counts and precision-waste ratios, sliced by `material_kind` and ranked by recurring `causes`, plus the list of open misses. Causes that recur across packets are fixed first (library record, 4).
4. **Checked closure (`Nothing checks itself`; library records 2 and 5).** Each open recall miss is filed with the Mayor as a quick-fix under the standing decision of 2026-11-16 (for skill/rule/matrix texts) or a normal fix task (for Rust changes). A fix is treated as a hypothesis until verified; `packet miss close <miss-id> --disposition fixed --fix-commit <sha>` **refuses with exit `3`** unless one of two mechanical checks succeeds:
   - **`--verified-rerun <packet-id>`:** `weforge-packet` loads `<state-dir>/manifests/<packet-id>.json` and checks BOTH that (a) the manifest now contains the miss's recorded `item` (or `out_of_reach_readers_detected = true` for a boundary-notice miss), AND (b) `<fix-commit>` is an ancestor of the rerun's recorded `pack_commit` (for pack-text fixes) and `binary_commit` (for `src/` fixes), proving the rerun actually ran with the fix installed and pinned.
   - **`--verified-test <test-name>`:** `weforge-packet` executes the named test (`cargo test --test packet -- --exact <test-name>` or the configured test binary), verifying that at least one test ran and passed (`0` failures).
   A correction that closes most of a class of miss is kept even when not total (library record, 5).

### 4. Its model

#### Single model authority: `capacity.toml` alone

By the standing decision of 2026-12-13 (`capacity.toml` is the one place that sets which model every kind of work runs on, with **no override outside it**), `weforge-method` ADR 0007 (amended by ADR 0022: methodology text names tiers, never models), ADR 0001, and `tests/liaison.rs`, neither `weforge-method` nor `<city>/packets.toml` names a model, effort, or model override.

Packet selection maps to `weforge-policy`'s existing **`research`** kind (`src/policy/defaults.toml`: `tier = "middleweight"`, "Surveys and searches fan out; breadth matters more than depth"), reusing the fixed 9-kind vocabulary in `src/policy/mod.rs` rather than adding a tenth kind.

**Resolution in `weforge-packet` (strictly from `<city>/capacity.toml`):**
1. **When `<city>/capacity.toml` is in `Policy` shape (`[policy]` present):** resolve `(provider, model, effort)` directly through `src/policy/resolve.rs::resolve(table, city, "research", provider_arg, None)` (which honors any `kind = "research"` provider tie or defaults to `city.toml`'s `[workspace] provider`, and honors any active tier move).
2. **While `<city>/capacity.toml` is in today's `Groups` shape** (verified at `~/cities/weforge/capacity.toml`): read `[classes.middleweight]` directly through `src/capacity/table.rs` for the resolved provider (`--provider <name>` if passed, otherwise `city.toml`'s `[workspace] provider`, which is `claude` on Babbie). On Babbie today, `[classes.middleweight]` declares `claude = { id = "claude-sonnet-5-5", name = "Sonnet" }` and `codex = { id = "gpt-6.1-terra", name = "Terra" }`. If `capacity.toml` carries an `effort` field on that class entry (`ModelName.effort` in `src/capacity/table.rs:34-35`), pass it; otherwise pass no effort override.
3. **Refusal:** If `<city>/capacity.toml` cannot be read or declares no model at `middleweight` for the resolved provider, refuse to run (exit `2` for unreadable table, exit `1` for unresolved provider/tier); never fall back to a harness's saved host default.

**Why no Antigravity route or `3p` meter reader here:**
Making Antigravity a provider in `capacity.toml` and `weforge-policy` is the work of two changes already in flight (`harness-adapter` and `model-policy`, currently in build). Adding an Antigravity route or a `3p` quota reader here would collide with those two changes on the same table and program. One middleweight call per packet on a provider `capacity.toml` already declares today (`claude` or `codex`) is small and already metered by `capacity.toml`'s existing readers (`claude-oauth-usage` and `codex-session-files`), keeping selector spend visible on the capacity card and steerable by the Mayor. When `harness-adapter` and `model-policy` add Antigravity as a provider in `capacity.toml` and `weforge-policy`, `weforge-packet` follows `capacity.toml` automatically with zero changes here.

#### Harness invocation and verification (`weforge-method.harnesses`)

Every selector run follows `skills/harnesses/SKILL.md` and `skills/harnesses/codex.md`:
- Always binds stdin to `/dev/null` and bounds execution with `selector_timeout_seconds`.
- Never edits `~/.claude/settings.json` or `~/.codex/config.toml`.
- Runs inside the confined temporary workspace staged for that cut.
- **For `claude`:** invokes `claude --print --restricted --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep" --no-session-persistence --output-format json --model <id>` (adding `--effort <effort>` when `capacity.toml` supplies one, `--add-dir <public-repo>` for each authorized public repository, and `CLAUDE_CODE_DISABLE_FAST_MODE=1` / `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` when `capacity.toml` is in `Policy` shape matching `src/policy/run.rs:132-137`). Verifies `selector_model_actual` from the JSON output's model field `[unverified]`.
- **For `codex`:** invokes `codex exec -s read-only --ephemeral --skip-git-repo-check -C <staged-workspace> -m <id>` (adding `-c model_reasoning_effort=<effort>` when supplied) `</dev/null`. Verifies `selector_model_actual` from `codex exec`'s stderr header (`skills/harnesses/codex.md:30-34`). Note: for packets passing `--allow-private`, `codex` requires OS-level read confinement verified in the plan `[unverified]` or routing to a read-confined harness (`claude --restricted`).
- **Model readback (`Nothing checks itself`).** Records both `selector_model_requested` and `selector_model_actual` (plus provider) in the manifest and `packets.jsonl`. If the actual model differs from the requested model, `packet build` emits an explicit warning (or exits `1` under `--strict-model`) and logs the discrepancy.

## Test cases

The three historical specimens of drift become the builder's acceptance tests.

Each specimen splits into two checked sets:
1. **Mechanical items (deterministic `--no-model` tests):** items `scan`, `deps`, rule-enforcer pairing, standing-decisions carrying, and privacy gating MUST find with zero LLM calls, tested both on synthetic fixtures in `nix flake check` and at historical pre-design commits.
2. **Judgment items (counted separately in live acceptance runs):** items that depend on Stage 2's vocabulary expansion, reading-list prose resolution, or indirect prose/config reasoning, counted apart from mechanical hits so LLM variance never masks a mechanical regression.

**Important provenance note (Finding 7):** The original hand-cut packets and their review records live in the liaison's private records, not in public git. Each "left out" list and exact pre-design commit below is therefore marked `[unverified]` against the hand-cut packet; **at planning time, the liaison supplies the hand-cut packets and what each design was found to lack from its records** so the plan locks the exact pre-design commits and exact missed-item assertions before building.

### Case 1: `destination-metadata-schema` (2026-12-15, `escapewheel.org`)

- **Question as put:** Design multi-resolution metadata in typed TOML for every addressable destination on `escapewheel.org` (workings, stations with pages, domains meaning the Hub and the four Quarters, and Philosophy essays), resolved through one typed projection carrying authoritative facts, computing relationships from them, and recording through the site's glossary which concepts each destination is about, ahead of the home page's card design.
- **Historical pre-design commit:** `escapewheel.org` at `4d7b1dff` (parent of `e8478c3b`, "Plan the destination metadata schema", 2026-12-15T14:39Z; exact hand-cut commit `[unverified]` until confirmed from the liaison's records).
- **Builder invocation:** `--kind schema-and-rules --repo escapewheel.org`.
- **What the builder's packet must carry that the hand-cut packet left out `[unverified]`** (items drawn from the liaison's handover; note that the two Philosophy lines moved out of blockquotes were recorded in the schema spec's own design notes at `e8478c3b`, lines 205-211, with no separate review file in git):
  - *Mechanical (`--no-model`):*
    1. `escapewheel.org:craft/voice/voice.md` and `craft/voice/voice-passages.md` (rules).
    2. `escapewheel.org:tools/site/src/check.rs` (Hop 1 enforcer: `pub const REFERENCE: &str = "craft/voice/voice.md"` at line 320, and `"site/glossary.toml"` at lines 241 and 1761) and `tools/site/src/voice.rs` (Hop 1 enforcer: doc-comment reference to `craft/voice/voice.md` at line 3, enforcing `Place::Elsewhere` vs `Place::Door` vs `Place::Witness`).
    3. `escapewheel.org:site/glossary.toml`, `tools/site/src/source.rs` (Hop 1 reader: `root.join("site/glossary.toml")` at line 1426, plus `#[serde(deny_unknown_fields)]`, `Essay::parent()`, `PartFacts::aspect()`, `Term::anchor()`), and `tools/site/src/glossary.rs` (Hop 2 module/symbol companion to `site/glossary.toml`: `LINEAGES`, `shaped()`, `seal()`).
    4. Whole standing-decisions record (store IDs redacted) and target/commons ADRs.
  - *Judgment (counted separately):*
    5. Related destination sources discovered from the question and vocabulary: `site/wheel/0-hub.toml`, `site/copy/philosophy.md`, and other domain/entry schema files relevant to the projection.
- **Builder steps proved:** `scan:rule-enforcer` (Hop 1 path references + Hop 2 module/symbol companion pairing `site/glossary.toml` with `glossary.rs`), `select:matrix` (`schema-and-rules`), and `select:vocabulary`.

### Case 2: `wheel-architecture` (2026-12-16, `escapewheel.org`, public design packet)

- **Question as put:** Separate `escapewheel.org`'s evolving Map (stations in mutable traversal order addressed by stable slugs with derived `№ n`) from its immutable chronological Thread (cast workings with permanent `#k` at `/entries/<face>/`), replace binary two-strand `[[set]]` passes with single-tradition `[[pass]]` passes across three tracks (Clearing, Charging, Third Force), publish `/wheel/thread/`, replace ADR 0014's 17:23Z limit (operator's word per correction and observation freeze, termed the per-entry gate in ADR 0036) with change-warranted editing, and migrate `sigil-workings` folders to unnumbered station-slug directories carrying `thread` in `working.toml`.
- **Historical pre-design commit:** `escapewheel.org` at `8442954b` (parent of `bb8f1529`, "File the Wheel Map and Thread design", 2026-12-16T18:00Z, or `e38e9563` at 2026-12-16T15:14Z; exact hand-cut commit `[unverified]` until confirmed from the liaison's records).
- **Builder invocation (public design packet, NO `--allow-private`):** `--kind rename-or-cutover --repo escapewheel.org --rename '[[set' --rename 'facts.number' --rename 'seq' --rename 'strand' --rename '/entries/' --rename '/wheel/stations/' --rename 'working.toml'`.
- **What the builder's packet must carry that the hand-cut packet left out `[unverified]`** (items drawn from the liaison's handover; `wheel-architecture`'s spec was committed once already amended at `bb8f1529` with no separate review file in git):
  - *Mechanical (`--no-model`):*
    1. **The intake tool:** `escapewheel.org:tools/take-entry.sh` (which enforces the `[0-9]+-...` numbered working-folder regex at line 9), `tools/test/test-take-entry.sh`, and `docs/new-entry.md`.
    2. **Song release and packages:** `escapewheel.org:tools/song-release/src/` (`feed.rs`, `site.rs`, `run.rs`, `working.rs`, `decide.rs`, `package.rs`, `ledger.rs`, `entry.rs` `[unverified]` exact internal lines) and `tools/take-release.sh`.
    3. **Other public consumers of numbered paths:** `escapewheel.org:tools/starter-kit/src/album.rs` and `escapewheel.org:tools/course/src/` (`author.rs`, `reader.rs`, etc. `[unverified]` exact internal lines), plus `escapewheel.org:craft/skills/` (`circle-opening`, `circle-closing`, `archetypal-invocation`, `archetypal-correspondences`, `pujie-sigils`, `suno-sigils`, and `craft/skills/archetypal-invocation/references/youtube-package.md`).
    4. **Out-of-reach private readers detected locally, withheld from the packet:** `sigil-workings`'s `AGENTS.md` and the keeper plugin's sources at `.agents/plugins/keeper/` (and `weforge-infra`) stay **out** of the public design packet (by the charge's condition that private material enters only where the operator has already put it in the app's reach). `scan:deps` detects incoming references locally under `local_dep_scan = true`, and the assembled packet's Scope Boundary Note states **only** that incoming readers exist outside the packet's reach (with zero private paths, zero file names, and zero contents), alerting the designer to mark that boundary `[unverified]` for the live cross-family review to cover.
    5. **Real decision history preventing a false ADR context:** `escapewheel.org:docs/adr/` records being superseded or amended in part (`0005`, `0008`, `0013`, `0014` with its actual 2026-12-02 17:23Z and 2026-12-05 decisions, `0017`, `0019`, `0027`, `0029`) plus real git chronology of entry publications.
    6. **Public packaging consumer notice:** `pentaxis93-nix-config` where `song-release` is packaged (verified in `escapewheel.org/docs/song-release.md:25-29` and `docs/superpowers/plans/2026-12-16-wheel-architecture.md:80`: `modules/song-release.nix` and `modules/song-release/package.nix`, exact file lines `[unverified]`).
  - *Judgment (counted separately):*
    7. Indirect prose, template, CSS, or configuration references to numbered station addresses or two-strand terminology not caught by literal token grep, plus `extra_dep_patterns` discovered during vocabulary expansion.
- **Builder steps proved:** `scan:deps` (mechanical cross-repository incoming dependencies + local-only out-of-reach reader notice, library record 3), `scan:beads` + ADR chain following, `assemble:privacy` (default deny keeping `sigil-workings` and `weforge-infra` out of a public design packet), and `select:vocabulary`.

### Case 3: Crafting circle morning formulation (2026-12-17, `escapewheel.org` + `sigil-workings`)

- **Question as put:** Cut the morning formulation packet for the Gemini app for the crafting circle's next casting on the Wheel, following `escapewheel.org/craft/`'s formulation procedure and the standing decisions on which casting comes next.
- **Historical pre-formulation commits:** `escapewheel.org` at `bba3cf5a` (2026-12-17T06:23Z, which published Camber as `entries/8-camber/`, or its parent `66322cb4` at 2026-12-17T00:11Z) and `sigil-workings` at `0dfae9d` (2026-12-17T07:38Z, prior to the 08:31Z formulation commit `f224276`, or `e2f654d` at 04:33Z; exact commit pair `[unverified]` until confirmed from the liaison's records).
- **Builder invocation:** `--kind formulation --repo escapewheel.org --allow-private sigil-workings`.
- **What the builder's packet must carry that the hand-cut packet left out `[unverified]`:**
  - *Mechanical (`--no-model`):*
    1. **Reading-list entry-point documents from `escapewheel.org/craft/`** attached via `packets.toml`: `craft/docs/workflows.md`, `craft/skills/circle-opening/SKILL.md`, `craft/skills/archetypal-invocation/SKILL.md`, and `craft/skills/archetypal-invocation/references/placement.md`.
    2. **Voice rules and whole standing-decisions record** (including the standing decisions on circle sequence, next casting, and casting rules, with store IDs redacted).
    3. **Privacy boundary enforcement on staged workspace and assembly:** only allow-listed files from `sigil-workings` enter the staged workspace (`research/**`, `workings/*/working.toml`, unpublished workings' permitted `entry/` files, and `intent.md` where permitted); other workings' private notes (`formulation-insights.md`, `crafting-notes.md`, `song-notes.md`, `placement-notes.md`, `notes/`, `interviews/`, `private-field-notes.md`), `sigil-workings/AGENTS.md`, and `.agents/plugins/keeper/` never enter the staged workspace or packet; private items carry templated slice-and-kind reasons only.
  - *Judgment (reading `escapewheel.org/craft/`'s live prose reading list, counted separately):*
    4. **The destination graph** named by `craft/docs/workflows.md` and `placement.md`: `escapewheel.org:entries/*/entry.toml`, `escapewheel.org:site/wheel/[0-9]*-*.toml`, `escapewheel.org:site/copy/philosophy.toml`, `escapewheel.org:site/glossary.toml`, and `sigil-workings:workings/*/entry/placement.toml`.
    5. **The Morphology of published entries** named by `archetypal-invocation/SKILL.md` (hidden from the rendered site by ADR 0031): every `escapewheel.org:entries/*/crafting.md`.
    6. **Camber and recent/unpublished workings:** Camber's `working.toml` was laid on 2026-12-14 (`64cac66`) and Camber was published in `escapewheel.org` at `bba3cf5a` on 2026-12-17T06:23Z (`entries/8-camber/`); its draft in `sigil-workings` was retired later that morning at 09:44Z (`f7b9b57`). At `bba3cf5a` + `0dfae9d`, the packet carries every published entry in `escapewheel.org:entries/*/` (including `entries/8-camber/` and its `crafting.md`) AND every working in `sigil-workings:workings/*/` whose `working.toml` stage is not `published` (permitted draft files only).
    7. **The rest of the craft's live formulation reading list:** `craft/skills/archetypal-correspondences/SKILL.md`, `craft/skills/archetypal-invocation/references/site_entry_standard.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`, the Wheel index/method/glossary/tag index sources (`site/copy/door.md`, `site/copy/method.md`, `site/wheel/*.md`, `site/glossary.toml`, `site/tags.toml`), and `sigil-workings/research/*`.
- **Builder steps proved:** `scan:reading-list` (attaching the single live list from `escapewheel.org/craft/` with no copy in the pack), `select:judgment` (resolving the craft's prose list), and `assemble:privacy` (confined staging, path allow-list, `circle-opening` stage boundary, and templated private reasons).

## Tests

Following the operator's standing decision of 2026-11-19, tests check machinery, invariants, privacy enforcement, manifest integrity, mechanical discovery, and pointers, and never freeze prose wording of `skills/packet/SKILL.md`, `selection-rules.md`, or `agents/liaison/prompt.template.md`.

1. **Deterministic unit and integration tests (`tests/packet.rs`, using synthetic temporary git repositories, `--no-model`, and `weforge-test-double`, all running inside `nix flake check`):**
   - **Scan, two-hop rule-enforcer pairing, and whole standing-decisions carrying:** verifies `packet scan` records exact `HEAD` SHAs, detects dirty files, pairs rule documents via both Hop 1 (literal path/comment reference) and Hop 2 (sibling module/symbol companion, mimicking `site/glossary.toml` -> `source.rs`/`check.rs` -> `glossary.rs`), follows ADR `Amends`/`Supersedes` chains, and carries the entire standing-decisions bead verbatim (including additive comments, withdrawals, and headerless decisions) with zero raw store IDs remaining.
   - **Mechanical incoming dependencies (`packet deps`) and local out-of-reach detection:** creates multi-repo fixtures mimicking an intake script, a sibling Rust crate, a public packaging repo, and a `local_dep_scan = true` private repo referencing renamed tokens; verifies `packet deps` returns every public incoming reader deterministically, emits zero paths or contents from the out-of-reach repo into `scan.json` or the packet, and sets `out_of_reach_readers_detected = true` with the pathless Scope Boundary Note.
   - **Default-deny privacy gate, allow-list, confined workspace staging, and templated reasons:** verifies `assemble` and `scan` exit `3` and write no packet when (a) any repo (including a city rig) is not marked `public = true` and not authorized via `[privacy.app_reachable]` + `--allow-private`, (b) a path in an `app_reachable` repo falls outside its `allow` list (such as `AGENTS.md`, a plugin source, or another working's private notes), (c) any path hits `never_include`, the liaison's notebook, or built-in secret patterns, or (d) rendered beads contain a raw store ID. Verifies the staged selector workspace contains copies of allow-listed private files only (never symlinks into the private checkout) and zero excluded files, and verifies private manifest entries carry deterministic slice-and-kind templated reasons rather than selector free text.
   - **No method text in pack (refusal when unset):** verifies `build` and `assemble` exit `3` for every design kind (`design-change`, `schema-and-rules`, `rename-or-cutover`) when `derivation_method_file` is unset or missing at `HEAD`, succeed for `formulation` without `derivation_method_file`, and embed a configured fixture `derivation_method_file` verbatim with its commit SHA for design kinds.
   - **Glob expansion and reading-list pointer attachment:** verifies `scan` attaches configured `reading_lists` entry points from `packets.toml`, and `assemble` expands globs returned in `selection.json` against live `HEAD` while filtering every expanded path through the privacy allow-list.
   - **Model resolution from `capacity.toml` and harness wrapper (with `weforge-test-double`):** verifies `weforge-packet` resolves `research` (`middleweight`) from `capacity.toml` in both `Policy` shape and legacy `Groups` shape, refuses any model override outside `capacity.toml`, passes stdin from `/dev/null`, passes `--restricted --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep"` on `claude`, reads back `selector_model_actual`, and flags/exits `1` on mismatch under `--strict-model`.
   - **Miss ledger, audit, checked closure, and stats:** verifies `packet audit` extracts `[unverified]` markers and mid-session asks and reports cited vs. uncited manifest paths without mixing recall and precision; verifies `packet miss add` records multi-cause steps and fixed `material_kind` values; verifies `packet miss close --disposition fixed` **refuses (exit `3`)** unless either (a) the named rerun's manifest contains the miss's item and the rerun's `pack_commit`/`binary_commit` includes `--fix-commit`, or (b) `--verified-test` runs and passes at least one matching test; verifies `packet stats` slices by `material_kind` and ranks recurring causes first.
2. **Pack, version, skill, and liaison tests (`tests/version.rs`, `tests/skills.rs`, `tests/liaison.rs`, `tests/pack.rs`, `tests/links.rs`):**
   - `tests/version.rs`: update `PROGRAMS` from `21` to `22` adding `weforge-packet`, verifying `weforge-packet --version` prints `weforge-packet <commit> <version>\n`.
   - `tests/pack.rs::the_documents_name_every_program_the_package_installs` passes with `weforge-packet` in `README.md`, `docs/delivery.md` (including its `command -v` line), and `Cargo.toml`.
   - `tests/skills.rs`: `every_skill_has_a_front_matter_naming_it` and `no_skill_names_the_plugin` pass with `skills/packet/SKILL.md`.
   - `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path` passes with the new pointer bullet in `agents/liaison/prompt.template.md`.
   - Command wrapper test verifying `commands/packet/run.sh` invokes `weforge-packet` with `WEFORGE_PACK_DIR` set and `commands/packet/help.md` documents every subcommand and exit code.
   - Full `nix flake check` (running `cargo test -- --include-ignored` with `bd` and Dolt on `PATH`, plus `python-bound` and `pins`).
3. **Historical acceptance suite (run on Babbie in Part 2 at the pre-design commits confirmed from the liaison's records):**
   - Runs `gc weforge-method packet build` (both `--no-model` for mechanical assertions and live for judgment assertions, counted apart) against temporary detached worktrees checked out at each specimen's pre-design commit (`4d7b1dff` for Case 1, `8442954b` / confirmed commit for Case 2, and `bba3cf5a` + `0dfae9d` / confirmed commits for Case 3), asserting every required mechanical item, counting judgment items separately, verifying `selector_model_actual` in `packets.jsonl`, and confirming zero private-path, private-prose, or store-ID leakage.

## The records

1. **One new ADR in `weforge-method/docs/adr/`** (next free number after `0045` and any in-flight `crossing-discipline`/`crossing-topology` ADRs `[unverified]`): Proposed, recording why packet cutting lives in `weforge-method` as a Rust program plus pack skill (`weforge-packet`, `weforge-method.packet`), the split between deterministic mechanics and `capacity.toml`-resolved middleweight judgment, default-deny path-allow-list privacy gating with confined selector staging and pathless out-of-reach reader notices, keeping reading lists and the derivation method in their single homes with zero copies in the pack, carrying the standing-decisions record whole with store IDs redacted, and checked miss closure. Records declined alternatives (`weforge-internal` as private home, cutting inside the liaison's Claude context, LLM-only selection without mechanical dependency search, interim method copy in the pack, model overrides in `packets.toml`, copying repository reading lists, parsing newest-per-kind standing decisions, mixing recall and precision counts). Names no model or version (ADR 0001).
2. **Pack documentation updates in `weforge-method`:**
   - `README.md`: add `weforge-packet` to the program list (twenty-two programs) and describe `gc weforge-method packet` and `weforge-method.packet`.
   - `docs/roadmap.md`: add packet cutting to `## Current capabilities`.
   - `docs/delivery.md`: update `"twenty-one"` (line 4) to `"twenty-two"`, add `weforge-packet` to the program list (lines 10-16), and add `weforge-packet` to the `command -v` verification line (verified enforced by `tests/pack.rs:226-258`).
   - `skills/README.md`: add `weforge-method.packet` to the skills table and install list.
3. **No changes to `weforge-commons` ADRs, `escapewheel.org`, or standing decisions.** This change works within existing `weforge-commons` ADRs (`0003`, `0014`, `0036`, `0037`, `0040`), leaves `escapewheel.org/craft/`'s prose reading list untouched as its single home, and changes no standing decision.

## The parts, in order

Because `derivation-method`'s build opens today (2026-12-18 at 16:00Z) and only a real dependency stops work (standing decision "what may stop work", 2026-11-28), Part 1 and the formulation half of Part 2 do not wait on `derivation-method`, while configuring `derivation_method_file` and cutting live design packets (Cases 1 and 2) depend on `derivation-method`'s merge as a real dependency. No Part 3 cleanup is needed because no interim method text is ever shipped.

1. **Part 1 (`weforge-method`): Rust tool, pack command, skill, selection rules, matrix, prompt pointer, tests, docs, and ADR.**
   - Sequence coordination: if `crossing-discipline` or `crossing-topology` is open on `agents/liaison/prompt.template.md`, rebase cleanly on its merge (the liaison prompt edit is one bullet in `## What you do`, disjoint from the crossing fragments). Note that editing `agents/liaison/prompt.template.md` touches `ROUTE_DIRS`, so this initial merge opens a `route-audit` task (`src/pin.rs:931-950`) as well as requiring a host deploy for `src/`.
   - Does **not** depend on `derivation-method`: unit and integration tests pass with synthetic `derivation_method_file` fixtures and verify exit `3` when unset.
   - Closes on `cargo test`, `nix flake check` (under `flock /var/mnt/scratch/heavy-run.lock`), and cross-family review of the patch.
2. **Part 2a (delivery, configuration, Case 3 acceptance, and formulation recipe retirement on Babbie: `pentaxis93-nix-config`, `weforge-infra`, `~/cities/weforge`):**
   - Does **not** depend on `derivation-method`.
   - Advance `pentaxis93-nix-config`'s `weforge-method` input and `weforge-infra`'s `pentaxis93-nix-config` input, and deploy per `docs/delivery.md` so `/run/current-system/sw/bin/weforge-packet` is installed on Babbie.
   - Confirm `gc weforge-method pin --check` reports `level:`, `weforge-packet --version` matches, and `gc weforge-method packet --help` prints `commands/packet/help.md`.
   - Add `~/cities/weforge/packets.toml` configuring state/output dirs, public/private repo classifications, `[repos."escapewheel.org".reading_lists]`, `local_dep_scan = true` on out-of-reach repos, and `[privacy.app_reachable.sigil-workings]` with its path allow-list (and zero model keys).
   - Run Case 3 historical acceptance at the pre-formulation commits confirmed from the liaison's records.
   - Liaison cuts its first live morning formulation via `gc weforge-method packet build --kind formulation`, compares against its private notebook recipe, logs and fixes any `recipe-diff` miss, and retires the notebook recipe under ADR 0032's ladder.
3. **Part 2b (design-kind activation and Cases 1-2 acceptance; depends on `derivation-method`'s merge):**
   - Once `derivation-method` merges at its home, set `derivation_method_file` in `~/cities/weforge/packets.toml` to that committed file.
   - Run Cases 1 and 2 historical acceptance at the pre-design commits confirmed from the liaison's records (counting mechanical `--no-model` hits and live judgment hits separately, verifying `selector_model_actual`, verifying zero private paths/contents in Case 2, and verifying the pathless out-of-reach reader notice).
   - Liaison cuts its first live design packet through `gc weforge-method packet build` outside its context.

## Completion

Done when:

1. `weforge-packet`, `commands/packet/`, `skills/packet/` (`SKILL.md`, `selection-rules.md`, `matrix.toml`), the liaison prompt pointer, `tests/version.rs` (`22` programs), documentation updates (`README.md`, `docs/roadmap.md`, `docs/delivery.md`, `skills/README.md`), tests, and the new ADR are merged to `weforge-method` `main` and pass `nix flake check`.
2. `weforge-packet` is installed on Babbie, `gc weforge-method pin --check` reports `level:`, and `~/cities/weforge/packets.toml` is configured (with `derivation_method_file` pointing to `derivation-method`'s merged file once `derivation-method` lands, and zero model overrides outside `capacity.toml`).
3. Historical acceptance runs on all three drift specimens at their confirmed pre-design commits pass every deterministic mechanical assertion and privacy check, record judgment counts separately, and verify `selector_model_actual` in `packets.jsonl`.
4. The liaison has cut a live morning formulation packet and a live design packet through `gc weforge-method packet build` outside its own context, recorded their manifests in `<city>/.gc/weforge-packet/packets.jsonl`, and retired its hand-kept morning formulation recipe from its notebook.
5. `packet audit`, `packet miss`, checked `packet miss close`, and `packet stats` are active in the liaison's post-review workflow so every subsequent packet's misses are counted, sliced, traced to builder fixes, and closed only on verified reruns or passing tests.

## The outside review

Reviewed on 2026-12-18 by a model of another family (Claude Opus 5.5 High, run through the Antigravity CLI, verified across all 34 steps of its transcript) against the live checkouts of `weforge-method`, `weforge-commons`, `escapewheel.org`, `sigil-craft`, `sigil-workings`, and `~/cities/weforge`, producing eighteen findings (3 blocking, 10 should-fix, 5 minor). The liaison triaged all eighteen findings as taken, with two changes (findings 2/12 and 8) and two additions (findings 3 and 7):

| # | Finding | Resolution in this revision |
| --- | --- | --- |
| 1 | Blocking: interim derivation-method file in the pack duplicates the method's single home | Removed `derivation-method-interim.md` completely; design kinds read `derivation_method_file` alone and exit `3` until configured; split Part 2 so Part 1 and Case 3 / formulation proceed immediately while Part 2b (Cases 1-2 and design kinds) depends on `derivation-method`'s merge. |
| 2 | Blocking: `packets.toml [selector]` overrides `capacity.toml`, breaking the single-place decision and promising an impossible hand-over | Removed all model/harness/fallback keys from `packets.toml`; resolve `research` (`middleweight`) solely from `capacity.toml` on a provider it declares today (`claude` or `codex`), adding no Antigravity route while `harness-adapter` and `model-policy` are in flight; restored "no override outside it" to Decision #6. |
| 3 | Blocking: privacy gate authorized `sigil-workings` whole, let selector read past `circle-opening`'s boundary, let free-text reasons leak, and left rig defaults undefined | Rebuilt gate as default-deny for every repo (rigs included) unless `public = true`; added per-repo path allow-lists (`sigil-workings` limited to permitted working files + `research/`, keeping `AGENTS.md` and plugins out of design packets); staged confined selector workspaces (`claude --restricted`, no shell); templated private reasons by slice and kind; added `local_dep_scan = true` so out-of-reach readers are seen locally and reported only as a pathless, contentless boundary notice. |
| 4 | Should-fix: Decision #1 attributed the liaison's handover charge and Import-code test to the operator's 13:11Z decision | Restricted Decision #1 strictly to "open this change" with its recorded reason; cited the charge, "What must be true", and the Import-code test separately as the liaison's handover of 13:13Z. |
| 5 | Should-fix: Decision #11 cited a 2026-12-03 standing decision withdrawn ten minutes later | Replaced the withdrawn citation with the library skill (`pentaxis93-library` `skills/library/SKILL.md`, "What may leave the library"). |
| 6 | Should-fix: specimen tests ran at today's post-design commits (`f19b708d` / live `HEAD`) and mixed mechanics with LLM judgment | Pinned specimen acceptance runs to pre-design commits (`4d7b1dff`, `8442954b`, and `bba3cf5a` + `0dfae9d`, to be confirmed from liaison records); split deterministic `--no-model` fixture tests from separately counted judgment items. |
| 7 | Should-fix: Camber's date was wrong, Case 1 credited a nonexistent review for the Philosophy lines, and "left out" lists were unverified against hand-cut packets | Corrected Camber (laid 2026-12-14, published 2026-12-17T06:23Z at `bba3cf5a`); corrected Case 1's history (Philosophy lines were in the spec at `e8478c3b`, no review file); marked each "left out" list `[unverified]` and noted the liaison supplies the hand-cut packets and gaps at planning time. |
| 8 | Should-fix: formulation reading list was copied into the pack, named a private repo, and already diverged from `escapewheel.org/craft/` | Removed every copy of the list from `weforge-method` and `packets.toml` (keeping only document entry-point pointers in `packets.toml`); chose selector reading of the live prose in `escapewheel.org/craft/` (with mechanical glob expansion) and explained why; dropped `formulation-insights.md` from reads and restored `site/tags.toml`. |
| 9 | Should-fix: newest-per-kind standing-decisions parsing drops additive decisions, withdrawals, and headerless decisions | Replaced parser with carrying the standing-decisions bead whole, with store IDs redacted. |
| 10 | Should-fix: `miss close` stored an unchecked string, and nobody was named to record mid-session asks | Made `miss close --disposition fixed` exit `3` unless verified against the rerun manifest + installed/pinned `--fix-commit` or a passing `--verified-test`; named the spec's mid-session asks list and a one-line operator report to the liaison as the record of mid-session asks. |
| 11 | Should-fix: "Answered from silence" omitted thirteen design choices and the CLI synopsis lacked three flags | Added all omitted choices (plus this revision's new choices) to `## Answered from silence` and added `--strict-clean`, `--strict-model`, `--symbol`, `--provider`, and `--active-working` to the CLI synopsis. |
| 12 | Should-fix: Antigravity `3p` spend was invisible to `weforge-capacity` | Dissolved by the triage change on finding 2: running on a provider `capacity.toml` declares today (`claude` or `codex`) is already metered by existing readers, with no `3p` reader added. |
| 13 | Should-fix: public spec named three private source files in `sigil-workings` | Removed the three file names everywhere; referred only to the public directory path `.agents/plugins/keeper/` and excluded those sources from design packets. |
| 14 | Minor: Decisions #2, #3, and #9 widened or dropped source clauses, and the 2026-11-20 envoy-rendering decision was missing | Restored Decision #2's pinch condition and dropped the brief's wording; moved ADR 0036's mirror note out of Decision #3; narrowed Decision #9 from "city machinery" to "a text of the city's"; added Decision #10 ("what the liaison renders as envoy", 2026-11-20). |
| 15 | Minor: path-only rule-enforcer pairing would miss `glossary.rs` and misstate where `site/glossary.toml` and `voice.md` are read | Upgraded `scan:rule-enforcer` to two-hop pairing (Hop 1 literal path/comment reference + Hop 2 sibling module/symbol companion) and corrected the `source.rs`, `check.rs`, `voice.rs`, and `glossary.rs` citations. |
| 16 | Minor: inexact ADR citations and glosses (ADR 0007, commons ADR 0014, unqualified ADR 0040, ADR 0014 vs 0036 "per-entry gate", "amended whole") | Quoted `weforge-method` ADR 0007 and `weforge-commons` ADR 0014 accurately; qualified `weforge-method` ADR 0040 vs `weforge-commons` ADR 0040; attributed "per-entry gate" to `escapewheel.org` ADR 0036; changed "amended whole" to "amended in part". |
| 17 | Minor: inexact pack claims (`weforge-policy` exit 3, lock file name `lock`, `.gc/weforge-liaison/` as ledger, `weforge-pin` 10-minute / `route-audit` nuance) | Cited `weforge-item` alone for exit `3`; switched to `<name>.lock` files matching `weforge-capacity` and `weforge-policy`; described `.gc/weforge-liaison/` accurately as a beads store; qualified `weforge-pin` timing (when no undeployed `PROGRAM_PATHS` sits on `main`) and noted Part 1's `agents/` edit opens a `route-audit`. |
| 18 | Minor: missed `tests/version.rs` (`21` -> `22`) and `docs/delivery.md:4`, misattributed em-dash rule, marked verified `song-release` packaging `[unverified]`, misstated `youtube-package.md` path, and listed `CONTRIBUTING.md` for `escapewheel.org` | Added `tests/version.rs` (`22` programs, `--version`) and `docs/delivery.md:4` (`twenty-one` -> `twenty-two`) to Tests and Records; attributed the no-em-dash rule to plan Global Constraints and `tests/pack.rs`; verified `song-release` packaging from `docs/song-release.md:25-29`; fixed `craft/skills/archetypal-invocation/references/youtube-package.md`; qualified `CONTRIBUTING.md` as "when present". |

## Answered from silence

Every design choice where no operator decision spoke, with its reason:

1. **Home in `weforge-method` rather than `weforge-internal` or a new repository.** Matches `weforge-commons` ADR 0003 and `weforge-method` ADR 0019/0029/0044: the liaison's skills, commands, and Rust programs already live in `weforge-method`, and keeping city paths and private allow-lists in `<city>/packets.toml` keeps the pack wholly public and reusable.
2. **Splitting mechanics (`weforge-packet` Rust binary) from judgment (read-only selector CLI) via `scan.json` and `selection.json`.** Derived from `weforge-commons` ADR 0014 (Rust for programs), the handover's charge ("judgment at a Sonnet-class tier, or whatever proves enough, and the mechanics by a tool"), and library record 3 (mechanical dependency calculation vs. model judgment for indirect references); also allows deterministic `--no-model` tests in `nix flake check`.
3. **The four question kinds (`design-change`, `schema-and-rules`, `rename-or-cutover`, `formulation`) and the contents of `skills/packet/matrix.toml`.** Library record 6 suggests the matrix form; these four kinds cover every design and formulation workflow observed in WeForge's drift record while keeping `matrix.toml` wholly repository-agnostic and evolvable via quick-fix.
4. **The eight slices (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`) and the `1`-to-`4` rank scale.** Gives the designer a predictable reading order (governing rules and enforcers ahead of targets, readers, history, and background) and gives `packet audit` and `packet stats` clean buckets without inventing arbitrary weights (library records 1 and 2).
5. **`<city>/packets.toml` as a new city configuration file (paths, reading-list pointers, and privacy rules only).** Follows the precedent of `<city>/capacity.toml` for city-local tables tracked in the city repo rather than the public pack, while leaving all model selection in `capacity.toml` alone.
6. **Default-deny repository gating with explicit `public = true`, per-repository path allow-lists under `[privacy.app_reachable.<repo>]`, `--active-working`, and `local_dep_scan = true` for pathless out-of-reach reader notices.** Protects private rigs (`weforge-infra`) and non-working private files (`sigil-workings`'s `AGENTS.md`, plugins, and other workings' private notes) by default while still letting `scan:deps` alert the designer (without leaking any path or content) when a rename touches an out-of-reach reader.
7. **Confining the selector to a temporary staged workspace (with copied allow-listed private files, `--restricted` on `claude`, and no shell tool) and using `selection.json`'s optional `extra_dep_patterns` instead of giving the selector shell access to `packet deps`.** Giving the selector shell access would let it read past `circle-opening`'s read boundary; running newly discovered patterns mechanically in Rust after Stage 2 keeps both read confinement and mechanical incoming-dependency coverage intact.
8. **Reading `escapewheel.org/craft/`'s formulation reading list as live prose through the selector (with only document entry-point pointers in `packets.toml`) rather than replacing the craft's prose with a machine-readable file.** Preserves one list in one home with zero copy, avoids rewriting four active daily-circle skills in `escapewheel.org`, and keeps this change in one repository; revisable later if miss logs show prose-reading drift.
9. **Carrying the standing-decisions bead whole with store IDs redacted rather than parsing newest-per-kind.** Prevents losing additive comments, withdrawals, and headerless standing decisions, at negligible cost (~1,700 lines) against a ~1M-token window.
10. **Resolving `capacity.toml`'s `[classes.middleweight]` directly while `capacity.toml` is still in `Groups` shape (and via `src/policy/resolve.rs` once in `Policy` shape), mapped to `weforge-policy`'s existing `research` kind, with optional `--provider` and no model override anywhere.** Honors the 2026-12-13 single-place decision, preserves `src/policy/mod.rs`'s fixed 9-kind vocabulary, keeps spend metered by existing readers, and avoids colliding with in-flight `harness-adapter` and `model-policy`.
11. **Refusing design kinds with exit `3` until `derivation_method_file` is configured (no interim method file in the pack), and splitting Part 2 into Part 2a (deploy + Case 3 / formulation) and Part 2b (`derivation_method_file` + Cases 1-2).** Obeys the operator's 2026-12-18T08:35Z single-home decision and the charge ("carries that text and does not write it") while not holding ready work on a non-dependency.
12. **Placing `selection-rules.md` and `matrix.toml` under `skills/packet/` rather than `assets/`.** Verified from `src/pin.rs`: `skills/` is outside both `PROGRAM_PATHS` and `ROUTE_DIRS`, so subsequent quick-fixes to selection rules or the matrix reach the liaison on `weforge-pin`'s tick (whenever `src/` is level with the installed build) without triggering a host rebuild or a `route-audit`.
13. **Passing `WEFORGE_PACK_DIR` from `commands/packet/run.sh` via POSIX `dirname "$0"/../..`.** Ensures `weforge-packet` always reads the pinned pack's `skills/packet/` files cleanly without depending on an unverified Gas City environment variable.
14. **Adding one provider-agnostic pointer bullet to `agents/liaison/prompt.template.md` (`## What you do`).** Avoids relying solely on skill-description recall for a core liaison act (same reasoning as `weforge-method` ADR 0040) while naming no provider, model, host, or path so `tests/liaison.rs` passes and no new rule is added beyond rendering the operator's decision of 2026-12-18T13:11Z.
15. **Ledger location at `<city>/.gc/weforge-packet/` (`packets.jsonl`, `misses.jsonl`, `manifests/<packet-id>.json`, `<name>.lock`) and pruning assembled packet bodies (`packets/<packet-id>-packet.md`) after audit.** Matches `<city>/.gc/weforge-capacity/` (JSONL ledgers with `<name>.lock`) and `<city>/.gc/weforge-liaison/` (city-local beads store outside git and scratch): survives pack pin moves, stays outside public git and `weforge-close sweep`, and keeps disk usage bounded while preserving manifests and miss history permanently.
16. **Exact miss taxonomy (`material_kind` of seven values and `causes` of ten builder steps, with multi-cause support) and separating `packet audit` from `packet miss add` / checked `packet miss close`.** Extends library record 2's five material kinds with `reading-list` and `live-state` (needed by Specimen 3), implements library record 4's multi-cause tracing, and enforces `Nothing checks itself` on `miss close --disposition fixed` via rerun manifest + installed/pinned commit verification or a passing test.
17. **Using spec path citation as a conservative proxy for precision waste in `packet audit`, and recording mid-session asks via the spec's note or a one-line operator report to the liaison.** Path citation is cheap and deterministic to compute mechanically while the liaison applies judgment before logging precision waste; naming both the spec note and the operator's one-line report ensures mid-session asks are never dropped even though the liaison is not inside the app session.
18. **Marking dirty working-tree files `[dirty working tree]` by default, with `--strict-clean` to refuse and `--strict-model` to fail on model mismatch.** Lets the liaison cut packets from an active checkout when needed without silently hiding uncommitted edits, while giving tests and strict workflows hard failure modes.
19. **Exit-code mapping (`0`/`1`/`2`/`3`), packet ID format (`pkt-<YYYYMMDD>-<slug>-<nn>`), miss ID format (`miss-<YYYYMMDD>-<nnn>`), and token estimation (`bytes / 4` rounded up, labeled `est. tokens`).** Matches `weforge-item`'s exit-code contract, produces human-readable sortable IDs with zero store-ID resemblance, and gives a deterministic, tokenizer-independent size estimate.
20. **Retiring the liaison's notebook recipe through the liaison's own comparison on the first live formulation run.** Respects ADR 0032's privacy wall (no other session ever reads the liaison's notebook) while ensuring zero silent regressions when the recipe retires.
21. **Whole files by default, ordered by slice and rank, optional `--max-file-bytes` splitting at file boundaries, fixed `=== FILE: <repo>:<path> @ <short-sha> [<slice>] ===` delimiters, and explicit Scope Boundary Note.** Honors completeness before smallness and Neon's ~1M-token window (library record 1) while protecting against any per-file upload cap `[unverified]` and giving the designer explicit commit verification and `[unverified]` boundaries.

## Non-goals

- Authoring the derivation-method document or shipping any interim copy of it (that belongs solely to `derivation-method`).
- Building any skill, prompt, or extension inside the Gemini app (explicitly rejected by the operator's decision of 2026-12-18T08:35Z).
- Adding Antigravity as a provider in `capacity.toml` or `weforge-policy`, or adding a `3p` quota reader in `weforge-capacity` (handled by in-flight `harness-adapter` and `model-policy`).
- Adding a tenth kind to `weforge-policy`'s `KINDS` vocabulary or rewriting `~/cities/weforge/capacity.toml` into `[policy]` shape.
- Replacing or copying `escapewheel.org/craft/`'s formulation reading list.
- Changing any GitHub mirror, `weforge-commons` ADR, or standing decision.
- Replacing or altering the Babbie pinch route of "how a design is made" (a city hand on Neon in Antigravity reads live repositories directly and needs no packet).
- Reading or migrating the liaison's private notebook from outside the liaison's own session.
- Building an automated uploader into the Gemini app or browser automation for Google Docs.

## Constraints

- **Public pack boundary:** `weforge-method` stays wholly public and general. No host names, paths, private repository names or file names, private working contents, store IDs, book names, or hardcoded model IDs enter `weforge-method`'s pack files, prompt, skill, or ADR (verified against `tests/liaison.rs`, ADR 0001, ADR 0028, ADR 0032, `pentaxis93-library` `skills/library/SKILL.md`, and standing decisions of 2026-12-09 and 2026-12-12).
- **Default-deny private material wall:** Every repository (rigs included) is denied unless marked `public = true` in `packets.toml`. Private files enter a packet (and the selector's staged workspace) only via `[privacy.app_reachable.<repo>]`'s explicit path allow-list AND `--allow-private <repo>`, subject to `circle-opening`'s per-working stage boundary and templated reasons. `sigil-workings`'s `AGENTS.md` and plugin sources stay out of design packets. The liaison's notebook, the operator's reference libraries, and `weforge-infra` secrets are blocked unconditionally. Out-of-reach local dependency hits emit only a pathless, contentless notice.
- **Single home for method and reading lists:** No derivation-method text ships in `weforge-method`, and no copy of any repository's reading list is kept in `weforge-method` or `packets.toml`.
- **Single model authority:** All selector model resolution comes exclusively from `<city>/capacity.toml`; zero model or effort overrides live in `packets.toml` or `weforge-method`.
- **Outside the liaison's context:** Packet scanning, selector reasoning, and file assembly run in subprocesses outside the liaison's session; only the short summary returns to the liaison.
- **Fresh derivation every time:** No packet is constructed by copying or editing a previous packet.
- **Rust for programs:** All packet mechanics (scanning, two-hop rule-enforcer pairing, dependency search, privacy gating, workspace staging, assembly, auditing, checked miss closure) are written in Rust (`weforge-commons` ADR 0014); `commands/packet/run.sh` is thin POSIX shell glue.
- **Verified model readback and checked miss closure (`Nothing checks itself`):** Every selector run names its model explicitly from `capacity.toml` and verifies the actual model from the harness's own record; every `miss close --disposition fixed` verifies its rerun manifest + installed/pinned fix commit or passing test.
- **American English and no frozen-prose tests:** All new public text uses American English (`weforge-commons` ADR 0037), and no test asserts prose wording of a skill, rule file, or prompt (standing decision of 2026-11-19).
- **No em-dashes** in newly authored prose or ADRs (repository plan Global Constraints and `tests/pack.rs:728`).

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

None. Confirming the liaison's judgment in its handover of 2026-12-18T13:13Z and its triage of 2026-12-18, every open question in `packet-builder` (its home, its form, how misses are counted and kept, and its model) is an engineering how settled from existing decisions, ADRs, and standing decisions. `sigil-workings`'s `AGENTS.md` and plugin sources stay out of design packets under the charge's own condition, so their reach is not put to the operator.

## Unverified repository claims (for the plan)

1. **Hand-cut packets, exact pre-design commits, and exact "left out" lists for Cases 1, 2, and 3.** Kept in the liaison's private records; the liaison supplies the hand-cut packets and what each design was found to lack at planning time so the plan fixes the exact pre-design commits (provisionally `4d7b1dff`, `8442954b`, and `bba3cf5a` + `0dfae9d`) and exact missed-item assertions.
2. **Exact JSON result key for actual model readback in `claude --print --output-format json`, and read confinement for `codex` on `--allow-private` packets.** `claude --restricted` (confining file tools to working dirs + `--add-dir` and removing Bash) was verified from `claude --help`; the plan should run one live smoke test verifying the exact JSON key reporting `selector_model_actual` in `claude -p --output-format json` and verifying whether `codex` needs OS-level read confinement (or disallowing `codex` when `--allow-private` is passed).
3. **Host backup coverage of `<city>/.gc/weforge-packet/` (`weforge-infra`).** Whether Babbie's backup rules back up `<city>/.gc/` whole or enumerate specific subdirectories, so the plan knows whether `weforge-packet`'s JSONL ledger needs a backup rule or rides existing backups.
4. **Gemini app single-file upload byte limit.** Whether the Gemini web/mobile app imposes a per-file size cap smaller than a ~1M-token plain-text packet, which determines whether `--max-file-bytes` needs a default split threshold in `packets.toml`.
5. **Gas City 1.5.1 `GC_PACK_DIR` environment variable.** Whether Gas City exports `GC_PACK_DIR` to `commands/<name>/run.sh`; the design uses POSIX `dirname "$0"/../..` in `commands/packet/run.sh` so it does not rely on it.
6. **Exact Nix expressions inside `pentaxis93-nix-config` and `weforge-infra`.** `song-release`'s packaging location (`modules/song-release.nix` and `modules/song-release/package.nix`) is verified from `escapewheel.org/docs/song-release.md:25-29` and `docs/superpowers/plans/2026-12-16-wheel-architecture.md:80`; exact file contents in `pentaxis93-nix-config` and `weforge-infra` were not opened directly.
7. **Exact internal symbol lines of `escapewheel.org/tools/song-release/src/*.rs`, `tools/starter-kit/src/album.rs`, and `tools/course/src/*.rs`.** Directory layouts were verified directly (and `tools/take-entry.sh` was read whole); exact symbol lines inside those files should be checked when writing Case 2's acceptance assertions.
8. **Next free ADR number and post-merge layout of `agents/liaison/prompt.template.md`.** `weforge-method/docs/adr/` at `c7eb8788` ends at `0045` (with `0038` used twice); in-flight `crossing-discipline` and `crossing-topology` will claim ADR numbers and edit `agents/liaison/prompt.template.md` ahead of or beside `packet-builder`.
9. **Canonical home and path of `derivation-method`.** Build opens today (2026-12-18 at 16:00Z); Part 2b sets `derivation_method_file` in `~/cities/weforge/packets.toml` once `derivation-method` merges.

## Left to the plan

- Taking the three hand-cut packets and what each design was found to lack from the liaison's records, locking the exact pre-design commits and mechanical vs. judgment assertion lists for Cases 1, 2, and 3.
- Verifying every remaining item in [Unverified repository claims (for the plan)](#unverified-repository-claims-for-the-plan) against live repositories and Babbie before writing code (including the `claude -p --restricted --output-format json` smoke test).
- Exact Rust module layout under `src/packet/` (`cli.rs`, `config.rs`, `scan.rs`, `deps.rs`, `beads.rs`, `workspace.rs`, `selector.rs`, `privacy.rs`, `assemble.rs`, `audit.rs`, `ledger.rs`, `stats.rs`) and `clap` flag details.
- Exact JSON schemas for `scan.json`, `selection.json` (including optional `extra_dep_patterns`), `manifests/<packet-id>.json` (including `pack_commit`, `binary_commit`, and `out_of_reach_readers_detected`), `packets.jsonl`, and `misses.jsonl` (with schema version numbers).
- Exact implementation of two-hop `scan:rule-enforcer` pairing (Hop 1 path/comment reference + Hop 2 sibling module/symbol companion), whole standing-decisions store-ID redaction, and `circle-opening` stage-boundary filtering.
- Exact updates to `tests/version.rs` (`PROGRAMS` `21` -> `22`), `README.md`, `docs/roadmap.md`, `docs/delivery.md` (`twenty-one` -> `twenty-two`, program list, and `command -v` line), and `skills/README.md`, plus the next free ADR number.
- Coordinating Part 1's single-bullet edit to `agents/liaison/prompt.template.md` with in-flight `crossing-discipline` / `crossing-topology`, scheduling Part 2a's host deploy and Case 3 / formulation recipe retirement, and wiring Part 2b's dependency on `derivation-method`'s merge.
