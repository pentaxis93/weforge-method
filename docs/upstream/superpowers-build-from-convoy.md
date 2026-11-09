# Superpowers: a continuation from a convoy

Upstream project: gascity-packs, the `superpowers` pack. State: its cold review
ran on 2026-11-09 and its changes are applied; the order of filing stands with
the operator. Nothing is filed.

Gas City starts a build from the middle when an implementation convoy already
exists: `build-from-convoy` is the entry, and its base formula, `build-from-convoy-base`,
leaves the methodology's stages to a derived pack. No methodology pack has
written that entry, so a city that imports Superpowers and continues from a
convoy runs Gas City's defaults where Superpowers' stages belong. This document
shows the gap on upstream's own tests, gives the formula that closes it for
Superpowers, and holds the text of the pull request. The integration pack in
this repository carries the formula as
`methodologies/superpowers/formulas/superpowers-build-from-convoy.formula.toml`,
and that file is the patch: it is added unchanged to `superpowers/formulas/`.
The pin bump that takes it into the Superpowers pack retires the integration
pack's copy.

## The gap

The gascity pack's README tells methodology packs that want the `build-from-*`
entrypoints to "extend the matching `build-from-*-base` formula and override
selector defaults, routes, drain item formulas, or review expansions instead of
copying the suffix graph". The Superpowers pack extends `build-base` for its
whole pipeline, `superpowers-build`, and fills the same slots there: its drains
name `superpowers-development` and `superpowers-development-item`, and its review
expands `superpowers-code-review`. It has no formula that extends
`build-from-convoy-base`. At gascity-packs `0b0d962` none of the four
methodology packs (Superpowers, Compound Engineering, BMAD, gstack) names a
`build-from-*` formula at all. gascity-packs' `main` at `2a3b142`, read on
2026-11-07 when this change was designed and not read again since, had none
either.

A city that imports `superpowers` therefore gets only the gascity pack's default
`build-from-convoy`. As its bases are written at `0b0d962`, it drains the convoy
with `do-work` and `do-work-item` (`build-from-convoy-base`), and its review
step runs under `gc.implementation-reviewer` (`build-from-review-base`), with no
Superpowers lane at all.
`superpowers-build` runs the Superpowers stages, but it starts at requirements
and cannot take an existing convoy.

## Reproduction on upstream's test scaffolding

The reproduction is a test in the form of
`gascity/tests/test_derived_pack_compatibility.py`, which already enforces the
compatibility claims for every derived pack, and needs only upstream's tree and
Python. It is structural: it shows the entry is missing, and runs no workflow.
It asserts that the Superpowers pack ships a cataloged child of
`build-from-convoy-base` whose drains name its own item formulas and whose review
expands its own code review. The other three methodology packs lack the same
entry; they are named as follow-ups and not tested here.

