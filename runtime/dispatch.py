"""Strict configured routing and one delegated worker execution.

This module owns no objective run.  It snapshots one operator configuration,
resolves one route, and either uses the runner's gated process-group primitive
for a standalone child or the active invocation's existing worker ownership.
"""
from __future__ import annotations

from dataclasses import dataclass
import hashlib
import os
import re
from pathlib import Path
import signal
import stat
import sys
import threading
from typing import Mapping

from . import control, ownership, protocol, state, supervisor

MAX_INPUT = 16 * 1024 * 1024
CONFIG_SNAPSHOT = "routing-config.json"
REQUEST_SNAPSHOT = "request.json"
ROUTE_FILE = "route.json"
LAUNCH_FILE = "launch.json"
OBSERVATION_FILE = "observation.json"
RESULT_FILE = "result.json"

CONFIG_V1_FIELDS = ("schema_version", "categories")
CONFIG_V2_FIELDS = ("schema_version", "categories", "backend_permissions")
CONFIG_V3_FIELDS = ("schema_version", "models", "harness_permissions")
CONFIG_V4_FIELDS = CONFIG_V3_FIELDS
CONFIG_V5_FIELDS = (*CONFIG_V4_FIELDS, "long_running_coordinator")
COORDINATOR_PRACTICES = ("orchestrate", "converge")
COORDINATOR_ASSIGNMENT = {"harness": "claude", "model": "claude-opus-5[1m]", "effort": "high"}
STAGE_SELECTION_FIELDS = ("schema_version", "reason", "config_sha256")
CATEGORY_FIELDS = ("label", "guidance", "backend", "model", "effort")
TIER_FIELDS = ("harness", "model")
LEGACY_TIERS = ("specified", "established", "open", "foundational")
TIERS = ("mechanical", "focused", "general", "advanced")
EFFORTS = ("low", "medium", "high", "xhigh")
HARNESS_TO_BACKEND = {"codex": "codex", "claude": "claude"}
SELECTION_FIELDS = ("schema_version", "tier", "effort", "reason", "config_sha256")
LEGACY_SELECTION_FIELDS = ("category", "reason", "config_sha256")
REQUEST_FIELDS = (*SELECTION_FIELDS, "brief", "workspace", "output_dir")
REQUEST_OPTIONAL = ("context_files", "required_skills", "restrictions")


class DispatchInput(protocol.ProtocolError):
    """Configuration or request input that must fail before launch."""


@dataclass(frozen=True)
class Menu:
    source: str
    digest: str
    raw: bytes
    categories: tuple
    backend_permissions: dict | None
    schema_version: int
    long_running_coordinator: dict | None = None

    def document(self) -> dict:
        document = {"schema_version": self.schema_version, "command": "menu", "source": self.source,
                    "config_sha256": self.digest}
        if self.schema_version in (3, 4, 5):
            document["models"] = {tier: dict(assignment) for tier, assignment in self.categories}
            document["harness_permissions"] = {
                harness: dict(settings) for harness, settings in self.backend_permissions.items()}
        else:
            document["categories"] = [dict(category) for category in self.categories]
            if self.backend_permissions is not None:
                document["backend_permissions"] = {
                    backend: dict(settings) for backend, settings in self.backend_permissions.items()}
        if self.schema_version == 5:
            document["long_running_coordinator"] = dict(self.long_running_coordinator)
        return document


def _fail(message: str):
    raise DispatchInput(message)


def resolve_invocation_context(explicit: str | None = None,
                               environ: Mapping[str, str] | None = None):
    """Resolve the one live stage context shared by the CLI and dispatch API.

    No ambient identity is treated as standalone.  Any partial, worker, stale,
    or conflicting identity is an error instead: silently dropping it would let
    a worker escape the owning supervisor.
    """
    env = os.environ if environ is None else environ
    role = env.get("WEFORGE_ROLE")
    inherited = env.get("WEFORGE_INVOCATION")
    if role == "worker":
        _fail("a managed worker cannot dispatch or control a runtime invocation")
    if inherited and role != "stage":
        _fail("WEFORGE_INVOCATION requires WEFORGE_ROLE=stage; role-less inherited context "
              "cannot control a run")
    if role not in (None, "stage"):
        _fail("WEFORGE_ROLE must be stage or worker when runtime context is present")
    if role == "stage" and not inherited:
        _fail("a stage context has no WEFORGE_INVOCATION")
    if inherited and not os.path.isabs(inherited):
        _fail("WEFORGE_INVOCATION must be an absolute prepared-invocation path")
    if explicit is not None and (not isinstance(explicit, str) or not explicit):
        _fail("--invocation must be a nonempty absolute prepared-invocation path")
    if explicit and not os.path.isabs(explicit):
        _fail("--invocation must be an absolute prepared-invocation path")
    if explicit and inherited and os.path.realpath(explicit) != os.path.realpath(inherited):
        _fail("--invocation conflicts with inherited WEFORGE_INVOCATION")
    path = explicit or inherited
    if path is None:
        return None
    try:
        invocation = protocol.parse_invocation(_read(path, "--invocation"))
        checkout = state.discover_checkout(invocation.workspace)
        body = state.lookup_body(checkout, invocation.body)
        if (body is None or body.record != invocation.record
                or body.dir != invocation.data()["operational_dir"]):
            _fail("the invocation does not belong to a registered body of its checkout")
        run = state.Run(body, invocation.run_id)
        stored = state.read_invocation(run, invocation.invocation_id)
        if stored is None or stored.document != invocation.document:
            _fail("the invocation file is not a prepared invocation recorded for this body")
    except (protocol.ProtocolError, state.StateError) as exc:
        _fail(str(exc))
    return invocation


