"""Focused checks for configured standalone worker dispatch.

The execution checks use real gated Python children and process groups. No
process layer is mocked.
"""
import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

from runtime import cli, control, dispatch, ownership, protocol
from runtime.checks.test_supervisor import RunnerCase, launched, submit
from test_ownership import gone, wait_until
from runtime.supervisor import AdapterError, Capabilities, HarnessObservation, LaunchSpec


CHILD = r"""
import json, subprocess, sys, time
from pathlib import Path

plan = json.loads(sys.argv[1])
output = Path(sys.argv[2])
if plan.get("require_launch") and not (output / "launch.json").is_file():
    sys.exit(12)
if plan.get("block_stdout_copy"):
    (output / "stdout.log").mkdir()
if plan.get("remove_managed_stdout"):
    for path in Path(plan["remove_managed_stdout"]).rglob("workers/*/stdout.log"):
        path.unlink()
if plan.get("effect"):
    Path(plan["effect"]).write_text("allowed\n")
if plan.get("pidfile"):
    Path(plan["pidfile"]).write_text(str(__import__('os').getpid()))
if plan.get("grandchild"):
    code = ("import signal,sys,time\n"
            "signal.signal(signal.SIGTERM, signal.SIG_IGN)\n"
            "open(sys.argv[1], 'w').write(str(__import__('os').getpid()))\n"
            "time.sleep(60)\n")
    subprocess.Popen([sys.executable, "-I", "-S", "-c", code, plan["grandchild"]],
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                     stderr=subprocess.DEVNULL)
    deadline = time.monotonic() + 10
    while not Path(plan["grandchild"]).exists():
        if time.monotonic() > deadline:
            sys.exit(13)
        time.sleep(.005)
for line in plan.get("lines", []):
    sys.stdout.write(line + "\n")
sys.stdout.flush()
if plan.get("stdout_bytes"):
    remaining = plan["stdout_bytes"]
    chunk = b"x" * 65536
    while remaining:
        size = min(remaining, len(chunk))
        sys.stdout.buffer.write(chunk[:size])
        sys.stdout.buffer.flush()
        remaining -= size
if plan.get("sleep"):
    time.sleep(plan["sleep"])
sys.exit(plan.get("exit", 0))
"""


class ProcessAdapter:
    def __init__(self, plan, *, backend="codex", preflight_error=None):
        self.plan = dict(plan)
        self.backend = backend
        self.preflight_error = preflight_error
        self.prepared = None
        self.prepare_calls = 0

    def preflight_worker(self, execution):
        if self.preflight_error:
            raise AdapterError(self.preflight_error)
        return Capabilities(backend=execution["backend"])

    preflight = preflight_worker

    def prepare_worker(self, execution, workspace, brief, context_files, required_skills,
                       output_dir):
        self.prepare_calls += 1
        self.prepared = (dict(execution), workspace, brief, list(context_files),
                         list(required_skills), output_dir)
        return LaunchSpec(argv=(sys.executable, "-I", "-S", "-c", CHILD,
                                json.dumps(self.plan), output_dir),
                          stdin_bytes=brief.encode(), cwd=workspace, env=dict(os.environ))

    def observe(self, events, returncode):
        session = model = effort = None
        errors = []
        for number, raw in enumerate(events.splitlines(), 1):
            try:
                item = json.loads(raw)
            except (UnicodeDecodeError, ValueError) as exc:
                errors.append(f"harness event line {number} is not JSON: {exc}")
                continue
            if item.get("type") == "init":
                session, model, effort = (item.get("session_id"), item.get("model"),
                                          item.get("effort"))
            if item.get("type") == "error":
                errors.append(item.get("message", "harness error"))
        if returncode not in (0, None):
            errors.append(f"fixture exited with status {returncode}")
        return HarnessObservation(session_id=session, reported_model=model,
                                  reported_effort=effort,
                                  errors=tuple(errors))

    def worker_response(self, events, output_dir):
        return self._response_lines(events.splitlines())

    def _response_lines(self, lines):
        response = None
        for raw in lines:
            try:
                item = json.loads(raw)
            except (UnicodeDecodeError, ValueError):
                continue
            if isinstance(item, dict) and item.get("type") == "result":
                value = item.get("response")
                if isinstance(value, str) and value.strip():
                    response = value
        if response is None:
            raise AdapterError("fixture has no final response")
        return response

    def observe_file(self, path, returncode):
        with open(path, "rb") as handle:
            return self._observe_lines(handle, returncode)

    def _observe_lines(self, lines, returncode):
        session = model = effort = None
        errors = []
        for number, raw in enumerate(lines, 1):
            try:
                item = json.loads(raw)
            except (UnicodeDecodeError, ValueError) as exc:
                errors.append(f"harness event line {number} is not JSON: {exc}")
                continue
            if item.get("type") == "init":
                session, model, effort = (item.get("session_id"), item.get("model"),
                                          item.get("effort"))
            if item.get("type") == "error":
                errors.append(item.get("message", "harness error"))
        if returncode not in (0, None):
            errors.append(f"fixture exited with status {returncode}")
        return HarnessObservation(session_id=session, reported_model=model,
                                  reported_effort=effort,
                                  errors=tuple(errors))

    def normalize_worker_file(self, path, returncode, output_dir):
        observation = self.observe_file(path, returncode)
        with open(path, "rb") as handle:
            response = self._response_lines(handle)
        return observation, response


def event(**fields):
    return json.dumps(fields, separators=(",", ":"))


def stat_mode(path):
    return path.stat().st_mode & 0o777


