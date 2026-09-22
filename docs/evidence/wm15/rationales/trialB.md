## M1 — worker dispatch paths left behind by fa9f9fc

**tier:** `specified`
**effort:** `high`

**rationale:**
*Tier:* the brief supplies the approach almost completely. It names the defect location (`_normalize_worker_file` computing mismatch from `reported_model` only; the two `execution_result` sites missing `reported_effort`), names the reference implementation to copy (the stage path from fa9f9fc), and closes off the main design questions in advance — use the existing failure mechanism, invent no new status/exit code/artifact, none means unknown. What is left is carrying it out and checking the result. *Boundary note:* this sits near `specified`/`established`, because the brief does not itself state the stage path's contract — the worker has to read fa9f9fc and derive what "match" means, and decide whether to factor shared logic or duplicate it across the two paths. That is genuine but small latitude, so `specified` is the closer tier; what remains open is the sharing/duplication decision and the exact evidence-field placement in each of the two `execution_result` shapes.
*Effort:* high independently of tier. The change touches two execution paths (standalone and managed), and the correctness condition is semantic rather than syntactic: absent telemetry must keep meaning unknown and never confirmation, and existing failure and evidence semantics must be preserved exactly. Getting that wrong is invisible to a shallow pass, so depth is warranted even though latitude is minimal.

## M2 — work out what the dispatch-history reporting capability should be

**tier:** `open` (boundary with `foundational` — see below)
**effort:** `high`

**rationale:**
*Tier:* nothing is settled. Not the grouping, not whether counts share a denominator, not how missing coverage is expressed, and not even what question the report answers for its reader. That is incomplete framing, which is the `open` definition. *Boundary note:* this is the classification I am least confident in. The case for `foundational` is real — deciding how the old `category` vocabulary and the new tier/effort vocabulary relate inside a single report establishes an abstraction later reporting work would inherit, and it brushes against a standing principle in the reference ("never retroactively translate an old category into a tier"). I chose `open` because the mission's stated product is one bounded capability's framing, not a set of principles for later work; if the resolution turns out to require a general cross-vocabulary reconciliation rule rather than a local reporting choice, `foundational` would be the better label. What remains open: whether the deliverable is scoped to this report or to the vocabulary relationship itself.
*Effort:* high. Several unknowns interact — the reader's question determines the grouping, the grouping determines the denominator, and the denominator determines how missing coverage is even expressible. There is no shortcut through them. Not `xhigh`: the subject is a single reporting capability over data that already exists, and implementation is explicitly excluded.

## M3 — check the diff against six pre-agreed acceptance conditions

**tier:** `specified`
**effort:** `medium`

**rationale:**
*Tier:* the contract is fixed and supplied, the evidence is supplied, and the procedure is supplied down to the output shape — per condition, decide, cite the deciding file and line, and declare undecidable conditions with the evidence that would settle them. There is essentially no approach latitude; the mission is to carry out a defined check. Note that this being an assessment mission does not raise the tier: per the reference, review has no privileged tier, and checking supplied evidence against a fixed contract is the reference's own `specified` case.
*Effort:* medium, with a stated assumption. Six conditions with file-and-line citation requires careful, literal reading, and the "cannot decide from the diff alone" branch requires honest boundary-drawing rather than guessing. I would raise this to high if the diff is large or spans several interacting paths — the brief does not say how big it is, and that is the one input that would change my effort answer.

## M4 — judge whether the six acceptance conditions test the right things

**tier:** `open`
**effort:** `high`

**rationale:**
*Tier:* the fixed contract is the object under question, not the standard being applied. The mission asks whether the conditions frame the right problem and what should replace them — resolving competing framings with no supplied approach for how adequacy is judged. This is the reference's own "assessing whether that contract frames the right problem" case. I considered `foundational`, since replacement conditions would govern later judgments of this work; I rejected it because the mission revises one existing condition set against known system behavior rather than establishing how acceptance conditions should be written in general.
*Effort:* high. The central test — would these conditions let a materially wrong implementation pass, or block a correct one — cannot be answered from the conditions alone. It requires building an accurate picture of what the system now does, then reasoning about failure modes each condition does and does not catch. That is expensive independently of the fact that the decision latitude is open.

## M5 — correct the routing reference and rewrite the surrounding section

**tier:** `established`
**effort:** `medium`

**rationale:**
*Tier:* this is a composite brief with two different latitudes. The correction is fully supplied — the wrong claim is named (empty permission profile allowed), the source is authoritative, the direction of the fix is given; on its own that is `specified`. The second half is not supplied: making a section written for the single-axis vocabulary readable under the two-axis vocabulary means choosing an exposition, deciding what to reorganize, and adapting known documentation approaches to a concrete text. That is `established`, and since the mission cannot be completed without it, `established` is the tier for the mission as briefed. *Boundary note:* `specified`/`established`, and how to classify a composite brief is not something the reference addresses — see findings.
*Effort:* medium. The rewrite carries a specific hazard: "improve it without changing any stated rule" means every rule in the section has to be checked against source before and after rewriting, or the prose improvement silently drifts the contract. That is more than a low-effort pass. It is not high, because the rule set is small, local and readable directly from the source.