def _read(path: str, what: str) -> bytes:
    try:
        with open(path, "rb") as handle:
            data = handle.read(MAX_INPUT + 1)
    except OSError as exc:
        _fail(f"{what} {path} cannot be read: {exc}")
    if len(data) > MAX_INPUT:
        _fail(f"{what} {path} exceeds {MAX_INPUT} bytes")
    return data


def config_path(environ: Mapping[str, str] | None = None) -> str:
    env = os.environ if environ is None else environ
    explicit = env.get("WEFORGE_ROUTING_CONFIG")
    if explicit:
        if not os.path.isabs(explicit):
            _fail("WEFORGE_ROUTING_CONFIG must be an absolute path")
        return explicit
    root = env.get("XDG_CONFIG_HOME")
    if root:
        if not os.path.isabs(root):
            _fail("XDG_CONFIG_HOME must be an absolute path when selecting routing configuration")
    else:
        home = env.get("HOME")
        if not home or not os.path.isabs(home):
            _fail("HOME must be an absolute path when XDG_CONFIG_HOME is not set")
        root = str(Path(home, ".config"))
    return str(Path(root, "weforge", "routing.json"))


def _nonempty(value, where: str) -> str:
    try:
        return protocol.require_text(value, where)
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None


def _validate_config(obj) -> tuple:
    if not isinstance(obj, dict):
        _fail("routing configuration must be a JSON object")
    version = obj.get("schema_version")
    if type(version) is not int or version not in (1, 2, 3, 4, 5):
        _fail("routing configuration.schema_version must be the integer 1, 2, 3, 4 or 5")
    if version in (3, 4, 5):
        try:
            protocol.require_fields(obj, "routing configuration",
                                    CONFIG_V5_FIELDS if version == 5 else CONFIG_V4_FIELDS)
        except protocol.ProtocolError as exc:
            raise DispatchInput(str(exc)) from None
        supplied = obj["models"]
        tiers = LEGACY_TIERS if version == 3 else TIERS
        if not isinstance(supplied, dict) or set(supplied) != set(tiers):
            _fail("routing configuration.models for schema " + str(version)
                  + " must contain exactly: " + ", ".join(tiers))
        models = {}
        assigned = set()
        for tier in tiers:
            where = f"routing configuration.models.{tier}"
            try:
                protocol.require_fields(supplied[tier], where, TIER_FIELDS)
            except protocol.ProtocolError as exc:
                raise DispatchInput(str(exc)) from None
            assignment = {key: _nonempty(supplied[tier][key], f"{where}.{key}")
                          for key in TIER_FIELDS}
            if assignment["harness"] not in HARNESS_TO_BACKEND:
                _fail(f"{where}.harness must be exactly one of {', '.join(HARNESS_TO_BACKEND)}")
            models[tier] = assignment
            assigned.add(assignment["harness"])
        coordinator = None
        if version == 5:
            coordinator = obj["long_running_coordinator"]
            protocol.require_fields(coordinator, "routing configuration.long_running_coordinator",
                                    ("harness", "model", "effort"))
            # Frozen schema semantics; historical reads never consult adapter capabilities.
            if coordinator != COORDINATOR_ASSIGNMENT:
                _fail("schema-5 long_running_coordinator requires exactly "
                      "claude / claude-opus-5[1m] / high")
            coordinator = dict(coordinator)
            assigned.add(coordinator["harness"])
        profiles = obj["harness_permissions"]
        if not isinstance(profiles, dict) or not profiles:
            _fail("routing configuration.harness_permissions must be a nonempty object keyed by harness")
        unknown = sorted(set(profiles) - set(HARNESS_TO_BACKEND))
        if unknown:
            _fail("routing configuration.harness_permissions has unknown harness(es): " + ", ".join(unknown))
        checked = {}
        for harness, settings in profiles.items():
            if not isinstance(settings, dict) or not settings:
                _fail(f"routing configuration.harness_permissions.{harness} must be a nonempty permission profile")
            checked[harness] = dict(settings)
        missing = assigned - set(checked)
        if missing:
            _fail("routing configuration.harness_permissions is missing a profile for assigned harness(es): "
                  + ", ".join(sorted(missing)))
        return tuple((tier, models[tier]) for tier in tiers), checked, version, coordinator
    try:
        protocol.require_fields(obj, "routing configuration",
                                CONFIG_V2_FIELDS if version == 2 else CONFIG_V1_FIELDS)
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None
    categories = obj["categories"]
    if not isinstance(categories, list) or not categories:
        _fail("routing configuration.categories must be a nonempty list")
    result, labels = [], set()
    for index, entry in enumerate(categories):
        where = f"routing configuration.categories[{index}]"
        try:
            protocol.require_fields(entry, where, CATEGORY_FIELDS)
        except protocol.ProtocolError as exc:
            raise DispatchInput(str(exc)) from None
        category = {key: _nonempty(entry[key], f"{where}.{key}") for key in CATEGORY_FIELDS}
        if category["backend"] not in protocol.BACKENDS:
            _fail(f"{where}.backend must be exactly one of {', '.join(protocol.BACKENDS)}")
        if category["label"] in labels:
            _fail(f"routing configuration has duplicate label {category['label']!r}")
        labels.add(category["label"])
        result.append(category)
    profiles = None
    if version == 2:
        supplied = obj["backend_permissions"]
        if not isinstance(supplied, dict):
            _fail("routing configuration.backend_permissions must be an object keyed by backend")
        unknown = sorted(set(supplied) - set(protocol.BACKENDS))
        if unknown:
            _fail("routing configuration.backend_permissions has unknown backend(s): "
                  + ", ".join(unknown))
        profiles = {}
        for backend, settings in supplied.items():
            if not isinstance(settings, dict):
                _fail(f"routing configuration.backend_permissions.{backend} must be an object")
            if not settings:
                _fail(f"routing configuration.backend_permissions.{backend} must be a nonempty "
                      "permission profile")
            profiles[backend] = dict(settings)
        for category in result:
            backend = category["backend"]
            if backend not in profiles:
                _fail("routing configuration.backend_permissions is missing a profile for "
                      f"category backend {backend!r}; configure it once before dispatch")
    return tuple(result), profiles, version, None


