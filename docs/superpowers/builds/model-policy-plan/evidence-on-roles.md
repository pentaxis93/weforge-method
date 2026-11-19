# Which model in which role: what the evidence says

Two Sonnet researchers searched on 2026-11-18. One looked at papers and benchmarks, the other at measured practitioner reports. Below is the liaison's combined reading. The sources and their grades are in each researcher's own report.

## The headline

**Nobody has tested the question directly.** Both researchers found no experiment that compares a heavier implementer with a heavier reviewer on real merge-gated work, measuring defects, rework or cost per merged change. Anyone who states an answer is inferring it, and that includes the operator's intuition, the liaison's view and the capacity spec.

## What the evidence does support

**1. Model strength pays off most at the top: planning and decomposition.** The evidence here is moderate and consistent.

- **Aider's architect/editor tests (2024).** The architect, the stronger reasoner, set the ceiling. Swapping the editor moved scores only a few points, and a cheap editor held up.
- **ManagerWorker (2026, SWE-bench Lite).** A strong manager that plans and reviews, paired with a weak worker, matched a strong solo agent (62% against 60%).
  - Within that, planning and exploration added 11 points, while review alone added 2.
  - A weak manager made things worse than the weak model alone.
- **Cursor's swarm (2026).** A frontier planner with cheap workers reached the same 100% pass as solo frontier models, at a quarter of the cost or less.
  - Planner quality still mattered: a Fable planner made its workers burn far more.
- **The counter-case: Cognition's pairings (2026).** These were mixed on quality and mainly saved cost. One pairing scored below its solo model.

**2. A cheap implementer holds up under a strong plan.** The evidence is moderate, but it comes from vendors who sell the cheap executor.

**3. Review quality does not track price or tier.**

- **Factory's review benchmark (Apr 2026, 13 models).**
  - Sonnet 4.6 scored 57.9 F1 at $1.15 per PR, and Opus 4.6 scored 59.8 at $3.11.
  - Opus 4.7 scored below Opus 4.6, and GPT-5.5 scored lowest at the highest cost.
  - The cheapest models reached 75 to 86% of the top score at a third to an eighth of the cost.
- **Reasoning matters more than size.** A small thinking model judged code better than much larger non-thinking models (CodeJudgeBench).

**4. A second, different model catches what one model misses.** The evidence is moderate.

- **No single model is complete.** In one team's study, no model exceeded about 64% recall, and 56.5% of confirmed defects were found by exactly one model. Adding a second, different-provider model raised coverage from 34% to 57%.
- **Same plus cross beats two of the same.** One same-model plus one cross-model review found more planted errors than two same-model reviews (57% against 43%).
- **The second model must be capable.** A *lightweight* cross-model reviewer did no better than same-model review.
- **Self-attribution bias.** A model grades code it sees as its own earlier turn more leniently. Sonnet 4's correctness detection fell from 0.99 to about 0.9. The remedy is a fresh context or a different model.

**5. Unanchored reviewers over-flag.** Several studies find LLM reviewers often mark correct code as wrong. Reviewers anchored to tests or the spec do better.

**6. One warning that cuts the other way.** Errors from a stronger generator are harder to catch. So a weak reviewer checking a strong implementer is the worst-placed pairing (math and reasoning studies, not code).

## What this means for the three guesses on record

- **Build heavier than review (the operator's instinct and own practice, held lightly).** Lighter review is defensible: tier barely predicts review quality. But the evidence puts the extra strength into the *plan*, not the build, when the plan is detailed. A lightweight reviewer is not supported.
- **Review heavier than build (the capacity spec).** "The review is the gate" is not borne out as a reason to pay for tier. Most of a reviewer's value comes from being a *different* model, *reasoning* and *anchored* to tests and spec.
- **Neither weaker than the other (the liaison's view).** This is closest to the evidence on review, but it overweights review's tier and underweights the plan.

## The liaison's inference for model-policy (labelled: inference, not finding)

1. **Spend strength at the top.** Design on premium and plans on heavyweight, which is already the operator's decision.
2. **Implement on middleweight when the plan is detailed.** Go heavier where the plan leaves judgment.
3. **Choose review for diversity and grounding, not tier.** A capable reasoning model from the other provider, in a fresh context, anchored to the tests and the spec. Middleweight is enough if it reasons. Never lightweight.
4. **Gather our own evidence for free.** The rotation the operator decided on 2026-11-18 is a natural experiment. If each build records which model implemented, which reviewed and what the gates found, the city builds its own record without running a separate experiment. This is declared-wiring's item 4, the Mayor reading each model's record of parks and failures, made deliberate.

## How far to trust this

- **Many sources are weak.** Several are 2026 preprints, some single-author. A few were read only as an abstract or a secondary summary, and the researchers could not verify some arXiv IDs.
- **Vendor interest.** Cursor and Cognition sell the cheap executor.
- **Old or off-domain evidence.** The verification studies are mostly not code, and Aider's data is from 2024 models.
- **Rework cost is unmeasured.** No source measures the total cost of a weaker implementer including its rework loops.
- **What it does support.** Treat the findings as a direction, not a settled practice: strength goes to the plan, and review is chosen for diversity and grounding.
