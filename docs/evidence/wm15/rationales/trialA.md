M1

tier: specified

effort: high

rationale: Tier — the defect, target functions, desired behavior, and prohibition on new mechanisms are all supplied; this is a prescribed repair. Effort — matching two execution paths while preserving exact failure and evidence semantics requires careful, deep verification.

M2

tier: foundational

effort: high

rationale: Tier — this must establish the reporting capability’s framing: its audience question, concepts, grouping, denominators, and missing-coverage meaning. It is near `open`, but the unanswered questions define the abstractions later design and implementation would use, making `foundational` closer. Effort — reconciling two vocabularies and defining a useful reporting contract needs substantial analysis, even without implementation.

M3

tier: specified

effort: medium

rationale: Tier — the agreed acceptance conditions are the fixed contract; the task is to inspect the supplied diff against each and identify evidence gaps. Effort — six condition-by-condition judgments with precise citations and bounded uncertainty need care, but do not require choosing an approach.

M4

tier: open

effort: high

rationale: Tier — the mission must decide whether the existing contract frames the right problem and formulate replacements; the evaluative approach and resulting conditions remain open. It is near `foundational`, but it is focused on one concrete set of conditions rather than establishing general assessment principles for later work. Effort — determining meaningful false-pass and false-fail cases against present system behavior requires deep system-level reasoning.

M5

tier: established

effort: medium

rationale: Tier — the factual correction is supplied and source is authoritative, but the constrained rewrite of the surrounding single-axis section still requires adapting established documentation practices and making bounded editorial-structure choices. It is near `specified`; what remains open is the clearest organization and wording that preserves every rule. Effort — reconciling documentation with source and improving a reader-facing explanation is moderate-depth work.

Interface findings

- Genuine boundary cases: M2 (`open` versus `foundational`), M4 (`open` versus `foundational`), and M5 (`specified` versus `established`). The vocabulary handles them if “later work will use” is interpreted narrowly, but that phrase is the key judgment call.
- The reference gave enough to classify without guessing about roles or configured models. It explicitly distinguishes fixed-contract assessment from assessing the contract itself, which directly supports M3 and M4.
- The reference’s examples could push a lazy answer for M1 because its `specified` + `high` example closely resembles that brief. The classification still follows from the supplied latitude, rather than the textual resemblance. Its warning against role-based routing usefully counters this.
- Menu digest read: `ac9c5f7d3c897f838d66c365189987ee3318f70717355b723895b6b13faacdc8`.
- `established` is assigned to harness `codex` and model `gpt-5.6-terra`.