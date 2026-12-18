<!-- Review of the packet-builder spec at 2fc54bd9, run 2026-12-18 by the packet-builder hand through the Antigravity CLI (agy 1.5.20, --mode plan, --model claude-opus-5-5-high); the run's own transcript shows claude-opus-5-5-high for all 34 steps, so it counts as another family's review of a Gemini-derived spec. Kept as the run returned it, except that the names of three private source files are withheld, per its finding 13. -->

# Review: packet-builder's design spec

**Reviewer: Claude Opus 5.5 (High)**, an Anthropic model, run through the Antigravity CLI. The spec's author is Gemini 4 Neon. Whether this counts as another family's review is for the run's own record to show.

**What was reviewed.** `docs/superpowers/specs/2026-12-18-packet-builder-design.md` at `2fc54bd9`, which adds only this file on top of `main` `c7eb8788`. I read it whole and checked it against the live checkouts:

| Repository | Commit | State |
| --- | --- | --- |
| weforge-commons | `fcdce16` | clean |
| escapewheel.org-fresh-root | `f19b708d` | clean |
| sigil-craft | `692c145` | clean |
| sigil-workings | `a734fff` | one submodule pointer modified |
| `~/cities/weforge` | `375480b` | clean |

I also read the charge, the epic's brief, derivation-method's brief and the standing-decisions record. No file was changed.

The weforge-commons, weforge-method and escapewheel.org checks were split between two read-only researcher subagents. Their findings are cited here by path and line, and I re-read the decisive ones. In sigil-workings only existence and structure were checked.

---

## Findings

### Blocking

**1. Blocking: the change writes an interim copy of the derivation method, which the charge and the operator's decision forbid.**
- **What is wrong.** The spec ships `skills/packet/derivation-method-interim.md` and falls back to it in every design packet. See spec lines 38, 197, 421, 454, 460 and 481. "Answered from silence" #12 says this works "without duplicating or usurping" the method's home. It does duplicate it: the file is a second written text of the method, in a second home.
- **Evidence.**
  - charge.txt:56-57: "this change carries that text and does not write it."
  - epic-brief.txt:90-91: "Not this change's: the derivation method's text, which is derivation-method's."
  - The operator's decision of 2026-12-18 08:35Z (derivation-method-brief.txt:83-89): "the method gets one home in a repository; the packet carries it". The spec records this itself as decision #3 (line 23).
- **Fix.** Ship no method text.
  - Until `derivation_method_file` is set, design kinds take the method from a file the liaison names (`--method <file>`, the text it carries today). The manifest records where that text came from.
  - Alternatively, `build` refuses design kinds until the file is configured.
  - derivation-method's build starts 16:00Z today. Part 1 can depend on it outright rather than ship a stopgap, since only a real dependency stops work.

**2. Blocking: `packets.toml [selector]` is a second place that sets a model, against the standing decision that `capacity.toml` is the only one.**
- **What is wrong.** Spec lines 41, 240-246, 346, 370, 450 and 479 make `<city>/packets.toml` choose the selector's harness, model and fallback. This is today's resolution path.
- **Evidence.**
  - Standing decision of 2026-12-13 05:16Z (standing-decisions.txt:1453-1462): "capacity.toml is the one place that sets which model every kind of work runs on … No override outside it."
  - The spec's own record of it (decision #6, line 26) leaves out "No override outside it".
  - `skills/harnesses/agy.md:60-66`: "Choose the model and effort … from the city's `capacity.toml`."
- **The promised hand-over cannot happen.** Resolution step 1 (line 345) and the plan to defer to `capacity.toml` later (line 370) can never select the Antigravity route:
  - agy is not a policy provider: `src/policy/run.rs:25` accepts only claude and codex, and `src/policy/fragment.rs:31` declares only those two.
  - `capacity.toml`'s classes name only claude and codex (`~/cities/weforge/capacity.toml:52-63`).
  - The spec rules the needed policy work out of scope (Non-goals, line 493).
- **Fix.** Keep `packets.toml` for paths and privacy only. Resolve the selector's model from `capacity.toml`. Its middleweight class already names `claude-sonnet-5-5` for Claude.
  - If the selector is to run through Antigravity, name the needed addition as a dependency of this change: an Antigravity provider, or a route for Claude through Antigravity, in `capacity.toml` and `weforge-policy`.
  - Until that lands, the selector runs on a provider `capacity.toml` already declares. Do not override.