def read_menu(environ: Mapping[str, str] | None = None) -> Menu:
    source = config_path(environ)
    raw = _read(source, "routing configuration")
    try:
        parsed = protocol.loads(raw, "routing configuration")
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None
    categories, profiles, version, coordinator = _validate_config(parsed)
    return Menu(source=source, digest=hashlib.sha256(raw).hexdigest(), raw=raw,
                categories=categories, backend_permissions=profiles, schema_version=version,
                long_running_coordinator=coordinator)


def _absolute_directory(value, where: str, *, existing: bool) -> str:
    if not isinstance(value, str) or not value or not os.path.isabs(value):
        _fail(f"{where} must be an absolute path")
    if protocol.CONTROL.search(value):
        _fail(f"{where} must not contain control characters")
    if existing and not os.path.isdir(value):
        _fail(f"{where} must be an existing directory")
    return value


def _readable_file(value, where: str) -> str:
    if not isinstance(value, str) or not value or not os.path.isabs(value):
        _fail(f"{where} must be an absolute file path")
    try:
        fd = os.open(value, os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC)
    except OSError as exc:
        _fail(f"{where} {value} is not readable: {exc}")
    try:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            _fail(f"{where} {value} must be a regular file")
    finally:
        os.close(fd)
    return value


def _file_list(value, where: str) -> list:
    if not isinstance(value, list):
        _fail(f"{where} must be a list")
    return [_readable_file(item, f"{where}[{index}]") for index, item in enumerate(value)]


def validate_request(obj) -> dict:
    if isinstance(obj, Mapping) and type(obj.get("schema_version")) is int and obj["schema_version"] in (1, 2):
        _fail("dispatch request uses historical schema " + str(obj["schema_version"])
              + " and cannot launch; selected routing configuration " + config_path()
              + " must use schema-4 before classifying a fresh tier and effort")
    try:
        protocol.require_fields(obj, "dispatch request", REQUEST_FIELDS, REQUEST_OPTIONAL)
        version = obj["schema_version"]
        if type(version) is not int:
            _fail("dispatch request.schema_version must be the integer 3")
        if version != 3:
            _fail("dispatch request.schema_version " + repr(version)
                  + " is unsupported; fresh dispatch requests use schema 3")
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None
    tier = _nonempty(obj["tier"], "dispatch request.tier")
    if tier not in TIERS:
        _fail(f"dispatch request.tier must be exactly one of {', '.join(TIERS)}")
    effort = _nonempty(obj["effort"], "dispatch request.effort")
    if effort not in EFFORTS:
        _fail(f"dispatch request.effort must be exactly one of {', '.join(EFFORTS)}")
    reason = _nonempty(obj["reason"], "dispatch request.reason")
    digest = obj["config_sha256"]
    if not isinstance(digest, str) or not protocol.SHA256.fullmatch(digest):
        _fail("dispatch request.config_sha256 must be a lowercase SHA-256 digest")
    brief = _nonempty(obj["brief"], "dispatch request.brief")
    workspace = _absolute_directory(obj["workspace"], "dispatch request.workspace",
                                    existing=True)
    output_dir = _absolute_directory(obj["output_dir"], "dispatch request.output_dir",
                                     existing=False)
    if os.path.lexists(output_dir):
        _fail(f"dispatch request.output_dir already exists: {output_dir}")
    context_files = _file_list(obj.get("context_files", []), "dispatch request.context_files")
    required_skills = _file_list(obj.get("required_skills", []),
                                 "dispatch request.required_skills")
    restrictions = obj.get("restrictions")
    if restrictions is not None and not isinstance(restrictions, dict):
        _fail("dispatch request.restrictions must be an object keyed by backend")
    return {"schema_version": 3, "tier": tier, "effort": effort, "reason": reason,
            "config_sha256": digest, "brief": brief, "workspace": workspace,
            "context_files": context_files, "required_skills": required_skills,
            "restrictions": restrictions, "output_dir": output_dir}


def read_request(path: str) -> dict:
    data = _read(path, "dispatch request")
    try:
        return validate_request(protocol.loads(data, "dispatch request"))
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None


def _empty_execution(mode: str) -> dict:
    return {"mode": mode, "exit_code": None, "ending": None, "group_state": None,
            "group_detail": None, "group_members": [], "signals": [], "overflow": False,
            "overflow_stream": None, "stdout_bytes": 0, "stderr_bytes": 0,
            "session_id": None, "reported_model": None, "observation_limits": [],
            "run_id": None, "invocation_id": None, "worker_id": None}


def envelope(status: str, reason: str, next_action: str, *, response=None, route=None,
             execution=None, artifacts=None) -> dict:
    return {"schema_version": 2, "status": status, "reason": reason,
            "next_action": next_action, "response": response, "route": route,
            "execution": execution or _empty_execution("standalone"),
            "artifacts": artifacts or {}}


def _platform_preflight() -> None:
    if sys.platform != "linux":
        _fail("standalone dispatch requires Linux process observation through /proc")
    try:
        ownership.boot_id()
        ownership.identify(os.getpid())
    except (OSError, ownership.ObservationError) as exc:
        _fail(f"standalone process observation is unavailable: {exc}")


