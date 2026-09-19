"""Codex lifecycle adapter for weforge-run.

The runner owns process supervision, ownership and the four
dispositions. This adapter only describes how one fresh Codex coordinator is
launched and what its event stream exposes:

- `preflight(execution)` proves the CLI is installed and that every supplied
  model, effort and permission setting is one this adapter passes through
  unchanged. A runner-controlled flag, a blanket bypass or an unsupported
  setting is refused here with an explicit reason, before anything is launched.
- `prepare(invocation)` builds a coordinating `codex exec`; `prepare_worker(...)`
  shares its launch flags but carries no coordinator ownership instructions.
- `observe(events, returncode)` reads the captured JSONL event stream for the
  session identity, the exposed model and harness errors; `worker_response(...)`
  reads only Codex's final-message artifact.

Every coordinator is a fresh `codex exec`: this adapter never resumes, forks or
continues a conversation. It makes no method or development judgment, and it
never broadens permissions, substitutes a model or invents telemetry. An
authentication, permission, model-availability or CLI-capability failure is
reported as it happened.

Python 3.11+ standard library only. This module imports the runner's adapter
interface and nothing from the method.
"""
from __future__ import annotations

import importlib.util
import json
import os
from pathlib import Path
import shutil
from typing import Mapping

from runtime.protocol import INVOCATION_FILE, PreparedInvocation
from runtime.supervisor import AdapterError, Capabilities, HarnessObservation, LaunchSpec

HERE = Path(__file__).resolve().parent
RESOLVER = HERE / "skills/codex-worker/resolve_plugin_skill.py"
LAST_MESSAGE = "last-message.md"

# Documented `codex exec` choices (codex-cli 0.154.0). `codex exec` is a narrower
# surface than the interactive `codex`: it has neither --ask-for-approval nor
# --search, so the supplied approval policy travels as a config override, whose
# variants are the ones this CLI itself names. Local help is the initial
# reference only, and every value is passed through exactly as supplied.
SANDBOX_MODES = ("read-only", "workspace-write", "danger-full-access")
APPROVAL_POLICIES = ("untrusted", "on-failure", "on-request", "granular", "never")
MISSION_EFFORTS = ("low", "medium", "high", "xhigh")

# Qualified from /var/lib/orca/.codex/models_cache.json on 2026-09-17 with
# codex-cli 0.154.0.  The cache is evidence for this static table, never a
# launch-time dependency: it is undocumented, user-local and may be stale.
MODEL_EFFORTS = {
    "gpt-6-astra": MISSION_EFFORTS,
    "gpt-reserve": MISSION_EFFORTS,
    "gpt-5.6-sol": MISSION_EFFORTS,
    "gpt-5.6-terra": MISSION_EFFORTS,
    "gpt-5.6-luna": MISSION_EFFORTS,
    "gpt-5.5": MISSION_EFFORTS,
}

SCALAR = {"sandbox": ("--sandbox", SANDBOX_MODES),
          "approval": ("--config approval_policy", APPROVAL_POLICIES)}
FLAGS = {"skip_git_repo_check": "--skip-git-repo-check"}
LISTS = {"add_dir": "--add-dir"}
# Boolean config overrides passed unchanged, each meaningful only under one sandbox mode.
# `network_access` was qualified through the runner's bridge preflight and return under
# `workspace-write` (runtime/checks/qualification.md); Codex ignores it in other modes, so
# supplying it elsewhere is refused rather than silently having no effect.
CONFIG_BOOLEANS = {"network_access": ("sandbox_workspace_write.network_access", "workspace-write")}
SUPPORTED = tuple(sorted((*SCALAR, *FLAGS, *LISTS, *CONFIG_BOOLEANS)))