**3. Blocking: the privacy gate is too coarse and has two leaks.**
- **(a) The reach is wider than what the operator granted.**
  - The brief admits private material "only where the operator has already put it in the app's reach, as the crafting circle's private workings are" (epic-brief.txt:59-60).
  - The spec authorizes sigil-workings as a whole repository (lines 193 and 258-260), with only a deny-list on top.
  - Case 2 then puts sigil-workings' `AGENTS.md` and the keeper plugin's sources into a design packet whose output is a public spec (line 396). Those files are not workings, and nothing shows the operator put them in the app's reach.
- **(b) The selector reads past the boundary.**
  - The selector gets "read-only access to the authorized live repositories" (line 179). An agy plan-mode run has no per-path sandbox.
  - circle-opening's boundary is a boundary on reads. escapewheel.org `craft/skills/circle-opening/SKILL.md:29-31` says "Keep reads of `formulation-insights.md`, `crafting-notes.md` … to this working". A selector that opens other workings' notes breaches it, even if `assemble` drops those files afterwards.
- **(c) The reasons bypass the gate.**
  - The selector writes a free-text reason for every item (line 185). The reasons are rendered into the packet's manifest table (line 203).
  - The gate checks only paths (lines 192-195), so a reason can carry private prose into the app.
- **(d) The gate's default is undefined.**
  - "Not a public rig" (line 193) has no meaning, because the rigs in `city.toml` carry no public flag (`~/cities/weforge/city.toml:318-480`).
  - weforge-infra (which holds secrets) and sigil-craft (the archive) are both rigs, and rig discovery puts them in scope by default (line 153). Line 153 also calls weforge-infra an "additional" repository, which it is not.
- **Fix.**
  - Deny every repository by default, rigs included, unless `packets.toml` marks it public.
  - For each repository in the app's reach, keep a path allow-list (globs) in `packets.toml` that holds only what the operator has put in reach. For sigil-workings that is the working files circle-opening and archetypal-invocation permit, plus `research/`.
  - Give the selector `scan.json`, the public repositories, and private files only from that allow-list (for example, a temporary workspace that is its only workspace).
  - Make reasons on private items templated (slice and kind), or check them.
  - Take sigil-workings' plugins and `AGENTS.md` out of Case 2, or put their reach to the operator under "For the operator".

### Should-fix

**4. Should-fix: decision #1 attributes the liaison's charge to the operator.**
- **What is wrong.** Line 21 records, as the operator's decision of 13:11Z, the whole charge: fresh derivation, completeness before smallness, manifests, misses, the privacy limit and the recipe's retirement. Its reason also includes the Import-code finding.
- **Evidence.**
  - The operator's decision is "open this change", with its reason (epic-brief.txt:25-30).
  - The charge and "What must be true" are the liaison's handover (lines 17-23 and 39-62).
  - The Import-code test is the liaison's "Why a packet and not the mirrors", noting that "the operator chose this route knowing it" (lines 32-37).
- **Fix.** Record the decision as "open this change", with its reason as given. Cite the charge as the liaison's handover of 13:13Z.

**5. Should-fix: decision #11 cites a standing decision that was withdrawn the same day.**
- **Evidence.** "What public text may say of the operator's library" (2026-12-03 15:22Z) was withdrawn at 15:32Z (standing-decisions.txt:909-916). Per the withdrawal, the matter now lives in the library skill (`pentaxis93-library` `skills/library/SKILL.md`, "What may leave the library").
- **Fix.** Cite the library skill instead.

**6. Should-fix: the specimen tests run at today's commits, after the specimens' designs landed.**
- **What is wrong.** Line 430 runs Cases 1-3 at `f19b708d` and at sigil-workings' "live HEAD". By `f19b708d`:
  - escapewheel.org already holds ADRs 0034-0036 and `site/copy/philosophy.toml`, the output of the two designs under test.
  - The older ADRs already record their amendments.
  - sigil-workings' live HEAD is not a fixed revision at all.

  So a pass does not show that the builder would have caught what the hand-cut packets missed.
- **Judgment and mechanics are mixed.** Every assertion is a live LLM run, so results vary from run to run, and none of it enters `nix flake check`.
- **Fix.**
  - Run each case at the commit its hand-cut packet was cut from: before `e8478c3b` for destination-metadata-schema, before `bb8f1529` for wheel-architecture, and the 2026-12-17 morning commits of escapewheel.org and sigil-workings. Record those commits in the spec.
  - Make the items the mechanics must find deterministic `--no-model` tests on fixtures. Count judgment items separately.

