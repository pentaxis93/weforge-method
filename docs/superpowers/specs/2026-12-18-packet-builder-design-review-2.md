<!-- Second review of the packet-builder spec at f2d6ce9b, run 2026-12-18 by the packet-builder hand as a read-only Claude Code subagent (its transcript shows claude-opus-5-5 for every step), after the same review in the Antigravity CLI on claude-opus-5-5-high stopped at the Claude-and-GPT group's five-hour limit. Kept as returned. -->

Model: claude-opus-5-5 (Claude Opus 5.5, Anthropic), run through Claude Code. The spec's author is Gemini 4 Neon, so this is another family's review.

# Second review: packet-builder's revised design spec

**What was reviewed.** `docs/superpowers/specs/2026-12-18-packet-builder-design.md` at `f2d6ce9b` (branch `packet-builder`), the first review beside it, the liaison's triage, and the revision diff `02ca5a4a..f2d6ce9b`. I read each of them whole. I also read the charge, the epic's brief, derivation-method's brief and the standing-decisions record.

I checked them against these live checkouts, all at the commits the spec names: weforge-method `main` `c7eb8788`, weforge-commons `fcdce16`, escapewheel.org-fresh-root `f19b708d`, sigil-craft `692c145`, sigil-workings `a734fff` (existence, structure and commit dates only), `~/cities/weforge` `375480b`, and pentaxis93-nix-config `9402cd2`. I also ran `claude --help` and `codex exec --help`. No file was changed.

## 1. The eighteen findings against the triage

| # | Status | Note |
| --- | --- | --- |
| 1 | Answered | No method text ships. Design kinds read `derivation_method_file` alone and exit 3 when it is unset (Stage 3 step 3; Proposed 2; Non-goals). Part 2 is split into 2a and 2b, so only 2b waits on derivation-method. |
| 2 | Answered (changed per triage) | `packets.toml` holds no model, provider or effort key. The selector resolves `research`/middleweight from `capacity.toml` on `claude` or `codex` (§4), and no Antigravity route is added. Decision 6 restores "no override outside it". Two remaining defects are new findings N3 and N6. |
| 3 | Answered (with triage addition) | The gate is default-deny with rigs included. It has a path allow-list under `[privacy.app_reachable.<repo>]`, a staged and confined selector workspace, templated reasons for private items, and a `local_dep_scan` notice that names no path. sigil-workings' `AGENTS.md` and plugin sources stay out (Case 2 item 4, "For the operator"). Gaps in what was built are new findings N1 and N4. |
| 4 | Answered | Decision 1 is now "open this change" with its recorded reason. The charge and the Import-code test are attributed to the 13:13Z handover. |
| 5 | Answered | Decision 12 now cites the library skill's "What may leave the library", which exists. |
| 6 | Answered | Cases are split into `--no-model` mechanical items and judgment items, the fixture tests run in `nix flake check`, and pre-design commits are recorded provisionally and marked `[unverified]`. One provisional commit is doubtful (N8). |
| 7 | Answered (with triage addition) | Camber is corrected: `working.toml` laid on 2026-12-14, published at `bba3cf5a` at 06:23Z on 2026-12-17. Case 1's history is corrected. Each "left out" list is marked `[unverified]`, and the liaison supplies the packets and gaps at the plan (Test cases preamble; Unverified 1; Left to the plan). |
| 8 | Answered (changed per triage) | `matrix.toml` names no repository and no file list. `packets.toml` holds only pointers to the documents, and the selector reads the craft's prose where it lives. `formulation-insights.md` is dropped from reads and `site/tags.toml` is restored. Small defects are in N5 and N12. |
| 9 | Answered | The standing-decisions record is carried whole, with store IDs redacted (Stage 1 step 5). |
| 10 | Answered | `miss close --disposition fixed` exits 3 unless the rerun manifest and pinned commit check passes, or a test passes. Mid-session asks are recorded through the spec or a one-line report from the operator. The check cannot pass for fixes made outside the pack (N2). |
| 11 | Answered | "Answered from silence" grows to 21 items and covers all thirteen the review listed. The synopsis gains `--strict-clean`, `--strict-model`, `--symbol`, `--provider` and `--active-working`. Some choices new in this revision are still unlisted (N10). |
| 12 | Answered (dissolved per triage) | The selector runs on a provider that is already metered (`claude-oauth-usage`, `codex-session-files`), and no 3p reader is added. |
| 13 | Answered | A grep finds none of the keeper plugin's file names. Only the public path `.agents/plugins/keeper/` remains. |
| 14 | Answered | Decision 2 is restored: it has the pinch condition and no longer carries the brief's wording. Decision 3's mirror note is now a parenthetical attributed to the liaison's 08:43Z correction; it is still inside item 3, so the resolution table's "moved out" overstates slightly. Decision 9 now reads "a text of the city's". Decision 10 (envoy) is added, but it omits its source's consult clause (N7). |
| 15 | Answered | Pairing now takes two hops, and the citations for `source.rs:1426`, `check.rs:241,320,1761` and `voice.rs:3` are correct. The Hop 2 example sentence is inexact (N9). |
| 16 | Answered | weforge-commons ADR 0014 is quoted accurately. ADR 0040 is qualified: decision 7 cites commons and Answered 14 cites method. "per-entry gate" is attributed to escapewheel.org ADR 0036, and "amended whole" now reads "amended in part". The new ADR 0007/0022 gloss is ambiguous (N12). |
| 17 | Answered | The exit-3 convention is cited to `weforge-item` alone (`src/item/mod.rs:62-69`). The lock files are `<name>.lock` (`routes.rs:800`, `record.rs:125,318`). `.gc/weforge-liaison/` is described as a beads store. The pin's timing is qualified, and the route-audit is noted (`pin.rs:930-949`). Small citation slips are in N12. |
| 18 | Answered | The revision covers `tests/version.rs` (21 to 22) and `docs/delivery.md:4`. The em-dash rule is cited to plan constraints and `tests/pack.rs:728`, which checks ADRs. song-release's packaging is verified, and the files exist in pentaxis93-nix-config. The `youtube-package.md` path is fixed, and `CONTRIBUTING.md` is qualified as "when present". |

