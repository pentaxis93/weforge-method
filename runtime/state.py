"""Checkout discovery, operational layout and durable operational records.

Layout (all private: directories 0700, files 0600):

    <git-dir>/weforge/registry.json            record <-> body registration (replaced)
    <git-dir>/weforge/runs/<body-key>/current.json        latest run pointer (replaced)
    <git-dir>/weforge/runs/<body-key>/<run>/request.json  immutable normalized request
    <git-dir>/weforge/runs/<body-key>/<run>/status.json   execution status (replaced)
    <git-dir>/weforge/runs/<body-key>/<run>/journal/NNNNNNNN.json   append-only entries
    <git-dir>/weforge/runs/<body-key>/<run>/invocations/<id>/...    see protocol.py
    <git-dir>/weforge/runs/<body-key>/.tmp.run.<run>/  a run staged before publication

Writers assume the caller serializes them with the ownership locks of Task 1b
(the registry lock for register_body, the run lock for everything else).
Readers only open existing files and never create, lock or repair anything.
Incomplete temporaries (".tmp." prefix) are retained and never read.
"""
from __future__ import annotations

from dataclasses import dataclass
import hashlib
import os
from pathlib import Path
import re
import stat
import subprocess
import uuid
from typing import Mapping, Sequence

from . import protocol
from .protocol import ProtocolError, fail

WEFORGE_DIR = "weforge"
RUNS_DIR = "runs"
REGISTRY_FILE = "registry.json"
REGISTRY_LOCK = "registry.lock"
CURRENT_FILE = "current.json"
REQUEST_FILE = "request.json"
STATUS_FILE = "status.json"
JOURNAL_DIR = "journal"
SNAPSHOT_FILE = "record.snapshot"
TEMP_PREFIX = ".tmp."
JOURNAL_NAME = re.compile(r"([0-9]{8})\.json\Z")
EXECUTION_STATUSES = ("prepared", "running", "returned", "stopped", "exhausted",
                      "ownership-blocked", "failed")


class StateError(Exception):
    """Operational state cannot be discovered or written as requested."""


class AliasRejected(StateError):
    """A record or body ID is already registered under a different identity."""


class CorruptRecord(StateError):
    """A committed operational record is unreadable or malformed."""


# Discovery -----------------------------------------------------------------

def discover_checkout(path: str) -> protocol.Checkout:
    """Return the canonical checkout top level and its checkout-specific Git dir.

    Caller Git environment variables are ignored so identity follows the path.
    """
    if not isinstance(path, str) or not os.path.isabs(path) or protocol.CONTROL.search(path):
        raise StateError(f"workspace {path!r} must be an absolute path without control characters")
    try:
        real = os.path.realpath(path, strict=True)
    except OSError as exc:
        raise StateError(f"workspace {path} does not exist: {exc}") from None
    if not os.path.isdir(real):
        raise StateError(f"workspace {path} is not a directory")
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    env["LC_ALL"] = "C"
    try:
        result = subprocess.run(["git", "-C", real, "rev-parse", "--show-toplevel",
                                 "--absolute-git-dir"], capture_output=True, env=env,
                                stdin=subprocess.DEVNULL, timeout=60)
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise StateError(f"git could not inspect workspace {real}: {exc}") from None
    lines = os.fsdecode(result.stdout).split("\n")
    if result.returncode or len(lines) != 3 or lines[2]:
        detail = os.fsdecode(result.stderr).strip() or f"exit {result.returncode}"
        raise StateError(f"workspace {real} is not a Git checkout: {detail}")
    top, git_dir = (os.path.realpath(line) for line in lines[:2])
    if top != real:
        raise StateError(f"workspace {real} must be the checkout top level {top}")
    return protocol.Checkout(workspace=real, git_dir=git_dir)


def body_key(record: str, body: str) -> str:
    """Derive the operational directory name from canonical record path and body ID."""
    digest = hashlib.sha256(f"{record}\0{body}".encode("utf-8")).hexdigest()
    return f"{body}-{digest[:16]}"


