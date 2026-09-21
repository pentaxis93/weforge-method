"""Deterministic checks for the Codex and Claude lifecycle adapters (Task 2).

Nothing here invokes a real CLI: every check builds argv, stdin, environment and
harness observations from fixed inputs, so the suite is reproducible on a machine
without either harness installed. The bounded real probes are separate and
disposable, and their transcripts live in the adapter documentation.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import ast
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
import uuid
from unittest import mock

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from runtime import cli, protocol, supervisor  # noqa: E402
from runtime.supervisor import AdapterError  # noqa: E402
from harnesses.claude import lifecycle as claude_lifecycle  # noqa: E402
from harnesses.codex import lifecycle as codex_lifecycle  # noqa: E402

RECORD = "public/docs/work.md"
ENTRY_TEXT = "Advance HELP once.\nReturn at the condition."


def value_after(argv, flag):
    """The single value of `flag` in argv, requiring exactly one occurrence."""
    positions = [index for index, item in enumerate(argv) if item == flag]
    assert len(positions) == 1, f"{flag} appears {len(positions)} times in {argv}"
    return argv[positions[0] + 1]


def values_after(argv, flag):
    """Every value of a repeatable or variadic `flag` until the next option."""
    values = []
    for index, item in enumerate(argv):
        if item != flag:
            continue
        for candidate in argv[index + 1:]:
            if candidate.startswith("-"):
                break
            values.append(candidate)
    return values


class AdapterCase(unittest.TestCase):
    """A disposable checkout whose paths contain spaces; no CLI is invoked."""

    backend = "codex"

    def setUp(self):
        self.tmp = Path(os.path.realpath(tempfile.mkdtemp(prefix="weforge adapter ")))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.ws = self.tmp / "work space"
        (self.ws / "public/docs").mkdir(parents=True)
        (self.ws / RECORD).write_text("# Work\n")
        (self.ws / ".git").mkdir()
        (self.ws / "docs").mkdir()
        (self.ws / "docs/entry notes.md").write_text("entry\n")
        self.checkout = protocol.Checkout(workspace=str(self.ws), git_dir=str(self.ws / ".git"))
        # An existing executable file stands in for an installed CLI in preflight.
        self.binary = self.tmp / "installed cli"
        self.binary.write_text("#!/bin/sh\nexit 0\n")
        self.binary.chmod(0o755)
        lifecycle = (codex_lifecycle if self.backend == "codex" else claude_lifecycle)
        self.capabilities = mock.patch.object(
            lifecycle, "MODEL_EFFORTS",
            {f"fixture-{self.backend}-model": ("low", "medium", "high", "xhigh")})
        self.capabilities.start()
        self.addCleanup(self.capabilities.stop)

    def execution(self, **changes):
        doc = {"backend": "codex", "model": "fixture-codex-model", "effort": "high",
               "permissions": {"sandbox": "workspace-write", "approval": "never"}}
        doc.update(changes)
        return doc

    def invocation(self, execution=None, **changes):
        doc = {
            "schema_version": 1,
            "workspace": str(self.ws),
            "body": "HELP",
            "record": RECORD,
            "entry": {"text": ENTRY_TEXT, "files": ["docs/entry notes.md"]},
            "assignment": {"work": "Plan HELP-1", "return_condition": "Plan recorded"},
            "context": {},
            "authority": {"request": "Plan HELP-1", "endpoint": "HELP-1 planned"},
            "execution": execution or self.execution(),
        }
        request = protocol.resolve_request(protocol.validate_request(doc), self.checkout)
        return protocol.prepare_invocation(
            request, run_id=str(uuid.uuid4()),
            operational_dir=str(self.ws / ".git/weforge/runs/HELP-key"), kind="advance",
            allowance=protocol.Allowance(used_invocations=0, used_seconds=0.0,
                                         remaining_invocations=8, remaining_seconds=3600.0,
                                         invocation_seconds=900.0), **changes)


# Codex ---------------------------------------------------------------------

class CodexPreflightTests(AdapterCase):
    def adapter(self, **changes):
        return codex_lifecycle.CodexAdapter(executable=str(self.binary), **changes)

    def test_accepts_supplied_sandbox_and_approval_and_reports_capabilities(self):
        capabilities = self.adapter().preflight(self.execution())
        self.assertIsInstance(capabilities, supervisor.Capabilities)
        self.assertEqual(capabilities.backend, "codex")
        self.assertFalse(capabilities.native_worker_termination)
        self.assertTrue(capabilities.worker_observations)

    def test_accepts_each_fixture_qualified_mission_effort(self):
        for effort in ("low", "medium", "high", "xhigh"):
            with self.subTest(effort=effort):
                self.assertEqual(self.adapter().preflight(self.execution(effort=effort)).backend,
                                 "codex")

    def test_rejects_unknown_model_before_it_checks_for_an_executable(self):
        with mock.patch.object(codex_lifecycle.shutil, "which", side_effect=AssertionError(
                "preflight must not reach executable lookup")):
            with self.assertRaisesRegex(AdapterError,
                                        r"fixture-unknown.*high.*model-specific evidence"):
                self.adapter().preflight(self.execution(model="fixture-unknown"))

    def test_rejects_unqualified_effort_for_a_known_fixture_model(self):
        with mock.patch.object(codex_lifecycle, "MODEL_EFFORTS",
                               {"fixture-codex-model": ("high",)}):
            with self.assertRaisesRegex(AdapterError,
                                        r"fixture-codex-model.*low.*qualified efforts: high"):
                self.adapter().preflight(self.execution(effort="low"))

    def test_rejects_non_mission_effort_vocabulary(self):
        for effort in ("max", "ultra", "extreme"):
            with self.subTest(effort=effort), self.assertRaisesRegex(
                    AdapterError, r"must be exactly one of low, medium, high, xhigh"):
                self.adapter().preflight(self.execution(effort=effort))

    def test_rejects_a_missing_executable_without_substituting_a_backend(self):
        adapter = codex_lifecycle.CodexAdapter(executable=str(self.tmp / "not installed"))
        with self.assertRaisesRegex(AdapterError, "not installed|cannot be found|not found"):
            adapter.preflight(self.execution())

    def test_rejects_another_backend(self):
        with self.assertRaisesRegex(AdapterError, "claude"):
            self.adapter().preflight(self.execution(backend="claude"))

    def test_rejects_runner_controlled_flag_conflicts(self):
        for key in ("model", "effort", "config", "cd", "json", "output_last_message", "profile",
                    "resume"):
            with self.subTest(key=key), self.assertRaisesRegex(AdapterError, "runner"):
                self.adapter().preflight(self.execution(permissions={key: "anything"}))

    def test_rejects_a_fallback_model(self):
        with self.assertRaisesRegex(AdapterError, "fallback"):
            self.adapter().preflight(self.execution(permissions={"fallback_model": "other"}))

    def test_rejects_a_blanket_sandbox_and_approval_bypass(self):
        for key in ("dangerously_bypass_approvals_and_sandbox", "dangerously_bypass_hook_trust"):
            with self.subTest(key=key), self.assertRaisesRegex(AdapterError, "explicit"):
                self.adapter().preflight(self.execution(permissions={key: True}))

    def test_rejects_unsupported_settings_naming_the_supported_ones(self):
        with self.assertRaisesRegex(AdapterError, "turbo") as caught:
            self.adapter().preflight(self.execution(permissions={"turbo": True}))
        self.assertIn("sandbox", str(caught.exception))

    def test_rejects_settings_the_exec_surface_does_not_accept(self):
        # --search exists on the interactive `codex`, not on `codex exec`.
        with self.assertRaisesRegex(AdapterError, "search"):
            self.adapter().preflight(self.execution(permissions={"search": True}))

    def test_rejects_values_outside_the_documented_choices(self):
        cases = ({"sandbox": "anything-goes"}, {"approval": "sometimes"}, {"sandbox": True},
                 {"approval": ["never"]}, {"search": "yes"}, {"add_dir": True})
        for permissions in cases:
            with self.subTest(permissions=permissions), self.assertRaises(AdapterError):
                self.adapter().preflight(self.execution(permissions=permissions))

    def test_accepts_network_access_true_or_omitted_under_workspace_write(self):
        for permissions in ({"sandbox": "workspace-write", "approval": "never",
                             "network_access": True},
                            {"sandbox": "workspace-write", "approval": "never"}):
            with self.subTest(permissions=permissions):
                self.adapter().preflight(self.execution(permissions=permissions))

    def test_refuses_explicit_network_access_false_under_workspace_write(self):
        # Executed qualification: the bridge cannot connect back, so this fails clearly
        # in preflight instead of spending an attempt and its reconciliation.
        for approval in ("never", "on-request"):
            permissions = {"sandbox": "workspace-write", "approval": approval,
                           "network_access": False}
            with self.subTest(approval=approval), self.assertRaisesRegex(
                    AdapterError, r"(?s)network_access.*false.*unsupported.*qualification"):
                self.adapter().preflight(self.execution(permissions=permissions))

    def test_rejects_network_access_that_is_not_a_boolean(self):
        for value in ("true", "false", 1, 0, ["true"]):
            permissions = {"sandbox": "workspace-write", "approval": "never",
                           "network_access": value}
            with self.subTest(value=value), self.assertRaisesRegex(AdapterError,
                                                                   "network_access"):
                self.adapter().preflight(self.execution(permissions=permissions))

    def test_rejects_network_access_outside_an_explicit_workspace_write_sandbox(self):
        for permissions in ({"network_access": True},
                            {"sandbox": "read-only", "network_access": True},
                            {"sandbox": "danger-full-access", "network_access": False}):
            with self.subTest(permissions=permissions), self.assertRaisesRegex(
                    AdapterError, "workspace-write"):
                self.adapter().preflight(self.execution(permissions=permissions))

    def test_resolves_required_plugin_skills_and_reports_resolver_failure(self):
        resolved = self.tmp / "cache/superpowers/skills/brainstorming/SKILL.md"
        resolved.parent.mkdir(parents=True)
        resolved.write_text("---\nname: brainstorming\n---\n")
        calls = []

        def resolver(plugin, skill):
            calls.append((plugin, skill))
            return str(resolved)

        execution = self.execution(plugin_skills=[{"plugin": "superpowers@market",
                                                   "skill": "brainstorming"}])
        self.adapter(resolver=resolver).preflight(execution)
        self.assertEqual(calls, [("superpowers@market", "brainstorming")])

        def failing(plugin, skill):
            raise ValueError("plugin superpowers@market must be installed and enabled")

        with self.assertRaisesRegex(AdapterError, "installed and enabled"):
            self.adapter(resolver=failing).preflight(execution)


class CodexPrepareTests(AdapterCase):
    def setUp(self):
        super().setUp()
        self.adapter = codex_lifecycle.CodexAdapter()

    def spec(self, execution=None, **changes):
        invocation = self.invocation(execution, **changes)
        spec = supervisor.check_spec(self.adapter.prepare(invocation))
        return invocation, spec

    def test_launches_a_fresh_exec_with_json_events_and_a_last_message_file(self):
        invocation, spec = self.spec()
        self.assertEqual(spec.argv[:2], ("codex", "exec"))
        self.assertIn("--json", spec.argv)
        self.assertEqual(value_after(spec.argv, "--output-last-message"),
                         str(Path(invocation.invocation_dir) / "last-message.md"))
        self.assertEqual(spec.argv[-1], "-", "the prompt is read from stdin")

    def test_never_resumes_or_continues_an_outer_conversation(self):
        _, spec = self.spec()
        for forbidden in ("resume", "--resume", "fork", "--last", "-c", "--continue"):
            self.assertNotIn(forbidden, spec.argv)

    def test_preserves_the_exact_model_effort_and_permission_settings(self):
        _, spec = self.spec()
        self.assertEqual(value_after(spec.argv, "--model"), "fixture-codex-model")
        self.assertEqual(values_after(spec.argv, "--config"),
                         ['model_reasoning_effort="high"', 'approval_policy="never"'])
        self.assertEqual(value_after(spec.argv, "--sandbox"), "workspace-write")
        self.assertNotIn("--ask-for-approval", spec.argv, "codex exec has no approval flag")
        self.assertNotIn("--dangerously-bypass-approvals-and-sandbox", spec.argv)

    def test_passes_optional_permission_settings_only_when_supplied(self):
        extra = self.ws / "other space"
        extra.mkdir()
        _, spec = self.spec(self.execution(permissions={
            "sandbox": "read-only", "approval": "on-request",
            "skip_git_repo_check": True, "add_dir": [str(extra)]}))
        self.assertIn("--skip-git-repo-check", spec.argv)
        self.assertIn('approval_policy="on-request"', spec.argv)
        self.assertEqual(values_after(spec.argv, "--add-dir"), [str(extra)])

    def test_passes_network_access_unchanged_only_when_supplied(self):
        _, spec = self.spec(self.execution(permissions={
            "sandbox": "workspace-write", "approval": "never", "network_access": True}))
        self.assertEqual(values_after(spec.argv, "--config"),
                         ['model_reasoning_effort="high"', 'approval_policy="never"',
                          "sandbox_workspace_write.network_access=true"])
        self.assertEqual(value_after(spec.argv, "--sandbox"), "workspace-write")
        _, spec = self.spec()
        self.assertFalse([item for item in spec.argv if "network_access" in item],
                         "an omitted setting is never supplied on the caller's behalf")

    def test_uses_only_options_the_exec_surface_accepts(self):
        """`codex exec` is narrower than the interactive `codex` (codex-cli 0.154.0)."""
        extra = self.ws / "other space"
        extra.mkdir()
        _, spec = self.spec(self.execution(permissions={
            "sandbox": "read-only", "approval": "never", "skip_git_repo_check": True,
            "add_dir": [str(extra)]}))
        accepted = {"--model", "--config", "--cd", "--json", "--output-last-message", "--sandbox",
                    "--add-dir", "--skip-git-repo-check"}
        used = {argument for argument in spec.argv if argument.startswith("-")} - {"-"}
        self.assertEqual(used - accepted, set())

    def test_keeps_paths_with_spaces_as_single_arguments(self):
        invocation, spec = self.spec()
        self.assertIn(" ", str(self.ws))
        self.assertEqual(value_after(spec.argv, "--cd"), str(self.ws))
        self.assertEqual(spec.cwd, str(self.ws))
        for argument in spec.argv:
            self.assertNotIn("\\ ", argument, "a path is never shell-escaped in an argv list")
        self.assertIn(str(Path(invocation.invocation_dir)), value_after(
            spec.argv, "--output-last-message"))

    def test_the_prompt_carries_the_entry_text_and_the_prepared_invocation_path(self):
        invocation, spec = self.spec()
        prompt = spec.stdin_bytes.decode("utf-8")
        self.assertIn(ENTRY_TEXT, prompt)
        self.assertIn(str(Path(invocation.invocation_dir) / protocol.INVOCATION_FILE), prompt)

    def test_prepends_an_explicit_read_instruction_for_required_plugin_skills(self):
        resolved = str(self.tmp / "cache/superpowers/skills/brainstorming/SKILL.md")
        self.adapter = codex_lifecycle.CodexAdapter(resolver=lambda plugin, skill: resolved)
        _, spec = self.spec(self.execution(
            permissions={"sandbox": "read-only"},
            plugin_skills=[{"plugin": "superpowers@market", "skill": "brainstorming"}]))
        prompt = spec.stdin_bytes.decode("utf-8")
        self.assertIn(resolved, prompt)
        self.assertIn("read the following required skill completely", prompt)
        self.assertLess(prompt.index(resolved), prompt.index(ENTRY_TEXT),
                        "the explicit-load instruction precedes the unchanged entry text")

    def test_inherits_the_environment_needed_for_authentication(self):
        _, spec = self.spec()
        self.assertEqual(spec.env.get("PATH"), os.environ.get("PATH"))

    def test_worker_keeps_route_settings_and_excludes_coordinator_instructions(self):
        output = self.tmp / "worker evidence"
        context = self.ws / "docs/entry notes.md"
        skill = self.ws / "docs/SKILL.md"
        skill.write_text("---\nname: fixture\n---\n")
        execution = self.execution(permissions={"sandbox": "workspace-write", "approval": "never",
                                                "network_access": False})
        spec = supervisor.check_spec(self.adapter.prepare_worker(
            execution, str(self.ws), ENTRY_TEXT, [str(context)], [str(skill)], str(output)))
        self.assertEqual(value_after(spec.argv, "--model"), "fixture-codex-model")
        self.assertEqual(values_after(spec.argv, "--config"),
                         ['model_reasoning_effort="high"', 'approval_policy="never"',
                          "sandbox_workspace_write.network_access=false"])
        self.assertEqual(value_after(spec.argv, "--output-last-message"),
                         str(output / codex_lifecycle.LAST_MESSAGE))
        prompt = spec.stdin_bytes.decode()
        self.assertIn(ENTRY_TEXT, prompt)
        self.assertIn(str(context), prompt)
        self.assertIn(str(skill), prompt)
        self.assertIn("delegated worker", prompt)
        self.assertIn("dispatch further workers", prompt)
        self.assertNotIn("Prepared invocation", prompt)
        self.assertNotIn("control socket", prompt)

    def test_worker_network_false_is_separate_from_coordinator_refusal(self):
        execution = self.execution(permissions={"sandbox": "workspace-write", "approval": "never",
                                                "network_access": False})
        with self.assertRaisesRegex(AdapterError, "bridge"):
            self.adapter.prepare(self.invocation(execution))
        worker_adapter = codex_lifecycle.CodexAdapter(executable=str(self.binary))
        self.assertEqual(worker_adapter.preflight_worker(execution).backend, "codex")
        spec = self.adapter.prepare_worker(execution, str(self.ws), ENTRY_TEXT, [], [],
                                           str(self.tmp / "worker"))
        self.assertIn("sandbox_workspace_write.network_access=false", spec.argv)

    def test_worker_response_comes_only_from_the_last_message_artifact(self):
        with self.assertRaisesRegex(AdapterError, "unreadable"):
            self.adapter.worker_response(b'{"message":"not a response"}\n',
                                         str(self.tmp / "missing worker"))
        output = self.tmp / "worker"
        output.mkdir()
        (output / codex_lifecycle.LAST_MESSAGE).write_text("usable response\n")
        self.assertEqual(self.adapter.worker_response(b'{"type":"turn.completed"}\n', str(output)),
                         "usable response\n")
        (output / codex_lifecycle.LAST_MESSAGE).write_text("")
        with self.assertRaisesRegex(AdapterError, "empty"):
            self.adapter.worker_response(b'{"message":"not a response"}\n', str(output))


class CodexObserveTests(unittest.TestCase):
    def setUp(self):
        self.adapter = codex_lifecycle.CodexAdapter()

    def events(self, *objects):
        return b"".join(json.dumps(item).encode() + b"\n" for item in objects)

    def test_reads_the_session_identity_from_the_thread_started_event(self):
        observation = self.adapter.observe(self.events(
            {"type": "thread.started", "thread_id": "0199f0e2-thread"},
            {"type": "turn.completed"}), 0)
        self.assertEqual(observation.session_id, "0199f0e2-thread")
        self.assertEqual(observation.errors, ())

    def test_reports_an_exposed_model_without_fabricating_one(self):
        exposed = self.adapter.observe(self.events(
            {"type": "thread.started", "thread_id": "t", "model": "gpt-5.6-sol"}), 0)
        self.assertEqual(exposed.reported_model, "gpt-5.6-sol")
        silent = self.adapter.observe(self.events({"type": "thread.started", "thread_id": "t"}), 0)
        self.assertIsNone(silent.reported_model)

    def test_reports_exposed_effort_without_inferring_missing_telemetry(self):
        exposed = self.adapter.observe(self.events(
            {"type": "thread.started", "thread_id": "t", "effort": "xhigh"}), 0)
        self.assertEqual(exposed.reported_effort, "xhigh")
        silent = self.adapter.observe(self.events({"type": "thread.started", "thread_id": "t"}), 0)
        self.assertIsNone(silent.reported_effort)

    def test_records_missing_runtime_telemetry_as_an_explicit_absence(self):
        empty = self.adapter.observe(b"", None)
        self.assertIsNone(empty.session_id)
        self.assertIsNone(empty.reported_model)
        self.assertTrue(any("no harness event" in error for error in empty.errors))
        quiet = self.adapter.observe(self.events({"type": "turn.completed"}), 0)
        self.assertIsNone(quiet.session_id)
        self.assertTrue(any("session" in error for error in quiet.errors))

    def test_records_event_parsing_errors_without_raising(self):
        observation = self.adapter.observe(
            b'not json\n{"type": "thread.started", "thread_id": "t"}\n{"broken": \n', 0)
        self.assertEqual(observation.session_id, "t")
        self.assertTrue(any("line 1" in error for error in observation.errors))
        self.assertTrue(any("line 3" in error for error in observation.errors))

    def test_bounds_the_number_of_reported_parse_errors(self):
        observation = self.adapter.observe(b"garbage\n" * 200, 0)
        self.assertLessEqual(len(observation.errors), 8)
        self.assertTrue(any("200" in error for error in observation.errors))

    def test_reports_harness_error_events_and_a_nonzero_exit(self):
        observation = self.adapter.observe(self.events(
            {"type": "thread.started", "thread_id": "t"},
            {"type": "error", "message": "model gpt-5.6-sol is not available"}), 1)
        self.assertTrue(any("not available" in error for error in observation.errors))
        self.assertTrue(any("status 1" in error for error in observation.errors))

    def test_tolerates_undecodable_and_truncated_capture(self):
        observation = self.adapter.observe(b'\xff\xfe\n{"type": "thread.started", "thread_id": "t"', 0)
        self.assertIsInstance(observation, supervisor.HarnessObservation)
        self.assertTrue(observation.errors)

    def test_observe_file_and_normalize_worker_file_stream_the_retained_log(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            events = root / "stdout.log"
            events.write_bytes(self.events({"type": "thread.started", "thread_id": "t",
                                            "model": "gpt-5.6-sol"}))
            (root / codex_lifecycle.LAST_MESSAGE).write_text("worker response\n")
            observation = self.adapter.observe_file(str(events), 0)
            normalized, response = self.adapter.normalize_worker_file(str(events), 0, str(root))
            self.assertEqual((observation.session_id, normalized.reported_model, response),
                             ("t", "gpt-5.6-sol", "worker response\n"))


# Claude --------------------------------------------------------------------

class ClaudeCase(AdapterCase):
    backend = "claude"

    def execution(self, **changes):
        doc = {"backend": "claude", "model": "fixture-claude-model", "effort": "high",
               "permissions": {"permission_mode": "acceptEdits"}}
        doc.update(changes)
        return doc


class ClaudePreflightTests(ClaudeCase):
    def adapter(self, **changes):
        return claude_lifecycle.ClaudeAdapter(executable=str(self.binary), **changes)

    def test_worker_preflight_is_the_same_backend_check(self):
        self.assertIs(claude_lifecycle.ClaudeAdapter.preflight_worker,
                      claude_lifecycle.ClaudeAdapter.preflight)

    def test_accepts_supplied_permission_settings_and_reports_capabilities(self):
        capabilities = self.adapter().preflight(self.execution())
        self.assertEqual(capabilities.backend, "claude")
        self.assertFalse(capabilities.native_worker_termination)
        self.assertTrue(capabilities.worker_observations)

    def test_accepts_each_fixture_qualified_mission_effort(self):
        for effort in ("low", "medium", "high", "xhigh"):
            with self.subTest(effort=effort):
                self.assertEqual(self.adapter().preflight(self.execution(effort=effort)).backend,
                                 "claude")

    def test_rejects_unknown_model_before_it_checks_for_an_executable(self):
        with mock.patch.object(claude_lifecycle.shutil, "which", side_effect=AssertionError(
                "preflight must not reach executable lookup")):
            with self.assertRaisesRegex(AdapterError,
                                        r"fixture-unknown.*high.*model-specific evidence"):
                self.adapter().preflight(self.execution(model="fixture-unknown"))

    def test_rejects_unqualified_effort_for_a_known_fixture_model(self):
        with mock.patch.object(claude_lifecycle, "MODEL_EFFORTS",
                               {"fixture-claude-model": ("high",)}):
            with self.assertRaisesRegex(AdapterError,
                                        r"fixture-claude-model.*low.*qualified efforts: high"):
                self.adapter().preflight(self.execution(effort="low"))

    def test_rejects_non_mission_effort_vocabulary(self):
        for effort in ("max", "ultra", "extreme"):
            with self.subTest(effort=effort), self.assertRaisesRegex(
                    AdapterError, r"must be exactly one of low, medium, high, xhigh"):
                self.adapter().preflight(self.execution(effort=effort))

    def test_rejects_a_missing_executable_without_substituting_a_backend(self):
        adapter = claude_lifecycle.ClaudeAdapter(executable=str(self.tmp / "not installed"))
        with self.assertRaisesRegex(AdapterError, "not installed|cannot be found|not found"):
            adapter.preflight(self.execution())

    def test_rejects_another_backend(self):
        with self.assertRaisesRegex(AdapterError, "codex"):
            self.adapter().preflight(self.execution(backend="codex"))

    def test_rejects_runner_controlled_flag_conflicts(self):
        for key in ("model", "effort", "session_id", "print", "output_format", "verbose",
                    "resume", "fork_session", "input_format"):
            with self.subTest(key=key), self.assertRaisesRegex(AdapterError, "runner"):
                self.adapter().preflight(self.execution(permissions={key: "anything"}))

    def test_rejects_a_fallback_model(self):
        with self.assertRaisesRegex(AdapterError, "fallback"):
            self.adapter().preflight(self.execution(permissions={"fallback_model": "other"}))

    def test_rejects_a_blanket_permission_bypass_flag(self):
        for key in ("dangerously_skip_permissions", "allow_dangerously_skip_permissions"):
            with self.subTest(key=key), self.assertRaisesRegex(AdapterError, "explicit"):
                self.adapter().preflight(self.execution(permissions={key: True}))

    def test_accepts_an_explicitly_supplied_bypass_permission_mode(self):
        self.adapter().preflight(self.execution(permissions={"permission_mode": "bypassPermissions"}))

    def test_rejects_unsupported_settings_naming_the_supported_ones(self):
        with self.assertRaisesRegex(AdapterError, "turbo") as caught:
            self.adapter().preflight(self.execution(permissions={"turbo": True}))
        self.assertIn("permission_mode", str(caught.exception))

    def test_rejects_values_outside_the_documented_choices(self):
        cases = ({"permission_mode": "whateverEdits"}, {"permission_prompts": "everyone"},
                 {"setting_sources": "elsewhere"}, {"permission_mode": True},
                 {"restricted": "yes"}, {"allowed_tools": True})
        for permissions in cases:
            with self.subTest(permissions=permissions), self.assertRaises(AdapterError):
                self.adapter().preflight(self.execution(permissions=permissions))

    def test_rejects_required_plugin_skills_on_both_paths(self):
        execution = self.execution(plugin_skills=[{"plugin": "superpowers@market",
                                                   "skill": "brainstorming"}])
        with self.assertRaisesRegex(AdapterError, "plugin_skills"):
            self.adapter().preflight(execution)
        with self.assertRaisesRegex(AdapterError, "plugin_skills"):
            claude_lifecycle.ClaudeAdapter().prepare(self.invocation(execution))

    def test_rejects_an_effort_outside_the_mission_levels(self):
        with self.assertRaisesRegex(AdapterError, "effort"):
            self.adapter().preflight(self.execution(effort="extreme"))
        for effort in ("low", "medium", "high", "xhigh"):
            with self.subTest(effort=effort):
                self.adapter().preflight(self.execution(effort=effort))


class ClaudePrepareTests(ClaudeCase):
    def setUp(self):
        super().setUp()
        self.adapter = claude_lifecycle.ClaudeAdapter()

    def spec(self, execution=None, **changes):
        invocation = self.invocation(execution or self.execution(), **changes)
        spec = supervisor.check_spec(self.adapter.prepare(invocation))
        return invocation, spec

    def test_exact_large_context_pair_reaches_fresh_argv_and_observation(self):
        self.capabilities.stop()  # Exercise the real qualified table, not fixture capabilities.
        execution = self.execution(model="claude-opus-5[1m]", effort="high")
        adapter = claude_lifecycle.ClaudeAdapter(executable=str(self.binary))
        self.assertEqual(adapter.preflight(execution).backend, "claude")
        first = adapter.prepare(self.invocation(execution))
        second = adapter.prepare(self.invocation(execution))
        self.assertEqual(value_after(first.argv, "--model"), "claude-opus-5[1m]")
        self.assertEqual(value_after(first.argv, "--effort"), "high")
        self.assertEqual(value_after(first.argv, "--permission-mode"), "acceptEdits")
        self.assertNotEqual(value_after(first.argv, "--session-id"), value_after(second.argv, "--session-id"))
        for forbidden in ("--resume", "--continue", "--fallback-model"):
            self.assertNotIn(forbidden, first.argv)
        for effort in ("low", "medium", "xhigh"):
            with self.assertRaises(AdapterError): adapter.preflight(dict(execution, effort=effort))
        observation = adapter.observe("\n".join(json.dumps(event) for event in [
            {"type": "system", "subtype": "init", "session_id": "large", "model": "claude-opus-5[1m]"},
            {"type": "result", "modelUsage": {"claude-opus-5": {"contextWindow": 1000000}}}]).encode(), 0)
        self.assertEqual(observation.reported_model, "claude-opus-5[1m]")
        self.assertIsNone(observation.reported_effort)

    def test_launches_fresh_print_mode_with_stream_json_and_verbose(self):
        _, spec = self.spec()
        self.assertEqual(spec.argv[0], "claude")
        self.assertIn("--print", spec.argv)
        self.assertEqual(value_after(spec.argv, "--output-format"), "stream-json")
        self.assertIn("--verbose", spec.argv)

    def test_never_resumes_or_continues_an_outer_conversation(self):
        _, spec = self.spec()
        for forbidden in ("--resume", "-r", "--continue", "--fork-session", "--from-pr",
                          "--teleport", "--bg", "--background"):
            self.assertNotIn(forbidden, spec.argv)

    def test_uses_a_fresh_explicit_session_identity_for_every_invocation(self):
        first = value_after(self.spec()[1].argv, "--session-id")
        second = value_after(self.spec()[1].argv, "--session-id")
        self.assertNotEqual(first, second)
        for session in (first, second):
            self.assertEqual(str(uuid.UUID(session)), session)

    def test_preserves_the_exact_model_effort_and_permission_settings(self):
        _, spec = self.spec()
        self.assertEqual(value_after(spec.argv, "--model"), "fixture-claude-model")
        self.assertEqual(value_after(spec.argv, "--effort"), "high")
        self.assertEqual(value_after(spec.argv, "--permission-mode"), "acceptEdits")
        self.assertNotIn("--dangerously-skip-permissions", spec.argv)
        self.assertNotIn("--fallback-model", spec.argv)

    def test_passes_optional_permission_settings_only_when_supplied(self):
        extra = self.ws / "other space"
        extra.mkdir()
        _, spec = self.spec(self.execution(permissions={
            "permission_mode": "plan", "permission_prompts": "none", "restricted": True,
            "strict_mcp_config": True, "setting_sources": "project,local",
            "allowed_tools": ["Read", "Bash(git *)"], "disallowed_tools": ["WebFetch"],
            "add_dir": [str(extra)]}))
        self.assertIn("--restricted", spec.argv)
        self.assertIn("--strict-mcp-config", spec.argv)
        self.assertEqual(value_after(spec.argv, "--permission-prompts"), "none")
        self.assertEqual(value_after(spec.argv, "--setting-sources"), "project,local")
        self.assertEqual(values_after(spec.argv, "--allowed-tools"), ["Read", "Bash(git *)"])
        self.assertEqual(values_after(spec.argv, "--disallowed-tools"), ["WebFetch"])
        self.assertEqual(values_after(spec.argv, "--add-dir"), [str(extra)])

    def test_keeps_paths_with_spaces_as_single_arguments(self):
        extra = self.ws / "other space"
        extra.mkdir()
        _, spec = self.spec(self.execution(permissions={"permission_mode": "plan",
                                                        "add_dir": [str(extra)]}))
        self.assertIn(" ", str(extra))
        self.assertEqual(spec.cwd, str(self.ws))
        self.assertEqual(values_after(spec.argv, "--add-dir"), [str(extra)])

    def test_the_prompt_carries_the_entry_text_and_the_prepared_invocation_path(self):
        invocation, spec = self.spec()
        prompt = spec.stdin_bytes.decode("utf-8")
        self.assertIn(ENTRY_TEXT, prompt)
        self.assertIn(str(Path(invocation.invocation_dir) / protocol.INVOCATION_FILE), prompt)

    def test_uses_only_options_the_print_surface_accepts(self):
        """Every option is one `claude --help` documents (claude 2.1.273)."""
        extra = self.ws / "other space"
        extra.mkdir()
        _, spec = self.spec(self.execution(permissions={
            "permission_mode": "plan", "permission_prompts": "none", "restricted": True,
            "strict_mcp_config": True, "setting_sources": "project,local",
            "allowed_tools": ["Read"], "disallowed_tools": ["WebFetch"], "tools": ["Read"],
            "add_dir": [str(extra)]}))
        accepted = {"--print", "--model", "--effort", "--session-id", "--output-format",
                    "--verbose", "--permission-mode", "--permission-prompts", "--setting-sources",
                    "--restricted", "--strict-mcp-config", "--allowed-tools", "--disallowed-tools",
                    "--tools", "--add-dir"}
        used = {argument for argument in spec.argv if argument.startswith("-")}
        self.assertEqual(used - accepted, set())

    def test_inherits_the_environment_needed_for_authentication(self):
        _, spec = self.spec()
        self.assertEqual(spec.env.get("PATH"), os.environ.get("PATH"))

    def test_worker_keeps_route_settings_skills_and_excludes_coordinator_instructions(self):
        context = self.ws / "docs/entry notes.md"
        skill = self.ws / "docs/SKILL.md"
        skill.write_text("---\nname: fixture\n---\n")
        spec = supervisor.check_spec(self.adapter.prepare_worker(
            self.execution(), str(self.ws), ENTRY_TEXT, [str(context)], [str(skill)],
            str(self.tmp / "worker")))
        self.assertEqual(value_after(spec.argv, "--model"), "fixture-claude-model")
        self.assertEqual(value_after(spec.argv, "--effort"), "high")
        self.assertEqual(value_after(spec.argv, "--permission-mode"), "acceptEdits")
        prompt = spec.stdin_bytes.decode()
        self.assertIn(ENTRY_TEXT, prompt)
        self.assertIn(str(context), prompt)
        self.assertIn(str(skill), prompt)
        self.assertIn("delegated worker", prompt)
        self.assertIn("dispatch further workers", prompt)
        self.assertNotIn("Prepared invocation", prompt)

    def test_worker_rejects_unsupported_settings_before_launch(self):
        with self.assertRaisesRegex(AdapterError, "turbo"):
            self.adapter.prepare_worker(
                self.execution(permissions={"turbo": True}), str(self.ws), ENTRY_TEXT, [], [],
                str(self.tmp / "worker"))

    def test_worker_response_is_the_terminal_stream_result(self):
        events = (b'{"type":"system","subtype":"init","session_id":"s"}\n'
                  b'{"type":"result","subtype":"success","result":"usable response"}\n')
        self.assertEqual(self.adapter.worker_response(events, str(self.tmp)), "usable response")
        with self.assertRaisesRegex(AdapterError, "terminal result"):
            self.adapter.worker_response(b'{"type":"assistant","message":"not final"}\n',
                                         str(self.tmp))


class ClaudeObserveTests(unittest.TestCase):
    def setUp(self):
        self.adapter = claude_lifecycle.ClaudeAdapter()

    def events(self, *objects):
        return b"".join(json.dumps(item).encode() + b"\n" for item in objects)

    def test_reads_session_identity_and_exposed_model_from_the_init_event(self):
        observation = self.adapter.observe(self.events(
            {"type": "system", "subtype": "init", "session_id": "3f2b", "model": "claude-opus-5"},
            {"type": "result", "subtype": "success", "is_error": False}), 0)
        self.assertEqual(observation.session_id, "3f2b")
        self.assertEqual(observation.reported_model, "claude-opus-5")
        self.assertEqual(observation.errors, ())

    def test_reports_no_model_when_the_harness_exposes_none(self):
        observation = self.adapter.observe(self.events(
            {"type": "system", "subtype": "init", "session_id": "3f2b"}), 0)
        self.assertIsNone(observation.reported_model)

    def test_reports_exposed_effort_without_inferring_missing_telemetry(self):
        exposed = self.adapter.observe(self.events(
            {"type": "system", "subtype": "init", "session_id": "3f2b", "effort": "xhigh"}), 0)
        self.assertEqual(exposed.reported_effort, "xhigh")
        silent = self.adapter.observe(self.events(
            {"type": "system", "subtype": "init", "session_id": "3f2b"}), 0)
        self.assertIsNone(silent.reported_effort)

    def test_records_missing_runtime_telemetry_as_an_explicit_absence(self):
        empty = self.adapter.observe(b"", None)
        self.assertIsNone(empty.session_id)
        self.assertTrue(any("no harness event" in error for error in empty.errors))
        quiet = self.adapter.observe(self.events({"type": "assistant"}), 0)
        self.assertIsNone(quiet.session_id)
        self.assertTrue(any("session" in error for error in quiet.errors))

    def test_records_event_parsing_errors_without_raising(self):
        observation = self.adapter.observe(
            b'not json\n{"type": "system", "subtype": "init", "session_id": "s"}\n', 0)
        self.assertEqual(observation.session_id, "s")
        self.assertTrue(any("line 1" in error for error in observation.errors))

    def test_reports_permission_denials_as_a_visible_observation(self):
        observation = self.adapter.observe(self.events(
            {"type": "system", "subtype": "init", "session_id": "s"},
            {"type": "result", "subtype": "success", "is_error": False,
             "permission_denials": [{"tool_name": "Bash", "tool_input": {}}]}), 0)
        self.assertTrue(any("denied" in error and "Bash" in error
                            for error in observation.errors))

    def test_reports_an_error_result_and_a_nonzero_exit(self):
        observation = self.adapter.observe(self.events(
            {"type": "system", "subtype": "init", "session_id": "s"},
            {"type": "result", "subtype": "error_during_execution", "is_error": True,
             "result": "Invalid model name"}), 1)
        self.assertTrue(any("Invalid model name" in error for error in observation.errors))
        self.assertTrue(any("status 1" in error for error in observation.errors))

    def test_observe_file_and_normalize_worker_file_stream_the_retained_log(self):
        with tempfile.TemporaryDirectory() as temporary:
            events = Path(temporary) / "stdout.log"
            events.write_bytes(self.events(
                {"type": "system", "subtype": "init", "session_id": "s",
                 "model": "claude-opus-5"},
                {"type": "result", "subtype": "success", "result": "worker response"}))
            observation = self.adapter.observe_file(str(events), 0)
            normalized, response = self.adapter.normalize_worker_file(str(events), 0, temporary)
            self.assertEqual((observation.session_id, normalized.reported_model, response),
                             ("s", "claude-opus-5", "worker response"))


# The fixed mapping ---------------------------------------------------------

class AdapterMappingTests(unittest.TestCase):
    def test_the_fixed_mapping_covers_every_protocol_backend(self):
        self.assertEqual(sorted(cli.ADAPTERS), sorted(protocol.BACKENDS))

    def test_each_adapter_answers_for_its_own_backend(self):
        for backend, adapter in cli.ADAPTERS.items():
            with self.subTest(backend=backend):
                self.assertEqual(adapter.backend, backend)
                for name in ("preflight", "prepare", "observe", "observe_file",
                             "normalize_worker_file", "prepare_worker", "worker_response"):
                    self.assertTrue(callable(getattr(adapter, name)))

    def test_no_adapter_imports_the_method_or_the_runner_recovery_rules(self):
        # Static imports only: importlib/__import__ loads, including the Codex
        # adapter's by-path resolver load, are outside this guard's coverage.
        def imported_components(source):
            components = set()
            for node in ast.walk(ast.parse(source)):
                if isinstance(node, (ast.Import, ast.ImportFrom)):
                    paths = [alias.name for alias in node.names]
                    if isinstance(node, ast.ImportFrom) and node.module:
                        paths.append(node.module)
                    for path in paths:
                        components.update(path.split("."))
            return components

        forbidden = {"recovery", "methodologies", "superpowers", "runtime_bridge"}
        # Exercise the guard itself, including imported names and multiline forms.
        for name in sorted(forbidden):
            for source in (
                f"import runtime.{name} as allowed",
                f"from runtime.{name}.helpers import allowed",
                f"from runtime import {name}",
                f"from runtime import (\n    protocol,\n    {name} as allowed,\n)",
                f"from . import {name}",
                f"import os, runtime.{name}",
            ):
                with self.subTest(source=source):
                    self.assertEqual(forbidden & imported_components(source), {name})
        self.assertFalse(forbidden & imported_components(
            "from runtime import protocol as recovery\n"
            "# import runtime.recovery\n"
            "example = 'from runtime import recovery'\n"
            "import recovery_helpers\n"))

        for module in (codex_lifecycle, claude_lifecycle):
            with self.subTest(module=module.__name__):
                self.assertFalse(forbidden & imported_components(
                    Path(module.__file__).read_text()))


if __name__ == "__main__":
    unittest.main()
