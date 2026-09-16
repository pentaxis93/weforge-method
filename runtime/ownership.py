"""Body ownership: permanent locks, platform preflight, process identities,
identity-checked signalling, durable ownership barriers, native worker handles
and the durable stop flag.

Locks are permanent inodes: never removed or recreated, and a lock file's
existence never means it is held.

    <git-dir>/weforge/registry.lock                       serializes body registration
    <git-dir>/weforge/runs/<body-key>/body.lock           one supervisor per body per run segment
    <git-dir>/weforge/runs/<body-key>/<run>/control.lock  stop flag versus launch (short)
    <git-dir>/weforge/runs/<body-key>/<run>/stop.json     durable stop flag (replaced)
    <git-dir>/weforge/runs/<body-key>/barriers/<id>.json  ownership barriers (replaced)

A barrier records a coordinator, managed worker or native worker before it can
act. A free kernel lock never clears one: only a definite observation (the gate
was never released, or the recorded process group is gone) or handle-specific
terminal evidence settles it. Observation errors are `unknown`, never `exited`.
A launched process barrier also records its supervised deadline (CLOCK_MONOTONIC
on the recorded boot) and termination grace. On the cold path, an orphaned group
whose verified leader is still present after that deadline plus grace is
terminated through per-process pidfds (terminate_orphan); before it, it blocks.

Enforcement targets Linux on a local filesystem with flock and readable /proc.
"""
from __future__ import annotations

from dataclasses import dataclass, field
import fcntl
import hashlib
import os
from pathlib import Path
import math
import re
import select
import signal
import stat
import subprocess
import sys
import textwrap
import time
import uuid
from typing import Mapping

from . import protocol, state
from .protocol import ProtocolError, fail
from .state import CorruptRecord, StateError

BODY_LOCK = "body.lock"
CONTROL_LOCK = "control.lock"
STOP_FILE = "stop.json"
BARRIERS_DIR = "barriers"
BOOT_ID_PATH = "/proc/sys/kernel/random/boot_id"
MOUNTINFO_PATH = "/proc/self/mountinfo"
LOCAL_FILESYSTEMS = frozenset({"bcachefs", "btrfs", "ext2", "ext3", "ext4", "f2fs", "jfs",
                               "nilfs2", "overlay", "ramfs", "reiserfs", "tmpfs", "xfs", "zfs"})
POLL_SECONDS = 0.01
KILL_WAIT_SECONDS = 5.0


class OwnershipError(StateError):
    """Ownership cannot be established or changed as requested."""


class LockBusy(OwnershipError):
    """A lock is held by another participant."""


class Unsupported(OwnershipError):
    """The platform, filesystem or lock semantics cannot enforce ownership."""


class ObservationError(OwnershipError):
    """A process could not be observed; its state is unknown."""


# Permanent locks -----------------------------------------------------------

class PermanentLock:
    """An exclusive flock on a permanent inode."""

    def __init__(self, path: str | Path, base: str | Path):
        self.path = Path(path)
        self.base = Path(base)
        self._fd: int | None = None

    def _open(self) -> int:
        state.ensure_private_dir(self.path.parent, self.base)
        try:
            fd = os.open(self.path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW | os.O_CLOEXEC, 0o600)
        except OSError as exc:
            raise StateError(f"lock {self.path} cannot be opened as a regular file: {exc}") from None
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode):
            os.close(fd)
            raise StateError(f"lock {self.path} is not a regular file")
        if stat.S_IMODE(info.st_mode) != 0o600:
            os.fchmod(fd, 0o600)
        return fd

    def acquire(self, wait: float = 0.0) -> "PermanentLock":
        """Take the lock, waiting at most `wait` seconds; LockBusy otherwise."""
        if self._fd is not None:
            raise StateError(f"lock {self.path} is already held by this participant")
        fd = self._open()
        deadline = time.monotonic() + wait
        while True:
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except BlockingIOError:
                if time.monotonic() >= deadline:
                    os.close(fd)
                    raise LockBusy(f"{self.path} is held by another participant") from None
                time.sleep(POLL_SECONDS)
            except OSError as exc:
                os.close(fd)
                raise Unsupported(f"flock on {self.path} failed: {exc}") from None
        self._fd = fd
        return self

    def held(self) -> bool:
        return self._fd is not None

    def fileno(self) -> int:
        if self._fd is None:
            raise StateError(f"lock {self.path} is not held")
        return self._fd

    def release(self) -> None:
        if self._fd is not None:
            fd, self._fd = self._fd, None
            try:
                fcntl.flock(fd, fcntl.LOCK_UN)
            finally:
                os.close(fd)

    def detach(self) -> None:
        """Close this descriptor without unlocking; another copy keeps the lock."""
        if self._fd is not None:
            fd, self._fd = self._fd, None
            os.close(fd)

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.release()


