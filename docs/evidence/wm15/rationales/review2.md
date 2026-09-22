## Renewal judgment: do not accept

The implementation core remains sound, and F2/F3 are substantively closed. Acceptance is blocked by condition 3: the durable record is a summary, not independently inspectable trial evidence, and the new effort-selection rule has not been re-trialled.

### Blocker — acceptance condition 3 remains unevidenced after the effort repair

`runtime/checks/qualification.md:530-553` asserts nine retained dispatch artifacts but gives no artifact locations, full digests, briefs, caller rationales, or raw launch/observation records. Its abbreviated config IDs are insufficient to independently inspect the claimed trials. This misses the Task 4 retention requirement for briefs, rationales, fingerprints, exact settings, launch/served data, and results at `docs/plans/WM-15.md:223-227`.

More importantly, the record explicitly says the post-`93ad577` effort rule in `dc9fa64` “is not itself re-trialled” (`qualification.md:568-573`). Since the prior fresh callers disagreed on effort 3/4 times, the repair cannot be accepted merely from a plausible documentation rule.

Improvement: retain immutable, accessible trial artifacts (or a durable evidence index with full hashes) and run fresh Codex/Claude trials against `dc9fa64` guidance, preserving the actual briefs and independent tier/effort rationales.

Verification: an independent reader can inspect the source revision, candidate/reference fingerprints, exact configs, prompts, route/launch/observation records, and caller outputs; the fresh trial must cover the required prepared implementation, lower-effort open framing, supplied-contract versus framing assessment, and ambiguous boundary.

Blocks acceptance: yes.

### F2 — closed; minor coverage limits are non-blocking

The added tests are meaningful behavior tests. They execute `validate_route_evidence`, use a legacy model absent from both capability tables, make `read_menu` fail if called, and validate the retained snapshot successfully (`test_stages.py:362-375`). Source inspection corroborates genuine isolation: `validate_route_evidence` parses only retained bytes and constructs a `Menu` directly (`runtime/stages.py:91-118`).

The digest tamper test has its own byte/digest diagnostic. The route-model, route-permission, and execution-effort tests each alter a distinct evidence component, but intentionally share the generic equality diagnostic (`test_stages.py:385-408`); one generic “does not match” branch in `stages.py:117-118` satisfies all three. That is adequate integrity behavior, not implementation-shape testing, though it does not give field-specific diagnostics.

Both boundary directions are asserted: retained schema-2 evidence validates, while fresh resolution rejects category selection and schema-1/2 launch menus (`test_stages.py:410-447`; `runtime/dispatch.py:387-443`). Remaining non-blocking gaps include no positive schema-1 retained-evidence fixture and no separate tamper cases for every subordinate retained field/restriction.

### F3 — closed

The warning accurately describes the explicit profile case: coordinator/stage validation rejects `workspace-write` plus explicit `network_access: false`, while worker validation passes `coordinator=False` (`harnesses/codex/lifecycle.py:150-178`, `295-297`, `329-333`). The documentation names that exact configuration and explains the bridge distinction accurately (`routing.md:130-136`).

A cross-path regression already exists, contrary to the premise that documentation stands alone: `test_worker_network_false_is_separate_from_coordinator_refusal` proves stage refusal and worker acceptance/forwarding (`test_adapters.py:364-373`). No acceptance gap remains here.

### `dc9fa64` effort guidance

The new guidance is operable: it instructs the caller to identify conclusions/constraints, distinguish one-way from mutually revisable dependencies, define bounded synthesis, and supplies a concrete collision example (`routing.md:60-72`). It preserves axis independence (`routing.md:74-78`), and does not alter the foundational/open discriminator or composite-brief rule (`routing.md:23-48`). Its only material residual risk is the unperformed caller re-trial above; that risk is a blocker because condition 3 is trial-based.

### Acceptance conditions

| Condition | Judgment | Reason |
|---|---|---|
| 1 | Met | Existing deterministic coverage plus the retained resolver tests continue to show independent axes, reassignment, explicit invalidity, and no silent effort substitution. |
| 2 | Met | Standalone/managed/stage behavior and legacy read-versus-launch separation remain covered; the new historical-evidence tests close the prior missing regression. |
| 3 | Unmet | The record lacks independently inspectable trial artifacts and the effort repair was not re-trialled. |
| 4 | Met | Runtime discovery, focused stage discovery (23 tests), method check, and diff check pass; this renewal provides substantive independent review. |

Regression review found only three commits in `93ad577..HEAD`: documentation, qualification record, and tests. No runtime source or permission semantics changed; no coverage was materially removed. The historical snapshot branch remains justified complexity: it preserves immutable legacy evidence without turning legacy configuration into a launch path.

Checks run: focused `test_stages.py` discovery (23 passed), full runtime discovery, method check, and `git diff --check 93ad577..HEAD`.