def _selection(selection: Mapping) -> dict:
    if not isinstance(selection, Mapping):
        _fail("route selection must be an object")
    try:
        protocol.require_fields(selection, "route selection", SELECTION_FIELDS)
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None
    version = selection["schema_version"]
    if type(version) is not int:
        _fail("route selection.schema_version must be the integer 3")
    if version == 2:
        _fail("route selection uses historical schema 2 and cannot launch; select a fresh schema-3 route "
              "after rereading the schema-4 menu")
    if version != 3:
        _fail("route selection.schema_version must be the integer 3")
    tier = _nonempty(selection["tier"], "route selection.tier")
    if tier not in TIERS:
        _fail(f"route selection.tier must be exactly one of {', '.join(TIERS)}")
    effort = _nonempty(selection["effort"], "route selection.effort")
    if effort not in EFFORTS:
        _fail(f"route selection.effort must be exactly one of {', '.join(EFFORTS)}")
    reason = _nonempty(selection["reason"], "route selection.reason")
    digest = selection["config_sha256"]
    if not isinstance(digest, str) or not protocol.SHA256.fullmatch(digest):
        _fail("route selection.config_sha256 must be a lowercase SHA-256 digest")
    return {"schema_version": 3, "tier": tier, "effort": effort, "reason": reason,
            "config_sha256": digest}


def _historical_tier_selection(selection: Mapping) -> dict:
    """Validate a retained schema-2 old-tier selection without making it launchable."""
    if not isinstance(selection, Mapping):
        _fail("historical tier route selection must be an object")
    try:
        protocol.require_fields(selection, "historical tier route selection", SELECTION_FIELDS)
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None
    if type(selection["schema_version"]) is not int or selection["schema_version"] != 2:
        _fail("historical tier route selection.schema_version must be the integer 2")
    tier = _nonempty(selection["tier"], "historical tier route selection.tier")
    if tier not in LEGACY_TIERS:
        _fail("historical tier route selection.tier must be exactly one of " + ", ".join(LEGACY_TIERS))
    effort = _nonempty(selection["effort"], "historical tier route selection.effort")
    if effort not in EFFORTS:
        _fail(f"historical tier route selection.effort must be exactly one of {', '.join(EFFORTS)}")
    reason = _nonempty(selection["reason"], "historical tier route selection.reason")
    digest = selection["config_sha256"]
    if not isinstance(digest, str) or not protocol.SHA256.fullmatch(digest):
        _fail("historical tier route selection.config_sha256 must be a lowercase SHA-256 digest")
    return {"schema_version": 2, "tier": tier, "effort": effort, "reason": reason,
            "config_sha256": digest}


def _legacy_selection(selection: Mapping) -> dict:
    """Validate retained category evidence only; never use it for a launch."""
    if not isinstance(selection, Mapping):
        _fail("legacy route selection must be an object")
    try:
        protocol.require_fields(selection, "legacy route selection", LEGACY_SELECTION_FIELDS)
    except protocol.ProtocolError as exc:
        raise DispatchInput(str(exc)) from None
    category = _nonempty(selection["category"], "legacy route selection.category")
    reason = _nonempty(selection["reason"], "legacy route selection.reason")
    digest = selection["config_sha256"]
    if not isinstance(digest, str) or not protocol.SHA256.fullmatch(digest):
        _fail("legacy route selection.config_sha256 must be a lowercase SHA-256 digest")
    return {"category": category, "reason": reason, "config_sha256": digest}


def _restrictions(menu: Menu, restrictions) -> dict:
    if restrictions is None:
        return {}
    if not isinstance(restrictions, Mapping):
        _fail("route restrictions must be an object keyed by backend")
    if menu.backend_permissions is None:
        _fail("routing configuration schema 1 has no backend permission profiles")
    checked = {}
    for backend, supplied in restrictions.items():
        if not isinstance(backend, str):
            _fail("route restrictions backend keys must be text")
        if backend not in protocol.BACKENDS:
            _fail(f"route restrictions has unknown backend {backend!r}")
        profile = menu.backend_permissions.get(backend)
        if profile is None:
            _fail(f"route restrictions.{backend} has no configured backend permission profile")
        if not isinstance(supplied, Mapping):
            _fail(f"route restrictions.{backend} must be an object")
        for key, value in supplied.items():
            if key not in profile:
                _fail(f"route restrictions.{backend}.{key} is unsupported by the configured "
                      "backend permission profile")
            if value != profile[key]:
                _fail(f"route restrictions.{backend}.{key} does not match the configured "
                      "backend permission profile")
        checked[backend] = dict(supplied)
    return checked


def _resolve_tier_route(menu: Menu, selected: Mapping, restrictions, *, route_schema: int) -> tuple[dict, dict]:
    """Resolve a version-matched tier selection from the supplied menu bytes."""
    if selected["config_sha256"] != menu.digest:
        _fail("routing configuration changed after classification; reread the menu and classify "
              "the task again")
    assignment = dict(menu.categories)[selected["tier"]]
    return _resolve_assignment(menu, selected, restrictions, assignment, selected["effort"],
                               {"tier": selected["tier"], "tier_assignment": dict(assignment)},
                               route_schema)


def _resolve_assignment(menu, selected, restrictions, assignment, effort, evidence, route_schema):
    if selected["config_sha256"] != menu.digest:
        _fail("routing configuration changed after classification; reread the menu and classify the task again")
    harness = assignment["harness"]
    backend = HARNESS_TO_BACKEND[harness]  # The sole harness-to-internal-backend boundary.
    requested = _restrictions(menu, restrictions)
    if requested and backend not in requested:
        _fail(f"supplied execution restrictions have no {backend} representation; cross-backend translation is unsupported")
    settings = dict(menu.backend_permissions[harness])
    execution = {"backend": backend, "model": assignment["model"],
                 "effort": effort, "permissions": settings}
    route = {"schema_version": route_schema, **evidence,
             "classification_reason": selected["reason"], "harness": harness,
             "model": assignment["model"], "effort": effort,
             "permissions": settings, "permissions_evidence": "operator-configured backend "
             "permission profile supplied unchanged to the selected backend adapter",
             "restrictions": requested,
             "harness_permissions": {name: dict(profile)
                                     for name, profile in menu.backend_permissions.items()},
             "config_path": menu.source, "config_sha256": menu.digest,
             "config_schema_version": menu.schema_version}
    return execution, route