def registry_lock(checkout: protocol.Checkout | state.Body) -> PermanentLock:
    return PermanentLock(state.registry_lock_path(checkout), checkout.git_dir)


def body_lock(body: state.Body) -> PermanentLock:
    return PermanentLock(Path(body.dir, BODY_LOCK), body.git_dir)


def control_lock(run: state.Run) -> PermanentLock:
    return PermanentLock(Path(run.dir, CONTROL_LOCK), run.body.git_dir)


def register(request: protocol.Request, wait: float = 10.0) -> state.Body:
    """Register the request's body under the checkout registry lock."""
    checkout = protocol.Checkout(request.workspace, request.git_dir)
    with registry_lock(checkout).acquire(wait):
        return state.register_body(request)


# Platform preflight --------------------------------------------------------

def boot_id() -> str:
    with open(BOOT_ID_PATH, encoding="ascii") as handle:
        value = handle.read().strip()
    if not value:
        raise OSError(f"{BOOT_ID_PATH} is empty")
    return value


def _unescape(value: str) -> str:
    return re.sub(r"\\([0-7]{3})", lambda match: chr(int(match.group(1), 8)), value)


def _under(path: str, mount: str) -> bool:
    return mount == "/" or path == mount or path.startswith(mount.rstrip("/") + "/")


def filesystem_type(path: str, mountinfo: str | None = None) -> str:
    """Filesystem type of the mount that contains `path` (longest mount prefix)."""
    text = mountinfo if mountinfo is not None else Path(MOUNTINFO_PATH).read_text()
    best, best_length = None, -1
    for line in text.splitlines():
        parts = line.split(" ")
        if "-" not in parts:
            continue
        separator = parts.index("-")
        if separator < 5 or len(parts) <= separator + 1:
            continue
        mount = _unescape(parts[4])
        if _under(path, mount) and len(mount) >= best_length:
            best, best_length = parts[separator + 1], len(mount)
    if best is None:
        raise Unsupported(f"no mount in the mount table contains {path}")
    return best


def check_local_filesystem(path: str, mountinfo: str | None = None) -> str:
    fstype = filesystem_type(path, mountinfo)
    if fstype not in LOCAL_FILESYSTEMS:
        raise Unsupported(f"{path} is on filesystem type {fstype!r}; runner ownership requires a "
                          f"local filesystem ({', '.join(sorted(LOCAL_FILESYSTEMS))})")
    return fstype


def preflight(git_dir: str, mountinfo: str | None = None) -> str:
    """Reject platforms and Git directories where ownership cannot be enforced."""
    if sys.platform != "linux":
        raise Unsupported("runner ownership requires Linux with /proc and flock; use the explicit "
                          "sequential path on this platform")
    try:
        boot_id()
        identify(os.getpid())
    except (OSError, ObservationError) as exc:
        raise Unsupported(f"/proc process identity is unavailable: {exc}") from None
    try:
        return check_local_filesystem(os.path.realpath(git_dir), mountinfo)
    except OSError as exc:
        raise Unsupported(f"the mount table is unreadable: {exc}") from None


PROBE = textwrap.dedent("""\
    import fcntl, os, sys
    fd = os.open(sys.argv[1], os.O_RDWR | os.O_NOFOLLOW)
    info = os.fstat(fd)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        print("blocked", info.st_dev, info.st_ino)
    else:
        print("acquired", info.st_dev, info.st_ino)
""")


def contention_probe(lock: PermanentLock, timeout: float = 30.0) -> None:
    """Prove with a second process that the lock this participant holds excludes it."""
    try:
        info = os.stat(lock.path)
        completed = subprocess.run([sys.executable, "-I", "-S", "-c", PROBE, str(lock.path)],
                                   capture_output=True, text=True, timeout=timeout,
                                   stdin=subprocess.DEVNULL)
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise Unsupported(f"lock contention probe could not run: {exc}") from None
    words = completed.stdout.split()
    if completed.returncode or len(words) != 3:
        raise Unsupported(f"lock contention probe failed: {completed.stderr.strip() or words}")
    if (int(words[1]), int(words[2])) != (info.st_dev, info.st_ino):
        raise Unsupported(f"lock contention probe opened a different inode than {lock.path}")
    if words[0] != "blocked":
        raise Unsupported(f"a second process acquired the lock {lock.path} while it was held; this "
                          "filesystem does not provide exclusive flock semantics")


