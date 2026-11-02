"""Publish's merge gate runs against strict local gc/forge fixtures."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
CHECK = ROOT / "assets/scripts/checks/merged.sh"
PROPOSAL = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0"
COMMIT = "a4c3816ef06bb1aa03250bb7a97b8634a417b2de"


class PublishTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="publish-check-")
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.log = self.root / "calls.jsonl"
        self.fixture = self.root / "fixture.json"
        self.gc = self.bin / "gc"
        self.forge = self.bin / "forge stub"
        stub = f'''#!{sys.executable}
import json, os, pathlib, sys
with open(os.environ["CALLS"], "a") as log:
    log.write(json.dumps([pathlib.Path(sys.argv[0]).name, sys.argv[1:], os.getcwd()]) + "\\n")
data = json.loads(pathlib.Path(os.environ["FIXTURE"]).read_text())
argv = sys.argv[1:]
if pathlib.Path(sys.argv[0]).name == "gc":
    if argv == ["bd", "show", "iteration", "--json"]:
        result = data["iteration"]
    elif argv == ["bd", "show", "workflow", "--json"]:
        result = data["root"]
    else:
        sys.exit(99)
    print(json.dumps(result))
    sys.exit(data.get("gc_code", 0))
if argv[:1] != ["--repo"] or argv[2:] != ["state", {PROPOSAL!r}]:
    sys.exit(99)
print(data.get("raw_state", json.dumps(data["state"])))
sys.exit(data.get("forge_code", 0))
'''
        for path in (self.gc, self.forge):
            path.write_text(stub)
            path.chmod(0o755)
        # Whitelisted check environment: no inherited planning-store connection.
        self.env = {"PATH": f"{self.bin}:/usr/bin:/usr/local/bin:/bin",
                    "HOME": str(self.root), "BEADS_DIR": str(self.root / ".beads"),
                    "GC_STORE_PATH": str(self.root), "GC_BEAD_ID": "iteration",
                    "WEFORGE_FORGE_CMD": str(self.forge),
                    "CALLS": str(self.log), "FIXTURE": str(self.fixture)}
        self.data = {
            "iteration": [{"id": "iteration", "metadata": {"gc.root_bead_id": "workflow"}}],
            "root": [{"id": "workflow", "metadata": {
                "weforge.forge.propose.id": PROPOSAL,
                "weforge.publish.tested_commit": COMMIT}}],
            "state": {"status": "merged", "head": COMMIT,
                      "merged_commit": COMMIT, "ci": "none"},
        }

    def run_check(self, path=CHECK):
        self.assertTrue(path.is_file(), "merged.sh is missing")
        self.fixture.write_text(json.dumps(self.data))
        return subprocess.run([str(path)], cwd=self.root, env=self.env,
                              capture_output=True, text=True)

    def calls(self):
        return [json.loads(line) for line in self.log.read_text().splitlines()] if self.log.exists() else []

    def test_merged_passes_when_the_proposal_is_merged_on_the_base(self):
        for ci in ("none", "pass"):
            with self.subTest(ci=ci):
                self.data["state"]["ci"] = ci
                result = self.run_check()
                self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls()[:3], [
            ["gc", ["bd", "show", "iteration", "--json"], str(self.root)],
            ["gc", ["bd", "show", "workflow", "--json"], str(self.root)],
            ["forge stub", ["--repo", ".", "state", PROPOSAL], str(self.root)],
        ])

    def test_merged_reads_the_forge_from_the_recorded_rig_repository(self):
        # The merge step records the rig's repository; both readers use it.
        self.data["root"][0]["metadata"]["weforge.publish.repository"] = "/rig"
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls()[-1][:2], ["forge stub", ["--repo", "/rig", "state", PROPOSAL]])
        for repository in ("", " ", 123, None):
            with self.subTest(repository=repository):
                self.data["root"][0]["metadata"]["weforge.publish.repository"] = repository
                self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_fails_while_the_proposal_is_open(self):
        self.data["state"].update(status="open", merged_commit=None)
        self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_fails_when_the_proposal_head_is_not_the_tested_commit(self):
        self.data["state"]["head"] = "b" * 40
        self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_fails_without_a_tested_commit(self):
        for tested in (None, "", " ", 123, []):
            with self.subTest(tested=tested):
                self.data["root"][0]["metadata"]["weforge.publish.tested_commit"] = tested
                self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_allows_a_merge_commit_distinct_from_the_tested_head(self):
        self.data["state"]["merged_commit"] = "b" * 40
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_merged_fails_when_ci_failed_or_is_pending(self):
        for ci in ("fail", "pending", "unknown", None, ""):
            with self.subTest(ci=ci):
                self.data["state"]["ci"] = ci
                self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_fails_without_a_recorded_proposal(self):
        for proposal in (None, "", 123, []):
            with self.subTest(proposal=proposal):
                self.data["root"][0]["metadata"] = {"weforge.forge.propose.id": proposal}
                self.assertNotEqual(self.run_check().returncode, 0)
        self.assertFalse(any(call[0] == "forge stub" for call in self.calls()))

    def test_merged_fails_without_a_merged_commit_or_with_archived_state(self):
        for state in ({"status": "merged", "ci": "none"},
                      {"status": "merged", "merged_commit": "", "ci": "pass"},
                      {"status": "merged", "merged_commit": 123, "ci": "pass"},
                      {"status": "archived", "merged_commit": COMMIT, "ci": "none"}):
            with self.subTest(state=state):
                self.data["state"] = {"head": COMMIT, **state}
                self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_fails_on_forge_errors_or_malformed_state(self):
        for update in ({"forge_code": 1}, {"forge_code": 3}, {"raw_state": "not json"},
                       {"raw_state": "[]"}, {"raw_state": "null"}):
            with self.subTest(update=update):
                self.data.update(forge_code=0)
                self.data.pop("raw_state", None)
                self.data.update(update)
                self.assertNotEqual(self.run_check().returncode, 0)

    def test_merged_fails_on_store_errors_or_missing_bead(self):
        self.data["gc_code"] = 1
        self.assertNotEqual(self.run_check().returncode, 0)
        self.env.pop("GC_BEAD_ID")
        self.assertNotEqual(self.run_check().returncode, 0)
        self.assertFalse(any(call[0] == "forge stub" for call in self.calls()))

    def test_merged_accepts_an_object_root_and_the_root_itself(self):
        self.data["iteration"] = self.data["root"][0]
        self.data["iteration"]["metadata"]["gc.root_bead_id"] = "iteration"
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(self.calls()), 2)

    def test_merged_defaults_to_the_forge_beside_its_own_checks_directory(self):
        self.assertTrue(CHECK.is_file(), "merged.sh is missing")
        scripts = self.root / "pack/assets/scripts"
        (scripts / "checks").mkdir(parents=True)
        copied = scripts / "checks/merged.sh"
        shutil.copy2(CHECK, copied)
        shutil.copy2(self.forge, scripts / "forge")
        self.env.pop("WEFORGE_FORGE_CMD")
        result = self.run_check(copied)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls()[-1][0:2], ["forge", ["--repo", ".", "state", PROPOSAL]])

    def test_the_formula_keeps_upstreams_step_ids_and_vars(self):
        path = ROOT / "formulas/publish.toml"
        self.assertTrue(path.is_file(), "publish override is missing")
        data = tomllib.loads(path.read_text())
        self.assertEqual(data["formula"], "publish")
        self.assertEqual((data["version"], data["contract"], data["internal"], data["target_required"]),
                         (1, "graph.v2", True, False))
        self.assertEqual(data["vars"], {
            "final_report": {"description": "Final report path to publish from.", "required": True},
            "push": {"description": "Positive authorization to push.", "default": "false"},
            "open_pr": {"description": "Positive authorization to open a PR.", "default": "false"}})
        self.assertEqual([s["id"] for s in data["steps"]], ["preflight", "push", "open-pr"])
        self.assertEqual([s.get("needs", []) for s in data["steps"]], [[], ["preflight"], ["push"]])
        self.assertEqual([s["metadata"] for s in data["steps"]], [
            {"gc.run_target": "gc.run-operator"}, {"gc.run_target": "gc.publisher"},
            {"gc.run_target": "gc.publisher"}])
        self.assertEqual([s["description_file"] for s in data["steps"]], [
            "../assets/workflows/publish/preflight.md", "../assets/workflows/publish/propose.md",
            "../assets/workflows/publish/merge.md"])
        for step in data["steps"]:
            self.assertTrue((path.parent / step["description_file"]).is_file())
        check = data["steps"][-1]["check"]
        self.assertEqual(check["max_attempts"], 1)
        self.assertEqual(check["check"]["mode"], "exec")
        self.assertEqual((path.parent / check["check"]["path"]).resolve(), CHECK)
        self.assertEqual(check["check"]["timeout"], "2m")

    def test_no_prompt_names_a_forge_command(self):
        prompts = list((ROOT / "assets/workflows").rglob("*"))
        self.assertTrue(prompts, "publish prompts are missing")
        for path in prompts:
            if path.is_file():
                self.assertNotRegex(path.read_text(), r"\b(?:rad|gh)\s|refs/|git push",
                                    str(path.relative_to(ROOT)))

    def test_slug_is_derived_from_the_part_and_city_epic_is_optional(self):
        for relative in ("publish/preflight.md", "build-base/publish.md",
                         "build-from-review-base/publish.md"):
            with self.subTest(prompt=relative):
                text = " ".join((ROOT / "assets/workflows" / relative).read_text().split())
                for rule in ("part's own labels", "one label other than `member:*`",
                             "none or several", "city epic only when one exists"):
                    self.assertIn(rule, text)

    def test_pointer_slings_name_the_city(self):
        for base in ("build-base", "build-from-review-base"):
            with self.subTest(base=base):
                text = (ROOT / "assets/workflows" / base / "publish.md").read_text()
                self.assertRegex(text, r'gc --city "\$GC_CITY" sling ')

    def test_delivery_worktree_uses_the_canonical_head_and_is_cleaned_after_merge(self):
        propose = " ".join((ROOT / "assets/workflows/publish/propose.md").read_text().split())
        merge = " ".join((ROOT / "assets/workflows/publish/merge.md").read_text().split())
        for rule in ("`branch` and `head`", "<rig>/worktrees/publish-<helper root id>",
                     "from the returned `head`", "--base <base-head>"):
            self.assertIn(rule, propose)
        self.assertIn("remove it and its delivery branch from the rig's repository", merge)
        # The rig's local default branch never advances, so only -D deletes it,
        # and only a branch still at the tested commit is deleted.
        self.assertIn("branch `weforge.publish.branch`, `publish-<helper root id>`", merge)
        self.assertIn("Delete the branch only while its tip is the tested commit", merge)
        self.assertIn("then use `git branch -D`", merge)
        self.assertIn("branch as `weforge.publish.branch`", propose)

    def test_merge_reads_the_forge_from_the_rig_repository_that_outlives_cleanup(self):
        # Cleanup removes the delivery worktree before the iteration closes, so
        # a recovered session's forge state must not depend on it.
        propose = " ".join((ROOT / "assets/workflows/publish/propose.md").read_text().split())
        merge = " ".join((ROOT / "assets/workflows/publish/merge.md").read_text().split())
        self.assertIn("Record the rig's repository as `weforge.publish.repository`", propose)
        self.assertIn("`forge default-branch` runs with the rig's repository as `--repo`", propose)
        self.assertIn("set `--repo` to the rig's repository, `weforge.publish.repository`", merge)
        self.assertNotRegex(merge, r"--repo` (?:to|set to) the delivery worktree")
        self.assertIn("A missing `weforge.publish.repository` is missing evidence", merge)
        self.assertIn("or absent because the merge was found during recovery", merge)
        self.assertLess(merge.index("set `--repo` to the rig's repository"),
                        merge.index("## Recover before considering a merge"))


if __name__ == "__main__":
    unittest.main()