class DispatchCase(unittest.TestCase):
    def setUp(self):
        # These are standalone-dispatch fixtures, not children of the outer
        # managed test stage.  Isolate its ambient ownership without changing
        # the runtime's real refusal guards.
        environment = dict(os.environ)
        environment.pop("WEFORGE_INVOCATION", None)
        environment.pop("WEFORGE_ROLE", None)
        self.runtime_env = mock.patch.dict(os.environ, environment, clear=True)
        self.runtime_env.start()
        self.addCleanup(self.runtime_env.stop)
        self.tmp = Path(os.path.realpath(tempfile.mkdtemp(prefix="weforge dispatch ")))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.workspace = self.tmp / "work space"
        self.workspace.mkdir()
        self.context = self.workspace / "context.txt"
        self.context.write_text("context\n")
        self.skill = self.workspace / "SKILL.md"
        self.skill.write_text("---\nname: fixture\n---\n")
        self.config = self.tmp / "routing.json"
        self.write_config()
        self.counter = 0

    def config_doc(self, **changes):
        model = changes.pop("model", "fixture-codex-model")
        models = {tier: {"harness": "codex", "model": model}
                  for tier in ("mechanical", "focused", "general", "advanced")}
        return {"schema_version": 4, "models": models, "harness_permissions": {
            "codex": {"sandbox": "workspace-write", "approval": "never"},
            "claude": {"permission_mode": "plan", "allowed_tools": ["Read"]},
        }}

    def write_config(self, raw=None, **changes):
        data = (json.dumps(self.config_doc(**changes), indent=2).encode()
                if raw is None else raw)
        self.config.write_bytes(data)
        return data

    def menu(self):
        output = io.StringIO()
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.config)}, clear=False):
            with contextlib.redirect_stdout(output):
                code = cli.main(["menu", "--json"])
        return code, json.loads(output.getvalue())

    def request_doc(self, **changes):
        self.counter += 1
        doc = {
            "schema_version": 3,
            "tier": "general",
            "effort": "high",
            "reason": "The task solves a concrete fixture problem.",
            "config_sha256": hashlib.sha256(self.config.read_bytes()).hexdigest(),
            "brief": "Act as a fixture worker. Return after the bounded task is complete.",
            "workspace": str(self.workspace),
            "context_files": [str(self.context)],
            "required_skills": [str(self.skill)],
            "output_dir": str(self.tmp / f"artifacts {self.counter}"),
        }
        doc.update(changes)
        return doc

    def dispatch(self, plan, *, request_changes=None, adapter=None):
        request = self.tmp / f"request {self.counter + 1}.json"
        request.write_text(json.dumps(self.request_doc(**(request_changes or {}))))
        adapter = adapter or ProcessAdapter(plan)
        output = io.StringIO()
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.config)}, clear=False):
            with contextlib.redirect_stdout(output):
                code = cli.main(["dispatch", "--request", str(request)],
                                adapters={"codex": adapter})
        return code, json.loads(output.getvalue()), adapter

    def assert_dispatch_invalid(self, changes, pattern=None):
        code, document, _ = self.dispatch({}, request_changes=changes)
        self.assertEqual((code, document["status"]), (2, "invalid-input"), document)
        if pattern:
            self.assertRegex(document["reason"], pattern)


class MenuCommandTests(DispatchCase):
    def test_menu_reads_exact_bytes_and_changes_without_writing(self):
        before = set(self.tmp.iterdir())
        code, first = self.menu()
        self.assertEqual(code, 0, first)
        self.assertEqual(first["source"], str(self.config))
        self.assertEqual(first["config_sha256"], hashlib.sha256(self.config.read_bytes()).hexdigest())
        self.assertEqual(set(self.tmp.iterdir()), before)
        self.write_config(model="fixture-codex-model-2")
        code, second = self.menu()
        self.assertEqual(code, 0, second)
        self.assertNotEqual(first["config_sha256"], second["config_sha256"])
        self.assertEqual(second["models"]["general"]["model"], "fixture-codex-model-2")

    def test_default_and_explicit_config_roots_are_strict(self):
        with self.assertRaisesRegex(dispatch.DispatchInput, "absolute"):
            dispatch.config_path({"WEFORGE_ROUTING_CONFIG": "relative.json", "HOME": str(self.tmp)})
        with self.assertRaisesRegex(dispatch.DispatchInput, "XDG_CONFIG_HOME"):
            dispatch.config_path({"XDG_CONFIG_HOME": "relative", "HOME": str(self.tmp)})
        self.assertEqual(dispatch.config_path({"HOME": str(self.tmp)}),
                         str(self.tmp / ".config/weforge/routing.json"))

    def test_rejects_duplicate_keys_labels_unknown_fields_and_incomplete_routes(self):
        invalid = (
            b'{"schema_version":4,"schema_version":4,"models":{}}',
            json.dumps(dict(self.config_doc(), models={"mechanical": {}})).encode(),
            json.dumps(dict(self.config_doc(), extra=True)).encode(),
            json.dumps({"schema_version": 4, "models": {"mechanical": {"harness": "codex", "model": "x"}}}).encode(),
        )
        for raw in invalid:
            with self.subTest(raw=raw[:50]):
                self.write_config(raw=raw)
                code, document = self.menu()
                self.assertEqual((code, document["outcome"]), (2, "invalid-input"))
        self.write_config()

    def test_non_integer_config_schemas_are_refused_before_menu_or_worker_preparation(self):
        for version in (1.0, 2.0, 3.0, 4.0):
            with self.subTest(version=version):
                invalid = self.config_doc()
                invalid["schema_version"] = version
                self.write_config(raw=json.dumps(invalid).encode())
                code, document = self.menu()
                self.assertEqual((code, document["outcome"]), (2, "invalid-input"), document)
                self.assertRegex(document["reason"], r"schema_version.*integer")

                code, result, adapter = self.dispatch({})
                self.assertEqual((code, result["status"]), (2, "invalid-input"), result)
                self.assertRegex(result["reason"], r"schema_version.*integer")
                self.assertEqual(adapter.prepare_calls, 0)
        self.write_config()

    def test_schema_one_menu_is_readable_but_cannot_resolve_a_worker_route(self):
        legacy = {"schema_version": 1, "categories": [{"label": "legacy", "guidance": "old", "backend": "codex", "model": "old", "effort": "high"}]}
        self.write_config(raw=json.dumps(legacy).encode())
        code, document = self.menu()
        self.assertEqual(code, 0, document)
        self.assertEqual(document["schema_version"], 1)
        request = self.request_doc()
        code, result, _ = self.dispatch({}, request_changes={
            "config_sha256": request["config_sha256"]})
        self.assertEqual((code, result["status"]), (2, "invalid-input"), result)
        self.assertIn("schema 1", result["reason"])

    def test_schema_three_menu_is_readable_history_but_cannot_launch_a_current_route(self):
        old = {"schema_version": 3, "models": {
            "specified": {"harness": "codex", "model": "old"},
            "established": {"harness": "codex", "model": "old"},
            "open": {"harness": "codex", "model": "old"},
            "foundational": {"harness": "codex", "model": "old"},
        }, "harness_permissions": {"codex": {"sandbox": "workspace-write", "approval": "never"}}}
        self.write_config(raw=json.dumps(old).encode())
        code, document = self.menu()
        self.assertEqual((code, document["schema_version"]), (0, 3), document)
        request = self.request_doc()
        code, result, _ = self.dispatch({}, request_changes={"config_sha256": request["config_sha256"]})
        self.assertEqual((code, result["status"]), (2, "invalid-input"), result)
        self.assertRegex(result["reason"], r"schema 3.*schema-4")

    def test_legacy_request_is_refused_with_the_selected_config_migration_diagnostic(self):
        request = self.request_doc(schema_version=1, category="legacy")
        del request["tier"]
        del request["effort"]
        path = self.tmp / "legacy-request.json"
        path.write_text(json.dumps(request))
        output = io.StringIO()
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.config)}, clear=False):
            with contextlib.redirect_stdout(output):
                code = cli.main(["dispatch", "--request", str(path)], adapters={})
        result = json.loads(output.getvalue())
        self.assertEqual(code, 2)
        self.assertIn(str(self.config), result["reason"])
        self.assertIn("schema-4", result["reason"])

    def test_only_recognized_historical_request_versions_get_migration_guidance(self):
        for version in (1, 2):
            with self.subTest(version=version):
                code, result, adapter = self.dispatch({}, request_changes={"schema_version": version})
                self.assertEqual((code, result["status"]), (2, "invalid-input"), result)
                self.assertIn(f"historical schema {version}", result["reason"])
                self.assertIn(str(self.config), result["reason"])
                self.assertEqual(adapter.prepare_calls, 0)

        for version, pattern in ((True, r"must be the integer 3"),
                                 ("2", r"must be the integer 3"),
                                 (4, r"schema_version 4 is unsupported")):
            with self.subTest(version=version):
                code, result, adapter = self.dispatch({}, request_changes={"schema_version": version})
                self.assertEqual((code, result["status"]), (2, "invalid-input"), result)
                self.assertRegex(result["reason"], pattern)
                self.assertNotIn("historical", result["reason"])
                self.assertEqual(adapter.prepare_calls, 0)

        request = self.request_doc()
        del request["schema_version"]
        path = self.tmp / "missing-request-schema.json"
        path.write_text(json.dumps(request))
        output = io.StringIO()
        adapter = ProcessAdapter({})
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.config)}, clear=False):
            with contextlib.redirect_stdout(output):
                code = cli.main(["dispatch", "--request", str(path)], adapters={"codex": adapter})
        result = json.loads(output.getvalue())
        self.assertEqual((code, result["status"]), (2, "invalid-input"), result)
        self.assertIn("missing required field", result["reason"])
        self.assertEqual(adapter.prepare_calls, 0)

    def test_v4_requires_a_profile_for_every_assigned_harness(self):
        broken = self.config_doc()
        del broken["harness_permissions"]["codex"]
        self.write_config(raw=json.dumps(broken).encode())
        code, document = self.menu()
        self.assertEqual((code, document["outcome"]), (2, "invalid-input"))
        self.assertIn("missing a profile", document["reason"])