# Process identity ----------------------------------------------------------

@dataclass(frozen=True)
class Identity:
    """Boot, PID, start time (clock ticks since boot), process group and session."""
    boot_id: str
    pid: int
    start_time: int
    pgid: int
    sid: int

    def to_json(self) -> dict:
        return {"boot_id": self.boot_id, "pid": self.pid, "start_time": self.start_time,
                "pgid": self.pgid, "sid": self.sid}

    @classmethod
    def from_json(cls, obj, where: str = "identity") -> "Identity":
        protocol.require_fields(obj, where, ("boot_id", "pid", "start_time", "pgid", "sid"))
        protocol.require_text(obj["boot_id"], f"{where}.boot_id")
        for key in ("pid", "start_time", "pgid", "sid"):
            value = obj[key]
            if isinstance(value, bool) or not isinstance(value, int) or value < (key == "pid"):
                fail(f"{where}.{key} must be a nonnegative integer")
        return cls(obj["boot_id"], obj["pid"], obj["start_time"], obj["pgid"], obj["sid"])


@dataclass(frozen=True)
class ProcStat:
    pid: int
    state: str
    ppid: int
    pgid: int
    sid: int
    start_time: int


def _read_stat(pid: int) -> str | None:
    """Raw /proc/<pid>/stat; None only when the process does not exist."""
    try:
        with open(f"/proc/{pid}/stat", "rb") as handle:
            return handle.read().decode("utf-8", "surrogateescape")
    except (FileNotFoundError, ProcessLookupError):
        return None


def _stat(pid: int) -> ProcStat | None:
    text = _read_stat(pid)
    if text is None:
        return None
    try:
        fields = text.rsplit(")", 1)[1].split()
        return ProcStat(pid, fields[0], int(fields[1]), int(fields[2]), int(fields[3]),
                        int(fields[19]))
    except (IndexError, ValueError):
        raise ObservationError(f"/proc/{pid}/stat is malformed") from None


def _proc_pids() -> list:
    return [int(name) for name in os.listdir("/proc") if name.isdigit()]


def identify(pid: int) -> Identity:
    try:
        boot = boot_id()
        info = _stat(pid)
    except OSError as exc:
        raise ObservationError(f"process {pid} cannot be observed: {exc}") from None
    if info is None:
        raise ObservationError(f"process {pid} does not exist")
    return Identity(boot, pid, info.start_time, info.pgid, info.sid)


@dataclass
class GroupObservation:
    state: str  # alive | exited | unknown
    detail: str
    members: list = field(default_factory=list)
    signals: list = field(default_factory=list)


def _members(identity: Identity) -> list:
    found = []
    for pid in _proc_pids():
        if pid == identity.pid:
            continue
        info = _stat(pid)
        if (info is not None and info.state != "Z" and info.pgid == identity.pgid
                and info.sid == identity.sid):
            found.append(pid)
    return sorted(found)


def observe_group(identity: Identity) -> GroupObservation:
    """Observe the recorded process group without assuming anything on error."""
    try:
        if boot_id() != identity.boot_id:
            return GroupObservation("exited", "the recorded boot has ended")
        leader = _stat(identity.pid)
        if leader is not None and leader.start_time != identity.start_time:
            return GroupObservation("exited", f"pid {identity.pid} now belongs to a different "
                                    "process, so the recorded process and its group are gone")
        members = _members(identity)
    except (OSError, ObservationError) as exc:
        return GroupObservation("unknown", f"process observation failed: {exc}")
    if leader is not None and leader.state != "Z":
        return GroupObservation("alive", "the recorded leader is running", members)
    if leader is None and members:
        return GroupObservation("unknown", "the recorded leader is gone but processes remain in "
                                "its process group; their identity cannot be verified", members)
    if members:
        return GroupObservation("alive", "the recorded leader exited but group members survive",
                                members)
    return GroupObservation("exited", "no process with the recorded identity or process group "
                            "remains")


def signal_group(identity: Identity, sig: int) -> bool:
    """Signal the recorded group only while its leader identity is verified."""
    try:
        if boot_id() != identity.boot_id:
            return False
        leader = _stat(identity.pid)
    except (OSError, ObservationError):
        return False
    if leader is None or (leader.start_time, leader.pgid, leader.sid) != (
            identity.start_time, identity.pgid, identity.sid):
        return False
    try:
        os.killpg(identity.pgid, sig)
    except (ProcessLookupError, PermissionError):
        return False
    return True