@dataclass(frozen=True)
class Body:
    """A registered body: canonical record plus its single body ID in one checkout."""
    workspace: str
    git_dir: str
    record: str
    body: str

    @property
    def key(self) -> str:
        return body_key(self.record, self.body)

    @property
    def dir(self) -> str:
        return str(Path(self.git_dir, WEFORGE_DIR, RUNS_DIR, self.key))


@dataclass(frozen=True)
class Run:
    body: Body
    run_id: str

    @property
    def dir(self) -> str:
        return str(protocol.run_dir(self.body.dir, self.run_id))


def weforge_dir(checkout: protocol.Checkout | Body) -> Path:
    return Path(checkout.git_dir, WEFORGE_DIR)


def registry_path(checkout: protocol.Checkout | Body) -> Path:
    return weforge_dir(checkout) / REGISTRY_FILE


def registry_lock_path(checkout: protocol.Checkout | Body) -> Path:
    """Permanent registry lock inode; created and held only by Task 1b ownership code."""
    return weforge_dir(checkout) / REGISTRY_LOCK


# Low-level durable files ---------------------------------------------------

def read_committed(path: str | Path) -> bytes | None:
    """Read a committed regular file without following a final symlink; None if absent."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC)
    except FileNotFoundError:
        return None
    except OSError as exc:
        raise CorruptRecord(f"operational record {path} is unreadable: {exc}") from None
    with os.fdopen(fd, "rb") as handle:
        if not stat.S_ISREG(os.fstat(handle.fileno()).st_mode):
            raise CorruptRecord(f"operational record {path} is not a regular file")
        return handle.read()


def fsync_dir(path: str | Path) -> None:
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def ensure_private_dir(path: str | Path, base: str | Path) -> None:
    """Create missing directories below an existing base with mode 0700."""
    current = Path(base)
    for part in Path(path).relative_to(base).parts:
        current = current / part
        try:
            os.mkdir(current, 0o700)
            created = True
        except FileExistsError:
            created = False
        info = os.lstat(current)
        if not stat.S_ISDIR(info.st_mode):
            raise StateError(f"{current} must be a directory, not a symlink or file")
        if stat.S_IMODE(info.st_mode) != 0o700:
            os.chmod(current, 0o700)
        if created:
            fsync_dir(current.parent)


def _write_temp(path: Path, data: bytes) -> Path:
    temp = path.with_name(f"{TEMP_PREFIX}{path.name}.{uuid.uuid4().hex}")
    fd = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC, 0o600)
    try:
        os.fchmod(fd, 0o600)
        view = memoryview(data)
        while view:
            view = view[os.write(fd, view):]
        os.fsync(fd)
    finally:
        os.close(fd)
    return temp


def write_immutable(path: str | Path, data: bytes) -> None:
    """Commit a complete file exactly once; FileExistsError if it already exists."""
    path = Path(path)
    temp = _write_temp(path, data)
    try:
        os.link(temp, path)
    except FileExistsError:
        os.unlink(temp)
        raise
    os.unlink(temp)
    fsync_dir(path.parent)


def replace_atomic(path: str | Path, data: bytes) -> None:
    """Atomically replace a file, syncing the file and its containing directory."""
    path = Path(path)
    os.replace(_write_temp(path, data), path)
    fsync_dir(path.parent)


def _read_json(path, what, validate):
    data = read_committed(path)
    if data is None:
        return None
    try:
        return validate(protocol.loads(data, what))
    except ProtocolError as exc:
        raise CorruptRecord(f"{what} at {path} is malformed: {exc}") from None


# Registry ------------------------------------------------------------------

def _validate_registry(obj) -> tuple:
    protocol.require_fields(obj, "registry", ("schema_version", "bodies"))
    protocol.require_version(obj["schema_version"], "registry.schema_version")
    if not isinstance(obj["bodies"], list):
        fail("registry.bodies must be a list")
    bodies, records = set(), set()
    for index, entry in enumerate(obj["bodies"]):
        where = f"registry.bodies[{index}]"
        protocol.require_fields(entry, where, ("body", "record", "key"))
        protocol.validate_body(entry["body"], f"{where}.body")
        protocol.require_path(entry["record"], f"{where}.record")
        if entry["key"] != body_key(entry["record"], entry["body"]):
            fail(f"{where}.key does not match its record and body")
        if entry["body"] in bodies or entry["record"] in records:
            fail(f"{where} duplicates a registered body or record")
        bodies.add(entry["body"])
        records.add(entry["record"])
    return tuple(obj["bodies"])


def read_registry(checkout: protocol.Checkout) -> tuple:
    return _read_json(registry_path(checkout), "registry", _validate_registry) or ()


def lookup_body(checkout: protocol.Checkout, body: str) -> Body | None:
    """Find a registered body by ID, read-only; None when no registration exists."""
    for entry in read_registry(checkout):
        if entry["body"] == body:
            return Body(checkout.workspace, checkout.git_dir, entry["record"], entry["body"])
    return None


def register_body(request: protocol.Request) -> Body:
    """Register the request's single body ID for its canonical record.

    Idempotent for the same identity. Rejects an alternate body ID for a
    registered record and a registered body ID for another record. Callers
    hold the checkout registry lock (Task 1b) around this read-check-replace.
    """
    checkout = protocol.Checkout(request.workspace, request.git_dir)
    entries = read_registry(checkout)
    for entry in entries:
        if entry["record"] == request.record and entry["body"] == request.body:
            return Body(request.workspace, request.git_dir, request.record, request.body)
        if entry["record"] == request.record:
            raise AliasRejected(f"record {request.record} is registered to body {entry['body']}; "
                                f"alternate body ID {request.body} is rejected")
        if entry["body"] == request.body:
            raise AliasRejected(f"body {request.body} is registered to record {entry['record']}, "
                                f"not {request.record}")
    ensure_private_dir(weforge_dir(checkout), checkout.git_dir)
    bodies = sorted([*entries, {"body": request.body, "record": request.record,
                                "key": body_key(request.record, request.body)}],
                    key=lambda entry: entry["body"])
    replace_atomic(registry_path(checkout), protocol.dumps({"schema_version": 1, "bodies": bodies}))
    return Body(request.workspace, request.git_dir, request.record, request.body)


# Runs ----------------------------------------------------------------------

def _validate_current(obj) -> str:
    protocol.require_fields(obj, "current", ("schema_version", "run_id"))
    protocol.require_version(obj["schema_version"], "current.schema_version")
    return protocol.validate_run_id(obj["run_id"], "current.run_id")


def set_current_run(body: Body, run_id: str) -> None:
    protocol.validate_run_id(run_id)
    replace_atomic(Path(body.dir, CURRENT_FILE),
                   protocol.dumps({"schema_version": 1, "run_id": run_id}))


def current_run_id(body: Body) -> str | None:
    return _read_json(Path(body.dir, CURRENT_FILE), "current run pointer", _validate_current)


def _unreadable(path, exc) -> CorruptRecord:
    return CorruptRecord(f"operational path {path} is unreadable: {exc}")


def _scan(path) -> list | None:
    """Directory entries, read-only; None if absent, CorruptRecord if unreadable."""
    try:
        with os.scandir(path) as entries:
            return list(entries)
    except FileNotFoundError:
        return None
    except OSError as exc:
        raise _unreadable(path, exc) from None


def list_runs(body: Body) -> list:
    """Run IDs with a committed request, read-only."""
    runs = []
    for entry in _scan(body.dir) or ():
        try:
            protocol.validate_run_id(entry.name)
        except ProtocolError:
            continue
        try:
            if not entry.is_dir(follow_symlinks=False):
                continue
        except FileNotFoundError:
            continue
        except OSError as exc:
            raise _unreadable(entry.path, exc) from None
        request = os.path.join(entry.path, REQUEST_FILE)
        try:
            mode = os.lstat(request).st_mode
        except FileNotFoundError:
            continue
        except OSError as exc:
            raise _unreadable(request, exc) from None
        if stat.S_ISREG(mode):
            runs.append(entry.name)
    return sorted(runs)


def prepared_status(run_id: str) -> dict:
    return {"schema_version": 1, "run_id": run_id, "execution_status": "prepared",
            "disposition": None, "checkpoint": None, "receipt": None, "stopping_reason": None,
            "reason": "Run request recorded; no invocation has been reserved",
            "next_action": "Resume the run to launch its first fresh coordinator"}


@dataclass(frozen=True)
class _StagedRun(Run):
    """A run being assembled in its owned, nonauthoritative staging directory."""
    staging: str = ""

    @property
    def dir(self) -> str:
        return self.staging


def create_run(body: Body, request: protocol.Request, run_id: str | None = None,
               carried: Mapping | None = None) -> Run:
    """Create a run directory with its immutable request, prepared status and pointer.

    The run is assembled in a sibling staging directory (".tmp." prefix, never read
    as state) and published by one rename only once its request, status and any
    `carried` entry are committed; the current pointer moves after that. A failure
    or interruption before publication leaves no run for discovery to offer, keeps
    the prior current run (and its unresolved attempt) current and retains the
    staged material as a diagnostic temporary. `carried` is the `carry` journal entry
    of a prior run's unresolved attempt.
    """
    if (request.workspace, request.git_dir, request.record, request.body) != (
            body.workspace, body.git_dir, body.record, body.body):
        raise StateError("request identity does not match the registered body")
    if carried is not None and carried.get("type") != "carry":
        raise StateError("a new run carries prior facts only as a carry journal entry")
    run = Run(body, protocol.validate_run_id(run_id or protocol.new_run_id()))
    ensure_private_dir(body.dir, body.git_dir)
    if os.path.lexists(run.dir):
        raise StateError(f"run {run.run_id} already has operational records at {run.dir}")
    staged = _StagedRun(body, run.run_id, str(Path(body.dir, f"{TEMP_PREFIX}run.{run.run_id}")))
    os.mkdir(staged.dir, 0o700)
    fsync_dir(body.dir)
    for directory in (Path(staged.dir, JOURNAL_DIR), Path(staged.dir, protocol.INVOCATIONS_DIR)):
        ensure_private_dir(directory, body.git_dir)
    write_immutable(Path(staged.dir, REQUEST_FILE), request.document)
    write_status(staged, prepared_status(run.run_id))
    if carried is not None:
        append_journal(staged, carried)
    os.rename(staged.dir, run.dir)
    fsync_dir(body.dir)
    set_current_run(body, run.run_id)
    return run


def read_request(run: Run) -> dict:
    request = _read_json(Path(run.dir, REQUEST_FILE), "request", protocol.validate_request)
    if request is None:
        raise CorruptRecord(f"run {run.run_id} has no committed request")
    return request


STATUS_FIELDS = ("schema_version", "run_id", "execution_status", "disposition", "checkpoint",
                 "receipt", "stopping_reason", "reason", "next_action")


def validate_status(obj) -> dict:
    protocol.require_fields(obj, "status", STATUS_FIELDS)
    protocol.require_version(obj["schema_version"], "status.schema_version")
    protocol.validate_run_id(obj["run_id"], "status.run_id")
    if obj["execution_status"] not in EXECUTION_STATUSES:
        fail(f"status.execution_status must be one of {', '.join(EXECUTION_STATUSES)}")
    if obj["disposition"] is not None and obj["disposition"] not in protocol.DISPOSITIONS:
        fail(f"status.disposition must be null or one of {', '.join(protocol.DISPOSITIONS)}")
    if obj["checkpoint"] is not None:
        protocol.validate_checkpoint(obj["checkpoint"], "status.checkpoint")
    receipt = obj["receipt"]
    if receipt is not None and (isinstance(receipt, bool) or not isinstance(receipt, int)
                                or receipt < 1):
        fail("status.receipt must be null or a journal sequence number")
    if obj["stopping_reason"] is not None:
        protocol.require_text(obj["stopping_reason"], "status.stopping_reason")
    protocol.require_text(obj["reason"], "status.reason")
    protocol.require_text(obj["next_action"], "status.next_action")
    if obj["execution_status"] == "returned" and obj["disposition"] is None:
        fail("status.disposition is required for a returned run")
    if obj["disposition"] is not None and (obj["checkpoint"] is None or receipt is None):
        fail("status with a disposition must reference its checkpoint and receipt")
    return obj


def write_status(run: Run, status: Mapping) -> None:
    status = validate_status(dict(status))
    if status["run_id"] != run.run_id:
        raise StateError(f"status belongs to run {status['run_id']}, not {run.run_id}")
    replace_atomic(Path(run.dir, STATUS_FILE), protocol.dumps(status))


def read_status(run: Run) -> dict | None:
    return _read_json(Path(run.dir, STATUS_FILE), "status", validate_status)


# Invocations and journal ---------------------------------------------------

def write_invocation(run: Run, invocation: protocol.PreparedInvocation) -> None:
    """Commit a prepared invocation once, inside this run's operational directory."""
    expected = protocol.invocation_dir(run.body.dir, run.run_id, invocation.invocation_id)
    if invocation.run_id != run.run_id or invocation.invocation_dir != str(expected):
        raise StateError("prepared invocation does not belong to this run's operational directory")
    ensure_private_dir(expected, run.body.git_dir)
    write_immutable(expected / protocol.INVOCATION_FILE, invocation.document)