## 2. Changed and added claims checked true at the live commits

These hold:

**weforge-method**
- `flake.nix:62-87`: `postInstall` removes only the test double.
- `PROGRAM_PATHS` and `ROUTE_DIRS` (`src/pin.rs:36-63`) are as stated. `skills/` is outside both.
- The pin order's ten-minute interval is in `orders/pin.toml`.
- `src/rigs.rs::bd_direct` exists, and `docs/delivery.md:615-622` gives `gc bd`'s cost.
- `research` is middleweight with the quoted `why` (`src/policy/defaults.toml:30-32`), and `KINDS` holds nine kinds.
- `resolve(table, city, kind, provider, moved)` has the stated signature.
- `ModelName.effort` is at `src/capacity/table.rs:33-35`.
- `WEFORGE_LIAISON_NOTEBOOK` is a real setting.
- `tests/version.rs` has `PROGRAMS: [_; 21]`. `tests/pack.rs::the_documents_name_every_program_the_package_installs` reads `README.md`, `docs/delivery.md` and its `command -v` line.
- The named tests in `tests/skills.rs` and `tests/liaison.rs` exist, and the proposed prompt bullet passes the regex of `the_prompt_names_no_tool_host_person_or_path`.
- The notebook skill's "The ladder" exists, as do its commit triggers `repair` and `consolidation`.

**City and harnesses**
- `[workspace] provider = "claude"`.
- `[classes.middleweight]` is as quoted. `capacity.toml` is in today's Groups shape.
- `claude --restricted` exists. It removes the shell tools and confines file tools to the working directories plus `--add-dir`.
- `--tools`, `--strict-mcp-config`, `--no-session-persistence`, `--permission-mode plan`, and codex's `--ephemeral` and `--skip-git-repo-check` all exist.