def await_group_exit(identity: Identity, timeout: float) -> GroupObservation:
    deadline = time.monotonic() + timeout
    while True:
        observation = observe_group(identity)
        if observation.state != "alive" or time.monotonic() >= deadline:
            return observation
        time.sleep(POLL_SECONDS * 2)


def terminate_group(identity: Identity, grace: float,
                    kill_wait: float = KILL_WAIT_SECONDS) -> GroupObservation:
    """TERM, then KILL after `grace`, the verified recorded group; never a mismatch."""
    observation, sent = observe_group(identity), []
    for sig, wait in ((signal.SIGTERM, grace), (signal.SIGKILL, kill_wait)):
        if observation.state != "alive":
            break
        if not signal_group(identity, sig):
            observation = observe_group(identity)
            break
        sent.append(sig.name)
        observation = await_group_exit(identity, wait)
    observation.signals = sent
    return observation


# Cold-path termination through pidfds ----------------------------------------

def _open_pidfd(pid: int) -> int | None:
    try:
        return os.pidfd_open(pid)
    except ProcessLookupError:
        return None


def _reaped(fd: int) -> bool:
    """The pidfd's process has been reaped, so its pid (and group ID) may be reused."""
    try:
        signal.pidfd_send_signal(fd, 0)
    except ProcessLookupError:
        return True
    return False


def _exited(fd: int) -> bool:
    """The pidfd's process has terminated (a zombie included): the pidfd polls readable.

    poll() rather than select(): a verified group can hold more pidfds than FD_SETSIZE,
    and select() rejects every descriptor at or above that limit.
    """
    poller = select.poll()
    poller.register(fd, select.POLLIN)
    return bool(poller.poll(0))


def _send(fd: int, sig: int) -> None:
    try:
        signal.pidfd_send_signal(fd, sig)
    except ProcessLookupError:
        pass


def _leader_holds(identity: Identity, fd: int) -> bool:
    """`fd` names the recorded leader, which is not yet reaped.

    The recorded leader started before `fd` was opened, so a stat that matches
    its start time, group and session after opening proves the pidfd names it;
    while it is unreaped its pid, process group and session cannot be reused.
    """
    if boot_id() != identity.boot_id:
        return False
    info = _stat(identity.pid)
    if info is None or (info.start_time, info.pgid, info.sid) != (
            identity.start_time, identity.pgid, identity.sid):
        return False
    return not _reaped(fd)


def _admit_members(identity: Identity, leader: int, held: dict) -> list:
    """Hold verified pidfds for group members not yet held; returns the new ones.

    A candidate is checked again after its pidfd is opened, then the leader is
    confirmed unreaped: the member was in the recorded group while that group
    could not have been reused.
    """
    admitted = []
    for pid in _proc_pids():
        if pid == identity.pid or pid in held:
            continue
        info = _stat(pid)
        if info is None or info.state == "Z" or (info.pgid, info.sid) != (identity.pgid,
                                                                         identity.sid):
            continue
        fd = _open_pidfd(pid)
        if fd is None:
            continue
        info = _stat(pid)
        if (info is None or (info.pgid, info.sid) != (identity.pgid, identity.sid)
                or not _leader_holds(identity, leader)):
            os.close(fd)
            continue
        held[pid] = fd
        admitted.append(fd)
    return admitted


def terminate_orphan(identity: Identity, grace: float,
                     kill_wait: float = KILL_WAIT_SECONDS) -> GroupObservation:
    """TERM, then KILL after `grace`, an orphaned recorded group (cold path).

    No parent holds an orphan's leader unreaped, so a killpg after verifying the
    leader could reach a reused group. Each process is signalled through its own
    pidfd instead, verified after opening (see _leader_holds, _admit_members).
    Nothing is signalled unless the leader is verified. Members verified while
    the leader held the group stay held, so they are killed even after the
    leader has exited and been reaped; members that appear once the leader is
    gone cannot be verified and leave the group `unknown`.
    """
    sent, held = [], {}
    leader = None
    try:
        leader = _open_pidfd(identity.pid)
        if leader is None or not _leader_holds(identity, leader):
            observation = observe_group(identity)
            observation.signals = []
            return observation
        held[identity.pid] = leader
        for sig, wait in ((signal.SIGTERM, grace), (signal.SIGKILL, kill_wait)):
            _admit_members(identity, leader, held)
            targets = [fd for fd in held.values() if not _exited(fd)]
            if not targets:
                break
            for fd in targets:
                _send(fd, sig)
            sent.append(sig.name)
            end = time.monotonic() + wait
            while not all(_exited(fd) for fd in held.values()) and time.monotonic() < end:
                time.sleep(POLL_SECONDS * 2)
                for fd in _admit_members(identity, leader, held):
                    _send(fd, sig)
    except (OSError, ObservationError, ValueError) as exc:
        return GroupObservation("unknown", f"process observation failed during termination: "
                                f"{exc}", signals=sent)
    finally:
        for fd in {*held.values(), *([leader] if leader is not None else [])}:
            os.close(fd)
    observation = observe_group(identity)
    observation.signals = sent
    return observation