def resolve_route(menu: Menu, selection: Mapping, restrictions=None) -> tuple[dict, dict]:
    """Resolve an ordinary worker, independently of any coordinator route."""
    if menu.schema_version not in (4, 5):
        _fail(f"routing configuration {menu.source} uses schema {menu.schema_version}; fresh worker launches require schema-4 or schema-5 routing configuration")
    selected = _selection(selection)
    return _resolve_tier_route(menu, selected, restrictions, route_schema=3)


def stage_selection(practice, selection):
    """Validate the explicit practice and its one permitted route shape."""
    if not isinstance(practice, str) or not re.fullmatch(r"[a-z][a-z0-9-]*", practice):
        _fail("stage.practice must be a nonempty lowercase practice token (letters/digits/hyphens)")
    fields = STAGE_SELECTION_FIELDS if practice in COORDINATOR_PRACTICES else SELECTION_FIELDS
    protocol.require_fields(selection, "stage.route", fields)
    if type(selection["schema_version"]) is not int or selection["schema_version"] != 4:
        _fail("fresh stages require route schema 4 and explicit practice; reread the schema-5 menu")
    _nonempty(selection["reason"], "stage.route.reason")
    protocol._pattern(selection["config_sha256"], "stage.route.config_sha256",
                      protocol.SHA256, "a SHA-256 digest")
    if practice not in COORDINATOR_PRACTICES:
        _selection(dict(selection, schema_version=3))
    return dict(selection)


def resolve_stage_route(menu: Menu, practice, selection: Mapping, restrictions=None):
    """Resolve route-4 launch or history solely from explicit practice and menu bytes."""
    selected = stage_selection(practice, selection)
    if menu.schema_version != 5:
        _fail(f"routing configuration {menu.source} uses schema {menu.schema_version}; "
              "fresh stages and route-4 evidence require schema-5 routing configuration")
    if practice in COORDINATOR_PRACTICES:
        assignment = menu.long_running_coordinator
        evidence = {"assignment": "long_running_coordinator",
                    "coordinator_assignment": dict(assignment)}
        execution, route = _resolve_assignment(menu, selected, restrictions, assignment,
                                              assignment["effort"], evidence, 4)
    else:
        execution, route = _resolve_tier_route(menu, selected, restrictions, route_schema=4)
    route["practice"] = practice
    return execution, route


def resolve_historical_tier_route(menu: Menu, selection: Mapping, restrictions=None) -> tuple[dict, dict]:
    """Rebuild retained tier evidence from matching snapshot versions, never launch it."""
    version = selection.get("schema_version") if isinstance(selection, Mapping) else None
    if version == 2:
        if menu.schema_version != 3:
            _fail("historical schema-2 tier evidence requires a schema-3 routing snapshot")
        selected = _historical_tier_selection(selection)
    elif version == 3:
        if menu.schema_version not in (4, 5):
            _fail("historical schema-3 tier evidence requires a schema-4 routing snapshot or schema-5 worker snapshot")
        selected = _selection(selection)
    else:
        _fail("historical tier route selection.schema_version must be the integer 2 or 3")
    return _resolve_tier_route(menu, selected, restrictions, route_schema=selected["schema_version"])


def resolve_historical_route(menu: Menu, selection: Mapping, restrictions=None) -> tuple[dict, dict]:
    """Rebuild category evidence from the snapshotted legacy config, never launch it."""
    selected = _legacy_selection(selection)
    if menu.schema_version not in (1, 2):
        _fail("legacy route evidence requires a schema-1 or schema-2 routing snapshot")
    if selected["config_sha256"] != menu.digest:
        _fail("retained routing configuration changed after classification")
    category = next((entry for entry in menu.categories if entry["label"] == selected["category"]), None)
    if category is None:
        _fail(f"legacy route selection.category {selected['category']!r} is not in the retained menu")
    if menu.backend_permissions is None:
        _fail("schema-1 routing evidence has no retained backend permissions")
    backend = category["backend"]
    requested = _restrictions(menu, restrictions)
    if requested and backend not in requested:
        _fail(f"supplied execution restrictions have no {backend} representation; cross-backend translation is unsupported")
    settings = dict(menu.backend_permissions[backend])
    execution = {"backend": backend, "model": category["model"], "effort": category["effort"],
                 "permissions": settings}
    route = {"category": category["label"], "classification_reason": selected["reason"],
             "backend": backend, "model": category["model"], "effort": category["effort"],
             "permissions": settings, "permissions_evidence": "operator-configured backend permission profile supplied unchanged to the selected backend adapter",
             "restrictions": requested, "category_assignment": dict(category),
             "backend_permissions": {name: dict(profile) for name, profile in menu.backend_permissions.items()},
             "config_path": menu.source, "config_sha256": menu.digest, "config_schema_version": menu.schema_version}
    return execution, route


def _artifacts(directory: str) -> dict:
    root = Path(directory)
    return {"output_dir": directory, "config": str(root / CONFIG_SNAPSHOT),
            "request": str(root / REQUEST_SNAPSHOT), "route": str(root / ROUTE_FILE),
            "launch": str(root / LAUNCH_FILE), "stdout": str(root / supervisor.STDOUT_FILE),
            "stderr": str(root / supervisor.STDERR_FILE),
            "observation": str(root / OBSERVATION_FILE), "result": str(root / RESULT_FILE)}


def _create_artifacts(menu: Menu, request: Mapping, route: Mapping) -> dict:
    directory = Path(request["output_dir"])
    directory.mkdir(mode=0o700, parents=True, exist_ok=False)
    os.chmod(directory, 0o700)
    paths = _artifacts(str(directory))
    state.write_immutable(paths["config"], menu.raw)
    state.write_immutable(paths["request"], protocol.dumps(dict(request)))
    state.write_immutable(paths["route"], protocol.dumps(dict(route)))
    return paths