```diff
diff --git a/gascity/tests/test_derived_pack_compatibility.py b/gascity/tests/test_derived_pack_compatibility.py
index 998bcb80..dc995070 100755
--- a/gascity/tests/test_derived_pack_compatibility.py
+++ b/gascity/tests/test_derived_pack_compatibility.py
@@ -276,6 +276,75 @@ class DerivedPackCompatibilityTests(unittest.TestCase):
                     expected["implementation_item_formula"],
                 )
 
+    def test_superpowers_continues_from_an_implementation_convoy(self) -> None:
+        """build-from-convoy-base drains `do-work` and reviews with `review`
+        unless a methodology pack overrides them, as the gascity README tells
+        packs to do, so a derived pack ships its own cataloged continuation."""
+        pack_name = "superpowers"
+        expected = DERIVED_PACKS[pack_name]
+        formula_name = "superpowers-build-from-convoy"
+        formula_path = (
+            PACKS_ROOT / pack_name / "formulas" / f"{formula_name}.formula.toml"
+        )
+        self.assertTrue(
+            formula_path.is_file(),
+            f"{pack_name} must ship {formula_name}",
+        )
+        raw = base_contract.load_formula(PACKS_ROOT / pack_name, formula_name)
+        self.assertEqual(raw["extends"], ["build-from-convoy-base"])
+        self.assertEqual(raw["catalog"]["name"], formula_name)
+
+        methodology = raw["metadata"]["gc"]["methodology"]
+        vocabulary = base_contract.METHODOLOGY_METADATA_VOCABULARY
+        self.assertFalse(set(methodology) - set(vocabulary))
+        self.assertEqual(methodology["implementation_strategy"], "drain")
+        self.assertEqual(
+            set(methodology["allowed_drain_policies"]), {"separate", "same-session"}
+        )
+
+        resolved = base_contract.resolve_formula_from_dirs(
+            pack_formula_dirs(pack_name), formula_name
+        )
+        # A continuation that starts at Implementation selects no planning or
+        # decomposition formula.
+        selector_defaults = {
+            var_name: default
+            for var_name, default in base_contract.methodology_selector_defaults(
+                expected
+            ).items()
+            if var_name not in {"planning_formula", "decomposition_formula"}
+        }
+        selector_defaults["implementation_target"] = expected["implementation_target"]
+        for var_name, default in selector_defaults.items():
+            with self.subTest(selector=var_name):
+                self.assertEqual(resolved["vars"][var_name]["default"], default)
+
+        steps = {step["id"]: step for step in raw["steps"]}
+        # The drains name the pack's own item formulas, not do-work.
+        self.assertEqual(
+            steps["implement"]["drain"]["formula"], expected["implementation_formula"]
+        )
+        self.assertEqual(
+            steps["implement-same-session"]["drain"]["formula"],
+            expected["implementation_item_formula"],
+        )
+        # The review expands the pack's own code review, not `review`.
+        self.assertEqual(steps["review"]["expand"], expected["review_expansion"])
+        # The base's other anchors stay in the resolved sequence.
+        resolved_ids = [step["id"] for step in resolved["steps"]]
+        for anchor in (
+            "prepare-convoy",
+            "implement",
+            "implement-same-session",
+            "prepare-review",
+            "review",
+            "repair-review",
+            "finalize",
+            "publish",
+        ):
+            with self.subTest(anchor=anchor):
+                self.assertIn(anchor, resolved_ids)
+
     def test_route_targets_resolve_to_providerless_agents(self) -> None:
         for pack_name in DERIVED_PACKS:
             pack_root = PACKS_ROOT / pack_name
```

Run from a clone of gascity-packs at `0b0d962`, in `gascity/tests`:

    python3 -m unittest test_derived_pack_compatibility

Observed on 2026-11-09: the file's ten tests pass at `0b0d962`. With only the
new test added, it fails with `superpowers must ship superpowers-build-from-convoy`
and the other ten pass. With the patch below, all eleven pass. The whole
`gascity/tests` suite has seven failures at `0b0d962`, all in
`test_city_claim_command_*` and caused by `python3` missing from the `PATH` the
test gives `gc gc claim` in the environment used; the same seven fail with the
patch, and the patch adds one passing test.

Supplemental, and not part of the reproduction because it needs an installed Gas
City and a city with a rig that imports `superpowers`: in such a rig at
`0b0d962` (observed on 2026-11-09), `gc formula --rig <rig> show build-from-convoy --json`
lists the `build-from-convoy.implement` step with `gc.drain_formula` set to
`do-work`, and the `build-from-convoy.review` step routed to
`gc.implementation-reviewer`. No step mentions a Superpowers formula or role.

## Its dependency on the check-path fix

The continuation's own check, on `finalize`, is already pack-relative
(`../assets/scripts/checks/build-artifact-valid.sh`, as in the base), and its
test passes on upstream alone. What it runs is not. Its drains run
`superpowers-development` and `superpowers-development-item`, which gate each
item on `.gc/scripts/checks/build-artifact-valid.sh` and expand
`superpowers-task-review`, gated on
`.gc/scripts/checks/implementation-review-approved.sh`; its review expands
`superpowers-code-review`, gated on both. At `0b0d962` those are
launcher-relative paths that only a copy installed in the rig satisfies, and
the continuation installs none: the one prompt that asks for the copy is
Superpowers' brainstorming setup, and the continuation starts after
brainstorming. A maintainer who tries the continuation alone on a rig with no
installed copy therefore reaches its first gate with no script there to run.
With the [check-path fix](superpowers-check-paths.md), every gate resolves to
the gascity pack's scripts. In this repository the integration pack's four
copies carry that fix, which hides the dependency here.

