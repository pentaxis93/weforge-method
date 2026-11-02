"""Exercise the bridge with executable doubles; no live store or forge is used."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "assets/scripts/bridge.py"

# Model the external boundaries, including remote changes and a seeded bare hub.
# Unknown commands fail so a misspelled or unsafe operation cannot pass silently.
STUB = r'''import json, os, sys
from pathlib import Path
program = Path(sys.argv[0]).name
args = sys.argv[1:]
root = Path.cwd()
state_file = root / ".beads/stub.json"
state = json.loads(state_file.read_text()) if state_file.exists() else {}
with open(os.environ["STUB_LOG"], "a") as log:
    log.write(json.dumps(dict(program=program, args=args, cwd=str(root),
                             beads=os.environ.get("BEADS_DIR"), origin=state.get("origin"))) + "\n")
fail = json.loads(os.environ.get("STUB_FAILURES", "{}"))
status = fail.get(root.name, {}).get(" ".join(args), 0)
if status:
    print(os.environ.get("STUB_ERROR", "injected failure"), file=sys.stderr)
    sys.exit(status)
if program == "gc":
    assert args == ["--city", os.environ["GC_CITY"], "rig", "list", "--json"], args
    print(os.environ["STUB_RIGS"])
elif program == "bd":
    assert os.environ["BEADS_DIR"] == str(root / ".beads")
    if args == ["config", "get", "sync.remote"]:
        print(state.get("sync.remote", ""))
    elif args[:3] == ["config", "set", "sync.remote"]:
        state["sync.remote"] = args[3]
    elif args == ["dolt", "remote", "list"]:
        print("origin " + state["origin"] if state.get("origin") else "No remotes configured.")
    elif args == ["dolt", "remote", "remove", "origin"]:
        del state["origin"]
    elif args[:4] == ["dolt", "remote", "add", "origin"]:
        assert not state.get("origin")
        state["origin"] = args[4]
    elif args == ["dolt", "commit", "-m", "Commit gc's configuration"]:
        pass
    elif args == ["dolt", "push"]:
        hub = Path(state["origin"].removeprefix("git+file://"))
        assert (hub / "refs/heads/main").exists(), "hub has no seed branch"
        (hub / "refs/dolt").mkdir(exist_ok=True)
        (hub / "refs/dolt/data").write_text("dolt-history")
    elif args not in (["sync"], ["reclaim", "--older-than", "16h"]):
        raise AssertionError(args)
    state_file.write_text(json.dumps(state))
elif program == "git":
    work = root
    if args[:1] == ["-C"]:
        work = Path(args[1])
        args = args[2:]
    if args[:4] == ["init", "--bare", "-b", "main"]:
        hub = Path(args[4])
        hub.mkdir(parents=True)
        (hub / "HEAD").write_text("ref: refs/heads/main\n")
        (hub / "refs/heads").mkdir(parents=True)
    elif args == ["init", "-q", "-b", "main"]:
        (work / ".git").mkdir()
    elif args == ["-c", "user.name=WeForge beads bridge", "-c",
                  "user.email=git@pentaxis93.dev", "commit", "-q", "--allow-empty",
                  "-m", "Start the planning hub"]:
        (work / ".git/seed").write_text("seed")
    elif args[:2] == ["push", "-q"] and args[3:] == ["main"]:
        assert (work / ".git/seed").exists()
        hub = Path(args[2])
        failed = hub / ".stub-seed-failed"
        if os.environ.get("STUB_FAIL_SEED_ONCE") == str(hub) and not failed.exists():
            failed.touch()
            print("injected seed push failure", file=sys.stderr)
            sys.exit(1)
        assert not (hub / "refs/heads/main").exists(), "seed push would replace existing main"
        (hub / "refs/heads/main").write_text("seed")
    elif args == ["show-ref", "--verify", "--quiet", "refs/heads/main"]:
        sys.exit(0 if (work / "refs/heads/main").is_file() else 1)
    elif args[:1] == ["fetch"]:
        assert args[2:] == ["+refs/dolt/data:refs/dolt/data"], args
    else:
        raise AssertionError(args)
elif program == "forge":
    assert args[:1] == ["--repo"] and args[2:] == ["push-ref", "refs/dolt/data"], args
    assert args[1] == str(root)
    print('{"pushed": true}')
else:
    raise AssertionError(program)
'''


class BridgeTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="bridge-")
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        self.city = self.base / "weforge"
        self.rig1 = self.base / "rig1"
        self.rig2 = self.base / "rig2"
        self.hubs = self.base / "hubs"
        self.log = self.base / "calls.jsonl"
        bin_dir = self.base / "bin"
        bin_dir.mkdir()
        for name in ("bd", "gc", "git", "forge"):
            path = bin_dir / name
            path.write_text(f"#!{sys.executable}\n" + STUB)
            path.chmod(0o755)
        self.env = {k: v for k, v in os.environ.items()
                    if not k.startswith(("BEADS_", "GC_", "WEFORGE_", "GIT_", "STUB_"))}
        self.env.update(HOME=str(self.base), PATH=f"{bin_dir}:{os.environ['PATH']}",
                        GC_CITY=str(self.city), STUB_LOG=str(self.log),
                        WEFORGE_FORGE_CMD=str(bin_dir / "forge"),
                        BEADS_DIR="/must/never/use/the/inherited/store")
        self.env["STUB_RIGS"] = json.dumps({"rigs": [
            dict(name="rig1", path=str(self.rig1), prefix="r1", hq=False),
            dict(name="hq-alias", path=str(self.city), prefix="wf", hq=True),
            dict(name="rig2", path=str(self.rig2), prefix="r2", hq=False)]})
        for root in (self.city, self.rig1, self.rig2):
            (root / ".beads").mkdir(parents=True)
            self.set_remote(root, f"git+file://{self.hubs / (root.name + '.git')}")

    def set_remote(self, root, remote, origin=None):
        (root / ".beads/stub.json").write_text(json.dumps({
            "sync.remote": remote, "origin": origin if origin is not None else remote}))

    def bridge(self, *args, failures=None, **env):
        return subprocess.run([sys.executable, str(SCRIPT), *args], cwd=self.base,
                              env={**self.env, "STUB_FAILURES": json.dumps(failures or {}), **env},
                              capture_output=True, text=True, timeout=20)

    def calls(self, program=None, root=None):
        rows = [json.loads(line) for line in self.log.read_text().splitlines()] if self.log.exists() else []
        return [r for r in rows if (program is None or r["program"] == program)
                and (root is None or r["cwd"] == str(root))]

    def run_bridge(self, *args, **kwargs):
        return self.bridge("--city", str(self.city), "--hubs", str(self.hubs), *args, **kwargs)

    def assert_ok(self, result):
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_syncs_the_city_then_each_rig_in_order(self):
        # Catches a duplicate HQ, wrong iteration order, inherited store, or lost grace.
        self.assert_ok(self.run_bridge())
        syncs = [c for c in self.calls("bd") if c["args"] == ["sync"]]
        self.assertEqual([c["cwd"] for c in syncs], list(map(str, (self.city, self.rig1, self.rig2))))
        for root in (self.city, self.rig1, self.rig2):
            calls = self.calls("bd", root)
            self.assertTrue(all(c["beads"] == str(root / ".beads") for c in calls))
            args = [c["args"] for c in calls]
            self.assertLess(args.index(["dolt", "commit", "-m", "Commit gc's configuration"]),
                            args.index(["sync"]))
            self.assertLess(args.index(["sync"]), args.index(["reclaim", "--older-than", "16h"]))
            self.assertEqual(self.calls("git", root)[0]["args"], [
                "-C", str(root), "fetch", f"file://{self.hubs / (root.name + '.git')}",
                "+refs/dolt/data:refs/dolt/data"])
        self.assertEqual(self.calls("forge"), [])

    def test_pushes_only_the_named_scopes(self):
        # Catches a rig push in the pilot and any forced or extra forge ref.
        self.assert_ok(self.run_bridge("--push", "weforge"))
        self.assertEqual([c["args"] for c in self.calls("forge")], [
            ["--repo", str(self.city), "push-ref", "refs/dolt/data"]])

    def test_a_failing_scope_does_not_stop_the_next(self):
        result = self.run_bridge(failures={"rig1": {"sync": 1}})
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig2)])
        self.assertEqual(self.calls("git", self.rig1), [])
        self.assertIn("rig1", result.stderr)

    def test_returns_the_first_failing_sync_status(self):
        result = self.run_bridge(failures={"weforge": {"sync": 4}, "rig1": {"sync": 2}})
        self.assertEqual(result.returncode, 4, result.stdout + result.stderr)
        self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_a_transient_sync_still_fetches_and_pushes(self):
        result = self.run_bridge("--push", "weforge", failures={"weforge": {"sync": 3}})
        self.assert_ok(result)
        self.assertIn("transient", result.stdout)
        self.assertEqual(len(self.calls("forge", self.city)), 1)
        self.assertIn("fetch", self.calls("git", self.city)[0]["args"])

    def test_creates_a_rig_hub_when_sync_remote_is_unset(self):
        self.set_remote(self.rig1, "", "git+file:///repository-forge")
        self.assert_ok(self.run_bridge())
        hub = self.hubs / "rig1.git"
        self.assertTrue((hub / "refs/heads/main").is_file())
        self.assertEqual((hub / "HEAD").read_text(), "ref: refs/heads/main\n")
        self.assertTrue((hub / "refs/dolt/data").is_file())
        self.assertIn(["config", "set", "sync.remote", f"git+file://{hub}"],
                      [c["args"] for c in self.calls("bd", self.rig1)])

    def test_recovers_an_incomplete_hub_after_a_failed_seed_push(self):
        # Catches directory-existence readiness and reseeding an established hub.
        self.set_remote(self.rig1, "", "git+file:///repository-forge")
        self.set_remote(self.rig2, "", "git+file:///repository-forge")
        hub = self.hubs / "rig1.git"
        established = self.hubs / "rig2.git"
        (established / "refs/heads").mkdir(parents=True)
        (established / "HEAD").write_text("ref: refs/heads/main\n")
        (established / "refs/heads/main").write_text("existing-main-history")
        (established / "refs/heads/maintenance").write_text("existing-other-history")

        first = self.run_bridge("--push", "weforge", STUB_FAIL_SEED_ONCE=str(hub))
        self.assertEqual(first.returncode, 1, first.stdout + first.stderr)
        self.assertIn("injected seed push failure", first.stderr)
        self.assertTrue(hub.is_dir())
        self.assertFalse((hub / "refs/heads/main").exists())
        self.assertNotIn(["sync"], [c["args"] for c in self.calls("bd", self.rig1)])
        self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig2)])

        self.log.unlink()
        self.assert_ok(self.run_bridge("--push", "weforge", STUB_FAIL_SEED_ONCE=str(hub)))
        self.assertEqual((hub / "refs/heads/main").read_text(), "seed")
        self.assertTrue((hub / "refs/dolt/data").is_file())
        self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig1)])
        state = json.loads((self.rig1 / ".beads/stub.json").read_text())
        self.assertEqual(state["sync.remote"], f"git+file://{hub}")
        self.assertEqual((established / "refs/heads/main").read_text(), "existing-main-history")
        self.assertEqual((established / "refs/heads/maintenance").read_text(), "existing-other-history")
        self.assertEqual([c["args"] for c in self.calls("forge")], [
            ["--repo", str(self.city), "push-ref", "refs/dolt/data"]])

    def test_points_a_rig_at_its_hub_before_the_first_sync(self):
        # Catches config-only setup, a push to the original forge, and late rewiring.
        self.set_remote(self.rig1, "git+file:///repository-forge")
        self.assert_ok(self.run_bridge("--push", "weforge"))
        calls = self.calls("bd", self.rig1)
        args = [c["args"] for c in calls]
        hub = f"git+file://{self.hubs / 'rig1.git'}"
        sequence = [["dolt", "remote", "remove", "origin"],
                    ["dolt", "remote", "add", "origin", hub],
                    ["dolt", "commit", "-m", "Commit gc's configuration"],
                    ["dolt", "push"], ["config", "set", "sync.remote", hub], ["sync"]]
        indexes = [args.index(command) for command in sequence]
        self.assertEqual(indexes, sorted(indexes))
        for call in calls:
            if call["args"] in (["dolt", "push"], ["sync"]):
                self.assertEqual(call["origin"], hub)
        self.assertEqual(self.calls("forge", self.rig1), [])

    def test_leaves_a_set_sync_remote_alone(self):
        self.assert_ok(self.run_bridge())
        self.assertFalse(any(c["args"][:2] == ["config", "set"]
                             or c["args"][:3] in (["dolt", "remote", "add"],
                                                  ["dolt", "remote", "remove"])
                             for c in self.calls("bd")))
        self.assertFalse(self.hubs.exists())

    def test_repoints_origin_even_when_sync_remote_already_names_the_hub(self):
        hub = f"git+file://{self.hubs / 'rig1.git'}"
        self.set_remote(self.rig1, hub, "git+file:///repository-forge")
        self.assert_ok(self.run_bridge())
        state = json.loads((self.rig1 / ".beads/stub.json").read_text())
        self.assertEqual(state["origin"], hub)
        syncs = [c for c in self.calls("bd", self.rig1) if c["args"] == ["sync"]]
        self.assertEqual([c["origin"] for c in syncs], [hub])
        self.assertTrue((self.hubs / "rig1.git/refs/dolt/data").is_file())

    def test_can_add_an_origin_when_the_rig_has_no_remote(self):
        self.set_remote(self.rig1, "", "")
        self.assert_ok(self.run_bridge())
        self.assertNotIn(["dolt", "remote", "remove", "origin"],
                         [c["args"] for c in self.calls("bd", self.rig1)])

    def test_a_refused_forge_push_fails_the_scope_and_continues(self):
        result = self.run_bridge("--push", "weforge", failures={
            "weforge": {f"--repo {self.city} push-ref refs/dolt/data": 3}},
            STUB_ERROR='{"refused": "non-fast-forward"}')
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("refused", result.stderr)
        self.assertIn("weforge", result.stderr)
        self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig2)])
        self.assertEqual(len(self.calls("forge")), 1)

    def test_other_failing_steps_return_one_and_continue(self):
        # Catches treating non-sync status 3 as transient, or aborting the loop.
        for command in ("dolt commit -m Commit gc's configuration", "reclaim --older-than 16h"):
            with self.subTest(command=command):
                self.log.unlink(missing_ok=True)
                result = self.run_bridge(failures={"rig1": {command: 3}, "rig2": {"sync": 4}})
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_tolerates_nothing_to_commit(self):
        self.assert_ok(self.run_bridge(failures={"rig1": {
            "dolt commit -m Commit gc's configuration": 1}}, STUB_ERROR="nothing to commit"))
        self.assertIn(["sync"], [c["args"] for c in self.calls("bd", self.rig1)])

    def test_defaults_to_the_city_hubs_and_push_environment(self):
        default_hubs = self.base / ".local/share/weforge/beads/hubs"
        for root in (self.rig1, self.rig2):
            self.set_remote(root, f"git+file://{default_hubs / (root.name + '.git')}")
        self.assert_ok(self.bridge(WEFORGE_BRIDGE_PUSH=" weforge, rig2 , "))
        self.assertEqual([c["cwd"] for c in self.calls("forge")], [str(self.city), str(self.rig2)])

    def test_explicit_empty_push_overrides_the_environment(self):
        self.assert_ok(self.run_bridge("--push", WEFORGE_BRIDGE_PUSH="weforge"))
        self.assertEqual(self.calls("forge"), [])

    def test_the_order_runs_the_bridge_on_a_cooldown(self):
        # Catches unusable cached-pack paths as well as wrong scheduling fields.
        path = ROOT / "orders/bridge.toml"
        self.assertTrue(path.is_file(), "bridge order is missing")
        order = tomllib.loads(path.read_text())["order"]
        self.assertEqual(order.get("scope"), "city")
        self.assertIs(order.get("no_work_gate"), True)
        self.assertEqual((order["trigger"], order["interval"], order["timeout"]),
                         ("cooldown", "10m", "10m"))
        self.assertIn("bridge.py", order["exec"])
        self.assert_ok(subprocess.run(["sh", "-c", order["exec"]], cwd=self.city,
                       env={**self.env, "ORDER_DIR": str(ROOT / "orders")},
                       text=True, capture_output=True, timeout=20))
        self.assertEqual(len([c for c in self.calls("bd") if c["args"] == ["sync"]]), 3)


if __name__ == "__main__":
    unittest.main()