def read_invocation(run: Run, invocation_id: str) -> protocol.PreparedInvocation | None:
    path = protocol.invocation_dir(run.body.dir, run.run_id, invocation_id) / protocol.INVOCATION_FILE
    return _read_json(path, "invocation", lambda obj: protocol.parse_invocation(protocol.dumps(obj)))


def _nullable(value, where, check):
    return None if value is None else check(value, where)


def validate_entry(obj, *, stored: bool = False) -> dict:
    """Validate one journal entry; `stored` entries carry their sequence number."""
    if not isinstance(obj, dict):
        fail("journal entry must be an object")
    kind = obj.get("type")
    extra = ("seq",) if stored else ()
    if kind == "reservation":
        protocol.require_fields(obj, "reservation", ("type", "invocation_id", "kind",
                                                     *extra), ("reconciles", "reserved_seconds"))
        if obj["kind"] not in protocol.ATTEMPT_KINDS:
            fail("reservation.kind must be advance or reconcile")
        if "reserved_seconds" in obj:
            protocol.require_seconds(obj["reserved_seconds"], "reservation.reserved_seconds")
        protocol.require_uuid(obj["invocation_id"], "reservation.invocation_id")
        if obj["kind"] == "reconcile":
            if "reconciles" not in obj:
                fail("a reconcile reservation names the attempt it reconciles (reconciles)")
            target = protocol.require_fields(obj["reconciles"], "reservation.reconciles",
                                             ("run_id", "invocation_id"))
            protocol.validate_run_id(target["run_id"], "reservation.reconciles.run_id")
            protocol.require_uuid(target["invocation_id"], "reservation.reconciles.invocation_id")
        elif "reconciles" in obj:
            fail("only a reconcile reservation names a reconciled attempt")
    elif kind == "carry":
        protocol.require_fields(obj, "carry", ("type", "run_id", "invocation_id", "kind", "receipt",
                                               *extra))
        protocol.validate_run_id(obj["run_id"], "carry.run_id")
        protocol.require_uuid(obj["invocation_id"], "carry.invocation_id")
        if obj["kind"] not in protocol.ATTEMPT_KINDS:
            fail("carry.kind must be advance or reconcile")
        receipt = obj["receipt"]
        if isinstance(receipt, bool) or not isinstance(receipt, int) or receipt < 1:
            fail("carry.receipt must be the carried attempt's receipt sequence number")
    elif kind == "charge":
        protocol.require_fields(obj, "charge", ("type", "invocation_id", "seconds", "basis", *extra))
        _nullable(obj["invocation_id"], "charge.invocation_id", protocol.require_uuid)
        seconds = obj["seconds"]
        if seconds != 0:
            protocol.require_seconds(seconds, "charge.seconds")
        elif isinstance(seconds, bool):
            fail("charge.seconds must be a nonnegative finite number")
        if obj["basis"] not in ("measured", "unknown"):
            fail("charge.basis must be measured or unknown")
    elif kind == "receipt":
        protocol.require_fields(obj, "receipt", (
            "type", "invocation_id", "kind", "outcome", "disposition", "checkpoint", "snapshot",
            "result", "reason", "next_action", *extra))
        protocol.require_uuid(obj["invocation_id"], "receipt.invocation_id")
        if obj["kind"] not in protocol.ATTEMPT_KINDS:
            fail("receipt.kind must be advance or reconcile")
        protocol.require_text(obj["reason"], "receipt.reason")
        protocol.require_text(obj["next_action"], "receipt.next_action")
        returned = (obj["disposition"], obj["checkpoint"], obj["snapshot"], obj["result"])
        if obj["outcome"] == "returned":
            if obj["disposition"] not in protocol.DISPOSITIONS:
                fail("receipt.disposition must be one of the four dispositions")
            protocol.validate_checkpoint(obj["checkpoint"], "receipt.checkpoint")
            protocol.require_path(obj["snapshot"], "receipt.snapshot")
            if not isinstance(obj["result"], dict):
                fail("receipt.result must be the accepted result object")
            protocol.validate_questions(obj["result"].get("questions"), "receipt.result.questions")
        elif obj["outcome"] == "failed":
            if any(value is not None for value in returned):
                fail("a failed receipt carries no disposition, checkpoint, snapshot or result")
        else:
            fail("receipt.outcome must be returned or failed")
    else:
        fail("journal entry type must be reservation, charge, receipt or carry")
    if stored and (isinstance(obj["seq"], bool) or not isinstance(obj["seq"], int) or obj["seq"] < 1):
        fail("journal entry seq must be a positive integer")
    return obj