## The patch

Add `superpowers/formulas/superpowers-build-from-convoy.formula.toml`. It
extends `build-from-convoy-base`, carries a `[catalog]` entry and the
`[metadata.gc.methodology]` vocabulary of `superpowers-build`, pins the
Superpowers selector defaults (`implementation_target`, `implementation_formula`,
`implementation_item_formula`, `code_review_formula`, `review_fix_formula`), and
overrides four steps under the base's ids:

- `implement` drains `superpowers-development` with a separate context, and
  `implement-same-session` drains `superpowers-development-item` in a shared
  single-lane session with `on_item_failure = "skip_remaining"`, as both
  drains do in `superpowers-build`. The separate drain keeps its default on a
  failed item.
- `review` needs the base's `prepare-review` where `superpowers-build`'s needs
  its own `summarize-implementation`. It expands `superpowers-code-review` with
  the same `expand_vars` and is routed to `superpowers.code-reviewer`.
- `finalize` is `build-from-review-base`'s step with only its route changed to
  `superpowers.finisher`, because a step override replaces the base's step
  whole. It keeps the base's prompt and its artifact check.

`prepare-convoy`, `prepare-review`, `repair-review` and `publish` are inherited.
The formula ships no prompt: every `description_file` resolves to Superpowers'
or gascity's. The patch also adds a stage map and a ledger claim, so that the
pack's documents say what the test enforces:

```diff
diff --git a/superpowers/README.md b/superpowers/README.md
index c5716d32..54bead0e 100644
--- a/superpowers/README.md
+++ b/superpowers/README.md
@@ -141,6 +141,26 @@ Supported modes and drain policies, as declared in
   and `same-session` (drains `superpowers-development-item` in one shared
   single-lane session with `on_item_failure = "skip_remaining"`)
 
+### Continuing from an implementation convoy
+
+`superpowers-build-from-convoy` is Superpowers' entry for `build-from-convoy`:
+it starts when an implementation convoy already exists and runs the stages from
+Implementation on. It extends `build-from-convoy-base` and overrides the four
+steps that name a methodology; `prepare-convoy`, `prepare-review`,
+`repair-review` and `publish` are inherited.
+
+| `build-from-convoy-base` anchor | `superpowers-build-from-convoy` behavior |
+| ------------------------------- | ---------------------------------------- |
+| `prepare-convoy` | Inherited. |
+| `implement` / `implement-same-session` | TDD development drains (`superpowers-development` / `superpowers-development-item`). |
+| `prepare-review` | Inherited. |
+| `review` | Code-review + gap-analysis fanout (`superpowers-code-review` expansion). |
+| `repair-review` | Inherited; the expansion already carries the fix lane and loops to approval. |
+| `finalize` | The base's step, routed to `superpowers.finisher`. |
+| `publish` | Inherited; gated by `push` / `open_pr`. |
+
+It pins the same selector defaults as `superpowers-build`.
+
 ### Per-task TDD and task review
 
 Inside both implementation item formulas, the red/green discipline from the
diff --git a/superpowers/REQUIREMENTS.md b/superpowers/REQUIREMENTS.md
index 06083ea9..36b56656 100644
--- a/superpowers/REQUIREMENTS.md
+++ b/superpowers/REQUIREMENTS.md
@@ -24,6 +24,15 @@ for every derived pack.
   base ids in the base sequence; `prepare` and `publish` remain inherited.
   `superpowers-build` adds no top-level stage of its own, and no base anchor
   is renamed, skipped, or reordered.
+- Convoy continuation: `superpowers/formulas/superpowers-build-from-convoy.formula.toml`
+  declares `extends = ["build-from-convoy-base"]`, a `[catalog]` entry and the
+  same `[metadata.gc.methodology]` vocabulary as `superpowers-build`. It
+  overrides `implement` and `implement-same-session` (draining
+  `superpowers-development` and `superpowers-development-item`), `review`
+  (expanding `superpowers-code-review`) and `finalize` (routed to
+  `superpowers.finisher`); `prepare-convoy`, `prepare-review`, `repair-review`
+  and `publish` remain inherited. It pins the selector defaults of
+  `superpowers-build`.
 - Pack-added structure: the only pack-added steps live inside the item
   formulas, not the build anchor sequence. `superpowers-development` (extends
   `do-work`) and `superpowers-development-item` (extends `do-work-item`)
@@ -152,6 +161,7 @@ Run these from the repository root:
 sed -n '1,10p' superpowers/pack.toml
 grep -n -E '^id = ' gascity/formulas/build-base.formula.toml
 grep -n -E '^extends|^id = |^\[metadata\.gc\.methodology\]|policies|strategy|modes' superpowers/formulas/superpowers-build.formula.toml
+grep -n -E '^extends|^id = |^\[metadata\.gc\.methodology\]|policies|strategy|modes' superpowers/formulas/superpowers-build-from-convoy.formula.toml
 grep -n -A 2 -E '^\[vars\.(interaction_mode|review_mode)\]' gascity/formulas/build-base.formula.toml
 grep -n -E '^extends' superpowers/formulas/superpowers-planning.formula.toml superpowers/formulas/superpowers-decomposition.formula.toml superpowers/formulas/superpowers-review.formula.toml superpowers/formulas/superpowers-fix-loop.formula.toml superpowers/formulas/superpowers-implementation.formula.toml superpowers/formulas/superpowers-development.formula.toml superpowers/formulas/superpowers-development-item.formula.toml
 grep -n -E '^id = |^needs = ' superpowers/formulas/superpowers-development.formula.toml superpowers/formulas/superpowers-development-item.formula.toml  # TDD sequence as durable steps
```