class MissionRoutingRegressionTests(unittest.TestCase):
    """Schema-4 tier/effort selection is independent and cannot be overridden."""

    def config(self, **changes):
        models = {
            "mechanical": {"harness": "codex", "model": "mechanical-model"},
            "focused": {"harness": "codex", "model": "focused-model"},
            "general": {"harness": "claude", "model": "general-model"},
            "advanced": {"harness": "claude", "model": "advanced-model"},
        }
        doc = {"schema_version": 4, "models": models,
               "harness_permissions": {
                   "codex": {"sandbox": "workspace-write", "approval": "never"},
                   "claude": {"permission_mode": "plan"},
               }}
        doc.update(changes)
        return doc

    def menu(self, doc):
        raw = protocol.dumps(doc)
        models, profiles, version, coordinator = dispatch._validate_config(protocol.loads(raw, "fixture"))
        return dispatch.Menu("/fixture/routing.json", hashlib.sha256(raw).hexdigest(), raw,
                             models, profiles, version, coordinator)

    def selection(self, menu, **changes):
        doc = {"schema_version": 3, "tier": "general", "effort": "high",
               "reason": "A bounded concrete task.", "config_sha256": menu.digest}
        doc.update(changes)
        return doc

    def test_schema_five_menu_and_worker_route_preserve_independent_tier(self):
        config = self.config(schema_version=5, long_running_coordinator={
            "harness": "claude", "model": "claude-opus-5[1m]", "effort": "high"})
        menu = self.menu(config)
        self.assertEqual(menu.document()["long_running_coordinator"], config["long_running_coordinator"])
        self.assertEqual(menu.document()["models"], config["models"])
        selected = self.selection(menu, tier="mechanical", effort="low")
        execution, route = dispatch.resolve_route(menu, selected)
        self.assertEqual((execution["backend"], execution["model"], execution["effort"]),
                         ("codex", "mechanical-model", "low"))
        self.assertEqual((route["schema_version"], route["config_schema_version"]), (3, 5))
        self.assertNotIn("practice", route)
        self.assertEqual(dispatch.resolve_historical_tier_route(menu, selected), (execution, route))
        for extra in ({"practice": "orchestrate"}, {"assignment": "long_running_coordinator"}):
            with self.assertRaises(protocol.ProtocolError):
                dispatch.resolve_route(menu, dict(selected, **extra))

    def test_schema_five_assignment_is_exact_and_requires_claude_profile(self):
        import copy
        valid = self.config(schema_version=5, long_running_coordinator={
            "harness": "claude", "model": "claude-opus-5[1m]", "effort": "high"})
        valid["models"] = {tier: {"harness": "codex", "model": "fixture"} for tier in dispatch.TIERS}
        variants = []
        missing = copy.deepcopy(valid); del missing["long_running_coordinator"]; variants.append(missing)
        missing = copy.deepcopy(valid); del missing["harness_permissions"]["claude"]; variants.append(missing)
        for key, value in (("model", "claude-opus-5"), ("model", "opus[1m]"),
                           ("effort", "low"), ("harness", "codex"), ("extra", True)):
            bad = copy.deepcopy(valid); bad["long_running_coordinator"][key] = value; variants.append(bad)
        for value in (None, [], "claude", {}, {"harness": "claude"}):
            variants.append(dict(valid, long_running_coordinator=value))
        for config in variants:
            with self.subTest(config=config), self.assertRaises(protocol.ProtocolError):
                self.menu(config)

    def test_tier_and_effort_are_independent_axes(self):
        menu = self.menu(self.config())
        high = dispatch.resolve_route(menu, self.selection(menu, effort="high"))
        low = dispatch.resolve_route(menu, self.selection(menu, effort="low"))
        advanced_route = dispatch.resolve_route(menu, self.selection(menu, tier="advanced", effort="low"))
        self.assertEqual(high[0]["model"], low[0]["model"])
        self.assertNotEqual(high[0]["effort"], low[0]["effort"])
        self.assertEqual(low[0]["effort"], advanced_route[0]["effort"])
        self.assertNotEqual(low[0]["model"], advanced_route[0]["model"])

    def test_operator_tier_mapping_changes_assignment_only(self):
        original = self.menu(self.config())
        changed = self.config()
        changed["models"]["general"]["model"] = "replacement-model"
        replacement = self.menu(changed)
        first = dispatch.resolve_route(original, self.selection(original))[1]
        second = dispatch.resolve_route(replacement, self.selection(replacement))[1]
        self.assertEqual(first["tier"], second["tier"])
        self.assertEqual(first["effort"], second["effort"])
        self.assertNotEqual(first["tier_assignment"], second["tier_assignment"])

    def test_schema_four_rejects_invalid_selection_and_config_shapes(self):
        menu = self.menu(self.config())
        for selection, pattern in ((self.selection(menu, config_sha256="0" * 64), "changed"),
                                   (self.selection(menu, tier="missing"), "tier"),
                                   (dict(self.selection(menu), model="override"), "unknown"),
                                   (dict(self.selection(menu), harness="codex"), "unknown")):
            with self.subTest(selection=selection):
                with self.assertRaisesRegex(dispatch.DispatchInput, pattern):
                    dispatch.resolve_route(menu, selection)
        invalid = [self.config(models=dict(self.config()["models"], general={"harness": "codex"})),
                   self.config(models=dict(self.config()["models"], general={"harness": "codex", "model": "x", "effort": "high"})),
                   self.config(harness_permissions={"codex": {}, "claude": {"permission_mode": "plan"}})]
        for doc in invalid:
            with self.subTest(doc=doc):
                with self.assertRaises(dispatch.DispatchInput):
                    self.menu(doc)