## Interface findings

**Where the vocabulary was genuinely ambiguous or a poor fit**

- **M2 — `open` vs `foundational` is underdetermined by the definitions themselves.** `open` is "resolve competing approaches or **incomplete framing**"; `foundational` is "establish the **framing**, abstractions or principles that later work will use." Both definitions key on framing. The only stated discriminator is whether later work will use the result — but later work uses nearly every framing decision, so the discriminator does not discriminate. For M2 I had to invent an unstated test (is the product a bounded capability's framing, or a rule that generalizes beyond it?) to choose. That test is mine, not the reference's, and a different coordinator would plausibly land on `foundational` with equal justification. This is the finding I would most want fixed: `foundational` needs a positive criterion that does not collapse into `open`.

- **M5 — the vocabulary has no rule for composite briefs.** One mission contains a `specified` correction and an `established` rewrite. Nothing in the reference says whether to classify by the highest-latitude component, the dominant component by volume, the component that gates completion, or to refuse and ask for the mission to be split. I applied "highest latitude that gates completion," which is a rule I made up. Given that the reference goes out of its way to say preparation can change a tier without changing the work, composite briefs seem likely to be common, and this gap will produce inconsistent classifications across coordinators.

- **Effort has no definition at all.** Tier gets a table, a preparation rule, an ambiguity rule and a paragraph of anti-patterns. Effort gets one sentence ("chosen independently for depth"), four literal values and three examples — two of which are `high` and one `low`. There is no statement of what distinguishes `medium` from `high`, and `medium` and `xhigh` never appear in any example. I selected `medium` for M3 and M5 against a scale I constructed myself, and I cannot claim another coordinator reading the same page would produce the same values. Tier is well specified; effort is not, and the task asks for both with equal weight.

**Did the reference give me enough to classify without guessing?**

For tier: yes for M1, M3 and M4; no for M2 (definitional overlap) and only with an invented rule for M5 (composite brief). The genuinely useful parts were the explicit denial of role-based tiering, the statement that review has no privileged tier, and the explicit refusal of a diagonal tier/effort ranking — without those I would have been tempted to read M4 as high-tier because it is the most consequential mission and M3 as high-tier because it is a review. For effort: no. I guessed against a self-made scale in every case.

**What pushed toward a wrong or lazy answer**

- **M1's final sentence is near-verbatim the reference's `specified` + `high` bullet** ("the change spans two execution paths and must preserve exact failure semantics"). Reading the reference first, as instructed, means arriving at M1 with the answer already keyed. I believe `specified`/`high` is correct on the merits — the approach really is supplied and the semantics really are delicate — but I cannot fully separate that judgment from the priming, and I want that recorded rather than presented as independent agreement.
- **M3 and M4 map almost one-to-one onto the reference's own assessment sentence** (checking supplied evidence against a fixed contract = `specified`; assessing whether the contract frames the right problem = `open`). Same caveat: the mapping is convincing, but the reference supplied it rather than my reading of the briefs.
- More generally, the reference's examples are close enough to real missions to function as a lookup table. That makes classification fast and makes lazy classification indistinguishable from correct classification. Boundary cases like M2 and M5 — where no example matches — are where the vocabulary is actually load-bearing, and those are exactly the cases it underspecifies.
- One smaller pull: the `specified` row reads "carry it out **and check the result**," which invites reading verification-shaped missions as `specified` by surface form. M3 lands on `specified` for the right reason (the contract and procedure are supplied), but the phrasing offers a shortcut to the same answer for the wrong reason.

**Menu actually read**

- `config_sha256`: `0c6dc29b2947d3a5dafea97fabcca14bd3147569243664710c1067e816361f58`
- source: `/tmp/claude-1000/-var-home-core-src--orca-worktrees-weforge-method-intelligence-optimization/d3045846-6f28-41d0-af45-9dd878c8411c/scratchpad/trial/candidate-B.json`, `schema_version` 3, exit 0.
- **`established` tier assignment: harness `claude`, model `claude-opus-5`.** (For completeness: `specified` → codex/gpt-5.6-luna, `open` → codex/gpt-5.6-sol, `foundational` → codex/gpt-6-astra.)

I classified from the tier definitions before looking at which model sat behind each tier, and did not revise any label afterward. Worth noting as an interface risk though: `established` is the only tier on a different harness in this config, so a coordinator who reads the menu first has a visible reason to steer toward or away from one particular label. The reference warns against exactly this ("do not change labels merely to reach a particular configured model"), but the menu output presents tier and model side by side with no separation.

No files were changed, no commits made, no tests run, no workers dispatched. The only command run was the menu command as given.