**7. Should-fix: the specimens' "left out" lists are partly false or unsupported.**
- **Camber's date is wrong.** Line 164 calls Camber "newly cast" and unpublished on 2026-12-17. In fact:
  - Its sigil-workings `working.toml` was added on 2026-12-14.
  - escapewheel.org published it at `bba3cf5a` on 2026-12-17 at 06:23Z.
  - Line 408 is correct.
- **Case 1's history is unsupported.** Case 1 credits a review with catching "two Philosophy lines moved out of blockquotes" (line 381). The schema spec recorded this as its own design note from its first commit (escapewheel.org `docs/superpowers/specs/2026-12-15-destination-metadata-schema-design.md:205-211`, present at `e8478c3b`). No review file exists.
- **Case 2 rests on no public record.** Case 2's missed readers and false ADR history have none: the wheel-architecture spec was committed once, already amended (line 9), and there is no review file. The same is true of what Gemini asked for on 2026-12-17.
- **The lists were derived, not read.** The charge puts the packets and reviews "in the liaison's records and the specs' review notes" (charge.txt:53-56). The spec does not say it read them.
- **Fix.**
  - Correct Camber.
  - Mark each "left out" list `[unverified]` against the hand-cut packet.
  - Have the plan take the lists from the liaison, who can read its own records.

**8. Should-fix: the formulation reading list is copied into the pack, not followed from the repository.**
- **What is wrong.** Lines 156-163 list the formulation's files themselves, configured "in `skills/packet/matrix.toml` and `packets.toml`". The matrix row for formulation names sigil-workings (line 225). That contradicts line 52's claim that the pack names no private repository.
- **A copy in the pack is a new hand-kept recipe.** The brief asks the builder to follow the repository's list (epic-brief.txt:47-49). A copy kept in the pack is the kind of hand-kept recipe this change retires.
- **The copy already differs from the craft.**
  - The craft reads the live site's index, method, glossary and **tag index** (`craft/docs/workflows.md:8`; `archetypal-invocation/SKILL.md:87-89`). The spec drops the tag index.
  - The spec adds `formulation-insights.md` (line 163), which no reading list names.
  - The source files `site/copy/method.md`, `site/wheel/*.md` and `apart.toml` are the spec's own mapping.
- **There is nothing machine-readable to follow.** The craft's list is prose plus shell commands (`placement.md:17-19`).
- **Fix.** Read the list where it lives: `workflows.md`'s formulation row, archetypal-invocation, and `placement.md`.
  - Either the selector resolves it and the scan expands its globs, or the change adds a machine-readable reading list to escapewheel.org as one of its parts (ADR 0003 allows a part in another repository).
  - Keep no copy in `matrix.toml`.

**9. Should-fix: parsing the standing decisions as "newest comment per kind" loses decisions that still stand.**
- **What is wrong.** Line 168 parses the record into the newest comment of each kind. The record does not follow that rule throughout.
- **Evidence.**
  - The 2026-12-10 00:48Z Antigravity comment is "adding to the comment of 2026-12-09 … which stands for Gemini models" (standing-decisions.txt:1299-1302). Newest-per-kind would drop the Neon rule.
  - Withdrawals (lines 118, 911, 1222, 1556) change what stands.
  - Several decisions carry no `kind:` line: lines 356, 1375, 1432, 1444, 1453, 1465 and 1474. These include "which version of a model" and the `capacity.toml` decision.
  - Mayor's notes that are not decisions are interleaved with the decisions.
- **Fix.** Carry the record whole, with store IDs redacted. It is about 1,700 lines, small next to the window, and completeness comes before smallness.

**10. Should-fix: closing a miss is recorded, never checked.**
- **What is wrong.** `miss close --verified-rerun <packet-id|test-name>` only stores a string (lines 102, 317, 334).
- **Who records what is unclear.**
  - Line 305 counts artifacts "the designer had to ask for mid-session". The operator is in that session; the liaison is not. No one is named to record those asks.
- **Fix.**
  - `miss close` refuses unless one of two things holds:
    - the named rerun's manifest contains the miss's item, and that rerun was cut with the fix commit installed and pinned; or
    - the named test exists and passes.
  - Name who records mid-session asks. For example, the spec could gain a section for them, or the operator could tell the liaison.