class RequestValidationTests(DispatchCase):
    def assertInvalid(self, changes, pattern=None):
        self.assert_dispatch_invalid(changes, pattern)

    def test_direct_dispatch_api_refuses_worker_or_invalid_inherited_context(self):
        request = self.tmp / "direct-context.json"
        request.write_text(json.dumps(self.request_doc()))
        for environment, pattern in (
                ({"WEFORGE_ROLE": "worker", "WEFORGE_ROUTING_CONFIG": str(self.config)}, "worker"),
                ({"WEFORGE_ROLE": "stage", "WEFORGE_INVOCATION": "relative.json",
                  "WEFORGE_ROUTING_CONFIG": str(self.config)}, "absolute"),
                ({"WEFORGE_INVOCATION": "/tmp/missing.json", "WEFORGE_ROUTING_CONFIG": str(self.config)},
                 "WEFORGE_ROLE")):
            with self.subTest(environment=environment):
                code, document = dispatch.dispatch_file(str(request), {"codex": ProcessAdapter({})},
                                                        environ=environment)
                self.assertEqual((code, document["status"]), (2, "invalid-input"), document)
                self.assertRegex(document["reason"], pattern)
        code, document = dispatch.dispatch_file(
            str(request), {"codex": ProcessAdapter({})}, invocation=object(),
            environ={"WEFORGE_ROLE": "worker", "WEFORGE_ROUTING_CONFIG": str(self.config)})
        self.assertEqual((code, document["status"]), (2, "invalid-input"), document)
        self.assertRegex(document["reason"], "worker")

    def test_stale_digest_requires_a_new_menu_and_classification(self):
        self.assertInvalid({"config_sha256": "0" * 64}, "reread the menu|changed")

    def test_shared_resolver_uses_tier_profile_and_retains_snapshot_evidence(self):
        menu = dispatch.read_menu({"WEFORGE_ROUTING_CONFIG": str(self.config)})
        selection = {"schema_version": 3, "tier": "general", "effort": "high",
                     "reason": "The fixture exercises the shared resolver.",
                     "config_sha256": menu.digest}
        execution, route = dispatch.resolve_route(
            menu, selection, {"codex": {"approval": "never"}})
        self.assertEqual(execution["permissions"],
                         {"sandbox": "workspace-write", "approval": "never"})
        self.assertEqual(route["tier_assignment"]["model"], "fixture-codex-model")
        self.assertEqual(route["harness_permissions"]["codex"], execution["permissions"])
        with self.assertRaisesRegex(dispatch.DispatchInput, "unknown backend"):
            dispatch.resolve_route(menu, selection, {"other": {}})

    def test_rejects_unknown_label_obsolete_permissions_and_route_overrides(self):
        self.assertInvalid({"tier": "review"}, "tier")
        self.assertInvalid({"permissions": {"claude": {}}}, "unknown")
        for key, value in (("model", "override"), ("backend", "claude"),
                           ("harness", "codex"), ("argv", ["sh"]), ("seconds", 5)):
            self.assertInvalid({key: value}, "unknown")

    def test_rejects_unknown_request_fields_duplicate_keys_and_existing_output(self):
        existing = self.tmp / "existing"
        existing.mkdir()
        self.assertInvalid({"output_dir": str(existing)}, "already exists")
        request = self.tmp / "duplicate.json"
        request.write_text('{"schema_version":1,"schema_version":1}')
        output = io.StringIO()
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.config)}, clear=False):
            with contextlib.redirect_stdout(output):
                code = cli.main(["dispatch", "--request", str(request)], adapters={})
        self.assertEqual((code, json.loads(output.getvalue())["status"]), (2, "invalid-input"))

    def test_adapter_rejects_unsupported_settings_before_artifacts_or_worker(self):
        target = self.tmp / "unsupported evidence"
        adapter = ProcessAdapter({}, preflight_error="unsupported fixture setting")
        code, document, _ = self.dispatch({}, request_changes={"output_dir": str(target)},
                                          adapter=adapter)
        self.assertEqual((code, document["status"]), (2, "invalid-input"))
        self.assertFalse(target.exists())