def read_journal(run: Run) -> list:
    """Committed journal entries in sequence order, read-only; gaps are corruption."""
    directory = Path(run.dir, JOURNAL_DIR)
    names = sorted(entry.name for entry in _scan(directory) or ())
    entries = []
    for name in names:
        match = JOURNAL_NAME.fullmatch(name)
        if not match:
            continue
        seq = int(match.group(1))
        if seq != len(entries) + 1:
            raise CorruptRecord(f"journal of run {run.run_id} has a gap before entry {seq}")
        entry = _read_json(directory / name, "journal entry",
                           lambda obj: validate_entry(obj, stored=True))
        if entry is None or entry["seq"] != seq:
            raise CorruptRecord(f"journal entry {name} does not match its sequence number")
        entries.append(entry)
    return entries


def journal_path(run: Run, seq: int) -> Path:
    """Absolute path of a committed journal entry (a receipt's durable reference)."""
    return Path(run.dir, JOURNAL_DIR, f"{seq:08d}.json")


def append_journal(run: Run, entry: Mapping) -> int:
    """Append one immutable entry; returns its sequence number."""
    entry = validate_entry(dict(entry))
    seq = len(read_journal(run)) + 1
    ensure_private_dir(Path(run.dir, JOURNAL_DIR), run.body.git_dir)
    write_immutable(journal_path(run, seq), protocol.dumps(dict(entry, seq=seq)))
    return seq


