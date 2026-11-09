# Superpowers: check paths that resolve to the gascity pack's scripts

Upstream project: gascity-packs, the `superpowers` pack. State: document
written, awaiting its cold review. Nothing is filed.

Superpowers' formulas gate their steps on `.gc/scripts/checks/<script>`, a path
that nothing creates in a rig. The gascity pack's own formulas moved to
`../assets/scripts/checks/<script>`, which Gas City resolves through the formula
layers to the script the pack ships. The integration pack in this repository
carries a copy of each Superpowers formula the continuation reaches, with that
one string changed. Those copies are the part of this patch the continuation
needs; the pin bump that takes the fix into the Superpowers pack retires them.

## The failure

A check path that does not start with `../assets/` is not resolved through the
layers. Gas City looks it up under the step's work directory, so
`.gc/scripts/checks/build-artifact-valid.sh` is a file that has to exist in the
rig. The gascity pack's requirements ledger says so for its own formulas: they
"use paths relative to the defining formula layer", Gas City resolves them at
parse time "to the absolute script in the highest-priority formula layer that
ships it", and "a target rig is not required to install a copy of the validator".
Its own tests enforce it: `test_formula_checks_resolve_from_versioned_pack_assets`
forbids `.gc/scripts/checks/` in every gascity formula, and
`test_pack_prompts_do_not_send_agents_to_launcher_local_checks` forbids it in
every gascity prompt.

Nine Superpowers formulas still use the old path, in fifteen places, and
seventeen of its prompts name it. In a rig that imports `superpowers` and has no
installed copy, the compiled `gc.check_path` stays the literal relative
`.gc/scripts/checks/...`, and the step's gate cannot run. Upstream's CI does not
see this because its inference gate, `scripts/gascity_pack_inference_gate.py`,
calls `materialize_pack_check_scripts`, which copies `assets/scripts` into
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
index 998bcb80..4d022fbb 100755
--- a/gascity/tests/test_derived_pack_compatibility.py
+++ b/gascity/tests/test_derived_pack_compatibility.py
@@ -276,6 +276,39 @@ class DerivedPackCompatibilityTests(unittest.TestCase):
                     expected["implementation_item_formula"],
                 )
 
+    def test_superpowers_checks_resolve_from_pack_assets(self) -> None:
+        """gc resolves only the documented `../assets/<rel>` check path through
+        the formula layers; a `.gc/scripts/checks/` path is looked up under
+        the step's work directory, where nothing in a rig creates it."""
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

    python3 -m unittest test_derived_pack_compatibility

Observed on 2026-11-09: with only the two new cases, the first fails for each
of the nine formulas (`superpowers-brainstorming`, `superpowers-build`,
`superpowers-code-review`, `superpowers-decomposition`,
`superpowers-development`, `superpowers-development-item`,
`superpowers-plan-review`, `superpowers-planning` and `superpowers-task-review`)
and the second for seventeen prompts; the file's other ten tests pass. With the
patch all twelve pass. The whole `gascity/tests` suite has seven failures at
`0b0d962`, all in `test_city_claim_command_*`, caused by `python3` missing from
the `PATH` the test gives `gc gc claim` in the environment used; the same seven
fail with the patch and no other test changes. Before the three expectations in
`test_formula_assets.py` were updated, one more test failed
(`test_superpowers_brainstorming_expansion_preserves_stock_loops`), which is
why they are part of the patch.

## The patch

