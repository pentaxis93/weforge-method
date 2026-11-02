"""The forge contract, exercised through strict rad/git subprocess fixtures."""
import copy
import json
import os
import pwd
import runpy
import shutil
from pathlib import Path
import subprocess
import sys
import tempfile
import textwrap
import unittest
from unittest.mock import patch
from types import SimpleNamespace

SCRIPT = Path(__file__).resolve().parents[1] / "assets/scripts/forge"
PATCH = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0"
HEAD = "a4c3816ef06bb1aa03250bb7a97b8634a417b2de"
OLD = "815eb8f4e8c099c7568aed070c71a6f234b85e78"
BASE = "9cf9a7ebe2728cd36886d3735051ec63fb72330a"
REVISION = "0d3904ce81d970a12daecca702b9eeca6de02a93"
RID = "rad:z2LuffJQq988nTwt4xePkdaD8kpYE"
AUTHOR = "did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD"

# Shapes captured with rad 1.10.3: inspect --identity and cob show on patch 33dc1b7.
IDENTITY = {
    "payload": {"xyz.radicle.project": {"defaultBranch": "main",
        "description": "Methodology adapters for agent harnesses", "name": "weforge-method"}},
    "delegates": [AUTHOR], "threshold": 1, "visibility": {"type": "private"},
}

def revision(revision_id, oid, timestamp):
    return {"id": revision_id, "author": {"id": AUTHOR}, "description": [],
            "base": BASE, "oid": oid, "discussion": {"comments": {}, "timeline": []},
            "reviews": {}, "timestamp": timestamp, "resolves": [], "reactions": []}

PATCH_OBJECT = {
    "title": "Read the service enabled switch in method.toml", "author": {"id": AUTHOR},
    "state": {"status": "open", "conflicts": []}, "target": "delegates", "labels": [],
    "merges": {}, "revisions": {REVISION: revision(REVISION, HEAD, 1793511322000),
                               PATCH: revision(PATCH, OLD, 1793510782000)},
    "assignees": [], "timeline": [PATCH, REVISION, "0fea3671b2f4503a8e6786f7364fe8c4aac43cf8"],
    "reviews": {},
}

STUB = textwrap.dedent("""\
    #!{python}
    import json, os, pathlib, sys
    fixture_path = pathlib.Path(os.environ['STUB_FIXTURE'])
    fixture = json.loads(fixture_path.read_text())
    tool = pathlib.Path(sys.argv[0]).name
    argv = sys.argv[1:]
    with open(os.environ['STUB_LOG'], 'a') as log:
        log.write(json.dumps({{'tool': tool, 'argv': argv, 'cwd': os.getcwd(), 'home': os.environ.get('HOME'), 'rad_home': os.environ.get('RAD_HOME')}}) + '\\n')
    key = json.dumps([tool, argv])
    answers = fixture.get(key)
    if not answers:
        print('Unexpected command: ' + key, file=sys.stderr)
        sys.exit(99)
    answer = answers.pop(0)
    fixture_path.write_text(json.dumps(fixture))
    print(answer.get('stdout', ''), end='')
    print(answer.get('stderr', ''), end='', file=sys.stderr)
    sys.exit(answer.get('code', 0))
""")


class ForgeTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.repo = self.root / "repo with spaces"
        self.repo.mkdir()
        self.bin = self.root / "bin"
        self.bin.mkdir()
        for tool in ("rad", "git"):
            executable = self.bin / tool
            executable.write_text(STUB.format(python=sys.executable))
            executable.chmod(0o755)
        self.log = self.root / "calls.jsonl"
        self.fixtures = self.root / "fixtures.json"
        self.answers = {}
        self.env = {k: v for k, v in os.environ.items()
                    if not k.startswith(("GIT_", "WEFORGE_"))}
        self.env.update(PATH=f"{self.bin}{os.pathsep}{os.environ['PATH']}",
                        STUB_LOG=str(self.log), STUB_FIXTURE=str(self.fixtures))
        self.body = self.root / "body.txt"
        self.body.write_text("First paragraph with\na wrapped line.\n\nSecond $(literal) `paragraph`.\n")

    def answer(self, tool, args, stdout="", stderr="", code=0):
        key = json.dumps([tool, args])
        self.answers.setdefault(key, []).append({"stdout": stdout, "stderr": stderr, "code": code})

    def object_answer(self, obj=None):
        self.answer("rad", ["inspect", "--rid"], RID + "\n")
        self.answer("rad", ["cob", "show", "--repo", RID, "--type", "xyz.radicle.patch",
                            "--object", PATCH], json.dumps(obj or PATCH_OBJECT))

    def announce_answer(self, code=0):
        self.answer("rad", ["sync", "--announce", "--replicas", "1"], code=code)

    def identity_answer(self):
        self.answer("rad", ["inspect", "--identity"], json.dumps(IDENTITY))
        self.answer("git", ["fetch", "--no-tags", "rad",
                            "refs/heads/main:refs/weforge/default-branch/main"])
        self.answer("git", ["rev-parse", "--verify",
                            "refs/weforge/default-branch/main^{commit}"], BASE + "\n")

    def run_forge(self, *args, env=None, repo=True):
        # Missing executable is a contract failure, rather than an import error.
        self.assertTrue(SCRIPT.is_file(), "forge executable is missing")
        self.fixtures.write_text(json.dumps(self.answers))
        target = self.repo if repo is True else repo
        result = subprocess.run([str(SCRIPT), *(["--repo", str(target)] if repo else []), *args],
                                cwd=self.repo, env={**self.env, **(env or {})},
                                capture_output=True, text=True)
        self.assertEqual(len(result.stdout.splitlines()), 1, result.stderr)
        self.payload = json.loads(result.stdout)
        self.assertTrue(all(call["cwd"] == str(self.repo) for call in self.calls()))
        return result

    def calls(self):
        return [json.loads(line) for line in self.log.read_text().splitlines()] if self.log.exists() else []

    def git_calls(self):
        return [call["argv"] for call in self.calls() if call["tool"] == "git"]

    def propose_args(self, *extra):
        return ["propose", "--head", HEAD, "--base", BASE, "--title", "gascity-pilot: Forge",
                "--body-file", str(self.body), *extra]

    def message_options(self):
        return ["-o", "patch.message=gascity-pilot: Forge", "-o",
                "patch.message=First paragraph with a wrapped line.", "-o",
                "patch.message=Second $(literal) `paragraph`."]

    def test_default_branch_reads_the_repository_identity(self):
        self.identity_answer()
        result = self.run_forge("default-branch")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"branch": "main", "head": BASE})
        self.assertEqual(self.git_calls(), [
            ["fetch", "--no-tags", "rad", "refs/heads/main:refs/weforge/default-branch/main"],
            ["rev-parse", "--verify", "refs/weforge/default-branch/main^{commit}"],
        ])

    def test_default_branch_fails_closed_when_canonical_fetch_fails(self):
        self.answer("rad", ["inspect", "--identity"], json.dumps(IDENTITY))
        self.answer("git", ["fetch", "--no-tags", "rad",
                            "refs/heads/main:refs/weforge/default-branch/main"],
                    code=1, stderr="canonical fetch failed")
        result = self.run_forge("default-branch")
        self.assertEqual(result.returncode, 1)
        self.assertIn("canonical fetch failed", self.payload["error"])
        self.assertNotIn("head", self.payload)

    def test_default_branch_fetches_the_commit_without_moving_the_callers_branch(self):
        # Real local Git repositories prove the fetch preserves a stale main.
        git = shutil.which("git")
        upstream = self.root / "upstream"
        upstream.mkdir()
        env = {**os.environ, "HOME": str(self.root), "GIT_CONFIG_NOSYSTEM": "1"}

        def local_git(repo, *args):
            result = subprocess.run([git, "-C", str(repo), *args], env=env,
                                    capture_output=True, text=True, check=True)
            return result.stdout.strip()

        for repo, message in ((upstream, "canonical"), (self.repo, "stale local")):
            local_git(repo, "init", "-b", "main")
            local_git(repo, "-c", "user.name=Test", "-c", "user.email=test@example.com",
                      "commit", "--allow-empty", "-m", message)
        canonical = local_git(upstream, "rev-parse", "HEAD")
        stale = local_git(self.repo, "rev-parse", "HEAD")
        self.assertNotEqual(stale, canonical)
        local_git(self.repo, "remote", "add", "rad", str(upstream))
        rad_bin = self.root / "only-rad"
        rad_bin.mkdir()
        (rad_bin / "rad").symlink_to(self.bin / "rad")
        self.answer("rad", ["inspect", "--identity"], json.dumps(IDENTITY))
        result = self.run_forge("default-branch", env={
            "HOME": str(self.root), "PATH": f"{rad_bin}:{os.environ['PATH']}"})
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.payload, {"branch": "main", "head": canonical})
        self.assertEqual(local_git(self.repo, "rev-parse", "main"), stale)
        self.assertEqual(local_git(self.repo, "cat-file", "-t", canonical), "commit")

    def test_default_branch_rejects_a_malformed_canonical_head(self):
        self.answer("rad", ["inspect", "--identity"], json.dumps(IDENTITY))
        self.answer("git", ["fetch", "--no-tags", "rad",
                            "refs/heads/main:refs/weforge/default-branch/main"])
        self.answer("git", ["rev-parse", "--verify",
                            "refs/weforge/default-branch/main^{commit}"], "not-a-commit\n")
        result = self.run_forge("default-branch")
        self.assertEqual(result.returncode, 1)
        self.assertIn("error", self.payload)

    def test_adapter_finds_tools_in_radicle_and_local_bin(self):
        adapter_type = runpy.run_path(str(SCRIPT))["Radicle"]
        for directory in (".radicle/bin", ".local/bin"):
            with self.subTest(directory=directory):
                self.answers = {}
                self.identity_answer()
                self.fixtures.write_text(json.dumps(self.answers))
                home = self.root / directory.replace("/", "-")
                fallback = home / directory
                fallback.mkdir(parents=True)
                for tool in ("rad", "git"):
                    (fallback / tool).symlink_to(self.bin / tool)
                env = {**self.env, "HOME": str(home), "PATH": str(self.root / "no-tools")}
                env.pop("RAD_HOME", None)
                user = SimpleNamespace(pw_dir=str(home), pw_name="fixture-user")
                with patch.dict(os.environ, env, clear=True), patch.object(pwd, "getpwuid", return_value=user):
                    try:
                        result = adapter_type(str(self.repo)).default_branch()
                    except OSError as exc:
                        self.fail(f"installed tools were not found in {directory}: {exc}")
                    self.assertEqual(result, {"branch": "main", "head": BASE})

    def test_propose_rejects_a_local_branch_as_its_base(self):
        args = self.propose_args()
        args[args.index("--base") + 1] = "main"
        result = self.run_forge(*args)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(self.calls(), [], "a branch must not be resolved from the local checkout")

    def whitelist_environment(self, home):
        # A fake Nix profile is the only place either tool can be found.
        runtime = self.root / "runtime"
        runtime.mkdir(exist_ok=True)
        if not (runtime / "python3").exists():
            (runtime / "python3").symlink_to(sys.executable)
        self.env.pop("RAD_HOME", None)
        self.env.pop("HOME", None)
        profile = self.root / "fake-nix-profile/bin"
        profile.mkdir(parents=True)
        for tool in ("rad", "git"):
            (profile / tool).symlink_to(self.bin / tool)
        env = {"PATH": str(runtime), "WEFORGE_NIX_PROFILE_BINS": str(profile)}
        if home is not None:
            env["HOME"] = str(home)
        return env

    def test_adapter_restores_passwd_home_and_nix_tools_under_check_whitelist(self):
        self.object_answer()
        self.identity_answer()
        self.answer("git", ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"])
        self.object_answer(self.merged_object())
        self.announce_answer()
        city = self.root / "city"
        city.mkdir()
        env = self.whitelist_environment(city)
        env["GC_CITY_PATH"] = str(city)
        result = self.run_forge("merge", PATCH, env=env)
        self.assertEqual(result.returncode, 0, result.stdout)
        home = pwd.getpwuid(os.getuid()).pw_dir
        self.assertEqual(self.payload, {"merged_commit": HEAD, "announced": True})
        self.assertEqual({c["tool"] for c in self.calls()}, {"rad", "git"})
        self.assertTrue(all(c["home"] == home for c in self.calls()))
        self.assertTrue(all(c["rad_home"] == home + "/.radicle" for c in self.calls()))

    def test_adapter_restores_home_when_it_is_unset(self):
        self.identity_answer()
        result = self.run_forge("default-branch", env=self.whitelist_environment(None))
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.calls()[0]["home"], pwd.getpwuid(os.getuid()).pw_dir)

    def test_adapter_preserves_non_city_home(self):
        # Replacing an explicit non-city HOME would select the wrong Git config.
        self.identity_answer()
        home = self.root / "explicit home"
        env = self.whitelist_environment(home)
        env["GC_CITY_PATH"] = str(self.root / "city")
        result = self.run_forge("default-branch", env=env)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.calls()[0]["home"], str(home))

    def test_adapter_defaults_rad_home_to_preserved_home(self):
        # Identity lookup must follow the retained HOME, rather than passwd HOME.
        self.identity_answer()
        home = self.root / "explicit home"
        result = self.run_forge("default-branch", env=self.whitelist_environment(home))
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.calls()[0]["rad_home"], str(home / ".radicle"))

    def test_adapter_preserves_explicit_rad_home(self):
        self.identity_answer()
        env = self.whitelist_environment(self.root)
        env["RAD_HOME"] = str(self.root / "explicit identity")
        result = self.run_forge("default-branch", env=env)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.calls()[0]["rad_home"], env["RAD_HOME"])

    def test_adapter_prefers_tools_already_on_path(self):
        self.identity_answer()
        result = self.run_forge("default-branch", env={
            "WEFORGE_NIX_PROFILE_BINS": str(self.root / "nonexistent-profile")})
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(self.payload, {"branch": "main", "head": BASE})

    def test_propose_opens_a_patch_and_returns_its_id(self):
        self.answer("git", ["rev-parse", "--verify", f"{BASE}^{{commit}}"], BASE + "\n")
        push = ["push", "-o", "no-sync", "-o", f"patch.base={BASE}",
                *self.message_options(), "rad", f"{HEAD}:refs/patches"]
        self.answer("git", push, stderr=f"\x1b[32m✓\x1b[0m Patch {PATCH} opened\n")
        self.answer("rad", ["patch", "set", PATCH])
        self.announce_answer()
        result = self.run_forge(*self.propose_args())
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"id": PATCH, "revision": HEAD, "announced": True})
        self.assertEqual(self.git_calls()[-1], push)
        self.assertEqual([c["argv"] for c in self.calls()[-2:]], [
            ["patch", "set", PATCH], ["sync", "--announce", "--replicas", "1"]])

    def update_answers(self, ancestor=0):
        obj = copy.deepcopy(PATCH_OBJECT)
        obj["revisions"][REVISION]["oid"] = OLD
        self.object_answer(obj)
        self.answer("git", ["merge-base", "--is-ancestor", OLD, HEAD], code=ancestor)
        push = ["push", "-o", "no-sync"]
        if ancestor == 1:
            push.append(f"--force-with-lease=refs/heads/patches/{PATCH}:{OLD}")
        push += [*self.message_options(), "rad", f"{HEAD}:refs/heads/patches/{PATCH}"]
        self.answer("git", push)
        self.answer("rad", ["patch", "edit", PATCH, "-m", "gascity-pilot: Forge", "-m",
                            "First paragraph with a wrapped line.", "-m", "Second $(literal) `paragraph`."])
        self.announce_answer()
        return push

    def test_propose_with_an_id_updates_that_patch(self):
        push = self.update_answers()
        result = self.run_forge(*self.propose_args("--id", PATCH))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"id": PATCH, "revision": HEAD, "announced": True})
        self.assertEqual(self.git_calls()[-1], push)
        self.assertEqual(self.calls()[-2]["argv"], [
            "patch", "edit", PATCH, "-m", "gascity-pilot: Forge", "-m",
            "First paragraph with a wrapped line.", "-m", "Second $(literal) `paragraph`."])

    def test_rewritten_update_leases_the_previous_patch_head(self):
        push = self.update_answers(ancestor=1)
        result = self.run_forge(*self.propose_args("--id", PATCH))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git_calls()[-1], push)

    def merged_object(self):
        obj = copy.deepcopy(PATCH_OBJECT)
        obj["state"] = {"status": "merged", "revision": REVISION, "commit": HEAD}
        obj["merges"] = {AUTHOR.removeprefix("did:key:"): {
            "revision": REVISION, "commit": HEAD, "timestamp": 1793511334000}}
        return obj

    def test_state_reports_merged_with_the_merged_commit(self):
        obj = self.merged_object()
        obj["state"]["commit"] = BASE  # A merge commit need not equal the revision's head.
        self.object_answer(obj)
        result = self.run_forge("state", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"status": "merged", "head": HEAD,
                                       "merged_commit": BASE, "ci": "none"})

    def test_state_uses_author_timeline_not_map_order_or_timestamps(self):
        obj = copy.deepcopy(PATCH_OBJECT)
        obj["revisions"][PATCH]["timestamp"] = 1999999999999
        outsider = revision("b" * 40, BASE, 1999999999999)
        outsider["author"] = {"id": "did:key:other"}
        obj["revisions"]["b" * 40] = outsider
        obj["revisions"]["c" * 40] = None  # Redacted revision.
        obj["timeline"] += ["b" * 40, "c" * 40]
        self.object_answer(obj)
        result = self.run_forge("state", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload["head"], HEAD)
        self.assertIsNone(self.payload["merged_commit"])

    def test_a_missing_repository_is_an_error_not_a_state(self):
        # Publish removes its delivery worktree after a confirmed merge, which
        # is why its merge step reads the forge from the rig's repository.
        result = self.run_forge("state", PATCH, repo=self.root / "removed-worktree")
        self.assertEqual(result.returncode, 1)
        self.assertIn("error", self.payload)
        self.assertEqual(self.calls(), [])

    def test_state_reports_archived(self):
        obj = copy.deepcopy(PATCH_OBJECT)
        obj["state"] = {"status": "archived"}
        self.object_answer(obj)
        result = self.run_forge("state", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"status": "archived", "head": HEAD,
                                       "merged_commit": None, "ci": "none"})

    def test_merge_fast_forwards_the_base_without_force(self):
        self.object_answer()
        self.identity_answer()
        push = ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"]
        self.answer("git", push)
        self.object_answer(self.merged_object())
        self.announce_answer()
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"merged_commit": HEAD, "announced": True})
        self.assertEqual(self.calls()[-1]["argv"], ["sync", "--announce", "--replicas", "1"])
        self.assertEqual(self.git_calls()[-1], push)
        self.assertEqual(len([c for c in self.git_calls() if c[0] == "push"]), 1)
        self.assertFalse(any(arg.startswith(("+", "--force")) for arg in push))

    def test_merge_refuses_when_the_target_moved(self):
        self.object_answer()
        self.identity_answer()
        self.answer("git", ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"],
                    stderr=" ! [rejected] head -> main (non-fast-forward)\n", code=1)
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertEqual(self.payload, {"refused": "target-moved"})
        self.assertEqual(len([c for c in self.git_calls() if c[0] == "push"]), 1, "a refusal must never trigger another push")

    def test_merge_fetch_first_refusal_does_not_retry(self):
        self.object_answer()
        self.identity_answer()
        self.answer("git", ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"],
                    stderr=" ! [rejected] head -> main (fetch first)\n", code=1)
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertEqual(self.payload, {"refused": "target-moved"})
        self.assertEqual(len([c for c in self.git_calls() if c[0] == "push"]), 1)

    def test_merge_authentication_error_is_not_target_moved(self):
        self.object_answer()
        self.identity_answer()
        self.answer("git", ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"],
                    stderr="fatal: authentication failed\n", code=1)
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 1)
        self.assertIn("authentication failed", self.payload["error"])
        self.assertEqual(len([c for c in self.git_calls() if c[0] == "push"]), 1)

    def push_case(self, operation):
        # Each operation reaches one push through its normal prerequisites.
        self.answers = {}
        self.log.unlink(missing_ok=True)
        if operation == "merge":
            self.object_answer()
            self.identity_answer()
            return ["merge", PATCH], ["push", "-o", "no-sync", "rad",
                                      f"{HEAD}:refs/heads/main"]
        if operation == "open":
            self.answer("git", ["rev-parse", "--verify", f"{BASE}^{{commit}}"], BASE + "\n")
            return self.propose_args(), ["push", "-o", "no-sync", "-o", f"patch.base={BASE}",
                                        *self.message_options(), "rad", f"{HEAD}:refs/patches"]
        if operation == "update":
            self.object_answer()
            self.answer("git", ["merge-base", "--is-ancestor", HEAD, HEAD])
            return self.propose_args("--id", PATCH), [
                "push", "-o", "no-sync", *self.message_options(), "rad",
                f"{HEAD}:refs/heads/patches/{PATCH}"]
        if operation == "delete":
            self.answer("rad", ["patch", "delete", PATCH])
            return ["delete", PATCH], ["push", "-o", "no-sync", "rad",
                                       f":refs/heads/patches/{PATCH}"]
        return ["push-ref", "refs/dolt/data"], ["push", "-o", "no-sync", "rad",
                                              "refs/dolt/data:refs/dolt/data"]

    def test_explicit_push_rejections_are_refusals_without_retry(self):
        # Losing the shared classification must fail for every writing verb.
        for operation in ("merge", "open", "update", "delete", "push-ref"):
            for status, detail in (("remote rejected", "pre-receive hook declined"),
                                   ("rejected", "stale info")):
                with self.subTest(operation=operation, status=status):
                    args, push = self.push_case(operation)
                    self.answer("git", push,
                                stderr=f" ! [{status}] head -> main ({detail})\n", code=1)
                    result = self.run_forge(*args)
                    self.assertEqual([c for c in self.git_calls() if c[0] == "push"], [push])
                    self.assertEqual(self.calls()[-1]["argv"], push,
                                     "a refusal must stop before later writes or readback")
                    self.assertEqual(result.returncode, 3, result.stdout)
                    self.assertEqual(self.payload, {"refused": "rejected"})

    def test_moved_ref_rejections_are_refusals_for_all_push_verbs(self):
        for operation in ("merge", "open", "update", "delete", "push-ref"):
            with self.subTest(operation=operation):
                args, push = self.push_case(operation)
                self.answer("git", push,
                            stdout=" ! [rejected] head -> main (non-fast-forward)\n", code=1)
                result = self.run_forge(*args)
                self.assertEqual([c for c in self.git_calls() if c[0] == "push"], [push])
                self.assertEqual(result.returncode, 3, result.stdout)
                self.assertEqual(self.payload, {"refused": "target-moved"})

    def test_push_execution_failures_remain_errors_without_retry(self):
        for operation in ("merge", "open", "update", "delete", "push-ref"):
            for message in ("fatal: authentication failed",
                            "fatal: unable to access remote: connection refused"):
                with self.subTest(operation=operation, message=message):
                    args, push = self.push_case(operation)
                    self.answer("git", push, stderr=message + "\n", code=1)
                    result = self.run_forge(*args)
                    self.assertEqual([c for c in self.git_calls() if c[0] == "push"], [push])
                    self.assertEqual(result.returncode, 1, result.stdout)
                    self.assertIn(message, self.payload["error"])
                    self.assertNotIn("refused", self.payload)

    def test_merge_reads_back_before_reporting_success(self):
        self.object_answer()
        self.identity_answer()
        self.answer("git", ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"])
        self.object_answer()
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 1)
        self.assertIn("merge", self.payload["error"])
        self.assertEqual(len([c for c in self.git_calls() if c[0] == "push"]), 1)

    def test_already_merged_patch_returns_record_without_pushing(self):
        self.object_answer(self.merged_object())
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"merged_commit": HEAD})
        self.assertEqual(self.git_calls(), [])

    def test_delete_removes_patch_and_its_head_ref(self):
        self.answer("rad", ["patch", "delete", PATCH])
        self.answer("git", ["push", "-o", "no-sync", "rad", f":refs/heads/patches/{PATCH}"])
        self.announce_answer()
        result = self.run_forge("delete", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"announced": True})
        self.assertEqual([c["tool"] for c in self.calls()], ["rad", "git", "rad"])

    def test_push_ref_pushes_exactly_that_ref(self):
        push = ["push", "-o", "no-sync", "rad", "refs/dolt/data:refs/dolt/data"]
        self.answer("git", push)
        self.announce_answer()
        result = self.run_forge("push-ref", "refs/dolt/data")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"announced": True})
        self.assertEqual(self.git_calls(), [push])

    def test_a_failed_announcement_leaves_the_write_standing(self):
        # The seeds may be unreachable; the push already happened and stands.
        self.answer("git", ["push", "-o", "no-sync", "rad", "refs/dolt/data:refs/dolt/data"])
        self.announce_answer(code=1)
        result = self.run_forge("push-ref", "refs/dolt/data")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"announced": False})
        self.object_answer()
        self.identity_answer()
        self.answer("git", ["push", "-o", "no-sync", "rad", f"{HEAD}:refs/heads/main"])
        self.object_answer(self.merged_object())
        result = self.run_forge("merge", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"merged_commit": HEAD, "announced": False})
        self.assertEqual(len([c for c in self.git_calls() if c[0] == "push"]), 2)

    def test_push_ref_rejects_refspecs_and_options(self):
        for ref in ("+refs/heads/main", "refs/a:refs/b", "--all", "refs/heads/a..b"):
            with self.subTest(ref=ref):
                result = self.run_forge("push-ref", "--", ref)
                self.assertEqual(result.returncode, 1)
                self.assertEqual(self.calls(), [])

    def test_an_unknown_forge_is_an_error(self):
        result = self.run_forge("--forge", "github", "default-branch")
        self.assertEqual(result.returncode, 1)
        self.assertIn("no adapter for forge github", self.payload["error"])
        self.assertEqual(self.calls(), [])

    def test_forge_environment_default_and_explicit_override(self):
        result = self.run_forge("default-branch", env={"WEFORGE_FORGE": "github"})
        self.assertEqual(result.returncode, 1)
        self.identity_answer()
        result = self.run_forge("--forge", "radicle", "default-branch", env={"WEFORGE_FORGE": "github"})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"branch": "main", "head": BASE})

    def test_ci_is_none_until_the_forge_reports_it(self):
        self.object_answer()
        result = self.run_forge("state", PATCH)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload["ci"], "none")

    def test_invalid_json_is_a_json_error(self):
        self.answer("rad", ["inspect", "--identity"], "not json")
        result = self.run_forge("default-branch")
        self.assertEqual(result.returncode, 1)
        self.assertIn("error", self.payload)

    def test_missing_arguments_are_a_json_error(self):
        result = self.run_forge("propose")
        self.assertEqual(result.returncode, 1)
        self.assertIn("error", self.payload)

    def test_repository_defaults_to_current_directory(self):
        self.identity_answer()
        result = self.run_forge("default-branch", repo=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.payload, {"branch": "main", "head": BASE})


if __name__ == "__main__":
    unittest.main()
