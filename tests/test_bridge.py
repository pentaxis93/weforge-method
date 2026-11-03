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
ORIGIN_QUERY = "SELECT url FROM dolt_remotes WHERE name = 'origin'"
PUSH = "CALL DOLT_PUSH('origin', 'main')"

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
    elif args == ["sql", "--json", "SELECT url FROM dolt_remotes WHERE name = 'origin'"]:
        print(json.dumps([{"url": state["origin"]}] if state.get("origin") else []))
    elif args == ["sql", "CALL DOLT_REMOTE('remove', 'origin')"]:
        del state["origin"]
    elif args[:1] == ["sql"] and args[1].startswith("CALL DOLT_REMOTE('add', 'origin', '"):
        assert args[1].endswith("')"), args
        assert not state.get("origin")
        state["origin"] = args[1][len("CALL DOLT_REMOTE('add', 'origin', '"):-2].replace("''", "'")
    elif args == ["dolt", "commit", "-m", "Commit gc's configuration"]:
        pass
    elif args == ["sql", "CALL DOLT_PUSH('origin', 'main')"]:
        # The fixture's preset hubs are not created; a hub the bridge made must be seeded.
        hub = Path(state["origin"].removeprefix("git+file://"))
        if hub.exists():
            assert (hub / "refs/heads/main").exists(), "hub has no seed branch"
            (hub / "refs/dolt").mkdir(exist_ok=True)
            (hub / "refs/dolt/data").write_text("dolt-history")
    elif args != ["reclaim", "--older-than", "16h"]:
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
            self.set_mode(root, "proxied-server")
            self.set_remote(root, f"git+file://{self.hubs / (root.name + '.git')}")

    def set_mode(self, root, mode):
        (root / ".beads/metadata.json").write_text(json.dumps({"dolt_mode": mode}))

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

    def test_publishes_the_city_then_each_rig_in_order(self):
        # Catches a duplicate HQ, wrong iteration order, inherited store, or lost grace.
        self.assert_ok(self.run_bridge())
        syncs = [c for c in self.calls("bd") if c["args"] == ["sql", PUSH]]
        self.assertEqual([c["cwd"] for c in syncs], list(map(str, (self.city, self.rig1, self.rig2))))
        for root in (self.city, self.rig1, self.rig2):
            calls = self.calls("bd", root)
            self.assertTrue(all(c["beads"] == str(root / ".beads") for c in calls))
            args = [c["args"] for c in calls]
            self.assertLess(args.index(["dolt", "commit", "-m", "Commit gc's configuration"]),
                            args.index(["sql", PUSH]))
            self.assertLess(args.index(["sql", PUSH]), args.index(["reclaim", "--older-than", "16h"]))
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
        result = self.run_bridge(failures={"rig1": {f"sql {PUSH}": 1}})
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])
        self.assertEqual(self.calls("git", self.rig1), [])
        self.assertIn("rig1", result.stderr)

    def test_returns_the_first_failing_push_status(self):
        result = self.run_bridge(failures={"weforge": {f"sql {PUSH}": 4}, "rig1": {f"sql {PUSH}": 2}})
        self.assertEqual(result.returncode, 4, result.stdout + result.stderr)
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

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
        self.assertNotIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig1)])
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

        self.log.unlink()
        self.assert_ok(self.run_bridge("--push", "weforge", STUB_FAIL_SEED_ONCE=str(hub)))
        self.assertEqual((hub / "refs/heads/main").read_text(), "seed")
        self.assertTrue((hub / "refs/dolt/data").is_file())
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig1)])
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
        sequence = [["sql", "CALL DOLT_REMOTE('remove', 'origin')"],
                    ["sql", f"CALL DOLT_REMOTE('add', 'origin', '{hub}')"],
                    ["dolt", "commit", "-m", "Commit gc's configuration"],
                    ["sql", PUSH], ["config", "set", "sync.remote", hub]]
        indexes = [args.index(command) for command in sequence]
        self.assertEqual(indexes, sorted(indexes))
        pushes = [i for i, a in enumerate(args) if a == ["sql", PUSH]]
        self.assertEqual(len(pushes), 2)
        self.assertGreater(pushes[1], indexes[-1])
        for call in calls:
            if call["args"] == ["sql", PUSH]:
                self.assertEqual(call["origin"], hub)
        self.assertEqual(self.calls("forge", self.rig1), [])

    def test_leaves_a_set_sync_remote_alone(self):
        self.assert_ok(self.run_bridge())
        self.assertFalse(any(c["args"][:2] == ["config", "set"]
                             or "DOLT_REMOTE" in " ".join(c["args"])
                             for c in self.calls("bd")))
        self.assertFalse(self.hubs.exists())

    def test_repoints_origin_even_when_sync_remote_already_names_the_hub(self):
        hub = f"git+file://{self.hubs / 'rig1.git'}"
        self.set_remote(self.rig1, hub, "git+file:///repository-forge")
        self.assert_ok(self.run_bridge())
        state = json.loads((self.rig1 / ".beads/stub.json").read_text())
        self.assertEqual(state["origin"], hub)
        syncs = [c for c in self.calls("bd", self.rig1) if c["args"] == ["sql", PUSH]]
        self.assertEqual([c["origin"] for c in syncs], [hub, hub])
        self.assertTrue((self.hubs / "rig1.git/refs/dolt/data").is_file())

    def test_can_add_an_origin_when_the_rig_has_no_remote(self):
        self.set_remote(self.rig1, "", "")
        self.assert_ok(self.run_bridge())
        self.assertNotIn(["sql", "CALL DOLT_REMOTE('remove', 'origin')"],
                         [c["args"] for c in self.calls("bd", self.rig1)])

    def test_a_refused_forge_push_fails_the_scope_and_continues(self):
        result = self.run_bridge("--push", "weforge", failures={
            "weforge": {f"--repo {self.city} push-ref refs/dolt/data": 3}},
            STUB_ERROR='{"refused": "non-fast-forward"}')
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("refused", result.stderr)
        self.assertIn("weforge", result.stderr)
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])
        self.assertEqual(len(self.calls("forge")), 1)

    def test_other_failing_steps_return_one_and_continue(self):
        # Catches treating a step's status 3 as special, or aborting the loop.
        for command in ("dolt commit -m Commit gc's configuration", "reclaim --older-than 16h"):
            with self.subTest(command=command):
                self.log.unlink(missing_ok=True)
                result = self.run_bridge(failures={"rig1": {command: 3}, "rig2": {f"sql {PUSH}": 4}})
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_tolerates_nothing_to_commit(self):
        self.assert_ok(self.run_bridge(failures={"rig1": {
            "dolt commit -m Commit gc's configuration": 1}}, STUB_ERROR="nothing to commit"))
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig1)])

    def test_defaults_to_the_city_hubs_and_push_environment(self):
        default_hubs = self.base / ".local/share/weforge/beads/hubs"
        for root in (self.rig1, self.rig2):
            self.set_remote(root, f"git+file://{default_hubs / (root.name + '.git')}")
        self.assert_ok(self.bridge(WEFORGE_BRIDGE_PUSH=" weforge, rig2 , "))
        self.assertEqual([c["cwd"] for c in self.calls("forge")], [str(self.city), str(self.rig2)])

    def test_explicit_empty_push_overrides_the_environment(self):
        self.assert_ok(self.run_bridge("--push", WEFORGE_BRIDGE_PUSH="weforge"))
        self.assertEqual(self.calls("forge"), [])

    def test_refuses_a_scope_that_is_not_proxied(self):
        # Catches falling back to bd sync, or committing in a direct-transport scope.
        self.set_mode(self.rig1, "server")
        result = self.run_bridge()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("proxied-server", result.stderr)
        self.assertEqual(self.calls("bd", self.rig1), [])
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_refuses_the_city_when_its_origin_is_not_its_hub(self):
        # Catches a DOLT_PUSH to a forge, or the bridge rewiring the city's remote.
        hub = f"git+file://{self.hubs / 'weforge.git'}"
        self.set_remote(self.city, hub, "git+file:///repository-forge")
        result = self.run_bridge("--push", "weforge")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("origin", result.stderr)
        city_args = [c["args"] for c in self.calls("bd", self.city)]
        self.assertNotIn(["sql", PUSH], city_args)
        self.assertFalse(any("DOLT_REMOTE" in " ".join(a) for a in city_args))
        self.assertEqual(self.calls("forge"), [])
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_refuses_a_hub_that_is_not_a_local_repository(self):
        # Catches a DOLT_PUSH to a forge when origin and sync.remote both name it.
        forge = "git+https://forge.example/weforge.git"
        self.set_remote(self.city, forge, forge)
        result = self.run_bridge("--push", "weforge")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("git+file://", result.stderr)
        self.assertNotIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.city)])
        self.assertEqual(self.calls("forge"), [])
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_a_malformed_scope_does_not_stop_the_next(self):
        # Catches an unexpected exception type aborting every later scope.
        (self.rig1 / ".beads/metadata.json").write_text("[]")
        result = self.run_bridge()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("rig1", result.stderr)
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_a_refused_hub_push_is_neither_forced_nor_forwarded(self):
        # Catches a retry, a fetch of a stale ref, or a forge push after a refusal.
        result = self.run_bridge("--push", "weforge", failures={"weforge": {f"sql {PUSH}": 1}},
                                 STUB_ERROR="unknown push error; no common ancestor")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("no common ancestor", result.stderr)
        self.assertEqual([c["args"] for c in self.calls("bd", self.city)].count(["sql", PUSH]), 1)
        self.assertEqual(self.calls("git", self.city), [])
        self.assertEqual(self.calls("forge"), [])
        self.assertIn(["sql", PUSH], [c["args"] for c in self.calls("bd", self.rig2)])

    def test_never_uses_the_commands_proxied_mode_refuses(self):
        self.set_remote(self.rig1, "", "git+file:///repository-forge")
        self.assert_ok(self.run_bridge("--push", "weforge"))
        for call in self.calls("bd"):
            self.assertNotEqual(call["args"][:1], ["sync"])
            self.assertNotIn(call["args"][:2], (["dolt", "push"], ["dolt", "remote"], ["dolt", "pull"]))
        self.assertFalse(any("--force" in c["args"] for c in self.calls()))
        self.assertEqual([c["args"] for c in self.calls("forge")],
                         [["--repo", str(self.city), "push-ref", "refs/dolt/data"]])

    def test_quotes_a_hub_path_in_sql(self):
        hubs = self.base / "o'hubs"
        self.set_remote(self.rig1, "", "")
        self.assert_ok(self.bridge("--city", str(self.city), "--hubs", str(hubs)))
        self.assertIn(["sql", f"CALL DOLT_REMOTE('add', 'origin', 'git+file://{self.base}/o%27hubs/rig1.git')"],
                      [c["args"] for c in self.calls("bd", self.rig1)])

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
        self.assertEqual(len({c["cwd"] for c in self.calls("bd") if c["args"] == ["sql", PUSH]}), 3)


if __name__ == "__main__":
    unittest.main()