For the formulas, one substitution, which changes fifteen lines in nine files:

    sed -i 's#\.gc/scripts/checks/#../assets/scripts/checks/#' superpowers/formulas/*.formula.toml

For the prompts, in `superpowers/assets/workflows/`, the wording of the gascity
pack's own prompts:

- "this step is gated by `.gc/scripts/checks/build-artifact-valid.sh`, which
  validates" becomes "gated by the pack-owned `build-artifact-valid.sh` check,
  which validates", in thirteen prompts. This is the sentence
  `gascity/assets/workflows/do-work/implement.md` uses.
- In `superpowers-code-review/{target}.md`, `superpowers-plan-review/{target}.md` and
  `superpowers-brainstorming/{target}.md`, the self-run line
  `GC_BEAD_ID=<claimed-step-id> .gc/scripts/checks/build-artifact-valid.sh`
  becomes `GC_BEAD_ID=<claimed-step-id> "<gc.check_path>"`, and the sentence
  before it says that the validator is the script recorded as `gc.check_path`
  on the validation loop control bead, as `gascity/assets/workflows/review/write-report.md`
  does.
- In two prompts that name `design-review-approved.sh` in prose, the name loses
  its `.gc/scripts/checks/` prefix.
- `superpowers-brainstorming/{target}.setup-superpowers-brainstorming.md` told the agent
  to refresh the rig's `.gc/scripts` from the imported pack. It now says what
  `gascity/assets/workflows/github-issue-fix-design-review-work/{target}.setup-design-review.md`
  says: do not copy or delete any `.gc/scripts` tree, because the gate resolves
  from the pack's own assets.

Changed together: 9 formulas (15 lines), 17 prompts, and the tests above; 28
files, 83 insertions and 47 deletions. As the prompt that held the self-run line
shows (`superpowers-plan-review/{target}.md`):

```diff
-- From `$GC_RIG_ROOT`, run the artifact validator with the claimed bead id and
-  fix any error before setting `gc.outcome=pass`:
-  `GC_BEAD_ID=<claimed-step-id> .gc/scripts/checks/build-artifact-valid.sh`.
+- From `$GC_RIG_ROOT`, run the artifact validator with the claimed bead id and
+  fix any error before setting `gc.outcome=pass`. The validator is the script
+  recorded as `gc.check_path` on the validation loop control bead (the
+  dependent of this step bead whose `gc.kind` is `ralph`):
+  `GC_BEAD_ID=<claimed-step-id> "<gc.check_path>"`.
```

The integration pack's copies are `superpowers-development`,
`superpowers-development-item`, `superpowers-code-review` and
`superpowers-task-review`, the four formulas the continuation reaches, each
differing from upstream's file by the one substitution and pinned by digest in
`methodologies/superpowers/upstream.toml`.

## Left as they are

- Three Superpowers prompts run `python3 .gc/scripts/validate_build_artifact.py`
  from the rig (`superpowers-plan-review/{target}.apply-plan-feedback.md` twice and
  `superpowers-brainstorming/{target}.apply-spec-feedback.md` once). That path is
  not a check path and neither upstream test forbids it, but it has the same
  gap: nothing creates it in a rig. The patch does not change it, because the
  gascity pack has no prompt that shows the pack-relative way to call that
  script, and the continuation does not reach these lanes.
- The Compound Engineering, BMAD and gstack packs use the same path in their own
  formulas and prompts. BMAD's story-development formulas are pinned to it by a
  test on purpose. They are named as follow-ups, not tested here.

## Pull request text

**Title:** `superpowers: resolve check scripts from the gascity pack's assets`

**Body:**

> The gascity pack's formulas name their check scripts as
> `../assets/scripts/checks/<script>`, which Gas City resolves through the
> formula layers to the script the pack ships, so a rig needs no installed copy.
> The Superpowers formulas still name `.gc/scripts/checks/<script>`, which
> nothing creates in a rig. CI does not notice, because the inference gate copies
> `assets/scripts` into `<rig>/.gc/scripts` before it runs.
>
> This changes the nine Superpowers formulas that carry the old path (fifteen
> lines) to the pack-relative form, and brings the seventeen prompts that name it
> to the wording the gascity prompts use: the gate is "the pack-owned
> `build-artifact-valid.sh` check", the self-run line runs the `gc.check_path`
> recorded on the loop control bead, and the brainstorming setup no longer
> refreshes a `.gc/scripts` cache.
>
> Two cases in `test_derived_pack_compatibility.py` cover the formulas and the
> prompts the way the gascity pack's tests cover its own, and the three
> `test_formula_assets.py` expectations for the brainstorming expansion move to
> the new path. The same seven `test_city_claim_command_*` cases fail before and
> after in my environment (`python3` is not on the `PATH` those tests give
> `gc gc claim`).
>
> Not covered: three prompts that run `python3 .gc/scripts/validate_build_artifact.py`,
> and the same path in the other three methodology packs.