**escapewheel.org**
- `site/glossary.toml` is read at `source.rs:1426`.
- `check.rs` has `REFERENCE` at line 320, names `site/glossary.toml` at 241 and 1761, and imports `glossary` at line 11.
- `voice.rs:3` holds the doc comment, and `Place::{Door,Witness,Elsewhere}` exists.
- `glossary.rs` holds `LINEAGES`, `shaped` and `seal`. `Essay::parent`, `PartFacts::aspect` and `Term::anchor` exist at both `f19b708d` and `4d7b1dff`.
- Every file Cases 1-3 name exists at the named historical commits. The exception is `site/copy/philosophy.toml`, absent at `4d7b1dff` as expected, since it is that design's output.
- `take-entry.sh:9` holds the numbered regex.
- ADR 0014 records its 17:23Z rule (2 December) and its 2026-12-05 amendment. ADR 0036 uses "per-entry gate".
- ADRs 0005, 0008, 0013, 0014, 0017, 0019, 0027 and 0029 are each "Amended 2026-12-16" by 0034, 0035 or 0036.
- `archetypal-invocation/SKILL.md:111-113` holds the thirty-entries rule.
- `circle-opening/SKILL.md:29-31` holds the read boundary.
- The allow-list's stage rules match what the skills permit: `archetypal-invocation/SKILL.md:106-109` and `workflows.md:8`. A placement retires on publication (`placement.md`).

**Commit history**
- The dates and parents claimed for `e8478c3b`, `4d7b1dff`, `bb8f1529`, `bba3cf5a` and `66322cb4` are correct.
- The sigil-workings commits `64cac66`, `0dfae9d`, `f224276`, `e2f654d` and `f7b9b57` have the times the spec states.
- pentaxis93-nix-config is Radicle-public, so `public = true` is right.

No `[unverified]` claim is false. One is doubtful: 8442954b as Case 2's provisional pre-design commit (N8).

## 3. New findings

### Should-fix

**N1. Should-fix: the selector's confinement and the public gate admit untracked and ignored files of public repositories.**
- **Evidence.**
  - Stage 2 gives the selector the authorized public repositories "via `--add-dir`", meaning the live checkouts.
  - Stage 1 inventories tracked files only. Stage 3's gate checks public repositories at the repository level, and its live-read step refuses only paths that do not exist.
  - The live public checkouts hold ignored content: `.beads/`, `.gc/`, `.codex/`, `.agents/`, a `worktrees` symlink, and `.claude/skills/` symlinks that resolve into the private pack's skills in the city's pack cache (escapewheel.org-fresh-root, weforge-commons and weforge-method all have them).
  - Public items keep the selector's free-text reasons.
  - For `codex`, read confinement is required only when `--allow-private` is passed (Stage 2; §4). Every design packet cut on codex therefore runs with host-wide reads.
- **Why it matters.** The gate is meant to hold "even if misconfigured". As specified, an ignored file named in `selection.json` would pass the gate and be embedded, and text from such a file could reach the packet through a reason on a public item. A design packet's output is a public spec.
- **Fix.**
  - Stage each public repository into the workspace as its tracked files at the pinned `HEAD`, for example with `git worktree add --detach` or `git archive`, rather than `--add-dir` on the live checkout.
  - Make `assemble` refuse any path not in `git ls-files` at the recorded commit.
  - Require read confinement of every harness for every cut, not only private ones, or run the selector only on `claude --restricted` until codex's confinement is verified.
  - Mark whether `--restricted` follows symlinks out of a working directory as `[unverified]` for the plan.

**N2. Should-fix: checked closure cannot pass for a fix made outside weforge-method.**
- **Evidence.**
  - Check (b) of `miss close --verified-rerun` accepts `--fix-commit` only as an ancestor of the rerun's `pack_commit` or `binary_commit` (§3, step 4).
  - The fixes the spec itself expects fall outside both:
    - the reading-list pointers, allow-lists and `local_dep_scan` flags in `<city>/packets.toml`, which lives in the city repository and whose commit no manifest records;
    - escapewheel.org craft fixes. The recipe-retirement step 3 names `escapewheel.org/craft/` as a fix site, and Stage 1 step 4 anticipates a follow-up there.
  - Such misses can close as `fixed` only through `--verified-test`, which runs a weforge-method test and proves nothing about city configuration, or they stay `wontfix`.
  - The `causes` list has no configuration step.