RUNNER_CONTROLLED = {
    "model": "--model carries execution.model",
    "effort": "--config model_reasoning_effort carries execution.effort",
    "config": "--config carries the supplied effort, approval policy and network access",
    "cd": "--cd is the invocation's workspace",
    "json": "--json is required for the event stream",
    "output_last_message": "--output-last-message is an operational output file",
    "output_schema": "--output-schema cannot replace the runner's result association",
    "profile": "a profile would layer settings the request does not state",
    "oss": "the backend and provider come from the request",
    "local_provider": "the backend and provider come from the request",
    "image": "the prompt is the prepared invocation's entry text",
    "worktree": "the workspace is the request's checkout",
    "ephemeral": "session persistence is the harness's own",
    "resume": "every outer coordinator is a fresh exec, never a resumed conversation",
    "continue": "every outer coordinator is a fresh exec, never a continued conversation",
    "fork": "every outer coordinator is a fresh exec, never a forked conversation",
}
REFUSED = {
    "fallback_model": "an unavailable model is a visible failure, never silently replaced by "
                      "another model",
    "dangerously_bypass_approvals_and_sandbox":
        "a blanket bypass is never configured by this adapter; supply the explicit sandbox and "
        "approval settings you intend",
    "dangerously_bypass_hook_trust":
        "hook trust is never bypassed by this adapter; supply the explicit sandbox and approval "
        "settings you intend",
}

# Event types that carry session or model telemetry, and those that report failure.
SESSION_EVENTS = ("thread.started", "session.created", "session_configured", "turn.started")
ERROR_EVENTS = ("error", "turn.failed", "thread.error", "stream.error")
MAX_REPORTED = 5

# What the runner can observe about workers this backend can start. A managed
# worker launched through `weforge-run worker launch` is an ordinary local
# process in its own recorded group: its status and termination are observed by
# the runner. Everything else this CLI can start is not (see README.md).
WORKER_OBSERVATIONS = ("runner-managed local process group",)

SKILL_INSTRUCTION = ("Before acting, read the following required skill completely from its "
                     "absolute SKILL.md path and follow it: {path}")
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


def resolve_installed_skill(plugin: str, skill: str) -> str:
    """Resolve one installed plugin skill with the package's own resolver.

    The installed upstream skill is read where it is installed; it is never
    copied, edited or presented as native plugin injection.
    """
    spec = importlib.util.spec_from_file_location("weforge_codex_resolve_plugin_skill", RESOLVER)
    if spec is None or spec.loader is None:
        raise ValueError(f"the resolver {RESOLVER} could not be loaded")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return str(module.resolve(plugin, skill))


def _check_permissions(permissions: Mapping, *, coordinator: bool = True) -> None:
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
        elif key in CONFIG_BOOLEANS:
            config, mode = CONFIG_BOOLEANS[key]
            if not isinstance(value, bool):
                raise AdapterError(f"permission setting {key!r} (--config {config}) must be true "
                                   f"or false; {value!r} is not")
            if permissions.get("sandbox") != mode:
                raise AdapterError(f"permission setting {key!r} (--config {config}) applies only "
                                   f"to an explicitly supplied sandbox {mode!r}; it is never "
                                   "configured where Codex would ignore it")
            if coordinator and key == "network_access" and value is False:
                raise AdapterError("permission setting 'network_access' false with sandbox "
                                   "'workspace-write' is an unsupported configuration: executed "
                                   "qualification shows the sandbox refuses the bridge's control "
                                   "connect, so no result can return (runtime/checks/"
                                   "qualification.md, Codex workspace-write, 2026-09-16); supply "
                                   "network_access true or danger-full-access")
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
            for item in values:
                if not os.path.isabs(item):
                    raise AdapterError(f"permission setting {key!r} must name absolute "
                                       f"directories; {item!r} is relative")
        else:
            raise AdapterError(f"permission setting {key!r} is not supported by the Codex adapter; "
                               f"supported settings are {', '.join(SUPPORTED)}")


def _permission_arguments(permissions: Mapping) -> list:
    argv = []
    if "sandbox" in permissions:
        argv += ["--sandbox", permissions["sandbox"]]
    if "approval" in permissions:
        argv += ["--config", f'approval_policy="{permissions["approval"]}"']
    for key in sorted(CONFIG_BOOLEANS):
        if key in permissions:
            argv += ["--config", f"{CONFIG_BOOLEANS[key][0]}={str(permissions[key]).lower()}"]
    for key in sorted(FLAGS):
        if permissions.get(key):
            argv.append(FLAGS[key])
    for key in sorted(LISTS):
        if key in permissions:
            value = permissions[key]
            for item in ([value] if isinstance(value, str) else value):
                argv += [LISTS[key], item]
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
                           "qualified model-specific evidence in this Codex adapter; qualify "
                           "that exact model/effort pair and update its adapter-local table "
                           "before launch. No model or effort is substituted")
    if effort not in supported:
        raise AdapterError(f"execution.model {model!r} does not have qualified support for "
                           f"requested effort {effort!r}; qualified efforts: {', '.join(supported)}. "
                           "Qualify this exact model/effort pair before launch; it is never "
                           "substituted or approximated")