# Barriers ------------------------------------------------------------------

BARRIER_TYPES = ("coordinator", "managed-worker", "native-worker")
BARRIER_STATES = {"coordinator": ("pending", "launched", "settled"),
                  "managed-worker": ("pending", "launched", "settled"),
                  "native-worker": ("pending", "registered", "settled")}
BARRIER_FIELDS = ("schema_version", "id", "type", "run_id", "invocation_id", "state", "identity",
                  "deadline", "harness", "handle", "description", "settlement")
SETTLEMENT_BASES = ("never-released", "observed-exit", "deadline-terminated", "spawn-failed",
                    "evidence")
SETTLEMENT_TEXT = ("terminal_status", "observed_by", "observation", "evidence_sha256", "source",
                   "observation_limits")
TERMINAL_STATUSES = ("completed", "failed", "cancelled", "killed")
NATIVE_LIMITS = ("A native handle's lifecycle is observed only through the supplied harness "
                 "evidence; the runner cannot query or terminate it")


def _nullable_text(value, where):
    if value is None:
        return None
    protocol.require_text(value, where)
    if protocol.CONTROL.search(value) or len(value) > 2000:
        fail(f"{where} must be single-line text of at most 2000 characters")
    return value


def _settlement(value) -> dict:
    protocol.require_fields(value, "barrier.settlement", ("basis", "detail"), SETTLEMENT_TEXT)
    if value["basis"] not in SETTLEMENT_BASES:
        fail(f"barrier.settlement.basis must be one of {', '.join(SETTLEMENT_BASES)}")
    protocol.require_text(value["detail"], "barrier.settlement.detail")
    if value["basis"] == "evidence":
        protocol.require_fields(value, "barrier.settlement", ("basis", "detail", *SETTLEMENT_TEXT))
        if value["terminal_status"] not in TERMINAL_STATUSES:
            fail("barrier.settlement.terminal_status must be a terminal status")
    for key in SETTLEMENT_TEXT:
        if key in value:
            protocol.require_text(value[key], f"barrier.settlement.{key}")
    return value


def _deadline(value) -> dict:
    protocol.require_fields(value, "barrier.deadline", ("monotonic", "grace_seconds"))
    if not protocol.finite_number(value["monotonic"]) or value["monotonic"] < 0:
        fail("barrier.deadline.monotonic must be a nonnegative finite CLOCK_MONOTONIC time")
    protocol.require_seconds(value["grace_seconds"], "barrier.deadline.grace_seconds")
    return value


def validate_barrier(obj) -> dict:
    protocol.require_fields(obj, "barrier", BARRIER_FIELDS)
    protocol.require_version(obj["schema_version"], "barrier.schema_version")
    for key in ("id", "run_id", "invocation_id"):
        protocol.require_uuid(obj[key], f"barrier.{key}")
    kind, current = obj["type"], obj["state"]
    if kind not in BARRIER_TYPES:
        fail(f"barrier.type must be one of {', '.join(BARRIER_TYPES)}")
    if current not in BARRIER_STATES[kind]:
        fail(f"barrier.state for a {kind} must be one of {', '.join(BARRIER_STATES[kind])}")
    if kind == "coordinator" and obj["id"] != obj["invocation_id"]:
        fail("a coordinator barrier is identified by its invocation ID")
    if obj["identity"] is not None:
        if kind == "native-worker":
            fail("a native worker has no local process identity")
        Identity.from_json(obj["identity"], "barrier.identity")
    if current == "launched" and obj["identity"] is None:
        fail("a launched barrier records the process identity")
    if obj["deadline"] is not None:
        if obj["identity"] is None:
            fail("a barrier records a deadline only with its process identity")
        _deadline(obj["deadline"])
    if current == "pending" and (obj["identity"] is not None or obj["handle"] is not None):
        fail("a pending barrier has no identity or handle yet")
    for key in ("harness", "handle", "description"):
        _nullable_text(obj[key], f"barrier.{key}")
    if kind != "native-worker" and obj["handle"] is not None:
        fail("only a native worker carries a harness handle")
    if current == "registered" and obj["handle"] is None:
        fail("a registered native worker carries its harness handle")
    if (current == "settled") != (obj["settlement"] is not None):
        fail("barrier.settlement is present exactly when the barrier is settled")
    if obj["settlement"] is not None:
        _settlement(obj["settlement"])
    return obj