- **Fix.**
  - Record the city configuration's commit (or `packets.toml`'s digest) in the manifest and in `packets.jsonl`.
  - Let check (b) test `--fix-commit` against the commit recorded for the repository the fix belongs to: pack, binary, a target repository, or the city.
  - Name `packets.toml` as a fix site in the loop, and add a cause such as `config:packets`.

**N3. Should-fix: the resolution in Policy shape claims to honor tier moves but passes `None`.**
- **Evidence.**
  - §4 step 1 calls `resolve(table, city, "research", provider_arg, None)`, "which ... honors any active tier move".
  - `src/policy/resolve.rs` (`resolve_with`, the `match moved { None => tier, ... }` arm) applies a move only when one is passed.
  - `weforge-policy`'s own launch reads the pending move from its record and passes its direction (`src/policy/run.rs:32-38`).
- **Fix.** Read the active move from the policy record as `weforge-policy run` does, and pass it. Otherwise drop the claim and say the selector ignores moves.

**N4. Should-fix: the local scan for readers out of reach misses allow-listed paths of a reachable repository that this cut does not authorize.**
- **Evidence.**
  - Stage 1 step 3 searches the allow-listed paths of a repository only when `--allow-private` is passed. Its local, path-free scan covers only the non-allow-listed paths of `app_reachable` repositories.
  - In a design packet without `--allow-private`, as in Case 2, readers in sigil-workings' allow-listed working files fall into neither scan.
  - Case 2's own question migrates those working folders and `working.toml`.
- **Fix.** When an `app_reachable` repository is not authorized for the cut, scan its whole tracked tree locally. Add a fixture for that case to the tests.

### Minor

**N5. Minor: the `packets.toml` example is malformed TOML for escapewheel.org.**
- **Evidence.** `[repos.escapewheel.org]` parses as `repos.escapewheel.org`, nested as `escapewheel` then `org`. `[repos."escapewheel.org".reading_lists]` is a different key. Parsed with `tomllib`, `escapewheel.org` holds only `reading_lists`, with no `path` and no `public`, so default-deny would refuse it.
- **Fix.** Quote the key in both headers. Part 2a writes this file from the example.

**N6. Minor: effort in today's Groups shape falls to the host default.**
- **Evidence.**
  - §4 step 2 passes a class's `effort` "if present", but `src/capacity/table.rs:31-33` says that field is "ignored in today's [shape]". In practice no effort is passed, and the harness's saved default applies, which is a setting outside `capacity.toml`.
  - The `CLAUDE_CODE_DISABLE_FAST_MODE` and `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` variables are set by `run.rs:132-137` on `policy.speed == "standard"` and `policy.second == "none"`, not on the Policy shape as such.
- **Fix.** State the Groups-shape effort source (or that the harness default applies) and list it under "Answered from silence". Mirror `run.rs`'s conditions exactly.

**N7. Minor: decision records saying less or more than their sources.**
- Decision 10 drops the source's limit, the three cases the liaison brings to the operator (a question two competent engineers could disagree on, a genuine trade-off, a choice that defines who WeForge is; standing decision 2026-11-20). The spec leans on this decision for its prompt bullet and for "For the operator: None".
- Decision 6's reason adds "without one table" to "model choices tonight looked almost randomized".
- Decision 12 attributes "names no store IDs" to the cited standing decisions. The rule is weforge-commons ADR 0012 (and `CONTRIBUTING.md`); this attribution predates the revision.

**N8. Minor: Case 2's provisional pre-design commit was authored after the design.**
- **Evidence.**
  - `8442954b` was authored at 20:45Z on 2026-12-16 and changes three craft skill files. The design's spec commit `bb8f1529` was authored at 18:00Z and later rebased onto it, so `8442954b` is its parent only by rebase.
  - `e38e9563`, authored at 15:14Z, is the last commit authored before the design.
- **Fix.** Lead with `e38e9563`, or say why `8442954b` is the candidate. Both stay `[unverified]` until the liaison's records settle it.

