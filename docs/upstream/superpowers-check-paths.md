# Superpowers: check paths that resolve to the gascity pack's scripts

Upstream project: gascity-packs, the `superpowers` pack. State: its cold review
ran on 2026-11-09 and its changes are applied; the order of filing stands with
the operator. Nothing is filed.

Superpowers' formulas gate their steps on `.gc/scripts/checks/<script>`, a
launcher-relative path that only a copy installed in the rig satisfies.
Superpowers' brainstorming setup asks its agent to install that copy, but
importing the pack does not provide one, and a run that starts after
brainstorming never makes it. The gascity pack's own formulas moved to
`../assets/scripts/checks/<script>`, which Gas City resolves through the formula
layers to the script the pack ships. The integration pack in this repository
carries a copy of each Superpowers formula the continuation reaches, with that
one string changed. Those copies are the part of this patch the continuation
needs; the pin bump that takes the fix into the Superpowers pack retires them.

## The failure

Gas City resolves a check path through the formula layers only when the path is
relative to the defining layer, as `../assets/...` is. The gascity pack's
requirements ledger says so for its own formulas: they "use paths relative to
the defining formula layer", Gas City resolves them at parse time "to the
absolute script in the highest-priority formula layer that ships it", they "are
not launcher- or store-relative `.gc/scripts` paths", and "a target rig is not
required to install a copy of the validator". Its own tests enforce it:
`test_formula_checks_resolve_from_versioned_pack_assets` forbids
`.gc/scripts/checks/` in every gascity formula, and
`test_pack_prompts_do_not_send_agents_to_launcher_local_checks` forbids it in
every gascity prompt.