**11. Should-fix: "Answered from silence" is incomplete.** These choices are neither the operator's nor sourced, and are not listed:
- the four question kinds and the matrix's contents (lines 216-225; library record 6 gives the form only);
- the eight slices and the rank scale from 1 to 4 (line 185);
- `packets.toml` as a new city file (the only precedent is `capacity.toml`);
- authorizing sigil-workings as a whole repository;
- scanning weforge-infra while never embedding it (line 271);
- marking a dirty tree rather than refusing it, and the `--strict-clean` and `--strict-model` flags (lines 196 and 357; also absent from the subcommand synopsis, as is `--symbol` at line 155);
- giving the selector `deps` (line 179);
- what happens when the 3p allowance is out during the circle's Gemini hold;
- the exit-code mapping;
- the packet ID format;
- how tokens are estimated;
- pruning packets after audit (line 296);
- counting a file as "used" only if the spec's text cites it (line 331), which is a weak proxy for precision.

**12. Should-fix: the selector's spend would be invisible to the capacity meter.**
- **Evidence.** `src/capacity/readers.rs:377-380` says "the city runs no work on the other group, so it is not read". The 3p group's separation is verified (`agy.md:158-162`), but nothing reads its burn. The Mayor could not steer it by provider, as the pacing decisions require (standing-decisions.txt:741-760).
- **Fix.** Name a 3p reader as a dependency, or state that the burn goes unmetered and why that is acceptable.

**13. Should-fix: the public spec names private files for the first time.**
- **Evidence.** Line 396 names the three source files of the keeper plugin in sigil-workings (withheld here). No public text of escapewheel.org names them. Only the path `.agents/plugins/keeper/` and a test file are public, for example `docs/evidence/2026-12-song-masters.md:22`.
- **Fix.** Say "the keeper plugin's sources at `.agents/plugins/keeper/`", without file names.

### Minor

**14. Minor: decisions #2, #3 and #9 say a little more or less than their sources.**
- #2 adds "reading repositories directly without a packet". That is the brief's wording (epic-brief.txt:77-79), not the decision's. #2 also drops the pinch's condition, "when the operator's window will not open before the design holds up work that waits on it" (standing-decisions.txt:1614-1617).
- #3 adds "(on weforge-commons ADR 0036's mirrored list)". That comes from the liaison's correction (derivation-method-brief.txt:100-107), not from the operator's decision.
- #9 widens "a text of the city's" (standing-decisions.txt:50-52) to "city machinery".
- "What the liaison renders as envoy" (2026-11-20, standing-decisions.txt:441-452) is relied on at line 276 but missing from the list.

**15. Minor: rule-enforcer pairing would not find two of the pairings Case 1 expects.**
- A path scan would not pair `glossary.rs` with `site/glossary.toml`: `glossary.rs` holds no such path.
- The readers are elsewhere:
  - `source.rs:1426` reads `site/glossary.toml`, and `check.rs:1761` names it.
  - `check.rs:320` holds the `REFERENCE` constant for `voice.md`.
  - `voice.rs` names `voice.md` only in a doc comment (line 3).
- Lines 154 and 386 need symbol-level pairing, or the expected pairs should be corrected.

**16. Minor: some ADR citations and glosses are inexact.**
- weforge-method ADR 0007 says "Methodology text names tiers, never models" (0007:42-43). It says nothing about providers or "the pack" (spec line 340).
- weforge-commons ADR 0014 says nothing about a Cargo workspace (line 50).
- "ADR 0040" at line 474 is weforge-method's (0040:21-27), while line 27 cites commons' 0040. Qualify it.
- The phrase "per-entry gate" belongs to escapewheel.org's ADR 0036, not its 0014 (line 390).
- escapewheel.org's ADRs are amended in part, not "whole" (line 397).

**17. Minor: three small claims about the pack are inexact.**
- weforge-policy uses no exit 3; only weforge-item does (`program.rs:81-124`; `src/item/mod.rs:62-68`).
- Capacity and policy use `<name>.lock` files, not a file named `lock`. `.gc/weforge-liaison/` is a beads store, not a ledger (line 298; line 475).
- "Within ten minutes of merge" holds only while no undeployed `src/` change sits on main (`pin.rs:893-919`). The prompt bullet under `agents/` opens a route-audit (`pin.rs:931-949`).