## The review seam

The base's `repair-review` reads the review report, verdict and unresolved
findings from the workflow root, and its `finalize` requires an approved review
and a repair status of `not_needed` or `approved`. The Superpowers review
expansion does not write the base's vocabulary on its target: it sets
`code_review.verdict=done` (or `reported`) there. It does write the base's
carrier on the root, which is what the base reads: the report at
`gc.build.review_report_path`, a `gc.build.review.v1` artifact whose `status` is
`approved` on the approving attempt, and `gc.build.code_review_status`. The base
names no root key for the verdict. The patch therefore needs no extra prompt
lane to translate between them. This was established by reading both sets of
prompts and the compiled steps, not by running a review; the first real run
through the continuation is the check, and the expected result is `repair-review`
closing with `gc.build.repair_status=not_needed` and `finalize` passing.

## Pull request text

**Title:** `superpowers: add superpowers-build-from-convoy`

**Body:**

> `build-from-convoy` continues a build from an existing implementation convoy,
> and the gascity README asks methodology packs that want the `build-from-*`
> entrypoints to extend the matching base. No methodology pack does. In a rig
> that imports `superpowers`, the compiled `build-from-convoy` drains `do-work`
> and reviews with the default `review`, so a convoy continued from Superpowers
> runs none of Superpowers' stages.
>
> This adds `superpowers-build-from-convoy`. It extends `build-from-convoy-base`,
> pins the Superpowers selector defaults, and overrides `implement`,
> `implement-same-session`, `review` and `finalize` under the base's ids: the
> drains name `superpowers-development` and `superpowers-development-item`, the
> review expands `superpowers-code-review` (which carries the fix lane and loops
> to approval), and `finalize` keeps the base's prompt and check, routed to
> `superpowers.finisher`. `prepare-convoy`, `prepare-review`, `repair-review` and
> `publish` are inherited, and the formula ships no prompt of its own.
>
> The README gains the stage map and the ledger a claim for the new entry. A new
> case in `test_derived_pack_compatibility.py` asserts the shape. It fails at
> `0b0d962` and passes with this change, and the rest of the suite is unchanged.
>
> The Superpowers formulas it drains and expands still gate on launcher-local
> check paths at `0b0d962`, so on a rig with no installed copy of the checks it
> needs the change that moves them to the pack's assets.
>
> Not covered: the Compound Engineering, BMAD and gstack packs lack the same
> entry; this change leaves them to follow. The review seam between the
> expansion's record and the base's `repair-review` is read from the prompts
> and the compiled formula and has not yet been run end to end.