class StandaloneExecutionTests(DispatchCase):
    def success_plan(self, **changes):
        plan = {"require_launch": True,
                "lines": [event(type="init", session_id="fixture-session",
                                model="fixture-codex-model"),
                          event(type="result", response="usable worker response")]}
        plan.update(changes)
        return plan

    def test_real_worker_performs_allowed_file_operation_and_retains_route_evidence(self):
        effect = self.workspace / "worker effect.txt"
        raw = self.config.read_bytes()
        code, document, adapter = self.dispatch(self.success_plan(effect=str(effect)))
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertEqual(document["response"], "usable worker response")
        self.assertEqual(document["execution"]["group_state"], "exited")
        self.assertEqual(document["execution"]["reported_model"], "fixture-codex-model")
        self.assertEqual(effect.read_text(), "allowed\n")
        artifacts = document["artifacts"]
        self.assertEqual(Path(artifacts["config"]).read_bytes(), raw)
        self.write_config(model="later-model")
        self.assertEqual(Path(artifacts["config"]).read_bytes(), raw,
                         "a later menu edit cannot rewrite prior route evidence")
        route = json.loads(Path(artifacts["route"]).read_text())
        self.assertEqual(route["permissions"],
                         {"sandbox": "workspace-write", "approval": "never"})
        self.assertEqual(route["config_sha256"], hashlib.sha256(raw).hexdigest())
        self.assertEqual(stat_mode(Path(artifacts["output_dir"])), 0o700)
        self.assertEqual(stat_mode(Path(artifacts["result"])), 0o600)
        execution, workspace, brief, contexts, skills, _ = adapter.prepared
        self.assertEqual(execution["model"], "fixture-codex-model")
        self.assertEqual(execution["effort"], "high")
        self.assertEqual(document["route"]["effort"], "high")
        self.assertEqual(route["restrictions"], document["route"]["restrictions"])
        self.assertEqual((contexts, skills), ([str(self.context)], [str(self.skill)]))
        self.assertEqual(brief, "Act as a fixture worker. Return after the bounded task is complete.")

    def test_profile_permissions_are_config_owned_and_restrictions_cannot_broaden_them(self):
        code, document, _ = self.dispatch(
            self.success_plan(), request_changes={"restrictions": {"codex": {"sandbox": "workspace-write"}}})
        self.assertEqual(code, 0, document)
        self.assertIn("operator-configured", document["route"]["permissions_evidence"])
        self.assertEqual(document["route"]["restrictions"],
                         {"codex": {"sandbox": "workspace-write"}})
        self.assert_dispatch_invalid({"restrictions": {"codex": {"sandbox": "read-only"}}},
                                     "does not match")
        self.assert_dispatch_invalid({"restrictions": {"codex": {"network_access": True}}},
                                     "unsupported")

    def test_failing_child_preserves_partial_response_and_settles_group(self):
        code, document, _ = self.dispatch(self.success_plan(exit=7))
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertEqual(document["response"], "usable worker response")
        self.assertEqual(document["execution"]["group_state"], "exited")
        self.assertEqual(document["execution"]["exit_code"], 7)

    def test_empty_response_and_malformed_events_fail_with_retained_evidence(self):
        cases = (
            {"lines": [event(type="init", session_id="s", model="fixture-codex-model")]},
            {"lines": ["not-json", event(type="init", session_id="s",
                                         model="fixture-codex-model"),
                       event(type="result", response="partial response")]},
        )
        for plan in cases:
            with self.subTest(plan=plan):
                code, document, _ = self.dispatch(plan)
                self.assertEqual((code, document["status"]), (5, "failed"), document)
                self.assertEqual(document["execution"]["group_state"], "exited")
                self.assertTrue(Path(document["artifacts"]["route"]).is_file())

    def test_reported_model_mismatch_fails_but_missing_telemetry_is_unknown(self):
        mismatch = self.success_plan(lines=[
            event(type="init", session_id="s", model="other-model"),
            event(type="result", response="partial")])
        code, document, _ = self.dispatch(mismatch)
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertRegex(document["reason"], "does not match")
        unknown = self.success_plan(lines=[event(type="init", session_id="s"),
                                           event(type="result", response="done")])
        code, document, _ = self.dispatch(unknown)
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertIsNone(document["execution"]["reported_model"])

    def test_matching_reported_effort_succeeds_and_is_retained(self):
        plan = self.success_plan(lines=[
            event(type="init", session_id="s", model="fixture-codex-model", effort="high"),
            event(type="result", response="done")])
        code, document, _ = self.dispatch(plan)
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertEqual(document["execution"]["reported_effort"], "high")
        self.assertIn("served model and effort", " ".join(document["execution"]["observation_limits"]))

    def test_mismatched_reported_effort_fails_with_retained_evidence(self):
        plan = self.success_plan(lines=[
            event(type="init", session_id="s", model="fixture-codex-model", effort="low"),
            event(type="result", response="partial")])
        code, document, _ = self.dispatch(plan)
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertIn("reported effort", document["reason"])
        self.assertEqual(document["execution"]["reported_effort"], "low")
        self.assertTrue(Path(document["artifacts"]["observation"]).is_file())
        self.assertTrue(Path(document["artifacts"]["result"]).is_file())

    def test_absent_reported_effort_remains_unknown_without_failure(self):
        plan = self.success_plan(lines=[
            event(type="init", session_id="s", model="fixture-codex-model"),
            event(type="result", response="done")])
        code, document, _ = self.dispatch(plan)
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertIsNone(document["execution"]["reported_effort"])

    def test_model_and_effort_mismatches_are_reported_together(self):
        plan = self.success_plan(lines=[
            event(type="init", session_id="s", model="other-model", effort="low"),
            event(type="result", response="partial")])
        code, document, _ = self.dispatch(plan)
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertIn("reported model", document["reason"])
        self.assertIn("reported effort", document["reason"])

    def test_obsolete_dispatch_seconds_is_rejected_before_worker_launch(self):
        self.assert_dispatch_invalid({"seconds": 0.2}, "unknown")

    def test_surviving_descendant_is_terminated_before_success(self):
        pidfile = self.tmp / "grandchild.pid"
        code, document, _ = self.dispatch(self.success_plan(grandchild=str(pidfile)))
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertEqual(document["execution"]["group_state"], "exited")
        self.assertTrue(document["execution"]["signals"])
        self.assertIsNone(ownership._stat(int(pidfile.read_text())))

    def test_sigint_and_sigterm_interruptions_cleanup_the_real_group(self):
        for number in (signal.SIGINT, signal.SIGTERM):
            with self.subTest(signal=number):
                pidfile = self.tmp / f"leader-{number}.pid"
                request = self.tmp / f"signal-{number}.json"
                request.write_text(json.dumps(self.request_doc()))
                adapter = ProcessAdapter({"pidfile": str(pidfile), "sleep": 30})

                def interrupt():
                    deadline = time.monotonic() + 10
                    while not pidfile.exists() and time.monotonic() < deadline:
                        time.sleep(.005)
                    os.kill(os.getpid(), number)

                sender = threading.Thread(target=interrupt)
                sender.start()
                output = io.StringIO()
                with mock.patch.dict(os.environ,
                                     {"WEFORGE_ROUTING_CONFIG": str(self.config)}, clear=False):
                    with contextlib.redirect_stdout(output):
                        code = cli.main(["dispatch", "--request", str(request)],
                                        adapters={"codex": adapter})
                sender.join(10)
                document = json.loads(output.getvalue())
                self.assertEqual((code, document["status"], document["execution"]["ending"]),
                                 (4, "stopped", "interrupted"), document)
                self.assertEqual(document["execution"]["interrupt_signal"],
                                 signal.Signals(number).name)
                self.assertEqual(document["execution"]["group_state"], "exited")