def new_barrier(kind: str, *, run_id: str, invocation_id: str, harness: str | None = None,
                description: str | None = None) -> dict:
    return {"schema_version": 1, "type": kind, "run_id": run_id, "invocation_id": invocation_id,
            "id": invocation_id if kind == "coordinator" else str(uuid.uuid4()),
            "state": "pending", "identity": None, "deadline": None, "harness": harness,
            "handle": None, "description": description, "settlement": None}


def process_deadline(deadline: float, grace: float) -> dict:
    """A barrier deadline: CLOCK_MONOTONIC time on the recorded boot, plus the grace."""
    return {"monotonic": deadline, "grace_seconds": grace}


def deadline_remaining(doc: Mapping) -> float | None:
    """Seconds until a process barrier's recorded deadline plus grace passes on this
    boot; None without a recorded deadline or when the boot cannot be compared."""
    deadline, identity = doc["deadline"], doc["identity"]
    if deadline is None or identity is None:
        return None
    try:
        if boot_id() != identity["boot_id"]:
            return None
    except OSError:
        return None
    return deadline["monotonic"] + deadline["grace_seconds"] - time.monotonic()


def barriers_dir(body: state.Body) -> Path:
    return Path(body.dir, BARRIERS_DIR)


def _barrier_path(body: state.Body, barrier_id: str) -> Path:
    return barriers_dir(body) / f"{protocol.require_uuid(barrier_id, 'barrier id')}.json"


def write_barrier(body: state.Body, doc: Mapping) -> dict:
    doc = validate_barrier(dict(doc))
    state.ensure_private_dir(barriers_dir(body), body.git_dir)
    state.replace_atomic(_barrier_path(body, doc["id"]), protocol.dumps(doc))
    return doc


def _read_barrier_file(path: Path, barrier_id: str) -> dict | None:
    data = state.read_committed(path)
    if data is None:
        return None
    try:
        doc = validate_barrier(protocol.loads(data, "barrier"))
    except ProtocolError as exc:
        raise CorruptRecord(f"barrier {path} is malformed: {exc}") from None
    if doc["id"] != barrier_id:
        raise CorruptRecord(f"barrier {path} does not match its file name")
    return doc


def read_barrier(body: state.Body, barrier_id: str) -> dict | None:
    return _read_barrier_file(_barrier_path(body, barrier_id), barrier_id)


def list_barriers(body: state.Body) -> list:
    """All committed barriers, read-only; temporaries are ignored, anything else is corrupt."""
    directory = barriers_dir(body)
    try:
        names = sorted(os.listdir(directory))
    except FileNotFoundError:
        return []
    except OSError as exc:
        raise CorruptRecord(f"barrier directory {directory} is unreadable: {exc}") from None
    found = []
    for name in names:
        if name.startswith(state.TEMP_PREFIX):
            continue
        barrier_id = name[:-5] if name.endswith(".json") else name
        try:
            protocol.require_uuid(barrier_id, "barrier file name")
        except ProtocolError:
            raise CorruptRecord(f"unexpected file {name} in barrier directory {directory}") from None
        doc = _read_barrier_file(directory / name, barrier_id)
        if doc is not None:
            found.append(doc)
    return found


def unresolved(body: state.Body) -> list:
    return [doc for doc in list_barriers(body) if doc["state"] != "settled"]


def settle(body: state.Body, doc: Mapping, basis: str, detail: str, **extra) -> dict:
    settlement = {"basis": basis, "detail": detail, **extra}
    return write_barrier(body, dict(doc, state="settled", settlement=settlement))


def invocation_file(body: state.Body, run_id: str, invocation_id: str) -> Path:
    return protocol.invocation_dir(body.dir, run_id, invocation_id) / protocol.INVOCATION_FILE


