"""Claude Code lifecycle adapter for weforge-run.

The runner owns process supervision, ownership and the four
dispositions. This adapter only describes how one fresh Claude coordinator is
launched and what its stream-JSON output exposes:

- `preflight(execution)` proves the CLI is installed and that every supplied
  model, effort and permission setting is one this adapter passes through
  unchanged. A runner-controlled flag, a blanket bypass or an unsupported
  setting is refused here with an explicit reason, before anything is launched.
- `prepare(invocation)` builds a coordinating `claude --print`;
  `prepare_worker(...)` shares its launch flags but carries no coordinator
  ownership instructions.
- `observe(events, returncode)` reads the captured stream-JSON output for the
  session identity, the exposed model and harness errors; `worker_response(...)`
  extracts only the terminal result response.

Every coordinator is a fresh print-mode session with its own session ID: this
adapter never resumes, continues or forks a conversation. It makes no method or
development judgment, and it never broadens permissions, substitutes a model or
invents telemetry. An authentication, permission, model-availability or
CLI-capability failure is reported as it happened.

Python 3.11+ standard library only. This module imports the runner's adapter
interface and nothing from the method.
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import uuid
from typing import Mapping

from runtime.protocol import INVOCATION_FILE, PreparedInvocation
from runtime.supervisor import AdapterError, Capabilities, HarnessObservation, LaunchSpec

# Documented choices (claude 2.1.274); local help is the initial reference only,
# and every value is passed through exactly as supplied.
MISSION_EFFORTS = ("low", "medium", "high", "xhigh")
# Model-specific evidence is deliberately narrower than `claude --help`: the
# retained bounded probe in this package's README observed claude-opus-5 with
# high on 2026-09-16 (Claude Code 2.1.273).  `claude --help` inspected on
# 2026-09-17 (Claude Code 2.1.274) lists spellings, not per-model support.
# WM-18 adds the literal [1m]/high pair from the retained 2026-09-21 probe
# (Claude Code 2.1.278); see README for telemetry and qualification limits.
MODEL_EFFORTS = {"claude-opus-5": ("high",), "claude-opus-5[1m]": ("high",)}
PERMISSION_MODES = ("acceptEdits", "auto", "bypassPermissions", "manual", "dontAsk", "plan")
PERMISSION_PROMPTS = ("host", "none")
SETTING_SOURCES = ("user", "project", "local")

SCALAR = {"permission_mode": ("--permission-mode", PERMISSION_MODES),
          "permission_prompts": ("--permission-prompts", PERMISSION_PROMPTS)}
SOURCES = "setting_sources"
FLAGS = {"restricted": "--restricted", "strict_mcp_config": "--strict-mcp-config"}
LISTS = {"add_dir": "--add-dir", "allowed_tools": "--allowed-tools",
         "disallowed_tools": "--disallowed-tools", "tools": "--tools"}
SUPPORTED = tuple(sorted((*SCALAR, SOURCES, *FLAGS, *LISTS)))

RUNNER_CONTROLLED = {
    "model": "--model carries execution.model",
    "effort": "--effort carries execution.effort",
    "session_id": "--session-id is a fresh identity the adapter issues per invocation",
    "print": "--print is required for a non-interactive coordinator",
    "output_format": "--output-format stream-json is required for the event stream",
    "verbose": "--verbose is required alongside stream-json",
    "input_format": "the prompt is supplied as text on stdin",
    "json_schema": "a structured output schema cannot replace the runner's result association",
    "resume": "every outer coordinator is a fresh session, never a resumed conversation",
    "continue": "every outer coordinator is a fresh session, never a continued conversation",
    "fork_session": "every outer coordinator is a fresh session, never a forked conversation",
    "from_pr": "every outer coordinator is a fresh session, never a resumed conversation",
    "teleport": "every outer coordinator is a fresh local session",
    "cloud": "the coordinator runs locally under the runner's supervision",
    "background": "the runner supervises the coordinator in its own recorded process group",
    "bg": "the runner supervises the coordinator in its own recorded process group",
    "worktree": "the workspace is the request's checkout",
}
REFUSED = {
    "fallback_model": "an unavailable model is a visible failure, never silently replaced by "
                      "another model",
    "dangerously_skip_permissions":
        "a blanket bypass is never configured by this adapter; supply the explicit permission "
        "mode and tool settings you intend",
    "allow_dangerously_skip_permissions":
        "a blanket bypass is never configured by this adapter; supply the explicit permission "
        "mode and tool settings you intend",
}

MAX_REPORTED = 5

# What the runner can observe about workers this backend can start. A managed
# worker launched through `weforge-run worker launch` is an ordinary local
# process in its own recorded group: its status and termination are observed by
# the runner. Everything else this CLI can start is not (see README.md).
WORKER_OBSERVATIONS = ("runner-managed local process group",)

RUNTIME_BLOCK = """\
weforge-run prepared this fresh stage agent for one supplied practice.