def receipt_for(entries: Sequence[Mapping], invocation_id: str) -> dict | None:
    """The receipt committed for an invocation, if any (at most one exists)."""
    for entry in entries:
        if entry["type"] == "receipt" and entry["invocation_id"] == invocation_id:
            return dict(entry)
    return None


def _own_invocation(run: Run, invocation: protocol.PreparedInvocation) -> None:
    expected = protocol.invocation_dir(run.body.dir, run.run_id, invocation.invocation_id)
    if invocation.run_id != run.run_id or invocation.invocation_dir != str(expected):
        raise StateError(f"invocation {invocation.invocation_id} belongs to run "
                         f"{invocation.run_id}, not this run {run.run_id}")


def _commit_receipt(run: Run, entry: dict) -> int:
    """Append a receipt once; a byte-identical retry returns the committed sequence."""
    existing = receipt_for(read_journal(run), entry["invocation_id"])
    if existing is not None:
        existing.pop("seq")
        if existing == entry:
            return receipt_for(read_journal(run), entry["invocation_id"])["seq"]
        raise StateError(f"invocation {entry['invocation_id']} already has a {existing['outcome']} "
                         "receipt; an invocation has at most one receipt")
    return append_journal(run, entry)


def record_returned(run: Run, invocation: protocol.PreparedInvocation,
                    accepted: protocol.AcceptedResult) -> int:
    """Store the checkpoint snapshot and an immutable returned receipt (retry-safe)."""
    _own_invocation(run, invocation)
    result = accepted.data()
    if (result["run_id"], result["invocation_id"]) != (run.run_id, invocation.invocation_id):
        raise StateError(f"accepted result is for invocation {result['invocation_id']}, not "
                         f"invocation {invocation.invocation_id}")
    directory = Path(invocation.invocation_dir)
    entry = {
        "type": "receipt", "invocation_id": invocation.invocation_id, "kind": invocation.kind,
        "outcome": "returned", "disposition": accepted.disposition,
        "checkpoint": result["checkpoint"],
        "snapshot": os.path.relpath(directory / SNAPSHOT_FILE, run.dir), "result": result,
        "reason": result["reason"], "next_action": result["next_action"]}
    existing = receipt_for(read_journal(run), invocation.invocation_id)
    if existing is None:
        ensure_private_dir(directory, run.body.git_dir)
        try:
            write_immutable(directory / SNAPSHOT_FILE, accepted.record_bytes)
        except FileExistsError:
            if read_committed(directory / SNAPSHOT_FILE) != accepted.record_bytes:
                raise StateError(f"a different record snapshot is already committed for "
                                 f"invocation {invocation.invocation_id}") from None
    return _commit_receipt(run, validate_entry(entry))


