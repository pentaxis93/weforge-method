Read the reference and ran the menu. No files changed, no commits, no tests, no dispatch.

---

## P1

- **tier:** `specified`
- **effort:** `high`
- **rationale:** Tier: the accepted plan supplies the material approach and outcome — exact functions and lines, the failure mechanism to reuse, and a prohibition on new statuses or artifacts. Nothing remains that could set or alter a rule, approach or required outcome; only execution choices. Effort is judged separately and is not lowered by the tier: two execution paths plus exact failure *and* evidence semantics are interacting constraints — a change satisfying one path's failure semantics can be wrong for the other's evidence semantics, so they cross-check rather than settling in one pass. That is the `high` row, not `medium`. Not `xhigh`: the constraint set is small and the coupling is pairwise, not a large set needing repeated re-synthesis.

## P2

- **tier:** `open`
- **effort:** `medium`
- **rationale:** Tier: no one has decided how partial failures are presented, and two competing sketched approaches must be resolved — "resolve competing approaches or incomplete framing for this mission's bounded outcome." Explicitly not `foundational`: the brief disclaims a general policy, so the deliverable is one subsystem's decision, not a rule governing separately scoped later missions. Effort: the comparison set is fixed and explicitly enumerated (two existing sketches), and one comparison plus a consistency pass produces the choice and the recorded tradeoff without reopening an earlier conclusion — the reference's definition of a bounded synthesis, hence `medium`. `high` would require the two approaches' evaluations to be mutually revisable; they are not, they are alternatives scored against the same callers.

## P3

- **tier:** `specified`
- **effort:** `medium`
- **rationale:** Tier: the six acceptance conditions were agreed before the work, the evidence (the diff) is supplied, and the deliverable shape — a per-condition verdict with a deciding file and line, plus an explicit undecidable list — is fixed. No choice here can set or alter a rule or required outcome, so the remaining latitude is execution only. This is a genuine boundary case against `established` (see the reproducibility check). Effort: six conditions are six distinct comparisons against one artifact; they are independent one-way dependencies on the diff, settled by one pass, plus a bounded judgment about decidability. That is `medium`, not `low` — `low` is one direct line of reasoning, and these are distinct comparisons rather than one settled line repeated. Not `high`: deciding one condition cannot revise another.

## P4

- **tier:** `open`
- **effort:** `high`
- **rationale:** Tier: this mission may invalidate and replace the acceptance conditions themselves, so a choice here alters a stated rule and required outcome — that is decision latitude, not execution latitude, and the framing ("do they test the right things at all") is incomplete by construction. Not `foundational`: the deliverable is a judgment plus replacements for this one condition set, not a reusable rule by which separately scoped future missions decide their criteria; merely informing later work is not enough. Effort: the actual system behavior, each condition's coverage, and the gaps between conditions interact — a proposed replacement for one condition changes what the others must still cover, and finding a materially wrong implementation that would pass requires cross-checking behavior against the whole set. Answers revise each other, so it exceeds one bounded synthesis. Not `xhigh`: six conditions against one subsystem is not a large tightly coupled uncertainty set requiring repeated re-synthesis.

## P5

- **tier:** `specified`
- **effort:** `high`
- **rationale:** Tier: every old and new name is supplied, and the rule for the three collisions — the naming convention stated in the same document — is supplied too. The approach and outcome are given; resolving the collisions applies a supplied rule rather than choosing one. Build and test passage is a return condition, not latitude. Effort: the reference decides this case by name — the 31 mechanical renames contribute nothing, but three collisions in two modules are mutually constrained (a resolution for one collision constrains what the convention permits for the others), which is the `high` shape. Deliberately not `low` despite the mechanical bulk, and not driven by the count 34.

## P6

- **tier:** `foundational`
- **effort:** `high`
- **rationale:** Tier: the requested deliverable is itself the rule — it must settle, for every future case, precedence between agent output and an approved document, and who may amend which. Several teams' differently-shaped questions are separately scoped later missions that this rule governs. This is the exact distinction the reference draws: not a framing that later work happens to use, but the rule by which later work is decided. Effort: two mutually revisable questions — which artifact wins, and who may change the other. Amendment authority depends on precedence, and a workable amendment path can force revising the precedence answer. The reference states this shape is `high`. Not `xhigh`: two coupled questions, not a large uncertainty set.

## P7

- **tier:** `open`
- **effort:** `high`
- **rationale:** Tier: "consistent" is undefined, so the mission must resolve incomplete framing before it can produce anything — that is decision latitude, not wording latitude, because the choice sets the rule the messages must meet. Bounded outcome: consistent error messages in three named modules. Not `foundational`: the convention will guide later messages, but expecting later work to reuse a framing decision is explicitly not sufficient; the deliverable is the changed messages, not a governing rule for separately scoped missions. Effort: three modules' callers have different needs and one shared convention must serve all of them — a definition that satisfies one caller's needs can force reopening what was settled for another, so these are interacting constraints rather than a fixed enumerated set. `medium` would require that the needs be enumerable and settleable in one comparison pass; the brief says they differ and does not bound how.

---

## Reproducibility check

### Did the reference DECIDE tier, or did I supply a rule?