def required_observation(body: state.Body, doc: Mapping) -> str:
    """The exact observation a blocking barrier needs before affected work."""
    if doc["type"] == "native-worker":
        path = invocation_file(body, doc["run_id"], doc["invocation_id"])
        settle_cmd = (f"weforge-run worker settle --invocation {path} --worker {doc['id']} "
                      "--evidence EVIDENCE.json")
        if doc["state"] == "pending":
            return ("Attach the native harness handle with weforge-run worker register, then run "
                    f"{settle_cmd} with that handle's terminal status observed through the harness")
        return (f"Run {settle_cmd} with the terminal status of {doc['harness']} handle "
                f"{doc['handle']} observed through the harness")
    identity = doc["identity"]
    if identity is None:
        return (f"No process identity is recorded for {doc['type']} {doc['id']}: its gate was "
                "never released, so it could not execute; the next start or resume settles it as "
                "never-released once no live supervisor holds the body")
    group = (f"process group {identity['pgid']} (leader pid {identity['pid']}, start time "
             f"{identity['start_time']}, boot {identity['boot_id']})")
    remaining = deadline_remaining(doc)
    if remaining is None:
        return f"Wait until {group} has no members, or terminate it, then retry"
    if remaining > 0:
        return (f"Wait until {group} has no members, then retry; its recorded deadline plus grace "
                f"passes in about {math.ceil(remaining)} seconds, after which the next start or "
                "resume terminates it (TERM, then KILL) without invoking a model")
    return (f"The recorded deadline plus grace of {group} has passed: the next start or resume "
            "terminates it (TERM, then KILL) without invoking a model while its leader is "
            "verified; members left after their leader is gone cannot be verified, so wait until "
            "they exit or terminate them, then retry")


@dataclass
class Resolution:
    settled: list = field(default_factory=list)
    blocked: list = field(default_factory=list)


def resolve_barriers(body: state.Body) -> Resolution:
    """Settle barriers whose ownership is definitely over; report the rest.

    Callers hold the body lock and no live supervision covers these barriers.
    A group still present after its recorded deadline plus grace is terminated
    (terminate_orphan). Local observation and cleanup only: no model or task effect.
    """
    resolution = Resolution()
    for doc in unresolved(body):
        kind = doc["type"]
        if kind == "native-worker":
            reason = (f"native worker {doc['id']} ({doc['harness']}) has no settled terminal "
                      "observation")
            resolution.blocked.append({"barrier": doc, "reason": reason, "members": [],
                                       "required": required_observation(body, doc)})
            continue
        if doc["state"] == "pending":
            resolution.settled.append(settle(
                body, doc, "never-released", "No identity was recorded, so the gate was never "
                "released and the process could not execute"))
            continue
        identity = Identity.from_json(doc["identity"])
        observation = observe_group(identity)
        remaining = deadline_remaining(doc)
        if observation.state == "alive" and remaining is not None and remaining <= 0:
            observation = terminate_orphan(identity, doc["deadline"]["grace_seconds"])
            if observation.state == "exited" and observation.signals:
                resolution.settled.append(settle(
                    body, doc, "deadline-terminated", "Terminated after its recorded deadline "
                    f"plus grace passed ({', '.join(observation.signals)}): {observation.detail}"))
                continue
        if observation.state == "exited":
            resolution.settled.append(settle(body, doc, "observed-exit", observation.detail))
        else:
            reason = f"{kind} {doc['id']} process group is {observation.state}: {observation.detail}"
            resolution.blocked.append({"barrier": doc, "reason": reason,
                                       "members": observation.members,
                                       "required": required_observation(body, doc)})
    return resolution


# Native worker handles -----------------------------------------------------

def _harness(value, where):
    return protocol.validate_body(value, where)


def register_native(body: state.Body, run_id: str, invocation_id: str, doc) -> dict:
    """Reserve a pending native worker before dispatch, or attach its harness handle."""
    protocol.require_fields(doc, "handle", ("schema_version", "harness"),
                            ("worker", "handle", "description"))
    protocol.require_version(doc["schema_version"], "handle.schema_version")
    harness = _harness(doc["harness"], "handle.harness")
    description = _nullable_text(doc.get("description"), "handle.description")
    if "worker" not in doc:
        if "handle" in doc:
            fail("a native handle attaches to a worker reserved before dispatch; reserve the "
                 "worker without a handle first")
        return write_barrier(body, new_barrier("native-worker", run_id=run_id,
                                               invocation_id=invocation_id, harness=harness,
                                               description=description))
    if "handle" not in doc:
        fail("attaching a reserved worker requires its harness handle")
    handle = _nullable_text(doc["handle"], "handle.handle")
    worker = protocol.require_uuid(doc["worker"], "handle.worker")
    existing = read_barrier(body, worker)
    if existing is None or existing["type"] != "native-worker":
        raise StateError(f"worker {worker} is not a reserved native worker of this body")
    if existing["invocation_id"] != invocation_id:
        raise StateError(f"worker {worker} was reserved by invocation {existing['invocation_id']}, "
                         f"not {invocation_id}")
    if existing["state"] != "pending":
        raise StateError(f"worker {worker} is already {existing['state']}")
    if existing["harness"] != harness:
        raise StateError(f"worker {worker} was reserved for harness {existing['harness']}")
    return write_barrier(body, dict(existing, state="registered", handle=handle,
                                    description=description or existing["description"]))