def record_failed(run: Run, invocation: protocol.PreparedInvocation, reason: str,
                  next_action: str) -> int:
    """Store an immutable receipt for an attempt without a usable associated result."""
    _own_invocation(run, invocation)
    return _commit_receipt(run, validate_entry({
        "type": "receipt", "invocation_id": invocation.invocation_id, "kind": invocation.kind,
        "outcome": "failed", "disposition": None, "checkpoint": None, "snapshot": None,
        "result": None, "reason": reason, "next_action": next_action}))


# Pending answers and execution overrides -----------------------------------

ANSWERS_FILE = "answers.json"
EXECUTION_FILE = "execution.json"


def _validate_pending_answers(obj) -> dict:
    protocol.require_fields(obj, "pending answers", ("schema_version", "answers", "acknowledged_by"))
    protocol.require_version(obj["schema_version"], "pending answers.schema_version")
    protocol.validate_answer_list(obj["answers"], "pending answers.answers")
    _nullable(obj["acknowledged_by"], "pending answers.acknowledged_by", protocol.require_uuid)
    return obj


def write_pending_answers(run: Run, answers: Sequence[Mapping]) -> None:
    """Preserve answers until a valid associated result acknowledges them."""
    doc = {"schema_version": 1, "answers": [dict(answer) for answer in answers],
           "acknowledged_by": None}
    replace_atomic(Path(run.dir, ANSWERS_FILE), protocol.dumps(_validate_pending_answers(doc)))


