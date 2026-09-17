"""Version 1 runner protocol: strict JSON, requests, prepared invocations,
results and answers.

This module validates artifact association only. It never parses Markdown,
starts processes or queries Git; callers supply the canonical checkout.
"""
from __future__ import annotations

from dataclasses import dataclass
import hashlib
import json
import math
import os
from pathlib import Path
import re
import stat
import uuid
from typing import Any, Mapping, NoReturn, Sequence

PROTOCOL_VERSION = 1
DISPOSITIONS = ("continue", "await-decision", "blocked", "fulfilled")
ATTEMPT_KINDS = ("advance", "reconcile")
BACKENDS = ("codex", "claude")
DEFAULT_LIMITS = {
    "invocation_seconds": 900,
    "total_seconds": 3600,
    "max_invocations": 8,
    "grace_seconds": 5,
    "output_stream_bytes": 10 * 1024 * 1024,
}
SECONDS_LIMITS = ("invocation_seconds", "total_seconds", "grace_seconds")
COUNT_LIMITS = ("max_invocations", "output_stream_bytes")

# Layout below a body's operational directory that the protocol exposes to children.
INVOCATIONS_DIR = "invocations"
INVOCATION_FILE = "invocation.json"
RESULT_FILE = "result.json"
CONTROL_SOCKET = "control.sock"