**18. Minor: items the plan will trip on, plus some misattributions.**
- `tests/version.rs` fixes the program count (`PROGRAMS: [_; 21]`, line 6) and requires `--version` output.
- `docs/delivery.md:4` says "twenty-one".
- Neither appears in the spec's test list or in unverified claim 9.
- The em-dash rule lives in plans' Global Constraints, not in the documentation skill (line 504).
- Line 398 marks song-release's packaging `[unverified]`, though public text confirms it (escapewheel.org `plans/2026-12-16-wheel-architecture.md:80`; `docs/song-release.md:25`).
- `youtube-package.md` is under `archetypal-invocation/references/` (line 395).
- escapewheel.org has no `CONTRIBUTING.md` (line 154's list).

### Confirmed true (sample of what was checked)

**weforge-method**
- `flake.nix:62-87`: `postInstall` removes only the test double.
- `PROGRAM_PATHS` and `ROUTE_DIRS` are as stated, and `skills/` is outside both.
- `src/rigs.rs` reads rigs from the city's files and has `bd_direct`. `docs/delivery.md:615-622` gives `gc bd`'s cost.
- `research` is middleweight. `KINDS` holds nine kinds.
- `tests/liaison.rs:440-453` would pass the proposed bullet.
- `agy.md` confirms each flag (`--mode plan`, the effort conflict, slash commands, `-p` last), the transcript path, and the 3p quota group.
- `claude-sonnet-5-5-medium` and `gemini-4-neon-low` both appear in live `agy models` (I ran it).
- The ADRs end at 0045, with 0038 used twice.

**weforge-commons**
- ADRs 0003, 0014, 0036 (including weforge-infra's exclusion for its secrets), 0037 and 0040 say what they are cited for.

**escapewheel.org**
- Every named file and symbol in Case 1 exists (`LINEAGES`, `seal()` without `forms`, `Place::{Door,Witness,Elsewhere}`, `deny_unknown_fields`, and the rest).
- ADR 0031 hides the Morphology.
- circle-opening's private-notes list matches the spec exactly.
- The numbered regex is at `take-entry.sh:9`.
- `entries/8-camber/` was added at `bba3cf5a`.
- sigil-craft is the archive.

**The city**
- `capacity.toml` has the legacy shape, with no `[policy]`, and holds Gemini from 05:00Z.

---

## Answers to the brief's checks

1. **Claims.** Mostly true. False: Camber "newly cast" (7) and Case 1's review history (7). Inexact: findings 15-18. Of the `[unverified]` claims, none is false; one (song-release's packaging) is already settled by public text.
2. **Decisions.** One is misattributed (4). One is withdrawn (5). One record omits the clause the design then breaks (2). Small widenings are in finding 14. Dates are correct.
3. **The charge, whole.** All four open questions are answered. The gaps:
   - "Carries that text, does not write it": finding 1.
   - "Follows the repository's reading list": finding 8.
   - "Private only where already in reach": finding 3.
   - The specimens as tests: findings 6 and 7.
   - The recipe's retirement is sound and respects ADR 0032.
4. **Settled decisions reopened.** Two: the method's single home (1) and `capacity.toml` as the only model authority (2). False history: Camber and Case 1 (7).
5. **Answered from silence.** Incomplete (11).
6. **Public text.**
   - No store IDs: the only ID is a Radicle repository ID.
   - No book is named. The notebook's contents are not revealed.
   - The Library section follows the library skill's "Citations" form. It states the need in one sentence, names its record by place (`pentaxis93-library: citations/…`), counts the corrections, and has no stock line.
   - One leak of private file names (13).
7. **Soundness.**
   - The form is workable, and cheap to run: one Sonnet-class call, with the mechanics free.
   - The build is large: seven subcommands, plus parsers.
   - The gate is not sound yet (3).
   - Miss accounting is traceable, but closing a miss is unchecked (10).
   - The model choice fits the decisions on Claude in Antigravity, Neon, middleweight and latest versions. It breaks the single-place decision (2), and its spend is unmetered (12).

## Verdict

**Not approvable as it stands.** The architecture is right and its claims about the code are mostly accurate: a Rust tool for the mechanics, one cheap selector call for judgment, a manifest, and a miss ledger. Three blocking findings must be fixed first:

- drop the interim derivation-method text;
- move model choice back to `capacity.toml`, naming the Antigravity route as a dependency;
- rebuild the privacy gate as a default-deny path allow-list that also confines the selector and its reasons.

After those, fix the decision records (4, 5), the specimen tests and their history (6, 7), the reading-list copy (8) and the standing-decisions parsing (9). The rest is small.