def read_pending_answers(run: Run) -> list:
    doc = _read_json(Path(run.dir, ANSWERS_FILE), "pending answers", _validate_pending_answers)
    return [] if doc is None else doc["answers"]


def clear_pending_answers(run: Run, invocation_id: str) -> None:
    doc = {"schema_version": 1, "answers": [], "acknowledged_by": invocation_id}
    replace_atomic(Path(run.dir, ANSWERS_FILE), protocol.dumps(_validate_pending_answers(doc)))


def _validate_execution_file(obj) -> dict:
    protocol.require_fields(obj, "execution override", ("schema_version", "execution"))
    protocol.require_version(obj["schema_version"], "execution override.schema_version")
    return protocol.validate_execution(obj["execution"], "execution override.execution")


def write_execution(run: Run, execution: Mapping) -> dict:
    """Record an explicit backend/model/settings change; authority and limits are untouched."""
    doc = {"schema_version": 1, "execution": protocol.validate_execution(dict(execution))}
    replace_atomic(Path(run.dir, EXECUTION_FILE), protocol.dumps(doc))
    return doc["execution"]


def read_execution(run: Run) -> dict | None:
    return _read_json(Path(run.dir, EXECUTION_FILE), "execution override", _validate_execution_file)


def effective_request(run: Run) -> protocol.Request:
    """The run's immutable request with any recorded execution override applied."""
    doc = read_request(run)
    override = read_execution(run)
    if override is not None:
        doc = dict(doc, execution=override)
    return protocol.Request(workspace=doc["workspace"], git_dir=run.body.git_dir, body=doc["body"],
                            record=doc["record"], document=protocol.dumps(doc))