class _Signals:
    def __init__(self, wake: threading.Event):
        self.wake = wake
        self.received: str | None = None
        self.previous = {}

    def __enter__(self):
        if threading.current_thread() is threading.main_thread():
            for number in (signal.SIGINT, signal.SIGTERM):
                self.previous[number] = signal.getsignal(number)
                signal.signal(number, self._handle)
        return self

    def _handle(self, number, _frame):
        if self.received is None:
            self.received = signal.Signals(number).name
        self.wake.set()

    def __exit__(self, *_exc):
        for number, handler in self.previous.items():
            signal.signal(number, handler)


def _wait(gated: supervisor.Gated, wake: threading.Event, signals: _Signals) -> str:
    while True:
        if signals.received is not None:
            return "interrupted"
        if gated.exited.is_set():
            return "exited"
        wake.wait(supervisor.TICK)
        wake.clear()


def _result_reason(ending: str, process: Mapping, errors: list, mismatch: str | None) -> tuple:
    if process["group"] != "exited":
        return 5, "failed", f"worker process group did not settle: {process['detail']}", \
            "Inspect retained artifacts and resolve the surviving or unobservable process group"
    if ending == "stopped":
        return 4, "stopped", "the managed invocation was stopped during worker execution", \
            "Inspect the retained artifacts and invocation before deciding whether to resume"
    if ending == "coordinator-ended":
        return 4, "stopped", "the managed coordinator ended during worker execution", \
            "Inspect the retained invocation and worker artifacts before retrying"
    if ending == "interrupted":
        return 4, "stopped", "standalone dispatch was interrupted", \
            "Inspect the retained artifacts; SIGKILL or power loss cannot run in-process cleanup"
    if ending != "exited":
        return 5, "failed", f"worker execution ended during {ending}", \
            "Inspect retained artifacts and correct the launch failure"
    if process["returncode"] != 0:
        return 5, "failed", f"worker exited with status {process['returncode']}", \
            "Inspect the worker logs and correct the execution failure"
    if mismatch:
        return 5, "failed", mismatch, "Correct the configured route or provider model selection"
    if errors:
        return 5, "failed", errors[0], "Inspect the harness events and retained artifacts"
    return 0, "completed", "worker execution completed and returned a response", \
        "Evaluate the worker response against the task's return condition"


def _normalize_worker_file(adapter, path: str, returncode: int | None, output_dir: str,
                           execution: Mapping, initial_errors=()):
    """Apply one incremental adapter observation/response contract to either mode."""
    leading_errors = list(initial_errors)
    observation = supervisor.HarnessObservation(errors=("worker observation unavailable",))
    response = None
    try:
        observation, response = adapter.normalize_worker_file(path, returncode, output_dir)
        if not isinstance(observation, supervisor.HarnessObservation):
            raise supervisor.AdapterError("adapter.normalize_worker_file did not return "
                                         "HarnessObservation")
        if not isinstance(response, str) or not response.strip():
            raise supervisor.AdapterError("adapter returned an empty worker response")
    except Exception as exc:
        leading_errors.append(f"worker log normalization failed: {exc}")
    errors = leading_errors + list(observation.errors)
    if response is None:
        errors.append("worker response is unavailable after incremental log normalization")
    mismatches = []
    if (observation.reported_model is not None
            and observation.reported_model != execution["model"]):
        mismatches.append(
            f"worker reported model {observation.reported_model!r}, which does not match "
            f"the configured model {execution['model']!r}")
    if (observation.reported_effort is not None
            and observation.reported_effort != execution["effort"]):
        mismatches.append(
            f"worker reported effort {observation.reported_effort!r}, which does not match "
            f"the configured effort {execution['effort']!r}")
    mismatch = "; ".join(mismatches) or None
    return observation, response, errors, mismatch


def _write_evidence(artifacts: Mapping, route: Mapping, execution_result: Mapping,
                    result: dict) -> tuple[int | None, dict]:
    """Write the common observation and final envelope; return an override on failure."""
    observation_doc = {"schema_version": 1, "route": dict(route),
                       "execution": dict(execution_result)}
    try:
        state.write_immutable(artifacts["observation"], protocol.dumps(observation_doc))
    except (OSError, state.StateError) as exc:
        result = envelope("failed", f"worker evidence could not be completed: {exc}",
                          "Preserve the artifact directory for diagnosis",
                          response=result["response"], route=dict(route),
                          execution=dict(execution_result), artifacts=dict(artifacts))
    try:
        state.replace_atomic(artifacts["result"], protocol.dumps(result))
    except (OSError, state.StateError) as exc:
        return 5, envelope("failed", f"final result could not be written atomically: {exc}",
                           "Preserve the incomplete artifact directory for diagnosis",
                           response=result["response"], route=dict(route),
                           execution=dict(execution_result), artifacts=dict(artifacts))
    return None, result