| Mission | Verdict | Sentence relied on |
|---|---|---|
| P1 | **Decided** | "an implementation mission may be `open` while its approach is unsettled, then `specified` after an accepted plan identifies the exact functions and failure behavior" (routing.md:37-39) |
| P2 | **Decided** | "`open` \| Resolve competing approaches or incomplete framing for this mission's bounded outcome." plus "Use `foundational` only when the requested deliverable is itself a reusable decision framework for distinct later missions." (routing.md:20, 23-24) |
| P3 | **Rule supplied** | Nearest text is "Open-ended quality latitude in wording, structure or explanation is an execution choice, not decision latitude, when every stated rule and outcome remains fixed" (routing.md:30-32) and "Assessing a source is not a route: classify the decisions the mission must make." (routing.md:80-81). Neither squarely covers *applying a supplied criterion set to supplied evidence*. **My supplied rule:** when the criteria, the evidence and the report shape are all supplied and no verdict can alter a criterion, the remaining latitude is execution, so `specified`. Under a reading that treats "decide whether the diff satisfies it" plus "cite the deciding file and line" as choosing and adapting a known verification approach, `established` is defensible; I recorded the boundary rather than manufacturing confidence, per routing.md:46-48. |
| P4 | **Decided** | Same two passages as P2, and decisively "Merely expecting later work to use a framing decision is not enough: a mission that must work out one bounded future capability is `open`" (routing.md:24-26). |
| P5 | **Decided** | "`specified` \| The material approach and outcome are supplied; only execution choices that do not alter that approach remain." (routing.md:18). The collision rule being "stated in the same document" is what keeps it supplied; the reference separately treats this scenario as mechanical renames plus collisions (routing.md:69-71). |
| P6 | **Decided** | "It is `foundational` when it must instead establish the rule or abstraction by which separately scoped future capabilities will be decided." (routing.md:27-28) |
| P7 | **Decided**, at a boundary | "`open` \| Resolve competing approaches or incomplete framing…" (routing.md:20) combined with "Merely expecting later work to use a framing decision is not enough" (routing.md:24-25), which is what excludes `foundational` here. I did have to judge that defining "consistent" *sets a rule* rather than being wording latitude; routing.md:32-34 supplies that test — "It becomes tier latitude only when a choice may set or alter a rule, approach or required outcome." |

### Did the effort table plus the conversion paragraph decide effort?

| Mission | Verdict | Basis |
|---|---|---|
| P1 | **Decided** | The `high` row ("Reconcile multiple interacting constraints … beyond one bounded synthesis") and the reference's own worked example: "high depth is needed to preserve identical failure semantics across two paths." (routing.md:194) |
| P2 | **Decided** between `medium`/`high` | "A bounded synthesis has a fixed, explicitly enumerated set of one-way or independent dependencies that one comparison and consistency pass can settle without reopening an earlier conclusion." (routing.md:64-67) Two sketches are exactly that. |
| P3 | **Scale partly supplied** between `low`/`medium` | "Repeating one settled line of reasoning does not create an interaction; count only an exception or collision that needs its own reconciliation" (routing.md:66-69) pushes toward `low`; "Integrate several ordinary dependencies" (routing.md:56) pushes toward `medium`. The reference does not say whether six *different* criteria checked against one artifact are repetition or several dependencies. **My supplied rule:** distinct-content comparisons are several ordinary dependencies, not repetition of one settled line — so `medium`. |
| P4 | **Decided** | "A second question is a dependency when its answer only feeds the first; when either answer can revise the other, they are interacting constraints." (routing.md:67-69) Adequacy judgments across conditions are mutually revisable. |
| P5 | **Decided verbatim** — this is the reference's own named case | "Thus 34 mechanical renames plus three mutually constrained collisions is `high` because of the collisions, not the repetition" (routing.md:69-71). It also settles what *doesn't* count: the 34 renames and the two modules are counts of occurrences and files, which routing.md:62-63 forbids using. So `high`, and specifically not `medium`-by-volume or `low`-by-mechanicalness. Note the tier is independently `specified` — the reference sanctions that pairing: "A supplied approach can therefore be `specified` + `xhigh`" (routing.md:76-77). |
| P6 | **Decided verbatim** | "a rule that must resolve two mutually revisable questions is also `high`" (routing.md:71-72). The brief's two questions are precedence ("which wins") and amendment authority ("who may change the other"), and each can revise the other. The `foundational` tier does not raise effort: "a narrow reusable principle can be `foundational` + `low`; these combinations do not change either axis" (routing.md:77-78) — so `high` here comes from the coupling, not from the tier. |
| P7 | **Mostly decided**, one judgment supplied | The interacting-constraints rule (routing.md:67-69) decides it *given* that the three callers' needs can conflict over a single convention. The brief asserts they "have different needs" without enumerating them, so I supplied the reading that unenumerated differing needs are not a "fixed, explicitly enumerated set" and therefore cannot be a bounded synthesis. `medium` becomes correct if the needs turn out to be enumerable and non-conflicting. |

Escalation to `xhigh` was checked and rejected for P1, P4, P6 and P7 under "Move up only when the required result cannot be reached with the reasoning shape of the preceding level" (routing.md:74-75) and the `xhigh` row's requirement of a large or tightly coupled uncertainty set that "cannot usefully be split."

### Menu

- **Digest read:** `config_sha256` = `0c6dc29b2947d3a5dafea97fabcca14bd3147569243664710c1067e816361f58`, schema_version 3, source `/tmp/claude-1000/-var-home-core-src--orca-worktrees-weforge-method-intelligence-optimization/d3045846-6f28-41d0-af45-9dd878c8411c/scratchpad/trial/candidate-B.json`.
- **`established` assignment:** harness `claude`, model `claude-opus-5` (profile `{"permission_mode": "bypassPermissions"}`).
- No mission above was classified `established`, and none of the classifications were drawn from the configured model strings — tier came from the latitude definitions only, per routing.md:173-175. Worth flagging to the operator: `established` is the only tier on this config routed to `claude`; the other three route to `codex` (`gpt-5.6-luna` / `gpt-5.6-sol` / `gpt-6-astra`), and the codex profile is `danger-full-access` with `approval: never`. That is an operator choice and I changed nothing.