The ledger's text and both tests came with upstream's own fix for the gascity
pack, `d36950e5` (#194, fixing #193), which moved its 29 formula check paths to
the pack's assets and kept derived-pack compatibility on purpose. At `0b0d962`, `test_derived_pack_compatibility.py`
still accepts either path for a derived step (lines 486–494). This patch is the
Superpowers half of that migration.

Nine Superpowers formulas still use the old path, in fifteen places, and
seventeen of its prompts name it. Compiled, a Superpowers check path stays the
literal relative `.gc/scripts/checks/...` (observed on 2026-11-08), so its gate
needs the copy in the rig. The only part of the pack that makes one is
`superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md`, which
asks its agent to refresh `.gc/scripts` from the gascity pack's assets when
`design-review-approved.sh` is missing. Upstream's CI does not see the gap
because its inference gate, `scripts/gascity_pack_inference_gate.py`, calls
`materialize_pack_check_scripts`, which copies `assets/scripts` into
`<rig>/.gc/scripts` before the build runs. The check script itself keeps a
fallback for "the legacy launcher-relative formula path some derived packs
still use", so the gap is tolerated, not caught.

## Reproduction on upstream's test scaffolding

Two cases in `gascity/tests/test_derived_pack_compatibility.py`, in the form of
the gascity tests named above: one requires every check path in
`superpowers/formulas/` to start with `../assets/scripts/checks/`, and one
forbids `.gc/scripts/checks` in the Superpowers prompts. The patch also updates
the three places in `test_formula_assets.py` that pinned the old
`design-review-approved.sh` path for the brainstorming expansion.

```diff
diff --git a/gascity/tests/test_derived_pack_compatibility.py b/gascity/tests/test_derived_pack_compatibility.py
index 998bcb80..df3d1e38 100755
--- a/gascity/tests/test_derived_pack_compatibility.py
+++ b/gascity/tests/test_derived_pack_compatibility.py
@@ -276,6 +276,39 @@ class DerivedPackCompatibilityTests(unittest.TestCase):
                     expected["implementation_item_formula"],
                 )
 
+    def test_superpowers_checks_resolve_from_pack_assets(self) -> None:
+        """gc resolves only the documented `../assets/<rel>` check path through
+        the formula layers; a launcher-relative `.gc/scripts/checks/` path
+        needs a copy installed in the rig."""
+        formulas = PACKS_ROOT / "superpowers" / "formulas"
+        for path in sorted(formulas.glob("*.formula.toml")):
+            text = path.read_text(encoding="utf-8")
+            with self.subTest(formula=path.name):
+                self.assertNotIn(".gc/scripts/checks/", text)
+                for node in base_contract.formula_nodes(tomllib.loads(text)):
+                    check = (node.get("check") or {}).get("check")
+                    if check:
+                        self.assertTrue(
+                            check["path"].startswith("../assets/scripts/checks/"),
+                            f"{node['id']} checks {check['path']}",
+                        )
+
+    def test_superpowers_prompts_do_not_send_agents_to_launcher_local_checks(
+        self,
+    ) -> None:
+        pack_root = PACKS_ROOT / "superpowers"
+        paths = [
+            path
+            for sub_dir in PROMPT_ASSET_DIRS
+            for path in sorted((pack_root / sub_dir).glob("**/*.md"))
+        ]
+        self.assertTrue(paths)
+        for path in paths:
+            with self.subTest(prompt=str(path.relative_to(PACKS_ROOT))):
+                self.assertNotIn(
+                    ".gc/scripts/checks", path.read_text(encoding="utf-8")
+                )
+
     def test_route_targets_resolve_to_providerless_agents(self) -> None:
         for pack_name in DERIVED_PACKS:
             pack_root = PACKS_ROOT / pack_name
diff --git a/gascity/tests/test_formula_assets.py b/gascity/tests/test_formula_assets.py
index d897dd2d..3be09708 100755
--- a/gascity/tests/test_formula_assets.py
+++ b/gascity/tests/test_formula_assets.py
@@ -3156,7 +3156,7 @@ class FormulaAssetTests(unittest.TestCase):
             design_loop["check"]["check"],
             {
                 "mode": "exec",
-                "path": ".gc/scripts/checks/design-review-approved.sh",
+                "path": "../assets/scripts/checks/design-review-approved.sh",
                 "timeout": "10m",
             },
         )
@@ -3176,7 +3176,7 @@ class FormulaAssetTests(unittest.TestCase):
             spec_loop["check"]["check"],
             {
                 "mode": "exec",
-                "path": ".gc/scripts/checks/design-review-approved.sh",
+                "path": "../assets/scripts/checks/design-review-approved.sh",
                 "timeout": "10m",
             },
         )
@@ -3266,7 +3266,7 @@ class FormulaAssetTests(unittest.TestCase):
         self.assertIn("waiting-human", spec_approval)
         self.assertIn("silence", spec_approval)
         self.assertIn("spec revision summary", spec_approval)
-        self.assertIn("Do not run `.gc/scripts/checks/design-review-approved.sh`", spec_approval)
+        self.assertIn("Do not run `design-review-approved.sh`", spec_approval)
         self.assertIn("Do not use\n`gc bd update --metadata`", spec_approval)
         self.assertIn("--metadata-field gc.step_id=requirements.review-written-spec", spec_approval)
         self.assertIn("--metadata-field gc.step_id=requirements.apply-spec-feedback", spec_approval)
```

Run from a clone of gascity-packs at `0b0d962`, in `gascity/tests`:

    python3 -m unittest test_derived_pack_compatibility test_formula_assets

Observed on 2026-11-09: with only the test patch, the first new case fails for
each of the nine formulas (`superpowers-brainstorming`, `superpowers-build`,
`superpowers-code-review`, `superpowers-decomposition`,
`superpowers-development`, `superpowers-development-item`,
`superpowers-plan-review`, `superpowers-planning` and `superpowers-task-review`)
and the second for seventeen prompts; the file's other ten tests pass. In
`test_formula_assets.py`, `test_superpowers_brainstorming_expansion_preserves_stock_loops`
fails too, because its three updated expectations name the new path. With the
patch, all of them pass. The patch has to carry those expectations: with the
formula and prompt changes but the old expectations, the same test fails.

The whole `gascity/tests` suite, 222 tests with the patch, has seven failures
at `0b0d962`, all in `test_city_claim_command_*` and caused by `python3`
missing from the `PATH` the test gives `gc gc claim` in the environment used;
the same seven fail with the patch, and no other test changes.

## The patch

The formulas take one substitution, `.gc/scripts/checks/` to
`../assets/scripts/checks/`, which changes fifteen lines in nine files. The
prompts, in `superpowers/assets/workflows/`, take the wording of the gascity
pack's own prompts:

- "gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates"
  becomes "gated by the pack-owned `build-artifact-valid.sh` check, which
  validates", in thirteen prompts. This is the sentence
  `gascity/assets/workflows/do-work/implement.md` uses.
- In `superpowers-code-review/{target}.md`, `superpowers-plan-review/{target}.md`
  and `superpowers-brainstorming/{target}.md`, the self-run line runs
  `"<gc.check_path>"` in place of `.gc/scripts/checks/build-artifact-valid.sh`,
  and says that the validator is the script recorded as `gc.check_path` on the
  validation loop control bead, as `gascity/assets/workflows/review/write-report.md`
  does. Each of the three steps is gated by `build-artifact-valid.sh`.
- In two prompts that name `design-review-approved.sh` in prose, the name loses
  its `.gc/scripts/checks/` prefix.
- `superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md` no
  longer keys the rig-local script cache on `design-review-approved.sh`, whose
  gate now resolves from the pack's assets. It still refreshes the cache, keyed
  on `validate_build_artifact.py`, because the spec-feedback lane of the same
  formula runs that script from the rig (see [Left as they are](#left-as-they-are)).
  Dropping the refresh with the check would leave that lane without its script,
  so the lane behaves as it did before the patch.

The complete diff of the formulas and prompts follows: 26 files. With the tests
above, the patch changes 28 files, with 87 insertions and 47 deletions. Each of
the two diffs applies with `git apply --check` to a pristine tree at `0b0d962`.

```diff
diff --git a/superpowers/assets/workflows/superpowers-brainstorming/{target}.confirm-spec-approval.md b/superpowers/assets/workflows/superpowers-brainstorming/{target}.confirm-spec-approval.md
index 648d58c0..2c46fadd 100644
--- a/superpowers/assets/workflows/superpowers-brainstorming/{target}.confirm-spec-approval.md
+++ b/superpowers/assets/workflows/superpowers-brainstorming/{target}.confirm-spec-approval.md
@@ -5,7 +5,7 @@ terminal metadata and that metadata has been read back from `gc bd show`. Closin
 without `gc.outcome`, `design_review.verdict`, and
 `design_review.output_path` makes the approval loop retry forever.
 
-Do not run `.gc/scripts/checks/design-review-approved.sh` before writing this
+Do not run `design-review-approved.sh` before writing this
 bead's terminal metadata; that script checks this approval bead and will report
 that another pass is needed until `design_review.verdict` is present. Do not use
 `gc bd update --metadata` for this lane. Use `--set-metadata` exactly as shown
diff --git a/superpowers/assets/workflows/superpowers-brainstorming/{target}.md b/superpowers/assets/workflows/superpowers-brainstorming/{target}.md
index 6e453ccd..103541ee 100644
--- a/superpowers/assets/workflows/superpowers-brainstorming/{target}.md
+++ b/superpowers/assets/workflows/superpowers-brainstorming/{target}.md
@@ -6,7 +6,7 @@ preserve the normalized requirements path and approval metadata for the
 downstream planning lane.
 
 Artifact validation: this step is gated by
-`.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact
+the pack-owned `build-artifact-valid.sh` check, which validates the artifact
 recorded at `gc.build.requirements_path` (fallback `gc.var.requirements_path`)
 against schema `gc.build.requirements.v1`. Approval metadata alone does not
 satisfy it; the artifact itself must be valid.
@@ -22,8 +22,10 @@ satisfy it; the artifact itself must be valid.
   content, and add a matching Markdown coverage table and any missing required
   section.
 - On every attempt, from `$GC_RIG_ROOT`, run the artifact validator with the
-  claimed bead id and fix any error before setting `gc.outcome=pass`:
-  `GC_BEAD_ID=<claimed-step-id> .gc/scripts/checks/build-artifact-valid.sh`.
+  claimed bead id and fix any error before setting `gc.outcome=pass`. The validator is the script
+  recorded as `gc.check_path` on the validation loop control bead (the
+  dependent of this step bead whose `gc.kind` is `ralph`):
+  `GC_BEAD_ID=<claimed-step-id> "<gc.check_path>"`.
 - Do not close by re-verifying root metadata or approval stamps alone; the
   attempt passes only when the validator passes on the artifact file.
 
diff --git a/superpowers/assets/workflows/superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md b/superpowers/assets/workflows/superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md
index c329d93b..b5533062 100644
--- a/superpowers/assets/workflows/superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md
+++ b/superpowers/assets/workflows/superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md
@@ -5,16 +5,17 @@ artifact path, optional context bundle, and brainstorming approval mode. Use
 workflow root metadata `gc.var.brainstorming_approval_mode` when present;
 otherwise default to `autonomous`.
 
-Create the brainstorming artifact directory under the build artifact root and
-ensure the rig-local script cache contains the imported `gc` pack checks. If
-`.gc/scripts/checks/design-review-approved.sh` is missing, locate the imported
-`gc` formula search path with `gc formula show superpowers-build --json`, use
-its sibling `../assets/scripts` directory as the source, and refresh
-`.gc/scripts` from that directory.
+Create the brainstorming artifact directory under the build artifact root.
+The design-approval and written-spec loops' `design-review-approved.sh` gate
+resolves from the gascity pack's own assets. The spec-feedback lane still runs
+the artifact validator from the rig-local script cache: if
+`.gc/scripts/validate_build_artifact.py` is missing, locate the imported `gc`
+formula search path with `gc formula show superpowers-build --json`, use its
+sibling `../assets/scripts` directory as the source, and refresh `.gc/scripts`
+from that directory.
 
 Write a compact context note for the design-approval loop and written-spec
-loop. Confirm that `.gc/scripts/checks/design-review-approved.sh` is
-executable.
+loop.
 
 Do not invoke provider-native subagents or upstream plugin runtime commands.
 This Gas City graph stage is the delegation mechanism.
diff --git a/superpowers/assets/workflows/superpowers-build/decompose.md b/superpowers/assets/workflows/superpowers-build/decompose.md
index 1e1f1f5d..bdec9b05 100644
--- a/superpowers/assets/workflows/superpowers-build/decompose.md
+++ b/superpowers/assets/workflows/superpowers-build/decompose.md
@@ -40,4 +40,4 @@ is ready for drain before closing.
 
 Do not invoke provider-native subagents or upstream plugin runtime commands.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.decomposition_path` (fallback `gc.var.decomposition_path`) against schema `gc.build.decomposition.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.decomposition_path` (fallback `gc.var.decomposition_path`) against schema `gc.build.decomposition.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-build/finalize.md b/superpowers/assets/workflows/superpowers-build/finalize.md
index cc2e907b..a45da553 100644
--- a/superpowers/assets/workflows/superpowers-build/finalize.md
+++ b/superpowers/assets/workflows/superpowers-build/finalize.md
@@ -38,4 +38,4 @@ build-base finalize outcome on the workflow root bead.
 
 Do not invoke provider-native subagents or upstream plugin runtime commands.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.final_report_path` against schema `gc.build.final-report.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.final_report_path` against schema `gc.build.final-report.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-build/plan.md b/superpowers/assets/workflows/superpowers-build/plan.md
index 3e8b3846..9ef7977c 100644
--- a/superpowers/assets/workflows/superpowers-build/plan.md
+++ b/superpowers/assets/workflows/superpowers-build/plan.md
@@ -17,4 +17,4 @@ approved requirements identify additional source-code work.
 
 Do not invoke provider-native subagents or upstream plugin runtime commands.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.plan_path` (fallback `gc.var.plan_path`) against schema `gc.build.plan.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.plan_path` (fallback `gc.var.plan_path`) against schema `gc.build.plan.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-build/requirements.md b/superpowers/assets/workflows/superpowers-build/requirements.md
index 38ffcafe..0bc61041 100644
--- a/superpowers/assets/workflows/superpowers-build/requirements.md
+++ b/superpowers/assets/workflows/superpowers-build/requirements.md
@@ -6,4 +6,4 @@ consumed by the planning lane.
 
 Do not invoke provider-native subagents or upstream plugin runtime commands.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.requirements_path` (fallback `gc.var.requirements_path`) against schema `gc.build.requirements.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.requirements_path` (fallback `gc.var.requirements_path`) against schema `gc.build.requirements.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-build/review.md b/superpowers/assets/workflows/superpowers-build/review.md
index 338db368..ab1ccaea 100644
--- a/superpowers/assets/workflows/superpowers-build/review.md
+++ b/superpowers/assets/workflows/superpowers-build/review.md
@@ -11,4 +11,4 @@ report path and records that path on the workflow root bead as
 `gc.build.review_report_path` before closing. Use
 `gc bd update "<workflow-root-id>" --set-metadata "gc.build.review_report_path=<absolute path>"`.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.review_report_path` against schema `gc.build.review.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.review_report_path` against schema `gc.build.review.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-code-review/{target}.md b/superpowers/assets/workflows/superpowers-code-review/{target}.md
index dd3d2fd8..0ef11850 100644
--- a/superpowers/assets/workflows/superpowers-code-review/{target}.md
+++ b/superpowers/assets/workflows/superpowers-code-review/{target}.md
@@ -63,8 +63,10 @@ write, so publish the review report explicitly before closing:
   Do not use `gc bd update --metadata 'key=value'`; `--metadata` only accepts
   a JSON object.
 - From `$GC_RIG_ROOT`, run the artifact validator with the claimed bead id and
-  fix any error before setting `gc.outcome=pass`:
-  `GC_BEAD_ID=<claimed-step-id> .gc/scripts/checks/build-artifact-valid.sh`.
+  fix any error before setting `gc.outcome=pass`. The validator is the script
+  recorded as `gc.check_path` on the validation loop control bead (the
+  dependent of this step bead whose `gc.kind` is `ralph`):
+  `GC_BEAD_ID=<claimed-step-id> "<gc.check_path>"`.
 - On repair attempts (`gc.attempt` greater than 1), first read the validator
   errors from `gc.attempt_log` on the validation loop control bead (the
   dependent of this step bead) and fix every listed error in place.
diff --git a/superpowers/assets/workflows/superpowers-decomposition/decompose.md b/superpowers/assets/workflows/superpowers-decomposition/decompose.md
index 9a80f8c4..c700f030 100644
--- a/superpowers/assets/workflows/superpowers-decomposition/decompose.md
+++ b/superpowers/assets/workflows/superpowers-decomposition/decompose.md
@@ -2,4 +2,4 @@ Translate `{{plan_path}}` and optional context `{{context_path}}` into a
 Superpowers implementation convoy. Record `{{decomposition_path}}` if the
 caller provided a decomposition artifact path.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.decomposition_path` (fallback `gc.var.decomposition_path`) against schema `gc.build.decomposition.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.decomposition_path` (fallback `gc.var.decomposition_path`) against schema `gc.build.decomposition.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-development/implement-item.md b/superpowers/assets/workflows/superpowers-development/implement-item.md
index f8d338ed..76be791d 100644
--- a/superpowers/assets/workflows/superpowers-development/implement-item.md
+++ b/superpowers/assets/workflows/superpowers-development/implement-item.md
@@ -13,4 +13,4 @@ compact task context note for the following implementation steps.
 Do not edit source files in the launcher checkout. Do not invoke
 provider-native subagents or upstream plugin runtime commands.
 
-Artifact validation: this step is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the summary recorded at `gc.implementation.summary_path` (fallbacks `gc.build.implementation_summary_path`, then `gc.var.summary_path`) against schema `gc.build.implementation-summary.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the summary in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the summary.
+Artifact validation: this step is gated by the pack-owned `build-artifact-valid.sh` check, which validates the summary recorded at `gc.implementation.summary_path` (fallbacks `gc.build.implementation_summary_path`, then `gc.var.summary_path`) against schema `gc.build.implementation-summary.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the summary in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the summary.
diff --git a/superpowers/assets/workflows/superpowers-development/implement.md b/superpowers/assets/workflows/superpowers-development/implement.md
index 276730b9..507562b1 100644
--- a/superpowers/assets/workflows/superpowers-development/implement.md
+++ b/superpowers/assets/workflows/superpowers-development/implement.md
@@ -16,4 +16,4 @@ steps.
 Do not edit source files in the launcher checkout. Do not invoke
 provider-native subagents or upstream plugin runtime commands.
 
-Artifact validation: this step is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the summary recorded at `gc.implementation.summary_path` (fallbacks `gc.build.implementation_summary_path`, then `gc.var.summary_path`) against schema `gc.build.implementation-summary.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the summary in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the summary.
+Artifact validation: this step is gated by the pack-owned `build-artifact-valid.sh` check, which validates the summary recorded at `gc.implementation.summary_path` (fallbacks `gc.build.implementation_summary_path`, then `gc.var.summary_path`) against schema `gc.build.implementation-summary.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the summary in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the summary.
diff --git a/superpowers/assets/workflows/superpowers-plan-review/{target}.md b/superpowers/assets/workflows/superpowers-plan-review/{target}.md
index c0928cb7..0d2eef03 100644
--- a/superpowers/assets/workflows/superpowers-plan-review/{target}.md
+++ b/superpowers/assets/workflows/superpowers-plan-review/{target}.md
@@ -29,14 +29,16 @@ Failure path:
   and a concise `gc.failure_reason` that points at the blocking finding.
 
 Plan artifact validation: this step is gated by
-`.gc/scripts/checks/build-artifact-valid.sh`, which validates the plan
+the pack-owned `build-artifact-valid.sh` check, which validates the plan
 recorded at workflow root metadata `gc.build.plan_path` (fallback
 `gc.var.plan_path`) against schema `gc.build.plan.v1`. Plan-review fix lanes
 edit the plan in place, so re-validate it here before closing:
 
 - From `$GC_RIG_ROOT`, run the artifact validator with the claimed bead id and
-  fix any error before setting `gc.outcome=pass`:
-  `GC_BEAD_ID=<claimed-step-id> .gc/scripts/checks/build-artifact-valid.sh`.
+  fix any error before setting `gc.outcome=pass`. The validator is the script
+  recorded as `gc.check_path` on the validation loop control bead (the
+  dependent of this step bead whose `gc.kind` is `ralph`):
+  `GC_BEAD_ID=<claimed-step-id> "<gc.check_path>"`.
 - Repair the plan in place and keep its YAML front matter intact. Its
   front-matter `status` must be one of `draft`, `questions`, `approved`,
   `changes_required`, `blocked`, or `superseded`. Replace any other value
diff --git a/superpowers/assets/workflows/superpowers-plan-review/{target}.setup-superpowers-plan-review.md b/superpowers/assets/workflows/superpowers-plan-review/{target}.setup-superpowers-plan-review.md
index dea466bb..aa5a7e95 100644
--- a/superpowers/assets/workflows/superpowers-plan-review/{target}.setup-superpowers-plan-review.md
+++ b/superpowers/assets/workflows/superpowers-plan-review/{target}.setup-superpowers-plan-review.md
@@ -22,7 +22,7 @@ Update workflow root metadata before closing:
 The context file must state the loop contract: the plan-document-review lane
 writes `design_review.review_verdict=approve|iterate`; the apply-plan-feedback
 lane owns `design_review.verdict=done|iterate` for
-`.gc/scripts/checks/design-review-approved.sh`.
+`design-review-approved.sh`.
 
 Close this setup bead with `gc.outcome=pass` and
 `design_review.output_path=<context path>`.
diff --git a/superpowers/assets/workflows/superpowers-planning/plan.md b/superpowers/assets/workflows/superpowers-planning/plan.md
index eee4429c..0ff1154b 100644
--- a/superpowers/assets/workflows/superpowers-planning/plan.md
+++ b/superpowers/assets/workflows/superpowers-planning/plan.md
@@ -2,4 +2,4 @@ Use Superpowers plan writing to create the implementation plan at
 `{{plan_path}}`. Preserve the requirements artifact and keep external
 publication out of this methodology step.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.plan_path` (fallback `gc.var.plan_path`) against schema `gc.build.plan.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.plan_path` (fallback `gc.var.plan_path`) against schema `gc.build.plan.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-planning/requirements.md b/superpowers/assets/workflows/superpowers-planning/requirements.md
index 3a0ff793..cba1589f 100644
--- a/superpowers/assets/workflows/superpowers-planning/requirements.md
+++ b/superpowers/assets/workflows/superpowers-planning/requirements.md
@@ -3,4 +3,4 @@ requirements to `{{requirements_path}}` when supplied. The approval mode is
 controlled by the formula variable, while adapter lifecycle state stays outside
 this methodology step.
 
-Artifact validation: this stage is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the artifact recorded at `gc.build.requirements_path` (fallback `gc.var.requirements_path`) against schema `gc.build.requirements.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
+Artifact validation: this stage is gated by the pack-owned `build-artifact-valid.sh` check, which validates the artifact recorded at `gc.build.requirements_path` (fallback `gc.var.requirements_path`) against schema `gc.build.requirements.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the artifact in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the artifact.
diff --git a/superpowers/assets/workflows/superpowers-review/write-report.md b/superpowers/assets/workflows/superpowers-review/write-report.md
index e71f2b47..630262fa 100644
--- a/superpowers/assets/workflows/superpowers-review/write-report.md
+++ b/superpowers/assets/workflows/superpowers-review/write-report.md
@@ -3,4 +3,4 @@ Run Superpowers code review for `{{subject_path}}` with optional context
 `{{report_path}}`; do not post comments, push branches, or finalize external
 state here.
 
-Artifact validation: this step is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which validates the report recorded at `gc.build.code_review_report_path` (fallback `gc.build.review_report_path`, then `gc.var.report_path`) against schema `gc.build.review.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the report in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the report.
+Artifact validation: this step is gated by the pack-owned `build-artifact-valid.sh` check, which validates the report recorded at `gc.build.code_review_report_path` (fallback `gc.build.review_report_path`, then `gc.var.report_path`) against schema `gc.build.review.v1`. On repair attempts (`gc.attempt` greater than 1), read the validator errors from `gc.attempt_log` on the validation loop control bead (the dependent of this step bead) and repair the report in place instead of rewriting it. Two bounded repair attempts follow the first failure; exhausting them closes this stage with `gc.outcome=fail` and machine-readable validation errors that block downstream stages. Never ask questions in headless mode; record unresolved ambiguity inside the report.
diff --git a/superpowers/formulas/superpowers-brainstorming.formula.toml b/superpowers/formulas/superpowers-brainstorming.formula.toml
index 61fc5936..73834a48 100644
--- a/superpowers/formulas/superpowers-brainstorming.formula.toml
+++ b/superpowers/formulas/superpowers-brainstorming.formula.toml
@@ -34,7 +34,7 @@ max_attempts = 6
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/design-review-approved.sh"
+path = "../assets/scripts/checks/design-review-approved.sh"
 timeout = "10m"
 
 [[template.children]]
@@ -62,7 +62,7 @@ max_attempts = 6
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/design-review-approved.sh"
+path = "../assets/scripts/checks/design-review-approved.sh"
 timeout = "10m"
 
 [[template.children]]
@@ -104,5 +104,5 @@ max_attempts = 3
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
diff --git a/superpowers/formulas/superpowers-build.formula.toml b/superpowers/formulas/superpowers-build.formula.toml
index 8dddd557..67f533f7 100644
--- a/superpowers/formulas/superpowers-build.formula.toml
+++ b/superpowers/formulas/superpowers-build.formula.toml
@@ -74,7 +74,7 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
 
 [[steps]]
@@ -97,7 +97,7 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
 
 [[steps]]
@@ -151,5 +151,5 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
diff --git a/superpowers/formulas/superpowers-code-review.formula.toml b/superpowers/formulas/superpowers-code-review.formula.toml
index 88855c5c..fc770674 100644
--- a/superpowers/formulas/superpowers-code-review.formula.toml
+++ b/superpowers/formulas/superpowers-code-review.formula.toml
@@ -40,7 +40,7 @@ max_attempts = 6
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/implementation-review-approved.sh"
+path = "../assets/scripts/checks/implementation-review-approved.sh"
 timeout = "10m"
 
 [[template.children]]
@@ -75,5 +75,5 @@ max_attempts = 3
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
diff --git a/superpowers/formulas/superpowers-decomposition.formula.toml b/superpowers/formulas/superpowers-decomposition.formula.toml
index aac46ff3..9ea4591f 100644
--- a/superpowers/formulas/superpowers-decomposition.formula.toml
+++ b/superpowers/formulas/superpowers-decomposition.formula.toml
@@ -19,6 +19,6 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
 
diff --git a/superpowers/formulas/superpowers-development-item.formula.toml b/superpowers/formulas/superpowers-development-item.formula.toml
index 6fdb2892..b43cc612 100644
--- a/superpowers/formulas/superpowers-development-item.formula.toml
+++ b/superpowers/formulas/superpowers-development-item.formula.toml
@@ -29,7 +29,7 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
 
 [[steps]]
diff --git a/superpowers/formulas/superpowers-development.formula.toml b/superpowers/formulas/superpowers-development.formula.toml
index 0f686e22..b5cde8cf 100644
--- a/superpowers/formulas/superpowers-development.formula.toml
+++ b/superpowers/formulas/superpowers-development.formula.toml
@@ -28,7 +28,7 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
 
 [[steps]]
diff --git a/superpowers/formulas/superpowers-plan-review.formula.toml b/superpowers/formulas/superpowers-plan-review.formula.toml
index db9f21e5..29b586f7 100644
--- a/superpowers/formulas/superpowers-plan-review.formula.toml
+++ b/superpowers/formulas/superpowers-plan-review.formula.toml
@@ -27,7 +27,7 @@ max_attempts = 6
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/design-review-approved.sh"
+path = "../assets/scripts/checks/design-review-approved.sh"
 timeout = "10m"
 
 [[template.children]]
@@ -55,5 +55,5 @@ max_attempts = 3
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
diff --git a/superpowers/formulas/superpowers-planning.formula.toml b/superpowers/formulas/superpowers-planning.formula.toml
index 5472c200..a322cdff 100644
--- a/superpowers/formulas/superpowers-planning.formula.toml
+++ b/superpowers/formulas/superpowers-planning.formula.toml
@@ -34,7 +34,7 @@ max_attempts = 3
 
 [steps.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/build-artifact-valid.sh"
+path = "../assets/scripts/checks/build-artifact-valid.sh"
 timeout = "5m"
 
 [[steps]]
diff --git a/superpowers/formulas/superpowers-task-review.formula.toml b/superpowers/formulas/superpowers-task-review.formula.toml
index fcfa69e4..ccd70277 100644
--- a/superpowers/formulas/superpowers-task-review.formula.toml
+++ b/superpowers/formulas/superpowers-task-review.formula.toml
@@ -33,7 +33,7 @@ max_attempts = 6
 
 [template.check.check]
 mode = "exec"
-path = ".gc/scripts/checks/implementation-review-approved.sh"
+path = "../assets/scripts/checks/implementation-review-approved.sh"
 timeout = "10m"
 
 [[template.children]]
```

The integration pack's copies are `superpowers-development`,
`superpowers-development-item`, `superpowers-code-review` and
`superpowers-task-review`, the four formulas the continuation reaches. Each
differs from upstream's file by the one substitution and a six-line provenance
header, which stays out of this patch, and is pinned by digest in
`methodologies/superpowers/upstream.toml`.

## Left as they are

- Two Superpowers prompts run `python3 .gc/scripts/validate_build_artifact.py`
  from the rig, in three calls
  (`superpowers-plan-review/{target}.apply-plan-feedback.md` twice and
  `superpowers-brainstorming/{target}.apply-spec-feedback.md` once). That path
  is not a check path and neither upstream test forbids it. The script reaches
  the rig only through the cache the brainstorming setup refreshes, which is why
  the patch keeps that refresh. The cache does not make the calls work on its
  own: the validator reads its schemas from `schemas/build` two directories
  above its own file, which for the cached copy is `<rig>/schemas/build`, and
  neither the setup nor the two prompts provide them. Upstream's inference gate
  copies the schemas there as well as the scripts. This is so at `0b0d962`
  before the patch too. Moving the calls to the pack's own script, which finds
  the pack's schemas, needs a way to name it from a prompt that the gascity
  pack's prompts do not show, and the continuation does not reach these lanes.
  A follow-up can take the calls and the refresh together.
- The Compound Engineering, BMAD and gstack packs use the same path in their own
  formulas and prompts. BMAD's story-development formulas are pinned to it by a
  test on purpose. They are named as follow-ups, not tested here.

## Pull request text

**Title:** `superpowers: resolve check scripts from the gascity pack's assets`

**Body:**

> The gascity pack's formulas name their check scripts as
> `../assets/scripts/checks/<script>`, which Gas City resolves through the
> formula layers to the script the pack ships, so a rig needs no installed copy
> (#194, fixing #193). Superpowers still uses launcher-local check paths. Its
> brainstorming setup requests a cache copy, but importing the pack alone does
> not provide one. CI does not notice, because the inference gate copies
> `assets/scripts` into `<rig>/.gc/scripts` before it runs.
>
> This moves the nine Superpowers formulas that carry the old path (fifteen
> lines) to the pack-relative form, and brings the seventeen prompts that name
> it to the wording the gascity prompts use: the gate is "the pack-owned
> `build-artifact-valid.sh` check", the self-run line runs the `gc.check_path`
> recorded on the loop control bead, and the brainstorming setup no longer keys
> its script cache on a check. It keeps the cache for the spec-feedback lane,
> which still runs `validate_build_artifact.py` from the rig.
>
> Two cases in `test_derived_pack_compatibility.py` cover the formulas and the
> prompts the way the gascity pack's tests cover its own; they fail at
> `0b0d962` and pass with this change. The three `test_formula_assets.py`
> expectations for the brainstorming expansion move to the new path.
>
> Not covered: the two prompts that run
> `python3 .gc/scripts/validate_build_artifact.py` from the rig, with the cache
> they need, and the same path in the other three methodology packs.