def standalone(menu: Menu, request: Mapping, adapter, execution: Mapping,
               route: Mapping) -> tuple[int, dict]:
    """Prepare, run and normalize one standalone worker."""
    try:
        preflight = getattr(adapter, "preflight_worker", None) or adapter.preflight
        preflight(dict(execution))
        spec = supervisor.check_spec(adapter.prepare_worker(
            dict(execution), request["workspace"], request["brief"],
            list(request["context_files"]), list(request["required_skills"]),
            request["output_dir"]))
        _platform_preflight()
    except (supervisor.AdapterError, DispatchInput, OSError, ValueError) as exc:
        return 2, envelope("invalid-input", f"worker preflight failed: {exc}",
                           "Correct the route, execution settings or local platform; no worker "
                           "was launched", route=route)
    artifact_paths = _artifacts(request["output_dir"])
    try:
        artifacts = _create_artifacts(menu, request, route)
    except (OSError, state.StateError, FileExistsError) as exc:
        return 2, envelope("invalid-input", f"artifact directory could not be created: {exc}",
                           "Supply a new writable absolute output_dir", route=route,
                           artifacts=(artifact_paths if os.path.lexists(request["output_dir"])
                                      else {}))

    wake = threading.Event()
    gated = None
    ending = "spawn-failed"
    process = {"group": "exited", "detail": "no process was spawned", "members": [],
               "signals": [], "returncode": None, "stdout_bytes": 0, "stderr_bytes": 0,
               "overflow": False, "overflow_stream": None}
    exception = None
    interrupt_signal = None
    with _Signals(wake) as signals:
        try:
            gated = supervisor.Gated(spec, request["output_dir"], wake)
            identity = gated.identify()
            state.write_immutable(artifacts["launch"], protocol.dumps({
                "schema_version": 1, "mode": "standalone", "identity": identity.to_json(),
                "grace_seconds": protocol.DEFAULT_LIMITS["grace_seconds"],
            }))
            if signals.received is None:
                gated.release()
                ending = _wait(gated, wake, signals)
            else:
                ending = "interrupted"
        except BaseException as exc:  # cleanup also covers interrupts and adapter/runtime defects
            exception = f"{type(exc).__name__}: {exc}"
            ending = "exception"
        finally:
            interrupt_signal = signals.received
            if gated is not None:
                try:
                    process = gated.finish(terminate=ending != "exited",
                                           grace=protocol.DEFAULT_LIMITS["grace_seconds"])
                except BaseException as exc:
                    exception = exception or f"cleanup {type(exc).__name__}: {exc}"
                    process = dict(process, group="unknown",
                                   detail=f"process cleanup failed: {exc}")

    initial_errors = [exception] if exception else []
    observation, response, errors, mismatch = _normalize_worker_file(
        adapter, artifacts["stdout"], process["returncode"], request["output_dir"], execution,
        initial_errors)
    code, status, reason, next_action = _result_reason(ending, process, errors, mismatch)
    execution_result = {
        "mode": "standalone", "exit_code": process["returncode"], "ending": ending,
        "group_state": process["group"], "group_detail": process["detail"],
        "group_members": process["members"], "signals": process["signals"],
        "overflow": process["overflow"], "overflow_stream": process["overflow_stream"],
        "stdout_bytes": process["stdout_bytes"], "stderr_bytes": process["stderr_bytes"],
        "session_id": observation.session_id, "reported_model": observation.reported_model,
        "reported_effort": observation.reported_effort,
        "observation_limits": [
            "served model and effort are known only when the harness exposes them",
            "SIGKILL or power loss cannot run standalone in-process cleanup",
        ],
        "harness_errors": errors, "interrupt_signal": interrupt_signal,
        "run_id": None, "invocation_id": None, "worker_id": None,
    }
    result = envelope(status, reason, next_action, response=response, route=dict(route),
                      execution=execution_result, artifacts=artifacts)
    override, result = _write_evidence(artifacts, route, execution_result, result)
    if override is not None:
        return override, result
    if result["status"] == "failed":
        code = 5
    return code, result


def _managed_execution(invocation) -> dict:
    result = _empty_execution("managed")
    result.update(run_id=invocation.run_id, invocation_id=invocation.invocation_id)
    return result


def _managed_failure(code: int, status: str, reason: str, next_action: str, *, route: Mapping,
                     artifacts: Mapping, execution_result: Mapping) -> tuple[int, dict]:
    result = envelope(status, reason, next_action, route=dict(route),
                      execution=dict(execution_result), artifacts=dict(artifacts))
    override, result = _write_evidence(artifacts, route, execution_result, result)
    return (override if override is not None else code), result


def _retain_managed_log(source, target: str, stream: str) -> tuple[str | None, str]:
    """Retain the supervisor path without loading unbounded output into dispatch."""
    if not isinstance(source, str) or not source:
        return f"managed {stream} log path is missing from the worker response", target
    try:
        source_path = Path(source)
        if not source_path.is_file():
            raise OSError("not a regular file")
    except OSError as exc:
        return f"managed {stream} log {source} could not be read: {exc}", source
    # The owning supervisor's immutable log is already durable evidence.  Keeping
    # its path avoids copying an unbounded stream into memory or a second file.
    return None, str(source_path)


