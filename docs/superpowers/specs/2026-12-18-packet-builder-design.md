# packet-builder: design

Date: 2026-12-18. Slug: `packet-builder`. Home: `weforge-method`, the WeForge pack.

Status: derived on 2026-12-18 on Gemini 4 Neon through the Antigravity CLI on Babbie by the packet-builder hand, without the operator; reviewed the same day by a model of another family against the live repositories (the review beside the spec) and revised to the liaison's triage of all eighteen findings; reviewed a second time the same day by a model of another family (the second review beside the spec) and revised to its findings; revised a third time the same day after the liaison's triage of the second review changed one choice (whether a packet may carry allow-listed private working files turns on where the cut's output lands, not on its kind, because the charge admits private material wherever the operator put it in reach and the only danger is its passage into public text, which is decided by the output's destination). Approved by the liaison on 2026-12-18 at `d05b3c7d`, on the two reviews and its own reading of the third revision's rule, which fails safe.

Sources verified against live checkouts at commits `c7eb8788` (`weforge-method` `main`, with `packet-builder` at `411b13a8`), `fcdce16` (`weforge-commons`), `f19b708d` (`escapewheel.org`), `692c145` (`sigil-craft`), `sigil-workings` (structure only; its commits are left to the plan from the liaison's records), and `~/cities/weforge`. Claims about parts of the repositories or host environment not established by direct reading are marked `[unverified]` and gathered in [Unverified repository claims (for the plan)](#unverified-repository-claims-for-the-plan) so the plan verifies each one before building.

## Intent

When a design question goes to the Gemini app under the standing decision "how a design is made" (2026-12-16), or a morning crafting-circle formulation runs in the Gemini app under "when a casting's place is made" (2026-12-18), the app's designer reads through a plain-text packet assembled from the live repositories. The app's Import code passes only a directory listing with no file contents, holds one repository per chat, and names no commit (tested 2026-12-18), and interactive repository reading requires Tasks, which is unavailable for the coming months. The packet is therefore the designer's eyes for that period.

Until now, the liaison has cut packets by hand inside its own conversation (or from a private recipe kept in its notebook for morning formulations). Every drift that derivation designs needed correcting for came from context the hand-cut packet left out: rules and their enforcing code (`destination-metadata-schema`, 2026-12-15), outside readers of renamed paths and real ADR history (`wheel-architecture`, 2026-12-16), and the destination graph, Morphology, and Camber (`formulation`, 2026-12-17). Cutting packets inside the liaison's session also spends Claude's tightest subscription pool and fills the conversation kept for the operator.

This change makes cutting a packet a reliable, cheap, repeatable act that the liaison invokes outside its own context whenever a design question or morning formulation goes to the Gemini app. A Rust program in `weforge-method` (`weforge-packet`, exposed as `gc weforge-method packet`) performs all deterministic work: live repository scanning, commit pinning, two-hop rule-and-enforcer pairing, mechanical cross-repository incoming-dependency search (including local-only detection of out-of-reach readers reported without path or content), ADR and beads/standing-decisions gathering (carrying the standing-decisions record whole with store IDs redacted), default-deny tracked-file and path-allow-list privacy gating, confined selector workspace staging from tracked files at pinned `HEAD`, packet assembly, manifest generation, and checked miss closure. A cheap, read-only selector model, resolved solely from `<city>/capacity.toml`'s middleweight class on a read-confined provider `capacity.toml` declares today, performs only the judgment work: reading repository-owned reading lists where they live, widening vocabulary from the repositories' own documents, spotting indirect references in prose or configuration that tools cannot see, and producing a ranked selection plan. Every packet is logged with its manifest, every recall miss and precision-waste signal is counted per packet and sliced by material kind, and every recall miss closes only after `miss close` verifies its rerun manifest (with the fix commit installed and pinned in the repository the fix belongs to) or its passing test on a checkout at or after the fix commit. The morning formulation packet becomes one case of the builder, retiring the liaison's hand-kept notebook recipe.

## Decided and proposed

### Decided by the operator before this session

1. **Open `packet-builder`** (2026-12-18T13:11Z, carried in the liaison's handover of 2026-12-18T13:13Z). Decision: open this change. Reason (as recorded): the Gemini app is a premium allowance the city does not otherwise draw on, available for the heaviest design work over the coming months; the derivation method in the app has given very good designs and uses the operator's time well; and what limits it is the packet, since every drift its designs needed correcting for came from context the packet left out. (The change's charge, "What must be true", and the Import-code test noting that the operator chose the packet route knowing Import code passes no file text are the liaison's handover of 2026-12-18T13:13Z, not words of the 13:11Z decision itself.)
2. **How a design is made** (standing decision, "how a design is made", 2026-12-16). A design whose principles are settled is made as a derivation-based design session on Gemini 4 Neon in the Gemini app, with the operator; the liaison sends a packet carrying the background, the operator's decisions with their reasons, the rules the design must obey and the code that enforces them, and the instruction to derive what can be derived and to list every answer that rests on no decision. A model of another family reviews the spec against the live repository, and the liaison triages the review and approves the spec. In a pinch, when the operator's window will not open before the design holds up work that waits on it, the same session runs on Babbie as a city hand on Neon through the Antigravity CLI. Reason (as recorded): Neon handles heavy design as well as Fable at no practical cost in the app; derivation from settled principles is the envoy's real work and is done better in one pass; the operator is usually present for the few questions that are theirs; and the Anthropic allowance is kept for the Mayor and the liaison.
3. **Derivation method's single home** (2026-12-18T08:35Z, carried in `derivation-method`'s brief). No brainstorming skill is built inside the Gemini app; the method gets one home in a repository; the packet carries it until a mirror lets the designer read repositories itself. Reason (as recorded): the method lasts, while the packet is a stopgap transport the mirror will replace, so a skill inside the app would tie the method to the transport being replaced. (Separately, the liaison's correction of 2026-12-18T08:43Z noted that `weforge-commons` ADR 0036 already mirrors ten repositories read-only to GitHub, so the home's constraint is only that it be on ADR 0036's list.)
4. **Decisions made in a derivation session** (standing decision, "the operator's decisions made in a derivation session", 2026-12-16). A decision the operator makes in a derivation session stands as theirs as the session's spec records it, with the reasons the spec records, without post-session restatement, backed by cross-family review checking that the record says no more than the option chosen. Reason (as recorded): reasons are discussed and articulated in the flow of the session and cannot be reconstructed afterwards; trust is built into the process.
5. **Operator's preference on inference-intense work** (standing decision, "which model the operator works with on inference-intense work when they are in the loop", 2026-12-15). When the operator is in the loop on inference-intense work such as drafting a design, they prefer Gemini through the Gemini app's packet workflow; it is a preference for their own loop and chooses no model for work the city does without them. Reason (as recorded): Gemini runs on its own allowance and spares Claude, the city's tightest pool, and the packet workflow is usable.
6. **`capacity.toml` as the single model authority and Antigravity model rules** (standing decisions: `capacity.toml` single-place decision, 2026-12-13; "which version of a model", 2026-12-11; "the model of the city's runs in Antigravity", 2026-12-09 and 2026-12-10; "the city's use of the operator's Antigravity subscription (Gemini)", 2026-12-10). `capacity.toml` is the one place that sets which model every kind of work runs on, every provider and every tier, with indexing and cataloging on light or middle models and **no override outside it**. Every model the city uses is always the latest version of its line. Every Antigravity run names its model explicitly and never relies on Babbie's saved default; Gemini runs in Antigravity run on Neon (never Hydrogen), and Claude models in Antigravity may be used if their quota group is separate from Gemini's. Reason (as recorded): "model choices tonight looked almost randomized"; falling a version behind is drift nobody chose; Hydrogen is for the operator's lighter use.
7. **Cross-family review verified by run record** (standing decision, "who reviews a piece of work", 2026-12-11; `weforge-commons` ADR 0040). Every review of a spec, plan, code, or handover is by a model of another family than its author's, verified from the run's own record rather than the model requested (relaxed for routine work only by the standing decision of 2026-12-13).
8. **Rust for WeForge programs** (`weforge-commons` ADR 0014, 2026-11-03). Rust, not Python, for every program WeForge writes; shell is only for gluing tools together.
9. **Quick fixes found in use** (standing decision, "a quick fix to something that has just landed, found in using it", 2026-11-16). When a session finds, while using something that has just landed (a skill, a prompt, a text of the city's), a small refinement it needs, the fix needs no operator approval; it is filed with the Mayor and dispatched without delay.
10. **What the liaison renders as envoy** (standing decision, "what the liaison renders as envoy, and what comes to the operator", 2026-11-20). The liaison turns a clear decision of principle, architecture, or design into its detailed technical form, and projects a principle into another domain, without bringing the details to the operator, including approving a change to the liaison's own prompt where the change only renders a decision of the operator's and adds no rule they have not decided. The operator is consulted on each of these: a design question on which two competent engineers could legitimately disagree (since there is more than one right answer), a choice with a genuine trade-off, or a design choice that defines who WeForge is. Reason (as recorded): the operator is capable of decisions of principle, architecture, and design, and not of the detailed technical decisions, while rendering a clear decision is what the liaison does well; a human who must take in every detail slows the work, while a human brought each real trade-off gives what only they can, which they see as the core of human and AI co-creation.
11. **What may stop work and pacing** (standing decisions, "pacing a subscription's burn", 2026-11-22; "what may stop work", 2026-11-28). Only a real dependency stops work; pacing steers only by order and provider, never by parking ready work.
12. **Public text, craft, spelling, store IDs, and library citations** (standing decisions: "the spelling of the operator's public text", 2026-11-27, and `weforge-commons` ADR 0037; "what of the craft enters public text", 2026-12-09; "what public text says of the operator", 2026-12-12; `weforge-commons` ADR 0012, ADR 0008, and `CONTRIBUTING.md` for naming changes by slug and never by store ID; and the library skill `pentaxis93-library` `skills/library/SKILL.md`, "What may leave the library", which superseded the withdrawn 2026-12-03 standing decision of the same day). Public text uses American English spelling, names no store IDs (`weforge-commons` ADR 0012), names no book of the operator's library, keeps private working folders (`sigil-workings`) and the liaison's notebook private, states choices in engineering terms, and keeps `escapewheel.org`'s craft public in `escapewheel.org/craft/`.
13. **Rules bind only by load-bearing reasons, and tests do not freeze prose** (standing decisions, 2026-11-19 on frozen-copy tests; "a rule in the city's records that binds how work is done", 2026-12-14). Tests verify machinery, invariants, layout, pointers, and non-repetition, never frozen prose wording. Every rule carries a load-bearing reason and reaches no further than that reason.
14. **No advance preparation of crafting-circle workings** (standing decision, "when a casting's place is made", 2026-12-18). No working folder is laid before the circle; formulation in the Gemini app continues without a pre-laid working folder.

### Proposed by this design (for liaison approval)

1. **Home (`weforge-method`).** Build the mechanical tool (`weforge-packet`), pack command (`commands/packet/`), pack skill and evolvable rules (`skills/packet/`), tests, docs, and ADR in `weforge-method`, keeping all city-specific paths, public/private repository declarations, per-repository path allow-lists, and `derivation_method_file` in city configuration (`<city>/packets.toml`), and keeping all model selection in `<city>/capacity.toml` alone.
2. **Builder's form (split mechanics and judgment, no method text in the pack).** A Rust binary `weforge-packet` (`gc weforge-method packet`) with seven subcommands (`scan`, `deps`, `build`, `assemble`, `audit`, `miss`, `stats`) plus `--version`, paired with the pack skill `weforge-method.packet` (`skills/packet/SKILL.md`), evolvable selection rules (`skills/packet/selection-rules.md`), and a repository-agnostic question-kind-against-selection-steps matrix (`skills/packet/matrix.toml`). Ship **no** derivation-method text in the pack; design kinds take the method exclusively from `derivation_method_file` (the file `derivation-method` delivers) and refuse to build until it is configured. Add one provider-agnostic pointer bullet to `agents/liaison/prompt.template.md` (`## What you do`).
3. **Default-deny tracked-file privacy gate with destination-based gating of `--allow-private`, path allow-lists, confined selector staging, templated private reasons, and local out-of-reach reader detection.** Deny every repository by default (city rigs included) unless `packets.toml` marks it `public = true`, and refuse any path not in `git ls-files` at the recorded `HEAD` commit so untracked and ignored files in live checkouts never pass the gate. Whether a cut may carry allow-listed private working files turns on where its output lands, not on its kind: every cut requires `--dest <repo>`, classified against `packets.toml` under default-deny (private only if `[repos.<dest>]` has `public = false` or `[privacy.app_reachable.<dest>]` is declared; `public = true` and unclassified destinations count as public). Cuts whose `--dest` counts as public refuse `--allow-private` (exit `3`), since the output lands in public text; cuts whose `--dest` is classified as private (a `formulation` landing in the private workings repository, or a design whose output lands in a private repository, such as a craft design whose spec lands in a private repository) may carry allow-listed tracked files from `[privacy.app_reachable.<repo>]` via `--allow-private <repo>` (for `sigil-workings`, only the working files `circle-opening` and `archetypal-invocation` permit plus `research/`, keeping `sigil-workings`'s `AGENTS.md` and plugin sources out of all packets). Naming `--dest <repo>` governs only output visibility and never authorizes reading `<dest>`'s own files. Stage a temporary workspace for the selector holding `scan.json`, each authorized public repository's tracked files at pinned `HEAD` (never `--add-dir` on live checkouts), and copied allow-listed private files on private-destination cuts, running only on read-confined harnesses (`claude --restricted` with shell tools removed, refusing `codex` until OS-level read confinement is verified) for every cut. Replace selector reasons on private items with deterministic slice-and-kind templates. Allow local-only incoming-dependency scanning on out-of-reach repositories (`local_dep_scan = true`, scanning the whole tracked tree of any unauthorized `app_reachable` repository as well as `public = false` repositories) while emitting only a pathless, contentless notice in the packet that readers exist outside its reach.
4. **One reading list, read where it lives.** Keep zero copy of the formulation reading list in `weforge-method` or `packets.toml`. Point `packets.toml` only to the repository's live reading-list documents (`escapewheel.org/craft/`'s workflow, skills, and placement reference); the selector reads the prose where it lives, resolves the live source files (including the tag index and every entry's Morphology), and `assemble` expands globs mechanically against `HEAD`.
5. **Whole standing-decisions record and two-hop rule-enforcer pairing.** Carry the city's standing-decisions bead whole with store IDs redacted rather than parsing newest-per-kind. Pair rules with enforcing code using a two-hop scan (direct path references plus sibling module/symbol companions).
6. **Miss counting, checked closure across all fix repositories, and improvement loop.** Keep an append-only ledger at `<city>/.gc/weforge-packet/` (`packets.jsonl`, `misses.jsonl`, `manifests/<packet-id>.json`, with `<name>.lock` files), recording `city_commit` and `packets.toml`'s SHA-256 digest alongside `pack_commit`, `binary_commit`, and target repository commits. Count recall misses separately from precision waste, slice by material kind, trace multi-cause steps (including `config:packets`), record mid-session asks via the spec or a one-line operator report to the liaison, and make `miss close --disposition fixed` verify either that the named rerun's manifest contains the item on a cut whose recorded commit for the fix's repository (pack/binary, city, or target repository) includes `--fix-commit`, or that the named test exists and passes on a clean checkout at or after `--fix-commit`.
7. **Model routing solely from `capacity.toml`.** Map packet selection to `weforge-policy`'s existing `research` kind (`middleweight` tier) and resolve the model exclusively from `<city>/capacity.toml` on a read-confined provider `capacity.toml` already declares today (`claude`, or `codex` once OS-level read confinement is verified, metered by existing readers). Add no Antigravity provider with model classes to `capacity.toml` or `weforge-policy` and no `3p` reader; when `harness-adapter` and `model-policy` add it there, `weforge-packet` follows `capacity.toml` with no change here.
8. **Morning formulation recipe retirement.** Once `packet-builder` is deployed on Babbie (independent of `derivation-method`), the liaison runs its first morning formulation through `gc weforge-method packet build --kind formulation --dest sigil-workings`, compares the manifest itself against its private notebook recipe, logs and fixes any `recipe-diff` miss, and removes the recipe note from its notebook under ADR 0032's ladder once one live run matches cleanly.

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

Putting the evolvable rule files inside `skills/packet/` (`selection-rules.md`, `matrix.toml`) rather than `assets/` has an operational reason verified against `src/pin.rs`: `PROGRAM_PATHS` covers `src/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`, `nix/`, and `rust-toolchain.toml` (`src/pin.rs:36-44`), while `ROUTE_DIRS` covers `formulas/`, `assets/`, `doctor/`, and `agents/` (`src/pin.rs:62`). Part 1's initial merge touches both `src/` (requiring a host deploy) and `agents/liaison/prompt.template.md` (which is under `ROUTE_DIRS` and opens a `route-audit` task, `src/pin.rs:931-950`). Keeping evolvable selection rules and the question-kind matrix under `skills/packet/` means **subsequent quick-fixes** that adjust only `skills/packet/selection-rules.md` or `skills/packet/matrix.toml` trigger neither a NixOS host rebuild nor a `route-audit` task, so `weforge-pin` moves the city's pin automatically on its ten-minute interval (`orders/pin.toml:14`) whenever no undeployed `PROGRAM_PATHS` change sits on `main` (`src/pin.rs:7-10,36-44`).

Subcommands:

```sh
weforge-packet --version

gc weforge-method packet scan --question <file|-> --kind <kind> --dest <repo> [--slug <slug>] \
  [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... \
  [--allow-private <repo>]... [--active-working <name>] \
  [--city <path>] [--out <scan.json>]

gc weforge-method packet deps --repo <name-or-path>... [--dest <repo>] \
  [--allow-private <repo>]... [--city <path>] <pattern>...

gc weforge-method packet build --question <file|-> --kind <kind> --dest <repo> [--slug <slug>] \
  [--repo <name-or-path>]... [--rename <token>]... [--symbol <token>]... \
  [--allow-private <repo>]... [--active-working <name>] [--decisions <file>] \
  [--provider <name>] [--no-model] [--strict-clean] [--strict-model] \
  [--max-file-bytes <n>] [--out <dir>] [--city <path>]

gc weforge-method packet assemble --plan <selection.json> --question <file|-> --dest <repo> \
  [--decisions <file>] [--allow-private <repo>]... [--active-working <name>] \
  [--strict-clean] [--max-file-bytes <n>] [--out <dir>] [--city <path>]

gc weforge-method packet audit <packet-id> --spec <file> [--city <path>]

gc weforge-method packet miss add <packet-id> --kind <recall|precision> \
  --source <designer-unverified|review-missing|recipe-diff|unused> \
  --material <rules|enforcing-code|outside-readers|decision-history|domain-concept|reading-list|live-state> \
  --item <path-or-name> --cause <step> [--cause <step>]... [--note <text>] [--city <path>]

gc weforge-method packet miss close <miss-id> --disposition <fixed|wontfix> \
  [--fix-commit <sha>] [--fix-repo <name>] \
  [--verified-rerun <packet-id> | --verified-test <test-name>] \
  [--reason <text>] [--city <path>]

gc weforge-method packet miss list [--open] [--packet <packet-id>] [--city <path>]

gc weforge-method packet stats [--since <duration>] [--kind <kind>] [--json] [--city <path>]
```

Exit codes follow `weforge-item`'s convention (`src/item/mod.rs:62-68`): `0` success, `1` runtime/tool/harness failure (including selector model mismatch under `--strict-model`, unverified harness confinement, or unreadable git/bd state), `2` invalid arguments or unreadable `packets.toml` / `capacity.toml`, `3` rule refusal (privacy boundary violation, `--allow-private` with a public or unclassified `--dest`, `selection.json` destination mismatch, unapproved private repo, non-allow-listed path, untracked or ignored path not in `git ls-files` at `HEAD`, unset or missing `derivation_method_file` for a design kind, missing target file at `HEAD`, dirty-tree refusal under `--strict-clean`, or unverified `miss close`).

#### Context isolation (keeping the liaison's context clean)

The liaison never reads candidate source files or the finished packet body into its own conversation. It writes the concise question brief (and any operator decisions not yet on a bead) to a small file, runs `gc weforge-method packet build ...`, and receives only a short structured summary on stdout:

```text
packet: pkt-20261218-wheel-architecture-01
path: /path/to/pkt-20261218-wheel-architecture-01-packet.md
manifest: /path/to/manifests/pkt-20261218-wheel-architecture-01.json
files: 42 (est. 118400 tokens, 473600 bytes)
repos: escapewheel.org@e38e9563, weforge-commons@fcdce16
selector: claude-sonnet-5-5 (verified: claude-sonnet-5-5, via claude)
boundary: out-of-reach incoming readers detected (details withheld)
warnings: none
```

The liaison's context spends roughly ten lines per packet cut regardless of whether the packet carries 100,000 or 400,000 tokens.

#### The cutting pipeline

Every `packet build` derives its selection fresh from the question and live repositories, never by copying or editing an earlier packet.

```mermaid
flowchart TD
    Q["Question brief + kind + dest + repos + optional decisions"] --> S["Stage 1: packet scan (Rust, deterministic)"]
    S --> S1["Git HEAD & dirty-tree check + gated tracked-file inventory"]
    S --> S2["Two-hop rule-and-enforcer pairing"]
    S --> S3["Mechanical cross-repo incoming deps (public + local-only out-of-reach check)"]
    S --> S4["Reading-list entry-point attachment (pointers from packets.toml)"]
    S --> S5["ADRs + live beads + whole standing-decisions record (store IDs redacted)"]
    S1 & S2 & S3 & S4 & S5 --> D["scan.json (allow-listed tracked paths only; out-of-reach dep flag only)"]
    D --> W["Confined staged workspace (scan.json + public tracked files at HEAD + copied allow-listed private files)"]
    W --> M["Stage 2: Selector model (read-confined CLI, capacity.toml middleweight, no shell)"]
    R["skills/packet/selection-rules.md + matrix.toml"] --> M
    M --> P["selection.json (ranked plan + optional extra_dep_patterns)"]
    P --> X["Post-selector mechanical deps (Rust, if extra_dep_patterns present)"]
    X --> A["Stage 3: packet assemble (Rust, deterministic)"]
    A --> G["Default-deny tracked-file & allow-list gate + templated private reasons + live HEAD read + derivation_method_file"]
    G --> O["Plain-text packet + manifest.json + packets.jsonl entry"]
```

##### Stage 1: Mechanical reconnaissance (`packet scan`)

Runs deterministically in Rust with zero LLM tokens:

1. **Repository discovery, default-deny classification, destination gating, and commit pinning.** Discovers local repositories from `--repo`, the city's rigs (read directly from city files via `src/rigs.rs`, skipping `gc rig list` overhead; note that `city.toml` `[[rigs]]` entries carry no public flag, and rigs include private/archived repos such as `weforge-infra` and `sigil-craft`), and additional repositories declared in `<city>/packets.toml` (such as `pentaxis93-nix-config`, `sigil-workings`, or `sales-page-builder`). Every repository, rigs included, is **denied by default** for packet inclusion unless `packets.toml` classifies it as either `public = true` or `[privacy.app_reachable.<repo>]` (with an explicit path allow-list). Every `scan`, `build`, and `assemble` invocation requires `--dest <repo>` naming the repository where the design's spec or formulation output lands (and `deps` accepts optional `[--dest <repo>]`, defaulting to unclassified/public when omitted). `weforge-packet` classifies `--dest` against `packets.toml` under default-deny: a destination counts as **private** if and only if `packets.toml` explicitly declares `[repos.<dest>]` with `public = false` or declares `[privacy.app_reachable.<dest>]` (such as `sigil-workings` for `formulation`); any `public = true` repository or unclassified destination counts as **public**. When `--dest` counts as public, `--allow-private` is refused with exit `3` (since the output is public text); when `--dest` is classified as private (a `formulation` landing in the private workings repository, or a design whose output lands in a private repository, such as a craft design whose spec lands in a private repository), `--allow-private <repo>` may authorize allow-listed tracked files from `[privacy.app_reachable.<repo>]`. Naming `--dest <repo>` governs only output visibility and never by itself authorizes reading `<dest>`'s own files. Records `dest` and `dest_public` in `scan.json`, each in-scope repository's live `HEAD` commit SHA, branch, and tracked-file dirty state, plus the city repository's `HEAD` SHA (`city_commit`) and `packets.toml`'s SHA-256 digest (`packets_toml_sha256`). Inventories **only** tracked files (`git ls-files`) in authorized public repositories and tracked files matching the allow-list in authorized `app_reachable` repositories.
2. **Two-hop rule-and-enforcer pairing (library record, 3).** Identifies governing rule files present in each authorized target repository (`AGENTS.md`, `CONTRIBUTING.md` when present such as in `weforge-commons`, `docs/site.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`, `craft/AGENTS.md`, `skills/*/SKILL.md`, `docs/adr/*.md`, `site/glossary.toml`) and mechanically pairs them with the code and tests that read or enforce them in two deterministic hops:
   - **Hop 1 (direct path reference):** scans tracked source and test files (`src/`, `tools/`, `tests/`) for literal string or comment references to each rule file's path (verified in `escapewheel.org`: `tools/site/src/source.rs:1426` and `tools/site/src/check.rs:241,1761` name `site/glossary.toml`; `tools/site/src/check.rs:320` defines `pub const REFERENCE: &str = "craft/voice/voice.md"`; `tools/site/src/voice.rs:3` names `craft/voice/voice.md` in its module doc comment; in `weforge-method`, `tests/liaison.rs` reads `agents/liaison/prompt.template.md`).
   - **Hop 2 (module and symbol companion):** for each Hop 1 file and rule-file stem (`glossary`, `voice`, etc.), attaches sibling modules in the same crate/directory whose module name matches the rule stem or that are directly imported/called by the Hop 1 reader/checker (for example, `tools/site/src/glossary.rs` does not hold the literal string `"site/glossary.toml"`, so Hop 2 pairs it with `site/glossary.toml` via stem match and because Hop 1 file `check.rs` imports `crate::glossary` at line 11 and calls `glossary::LINEAGES`, `readings_answered`, `normal`, and `rules`; `source.rs` mentions `glossary::LINEAGES` only in a doc comment at line 1341, and `main.rs` calls `glossary::seal` at line 80).
   Whenever a rule document is selected, its Hop 1 and Hop 2 enforcing companions are attached automatically as mandatory companions.
3. **Mechanical cross-repository incoming-dependency search (`packet deps`) (library record, 3).** For every `--rename` and `--symbol` argument (and for path, field, TOML table, or URL patterns extracted from the question brief), searches tracked files using `git grep` or Rust `regex`:
   - Across **every public repository** configured in `packets.toml` (and across allow-listed tracked paths of any `app_reachable` repository authorized via `--allow-private` on a private-destination cut), recording exact repository, path, and grouped component hits into `scan.json`.
   - **Locally across every out-of-reach repository marked `local_dep_scan = true`**:
     - for any `public = false` repository (such as `weforge-infra`), its **whole tracked tree**;
     - for any `app_reachable` repository that is **not authorized for this cut** (such as `sigil-workings` on any cut whose `--dest` counts as public, or any private-destination cut that omits `--allow-private sigil-workings`), its **whole tracked tree** (covering allow-listed working files such as `workings/*/working.toml` as well as `AGENTS.md` and plugin sources);
     - for an `app_reachable` repository that **is** authorized for this cut, its **non-allow-listed tracked paths**.
     When local scanning finds incoming references anywhere outside the cut's authorized reach, **zero paths, zero file names, zero matched lines, and zero contents enter `scan.json`, `selection.json`, the manifest, or the packet**. `scan.json` records only a boolean flag (`out_of_reach_readers_detected: true`), which causes Stage 3 to emit a pathless, contentless notice in the packet's Scope Boundary Note so the designer knows readers exist outside its reach, marks that boundary `[unverified]`, and leaves the cross-family review against the live repositories to cover them.
4. **Repository-declared reading-list pointers (one list, read where it lives).** Keeps **no copy** of any repository's reading list in `weforge-method` (`skills/packet/matrix.toml` names no repository and no file list) and **no second copy** in `packets.toml` or anywhere else. Instead, `packets.toml` may list entry-point document pointers under `[repos.<name>.reading_lists]` (for `escapewheel.org`'s `formulation` kind, pointing to the live craft prose documents: `craft/docs/workflows.md`, `craft/skills/circle-opening/SKILL.md`, `craft/skills/archetypal-invocation/SKILL.md`, and `craft/skills/archetypal-invocation/references/placement.md`). Stage 1 attaches those entry-point documents directly to `scan.json` so Stage 2's selector reads the single authoritative reading list where it lives.
   - **Why prose read by the selector rather than replacing the craft's prose with a machine-readable file in `escapewheel.org`:** In `escapewheel.org/craft/`, the formulation's reading instructions live across four craft documents (one workflow doc, two skills, and one placement reference) serving multiple circle acts (formulation, build, renderers, interview, reading) and written in positive craft prose under the operator's standing decision of 2026-12-08 ("how the Escape Wheel's craft instructions are worded"). Adding a machine-readable file beside the prose would create a forbidden second copy; replacing the prose across those four active circle documents would widen this change into `escapewheel.org` and risk regressing daily circles. Letting the selector read the live prose where it lives (against the live public inventory and allow-listed private inventory, with Stage 3 expanding any returned globs mechanically against `HEAD`) preserves strictly one list in one home (`escapewheel.org/craft/`), picks up every future craft edit automatically (including the tag index `site/tags.toml`, all published entries and their `crafting.md` Morphology, the destination graph, `research/`, and unpublished workings' permitted draft files, and the >30-entries rule in `archetypal-invocation/SKILL.md:111-113`), and keeps `packet-builder` in one repository. If live miss logs later show the selector misreading the prose repeatedly, a follow-up change in `escapewheel.org` can replace the prose list there with one machine-readable file read by both the circle and `weforge-packet`.
5. **Decision history (ADRs, beads, and whole standing-decisions record).**
   - Indexes every ADR in authorized target repositories and `weforge-commons` (`docs/adr/`, parsing number, title, status, and `Amends`/`Supersedes` references).
   - Reads the city's planning store and target rig store directly via `bd` (`src/rigs.rs::bd_direct`, avoiding `gc bd`'s pack-check overhead per `docs/delivery.md:615-622`):
     - the change's epic and children if `--slug` exists;
     - open/recent sibling epics in the target rig (surfacing colliding in-flight changes);
     - **the standing-decisions bead (`label = standing-decision`) carried whole**, with store IDs redacted (replacing `<prefix>-<id>` tokens such as city/rig/liaison bead IDs with `[store-id]` and stripping raw bead-ID headers), preserving every comment's date, author, kind, additions, corrections, withdrawals, text, and reasons. Carrying the record whole (~1,700 lines, small against Neon's ~1M-token window) prevents dropping decisions that add to an earlier comment of the same kind (such as 2026-12-10 adding to 2026-12-09), losing withdrawals, or dropping decisions that carry no `kind:` header line (such as "which version of a model" and the `capacity.toml` decision).
   - For `rename-or-cutover` or ADR-amending questions, also collects a bounded `git log --oneline` summary of the relevant paths so the designer derives chronology from real commits rather than inventing history.

##### Stage 2: Vocabulary expansion and selection judgment (Selector model)

A single read-only print-mode invocation of the middleweight model resolved from `<city>/capacity.toml` (outside the liaison's session context; skipped when `--no-model` is passed for deterministic mechanical tests).

**Confined workspace staging (enforcing read boundaries on every cut):**
Live checkouts of public repositories on Babbie hold ignored directories and symlinks (`.beads/`, `.gc/`, `.codex/`, `.agents/`, `worktrees`, and `.claude/skills/` symlinks pointing into private pack caches). Passing live checkouts via `--add-dir` or running an unconfined harness would expose those ignored paths and host files to the selector on every cut, including public design packets whose output is a public spec. Before starting the selector, `weforge-packet` therefore builds a temporary workspace directory `<staged>` containing **nothing from any live checkout outside tracked authorized files**:
- `scan.json` (which holds zero paths or content from untracked, ignored, or non-allow-listed private files);
- for each authorized public repository, **only its tracked files at the pinned `HEAD`** extracted into `<staged>/<repo>/` (for example with `git archive HEAD` or `git worktree add --detach`, rejecting any symlink that resolves outside `<staged>`), never passing `--add-dir` to a live checkout;
- for each `--allow-private` repository (admitted only when `--dest` is classified as private in `packets.toml`), **only** the tracked files that pass `[privacy.app_reachable.<repo>]`'s path allow-list (and active-working rules), **copied** (never symlinked into the real private checkout) into `<staged>/<repo>/<path>`.

The selector is never pointed at any live repository checkout, and **every cut** (public and private alike) requires a read-confined harness:
- On `claude`, the selector runs with `--restricted --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep"` inside `<staged>` alone (with no `--add-dir`), confining file tools to `<staged>` and disabling shell execution. Whether `claude --restricted` follows symlinks out of a working directory is marked `[unverified]` for the plan (and staging itself strips or rejects out-of-tree symlinks).
- Because `codex exec -s read-only` restricts writes rather than arbitrary host reads, `weforge-packet` **runs the selector only on `claude --restricted`** and refuses `codex` (exit `1`) until OS-level read confinement for `codex` is verified in the plan `[unverified]`.

Because the selector cannot open untracked/ignored files or non-allow-listed private files, both the public boundary and `circle-opening`'s read boundary (`craft/skills/circle-opening/SKILL.md:29-31`, keeping reads of other workings' `formulation-insights.md`, `crafting-notes.md`, `song-notes.md`, `placement-notes.md`, `notes/`, `interviews/`, and `private-field-notes.md` out of reach) are enforced on **reads** as well as assembly.

The selector receives:
- the question brief and any supplied operator decisions;
- `skills/packet/selection-rules.md` and the active row of `skills/packet/matrix.toml`;
- `scan.json` and the staged workspace `<staged>`.

The selector enforces four rules (library records 1 and 3):

1. **Keep every direct hit.** Never drop a file named by the question, a reading-list document or file it resolves, a matched rule or its Hop 1 / Hop 2 enforcing code, or a mechanical incoming-dependency hit.
2. **Read repository reading lists where they live and widen from the repositories' own vocabulary, never by guessing (library record, 1).** When reading-list entry points are present (such as `escapewheel.org/craft/`'s workflow, skills, and placement reference for `formulation`), read them whole and resolve every source they name against the staged inventory (including rendered-page sources such as the index, method, glossary, and tag index `site/tags.toml`, every published entry and its `crafting.md` Morphology, the destination graph, `research/`, and unpublished workings' permitted files). Read relevant `AGENTS.md`, ADRs, glossary, and target source files to discover related concepts, synonyms, data structures, and indirect references in configuration, templates, or prose that literal grep could not see (library record, 3). Follow every ADR `Amends`/`Supersedes` chain so superseded history is read directly from the source record, preventing false history.
3. **Order by relatedness rather than cut (library record, 1).** Assign every selected item a slice (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`), a one-sentence reason why this question needs it (for public items; Stage 3 replaces private-item reasons with deterministic templates), and an integer priority rank (`1` mandatory core through `4` widened context). Include whole files by default (since Gemini 4 Neon's ~1M-token window is not the limit and partial excerpts invite unverified assumptions); use line ranges only for generated or massive files where a whole file adds pure noise, and record that choice in the manifest.
4. **Emit `selection.json` (plus optional `extra_dep_patterns`).** Return only a validated JSON selection plan (paths or globs, slices, ranks, reasons, and optional `extra_dep_patterns` for any newly discovered tokens needing mechanical cross-repository dependency search); never transcribe repository contents into the selection plan.

**Post-selector mechanical dependency pass:** If `selection.json` lists any `extra_dep_patterns`, `packet build` runs `packet deps` mechanically in Rust on those patterns before Stage 3, appending authorized public hits to the plan (slice `outside-readers`, rank `1`) and setting the pathless `out_of_reach_readers_detected` flag if any hit falls outside reach.

##### Stage 3: Mechanical assembly, privacy gate, and manifest (`packet assemble`)

`weforge-packet` takes `selection.json` (or `scan.json` directly under `--no-model`) and builds the packet without any model involvement:

1. **Default-deny tracked-file, destination-visibility, and path-allow-list privacy gate (hard fail, exit 3).** Before reading any file's bytes, checks `--dest` classification and repository rules, expands any globs in `selection.json` against live tracked files (`git ls-files` at the recorded `HEAD` commit), and validates every resolved `(repo, path)`:
   - **`--dest` destination visibility gate (default-deny: unclassified counts as public):** Classify `--dest <repo>` against `packets.toml`: `--dest` counts as private if and only if `[repos.<dest>]` has `public = false` or `[privacy.app_reachable.<dest>]` is declared; `public = true` and any unclassified destination count as public. Refuse with exit `3` if `selection.json`'s recorded `dest` differs from `--dest`. If `--dest` counts as public and `--allow-private` is passed (or `selection.json` names any non-public repository), refuse with exit `3`, because the cut's output lands in public text. If `--dest` is classified as private (for example, `sigil-workings` for `formulation`, or a private repository where a design's spec lands, such as a craft design whose spec lands in a private repository), `--allow-private <repo>` may authorize allow-listed tracked files from `[privacy.app_reachable.<repo>]`. Naming `--dest <repo>` governs only output visibility and never authorizes reading `<dest>`'s own files.
   - **Default deny:** Every repository (rigs included) is refused unless either (a) marked `public = true` in `packets.toml`, OR (b) when `--dest` is classified as private in `packets.toml`, listed under `[privacy.app_reachable.<repo>]` in `packets.toml` AND explicitly passed via `--allow-private <repo>` on this invocation.
   - **Tracked files only (`git ls-files` at recorded `HEAD`):** For every repository (public and private alike), refuse with exit `3` any path that is not present in `git ls-files` at the repository's recorded `HEAD` commit (and any symlink escaping the repository root). Untracked and ignored files in live checkouts (such as `.beads/`, `.gc/`, `.claude/`, `.codex/`, `.agents/`, `worktrees`) can never pass the gate even if named explicitly in `selection.json`.
   - **Per-repository path allow-list:** For any authorized `app_reachable` repository on a private-destination cut, every path MUST match `[privacy.app_reachable.<repo>].allow` (plus stage/active-working checks for `circle-opening` rules, e.g., `workings/*/entry/{function,synthesis,formulation}.md` and `entry/placement.toml` only when `working.toml`'s `stage != "published"`, `workings/*/intent.md` only when `entry/` is absent or when matching `--active-working`, and `workings/<active>/placement-notes.md` only when matching `--active-working`). Anything not matched by the allow-list (including `sigil-workings/AGENTS.md`, `sigil-workings/.agents/plugins/keeper/`, and other workings' private notes) is refused with exit `3`.
   - **Unconditional deny guards:** Even if misconfigured, every path is checked against unconditional deny patterns: the liaison's notebook (`WEFORGE_LIAISON_NOTEBOOK` and default state path), `[privacy].never_include` paths (the operator's reference libraries), and built-in secret/key/credential patterns (`/run/secrets`, `.env`, `*.key`, `antigravity-oauth-token`).
   - **Templated reasons on private items:** For every item from an `app_reachable` (non-public) repository, `assemble` discards any free-text selector reason and substitutes a deterministic template built solely from `(slice, file_kind)` (for example, `reading-list: unpublished working metadata`, `reading-list: unpublished working placement`, `reading-list: research file`), so private prose can never leak into the manifest table.
   - **Store-ID redaction check:** Verifies that rendered beads and standing-decisions text carries zero raw store IDs before writing the packet.
2. **Live read and commit verification (`Nothing checks itself`).** Reads every validated tracked file directly from disk at the verified repository checkout, checks `git rev-parse HEAD` and `git status --porcelain -- <path>`, refuses any nonexistent or untracked path (preventing hallucinated or ignored file paths from entering a packet), and marks any tracked file with uncommitted edits explicitly as `[dirty working tree]` in the manifest (or refuses with exit `3` when `--strict-clean` is set).
3. **Method text inclusion (no method text in the pack).**
   - For design-derivation kinds (`design-change`, `schema-and-rules`, `rename-or-cutover`), `assemble` reads the derivation method's text solely from `packets.toml`'s `derivation_method_file` (pinned to its repository's live git commit in the manifest). If `derivation_method_file` is unset or does not exist at its repository's `HEAD`, `packet build` and `packet assemble` **refuse with exit `3`** and state that `derivation-method`'s file must be configured before cutting a design packet. No copy or interim text of the derivation method ships in `weforge-method`.
   - For `formulation`, `assemble` omits `derivation_method_file` because `escapewheel.org/craft/`'s formulation skills supply the method.
4. **Plain-text rendering and manifest.** Writes two files:
   - `<out>/<packet-id>-packet.md`: UTF-8 plain text structured in fixed order:
     1. **Packet Header** (packet ID, UTC timestamp, kind, `dest` and `dest_public`, `pack_commit`, `binary_commit`, `city_commit`, `packets_toml_sha256`, repositories with full commit SHAs, total files/bytes/estimated tokens, provider, requested and verified selector model).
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
   - `<state-dir>/manifests/<packet-id>.json`: machine-readable manifest (schema version, packet metadata including `dest`, `dest_public`, `pack_commit`, `binary_commit`, `city_commit`, `packets_toml_sha256`, `packets_toml_clean`, `out_of_reach_readers_detected`, per-repository commits, full file list with SHA-256, bytes, estimated tokens, slice, rank, and reason).
   - If `--max-file-bytes` is exceeded (in case the Gemini app imposes a per-file upload limit `[unverified]`), splits cleanly at file boundaries into `-part1.md`, `-part2.md`, ..., repeating the manifest in Part 1 and noting part boundaries.
   - Appends one summary record to `<state-dir>/packets.jsonl` under `<state-dir>/packets.jsonl.lock`.

#### Question-kind against selection-steps matrix (`skills/packet/matrix.toml`)

Following library record 6, a small repository-agnostic TOML matrix in `skills/packet/matrix.toml` maps question kinds to required builder steps, revised as miss records accumulate. It names **no** repository (public or private) and holds **no** file list:

| Question kind | Inventory & commits | Repo reading-list pointers | Two-hop rules + enforcers | Mechanical incoming deps | ADRs & git history | Whole standing decisions & beads | Vocabulary expansion | Private allow-list context |
| --- | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| `design-change` | Required | If configured | Required | If renaming or moving | Required (target + commons) | Required | Required | Only when `--dest` is private, via `--allow-private` allow-list (exit `3` if `--dest` is public/unclassified) |
| `schema-and-rules` | Required | If configured | Required | If altering existing fields | Required | Required | Required | Only when `--dest` is private, via `--allow-private` allow-list (exit `3` if `--dest` is public/unclassified) |
| `rename-or-cutover` | Required (all public repos) | If configured | Required | **Mandatory across all public + `local_dep_scan` repos** | Required (full `Amends`/`Supersedes` chain + commit chronology) | Required (with colliding sibling epics) | Required (strings, configs, prose refs) | Only when `--dest` is private, via `--allow-private` allow-list (exit `3` if `--dest` is public/unclassified) |
| `formulation` | Required | **Mandatory** (selector reads repo's live reading list) | Required | Off | Relevant target ADRs | Required | Required | Authorized via `--allow-private` allow-list when `--dest` is private (e.g., private workings repo; exit `3` if public/unclassified) |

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

# Default-deny: EVERY repository (city rigs included) is denied for packet
# inclusion unless marked public = true here, or listed under
# [privacy.app_reachable.<repo>] with an allow-list.
# Output destination (--dest <repo>) is also classified here under default-deny:
# only [repos.<dest>] with public = false or [privacy.app_reachable.<dest>]
# counts as a private destination; public = true and unclassified names count
# as public (and refuse --allow-private with exit 3). Naming --dest never
# authorizes reading that repository's own files.
[repos.weforge-method]
path = "/path/to/src/weforge-method"
public = true

[repos.weforge-commons]
path = "/path/to/src/weforge-commons"
public = true

[repos."escapewheel.org"]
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
# incoming readers locally across its whole tracked tree and emit only a pathless notice.
# Setting public = false also classifies a private repository as a private --dest
# (without authorizing its own files to be embedded).
[repos.weforge-infra]
path = "/path/to/src/weforge-infra"
public = false
local_dep_scan = true

# Private repository partially in the Gemini app's reach. Admitted via
# --allow-private ONLY when --dest is classified as private (such as
# sigil-workings for formulation cuts, or a private repository where a design's
# spec lands); any public or unclassified --dest refuses --allow-private with
# exit 3. Non-allow-listed paths (such as AGENTS.md, plugin sources, and other
# workings' private notes) stay out of all packets and out of the selector's
# staged workspace. When not authorized for a cut (e.g., any cut whose --dest
# counts as public), local_dep_scan scans its whole tracked tree locally and
# reports only that out-of-reach readers exist.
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

- **`skills/packet/SKILL.md`** (`weforge-method.packet`): instructs the liaison on when to cut a packet (design derivations and morning formulations going to the external app; never for Babbie pinch-route hands that read live repos directly), how to invoke `gc weforge-method packet build` outside its context with the required `--dest <repo>` naming where the spec or formulation output lands, how `--allow-private` is admitted only when `--dest` is classified as private in `packets.toml` (public or unclassified destinations refuse `--allow-private` with exit `3`, and `--dest` never authorizes reading `<dest>`'s own files), how to run `packet audit`, record mid-session asks reported by the spec or the operator, log misses with `packet miss add`, file quick-fixes for recall misses, and close misses only through checked `packet miss close`.
- **`agents/liaison/prompt.template.md`**: adds one provider-agnostic bullet to `## What you do` naming `weforge-method.packet` ("You cut a design packet outside your own context, with `weforge-method.packet`, when a design session runs outside the city's host, and record any misses its review finds"). Naming no provider, model, host, or path preserves `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path` and renders the operator's decision of 2026-12-18T13:11Z without adding a new rule (under the standing decision "what the liaison renders as envoy", 2026-11-20).

#### Retiring the liaison's hand-kept morning formulation recipe

No session other than the liaison may read the liaison's private notebook (ADR 0032). The hand-kept recipe therefore retires through the liaison's own ladder (`skills/notebook/SKILL.md`, "The ladder"):

1. After `packet-builder` is merged, installed, and pinned, the liaison runs its first morning formulation through `gc weforge-method packet build --kind formulation --dest sigil-workings --repo escapewheel.org --allow-private sigil-workings ...` (this does not wait on `derivation-method`).
2. In that turn, the liaison compares the generated `manifest.json` against the items its own private notebook recipe calls for.
3. For every item the recipe included that the builder missed (if any), the liaison records a recall miss with `--source recipe-diff` (describing only the *kind* of file or public craft path, never quoting private notebook prose) and files a quick-fix in `weforge-method`, in `<city>/packets.toml`, or in `escapewheel.org/craft/` if the craft's reading list itself lacked it.
4. Once one live morning formulation runs through `packet build` with zero `recipe-diff` misses, the liaison removes the formulation-recipe note from its notebook and removes its line from `index.md` in a normal notebook commit (`repair` or `consolidation`), and tells the operator in one line that the recipe is retired.

### 3. How misses are counted and kept

#### Storage

Kept in `<city>/.gc/weforge-packet/` (configurable via `dir` in `packets.toml`), outside git, outside the public planning stores, and outside `/var/mnt/scratch/` so `weforge-close sweep` (ADR 0039) never deletes it when a change closes:

- **`packets.jsonl`**: append-only log of every packet cut (ID, UTC timestamp, slug, kind, `dest`, `dest_public`, `pack_commit`, `binary_commit`, `city_commit`, `packets_toml_sha256`, `packets_toml_clean`, repos and commit SHAs, private repo names if any, `out_of_reach_readers_detected`, file count, byte count, estimated tokens, provider, requested and verified selector model, manifest path, status).
- **`manifests/<packet-id>.json`**: exact manifest of every cut packet (`dest`, `dest_public`, `pack_commit`, `binary_commit`, `city_commit`, `packets_toml_sha256`, `packets_toml_clean`, `out_of_reach_readers_detected`, repos and commit SHAs, files, commits, digests, slices, ranks, reasons, estimated tokens), retained for post-review precision auditing and checked miss-closure reruns.
- **`misses.jsonl`**: append-only log of miss events and checked closure events (matching `weforge-policy`'s `moves.jsonl` pattern, never rewritten in place).
- **`packets/<packet-id>-packet.md`**: assembled packet files delivered to the operator (prunable after audit without losing `packets.jsonl`, `manifests/`, or `misses.jsonl`).

All appends take a `<name>.lock` file (`packets.jsonl.lock`, `misses.jsonl.lock` inside `<city>/.gc/weforge-packet/`, matching `src/capacity/routes.rs:800` and `src/policy/record.rs:125,318`) so concurrent runs cannot interleave lines.

#### Separation of recall misses and precision waste (library record, 2)

Recall misses and precision waste have different causes and remedies and are never combined into a single score:

1. **Recall misses (`kind = "recall"`):** material the packet omitted that the design or formulation needed.
   - `source = "designer-unverified"`: a claim the designer marked `[unverified]` in the spec, or an artifact the designer had to ask for mid-session. **Who records mid-session asks:** for design sessions, the packet's Scope Boundary Note asks the designer to record any mid-session asks in the spec beside `[unverified]` markers (and this design requests the same convention from `derivation-method`; `packet audit` extracts both); when the spec omits them or for morning formulations (which write no spec), **the operator tells the liaison in one line** what the app's designer asked for mid-session when returning the spec or closing the circle, and the liaison logs each ask via `packet miss add --source designer-unverified`.
   - `source = "review-missing"`: a rule, enforcing file, outside reader, or historical fact that the cross-family review against the live repository caught as missing or contradicted.
   - `source = "recipe-diff"`: an item the retiring formulation recipe carried that the builder omitted.
2. **Precision waste (`kind = "precision"`):** material the packet carried that went unused in the resulting design or formulation (`source = "unused"`). Tracked per packet as a ratio and per-slice count so noisy globs or weak ranking are visible, while keeping completeness ahead of smallness.

#### Material slicing and multi-cause tracing (library records 2 and 4)

Every miss record carries:
- `miss_id` (`miss-<YYYYMMDD>-<nnn>`) and `packet_id`;
- `material_kind`: one of `rules`, `enforcing-code`, `outside-readers`, `decision-history`, `domain-concept`, `reading-list`, `live-state`;
- `item`: repository and path (or neutral file-kind description when referring to a private working file, or `out-of-reach-reader` for a missing boundary notice);
- `causes`: one or more contributing builder steps (`scan:inventory`, `scan:rule-enforcer`, `scan:deps`, `scan:beads`, `scan:reading-list`, `select:vocabulary`, `select:judgment`, `select:matrix`, `assemble:privacy`, `config:packets`, `caller:brief`) so a multi-cause miss records every step that failed (library record, 4);
- `state`: `open` | `fixed` | `wontfix`, with verified `fix_commit` (and fix repository) and either `verified_rerun` or `verified_test` required for `fixed`.

#### The improvement loop and checked closure (library records 2, 4, and 5)

```mermaid
flowchart LR
    C["Cut packet (packet build)"] --> D["Design / formulation in app + cross-family review"]
    D --> A["Audit (packet audit --spec + operator mid-session asks + review triage)"]
    A --> M["Record recall misses & precision waste (packet miss add)"]
    M --> F["Fix rules, matrix, packets.toml, target reading list, or Rust scanner (quick-fix)"]
    F --> R["Rerun missed question on fix commit OR add passing regression test"]
    R --> X["Checked close (packet miss close verifies manifest/commit or test)"]
```

1. **Extract candidates mechanically (`packet audit <packet-id> --spec <file>`).** Parses `<file>` for every `[unverified]` marker and any mid-session asks note (printing each as a candidate `designer-unverified` recall miss) and cross-checks `<file>` against `<packet-id>`'s `manifest.json` to list manifest paths cited vs. uncited in the spec text. Because path citation is a conservative proxy (a background file may inform a design without being cited by path), the liaison reviews the uncited list before recording precision waste and never treats uncited count as grounds to drop rules or enforcers.
2. **Record confirmed misses (`packet miss add`).** After the cross-family review returns and is triaged (and after any one-line mid-session ask report from the operator), the liaison records every recall miss and the precision-waste summary.
3. **Prioritize recurring causes (`packet stats`).** `packet stats` prints per-packet recall-miss counts and precision-waste ratios, sliced by `material_kind` and ranked by recurring `causes`, plus the list of open misses. Causes that recur across packets are fixed first (library record, 4).
4. **Checked closure (`Nothing checks itself`; library records 2 and 5).** Each open recall miss is filed with the Mayor as a quick-fix under the standing decision of 2026-11-16 (for skill/rule/matrix texts, `<city>/packets.toml` configuration pointers/allow-lists, or target reading-list docs such as `escapewheel.org/craft/`) or a normal fix task (for Rust changes). A fix is treated as a hypothesis until verified; `packet miss close <miss-id> --disposition fixed --fix-commit <sha>` **refuses with exit `3`** unless one of two mechanical checks succeeds:
   - **`--verified-rerun <packet-id>`:** `weforge-packet` loads `<state-dir>/manifests/<packet-id>.json` and checks BOTH that (a) the manifest now contains the miss's recorded `item` (or `out_of_reach_readers_detected = true` for a boundary-notice miss), AND (b) `<fix-commit>` is verified as an ancestor of the rerun's recorded commit for the repository the fix belongs to (located automatically across `weforge-method`, the city repository, and the target repositories in the manifest, or named explicitly with `--fix-repo <name>`):
     - for a `weforge-method` commit: ancestor of `pack_commit`, and also ancestor of `binary_commit` if `<fix-commit>` touches `PROGRAM_PATHS`;
     - for a city-repository commit (such as `<city>/packets.toml`): ancestor of `city_commit`, with `packets_toml_clean = true`;
     - for a target-repository commit (such as `escapewheel.org/craft/`): ancestor of that repository's recorded commit in `repos`.
     This proves the rerun actually ran with the fix installed, pinned, or checked out in whichever repository holds the fix.
   - **`--verified-test <test-name>`:** applies to fixes in `weforge-method` (refuses with exit `3` if `<fix-commit>` does not belong to `weforge-method`, since a `weforge-method` test does not verify city configuration or target-repository fixes). `weforge-packet` verifies that the `weforge-method` checkout where the test runs is clean and its `HEAD` has `--fix-commit` as an ancestor, then executes `cargo test --test packet -- --exact <test-name>` (or the configured test binary), verifying that at least one test ran and passed (`0` failures).
   A correction that closes most of a class of miss is kept even when not total (library record, 5).

### 4. Its model

#### Single model authority: `capacity.toml` alone

By the standing decision of 2026-12-13 (`capacity.toml` is the one place that sets which model every kind of work runs on, with **no override outside it**), `weforge-method` ADR 0007 ("Methodology text names tiers, never models"; amended on catalog placement by ADR 0022), ADR 0001, and `tests/liaison.rs`, neither `weforge-method` nor `<city>/packets.toml` names a model, effort, or model override.

Packet selection maps to `weforge-policy`'s existing **`research`** kind (`src/policy/defaults.toml`: `tier = "middleweight"`, "Surveys and searches fan out; breadth matters more than depth"), reusing the fixed 9-kind vocabulary in `src/policy/mod.rs` rather than adding a tenth kind.

**Resolution in `weforge-packet` (strictly from `<city>/capacity.toml`):**
1. **When `<city>/capacity.toml` is in `Policy` shape (`[policy]` present):** resolve `(provider, model, effort)` directly through `src/policy/resolve.rs::resolve(table, city, "research", provider_arg, None)` (which honors any `kind = "research"` provider tie or defaults to `city.toml`'s `[workspace] provider`). Because pending moves in `moves.jsonl` are single-agent moves consumed only when `GC_ALIAS == "mayor"` (`src/policy/run.rs:49-63`, `src/policy/record.rs:1`), `weforge-packet` passes `None` and ignores pending moves so a liaison packet cut never consumes a move the Mayor queued for another `research` session.
2. **While `<city>/capacity.toml` is in today's `Groups` shape** (verified at `~/cities/weforge/capacity.toml`): read `[classes.middleweight]` directly through `src/capacity/table.rs` for the resolved provider (`--provider <name>` if passed, otherwise `city.toml`'s `[workspace] provider`, which is `claude` on Babbie). On Babbie today, `[classes.middleweight]` declares `claude = { id = "claude-sonnet-5-5", name = "Sonnet" }` and `codex = { id = "gpt-6.1-terra", name = "Terra" }`. Because `ModelName.effort` is ignored in `Groups` shape (`src/capacity/table.rs:31-33`) and `[classes.middleweight]` carries no effort entry today, `weforge-packet` passes no effort override in `Groups` shape and lets the harness's default effort apply until `capacity.toml` transitions to `Policy` shape (where `resolve` supplies the class's required `effort`).
3. **Refusal:** If `<city>/capacity.toml` cannot be read or declares no model at `middleweight` for the resolved provider, refuse to run (exit `2` for unreadable table, exit `1` for unresolved provider/tier); never fall back to a harness's saved host default.

**Why no Antigravity route or `3p` meter reader here:**
Making Antigravity a provider with model classes in `capacity.toml` and in `weforge-policy` is the work of two changes already in flight (`harness-adapter`, and `model-policy`, currently in build). Adding an Antigravity provider with model classes or a `3p` quota reader here would collide with those two changes on the same table and program. One middleweight call per packet on a provider `capacity.toml` already declares today (`claude`, or `codex` once OS-level read confinement is verified) is small and already metered by `capacity.toml`'s existing readers (`claude-oauth-usage` and `codex-session-files`), keeping selector spend visible on the capacity card and steerable by the Mayor. When `harness-adapter` and `model-policy` add Antigravity as a provider with model classes in `capacity.toml` and `weforge-policy`, `weforge-packet` follows `capacity.toml` automatically with zero changes here.

#### Harness invocation and verification (`weforge-method.harnesses`)

Every selector run follows `skills/harnesses/SKILL.md` and `skills/harnesses/codex.md`:
- Always binds stdin to `/dev/null` and bounds execution with `selector_timeout_seconds`.
- Never edits `~/.claude/settings.json` or `~/.codex/config.toml`.
- Runs inside `<staged>` alone (the confined temporary workspace containing `scan.json`, tracked public repository files at pinned `HEAD`, and copied allow-listed private files when `--dest` is classified as private), with zero `--add-dir` links to live checkouts.
- **Read confinement required on every cut:**
  - **For `claude`:** invokes `claude --print --restricted --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep" --no-session-persistence --output-format json --model <id>` inside `<staged>` (adding `--effort <effort>` in `Policy` shape, `CLAUDE_CODE_DISABLE_FAST_MODE=1` when `policy.speed == "standard"`, and `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` when `policy.second == "none"`, mirroring `src/policy/run.rs:132-137`). Verifies `selector_model_actual` from the JSON output's model field `[unverified]`. Whether `claude --restricted` follows symlinks out of a working directory is marked `[unverified]` for the plan.
  - **For `codex`:** `codex exec -s read-only --ephemeral --skip-git-repo-check -C <staged> -m <id>` (adding `-c model_reasoning_effort=<effort>` in `Policy` shape) `</dev/null`, verifying `selector_model_actual` from `codex exec`'s stderr header (`skills/harnesses/codex.md:30-34`), is **refused (exit `1`) until OS-level read confinement for `codex` is verified in the plan `[unverified]`**. Until then, the selector runs only on `claude --restricted` for every cut.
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
- **Builder invocation:** `--kind schema-and-rules --dest escapewheel.org --repo escapewheel.org`.
- **What the builder's packet must carry that the hand-cut packet left out `[unverified]`** (items drawn from the liaison's handover; note that the two Philosophy lines moved out of blockquotes were recorded in the schema spec's own design notes at `e8478c3b`, lines 205-211, with no separate review file in git):
  - *Mechanical (`--no-model`):*
    1. `escapewheel.org:craft/voice/voice.md` and `craft/voice/voice-passages.md` (rules).
    2. `escapewheel.org:tools/site/src/check.rs` (Hop 1 enforcer: `pub const REFERENCE: &str = "craft/voice/voice.md"` at line 320, and `"site/glossary.toml"` at lines 241 and 1761) and `tools/site/src/voice.rs` (Hop 1 enforcer: doc-comment reference to `craft/voice/voice.md` at line 3, enforcing `Place::Elsewhere` vs `Place::Door` vs `Place::Witness`).
    3. `escapewheel.org:site/glossary.toml`, `tools/site/src/source.rs` (Hop 1 reader: `root.join("site/glossary.toml")` at line 1426, plus `#[serde(deny_unknown_fields)]`, `Essay::parent()`, `PartFacts::aspect()`, `Term::anchor()`), and `tools/site/src/glossary.rs` (Hop 2 module/symbol companion to `site/glossary.toml`: `LINEAGES`, `shaped()`, `seal()`, imported and called by `check.rs`, with `seal()` called by `main.rs:80`).
    4. Whole standing-decisions record (store IDs redacted) and target/commons ADRs.
  - *Judgment (counted separately):*
    5. Related destination sources discovered from the question and vocabulary: `site/wheel/0-hub.toml`, `site/copy/philosophy.md`, and other domain/entry schema files relevant to the projection.
- **Builder steps proved:** `scan:rule-enforcer` (Hop 1 path references + Hop 2 module/symbol companion pairing `site/glossary.toml` with `glossary.rs`), `select:matrix` (`schema-and-rules`), and `select:vocabulary`.

### Case 2: `wheel-architecture` (2026-12-16, `escapewheel.org`, public design packet)

- **Question as put:** Separate `escapewheel.org`'s evolving Map (stations in mutable traversal order addressed by stable slugs with derived `№ n`) from its immutable chronological Thread (cast workings with permanent `#k` at `/entries/<face>/`), replace binary two-strand `[[set]]` passes with single-tradition `[[pass]]` passes across three tracks (Clearing, Charging, Third Force), publish `/wheel/thread/`, replace ADR 0014's 17:23Z limit (operator's word per correction and observation freeze, termed the per-entry gate in ADR 0036) with change-warranted editing, and migrate `sigil-workings` folders to unnumbered station-slug directories carrying `thread` in `working.toml`.
- **Historical pre-design commit:** `escapewheel.org` at `e38e9563` (authored 2026-12-16T15:14Z, the last commit authored before `bb8f1529`, "File the Wheel Map and Thread design", authored 2026-12-16T18:00Z; `8442954b`, authored 2026-12-16T20:45Z, is `bb8f1529`'s git parent only by rebase; exact hand-cut commit `[unverified]` until confirmed from the liaison's records).
- **Builder invocation (public-destination design packet; `--dest escapewheel.org` is `public = true`, so `--allow-private` is refused with exit `3`):** `--kind rename-or-cutover --dest escapewheel.org --repo escapewheel.org --rename '[[set' --rename 'facts.number' --rename 'seq' --rename 'strand' --rename '/entries/' --rename '/wheel/stations/' --rename 'working.toml'`.
- **What the builder's packet must carry that the hand-cut packet left out `[unverified]`** (items drawn from the liaison's handover; `wheel-architecture`'s spec was committed once already amended at `bb8f1529` with no separate review file in git):
  - *Mechanical (`--no-model`):*
    1. **The intake tool:** `escapewheel.org:tools/take-entry.sh` (which enforces the `[0-9]+-...` numbered working-folder regex at line 9), `tools/test/test-take-entry.sh`, and `docs/new-entry.md`.
    2. **Song release and packages:** `escapewheel.org:tools/song-release/src/` (`feed.rs`, `site.rs`, `run.rs`, `working.rs`, `decide.rs`, `package.rs`, `ledger.rs`, `entry.rs` `[unverified]` exact internal lines) and `tools/take-release.sh`.
    3. **Other public consumers of numbered paths:** `escapewheel.org:tools/starter-kit/src/album.rs` and `escapewheel.org:tools/course/src/` (`author.rs`, `reader.rs`, etc. `[unverified]` exact internal lines), plus `escapewheel.org:craft/skills/` (`circle-opening`, `circle-closing`, `archetypal-invocation`, `archetypal-correspondences`, `pujie-sigils`, `suno-sigils`, and `craft/skills/archetypal-invocation/references/youtube-package.md`).
    4. **Out-of-reach private readers detected locally, withheld from the packet:** Because `--dest escapewheel.org` is classified `public = true` (the spec lands in public text), `--allow-private` is refused with exit `3`, so `sigil-workings` (its working files, `AGENTS.md`, and the keeper plugin's sources at `.agents/plugins/keeper/`) and `weforge-infra` stay **out** of this public design packet. Because `sigil-workings` is not authorized for this cut, `scan:deps` scans its **whole tracked tree** locally under `local_dep_scan = true` (catching readers in `working.toml` as well as `AGENTS.md` and `.agents/plugins/keeper/`), and the assembled packet's Scope Boundary Note states **only** that incoming readers exist outside the packet's reach (with zero private paths, zero file names, and zero contents), alerting the designer to mark that boundary `[unverified]` for the live cross-family review to cover.
    5. **Real decision history preventing a false ADR context:** `escapewheel.org:docs/adr/` records being superseded or amended in part (`0005`, `0008`, `0013`, `0014` with its actual 2026-12-02 17:23Z and 2026-12-05 decisions, `0017`, `0019`, `0027`, `0029`) plus real git chronology of entry publications.
    6. **Public packaging consumer notice:** `pentaxis93-nix-config` where `song-release` is packaged (verified in `escapewheel.org/docs/song-release.md:25-29` and `docs/superpowers/plans/2026-12-16-wheel-architecture.md:80`: `modules/song-release.nix` and `modules/song-release/package.nix`, exact file lines `[unverified]`).
  - *Judgment (counted separately):*
    7. Indirect prose, template, CSS, or configuration references to numbered station addresses or two-strand terminology not caught by literal token grep, plus `extra_dep_patterns` discovered during vocabulary expansion.
- **Builder steps proved:** `scan:deps` (mechanical cross-repository incoming dependencies + full-tree local-only out-of-reach reader notice on unauthorized `app_reachable` and `public = false` repos, library record 3), `scan:beads` + ADR chain following, `assemble:privacy` (default deny and public-destination refusal keeping `sigil-workings` and `weforge-infra` out of a design packet whose spec lands in a public repository), and `select:vocabulary`.

### Case 3: Crafting circle morning formulation (2026-12-17, `escapewheel.org` + `sigil-workings`)

- **Question as put:** Cut the morning formulation packet for the Gemini app for the crafting circle's next casting on the Wheel, following `escapewheel.org/craft/`'s formulation procedure and the standing decisions on which casting comes next.
- **Historical pre-formulation commits:** `escapewheel.org` at `bba3cf5a` (2026-12-17T06:23Z, which published Camber as `entries/8-camber/`, or its parent `66322cb4` at 2026-12-17T00:11Z) and `sigil-workings` at its pre-formulation commit (the plan takes `sigil-workings`'s commits from the liaison's records; exact commit pair `[unverified]` until confirmed from the liaison's records).
- **Builder invocation (private-destination formulation packet; `--dest sigil-workings` is classified private via `[privacy.app_reachable.sigil-workings]`):** `--kind formulation --dest sigil-workings --repo escapewheel.org --allow-private sigil-workings`.
- **What the builder's packet must carry that the hand-cut packet left out `[unverified]`:**
  - *Mechanical (`--no-model`):*
    1. **Reading-list entry-point documents from `escapewheel.org/craft/`** attached via `packets.toml`: `craft/docs/workflows.md`, `craft/skills/circle-opening/SKILL.md`, `craft/skills/archetypal-invocation/SKILL.md`, and `craft/skills/archetypal-invocation/references/placement.md`.
    2. **Voice rules and whole standing-decisions record** (including the standing decisions on circle sequence, next casting, and casting rules, with store IDs redacted).
    3. **Privacy boundary enforcement on staged workspace and assembly:** only allow-listed tracked files from `sigil-workings` enter the staged workspace (`research/**`, `workings/*/working.toml`, unpublished workings' permitted `entry/` files, and `intent.md` where permitted); other workings' private notes (`formulation-insights.md`, `crafting-notes.md`, `song-notes.md`, `placement-notes.md`, `notes/`, `interviews/`, `private-field-notes.md`), `sigil-workings/AGENTS.md`, and `.agents/plugins/keeper/` never enter the staged workspace or packet; private items carry templated slice-and-kind reasons only.
  - *Judgment (reading `escapewheel.org/craft/`'s live prose reading list, counted separately):*
    4. **The destination graph** named by `craft/docs/workflows.md` and `placement.md`: `escapewheel.org:entries/*/entry.toml`, `escapewheel.org:site/wheel/[0-9]*-*.toml`, `escapewheel.org:site/copy/philosophy.toml`, `escapewheel.org:site/glossary.toml`, and `sigil-workings:workings/*/entry/placement.toml`.
    5. **The Morphology of published entries** named by `archetypal-invocation/SKILL.md` (hidden from the rendered site by ADR 0031): every `escapewheel.org:entries/*/crafting.md`.
    6. **Camber and recent/unpublished workings:** Camber's `working.toml` was laid on 2026-12-14 and Camber was published in `escapewheel.org` at `bba3cf5a` on 2026-12-17T06:23Z (`entries/8-camber/`); its draft in `sigil-workings` was retired later that morning (the plan takes `sigil-workings`'s commits from the liaison's records). At `bba3cf5a` and the pre-formulation `sigil-workings` commit confirmed from the liaison's records, the packet carries every published entry in `escapewheel.org:entries/*/` (including `entries/8-camber/` and its `crafting.md`) AND every working in `sigil-workings:workings/*/` whose `working.toml` stage is not `published` (permitted draft files only).
    7. **The rest of the craft's live formulation reading list:** `craft/skills/archetypal-correspondences/SKILL.md`, `craft/skills/archetypal-invocation/references/site_entry_standard.md`, `craft/voice/voice.md`, `craft/voice/voice-passages.md`, the Wheel index/method/glossary/tag index sources (`site/copy/door.md`, `site/copy/method.md`, `site/wheel/*.md`, `site/glossary.toml`, `site/tags.toml`), and `sigil-workings/research/*`.
- **Builder steps proved:** `scan:reading-list` (attaching the single live list from `escapewheel.org/craft/` with no copy in the pack), `select:judgment` (resolving the craft's prose list), and `assemble:privacy` (confined staging, path allow-list, `circle-opening` stage boundary, and templated private reasons).

## Tests

Following the operator's standing decision of 2026-11-19, tests check machinery, invariants, privacy enforcement, manifest integrity, mechanical discovery, and pointers, and never freeze prose wording of `skills/packet/SKILL.md`, `selection-rules.md`, or `agents/liaison/prompt.template.md`.

1. **Deterministic unit and integration tests (`tests/packet.rs`, using synthetic temporary git repositories, `--no-model`, and `weforge-test-double`, all running inside `nix flake check`):**
   - **Scan, two-hop rule-enforcer pairing, and whole standing-decisions carrying:** verifies `packet scan` records exact `HEAD` SHAs (including `city_commit` and `packets_toml_sha256`), detects dirty files, pairs rule documents via both Hop 1 (literal path/comment reference) and Hop 2 (sibling module/symbol companion, mimicking `site/glossary.toml` -> `check.rs` -> `glossary.rs`), follows ADR `Amends`/`Supersedes` chains, and carries the entire standing-decisions bead verbatim (including additive comments, withdrawals, and headerless decisions) with zero raw store IDs remaining.
   - **Mechanical incoming dependencies (`packet deps`) and local out-of-reach detection:** creates multi-repo fixtures mimicking an intake script, a sibling Rust crate, a public packaging repo, a `local_dep_scan = true` `public = false` repo, and a `local_dep_scan = true` `app_reachable` repo referencing renamed tokens both inside its allow-listed paths (such as `workings/*/working.toml`) and outside them; verifies `packet deps` returns every public incoming reader deterministically, scans the whole tracked tree of an unauthorized `app_reachable` repo locally (catching hits inside its allow-listed paths on a public-destination cut or any cut omitting `--allow-private`), emits zero paths or contents from any out-of-reach repo into `scan.json` or the packet, and sets `out_of_reach_readers_detected = true` with the pathless Scope Boundary Note.
   - **Default-deny tracked-file privacy gate, destination visibility gate, allow-list, confined workspace staging, and templated reasons:** verifies `assemble`, `scan`, and `build` (and `deps` when `--allow-private` is passed) exit `3` and write no packet when (a) `--allow-private` is passed with `--dest` classified `public = true` or unclassified in `packets.toml` (default-deny: unclassified counts as public, tested across design kinds and `formulation` alike, as well as `deps` omitting `--dest`), or when `selection.json`'s recorded `dest` disagrees with `--dest`, (b) any repo (including a city rig, or a private `--dest` repository itself not listed under `[privacy.app_reachable]`) is not marked `public = true` and not authorized via `[privacy.app_reachable]` + `--allow-private` on a private-destination cut, (c) any path in a public or private repo is untracked or ignored (not in `git ls-files` at the recorded `HEAD` commit), (d) a path in an `app_reachable` repo falls outside its `allow` list (such as `AGENTS.md`, a plugin source, or another working's private notes), (e) any path hits `never_include`, the liaison's notebook, or built-in secret patterns, or (f) rendered beads contain a raw store ID. Verifies that a design kind (`design-change`, `schema-and-rules`, `rename-or-cutover`) whose `--dest` is classified private in `packets.toml` (`public = false` or `[privacy.app_reachable.<dest>]`) with `--allow-private <app-reachable-repo>` **succeeds** in carrying only that repository's allow-listed tracked files (still enforcing `git ls-files`, path allow-list, `circle-opening` stage boundary, confined workspace staging, templated reasons, and excluding `<dest>`'s own non-public files unless separately authorized). Verifies the staged selector workspace contains only tracked files at pinned `HEAD` for public repos (zero ignored directories or symlinks, zero `--add-dir` to live checkouts) and copies of allow-listed private files only (never symlinks into the private checkout), and verifies private manifest entries carry deterministic slice-and-kind templated reasons rather than selector free text.
   - **No method text in pack (refusal when unset):** verifies `build` and `assemble` exit `3` for every design kind (`design-change`, `schema-and-rules`, `rename-or-cutover`) when `derivation_method_file` is unset or missing at `HEAD`, succeed for `formulation` without `derivation_method_file`, and embed a configured fixture `derivation_method_file` verbatim with its commit SHA for design kinds.
   - **Glob expansion and reading-list pointer attachment:** verifies `scan` attaches configured `reading_lists` entry points from `packets.toml`, and `assemble` expands globs returned in `selection.json` against live `HEAD` while filtering every expanded path through `git ls-files` and the privacy allow-list.
   - **Model resolution from `capacity.toml` and harness wrapper (with `weforge-test-double`):** verifies `weforge-packet` resolves `research` (`middleweight`) from `capacity.toml` in both `Policy` shape (ignoring pending moves in `moves.jsonl`, passing `effort`, setting `CLAUDE_CODE_DISABLE_FAST_MODE=1` iff `policy.speed == "standard"` and `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` iff `policy.second == "none"`) and legacy `Groups` shape (passing no effort override), refuses any model override outside `capacity.toml`, passes stdin from `/dev/null`, invokes `claude --restricted --strict-mcp-config --permission-mode plan --tools "Read,Glob,Grep"` inside `<staged>` with no `--add-dir`, refuses `codex` (exit `1`) while OS-level read confinement is unverified, reads back `selector_model_actual`, and flags/exits `1` on mismatch under `--strict-model`.
   - **Miss ledger, audit, checked closure across all fix repositories, and stats:** verifies `packet audit` extracts `[unverified]` markers and mid-session asks and reports cited vs. uncited manifest paths without mixing recall and precision; verifies `packet miss add` records multi-cause steps (including `config:packets`) and fixed `material_kind` values; verifies `packet miss close --disposition fixed` **refuses (exit `3`)** unless either (a) the named rerun's manifest contains the miss's item and `--fix-commit` is an ancestor of the fix's recorded repository commit (`pack_commit` plus `binary_commit` for `PROGRAM_PATHS` changes in `weforge-method`, `city_commit` with clean `packets.toml` for city config fixes, or `repos[<name>].commit` for target-repo fixes), or (b) `--verified-test` runs on a clean `weforge-method` checkout at or after `--fix-commit` and passes at least one matching test; verifies `packet stats` slices by `material_kind` and ranks recurring causes first.
2. **Pack, version, skill, and liaison tests (`tests/version.rs`, `tests/skills.rs`, `tests/liaison.rs`, `tests/pack.rs`, `tests/links.rs`):**
   - `tests/version.rs`: update `PROGRAMS` from `21` to `22` adding `weforge-packet`, verifying `weforge-packet --version` prints `weforge-packet <commit> <version>\n`.
   - `tests/pack.rs::the_documents_name_every_program_the_package_installs` passes with `weforge-packet` in `README.md`, `docs/delivery.md` (including its `command -v` line), and `Cargo.toml`.
   - `tests/skills.rs`: `every_skill_has_a_front_matter_naming_it` and `no_skill_names_the_plugin` pass with `skills/packet/SKILL.md`.
   - `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path` passes with the new pointer bullet in `agents/liaison/prompt.template.md`.
   - Command wrapper test verifying `commands/packet/run.sh` invokes `weforge-packet` with `WEFORGE_PACK_DIR` set and `commands/packet/help.md` documents every subcommand and exit code.
   - Full `nix flake check` (running `cargo test -- --include-ignored` with `bd` and Dolt on `PATH`, plus `python-bound` and `pins`).
3. **Historical acceptance suite (run on Babbie in Part 2 at the pre-design commits confirmed from the liaison's records):**
   - Runs `gc weforge-method packet build` (both `--no-model` for mechanical assertions and live for judgment assertions, counted apart) against temporary detached worktrees checked out at each specimen's pre-design commit (`4d7b1dff` for Case 1, `e38e9563` / confirmed commit for Case 2, and `bba3cf5a` plus the pre-formulation `sigil-workings` commit taken from the liaison's records for Case 3), asserting every required mechanical item, counting judgment items separately, verifying `selector_model_actual` in `packets.jsonl`, and confirming zero private-path, private-prose, or store-ID leakage.

## The records

1. **One new ADR in `weforge-method/docs/adr/`** (next free number after `0045` and any in-flight `crossing-discipline`/`crossing-topology` ADRs `[unverified]`): Proposed, recording why packet cutting lives in `weforge-method` as a Rust program plus pack skill (`weforge-packet`, `weforge-method.packet`), the split between deterministic mechanics and `capacity.toml`-resolved middleweight judgment, default-deny tracked-file and path-allow-list privacy gating (gating `--allow-private` by output destination via required `--dest` checked against `packets.toml` with unclassified destinations defaulting to public and `--dest` never authorizing reads of `<dest>` itself, confined tracked-file selector staging on read-confined harnesses, and pathless out-of-reach reader notices), keeping reading lists and the derivation method in their single homes with zero copies in the pack, carrying the standing-decisions record whole with store IDs redacted, and checked miss closure across pack, city, and target repositories. Records declined alternatives (`weforge-internal` as private home, cutting inside the liaison's Claude context, LLM-only selection without mechanical dependency search, interim method copy in the pack, model overrides in `packets.toml`, gating private material by packet kind rather than output destination, copying repository reading lists, parsing newest-per-kind standing decisions, mixing recall and precision counts). Names no model or version (ADR 0001).
2. **Pack documentation updates in `weforge-method`:**
   - `README.md`: add `weforge-packet` to the program list (twenty-two programs) and describe `gc weforge-method packet` and `weforge-method.packet`.
   - `docs/roadmap.md`: add packet cutting to `## Current capabilities`.
   - `docs/delivery.md`: update `"twenty-one"` (line 4) to `"twenty-two"`, add `weforge-packet` to the program list (lines 10-16), and add `weforge-packet` to the `command -v` verification line (verified enforced by `tests/pack.rs:226-258`).
   - `skills/README.md`: add `weforge-method.packet` to the skills table and install list.
3. **No changes to `weforge-commons` ADRs, `escapewheel.org`, or standing decisions.** This change works within existing `weforge-commons` ADRs (`0003`, `0012`, `0014`, `0036`, `0037`, `0040`), leaves `escapewheel.org/craft/`'s prose reading list untouched as its single home, and changes no standing decision.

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
   - Add `~/cities/weforge/packets.toml` configuring state/output dirs, public/private repo classifications (quoting `[repos."escapewheel.org"]` and `[repos."escapewheel.org".reading_lists]`), `local_dep_scan = true` on out-of-reach repos, and `[privacy.app_reachable.sigil-workings]` with its path allow-list (and zero model keys).
   - Run Case 3 historical acceptance at the pre-formulation commits confirmed from the liaison's records.
   - Liaison cuts its first live morning formulation via `gc weforge-method packet build --kind formulation --dest sigil-workings`, compares against its private notebook recipe, logs and fixes any `recipe-diff` miss, and retires the notebook recipe under ADR 0032's ladder.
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

| # | Finding | Resolution in the first revision |
| --- | --- | --- |
| 1 | Blocking: interim derivation-method file in the pack duplicates the method's single home | Removed `derivation-method-interim.md` completely; design kinds read `derivation_method_file` alone and exit `3` until configured; split Part 2 so Part 1 and Case 3 / formulation proceed immediately while Part 2b (Cases 1-2 and design kinds) depends on `derivation-method`'s merge. |
| 2 | Blocking: `packets.toml [selector]` overrides `capacity.toml`, breaking the single-place decision and promising an impossible hand-over | Removed all model/harness/fallback keys from `packets.toml`; resolve `research` (`middleweight`) solely from `capacity.toml` on a provider it declares today (`claude` or `codex`), adding no Antigravity route while `harness-adapter` and `model-policy` are in flight; restored "no override outside it" to Decision #6. |
| 3 | Blocking: privacy gate authorized `sigil-workings` whole, let selector read past `circle-opening`'s boundary, let free-text reasons leak, and left rig defaults undefined | Rebuilt gate as default-deny for every repo (rigs included) unless `public = true`; added per-repo path allow-lists (`sigil-workings` limited to permitted working files + `research/`, keeping `AGENTS.md` and plugins out of design packets); staged confined selector workspaces (`claude --restricted`, no shell); templated private reasons by slice and kind; added `local_dep_scan = true` so out-of-reach readers are seen locally and reported only as a pathless, contentless boundary notice. |
| 4 | Should-fix: Decision #1 attributed the liaison's handover charge and Import-code test to the operator's 13:11Z decision | Restricted Decision #1 strictly to "open this change" with its recorded reason; cited the charge, "What must be true", and the Import-code test separately as the liaison's handover of 13:13Z. |
| 5 | Should-fix: Decision #11 cited a 2026-12-03 standing decision withdrawn ten minutes later | Replaced the withdrawn citation with the library skill (`pentaxis93-library` `skills/library/SKILL.md`, "What may leave the library"). |
| 6 | Should-fix: specimen tests ran at today's post-design commits (`f19b708d` / live `HEAD`) and mixed mechanics with LLM judgment | Pinned specimen acceptance runs to pre-design commits (`4d7b1dff`, `e38e9563` / confirmed commit, and `bba3cf5a` plus the `sigil-workings` commit taken from the liaison's records); split deterministic `--no-model` fixture tests from separately counted judgment items. |
| 7 | Should-fix: Camber's date was wrong, Case 1 credited a nonexistent review for the Philosophy lines, and "left out" lists were unverified against hand-cut packets | Corrected Camber (laid 2026-12-14, published 2026-12-17T06:23Z at `bba3cf5a`); corrected Case 1's history (Philosophy lines were in the spec at `e8478c3b`, no review file); marked each "left out" list `[unverified]` and noted the liaison supplies the hand-cut packets and gaps at planning time. |
| 8 | Should-fix: formulation reading list was copied into the pack, named a private repo, and already diverged from `escapewheel.org/craft/` | Removed every copy of the list from `weforge-method` and `packets.toml` (keeping only document entry-point pointers in `packets.toml`); chose selector reading of the live prose in `escapewheel.org/craft/` (with mechanical glob expansion) and explained why; dropped `formulation-insights.md` from reads and restored `site/tags.toml`. |
| 9 | Should-fix: newest-per-kind standing-decisions parsing drops additive decisions, withdrawals, and headerless decisions | Replaced parser with carrying the standing-decisions bead whole, with store IDs redacted. |
| 10 | Should-fix: `miss close` stored an unchecked string, and nobody was named to record mid-session asks | Made `miss close --disposition fixed` exit `3` unless verified against the rerun manifest + installed/pinned `--fix-commit` or a passing `--verified-test`; named the spec's mid-session asks list and a one-line operator report to the liaison as the record of mid-session asks. |
| 11 | Should-fix: "Answered from silence" omitted thirteen design choices and the CLI synopsis lacked three flags | Added all omitted choices (plus this revision's new choices) to `## Answered from silence` and added `--strict-clean`, `--strict-model`, `--symbol`, `--provider`, and `--active-working` to the CLI synopsis. |
| 12 | Should-fix: Antigravity `3p` spend was invisible to `weforge-capacity` | Dissolved by the triage change on finding 2: running on a provider `capacity.toml` declares today (`claude` or `codex`) is already metered by existing readers, with no `3p` reader added. |
| 13 | Should-fix: public spec named three private source files in `sigil-workings` | Removed the three file names everywhere; referred only to the public directory path `.agents/plugins/keeper/` and excluded those sources from design packets. |
| 14 | Minor: Decisions #2, #3, and #9 widened or dropped source clauses, and the 2026-11-20 envoy-rendering decision was missing | Restored Decision #2's pinch condition and dropped the brief's wording; attributed ADR 0036's mirror note as a parenthetical to the liaison's 08:43Z correction; narrowed Decision #9 from "city machinery" to "a text of the city's"; added Decision #10 ("what the liaison renders as envoy", 2026-11-20). |
| 15 | Minor: path-only rule-enforcer pairing would miss `glossary.rs` and misstate where `site/glossary.toml` and `voice.md` are read | Upgraded `scan:rule-enforcer` to two-hop pairing (Hop 1 literal path/comment reference + Hop 2 sibling module/symbol companion) and corrected the `source.rs`, `check.rs`, `voice.rs`, and `glossary.rs` citations. |
| 16 | Minor: inexact ADR citations and glosses (ADR 0007, commons ADR 0014, unqualified ADR 0040, ADR 0014 vs 0036 "per-entry gate", "amended whole") | Quoted `weforge-method` ADR 0007 and `weforge-commons` ADR 0014 accurately; qualified `weforge-method` ADR 0040 vs `weforge-commons` ADR 0040; attributed "per-entry gate" to `escapewheel.org` ADR 0036; changed "amended whole" to "amended in part". |
| 17 | Minor: inexact pack claims (`weforge-policy` exit 3, lock file name `lock`, `.gc/weforge-liaison/` as ledger, `weforge-pin` 10-minute / `route-audit` nuance) | Cited `weforge-item` alone for exit `3`; switched to `<name>.lock` files matching `weforge-capacity` and `weforge-policy`; described `.gc/weforge-liaison/` accurately as a beads store; qualified `weforge-pin` timing (when no undeployed `PROGRAM_PATHS` sits on `main`) and noted Part 1's `agents/` edit opens a `route-audit`. |
| 18 | Minor: missed `tests/version.rs` (`21` -> `22`) and `docs/delivery.md:4`, misattributed em-dash rule, marked verified `song-release` packaging `[unverified]`, misstated `youtube-package.md` path, and listed `CONTRIBUTING.md` for `escapewheel.org` | Added `tests/version.rs` (`22` programs, `--version`) and `docs/delivery.md:4` (`twenty-one` -> `twenty-two`) to Tests and Records; attributed the no-em-dash rule to plan Global Constraints and `tests/pack.rs`; verified `song-release` packaging from `docs/song-release.md:25-29`; fixed `craft/skills/archetypal-invocation/references/youtube-package.md`; qualified `CONTRIBUTING.md` as "when present". |

### The second review

Reviewed a second time on 2026-12-18 at `f2d6ce9b` by a model of another family (Claude Opus 5.5 through Claude Code, verified on every step of its transcript) against the live checkouts, finding all eighteen first-review findings answered and raising twelve new findings (4 should-fix, 8 minor), plus noting six `sigil-workings` commit hashes that could be dropped in favor of the liaison's records:

| # | Finding | Resolution in this revision |
| --- | --- | --- |
| N1 | Should-fix: selector confinement and public gate admitted untracked and ignored files of public repositories, and `codex` ran unconfined on public cuts | Stage every public repo as its tracked files at pinned `HEAD` (never `--add-dir` on live checkouts), make `assemble` refuse any path not in `git ls-files` at `HEAD`, require read confinement on every cut (running on `claude --restricted` and refusing `codex` until OS-level read confinement is verified), and mark whether `--restricted` follows symlinks `[unverified]`. |
| N2 | Should-fix: checked closure could not pass for fixes outside `weforge-method` (`packets.toml` or target reading-list repos) | Recorded `city_commit`, `packets_toml_sha256`, and `packets_toml_clean` in manifests and `packets.jsonl`, updated `miss close --verified-rerun` check (b) to verify `--fix-commit` against the fix's own recorded repository commit (pack/binary, city, or target repo), named `packets.toml` as a fix site, and added `config:packets` to `causes`. |
| N3 | Should-fix: Policy-shape resolution claimed to honor tier moves while passing `None` | Dropped the claim and stated that the selector passes `None` and ignores pending single-agent moves in `moves.jsonl` (matching `src/policy/run.rs:49-63` for non-mayor callers so a liaison cut never consumes a Mayor move). |
| N4 | Should-fix: local out-of-reach scan missed allow-listed paths of an `app_reachable` repo not authorized for the cut | Scanned the whole tracked tree locally for any unauthorized `app_reachable` repo with `local_dep_scan = true` (including allow-listed working files on design packets) and added a fixture for that case to `tests/packet.rs`. |
| N5 | Minor: `packets.toml` example left `[repos.escapewheel.org]` unquoted | Quoted `[repos."escapewheel.org"]` in both headers in the `packets.toml` example and Part 2a. |
| N6 | Minor: Groups-shape effort fell to host default, and Policy-shape env vars misstated `src/policy/run.rs:132-137` conditions | Stated that `Groups` shape passes no effort override (`ModelName.effort` is ignored in `Groups` shape, `src/capacity/table.rs:31-33`) so harness default applies until `Policy` shape, added it to "Answered from silence", and mirrored `policy.speed == "standard"` and `policy.second == "none"` exactly. |
| N7 | Minor: Decisions 6, 10, and 12 said more or less than their sources | Restored Decision 10's three-case consult limit verbatim in substance from the 2026-11-20 standing decision, quoted Decision 6's reason ("model choices tonight looked almost randomized") without adding "without one table", and attributed "names no store IDs" in Decision 12 to `weforge-commons` ADR 0012 (ADR 0008 / `CONTRIBUTING.md`). |
| N8 | Minor: Case 2's provisional pre-design commit `8442954b` was authored after the design | Led with `e38e9563` (2026-12-16T15:14Z, last commit authored before `bb8f1529`), noting `8442954b` is its git parent only by rebase, with both still `[unverified]` until confirmed from the liaison's records. |
| N9 | Minor: Hop 2 example misstated `source.rs` and `check.rs` imports of `glossary` | Corrected Hop 2 and Case 1: `check.rs:11` imports `crate::glossary` and calls `LINEAGES`, `readings_answered`, `normal`, and `rules`; `source.rs:1341` mentions `glossary::LINEAGES` only in a doc comment; `main.rs:80` calls `glossary::seal`. |
| N10 | Minor: five new first-revision choices were missing from "Answered from silence", and `--verified-test` was not tied to `--fix-commit` | Added all five omitted choices (plus every choice new in this revision) to "Answered from silence", and required `--verified-test` to run on a clean `weforge-method` checkout whose `HEAD` has `--fix-commit` as an ancestor. |
| N11 | Minor: matrix and skill disagreed on `--allow-private` in design packets | Resolved in the second revision by making design kinds refuse `--allow-private`, then changed by the liaison's triage of the second review: whether a cut may carry allow-listed private working files turns on where its output lands (required `--dest <repo>` checked against `packets.toml`, with unclassified destinations counting as public and `--dest` never authorizing reads of `<dest>` itself), not on its kind. Public-destination cuts refuse `--allow-private` (exit `3`); private-destination cuts (formulations targeting the private workings repository, or designs whose spec lands in a private repository, such as a craft design whose spec lands in a private repository) may carry allow-listed working files. Reason: the charge admits private material wherever the operator put it in reach; the only danger is its passage into public text, and that is decided by the output's destination. |
| N12 | Minor: six small inexact phrases (`model-policy` in build, Antigravity provider with model classes, ADR 0007 vs 0022, four circle documents, `orders/pin.toml:14` / `PROGRAM_PATHS`, `derivation-method` mid-session asks) | Corrected all six phrases against the live files and triage. |
| Note | Public text: six `sigil-workings` commit hashes | Removed all six `sigil-workings` commit hashes from the spec; stated that the plan takes `sigil-workings`'s commits from the liaison's records. |

## Answered from silence

Every design choice where no operator decision spoke, with its reason:

1. **Home in `weforge-method` rather than `weforge-internal` or a new repository.** Matches `weforge-commons` ADR 0003 and `weforge-method` ADR 0019/0029/0044: the liaison's skills, commands, and Rust programs already live in `weforge-method`, and keeping city paths and private allow-lists in `<city>/packets.toml` keeps the pack wholly public and reusable.
2. **Splitting mechanics (`weforge-packet` Rust binary) from judgment (read-only selector CLI) via `scan.json` and `selection.json`.** Derived from `weforge-commons` ADR 0014 (Rust for programs), the handover's charge ("judgment at a Sonnet-class tier, or whatever proves enough, and the mechanics by a tool"), and library record 3 (mechanical dependency calculation vs. model judgment for indirect references); also allows deterministic `--no-model` tests in `nix flake check`.
3. **The four question kinds (`design-change`, `schema-and-rules`, `rename-or-cutover`, `formulation`) and the contents of `skills/packet/matrix.toml`.** Library record 6 suggests the matrix form; these four kinds cover every design and formulation workflow observed in WeForge's drift record while keeping `matrix.toml` wholly repository-agnostic and evolvable via quick-fix.
4. **The eight slices (`reading-list`, `rules`, `enforcing-code`, `changed-target`, `outside-readers`, `decision-history`, `domain-concept`, `live-state`) and the `1`-to-`4` rank scale.** Gives the designer a predictable reading order (governing rules and enforcers ahead of targets, readers, history, and background) and gives `packet audit` and `packet stats` clean buckets without inventing arbitrary weights (library records 1 and 2).
5. **`<city>/packets.toml` as a new city configuration file (paths, reading-list pointers, and privacy rules only).** Follows the precedent of `<city>/capacity.toml` for city-local tables tracked in the city repo rather than the public pack, while leaving all model selection in `capacity.toml` alone.
6. **Default-deny repository gating with explicit `public = true`, tracked-file-only assembly (`git ls-files` at `HEAD`), destination-based gating of `--allow-private` via required `--dest <repo>` (with unclassified destinations counting as public and `--dest` never authorizing reads of `<dest>` itself), per-repository path allow-lists under `[privacy.app_reachable.<repo>]`, `--active-working`, and full-tree `local_dep_scan = true` on unauthorized `app_reachable` and `public = false` repositories.** Set by the liaison's triage of the second review: the charge admits private material wherever the operator put it in reach, and the only danger is its passage into public text, which is decided by where the cut's output lands rather than by the packet's kind. Requiring `--dest <repo>` checked against `packets.toml` under default-deny (private only if `[repos.<dest>]` has `public = false` or `[privacy.app_reachable.<dest>]` is declared; `public = true` and unclassified destinations count as public) refuses `--allow-private` (exit `3`) whenever the output lands in public text while admitting allow-listed working files when the output stays private (formulations landing in the private workings repository, or designs whose spec lands in a private repository, such as a craft design whose spec lands in a private repository); refusing paths absent from `git ls-files` at `HEAD` keeps ignored files and symlinks in live checkouts out of every packet; scanning the whole tracked tree of unauthorized `app_reachable` repositories locally ensures `rename-or-cutover` cuts still detect out-of-reach readers (emitting only a pathless, contentless notice).
7. **Confining the selector to a temporary staged workspace (populated with tracked public files at pinned `HEAD` rather than `--add-dir` on live checkouts, plus copied allow-listed private files on private-destination cuts), requiring read confinement on every cut (running on `claude --restricted` and refusing `codex` until OS-level read confinement is verified), and using `selection.json`'s optional `extra_dep_patterns` instead of giving the selector shell access to `packet deps`.** Live public checkouts contain ignored links to private pack caches, and `codex -s read-only` does not restrict host reads, so staging tracked files at `HEAD` and refusing unconfined harnesses enforces both the public boundary and `circle-opening`'s read boundary on every cut while post-selector Rust `deps` preserves mechanical cross-repo coverage.
8. **Reading `escapewheel.org/craft/`'s formulation reading list as live prose through the selector (with four document entry-point pointers in `packets.toml` rather than `workflows.md` alone) instead of replacing the craft's prose with a machine-readable file.** Preserves one list in one home with zero copy, avoids rewriting four active circle documents in `escapewheel.org`, and keeps this change in one repository; naming all four entry-point documents (`workflows.md`, `circle-opening/SKILL.md`, `archetypal-invocation/SKILL.md`, and `placement.md`) ensures Stage 1 attaches the read boundary and placement gathering rules mechanically even under `--no-model` without relying on the selector to chase links first. Revisable later if miss logs show prose-reading drift.
9. **Carrying the standing-decisions bead whole with store IDs redacted rather than parsing newest-per-kind.** Prevents losing additive comments, withdrawals, and headerless standing decisions, at negligible cost (~1,700 lines) against a ~1M-token window.
10. **Resolving `capacity.toml`'s `[classes.middleweight]` directly while `capacity.toml` is still in `Groups` shape (passing no effort override so the harness default applies, since `ModelName.effort` is ignored in `Groups` shape per `src/capacity/table.rs:31-33`) and via `src/policy/resolve.rs` once in `Policy` shape (passing `None` for pending moves so a liaison cut never consumes a Mayor single-agent move, matching `src/policy/run.rs:49-63`), mapped to `weforge-policy`'s existing `research` kind, with optional `--provider` and no model override anywhere.** Honors the 2026-12-13 single-place decision, preserves `src/policy/mod.rs`'s fixed 9-kind vocabulary, keeps spend metered by existing readers, and avoids colliding with in-flight `harness-adapter` and `model-policy`.
11. **Refusing design kinds with exit `3` until `derivation_method_file` is configured (no interim method file in the pack), and splitting Part 2 into Part 2a (deploy + Case 3 / formulation) and Part 2b (`derivation_method_file` + Cases 1-2).** Obeys the operator's 2026-12-18T08:35Z single-home decision and the charge ("carries that text and does not write it") while not holding ready work on a non-dependency.
12. **Placing `selection-rules.md` and `matrix.toml` under `skills/packet/` rather than `assets/`.** Verified from `src/pin.rs`: `skills/` is outside both `PROGRAM_PATHS` and `ROUTE_DIRS`, so subsequent quick-fixes to selection rules or the matrix reach the liaison on `weforge-pin`'s ten-minute tick (`orders/pin.toml:14`, whenever `PROGRAM_PATHS` is level with the installed build) without triggering a host rebuild or a `route-audit`.
13. **Passing `WEFORGE_PACK_DIR` from `commands/packet/run.sh` via POSIX `dirname "$0"/../..`.** Ensures `weforge-packet` always reads the pinned pack's `skills/packet/` files cleanly without depending on an unverified Gas City environment variable.
14. **Adding one provider-agnostic pointer bullet to `agents/liaison/prompt.template.md` (`## What you do`).** Avoids relying solely on skill-description recall for a core liaison act (same reasoning as `weforge-method` ADR 0040) while naming no provider, model, host, or path so `tests/liaison.rs` passes and no new rule is added beyond rendering the operator's decision of 2026-12-18T13:11Z.
15. **Ledger location at `<city>/.gc/weforge-packet/` (`packets.jsonl`, `misses.jsonl`, `manifests/<packet-id>.json`, `<name>.lock`), recording `city_commit` and `packets_toml_sha256` alongside pack/binary/target commits, and pruning assembled packet bodies (`packets/<packet-id>-packet.md`) after audit.** Matches `<city>/.gc/weforge-capacity/` (JSONL ledgers with `<name>.lock`) and `<city>/.gc/weforge-liaison/` (city-local beads store outside git and scratch): survives pack pin moves, stays outside public git and `weforge-close sweep`, lets checked closure verify fixes in city configuration and target repositories as well as `weforge-method`, and keeps disk usage bounded while preserving manifests and miss history permanently.
16. **Exact miss taxonomy (`material_kind` of seven values and `causes` of eleven builder steps including `config:packets`, with multi-cause support) and separating `packet audit` from `packet miss add` / checked `packet miss close` (verifying `--fix-commit` against the fix's own recorded repository commit on `--verified-rerun`, or running `cargo test --test packet -- --exact <test-name>` on a clean `weforge-method` checkout at or after `--fix-commit` on `--verified-test`).** Extends library record 2's five material kinds with `reading-list` and `live-state` (needed by Specimen 3), implements library record 4's multi-cause tracing, and enforces `Nothing checks itself` on `miss close --disposition fixed` so a test cannot pass on code lacking the fix and fixes outside `weforge-method` close cleanly via verified reruns.
17. **Using spec path citation as a conservative proxy for precision waste in `packet audit`, and recording mid-session asks via the spec's note or a one-line operator report to the liaison.** Path citation is cheap and deterministic to compute mechanically while the liaison applies judgment before logging precision waste; naming both the spec note and the operator's one-line report ensures mid-session asks are never dropped even though the liaison is not inside the app session.
18. **Marking dirty working-tree files `[dirty working tree]` by default, with `--strict-clean` to refuse and `--strict-model` to fail on model mismatch.** Lets the liaison cut packets from an active checkout when needed without silently hiding uncommitted edits, while giving tests and strict workflows hard failure modes.
19. **Exit-code mapping (`0`/`1`/`2`/`3`), packet ID format (`pkt-<YYYYMMDD>-<slug>-<nn>`), miss ID format (`miss-<YYYYMMDD>-<nnn>`), token estimation (`bytes / 4` rounded up, labeled `est. tokens`), and default `selector_timeout_seconds = 300`.** Matches `weforge-item`'s exit-code contract, produces human-readable sortable IDs with zero store-ID resemblance, gives a deterministic tokenizer-independent size estimate, and bounds a single read-only selector pass to five minutes so a stalled subprocess fails cleanly.
20. **Retiring the liaison's notebook recipe through the liaison's own comparison on the first live formulation run.** Respects ADR 0032's privacy wall (no other session ever reads the liaison's notebook) while ensuring zero silent regressions when the recipe retires.
21. **Whole files by default, ordered by slice and rank, optional `--max-file-bytes` splitting at file boundaries, fixed `=== FILE: <repo>:<path> @ <short-sha> [<slice>] ===` delimiters, and explicit Scope Boundary Note.** Honors completeness before smallness and Neon's ~1M-token window (library record 1) while protecting against any per-file upload cap `[unverified]` and giving the designer explicit commit verification and `[unverified]` boundaries.

## Non-goals

- Authoring the derivation-method document or shipping any interim copy of it (that belongs solely to `derivation-method`).
- Building any skill, prompt, or extension inside the Gemini app (explicitly rejected by the operator's decision of 2026-12-18T08:35Z).
- Adding Antigravity as a provider with model classes in `capacity.toml` and in `weforge-policy`, or adding a `3p` quota reader in `weforge-capacity` (handled by in-flight `harness-adapter` and `model-policy`).
- Adding a tenth kind to `weforge-policy`'s `KINDS` vocabulary or rewriting `~/cities/weforge/capacity.toml` into `[policy]` shape.
- Replacing or copying `escapewheel.org/craft/`'s formulation reading list.
- Changing any GitHub mirror, `weforge-commons` ADR, or standing decision.
- Replacing or altering the Babbie pinch route of "how a design is made" (a city hand on Neon in Antigravity reads live repositories directly and needs no packet).
- Reading or migrating the liaison's private notebook from outside the liaison's own session.
- Building an automated uploader into the Gemini app or browser automation for Google Docs.

## Constraints

- **Public pack boundary:** `weforge-method` stays wholly public and general. No host names, paths, private repository names or file names, private working contents, store IDs, book names, or hardcoded model IDs enter `weforge-method`'s pack files, prompt, skill, or ADR (verified against `tests/liaison.rs`, ADR 0001, ADR 0028, ADR 0032, `weforge-commons` ADR 0012, `pentaxis93-library` `skills/library/SKILL.md`, and standing decisions of 2026-12-09 and 2026-12-12).
- **Default-deny tracked-file private material wall:** Every repository (rigs included) is denied unless marked `public = true` in `packets.toml`, and `assemble` refuses any path absent from `git ls-files` at the recorded `HEAD` commit. Every cut names its output destination via required `--dest <repo>` (optional on `deps`, where omitting it counts as public), classified against `packets.toml` under default-deny: only `[repos.<dest>]` with `public = false` or `[privacy.app_reachable.<dest>]` counts as private, while `public = true` and unclassified destinations count as public. Cuts whose `--dest` counts as public refuse `--allow-private` (exit `3`); private working files enter a packet (and the selector's staged workspace) only when `--dest` is classified as private, via `[privacy.app_reachable.<repo>]`'s explicit path allow-list AND `--allow-private <repo>`, subject to `circle-opening`'s per-working stage boundary and templated reasons (and naming `--dest` never authorizes reading `<dest>`'s own files). Every cut stages tracked public files at pinned `HEAD` (never `--add-dir` on live checkouts) and requires a read-confined harness (`claude --restricted`; `codex` refused until OS-level read confinement is verified). `sigil-workings`'s `AGENTS.md` and plugin sources stay out of all packets. The liaison's notebook, the operator's reference libraries, and `weforge-infra` secrets are blocked unconditionally. Out-of-reach local dependency hits (including the whole tracked tree of unauthorized `app_reachable` repositories) emit only a pathless, contentless notice.
- **Single home for method and reading lists:** No derivation-method text ships in `weforge-method`, and no copy of any repository's reading list is kept in `weforge-method` or `packets.toml`.
- **Single model authority:** All selector model resolution comes exclusively from `<city>/capacity.toml`; zero model or effort overrides live in `packets.toml` or `weforge-method`.
- **Outside the liaison's context:** Packet scanning, selector reasoning, and file assembly run in subprocesses outside the liaison's session; only the short summary returns to the liaison.
- **Fresh derivation every time:** No packet is constructed by copying or editing a previous packet.
- **Rust for programs:** All packet mechanics (scanning, two-hop rule-enforcer pairing, dependency search, privacy gating, workspace staging, assembly, auditing, checked miss closure) are written in Rust (`weforge-commons` ADR 0014); `commands/packet/run.sh` is thin POSIX shell glue.
- **Verified model readback and checked miss closure (`Nothing checks itself`):** Every selector run names its model explicitly from `capacity.toml` and verifies the actual model from the harness's own record; every `miss close --disposition fixed` verifies its rerun manifest + fix commit in the fix's repository, or a passing test on a clean checkout at or after `--fix-commit`.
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

1. **Hand-cut packets, exact pre-design commits, and exact "left out" lists for Cases 1, 2, and 3.** Kept in the liaison's private records; the liaison supplies the hand-cut packets and what each design was found to lack at planning time so the plan fixes the exact pre-design commits (provisionally `4d7b1dff`, `e38e9563`, and `bba3cf5a`; `sigil-workings`'s commits are taken from the liaison's records at the plan) and exact missed-item assertions.
2. **Exact JSON result key for actual model readback in `claude --print --output-format json`, symlink behavior of `claude --restricted`, and OS-level read confinement for `codex` on every cut.** `claude --restricted` (confining file tools to working dirs + `--add-dir` and removing Bash) was verified from `claude --help`; the plan should run one live smoke test verifying the exact JSON key reporting `selector_model_actual` in `claude -p --output-format json`, verifying whether `claude --restricted` follows symlinks out of a working directory, and verifying whether `codex` can be given OS-level read confinement for every cut (until verified, `weforge-packet` refuses `codex`).
3. **Host backup coverage of `<city>/.gc/weforge-packet/` (`weforge-infra`).** Whether Babbie's backup rules back up `<city>/.gc/` whole or enumerate specific subdirectories, so the plan knows whether `weforge-packet`'s JSONL ledger needs a backup rule or rides existing backups.
4. **Gemini app single-file upload byte limit.** Whether the Gemini web/mobile app imposes a per-file size cap smaller than a ~1M-token plain-text packet, which determines whether `--max-file-bytes` needs a default split threshold in `packets.toml`.
5. **Gas City 1.5.1 `GC_PACK_DIR` environment variable.** Whether Gas City exports `GC_PACK_DIR` to `commands/<name>/run.sh`; the design uses POSIX `dirname "$0"/../..` in `commands/packet/run.sh` so it does not rely on it.
6. **Exact Nix expressions inside `pentaxis93-nix-config` and `weforge-infra`.** `song-release`'s packaging location (`modules/song-release.nix` and `modules/song-release/package.nix`) is verified from `escapewheel.org/docs/song-release.md:25-29` and `docs/superpowers/plans/2026-12-16-wheel-architecture.md:80`; exact file contents in `pentaxis93-nix-config` and `weforge-infra` were not opened directly.
7. **Exact internal symbol lines of `escapewheel.org/tools/song-release/src/*.rs`, `tools/starter-kit/src/album.rs`, and `tools/course/src/*.rs`.** Directory layouts were verified directly (and `tools/take-entry.sh` was read whole); exact symbol lines inside those files should be checked when writing Case 2's acceptance assertions.
8. **Next free ADR number and post-merge layout of `agents/liaison/prompt.template.md`.** `weforge-method/docs/adr/` at `c7eb8788` ends at `0045` (with `0038` used twice); in-flight `crossing-discipline` and `crossing-topology` will claim ADR numbers and edit `agents/liaison/prompt.template.md` ahead of or beside `packet-builder`.
9. **Canonical home and path of `derivation-method`.** Build opens today (2026-12-18 at 16:00Z); Part 2b sets `derivation_method_file` in `~/cities/weforge/packets.toml` once `derivation-method` merges.

## Left to the plan

- Taking the three hand-cut packets, `sigil-workings`'s commits, and what each design was found to lack from the liaison's records, locking the exact pre-design commits and mechanical vs. judgment assertion lists for Cases 1, 2, and 3.
- Verifying every remaining item in [Unverified repository claims (for the plan)](#unverified-repository-claims-for-the-plan) against live repositories and Babbie before writing code (including the `claude -p --restricted --output-format json` smoke test and `--restricted` symlink test).
- Exact Rust module layout under `src/packet/` (`cli.rs`, `config.rs`, `scan.rs`, `deps.rs`, `beads.rs`, `workspace.rs`, `selector.rs`, `privacy.rs`, `assemble.rs`, `audit.rs`, `ledger.rs`, `stats.rs`) and `clap` flag details.
- Exact staged tracked-file workspace mechanism (`git archive HEAD` vs `git worktree add --detach`) and out-of-tree symlink rejection.
- Exact JSON schemas for `scan.json` (including `dest` and `dest_public`), `selection.json` (including `dest` and optional `extra_dep_patterns`), `manifests/<packet-id>.json` (including `dest`, `dest_public`, `pack_commit`, `binary_commit`, `city_commit`, `packets_toml_sha256`, `packets_toml_clean`, and `out_of_reach_readers_detected`), `packets.jsonl`, and `misses.jsonl` (with schema version numbers).
- Exact implementation of two-hop `scan:rule-enforcer` pairing (Hop 1 path/comment reference + Hop 2 sibling module/symbol companion), whole standing-decisions store-ID redaction, and `circle-opening` stage-boundary filtering.
- Exact updates to `tests/version.rs` (`PROGRAMS` `21` -> `22`), `README.md`, `docs/roadmap.md`, `docs/delivery.md` (`twenty-one` -> `twenty-two`, program list, and `command -v` line), and `skills/README.md`, plus the next free ADR number.
- Coordinating Part 1's single-bullet edit to `agents/liaison/prompt.template.md` with in-flight `crossing-discipline` / `crossing-topology`, scheduling Part 2a's host deploy and Case 3 / formulation recipe retirement, and wiring Part 2b's dependency on `derivation-method`'s merge.