def _message(event: Mapping) -> str:
    for field in ("message", "error", "reason", "detail"):
        value = event.get(field)
        if isinstance(value, str) and value:
            return value
        if isinstance(value, Mapping):
            nested = value.get("message")
            if isinstance(nested, str) and nested:
                return nested
    return json.dumps(event, sort_keys=True)[:200]


class CodexAdapter:
    """Launch and observation of fresh `codex exec` coordinators and workers."""

    backend = "codex"

    def __init__(self, executable: str = "codex", resolver=None):
        self.executable = executable
        self._resolver = resolver or resolve_installed_skill
        self._skills: dict = {}

    # Preflight ---------------------------------------------------------------

    def _validate(self, execution: Mapping, *, coordinator: bool = True) -> None:
        if execution.get("backend") != self.backend:
            raise AdapterError(f"the Codex adapter cannot execute backend "
                               f"{execution.get('backend')!r}; a backend is never substituted")
        _check_effort_support(execution)
        _check_permissions(execution.get("permissions") or {}, coordinator=coordinator)

    def _skill_path(self, plugin: str, skill: str) -> str:
        key = (plugin, skill)
        if key not in self._skills:
            try:
                path = self._resolver(plugin, skill)
            except Exception as exc:
                raise AdapterError(f"required plugin skill {skill!r} of {plugin!r} could not be "
                                   f"resolved: {exc}") from None
            if not isinstance(path, str) or not os.path.isabs(path):
                raise AdapterError(f"required plugin skill {skill!r} of {plugin!r} did not resolve "
                                   f"to an absolute SKILL.md path: {path!r}")
            self._skills[key] = path
        return self._skills[key]

    def preflight(self, execution: Mapping) -> Capabilities:
        self._validate(execution)
        if shutil.which(self.executable) is None:
            raise AdapterError(f"the Codex CLI {self.executable!r} is not installed or not "
                               "executable here; an unavailable backend is a visible failure, "
                               "never replaced by another backend")
        for entry in execution.get("plugin_skills", ()):
            self._skill_path(entry["plugin"], entry["skill"])
        return Capabilities(backend=self.backend, worker_observations=WORKER_OBSERVATIONS,
                            native_worker_termination=False)

    def preflight_worker(self, execution: Mapping) -> Capabilities:
        """Validate a bridge-independent worker launch without coordinator-only rules."""
        self._validate(execution, coordinator=False)
        if shutil.which(self.executable) is None:
            raise AdapterError(f"the Codex CLI {self.executable!r} is not installed or not "
                               "executable here; an unavailable backend is a visible failure, "
                               "never replaced by another backend")
        return Capabilities(backend=self.backend, worker_observations=WORKER_OBSERVATIONS,
                            native_worker_termination=False)

    # Launch ------------------------------------------------------------------

    def _argv(self, execution: Mapping, workspace: str, output_dir: str | Path) -> list:
        argv = [self.executable, "exec", "--model", execution["model"],
                "--config", f'model_reasoning_effort="{execution["effort"]}"',
                "--cd", workspace, "--json", "--output-last-message",
                str(Path(output_dir) / LAST_MESSAGE)]
        argv += _permission_arguments(execution["permissions"])
        argv.append("-")
        return argv

    def prepare(self, invocation: PreparedInvocation) -> LaunchSpec:
        data = invocation.data()
        execution = data["execution"]
        self._validate(execution)
        argv = self._argv(execution, invocation.workspace, invocation.invocation_dir)
        sections = [SKILL_INSTRUCTION.format(path=self._skill_path(entry["plugin"], entry["skill"]))
                    for entry in execution.get("plugin_skills", ())]
        sections.append(RUNTIME_BLOCK.format(
            path=Path(invocation.invocation_dir) / INVOCATION_FILE))
        sections.append(data["entry"]["text"])  # the supplied entry text, unchanged
        return LaunchSpec(argv=tuple(argv), stdin_bytes=("\n\n".join(sections) + "\n").encode(),
                          cwd=invocation.workspace,
                          env=dict(os.environ, WEFORGE_INVOCATION=str(Path(invocation.invocation_dir) /
                                                                       INVOCATION_FILE),
                                   WEFORGE_ROLE="stage"))

    def prepare_worker(self, execution: Mapping, workspace: str, brief: str,
                       context_files, required_skills, output_dir: str) -> LaunchSpec:
        """Build a fresh delegated worker without coordinator ownership instructions."""
        self._validate(execution, coordinator=False)
        argv = self._argv(execution, workspace, output_dir)
        sections = [
            "You are a delegated worker. Complete the supplied task within its authority and "
            "report your response to the caller. You work under the caller's ownership: do not "
            "start, resume or stop weforge-run runs, dispatch further workers or submit runtime "
            "checkpoints or results.",
        ]
        sections += [f"Read this context file before acting: {path}" for path in context_files]
        sections += [SKILL_INSTRUCTION.format(path=path) for path in required_skills]
        sections += ["Supplied task (preserved unchanged):", brief]
        env = dict(os.environ)
        env.pop("WEFORGE_INVOCATION", None)
        # A standalone worker is still a worker: it has no inherited stage
        # invocation, but it must not acquire run-control or bridge authority.
        env["WEFORGE_ROLE"] = "worker"
        return LaunchSpec(argv=tuple(argv), stdin_bytes=("\n\n".join(sections) + "\n").encode(),
                          cwd=workspace, env=env)

    def worker_response(self, events: bytes, output_dir: str) -> str:
        """Read Codex's final response artifact; events never substitute for it."""
        path = Path(output_dir, LAST_MESSAGE)
        try:
            response = path.read_text(encoding="utf-8")
        except (OSError, UnicodeError) as exc:
            raise AdapterError(f"Codex final response artifact {path} is unreadable: {exc}") from None
        if not response.strip():
            raise AdapterError(f"Codex final response artifact {path} is empty")
        return response

    def observe_file(self, path: str, returncode: int | None) -> HarnessObservation:
        """Observe JSONL incrementally from a retained worker log."""
        try:
            with open(path, "rb") as handle:
                return self._observe_lines(handle, returncode)
        except OSError as exc:
            raise AdapterError(f"Codex event log {path} is unreadable: {exc}") from None

    def normalize_worker_file(self, path: str, returncode: int | None,
                              output_dir: str) -> tuple[HarnessObservation, str]:
        """Return observation and final artifact response without materializing the log."""
        return self.observe_file(path, returncode), self.worker_response(b"", output_dir)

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
            kind = event.get("type")
            if kind in SESSION_EVENTS:
                for field in ("thread_id", "session_id", "id"):
                    value = event.get(field)
                    if session_id is None and isinstance(value, str) and value:
                        session_id = value
                model = event.get("model")
                if reported_model is None and isinstance(model, str) and model:
                    reported_model = model
                effort = event.get("effort")
                if reported_effort is None and isinstance(effort, str) and effort:
                    reported_effort = effort
            if kind in ERROR_EVENTS:
                errors.append(f"harness {kind} event: {_message(event)}")
        if failures > MAX_REPORTED:
            errors.append(f"{failures} of {parsed} harness event lines could not be parsed")
        if parsed == 0:
            errors.append("no harness events were captured; the Codex event stream is absent, so "
                          "no session identity or model is known")
        elif session_id is None:
            errors.append("no session identity was exposed in the captured harness events")
        if returncode not in (0, None):
            errors.append(f"the Codex CLI exited with status {returncode}")
        return HarnessObservation(session_id=session_id, reported_model=reported_model,
                                  reported_effort=reported_effort,
                                  errors=tuple(errors),
                                  supported_worker_observations=WORKER_OBSERVATIONS)


ADAPTER = CodexAdapter()