def managed(menu: Menu, request: Mapping, adapter, execution: Mapping, route: Mapping,
            invocation, launch) -> tuple[int, dict]:
    """Prepare and normalize one worker launched by an active runner invocation."""
    execution_result = _managed_execution(invocation)
    try:
        preflight = getattr(adapter, "preflight_worker", None) or adapter.preflight
        preflight(dict(execution))
        spec = supervisor.check_spec(adapter.prepare_worker(
            dict(execution), request["workspace"], request["brief"],
            list(request["context_files"]), list(request["required_skills"]),
            request["output_dir"]))
        stdin = spec.stdin_bytes.decode("utf-8")
    except (supervisor.AdapterError, UnicodeError, OSError, ValueError) as exc:
        return 2, envelope("invalid-input", f"worker preflight failed: {exc}",
                           "Correct the route or execution settings; no worker was launched",
                           route=route, execution=execution_result)

    artifact_paths = _artifacts(request["output_dir"])
    try:
        artifacts = _create_artifacts(menu, request, route)
    except (OSError, state.StateError, FileExistsError) as exc:
        return 2, envelope("invalid-input", f"artifact directory could not be created: {exc}",
                           "Supply a new writable absolute output_dir", route=route,
                           execution=execution_result,
                           artifacts=(artifact_paths if os.path.lexists(request["output_dir"])
                                      else {}))

    worker_request = {"schema_version": 1, "argv": list(spec.argv),
                      "cwd": request["workspace"], "stdin": stdin, "env": dict(spec.env)}
    try:
        state.write_immutable(artifacts["launch"], protocol.dumps({
            "schema_version": 1, "mode": "managed", "run_id": invocation.run_id,
            "invocation_id": invocation.invocation_id,
        }))
    except (OSError, state.StateError) as exc:
        return _managed_failure(
            5, "failed", f"managed launch evidence could not be written: {exc}",
            "Preserve the artifact directory for diagnosis; no worker was launched",
            route=route, artifacts=artifacts, execution_result=execution_result)

    try:
        response = launch(invocation, worker_request)
    except control.Unreachable as exc:
        return _managed_failure(
            3, "ownership-blocked",
            f"no live supervisor holds invocation {invocation.invocation_id}: {exc}",
            "Inspect the invocation and run ownership; managed dispatch never falls back to "
            "standalone execution", route=route, artifacts=artifacts,
            execution_result=execution_result)
    except control.ControlError as exc:
        return _managed_failure(
            5, "failed",
            f"the supervisor of invocation {invocation.invocation_id} did not answer the worker "
            f"launch: {exc}",
            "The launch state is unknown; inspect the invocation, barriers and retained "
            "artifacts before retrying", route=route, artifacts=artifacts,
            execution_result=execution_result)

    if not response.get("ok"):
        kind = response.get("error")
        code = 2 if kind in ("invalid", "association") else (5 if kind == "internal" else 3)
        status = "invalid-input" if code == 2 else ("failed" if code == 5
                                                    else "ownership-blocked")
        return _managed_failure(
            code, status, str(response.get("reason")),
            "Correct the request or inspect the run's ownership; managed dispatch does not "
            "retry or fall back", route=route, artifacts=artifacts,
            execution_result=execution_result)

    execution_result.update(
        worker_id=response.get("worker"), ending=response.get("ending"),
        exit_code=response.get("returncode"), group_state=response.get("group"),
        group_detail="terminal process-group state reported by the owning supervisor",
        signals=response.get("signals") or [], overflow=bool(response.get("overflow")))
    stdout_error, stdout_path = _retain_managed_log(response.get("stdout"), artifacts["stdout"],
                                                     "stdout")
    stderr_error, stderr_path = _retain_managed_log(response.get("stderr"), artifacts["stderr"],
                                                     "stderr")
    artifacts["stdout"], artifacts["stderr"] = stdout_path, stderr_path
    execution_result.update(stdout_bytes=response.get("stdout_bytes", 0),
                            stderr_bytes=response.get("stderr_bytes", 0),
                            overflow_stream=None)
    log_errors = [error for error in (stdout_error, stderr_error) if error] + list(response.get("capture_errors", []))
    observation, worker_response, errors, mismatch = _normalize_worker_file(
        adapter, artifacts["stdout"], execution_result["exit_code"], request["output_dir"], execution,
        log_errors)
    execution_result.update(
        session_id=observation.session_id, reported_model=observation.reported_model,
        reported_effort=observation.reported_effort,
        observation_limits=[
            "served model and effort are known only when the harness exposes them",
            "managed worker logs and terminal group state are reported by the owning supervisor",
        ], harness_errors=errors, interrupt_signal=None)
    process = {"group": execution_result["group_state"],
               "detail": execution_result["group_detail"],
               "returncode": execution_result["exit_code"]}
    code, status, reason, next_action = _result_reason(
        execution_result["ending"], process, errors, mismatch)
    result = envelope(status, reason, next_action, response=worker_response, route=dict(route),
                      execution=execution_result, artifacts=artifacts)
    override, result = _write_evidence(artifacts, route, execution_result, result)
    if override is not None:
        return override, result
    if result["status"] == "failed":
        code = 5
    return code, result


def dispatch_file(path: str, adapters: Mapping, invocation=None, launch=None,
                  environ: Mapping[str, str] | None = None) -> tuple[int, dict]:
    try:
        if invocation is None:
            invocation = resolve_invocation_context(environ=environ)
        else:
            # Direct API callers must obey the same ambient stage/worker
            # boundary as the CLI.  In particular, an explicit object cannot
            # let a worker smuggle its owner's invocation into managed dispatch.
            ambient = resolve_invocation_context(environ=environ)
            if ambient is not None and ambient.document != invocation.document:
                _fail("the supplied invocation conflicts with inherited WEFORGE_INVOCATION")
        mode = "managed" if invocation is not None else "standalone"
        request = read_request(path)
        menu = read_menu(environ)
        selection = {name: request[name] for name in SELECTION_FIELDS}
        if invocation is not None:
            inherited = invocation.data().get("stage", {}).get("restrictions", {})
            combined = {k: dict(v) for k, v in inherited.items()}
            for backend, settings in (request["restrictions"] or {}).items():
                for key, value in settings.items():
                    if key in combined.get(backend, {}) and combined[backend][key] != value:
                        _fail("worker restrictions conflict with the owning stage's restrictions")
                combined.setdefault(backend, {}).update(settings)
            request["restrictions"] = combined
        execution, route = resolve_route(menu, selection, request["restrictions"])
        adapter = adapters.get(execution["backend"])
        if adapter is None:
            _fail(f"no {execution['backend']} adapter is installed")
    except (DispatchInput, protocol.ProtocolError) as exc:
        mode = "managed" if invocation is not None else "standalone"
        empty = _empty_execution(mode)
        if invocation is not None and hasattr(invocation, "run_id") and hasattr(invocation, "invocation_id"):
            empty.update(run_id=invocation.run_id, invocation_id=invocation.invocation_id)
        return 2, envelope("invalid-input", str(exc),
                           "Correct the request/configuration; reread the menu before classifying",
                           execution=empty)
    if invocation is not None:
        if launch is None:
            return 5, envelope("failed", "managed dispatch has no worker-launch client",
                               "Preserve the request and invocation for diagnosis",
                               route=route, execution=_managed_execution(invocation))
        return managed(menu, request, adapter, execution, route, invocation, launch)
    return standalone(menu, request, adapter, execution, route)