class ManagedDispatchTests(RunnerCase):
    """Managed routing over a real supervisor, checkout and control socket."""

    def setUp(self):
        super().setUp()
        self.config = self.tmp / "routing.json"
        self.context = self.ws / "dispatch context.txt"
        self.context.write_text("context\n")
        self.skill = self.ws / "DISPATCH-SKILL.md"
        self.skill.write_text("---\nname: fixture\n---\n")
        self.counter = 0
        self.write_config()
        doc = self.request_doc()
        doc["stage"]["route"] = {"schema_version": 4, "tier": "general", "effort": "high",
                                  "reason": "Managed fixture stage.",
                                  "config_sha256": hashlib.sha256(self.config.read_bytes()).hexdigest()}
        self.request_path.write_text(json.dumps(doc))

    def write_config(self, *, backend="codex", model=None, effort="high"):
        model = model or f"fixture-{backend}-model"
        profiles = {"codex": {"sandbox": "workspace-write", "approval": "never"},
                    "claude": {"permission_mode": "plan", "allowed_tools": ["Read"]}}
        doc = {"schema_version": 5, "long_running_coordinator": {
            "harness": "claude", "model": "claude-opus-5[1m]", "effort": "high"}, "models": {
            tier: {"harness": backend, "model": model}
            for tier in ("mechanical", "focused", "general", "advanced")
        }, "harness_permissions": profiles}
        self.config.write_text(json.dumps(doc, indent=2))

    def dispatch_request(self, *, backend="codex", effort="high", restrictions=None):
        self.counter += 1
        doc = {
            "schema_version": 3,
            "tier": "general",
            "effort": effort,
            "reason": "The task is a bounded managed fixture.",
            "config_sha256": hashlib.sha256(self.config.read_bytes()).hexdigest(),
            "brief": "Act as a fixture worker without coordinator return obligations.",
            "workspace": str(self.ws),
            "context_files": [str(self.context)],
            "required_skills": [str(self.skill)],
            "output_dir": str(self.tmp / f"managed artifacts {self.counter}"),
        }
        if restrictions is not None:
            doc["restrictions"] = restrictions
        return doc

    def managed_dispatch(self, invocation, adapter, **request_changes):
        request = self.tmp / f"managed request {self.counter + 1}.json"
        doc = self.dispatch_request(backend=adapter.backend, **request_changes)
        request.write_text(json.dumps(doc))
        output = io.StringIO()
        with mock.patch.dict(os.environ, {"WEFORGE_ROUTING_CONFIG": str(self.config)},
                             clear=False):
            with contextlib.redirect_stdout(output):
                code = cli.main(["dispatch", "--request", str(request),
                                 "--invocation", str(invocation)],
                                adapters={adapter.backend: adapter})
        return code, json.loads(output.getvalue())

    def active_invocation(self, *, request=None, plans=None, launches=1):
        gate = self.fifo(f"dispatch-{self.counter}.fifo")
        if plans is None:
            plans = [[launched(self.log()), {"do": "fifo", "path": str(gate)},
                      submit("fulfilled")]]
        front = self.frontend(plans, "start", "--request", request or self.request_path)
        self.wait_launches(launches)
        entries = self.lines()
        invocation = self.invocation_dir(entries[-1]["invocation_id"]) / protocol.INVOCATION_FILE
        return front, gate, invocation, entries

    def finish_active(self, front, gate):
        self.release(gate)
        code, document = self.finish(front)
        self.assertEqual(code, 0, document)

    def success_plan(self, model="fixture-codex-model", effort=None, **changes):
        init = {"type": "init", "session_id": "managed-session", "model": model}
        if effort is not None:
            init["effort"] = effort
        plan = {"require_launch": True,
                "lines": [event(**init),
                          event(type="result", response="managed worker response")]}
        plan.update(changes)
        return plan

    def test_coordinator_does_not_lend_its_route_to_managed_worker(self):
        doc = self.request_doc()
        doc["stage"]["practice"] = "orchestrate"
        doc["stage"]["route"] = {"schema_version": 4, "reason": "Sustained coordination",
                                  "config_sha256": dispatch.read_menu().digest}
        self.request_path.write_text(json.dumps(doc))
        front, gate, invocation, _ = self.active_invocation()
        adapter = ProcessAdapter(self.success_plan(effort="low"))
        try:
            prepared = json.loads(invocation.read_text())
            self.assertEqual(prepared["execution"]["model"], "claude-opus-5[1m]")
            code, result = self.managed_dispatch(invocation, adapter, effort="low")
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, result["status"]), (0, "completed"), result)
        self.assertEqual((result["route"]["schema_version"], result["route"]["tier"],
                          result["route"]["model"], result["route"]["effort"]),
                         (3, "general", "fixture-codex-model", "low"))
        self.assertEqual(adapter.prepared[0]["permissions"],
                         {"sandbox": "workspace-write", "approval": "never"})
        self.assertEqual(result["execution"]["group_state"], "exited")
        self.assertEqual(result["execution"]["invocation_id"], prepared["invocation_id"])

    def test_bounded_worker_has_registered_handle_response_and_terminal_group_evidence(self):
        front, gate, invocation, _ = self.active_invocation()
        effect = self.tmp / "managed effect"
        adapter = ProcessAdapter(self.success_plan(effect=str(effect)))
        try:
            code, document = self.managed_dispatch(invocation, adapter)
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertEqual(document["response"], "managed worker response")
        execution = document["execution"]
        self.assertEqual((execution["mode"], execution["group_state"], execution["ending"]),
                         ("managed", "exited", "exited"))
        self.assertEqual(execution["run_id"], self.run_id())
        self.assertEqual(execution["invocation_id"], json.loads(invocation.read_text())[
            "invocation_id"])
        barrier = ownership.read_barrier(self.body(), execution["worker_id"])
        self.assertEqual((barrier["type"], barrier["settlement"]["basis"]),
                         ("managed-worker", "observed-exit"))
        self.assertEqual(effect.read_text(), "allowed\n")
        self.assertTrue(Path(document["artifacts"]["stdout"]).is_relative_to(
            Path(invocation).parent))
        prepared = adapter.prepared[0]
        self.assertEqual(prepared["permissions"],
                         {"sandbox": "workspace-write", "approval": "never"})
        self.assertEqual(prepared["effort"], "high")
        self.assertEqual(document["route"]["effort"], "high")
        self.assertEqual(document["route"]["restrictions"], {})

    def test_selected_permissions_reach_both_backend_worker_preparations(self):
        front, gate, invocation, _ = self.active_invocation()
        try:
            cases = (
                ("codex", {"sandbox": "workspace-write", "approval": "never"}),
                ("claude", {"permission_mode": "plan", "allowed_tools": ["Read"]}),
            )
            for backend, permissions in cases:
                with self.subTest(backend=backend):
                    model = f"fixture-{backend}-model"
                    self.write_config(backend=backend, model=model)
                    adapter = ProcessAdapter(self.success_plan(model=model), backend=backend)
                    code, document = self.managed_dispatch(
                        invocation, adapter, restrictions={backend: permissions})
                    self.assertEqual((code, document["status"]), (0, "completed"), document)
                    self.assertEqual(adapter.prepared[0]["permissions"], permissions)
                    self.assertEqual(document["route"]["permissions"], permissions)
        finally:
            self.finish_active(front, gate)

    def test_stop_during_work_terminates_the_registered_group(self):
        front, gate, invocation, _ = self.active_invocation()
        pidfile = self.tmp / "managed worker.pid"
        adapter = ProcessAdapter(self.success_plan(pidfile=str(pidfile), sleep=30))
        returned = []

        def run_dispatch():
            returned.append(self.managed_dispatch(invocation, adapter))

        thread = threading.Thread(target=run_dispatch)
        thread.start()
        wait_until(pidfile.exists, what="managed dispatch worker pid")
        response = control.request(Path(self.run_of().dir, protocol.CONTROL_SOCKET), {
            "schema_version": 1, "op": "stop", "run_id": self.run_id()}, timeout=5)
        self.assertTrue(response["ok"], response)
        thread.join(15)
        self.assertFalse(thread.is_alive())
        code, document = returned[0]
        self.assertEqual((code, document["status"]), (4, "stopped"), document)
        self.assertIn(document["execution"]["ending"], ("stopped", "coordinator-ended"))
        self.assertEqual(document["execution"]["group_state"], "exited")
        self.assertTrue(gone(int(pidfile.read_text())))
        front_code, front_doc = self.finish(front)
        self.assertEqual(front_code, 4, front_doc)

    def test_stale_invocation_is_refused_without_launch_or_fallback(self):
        gate = self.fifo("stale.fifo")
        plans = [[launched(self.log(), "first"), submit("continue")],
                 [launched(self.log(), "second"), {"do": "fifo", "path": str(gate)},
                  submit("fulfilled")]]
        code, first = self.start([plans[0]])
        self.assertEqual(code, 0, first)
        stage = self.write_stage(first["stage_basis"])
        stage_doc = json.loads(Path(stage).read_text())
        stage_doc["route"] = {"schema_version": 4, "tier": "general", "effort": "high",
                              "reason": "Managed fixture stage.",
                              "config_sha256": dispatch.read_menu().digest}
        Path(stage).write_text(json.dumps(stage_doc))
        front = self.frontend([plans[1]], "resume", *self.identity_args(), "--stage", stage)
        self.wait_launches(2)
        entries = self.lines()
        stale = self.invocation_dir(entries[0]["invocation_id"]) / protocol.INVOCATION_FILE
        effect = self.tmp / "must not launch stale"
        adapter = ProcessAdapter(self.success_plan(effect=str(effect)))
        before = len(ownership.list_barriers(self.body()))
        try:
            code, document = self.managed_dispatch(stale, adapter)
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, document["status"]), (3, "ownership-blocked"), document)
        self.assertFalse(effect.exists())
        self.assertEqual(adapter.prepare_calls, 1)
        self.assertEqual(len(ownership.list_barriers(self.body())), before)

    def completed_invocation(self):
        code, document = self.start([[launched(self.log()), submit("fulfilled")]])
        self.assertEqual(code, 0, document)
        [entry] = self.lines()
        return self.invocation_dir(entry["invocation_id"]) / protocol.INVOCATION_FILE

    def test_refused_socket_never_retries_or_falls_back_to_standalone(self):
        invocation = self.completed_invocation()
        effect = self.tmp / "must not launch refused"
        adapter = ProcessAdapter(self.success_plan(effect=str(effect)))
        code, document = self.managed_dispatch(invocation, adapter)
        self.assertEqual((code, document["status"]), (3, "ownership-blocked"), document)
        self.assertFalse(effect.exists())
        self.assertEqual(adapter.prepare_calls, 1)
        self.assertIn("never falls back", document["next_action"])

    def unanswered_socket(self, path):
        directory = os.open(Path(path).parent, os.O_RDONLY | os.O_DIRECTORY)
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        try:
            listener.bind(f"/proc/self/fd/{directory}/{Path(path).name}")
        finally:
            os.close(directory)
        listener.listen(1)
        accepted = []

        def serve():
            conn, _ = listener.accept()
            accepted.append(True)
            conn.close()

        thread = threading.Thread(target=serve)
        thread.start()

        def cleanup():
            thread.join(5)
            listener.close()
            with contextlib.suppress(FileNotFoundError):
                os.unlink(path)
        return accepted, cleanup

    def test_lost_response_is_uncertain_and_never_retried_or_run_standalone(self):
        invocation = self.completed_invocation()
        effect = self.tmp / "must not launch after lost response"
        adapter = ProcessAdapter(self.success_plan(effect=str(effect)))
        socket_path = Path(self.run_of().dir, protocol.CONTROL_SOCKET)
        accepted, cleanup = self.unanswered_socket(socket_path)
        try:
            code, document = self.managed_dispatch(invocation, adapter)
        finally:
            cleanup()
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertIn("unknown", document["next_action"])
        self.assertEqual(len(accepted), 1)
        self.assertEqual(adapter.prepare_calls, 1)
        self.assertFalse(effect.exists())

    def test_unreadable_managed_log_retains_supervisor_path_and_fails(self):
        front, gate, invocation, _ = self.active_invocation()
        try:
            plan = self.success_plan(remove_managed_stdout=str(self.ws / ".git/weforge"))
            code, document = self.managed_dispatch(invocation, ProcessAdapter(plan))
            self.assertEqual((code, document["status"]), (5, "failed"), document)
            stdout = Path(document["artifacts"]["stdout"])
            self.assertFalse(stdout.exists())
            self.assertFalse(stdout.is_relative_to(Path(document["artifacts"]["output_dir"])))
            self.assertTrue(any("could not be read" in error
                                for error in document["execution"]["harness_errors"]))
        finally:
            self.finish_active(front, gate)

    def test_managed_normalization_rejects_missing_response_bad_events_errors_and_model_mismatch(self):
        front, gate, invocation, _ = self.active_invocation()
        plans = (
            {"lines": [event(type="init", session_id="s", model="fixture-codex-model")]},
            {"lines": ["not-json", event(type="init", session_id="s",
                                          model="fixture-codex-model"),
                       event(type="result", response="partial")]},
            {"lines": [event(type="init", session_id="s", model="fixture-codex-model"),
                       event(type="error", message="harness failed"),
                       event(type="result", response="partial")]},
            {"lines": [event(type="init", session_id="s", model="wrong-model"),
                       event(type="result", response="partial")]},
        )
        try:
            for plan in plans:
                with self.subTest(plan=plan):
                    code, document = self.managed_dispatch(invocation, ProcessAdapter(plan))
                    self.assertEqual((code, document["status"]), (5, "failed"), document)
                    self.assertEqual(document["execution"]["group_state"], "exited")
        finally:
            self.finish_active(front, gate)

    def test_managed_matching_reported_effort_succeeds_and_is_retained(self):
        front, gate, invocation, _ = self.active_invocation()
        plan = self.success_plan(effort="high")
        try:
            code, document = self.managed_dispatch(invocation, ProcessAdapter(plan))
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertEqual(document["execution"]["reported_effort"], "high")
        self.assertIn("served model and effort", " ".join(document["execution"]["observation_limits"]))

    def test_managed_mismatched_reported_effort_fails_with_retained_evidence(self):
        front, gate, invocation, _ = self.active_invocation()
        plan = self.success_plan(effort="low")
        try:
            code, document = self.managed_dispatch(invocation, ProcessAdapter(plan))
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertIn("reported effort", document["reason"])
        self.assertEqual(document["execution"]["reported_effort"], "low")
        self.assertTrue(Path(document["artifacts"]["observation"]).is_file())
        self.assertTrue(Path(document["artifacts"]["result"]).is_file())

    def test_managed_absent_reported_effort_remains_unknown_without_failure(self):
        front, gate, invocation, _ = self.active_invocation()
        plan = self.success_plan()
        try:
            code, document = self.managed_dispatch(invocation, ProcessAdapter(plan))
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, document["status"]), (0, "completed"), document)
        self.assertIsNone(document["execution"]["reported_effort"])

    def test_managed_model_and_effort_mismatches_are_reported_together(self):
        front, gate, invocation, _ = self.active_invocation()
        plan = self.success_plan(model="other-model", effort="low")
        try:
            code, document = self.managed_dispatch(invocation, ProcessAdapter(plan))
        finally:
            self.finish_active(front, gate)
        self.assertEqual((code, document["status"]), (5, "failed"), document)
        self.assertIn("reported model", document["reason"])
        self.assertIn("reported effort", document["reason"])


if __name__ == "__main__":
    unittest.main()