TOKEN = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9._-]{0,62}[A-Za-z0-9])?\Z")
CHECKPOINT_ID = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9._:-]{0,198}[A-Za-z0-9])?\Z")
OPTION_VALUE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._:/@+=\[\]-]{0,199}\Z")
SETTING_KEY = re.compile(r"[A-Za-z][A-Za-z0-9_-]{0,63}\Z")
PLUGIN_ID = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?@[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?\Z")
SKILL_NAME = re.compile(r"[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
CONTROL = re.compile(r"[\x00-\x1f\x7f]")


class ProtocolError(ValueError):
    """Input that violates the version 1 protocol."""


class AssociationError(ProtocolError):
    """A well-formed result that does not belong to this invocation or record state."""


def fail(message: str) -> NoReturn:
    raise ProtocolError(message)


# Strict JSON ---------------------------------------------------------------

def _unique_object(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            fail(f"duplicate JSON key {key!r}")
        obj[key] = value
    return obj


def _reject_constant(name):
    fail(f"non-finite number {name} is not allowed")


def _finite_float(text):
    value = float(text)
    if not math.isfinite(value):
        fail(f"non-finite number {text} is not allowed")
    return value


def loads(data: bytes | str, what: str) -> Any:
    """Parse JSON rejecting duplicate keys, non-finite numbers and non-UTF-8 input."""
    try:
        text = data.decode("utf-8") if isinstance(data, bytes) else data
        return json.loads(text, object_pairs_hook=_unique_object,
                          parse_constant=_reject_constant, parse_float=_finite_float)
    except ProtocolError as exc:
        fail(f"{what}: {exc}")
    except (UnicodeDecodeError, ValueError, RecursionError) as exc:
        fail(f"{what} is not valid UTF-8 JSON: {exc}")


def dumps(obj: Any) -> bytes:
    """Serialize deterministically for durable records."""
    return (json.dumps(obj, indent=2, sort_keys=True, ensure_ascii=False, allow_nan=False)
            + "\n").encode("utf-8")


# Field validators ----------------------------------------------------------

def _fields(value, where, required, optional=()):
    if not isinstance(value, dict):
        fail(f"{where} must be an object")
    unknown = sorted(set(value) - set(required) - set(optional))
    if unknown:
        fail(f"{where} has unknown field(s): {', '.join(unknown)}")
    missing = [key for key in required if key not in value]
    if missing:
        fail(f"{where} is missing required field(s): {', '.join(missing)}")
    return value


def _version(value, where):
    if type(value) is not int or value != PROTOCOL_VERSION:
        fail(f"{where} must be the integer {PROTOCOL_VERSION}")
    return value


def _text(value, where):
    if not isinstance(value, str) or not value.strip():
        fail(f"{where} must be nonempty text")
    if "\x00" in value:
        fail(f"{where} must not contain NUL")
    return value


def _pattern(value, where, pattern, description):
    if not isinstance(value, str) or not pattern.fullmatch(value):
        fail(f"{where} must be {description}")
    return value


def _token(value, where):
    return _pattern(value, where, TOKEN, "an identifier of letters, digits, '.', '_' or '-'")


def _uuid(value, where):
    if isinstance(value, str):
        try:
            if str(uuid.UUID(value)) == value:
                return value
        except ValueError:
            pass
    fail(f"{where} must be a canonical lowercase UUID")


def _path_text(value, where):
    if not isinstance(value, str) or not value:
        fail(f"{where} must be a nonempty path")
    if CONTROL.search(value):
        fail(f"{where} must not contain control characters")
    return value


def _absolute_path(value, where):
    _path_text(value, where)
    if not os.path.isabs(value):
        fail(f"{where} must be an absolute path")
    return value


def _list(value, where, item, *, unique_key=None, nonempty=False):
    if not isinstance(value, list):
        fail(f"{where} must be a list")
    if nonempty and not value:
        fail(f"{where} must not be empty")
    items = [item(entry, f"{where}[{index}]") for index, entry in enumerate(value)]
    if unique_key:
        seen = set()
        for entry in items:
            key = unique_key(entry)
            if key in seen:
                fail(f"{where} contains duplicate {key!r}")
            seen.add(key)
    return items


def _finite(value) -> bool:
    """A non-bool number representable as a finite float (huge JSON integers are not)."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return False
    try:
        return math.isfinite(float(value))
    except OverflowError:
        return False


def _seconds(value, where):
    if not _finite(value) or value <= 0:
        fail(f"{where} must be a positive finite number of seconds")
    return value


def _count(value, where):
    if isinstance(value, bool) or not isinstance(value, int) or value <= 0:
        fail(f"{where} must be a positive integer")
    return value


# Shared validators for operational records (state.py).
require_fields = _fields
require_version = _version
require_text = _text
require_uuid = _uuid
require_path = _path_text
require_seconds = _seconds
finite_number = _finite


def validate_body(value, where="body") -> str:
    return _token(value, where)


def validate_run_id(value, where="run") -> str:
    return _uuid(value, where)


# Requests ------------------------------------------------------------------

def _entry(value, where):
    _fields(value, where, ("text",), ("files",))
    return {"text": _text(value["text"], f"{where}.text"),
            "files": _list(value.get("files", []), f"{where}.files", _path_text)}


def _assignment(value, where):
    _fields(value, where, ("work", "return_condition"), ("unit", "exclusions"))
    doc = {"work": _text(value["work"], f"{where}.work"),
           "return_condition": _text(value["return_condition"], f"{where}.return_condition"),
           "exclusions": _list(value.get("exclusions", []), f"{where}.exclusions", _text)}
    if "unit" in value:
        doc["unit"] = _token(value["unit"], f"{where}.unit")
    return doc


def _context(value, where):
    _fields(value, where, (), ("spec", "references", "text"))
    doc = {"references": _list(value.get("references", []), f"{where}.references", _path_text)}
    if "spec" in value:
        doc["spec"] = _path_text(value["spec"], f"{where}.spec")
    if "text" in value:
        doc["text"] = _text(value["text"], f"{where}.text")
    return doc


def _decision(value, where):
    _fields(value, where, ("id", "text"), ("source", "rationale"))
    doc = {"id": _token(value["id"], f"{where}.id"), "text": _text(value["text"], f"{where}.text")}
    for key in ("source", "rationale"):
        if key in value:
            doc[key] = _text(value[key], f"{where}.{key}")
    return doc


def _authority(value, where):
    _fields(value, where, ("request", "endpoint"), ("constraints", "decisions", "references"))
    return {"request": _text(value["request"], f"{where}.request"),
            "endpoint": _text(value["endpoint"], f"{where}.endpoint"),
            "constraints": _list(value.get("constraints", []), f"{where}.constraints", _text),
            "decisions": _list(value.get("decisions", []), f"{where}.decisions", _decision,
                               unique_key=lambda entry: entry["id"]),
            "references": _list(value.get("references", []), f"{where}.references", _path_text)}


def _setting_string(value, where):
    _text(value, where)
    if CONTROL.search(value) or value.startswith("-"):
        fail(f"{where} must not contain control characters or start with '-'")
    return value


def _setting(value, where):
    if isinstance(value, bool):
        return value
    if isinstance(value, str):
        return _setting_string(value, where)
    if isinstance(value, list):
        return _list(value, where, _setting_string, nonempty=True)
    fail(f"{where} must be a boolean, text or a nonempty list of text")


def _permissions(value, where):
    if not isinstance(value, dict) or not value:
        fail(f"{where} must be a nonempty explicit backend permission object")
    return {_pattern(key, f"{where} key {key!r}", SETTING_KEY, "a setting name"):
            _setting(setting, f"{where}.{key}") for key, setting in value.items()}


def _plugin_skill(value, where):
    _fields(value, where, ("plugin", "skill"))
    return {"plugin": _pattern(value["plugin"], f"{where}.plugin", PLUGIN_ID, "NAME@MARKETPLACE"),
            "skill": _pattern(value["skill"], f"{where}.skill", SKILL_NAME, "a skill name")}


def _execution(value, where):
    _fields(value, where, ("backend", "model", "effort", "permissions"), ("plugin_skills",))
    if value["backend"] not in BACKENDS:
        fail(f"{where}.backend must be one of {', '.join(BACKENDS)}")
    doc = {"backend": value["backend"],
           "model": _pattern(value["model"], f"{where}.model", OPTION_VALUE, "an exact model name"),
           "effort": _pattern(value["effort"], f"{where}.effort", OPTION_VALUE, "an effort value"),
           "permissions": _permissions(value["permissions"], f"{where}.permissions")}
    if "plugin_skills" in value:
        doc["plugin_skills"] = _list(value["plugin_skills"], f"{where}.plugin_skills", _plugin_skill,
                                     unique_key=lambda entry: (entry["plugin"], entry["skill"]))
    return doc


def _limits(value, where):
    _fields(value, where, (), tuple(DEFAULT_LIMITS))
    limits = dict(DEFAULT_LIMITS)
    for key in SECONDS_LIMITS:
        if key in value:
            limits[key] = _seconds(value[key], f"{where}.{key}")
    for key in COUNT_LIMITS:
        if key in value:
            limits[key] = _count(value[key], f"{where}.{key}")
    return limits


REQUEST_REQUIRED = ("schema_version", "workspace", "body", "record", "entry", "assignment",
                    "context", "authority", "execution")


def validate_request(obj: Any) -> dict:
    """Validate a version 1 request shape and return it with effective limits.

    No filesystem access: paths are checked syntactically only; see resolve_request.
    """
    if isinstance(obj, dict) and obj.get("schema_version") == 2:
        from .stages import validate_stored_request
        return validate_stored_request(obj)
    _fields(obj, "request", REQUEST_REQUIRED, ("limits",))
    _version(obj["schema_version"], "request.schema_version")
    return {
        "schema_version": PROTOCOL_VERSION,
        "workspace": _absolute_path(obj["workspace"], "request.workspace"),
        "body": validate_body(obj["body"], "request.body"),
        "record": _path_text(obj["record"], "request.record"),
        "entry": _entry(obj["entry"], "request.entry"),
        "assignment": _assignment(obj["assignment"], "request.assignment"),
        "context": _context(obj["context"], "request.context"),
        "authority": _authority(obj["authority"], "request.authority"),
        "execution": _execution(obj["execution"], "request.execution"),
        "limits": _limits(obj.get("limits", {}), "request.limits"),
    }


@dataclass(frozen=True)
class Checkout:
    """Canonical checkout top level and its checkout-specific Git directory."""
    workspace: str
    git_dir: str


@dataclass(frozen=True)
class Request:
    """A validated request resolved against its checkout; `document` is canonical JSON."""
    workspace: str
    git_dir: str
    body: str
    record: str
    document: bytes

    def data(self) -> dict:
        return json.loads(self.document)


def _within(path: str, root: str) -> bool:
    return os.path.commonpath([path, root]) == root


def _candidate(value: str, workspace: str) -> str:
    return value if os.path.isabs(value) else os.path.join(workspace, value)


def canonical_record(value: str, checkout: Checkout, where: str = "request.record") -> str:
    """Resolve an owning-record path (aliases included) to its canonical relative path."""
    _path_text(value, where)
    try:
        real = os.path.realpath(_candidate(value, checkout.workspace), strict=True)
        mode = os.stat(real).st_mode
    except OSError as exc:
        fail(f"{where} does not resolve to an existing file: {exc}")
    if real == checkout.workspace or not _within(real, checkout.workspace):
        fail(f"{where} must resolve within the checkout {checkout.workspace}")
    if _within(real, checkout.git_dir):
        fail(f"{where} must not be inside the Git directory")
    if not stat.S_ISREG(mode):
        fail(f"{where} must be a regular file")
    return _path_text(os.path.relpath(real, checkout.workspace), where)


def _readable_file(value: str, workspace: str, where: str) -> str:
    try:
        real = os.path.realpath(_candidate(value, workspace), strict=True)
        fd = os.open(real, os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC)
    except OSError as exc:
        fail(f"{where} is not an existing readable file: {exc}")
    try:
        mode = os.fstat(fd).st_mode
    finally:
        os.close(fd)
    if not stat.S_ISREG(mode):
        fail(f"{where} must be a regular file")
    return _path_text(real, where)


def resolve_request(doc: dict, checkout: Checkout) -> Request:
    """Resolve a validated request's paths against its canonical checkout."""
    workspace = checkout.workspace
    if os.path.realpath(doc["workspace"]) != workspace:
        fail(f"request.workspace {doc['workspace']} does not resolve to the checkout {workspace}")

    def files(values, where):
        return [_readable_file(value, workspace, f"{where}[{index}]")
                for index, value in enumerate(values)]

    resolved = dict(doc, workspace=workspace)
    resolved["record"] = canonical_record(doc["record"], checkout)
    resolved["entry"] = dict(doc["entry"], files=files(doc["entry"]["files"], "request.entry.files"))
    context = dict(doc["context"], references=files(doc["context"]["references"],
                                                    "request.context.references"))
    if "spec" in context:
        context["spec"] = _readable_file(context["spec"], workspace, "request.context.spec")
    resolved["context"] = context
    resolved["authority"] = dict(doc["authority"], references=files(
        doc["authority"]["references"], "request.authority.references"))
    return Request(workspace=workspace, git_dir=checkout.git_dir, body=doc["body"],
                   record=resolved["record"], document=dumps(resolved))


# Prepared invocations ------------------------------------------------------

@dataclass(frozen=True)
class Allowance:
    """Remaining finite allowance derived from durable reservations and charges."""
    used_invocations: int
    used_seconds: float
    remaining_invocations: int
    remaining_seconds: float
    invocation_seconds: float

    def to_json(self) -> dict:
        return {"used_invocations": self.used_invocations, "used_seconds": self.used_seconds,
                "remaining_invocations": self.remaining_invocations,
                "remaining_seconds": self.remaining_seconds,
                "invocation_seconds": self.invocation_seconds}


def _allowance(value, where):
    _fields(value, where, ("used_invocations", "used_seconds", "remaining_invocations",
                           "remaining_seconds", "invocation_seconds"))
    for key in ("used_invocations", "remaining_invocations"):
        if isinstance(value[key], bool) or not isinstance(value[key], int) or value[key] < 0:
            fail(f"{where}.{key} must be a nonnegative integer")
    for key in ("used_seconds", "remaining_seconds", "invocation_seconds"):
        if not _finite(value[key]) or value[key] < 0:
            fail(f"{where}.{key} must be a nonnegative finite number")
    if value["remaining_invocations"] < 1 or value["remaining_seconds"] <= 0:
        fail(f"{where} is exhausted; no invocation can be prepared")
    if value["invocation_seconds"] <= 0 or value["invocation_seconds"] > value["remaining_seconds"]:
        fail(f"{where}.invocation_seconds must be positive and within the remaining allowance")
    return value


def validate_checkpoint(value, where, record=None) -> dict:
    _fields(value, where, ("id", "phase", "record", "sha256"))
    if value["phase"] != "returned":
        fail(f"{where}.phase must be 'returned'")
    doc = {"id": _pattern(value["id"], f"{where}.id", CHECKPOINT_ID, "a checkpoint ID"),
           "phase": "returned",
           "record": _path_text(value["record"], f"{where}.record"),
           "sha256": _pattern(value["sha256"], f"{where}.sha256", SHA256, "a lowercase SHA-256")}
    if record is not None and doc["record"] != record:
        fail(f"{where}.record must be the owning record {record}")
    return doc


def _answer(value, where):
    _fields(value, where, ("id", "answer", "source"), ("rationale",))
    doc = {"id": _token(value["id"], f"{where}.id"),
           "answer": _text(value["answer"], f"{where}.answer"),
           "source": _text(value["source"], f"{where}.source")}
    if "rationale" in value:
        doc["rationale"] = _text(value["rationale"], f"{where}.rationale")
    return doc


def run_dir(operational_dir: str | Path, run_id: str) -> Path:
    return Path(operational_dir) / run_id


def invocation_dir(operational_dir: str | Path, run_id: str, invocation_id: str) -> Path:
    return run_dir(operational_dir, run_id) / INVOCATIONS_DIR / invocation_id


def new_run_id() -> str:
    return str(uuid.uuid4())


def validate_execution(value, where="execution") -> dict:
    """Validate an execution object (backend, model, effort, permissions, plugin skills)."""
    return _execution(value, where)


def validate_answer_list(value, where="answers") -> list:
    return _list(value, where, _answer, unique_key=lambda entry: entry["id"])


@dataclass(frozen=True)
class PreparedInvocation:
    """Immutable prepared invocation; `document` is the exact bytes given to the child."""
    run_id: str
    invocation_id: str
    kind: str
    workspace: str
    body: str
    record: str
    invocation_dir: str
    result_path: str
    control_socket: str
    document: bytes

    def data(self) -> dict:
        return json.loads(self.document)


INVOCATION_FIELDS = ("protocol_version", "run_id", "invocation_id", "attempt_kind", "workspace",
                     "body", "record", "operational_dir", "run_dir", "invocation_dir",
                     "result_path", "control_socket", "entry", "assignment", "context", "authority",
                     "execution", "limits", "allowance", "prior", "answers")


def _operational_path(value, operational: str, where: str) -> str:
    """An absolute, normalized path inside the body's operational directory."""
    _absolute_path(value, where)
    if os.path.normpath(value) != value or value == operational or not _within(value, operational):
        fail(f"{where} must be a normalized path inside the operational directory {operational}")
    return value


def _invocation(doc, where) -> PreparedInvocation:
    v2 = doc.get("protocol_version") == 2
    fields = tuple(k for k in INVOCATION_FIELDS if k not in ("limits", "allowance")) + ("stage", "route", "routing_snapshot") if v2 else INVOCATION_FIELDS
    _fields(doc, where, fields)
    if not v2:
        _version(doc["protocol_version"], f"{where}.protocol_version")
    run_id = _uuid(doc["run_id"], f"{where}.run_id")
    invocation_id = _uuid(doc["invocation_id"], f"{where}.invocation_id")
    kind = doc["attempt_kind"]
    if kind not in ATTEMPT_KINDS:
        fail(f"{where}.attempt_kind must be one of {', '.join(ATTEMPT_KINDS)}")
    workspace = _absolute_path(doc["workspace"], f"{where}.workspace")
    body = validate_body(doc["body"], f"{where}.body")
    record = _path_text(doc["record"], f"{where}.record")
    operational = _absolute_path(doc["operational_dir"], f"{where}.operational_dir")
    expected = invocation_dir(operational, run_id, invocation_id)
    if doc["run_dir"] != str(run_dir(operational, run_id)):
        fail(f"{where}.run_dir must be the run directory inside the operational directory")
    if doc["invocation_dir"] != str(expected):
        fail(f"{where}.invocation_dir must be this invocation's operational directory")
    if doc["result_path"] != str(expected / RESULT_FILE):
        fail(f"{where}.result_path must be {expected / RESULT_FILE}")
    socket = run_dir(operational, run_id) / CONTROL_SOCKET
    if doc["control_socket"] != str(socket):
        fail(f"{where}.control_socket must be the run's control socket {socket}")
    _entry(doc["entry"], f"{where}.entry")
    _assignment(doc["assignment"], f"{where}.assignment")
    _context(doc["context"], f"{where}.context")
    _authority(doc["authority"], f"{where}.authority")
    _execution(doc["execution"], f"{where}.execution")
    if not v2:
        if _limits(doc["limits"], f"{where}.limits") != doc["limits"]:
            fail(f"{where}.limits must record every effective limit")
        _allowance(doc["allowance"], f"{where}.allowance")
    else:
        from .stages import validate_stage, validate_route_evidence
        validate_stage(doc["stage"])
        validate_route_evidence(doc)
    prior = _fields(doc["prior"], f"{where}.prior", ("receipt", "invocation", "checkpoint"))
    for key in ("receipt", "invocation"):
        if prior[key] is not None:
            _operational_path(prior[key], operational, f"{where}.prior.{key}")
        elif kind == "reconcile":
            fail(f"{where}: a reconcile attempt requires the prior unsuccessful attempt's {key}")
    if prior["checkpoint"] is not None:
        validate_checkpoint(prior["checkpoint"], f"{where}.prior.checkpoint", record)
    _list(doc["answers"], f"{where}.answers", _answer, unique_key=lambda entry: entry["id"])
    return PreparedInvocation(run_id=run_id, invocation_id=invocation_id, kind=kind,
                              workspace=workspace, body=body, record=record,
                              invocation_dir=str(expected), result_path=str(expected / RESULT_FILE),
                              control_socket=str(socket), document=dumps(doc))


def prepare_invocation(request: Request, *, run_id: str, operational_dir: str | Path, kind: str,
                       allowance: Allowance, prior_receipt: str | None = None,
                       prior_invocation: str | None = None,
                       prior_checkpoint: Mapping | None = None, answers: Sequence[Mapping] = (),
                       assignment: Mapping | None = None) -> PreparedInvocation:
    """Construct an immutable prepared invocation with a fresh invocation ID.

    The result destination is always derived inside this invocation's
    operational directory; callers cannot supply it. `prior_receipt` and
    `prior_invocation` are absolute paths of the attempt this one follows (its
    journal receipt and invocation directory); a reconcile attempt requires both.
    `assignment`, when given, replaces the request's assignment for this
    invocation only (the reconciliation template); entry, context, authority,
    execution and limits are always the request's.
    """
    source = request.data()
    doc = {
        "protocol_version": PROTOCOL_VERSION,
        "run_id": run_id,
        "invocation_id": str(uuid.uuid4()),
        "attempt_kind": kind,
        "workspace": request.workspace,
        "body": request.body,
        "record": request.record,
        "operational_dir": str(operational_dir),
        "entry": source["entry"],
        "assignment": (source["assignment"] if assignment is None
                       else _assignment(dict(assignment), "assignment")),
        "context": source["context"],
        "authority": source["authority"],
        "execution": source["execution"],
        "limits": source["limits"],
        "allowance": allowance.to_json(),
        "prior": {"receipt": prior_receipt, "invocation": prior_invocation,
                  "checkpoint": dict(prior_checkpoint) if prior_checkpoint is not None else None},
        "answers": [dict(answer) for answer in answers],
    }
    operational = _absolute_path(doc["operational_dir"], "operational_dir")
    _uuid(run_id, "run_id")
    target = invocation_dir(operational, run_id, doc["invocation_id"])
    doc.update(run_dir=str(run_dir(operational, run_id)), invocation_dir=str(target),
               result_path=str(target / RESULT_FILE),
               control_socket=str(run_dir(operational, run_id) / CONTROL_SOCKET))
    return _invocation(doc, "invocation")


def parse_invocation(data: bytes) -> PreparedInvocation:
    """Re-read a stored prepared invocation, verifying its identities and paths."""
    return _invocation(loads(data, "invocation"), "invocation")


# Results -------------------------------------------------------------------

RESULT_FIELDS = ("schema_version", "run_id", "invocation_id", "workspace", "body", "checkpoint",
                 "disposition", "reason", "next_action", "evidence", "questions")


def _question(value, where):
    _fields(value, where, ("id", "text", "blocked_work"), ("context", "options"))
    doc = {"id": _token(value["id"], f"{where}.id"), "text": _text(value["text"], f"{where}.text"),
           "blocked_work": _text(value["blocked_work"], f"{where}.blocked_work")}
    if "context" in value:
        doc["context"] = _text(value["context"], f"{where}.context")
    if "options" in value:
        doc["options"] = _list(value["options"], f"{where}.options", _text, nonempty=True)
    return doc


def validate_questions(value, where="questions") -> list:
    return _list(value, where, _question, unique_key=lambda entry: entry["id"])


@dataclass(frozen=True)
class AcceptedResult:
    """A result associated with its invocation and the exact record bytes it hashed."""
    disposition: str
    document: bytes
    record_bytes: bytes

    def data(self) -> dict:
        return json.loads(self.document)

    @property
    def checkpoint(self) -> dict:
        return self.data()["checkpoint"]


def _read_record(invocation: PreparedInvocation) -> bytes:
    path = os.path.join(invocation.workspace, invocation.record)
    if os.path.realpath(path) != path:
        raise AssociationError(f"record path {invocation.record} no longer resolves to the "
                               "canonical owning record")
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
    except OSError as exc:
        raise AssociationError(f"owning record {invocation.record} is unreadable: {exc}") from None
    with os.fdopen(fd, "rb") as handle:
        if not stat.S_ISREG(os.fstat(handle.fileno()).st_mode):
            raise AssociationError(f"owning record {invocation.record} is not a regular file")
        return handle.read()


def validate_result(data: bytes, invocation: PreparedInvocation) -> AcceptedResult:
    """Validate a version 1 result and associate it with `invocation`.

    Raises ProtocolError for malformed results and AssociationError for
    well-formed results that belong to another invocation, identity, record
    path or record state. Only the returned AcceptedResult is usable.
    """
    obj = loads(data, "result")
    _fields(obj, "result", RESULT_FIELDS)
    version = invocation.data()["protocol_version"]
    if type(obj["schema_version"]) is not int or obj["schema_version"] != version:
        fail(f"result.schema_version must be {version}")
    disposition = obj["disposition"]
    if not isinstance(disposition, str) or disposition not in DISPOSITIONS:
        fail(f"result.disposition must be exactly one of {', '.join(DISPOSITIONS)}")
    doc = {
        "schema_version": version,
        "run_id": _uuid(obj["run_id"], "result.run_id"),
        "invocation_id": _uuid(obj["invocation_id"], "result.invocation_id"),
        "workspace": _absolute_path(obj["workspace"], "result.workspace"),
        "body": validate_body(obj["body"], "result.body"),
        "checkpoint": validate_checkpoint(obj["checkpoint"], "result.checkpoint"),
        "disposition": disposition,
        "reason": _text(obj["reason"], "result.reason"),
        "next_action": _text(obj["next_action"], "result.next_action"),
        "evidence": _list(obj["evidence"], "result.evidence", _text),
        "questions": validate_questions(obj["questions"], "result.questions"),
    }
    if disposition == "await-decision" and not doc["questions"]:
        fail("result.questions must contain the saved questions for await-decision")
    if disposition != "await-decision" and doc["questions"]:
        fail(f"result.questions must be empty for {disposition}")
    for key, expected in (("run_id", invocation.run_id), ("invocation_id", invocation.invocation_id),
                          ("workspace", invocation.workspace), ("body", invocation.body)):
        if doc[key] != expected:
            raise AssociationError(f"result.{key} {doc[key]!r} does not match this invocation's "
                                   f"{expected!r}")
    if doc["checkpoint"]["record"] != invocation.record:
        raise AssociationError(f"result.checkpoint.record {doc['checkpoint']['record']!r} is not "
                               f"the expected record {invocation.record!r}")
    record_bytes = _read_record(invocation)
    if hashlib.sha256(record_bytes).hexdigest() != doc["checkpoint"]["sha256"]:
        raise AssociationError("result.checkpoint.sha256 does not match the current owning record "
                               "bytes; the record changed or the checkpoint is not this one")
    return AcceptedResult(disposition=disposition, document=dumps(doc), record_bytes=record_bytes)


# Answers -------------------------------------------------------------------

def validate_answers(data: bytes, questions: Sequence[Mapping]) -> tuple:
    """Validate ANSWERS.json by question ID against the saved question set.

    Partial answers are allowed; the method resolves meaning and records them.
    """
    obj = loads(data, "answers")
    _fields(obj, "answers", ("schema_version", "answers"))
    _version(obj["schema_version"], "answers.schema_version")
    answers = _list(obj["answers"], "answers.answers", _answer, nonempty=True,
                    unique_key=lambda entry: entry["id"])
    saved = {question["id"] for question in questions}
    unknown = sorted(answer["id"] for answer in answers if answer["id"] not in saved)
    if unknown:
        fail(f"answers name unknown question ID(s): {', '.join(unknown)}")
    return tuple(answers)