EVIDENCE_FIELDS = ("schema_version", "worker", "harness", "handle", "terminal_status",
                   "observed_by", "observation")


def settle_native(body: state.Body, invocation_id: str, worker_id: str, data: bytes,
                  source: str) -> dict:
    """Settle a registered native handle from handle-specific terminal evidence."""
    obj = protocol.loads(data, "evidence")
    protocol.require_fields(obj, "evidence", EVIDENCE_FIELDS, ("limits",))
    protocol.require_version(obj["schema_version"], "evidence.schema_version")
    protocol.require_uuid(obj["worker"], "evidence.worker")
    _harness(obj["harness"], "evidence.harness")
    for key in ("handle", "observed_by", "observation"):
        _nullable_text(obj[key], f"evidence.{key}")
    limits = _nullable_text(obj.get("limits"), "evidence.limits")
    if obj["terminal_status"] not in TERMINAL_STATUSES:
        fail(f"evidence.terminal_status must be one of {', '.join(TERMINAL_STATUSES)}; parent "
             "exit, elapsed time or a bare 'done' do not settle a native handle")
    existing = read_barrier(body, protocol.require_uuid(worker_id, "--worker"))
    if existing is None or existing["type"] != "native-worker":
        raise StateError(f"worker {worker_id} is not a registered native worker of this body")
    if existing["invocation_id"] != invocation_id:
        raise StateError(f"worker {worker_id} was registered by invocation "
                         f"{existing['invocation_id']}, not {invocation_id}")
    if existing["state"] == "pending":
        raise StateError(f"worker {worker_id} has no attached harness handle; attach it with "
                         "worker register before settling")
    if existing["state"] == "settled":
        raise StateError(f"worker {worker_id} is already settled")
    for key, expected in (("worker", worker_id), ("harness", existing["harness"]),
                          ("handle", existing["handle"])):
        if obj[key] != expected:
            fail(f"evidence.{key} {obj[key]!r} does not match the registered {expected!r}")
    return settle(body, existing, "evidence",
                  f"Terminal status {obj['terminal_status']} observed by {obj['observed_by']}",
                  terminal_status=obj["terminal_status"], observed_by=obj["observed_by"],
                  observation=obj["observation"],
                  evidence_sha256=hashlib.sha256(data).hexdigest(), source=source,
                  observation_limits=limits or NATIVE_LIMITS)


# Durable stop flag ---------------------------------------------------------

def _validate_stop(obj) -> dict:
    protocol.require_fields(obj, "stop", ("schema_version", "run_id", "requested", "reason"))
    protocol.require_version(obj["schema_version"], "stop.schema_version")
    protocol.validate_run_id(obj["run_id"], "stop.run_id")
    if not isinstance(obj["requested"], bool):
        fail("stop.requested must be a boolean")
    protocol.require_text(obj["reason"], "stop.reason")
    return obj


def read_stop(run: state.Run) -> dict | None:
    path = Path(run.dir, STOP_FILE)
    data = state.read_committed(path)
    if data is None:
        return None
    try:
        doc = _validate_stop(protocol.loads(data, "stop"))
    except ProtocolError as exc:
        raise CorruptRecord(f"stop flag {path} is malformed: {exc}") from None
    if doc["run_id"] != run.run_id:
        raise CorruptRecord(f"stop flag {path} belongs to another run")
    return doc


def stop_requested(run: state.Run) -> bool:
    doc = read_stop(run)
    return bool(doc and doc["requested"])


def _write_stop(run: state.Run, requested: bool, reason: str) -> None:
    state.replace_atomic(Path(run.dir, STOP_FILE), protocol.dumps(
        {"schema_version": 1, "run_id": run.run_id, "requested": requested, "reason": reason}))


def request_stop(run: state.Run, reason: str, wait: float = 10.0) -> None:
    """Durably record a stop under the control lock; launch checks it under the same lock."""
    with control_lock(run).acquire(wait):
        _write_stop(run, True, reason)


def clear_stop(run: state.Run, wait: float = 10.0) -> bool:
    """Explicit resume clears a recorded stop; returns whether one was cleared."""
    with control_lock(run).acquire(wait):
        if not stop_requested(run):
            return False
        _write_stop(run, False, "Cleared by explicit resume")
        return True
