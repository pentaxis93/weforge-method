I read the reference and ran the candidate-B menu. Classifications below.

---

## N1 — dispatch-history reporting capability

**tier:** `open`
**effort:** `high`

**rationale:**

*Tier.* The deliverable is one bounded future capability — what the reporting capability should be — and the reference settles this case explicitly: "a mission that must work out one bounded future capability is `open`, even though its answer will guide implementation." The latitude is genuinely unresolved (grouping, denominator, absent-coverage expression, the reader's question), which rules out `specified` and `established`; but nothing here asks for a rule by which *separately scoped* later capabilities get decided, which rules out `foundational`. The fact that implementation follows later is irrelevant to tier — the reference names that exact trap.

*Effort.* Independent of tier: the mission must hold two incompatible record vocabularies, a denominator/comparability decision, a representation for missing coverage, and an undetermined reader question — and these interact (what the report answers determines whether a shared denominator is even meaningful, which determines how absent coverage must read). That is reconciliation across interacting constraints, not one bounded synthesis, so `medium` is insufficient. I stopped short of `xhigh` because the uncertainty set is not so tightly coupled that it resists splitting — "the reader's question" could plausibly be settled as its own assignment ahead of the representation choices, and `xhigh` is reserved for when the mission "cannot usefully be split."

---

## N2 — correct the routing reference, and improve the surrounding section

**tier:** `specified`
**effort:** `medium`

**rationale:**

*Tier.* Both components arrive with approach and outcome supplied. The correction has a named defect, a named authority (the source), and a determined target state. The rewrite is fenced by "without changing any stated rule," so the outcome — same rules, followable by a new reader — is given and only wording remains. Treating this as a composite brief and taking the most-latitude component does not move the answer, because neither component leaves the material approach open. Note I had to supply one rule myself; see the reproducibility check.

*Effort.* Requires reading the source to establish what it actually enforces, identifying every rule the current section states so the rewrite preserves each, and producing one coherent revision. That is a bounded comparison plus a single synthesis. It stays below `high` because the constraints do not need cross-checking against one another — the rule inventory is a checklist, not a set of interacting explanations.

---

## N3 — precedence between agent output and an approved document

**tier:** `foundational`
**effort:** `high`

**rationale:**

*Tier.* The brief states the deliverable is "the rule that settles this for every future case, not an answer for the case in front of us today," and the recurring instances are arriving from several teams in different forms — i.e. separately scoped missions. That matches the reference's discriminator precisely: it is `foundational` when the mission "must instead establish the rule or abstraction by which separately scoped future capabilities will be decided." If the brief had asked to settle today's specific conflict, this would be `open` on the same reading. I classified the requested deliverable, not the mission's evident importance.

*Effort.* The rule must cover two entangled questions — which artifact prevails on disagreement, and who holds authority to amend the other — and a precedence rule is only sound if it is checked against the cases that generated it, including asymmetric ones (approval that has gone stale, agent output that is evidence of a defect in the approved document). Several explanations of "wins" must be reconciled and cross-checked rather than synthesized once, so `high`. `medium` would be defensible if one treated the authority question as a single dependency of the precedence question rather than a second interacting constraint; I record that as the weaker part of this judgment.

---

## N4 — apply 34 renames, resolve 3 collisions, build and tests pass

**tier:** `specified`
**effort:** `medium`

**rationale:**

*Tier.* Every old and new name is supplied, and the collision resolution is governed by a naming convention stated in the same document. So the material approach and outcome are supplied and only execution choices remain that do not alter that approach. Volume does not create latitude, and neither does the build/test gate — that is an acceptance condition, not an unresolved decision. The one thing the brief does leave genuinely open is what to do if the stated convention turns out not to determine one of the three collisions; that would be an in-flight escalation, not a reason to classify higher at dispatch time.

*Effort.* 34 renames are 34 repetitions of one direct line of reasoning, which by itself argues `low`. I chose `medium` because the three collisions sit in two modules and must be resolved *consistently* with each other under the convention — that is a bounded comparison resolving into one coherent synthesis. `low` is defensible if one reads each collision as independently decided by the convention with no cross-collision constraint. Breadth of mechanical work did not enter the effort judgment: "the brief, not effort, defines what must be examined or verified."

---

## Reproducibility check

### Did the reference decide the tier, or did I supply a rule?

**N1 — decided.** Verbatim: *"Merely expecting later work to use a framing decision is not enough: a mission that must work out one bounded future capability is `open`, even though its answer will guide implementation."* This mission is the sentence's own example shape; I supplied nothing.

**N2 — decided for the correction, NOT decided for the rewrite.** I relied on: *"`specified` | The material approach and outcome are supplied; only execution choices that do not alter that approach remain."* That plainly covers "make the doc match the source." It does not cover the second component. **The rule I had to supply:** *editorial latitude is not decision latitude* — i.e. choosing how to phrase a section counts as an execution choice rather than as remaining latitude, provided every stated rule is held fixed. The reference's tier axis is defined over approaches and outcomes and is silent on whether open-ended prose quality ("improve it so a new reader can follow it") constitutes latitude. Nothing in the two-axes section, and nothing in the composite-brief paragraph, distinguishes them. A reader who took unconstrained wording as latitude would land on `established` for the second component and, by the most-latitude gating rule, on `established` for the whole mission. **This is the single largest reproducibility gap I hit: N2 is genuinely bimodal under the current vocabulary, and which answer you get depends on an unwritten rule.**

**N3 — decided.** Verbatim: *"It is `foundational` when it must instead establish the rule or abstraction by which separately scoped future capabilities will be decided."* The brief supplies both halves — a rule for every future case, and instances arriving from several teams in different forms. I did not need to judge the rule's importance, which the reference forbids anyway: tier is *"not its role, file type, importance or assessor status."*

**N4 — decided.** Same `specified` row as N2. **One small supplied rule:** that a convention stated in the brief converts an otherwise-open collision decision into a determined execution choice. The reference supports this by implication — the row turns on whether the approach is supplied, and the convention supplies it — but never states that a supplied *rule for deriving* an answer is equivalent to a supplied answer. I consider this low-risk; it is a much smaller extrapolation than N2's.

### Was the effort table enough to choose between adjacent values?

Partly. It decided two of four cleanly and left two to my own scale.

- **Sufficient, N1 `high` vs `xhigh`.** *"use when that depth is necessary and the mission cannot usefully be split"* is a real discriminator, and it is reinforced by the tier section's own instruction to split composite briefs with separable outcomes. I could apply it without inventing anything.
- **Sufficient, N4 as to volume.** *"Move up only when the required result cannot be reached with the reasoning shape of the preceding level"* is explicitly about reasoning shape, and *"The brief, not effort, defines what must be examined or verified"* rules out inflating effort for 34 mechanical edits. The table actively protected against the obvious error here.
- **Insufficient, N4 `low` vs `medium`.** `low` says *"few interactions or comparisons"*; `medium` says *"several ordinary dependencies or ... a bounded comparison."* The table does not say whether repeating one line of reasoning 34 times constitutes "interactions." **I supplied the rule that repetition is not interaction**, and that the three mutually-constrained collisions — not the 34 renames — are what carry this to `medium`. Without that rule, `low` and `medium` are both readable off the table.
- **Insufficient, N3 `medium` vs `high`.** The only handle is *"beyond one bounded synthesis,"* and "bounded" is undefined. Whether the authority-to-amend question is a second interacting constraint or merely a dependency of the precedence question is exactly what the table would need to settle, and it does not. **I supplied that discrimination.** Note this gap has more bite than usual on N3, because `foundational` and `medium` route to different harnesses than `foundational` and `high` do not — effort does not change the assignment, so the cost here is depth, not routing.

A structural observation: the effort table is written in terms of the reasoner's internal shape (lines of reasoning, syntheses), while briefs describe external facts (number of files, number of unknowns). Every adjacent-value call I found hard was a case where I had to convert the second into the first with no stated conversion. That, rather than any individual label, is where two careful classifiers would most likely diverge.

### Menu facts

- **Digest read:** `0c6dc29b2947d3a5dafea97fabcca14bd3147569243664710c1067e816361f58` (schema 3, source `/tmp/claude-1000/.../scratchpad/trial/candidate-B.json`).
- **`established` assignment:** harness `claude`, model `claude-opus-5`.

For completeness, since three of my four classifications land elsewhere: `specified` → `codex` / `gpt-5.6-luna` (N2, N4); `open` → `codex` / `gpt-5.6-sol` (N1); `foundational` → `codex` / `gpt-6-astra` (N3). No mission I classified routes to `established`. I classified from the tier definitions before reading the model strings, and none of the assignments influenced a label.

I changed no file, created no commit, ran no test suite and dispatched no worker.