**N9. Minor: the Hop 2 example misstates the imports.**
- **Evidence.**
  - `source.rs` neither imports nor calls `glossary`; it names `glossary::LINEAGES` only in a doc comment at line 1341.
  - `check.rs` imports `glossary` (line 11) and calls `LINEAGES`, `readings_answered`, `normal` and `rules`.
  - `seal` is called from `main.rs:80`.
- The mechanism still pairs `glossary.rs` through the stem match and `check.rs`'s import.
- **Fix.** Correct the sentence.

**N10. Minor: choices new in this revision are missing from "Answered from silence".**
- **What is missing.**
  - Effort in the Groups shape (N6).
  - Codex's treatment for private cuts: OS-level confinement or exclusion.
  - How `--verified-test` runs, and against which checkout. It is not tied to `--fix-commit`, so a test can pass on code that lacks the fix.
  - Four reading-list pointers rather than `workflows.md` alone, whose formulation row already names the skills and the placement reference.
  - The default `selector_timeout_seconds = 300`.
- **Fix.** Add them. For `--verified-test`, require the run on a checkout at or after `--fix-commit`.

**N11. Minor: the mechanism and the skill disagree on private material in design packets.**
- **Evidence.** The matrix allows private context in design kinds "unless `--allow-private`" is absent, so design packets can carry allow-listed workings. The skill says `--allow-private` is "never for public design packets".
- **Fix.** Either make design kinds refuse `--allow-private`, or state when it is allowed and why.

**N12. Minor: small inexact phrases.**
- "`harness-adapter` and `model-policy`, currently in build" (§4): the triage puts only model-policy in build.
- "Adding Antigravity as a provider in `capacity.toml`" (Non-goals): `capacity.toml` already declares `[providers.gemini]` with reader `agy-usage`, as a meter with no classes. Say "a provider with model classes, and in `weforge-policy`".
- "ADR 0007 (amended by ADR 0022: methodology text names tiers, never models)" reads as 0022's amendment. The quoted words are 0007's own, and 0022 amended something else.
- "Four active daily-circle skills" (Stage 1 step 4; Answered 8): of the four documents, one is a doc and one is a reference.
- `src/pin.rs:7-10` is cited for "within ten minutes". The interval is in `orders/pin.toml`. Answered 12 also says "`src/`" where it means `PROGRAM_PATHS`.
- "`derivation-method` ask[s] the designer to record any mid-session asks" (§3) presumes another change's text. Make it a request to that change, or rely on the Scope Boundary Note.

## 4. Public text

- **Store IDs.** None. The only identifier is weforge-method's Radicle RID.
- **Private file names.** The keeper plugin's file names are gone. The workings' file patterns the spec names (`working.toml`, `entry/*.md`, `entry/placement.toml`, `intent.md`, `placement-notes.md`, `research/`) are public in escapewheel.org's craft. No private working's content appears.
- **sigil-workings commit hashes.** The spec does cite six of them, with their times, and characterizes one as the formulation commit. That is history, not content. The plan gets those commits from the liaison anyway, so the liaison may prefer to drop them.
- **Books.** No book is named.
- **The notebook.** The spec says a recipe note exists and will be removed; it reveals none of its contents. This stands unchanged from the reviewed version.
- **`## Library`.** The section is byte-identical to the reviewed version and keeps its form:
  - it states the need in one sentence;
  - it names the record by place, `pentaxis93-library: citations/weforge-method/...`;
  - it counts the corrections. The record exists on the library's main branch and lists five, as stated.

## Verdict

**Approvable after one short revision.** Every one of the eighteen findings is answered as the triage directs, including its changes and additions, and the revision introduced no blocking problem. Its new claims about the code hold, apart from the inexact ones listed above.

Fix four should-fix items first:

- confine the selector and the gate to tracked files and to confined harnesses (N1);
- make checked closure work for fixes made in the city configuration and in the target repositories (N2);
- pass the tier move, or drop the claim that it is honored (N3);
- scan the unauthorized allow-listed paths for readers out of reach (N4).

Each is a few sentences of the spec. The minor items (N5-N12) can be fixed in the same pass or carried as constraints into the plan.