Prepared invocation: {path}

Read that file before acting. It carries the run and invocation identities, the
assignment, context, immutable authority, retained route evidence, the owning record, the
absolute result path and the control socket the result is submitted on. This is
a fresh session: never resume, continue or fork an earlier conversation.

Execute only the supplied assignment and stop at its return_condition. The run's
immutable authority describes the overall permitted endpoint; it does not assign
later practices to this stage. Do not proceed from implementation to integration,
or from integration to shipping, unless this supplied stage explicitly includes
that work. Return control to the invoking coordinator when the stage is complete:
submit `continue` if the overall endpoint remains unfinished. Only use `fulfilled`
when the run endpoint itself is verified within the supplied stage. Never select
or launch the next stage yourself.

Use the method skill's `runtime_bridge.py checkpoint` command with this prepared
invocation and the current record SHA-256: write `prepared` before assignment
effects, `in-progress` whenever progress becomes consequential, and `returned`
before result submission. Before the first checkpoint, read the installed
`weforge-superpowers/references/runtime.md` and run the installed
`weforge-superpowers/references/runtime_bridge.py checkpoint --help`; do not
guess its note format. `--notes` is inline JSON with exactly `observation`,
`execution`, `decisions`, `evidence`, and `continuation`, each an array of
single-line strings. Read each generated checkpoint back. After the returned
checkpoint is read back, its owning-record change is stage-owned work: make and
verify the necessary scoped commits with `git status` before submission, even
when code was committed earlier. Then use
`runtime_bridge.py submit`."""


def _check_permissions(permissions: Mapping) -> None:
    for key, value in permissions.items():
        if key in RUNNER_CONTROLLED:
            raise AdapterError(f"permission setting {key!r} conflicts with a flag the runner "
                               f"controls: {RUNNER_CONTROLLED[key]}")
        if key in REFUSED:
            raise AdapterError(f"permission setting {key!r} is not configured by this adapter: "
                               f"{REFUSED[key]}")
        if key in SCALAR:
            flag, choices = SCALAR[key]
            if not isinstance(value, str) or value not in choices:
                raise AdapterError(f"permission setting {key!r} ({flag}) must be exactly one of "
                                   f"{', '.join(choices)}; {value!r} is not a documented value")
        elif key == SOURCES:
            if not isinstance(value, str) or not all(
                    item in SETTING_SOURCES for item in value.split(",")):
                raise AdapterError(f"permission setting {key!r} (--setting-sources) must be a "
                                   f"comma-separated list of {', '.join(SETTING_SOURCES)}; "
                                   f"{value!r} is not")
        elif key in FLAGS:
            if not isinstance(value, bool):
                raise AdapterError(f"permission setting {key!r} ({FLAGS[key]}) must be true or "
                                   f"false; {value!r} is not")
        elif key in LISTS:
            values = [value] if isinstance(value, str) else value
            if (not isinstance(values, list) or not values
                    or not all(isinstance(item, str) and item for item in values)):
                raise AdapterError(f"permission setting {key!r} ({LISTS[key]}) must be text or a "
                                   "nonempty list of text")
            if key == "add_dir":
                for item in values:
                    if not os.path.isabs(item):
                        raise AdapterError(f"permission setting {key!r} must name absolute "
                                           f"directories; {item!r} is relative")
        else:
            raise AdapterError(f"permission setting {key!r} is not supported by the Claude "
                               f"adapter; supported settings are {', '.join(SUPPORTED)}")


def _permission_arguments(permissions: Mapping) -> list:
    argv = []
    for key in sorted(SCALAR):
        if key in permissions:
            argv += [SCALAR[key][0], permissions[key]]
    if SOURCES in permissions:
        argv += ["--setting-sources", permissions[SOURCES]]
    for key in sorted(FLAGS):
        if permissions.get(key):
            argv.append(FLAGS[key])
    # Variadic options last: each consumes values until the next option.
    for key in sorted(LISTS):
        if key in permissions:
            value = permissions[key]
            argv.append(LISTS[key])
            argv += [value] if isinstance(value, str) else list(value)
    return argv


def _check_effort_support(execution: Mapping) -> None:
    """Refuse unqualified mission effort before executable lookup or launch."""
    effort = execution.get("effort")
    if effort not in MISSION_EFFORTS:
        raise AdapterError(f"execution.effort {effort!r} must be exactly one of "
                           f"{', '.join(MISSION_EFFORTS)} for a new mission; it is never "
                           "substituted or approximated")
    model = execution.get("model")
    supported = MODEL_EFFORTS.get(model)
    if supported is None:
        raise AdapterError(f"execution.model {model!r} with requested effort {effort!r} has no "
                           "qualified model-specific evidence in this Claude adapter; qualify "
                           "that exact model/effort pair and update its adapter-local table "
                           "before launch. No model or effort is substituted")
    if effort not in supported:
        raise AdapterError(f"execution.model {model!r} does not have qualified support for "
                           f"requested effort {effort!r}; qualified efforts: {', '.join(supported)}. "
                           "Qualify this exact model/effort pair before launch; it is never "
                           "substituted or approximated")


def _message(event: Mapping) -> str:
    for field in ("result", "message", "error", "reason"):
        value = event.get(field)
        if isinstance(value, str) and value:
            return value
        if isinstance(value, Mapping):
            nested = value.get("message") or value.get("text")
            if isinstance(nested, str) and nested:
                return nested
    return json.dumps(event, sort_keys=True)[:200]


class ClaudeAdapter:
    """Launch and observation of fresh `claude --print` coordinators and workers."""

    backend = "claude"

    def __init__(self, executable: str = "claude"):
        self.executable = executable

    # Preflight ---------------------------------------------------------------

    def _validate(self, execution: Mapping) -> None:
        if execution.get("backend") != self.backend:
            raise AdapterError(f"the Claude adapter cannot execute backend "
                               f"{execution.get('backend')!r}; a backend is never substituted")
        _check_effort_support(execution)
        if execution.get("plugin_skills"):
            # Refused on both paths, so a supplied setting is never silently dropped.
            raise AdapterError("execution.plugin_skills is not supported by the Claude adapter; "
                               "installed plugin skills load natively in a Claude session")
        _check_permissions(execution.get("permissions") or {})

    def preflight(self, execution: Mapping) -> Capabilities:
        self._validate(execution)
        if shutil.which(self.executable) is None:
            raise AdapterError(f"the Claude CLI {self.executable!r} is not installed or not "
                               "executable here; an unavailable backend is a visible failure, "
                               "never replaced by another backend")
        return Capabilities(backend=self.backend, worker_observations=WORKER_OBSERVATIONS,
                            native_worker_termination=False)

    preflight_worker = preflight

    # Launch ------------------------------------------------------------------

    def _argv(self, execution: Mapping) -> list:
        argv = [self.executable, "--print", "--model", execution["model"],
                "--effort", execution["effort"], "--session-id", str(uuid.uuid4()),
                "--output-format", "stream-json", "--verbose"]
        argv += _permission_arguments(execution["permissions"])
        return argv

    def prepare(self, invocation: PreparedInvocation) -> LaunchSpec:
        data = invocation.data()
        execution = data["execution"]
        self._validate(execution)
        argv = self._argv(execution)
        sections = [RUNTIME_BLOCK.format(path=Path(invocation.invocation_dir) / INVOCATION_FILE),
                    data["entry"]["text"]]  # the supplied entry text, unchanged
        return LaunchSpec(argv=tuple(argv), stdin_bytes=("\n\n".join(sections) + "\n").encode(),
                          cwd=invocation.workspace,
                          env=dict(os.environ, WEFORGE_INVOCATION=str(Path(invocation.invocation_dir) /
                                                                       INVOCATION_FILE),
                                   WEFORGE_ROLE="stage"))

    def prepare_worker(self, execution: Mapping, workspace: str, brief: str,
                       context_files, required_skills, output_dir: str) -> LaunchSpec:
        """Build a fresh delegated worker without coordinator runtime instructions."""
        self._validate(execution)
        argv = self._argv(execution)
        sections = [
            "You are a delegated worker. Complete the supplied task within its authority and "
            "report your response to the caller. You work under the caller's ownership: do not "
            "start, resume or stop weforge-run runs, dispatch further workers or submit runtime "
            "checkpoints or results.",
        ]
        sections += [f"Read this context file before acting: {path}" for path in context_files]
        sections += [("Before acting, read the following required skill completely from its "
                      f"absolute SKILL.md path and follow it: {path}")
                     for path in required_skills]
        sections += ["Supplied task (preserved unchanged):", brief]
        env = dict(os.environ)
        env.pop("WEFORGE_INVOCATION", None)
        # Preserve worker-only authority even without a managed invocation.
        env["WEFORGE_ROLE"] = "worker"
        return LaunchSpec(argv=tuple(argv), stdin_bytes=("\n\n".join(sections) + "\n").encode(),
                          cwd=workspace, env=env)

    def worker_response(self, events: bytes, output_dir: str) -> str:
        """Return the terminal stream-JSON result, never a session identifier or log."""
        return self._worker_response_lines(events.split(b"\n"))

    def _worker_response_lines(self, lines) -> str:
        response = None
        for raw in lines:
            if not raw.strip():
                continue
            try:
                event = json.loads(raw.decode("utf-8"))
            except (UnicodeDecodeError, ValueError):
                continue  # observe() reports malformed event lines
            if isinstance(event, dict) and event.get("type") == "result":
                value = event.get("result")
                if isinstance(value, str) and value.strip():
                    response = value
        if response is None:
            raise AdapterError("Claude stream-JSON has no nonempty terminal result response")
        return response

    def observe_file(self, path: str, returncode: int | None) -> HarnessObservation:
        """Observe stream JSON a line at a time from a retained worker log."""
        try:
            with open(path, "rb") as handle:
                return self._observe_lines(handle, returncode)
        except OSError as exc:
            raise AdapterError(f"Claude event log {path} is unreadable: {exc}") from None

    def normalize_worker_file(self, path: str, returncode: int | None,
                              output_dir: str) -> tuple[HarnessObservation, str]:
        """Normalize a worker file without materializing its complete event stream."""
        observation = self.observe_file(path, returncode)
        try:
            with open(path, "rb") as handle:
                response = self._worker_response_lines(handle)
        except OSError as exc:
            raise AdapterError(f"Claude event log {path} is unreadable: {exc}") from None
        return observation, response

    # Observation -------------------------------------------------------------

    def observe(self, events: bytes, returncode: int | None) -> HarnessObservation:
        return self._observe_lines(events.split(b"\n"), returncode)

    def _observe_lines(self, lines, returncode: int | None) -> HarnessObservation:
        session_id = reported_model = reported_effort = None
        errors: list = []
        parsed = failures = 0
        for number, raw in enumerate(lines, start=1):
            line = raw.strip()
            if not line:
                continue
            parsed += 1
            try:
                event = json.loads(line.decode("utf-8"))
            except (UnicodeDecodeError, ValueError) as exc:
                failures += 1
                if failures <= MAX_REPORTED:
                    errors.append(f"harness event line {number} is not JSON: {exc}")
                continue
            if not isinstance(event, dict):
                continue
            kind, subtype = event.get("type"), event.get("subtype")
            if kind == "system" and subtype == "init":
                value = event.get("session_id")
                if session_id is None and isinstance(value, str) and value:
                    session_id = value
                model = event.get("model")
                if reported_model is None and isinstance(model, str) and model:
                    reported_model = model
                effort = event.get("effort")
                if reported_effort is None and isinstance(effort, str) and effort:
                    reported_effort = effort
            if kind == "result":
                value = event.get("session_id")
                if session_id is None and isinstance(value, str) and value:
                    session_id = value
                if event.get("is_error") or (isinstance(subtype, str)
                                             and subtype.startswith("error")):
                    errors.append(f"harness result {subtype}: {_message(event)}")
                denials = event.get("permission_denials")
                if isinstance(denials, list) and denials:
                    # A denied permission is recorded as it happened; access is never widened.
                    names = ", ".join(sorted({
                        str(denial.get("tool_name", denial)) if isinstance(denial, dict)
                        else str(denial) for denial in denials}))
                    errors.append(f"the harness denied {len(denials)} permission request(s): "
                                  f"{names}")
            elif kind == "error":
                errors.append(f"harness error event: {_message(event)}")
        if failures > MAX_REPORTED:
            errors.append(f"{failures} of {parsed} harness event lines could not be parsed")
        if parsed == 0:
            errors.append("no harness events were captured; the Claude stream-JSON output is "
                          "absent, so no session identity or model is known")
        elif session_id is None:
            errors.append("no session identity was exposed in the captured harness events")
        if returncode not in (0, None):
            errors.append(f"the Claude CLI exited with status {returncode}")
        return HarnessObservation(session_id=session_id, reported_model=reported_model,
                                  reported_effort=reported_effort,
                                  errors=tuple(errors),
                                  supported_worker_observations=WORKER_OBSERVATIONS)


ADAPTER = ClaudeAdapter()