def compute_allowance(limits: Mapping, entries: Sequence[Mapping]) -> protocol.Allowance:
    """Derive remaining allowance from durable reservations and charges.

    Every reservation consumes an invocation, including failed spawns and
    reconciliation. An unsettled reservation is charged its reserved seconds;
    charges for a reserved invocation replace that conservative amount and
    unattributed charges (supervision, worker draining) add to it.
    """
    reserved, charged, extra = {}, {}, 0.0
    for entry in entries:
        entry = validate_entry({key: value for key, value in entry.items() if key != "seq"})
        invocation = entry.get("invocation_id")
        if entry["type"] == "reservation":
            if invocation in reserved:
                raise CorruptRecord(f"invocation {invocation} is reserved more than once")
            reserved[invocation] = entry["reserved_seconds"]
        elif entry["type"] == "charge":
            if invocation in reserved:
                charged[invocation] = charged.get(invocation, 0) + entry["seconds"]
            else:
                extra += entry["seconds"]
    used_seconds = sum(charged.get(key, value) for key, value in reserved.items()) + extra
    remaining_seconds = max(0, limits["total_seconds"] - used_seconds)
    return protocol.Allowance(
        used_invocations=len(reserved), used_seconds=used_seconds,
        remaining_invocations=max(0, limits["max_invocations"] - len(reserved)),
        remaining_seconds=remaining_seconds,
        invocation_seconds=min(limits["invocation_seconds"], remaining_seconds))


# Inspection helpers --------------------------------------------------------

def list_temporaries(body: Body) -> list:
    """Retained incomplete temporaries, relative to the Git directory, read-only."""
    top = _scan(weforge_dir(body))
    if top is None:
        return []
    found = [str(Path(entry.path).relative_to(body.git_dir)) for entry in top
             if entry.name.startswith(TEMP_PREFIX)]

    def walk_error(exc):
        if not isinstance(exc, FileNotFoundError):
            raise _unreadable(exc.filename, exc)

    for directory, dirs, names in os.walk(body.dir, onerror=walk_error):
        # A temporary directory (an unpublished staged run) is reported whole, not entered.
        found.extend(str(Path(directory, name).relative_to(body.git_dir)) for name in [*dirs, *names]
                     if name.startswith(TEMP_PREFIX))
        dirs[:] = [name for name in dirs if not name.startswith(TEMP_PREFIX)]
    return sorted(found)


def next_command(program: str, run: Run, status: Mapping | None, *,
                 spent: bool = False) -> list | None:
    """The exact runner command that follows a recorded status, or None.

    `spent`: the run's unresolved attempt has used its single reconciliation, so
    only an explicit new run (which carries it) can proceed.
    """
    identity = ["--workspace", run.body.workspace, "--body", run.body.body, "--run", run.run_id]
    resume = [program, "resume", *identity]
    start = [program, "start", "--request", str(Path(run.dir, REQUEST_FILE))]
    if status is None:
        return resume
    execution, disposition = status["execution_status"], status["disposition"]
    if spent and execution in ("stopped", "failed", "exhausted"):
        return start
    if execution == "returned":
        if disposition == "fulfilled":
            return None
        if disposition == "await-decision":
            return [*resume, "--answers", "ANSWERS.json"]
        return resume
    if execution in ("prepared", "stopped", "failed"):
        return resume
    if execution == "exhausted":
        return start
    return None
