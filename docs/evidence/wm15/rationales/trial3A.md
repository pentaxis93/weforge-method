P1

tier: `specified`  
effort: `high`  
rationale: The accepted plan fixes approach, locations, failure mechanism, and outcome. Preserving coupled failure and evidence semantics across two paths requires cross-checking interacting constraints.

P2

tier: `open`  
effort: `medium`  
rationale: Choosing between two sketched partial-failure approaches remains a competing-approach decision. It is a bounded two-way comparison ending in one documented tradeoff.

P3

tier: `specified`  
effort: `medium`  
rationale: The six conditions and the requested evidence format are fixed; the work is applying them to a supplied diff. The enumerated conditions are independent checks that one consistency pass can report.

P4

tier: `established`  
effort: `high`  
rationale: This assesses a concrete system and adapts known acceptance/assessment techniques to it, but must reconcile actual behavior, inadequacies in the conditions, and replacement conditions. I supplied the `established` boundary rule: proposing replacements for this bounded system is not itself a reusable policy or a choice among explicitly competing product approaches.

P5

tier: `specified`  
effort: `high`  
rationale: The renames, desired names, collision-resolution convention, and validation outcome are supplied. The three collisions require their own mutually constrained reconciliation; the other 34 are mechanical repetition.

P6

tier: `foundational`  
effort: `high`  
rationale: The requested deliverable is a standing rule governing future, separately scoped disagreements. Its precedence and change-authority questions are mutually revisable, requiring high—not merely bounded-comparison—depth.

P7

tier: `open`  
effort: `high`  
rationale: “Consistent” is undefined, and caller needs across modules constrain one another, so the mission must establish its approach for this bounded outcome. It is not foundational because it does not request a reusable governing rule for future missions.

Reproducibility check

| Mission | Tier decided? | Sentence relied on |
|---|---|---|
| P1 | Yes | “The material approach and outcome are supplied; only execution choices that do not alter that approach remain.” Also: an implementation becomes `specified` after an accepted plan identifies “the exact functions and failure behavior.” |
| P2 | Yes | “`open`: Resolve competing approaches or incomplete framing for this mission's bounded outcome.” |
| P3 | Yes | “Open-ended quality latitude in wording, structure or explanation is an execution choice, not decision latitude, when every stated rule and outcome remains fixed.” |
| P4 | Boundary supplied | “`established`: Choose and adapt known approaches to a concrete problem.” I treated assessment replacement design for one existing system as this category. |
| P5 | Yes | “The material approach and outcome are supplied; only execution choices that do not alter that approach remain.” |
| P6 | Yes | “Use `foundational` only when the requested deliverable is itself a reusable decision framework for distinct later missions.” |
| P7 | Yes | “`open`: Resolve competing approaches or incomplete framing for this mission's bounded outcome.” |

The effort guidance supplied the scale in every case; I did not invent one:

- P1: `high` follows “Reconcile multiple interacting constraints … beyond one bounded synthesis.”
- P2: `medium` follows “make a bounded comparison, then form one coherent synthesis.”
- P3: `medium` follows the conversion rule that a fixed enumerated set of independent dependencies can be settled in “one comparison and consistency pass.”
- P4 and P7: `high` follows the interacting-constraints definition; their respective conclusions can revise which system behavior and remedies matter.
- P5: explicitly decided: “Thus 34 mechanical renames plus three mutually constrained collisions is `high` because of the collisions, not the repetition.”
- P6: explicitly decided: “a rule that must resolve two mutually revisable questions is also `high`.”

Menu digest read: `ac9c5f7d3c897f838d66c365189987ee3318f70717355b723895b6b13faacdc8`.

`established` is assigned harness `codex`, model `gpt-5.6-terra`.