"""Process supervision and the four-disposition continuation loop.

A run segment is supervised by a detached process forked from the foreground
front-end into its own session. It inherits the body lock and holds it for the
whole segment, so killing the front-end does not release a live invocation's
ownership. For every attempt the supervisor:

1. prepares the invocation (pure data), then, under the run's control lock,
   checks the durable stop flag, reserves the launch in the journal, writes the
   invocation and a pending coordinator barrier;
2. starts the adapter's LaunchSpec behind a pipe gate in a new session and
   process group, records the child's identity in the barrier, and only then
   releases the gate. Launch means gate release, so no gate is released after an
   acknowledged stop; EOF before release exits without executing anything;
3. captures stdout and stderr incrementally into bounded model-output files and
   enforces the invocation deadline, stop and output limit with monotonic time;
4. terminates the whole group (TERM, then KILL after the grace) when a limit or
   stop ends the attempt or members survive the leader, finishes managed workers,
   re-validates any submitted result after the group is gone, and records exactly
   one receipt and one final attributed charge;
5. applies the disposition: `continue` starts a fresh advance within limits;
   `await-decision`, `blocked` and `fulfilled` stop with the method's next action.
   An advance without a usable result gets its single persisted reconciliation
   (see `recovery`) unless a stop or exhausted limit comes first; a
   reconciliation without a usable result stops the run unresolved.

The local control socket serves live-invocation verification, result
submission, stop notification and worker launch, registration and settlement.
"""
from __future__ import annotations

import contextlib
from dataclasses import dataclass, field
import os
from pathlib import Path
import selectors
import signal
import subprocess
import sys
import threading
import time
import traceback
from typing import Callable, Mapping, Protocol

from . import control, ownership, protocol, recovery, state
from .protocol import ProtocolError, fail

GATE_RELEASE = b"\x01"
GATE = ("import os, sys\n"
        "fd = int(sys.argv[1])\n"
        "try:\n    gate = os.read(fd, 1)\nexcept OSError:\n    gate = b''\n"
        "if gate != b'\\x01':\n    os._exit(125)\n"
        "os.close(fd)\n"
        "try:\n    os.execvp(sys.argv[2], sys.argv[2:])\n"
        "except OSError as exc:\n"
        "    sys.stderr.write('weforge-run gate: cannot execute %s: %s\\n' % (sys.argv[2], exc))\n"
        "    os._exit(127)\n")
STDOUT_FILE = "stdout.log"
STDERR_FILE = "stderr.log"
OBSERVATION_FILE = "observation.json"
SUPERVISOR_LOG = "supervisor.log"
WORKERS_DIR = "workers"
TICK = 0.2
CONTROL_WAIT = 30.0
PUMP_DRAIN = 1.0
EXIT_OK, EXIT_OWNERSHIP, EXIT_STOPPED, EXIT_UNRESOLVED = 0, 3, 4, 5
EXIT_BY_STATUS = {"returned": EXIT_OK, "stopped": EXIT_STOPPED, "exhausted": EXIT_STOPPED,
                  "ownership-blocked": EXIT_OWNERSHIP, "failed": EXIT_UNRESOLVED}


# Adapter interface ---------------------------------------------------------

@dataclass(frozen=True)
class LaunchSpec:
    """What an adapter asks the runner to start; the runner owns supervision."""
    argv: tuple
    stdin_bytes: bytes
    cwd: str
    env: Mapping


@dataclass(frozen=True)
class HarnessObservation:
    session_id: str | None = None
    reported_model: str | None = None
    errors: tuple = ()
    supported_worker_observations: tuple = ()


@dataclass(frozen=True)
class Capabilities:
    backend: str
    worker_observations: tuple = field(default=())
    native_worker_termination: bool = False


class AdapterError(Exception):
    """An adapter cannot support the requested execution."""


class Adapter(Protocol):
    def preflight(self, execution: Mapping) -> Capabilities: ...

    def prepare(self, invocation: protocol.PreparedInvocation) -> LaunchSpec: ...

    def observe(self, events: bytes, returncode: int | None) -> HarnessObservation: ...


def check_spec(spec) -> LaunchSpec:
    if not isinstance(spec, LaunchSpec):
        raise AdapterError("the adapter did not return a LaunchSpec")
    if not spec.argv or not all(isinstance(arg, str) and arg and "\x00" not in arg
                                for arg in spec.argv):
        raise AdapterError("LaunchSpec.argv must be a nonempty list of text arguments")
    if not isinstance(spec.stdin_bytes, bytes):
        raise AdapterError("LaunchSpec.stdin_bytes must be bytes")
    if not isinstance(spec.cwd, str) or not os.path.isabs(spec.cwd) or not os.path.isdir(spec.cwd):
        raise AdapterError("LaunchSpec.cwd must be an existing absolute directory")
    if not all(isinstance(key, str) and isinstance(value, str) for key, value in spec.env.items()):
        raise AdapterError("LaunchSpec.env must map text to text")
    return spec


# Gated, supervised process groups ------------------------------------------

class Gated:
    """A child started behind a pipe gate as leader of a new session and group.

    Nothing the LaunchSpec names runs until release(); closing the gate without
    releasing it (abandon(), or this process dying) makes the child exit 125.
    Output is captured incrementally into bounded files in `directory`.
    """

    def __init__(self, spec: LaunchSpec, directory: str | Path, output_limit: int,
                 wake: threading.Event):
        self.directory = Path(directory)
        self.limit = output_limit
        self.wake = wake
        self.exited = threading.Event()
        self.overflow = threading.Event()
        self.overflow_stream = None
        self.identity: ownership.Identity | None = None
        self.released_monotonic: float | None = None
        self.captured = {"stdout": 0, "stderr": 0}
        self._stdin = bytes(spec.stdin_bytes)
        self._finish_lock = threading.Lock()
        self._finished: dict | None = None
        self._stop_pump = threading.Event()
        self._files = {}
        for name, filename in (("stdout", STDOUT_FILE), ("stderr", STDERR_FILE)):
            fd = os.open(self.directory / filename,
                         os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC, 0o600)
            os.fchmod(fd, 0o600)
            self._files[name] = fd
        read, self._gate = os.pipe()
        try:
            self.proc = subprocess.Popen(
                [sys.executable, "-I", "-S", "-c", GATE, str(read), *spec.argv],
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                cwd=spec.cwd, env=dict(spec.env), pass_fds=(read,), start_new_session=True)
        except BaseException:
            os.close(self._gate)
            self._gate = None
            for fd in self._files.values():
                os.close(fd)
            raise
        finally:
            os.close(read)
        self._waiter = threading.Thread(target=self._wait, daemon=True)
        self._waiter.start()
        self._pump = threading.Thread(target=self._pump_output, daemon=True)
        self._pump.start()

    def _wait(self) -> None:
        try:
            os.waitid(os.P_PID, self.proc.pid, os.WEXITED | os.WNOWAIT)
        except ChildProcessError:
            pass
        self.exited.set()
        self.wake.set()

    def _capture(self, name: str, chunk: bytes) -> None:
        allowed = max(0, self.limit - self.captured[name])
        view = memoryview(chunk[:allowed])
        while view:
            view = view[os.write(self._files[name], view):]
        self.captured[name] += min(allowed, len(chunk))
        if len(chunk) > allowed:
            if not self.overflow.is_set():
                self.overflow_stream = name
            self.overflow.set()
            self.wake.set()

    def _pump_output(self) -> None:
        selector = selectors.DefaultSelector()
        for name, stream in (("stdout", self.proc.stdout), ("stderr", self.proc.stderr)):
            os.set_blocking(stream.fileno(), False)
            selector.register(stream.fileno(), selectors.EVENT_READ, name)
        drain_until = None
        try:
            while selector.get_map():
                if self._stop_pump.is_set():
                    drain_until = drain_until or time.monotonic() + PUMP_DRAIN
                    if time.monotonic() > drain_until:
                        break
                events = selector.select(TICK / 2)
                if not events and self._stop_pump.is_set():
                    break
                for key, _ in events:
                    try:
                        chunk = os.read(key.fd, 65536)
                    except BlockingIOError:
                        continue
                    except OSError:
                        chunk = b""
                    if not chunk:
                        selector.unregister(key.fd)
                        continue
                    self._capture(key.data, chunk)
        finally:
            selector.close()

    def identify(self) -> ownership.Identity:
        identity = ownership.identify(self.proc.pid)
        if identity.pgid != self.proc.pid or identity.sid != self.proc.pid:
            raise ownership.ObservationError(f"gated child {self.proc.pid} does not lead its own "
                                             "session and process group")
        self.identity = identity
        return identity

    def release(self) -> None:
        """Let the gated child execute the LaunchSpec (the launch)."""
        os.write(self._gate, GATE_RELEASE)
        os.close(self._gate)
        self._gate = None
        self.released_monotonic = time.monotonic()
        threading.Thread(target=self._feed, daemon=True).start()

    def _feed(self) -> None:
        try:
            if self._stdin:
                self.proc.stdin.write(self._stdin)
            self.proc.stdin.close()
        except (OSError, ValueError):
            pass

    def _feed_stdin_closed(self) -> None:
        try:
            self.proc.stdin.close()
        except (OSError, ValueError):
            pass

    def abandon(self) -> None:
        """Close the gate unreleased: the child exits without executing."""
        if self._gate is not None:
            os.close(self._gate)
            self._gate = None

    def finish(self, *, terminate: bool, grace: float) -> dict:
        """Make sure the whole group is gone (terminating if asked or if members
        survive the leader), reap the leader and stop output capture. Idempotent."""
        with self._finish_lock:
            if self._finished is not None:
                return self._finished
            self.abandon()
            if self.identity is None:
                self.exited.wait(ownership.KILL_WAIT_SECONDS)
                observation = ownership.GroupObservation(
                    "exited" if self.exited.is_set() else "unknown",
                    "the gate was never released" if self.exited.is_set()
                    else "the unreleased child did not exit after its gate closed")
            elif terminate:
                observation = ownership.terminate_group(self.identity, grace)
            else:
                observation = ownership.observe_group(self.identity)
                if observation.state == "alive":
                    observation = ownership.terminate_group(self.identity, grace)
            returncode = None
            if self.exited.wait(ownership.KILL_WAIT_SECONDS if observation.state == "exited" else 0):
                try:
                    returncode = self.proc.wait(timeout=ownership.KILL_WAIT_SECONDS)
                except subprocess.TimeoutExpired:
                    returncode = None
            if self.released_monotonic is None:
                self._feed_stdin_closed()
            self._stop_pump.set()
            self._pump.join(ownership.KILL_WAIT_SECONDS)
            if not self._pump.is_alive():
                for stream in (self.proc.stdout, self.proc.stderr):
                    stream.close()
                for fd in self._files.values():
                    os.close(fd)
            self._finished = {
                "group": observation.state, "detail": observation.detail,
                "members": observation.members, "signals": observation.signals,
                "returncode": returncode, "stdout_bytes": self.captured["stdout"],
                "stderr_bytes": self.captured["stderr"], "overflow": self.overflow.is_set(),
                "overflow_stream": self.overflow_stream}
            return self._finished


# Worker requests ------------------------------------------------------------

def _env(value, where) -> dict:
    if not isinstance(value, dict):
        fail(f"{where} must be an object mapping names to text")
    for key, item in value.items():
        if not key or "=" in key or "\x00" in key or not isinstance(item, str) or "\x00" in item:
            fail(f"{where} has an invalid environment entry {key!r}")
    return dict(value)


def validate_worker_request(obj, workspace: str) -> dict:
    """WORKER.json: an argv list, never a shell string, supervised as its own group."""
    protocol.require_fields(obj, "worker request", ("schema_version", "argv"),
                            ("cwd", "stdin", "seconds", "env"))
    protocol.require_version(obj["schema_version"], "worker request.schema_version")
    argv = obj["argv"]
    if not isinstance(argv, list) or not argv or not all(
            isinstance(arg, str) and arg and "\x00" not in arg for arg in argv):
        fail("worker request.argv must be a nonempty list of text arguments")
    cwd = protocol.require_path(obj.get("cwd", workspace), "worker request.cwd")
    if not os.path.isabs(cwd) or not os.path.isdir(cwd):
        fail("worker request.cwd must be an existing absolute directory")
    stdin = obj.get("stdin", "")
    if not isinstance(stdin, str):
        fail("worker request.stdin must be text")
    doc = {"argv": argv, "cwd": cwd, "stdin": stdin, "env": _env(obj.get("env", {}), "worker request.env")}
    if "seconds" in obj:
        doc["seconds"] = protocol.require_seconds(obj["seconds"], "worker request.seconds")
    return doc


class ManagedWorker:
    """A worker launched through the runner in its own supervised group."""

    def __init__(self, segment: "Segment", barrier: dict, gated: Gated, deadline: float,
                 wake: threading.Event):
        self.segment, self.barrier, self.gated = segment, barrier, gated
        self.deadline, self.wake = deadline, wake
        self.closing = threading.Event()
        self._lock = threading.Lock()
        self.result: dict | None = None

    def wait(self) -> str:
        while True:
            if self.closing.is_set():
                return "coordinator-ended"
            if self.gated.exited.is_set():
                return "exited"
            if self.segment.stop_event.is_set():
                return "stopped"
            if self.gated.overflow.is_set():
                return "output-limit"
            remaining = self.deadline - time.monotonic()
            if remaining <= 0:
                return "timeout"
            self.wake.wait(min(remaining, TICK))
            self.wake.clear()

    def finish(self, terminate: bool) -> dict:
        with self._lock:
            if self.result is None:
                result = self.gated.finish(terminate=terminate,
                                           grace=self.segment.limits["grace_seconds"])
                if result["group"] == "exited":
                    self.barrier = ownership.settle(self.segment.body, self.barrier,
                                                    "observed-exit", result["detail"])
                self.result = dict(result, worker=self.barrier["id"])
            return self.result

    def close(self) -> dict:
        """The coordinator ended: finish or terminate this worker before any handoff."""
        self.closing.set()
        self.wake.set()
        return self.finish(terminate=True)


# Status, next actions and the cold path --------------------------------------

def write_status(run: state.Run, execution: str, *, reason: str, next_action: str,
                 stopping_reason: str | None = None) -> dict:
    """Replace the run status, deriving disposition and checkpoint from receipts."""
    entries = state.read_journal(run)
    receipts = [entry for entry in entries if entry["type"] == "receipt"]
    returned = [entry for entry in receipts if entry["outcome"] == "returned"]
    last = receipts[-1] if receipts else None
    status = {"schema_version": 1, "run_id": run.run_id, "execution_status": execution,
              "disposition": last["disposition"] if last and last["outcome"] == "returned" else None,
              "checkpoint": returned[-1]["checkpoint"] if returned else None,
              "receipt": last["seq"] if last else None, "stopping_reason": stopping_reason,
              "reason": reason, "next_action": next_action}
    state.write_status(run, status)
    return status


def resume_command(program: str, run: state.Run) -> str:
    return (f"{program} resume --workspace {run.body.workspace} --body {run.body.body} "
            f"--run {run.run_id}")


def start_command(program: str, run: state.Run) -> list:
    """The explicit new start that carries this run's unresolved facts."""
    return [program, "start", "--request", str(Path(run.dir, state.REQUEST_FILE))]


def stop_command(program: str, run: state.Run) -> list:
    """The explicit stop of this run."""
    return [program, "stop", "--workspace", run.body.workspace, "--body", run.body.body,
            "--run", run.run_id]


def _detached_outcome(run: state.Run, command: str, program: str) -> dict:
    """What an interrupted front-end reports; the supervised run is untouched."""
    stop = stop_command(program, run)
    return {"schema_version": 1, "command": command, "outcome": "detached",
            "run_id": run.run_id, "execution_status": None, "disposition": None,
            "reason": f"This front-end was interrupted and detached; the supervisor of run "
                      f"{run.run_id} keeps running in its own session, still owns the body and "
                      "will record the segment's outcome",
            "next_action": "Inspect the run for its outcome, or end it explicitly with "
                           + " ".join(stop),
            "next_command": stop}


def returned_next_action(program: str, run: state.Run, disposition: str, result: Mapping) -> str:
    """The next action after a returned disposition."""
    if disposition == "await-decision":
        return ("Answer the saved questions by ID in ANSWERS.json, then run "
                f"{resume_command(program, run)} --answers ANSWERS.json")
    if disposition == "blocked":
        return (f"{result['next_action']}; once the prerequisite holds, run "
                f"{resume_command(program, run)}")
    if disposition == "continue":
        return (f"Resume with {resume_command(program, run)} to continue with a fresh advance "
                "within the remaining allowance")
    return result["next_action"]


def pending_next_action(program: str, run: state.Run, pending: recovery.Unresolved) -> str:
    if pending.spent:
        return (f"Attempt {pending.invocation_id} has no usable result and this run's single "
                "reconciliation is spent; resume never reconciles it again or retries its work. "
                "Inspect its preserved outputs and records, then start a new run with fresh finite "
                "allowance, which first reconciles it: " + " ".join(start_command(program, run)))
    return (f"Attempt {pending.invocation_id} has no usable result; "
            f"{resume_command(program, run)} launches its single reconciliation within the "
            "remaining allowance")


def stopped_next_action(program: str, run: state.Run,
                        pending: recovery.Unresolved | None) -> str:
    if pending is None:
        return f"Resume explicitly with {resume_command(program, run)} to clear the stop"
    if pending.spent:
        return pending_next_action(program, run, pending)
    return (f"Resume explicitly with {resume_command(program, run)} to clear the stop; the resumed "
            f"run first launches the single reconciliation of attempt {pending.invocation_id}, "
            "which has no usable result")


def exhausted_next_action(program: str, run: state.Run,
                          pending: recovery.Unresolved | None) -> str:
    carried = ("" if pending is None else f"; the new run first reconciles attempt "
               f"{pending.invocation_id}, which has no usable result")
    return ("Start a new run with fresh finite allowance: "
            + " ".join(start_command(program, run)) + carried)


def failed_receipt_next_action(kind: str, used: bool) -> str:
    """A failed receipt's next action; `used`: the run's reconciliation is already spent."""
    if kind == "reconcile":
        return ("A reconciliation without a usable result is never reconciled again; the run "
                "stops unresolved and only an explicit new run carries these facts")
    if used:
        return ("This run already used its single reconciliation since its last independently "
                "successful advance; the run stops unresolved and only an explicit new run "
                "carries these facts")
    return ("Its single reconciliation follows within the remaining allowance unless a stop or "
            "limit ends the run first")


def unresolved_reason(run: state.Run, entries, pending: recovery.Unresolved) -> str:
    detail = ""
    if not pending.carried and pending.receipt is not None:
        detail = f": {entries[pending.receipt - 1]['reason']}"
    return (f"{'Reconciliation' if pending.kind == 'reconcile' else 'Attempt'} "
            f"{pending.invocation_id} of run {pending.run_id} ended without a usable associated "
            f"result{detail}")


ORPHAN_REASON = ("The supervisor ended before settling this attempt; its outcome was not "
                 "observed")


def settled_status(run: state.Run, program: str) -> dict:
    """The status a run's committed records imply once nothing of it is running.

    Pure: it writes nothing. The precedence is the continuation loop's: a returned
    verdict, then a recorded stop, then exhausted limits, then an unresolved
    attempt. The cold path writes this over a status left stale at `running` by a
    supervisor that died before recording its own; inspection presents it.
    """
    entries = state.read_journal(run)
    receipts = [entry for entry in entries if entry["type"] == "receipt"]
    last = receipts[-1] if receipts else None
    pending = recovery.unresolved_attempt(run.run_id, entries)
    if last is not None and last["outcome"] == "returned" and last["disposition"] != "continue":
        return {"execution": "returned", "stopping_reason": None,
                "reason": f"The method returned {last['disposition']}: {last['reason']}",
                "next_action": returned_next_action(program, run, last["disposition"],
                                                    last["result"])}
    if ownership.stop_requested(run):
        return {"execution": "stopped", "stopping_reason": "Stop requested",
                "reason": "A stop is recorded for this run; no further invocation is launched",
                "next_action": stopped_next_action(program, run, pending)}
    allowance = state.compute_allowance(state.read_request(run)["limits"], entries)
    if allowance.remaining_invocations < 1 or allowance.remaining_seconds <= 0:
        stopping = ("the invocation count limit is exhausted" if allowance.remaining_invocations < 1
                    else "the total execution time limit is exhausted")
        return {"execution": "exhausted", "stopping_reason": stopping,
                "reason": f"The run's finite allowance is exhausted: {stopping}; no further "
                          "invocation or reconciliation is launched",
                "next_action": exhausted_next_action(program, run, pending)}
    if pending is not None:
        return {"execution": "failed", "stopping_reason": None,
                "reason": unresolved_reason(run, entries, pending),
                "next_action": pending_next_action(program, run, pending)}
    if last is not None:
        return {"execution": "returned", "stopping_reason": None,
                "reason": f"The method returned continue: {last['reason']}",
                "next_action": returned_next_action(program, run, "continue", last["result"])}
    prepared = state.prepared_status(run.run_id)
    return {"execution": "prepared", "stopping_reason": None, "reason": prepared["reason"],
            "next_action": prepared["next_action"]}


def recover(body: state.Body, program: str = "weforge-run") -> list:
    """Cold path before a new segment (callers hold the body lock).

    Settles barriers whose ownership is definitely over (terminating orphaned
    groups past their recorded deadline plus grace), records orphaned attempts
    (reserved, no receipt, no blocking barrier) as failed without charging them
    (their reservation stays charged at its reserved maximum) and returns the
    barriers that still block affected work. A run keeps its recorded status while any
    attempt of it is unsettled or any barrier of it still blocks. Nothing invokes a model.
    """
    resolution = ownership.resolve_barriers(body)
    blocked = {item["barrier"]["invocation_id"] for item in resolution.blocked}
    blocked_runs = {item["barrier"]["run_id"] for item in resolution.blocked}
    runs = set(state.list_runs(body))
    candidates = {doc["run_id"] for doc in resolution.settled if doc["type"] == "coordinator"}
    current = state.current_run_id(body)
    if current:
        candidates.add(current)
    for run_id in sorted(candidates & runs):
        run = state.Run(body, run_id)
        entries = state.read_journal(run)
        orphans = [entry for entry in entries if entry["type"] == "reservation"
                   and state.receipt_for(entries, entry["invocation_id"]) is None
                   and entry["invocation_id"] not in blocked]
        for entry in orphans:
            next_action = failed_receipt_next_action(entry["kind"], recovery.recovery_used(entries))
            invocation = state.read_invocation(run, entry["invocation_id"])
            if invocation is not None:
                state.record_failed(run, invocation, ORPHAN_REASON, next_action)
            else:
                state.append_journal(run, {
                    "type": "receipt", "invocation_id": entry["invocation_id"],
                    "kind": entry["kind"], "outcome": "failed", "disposition": None,
                    "checkpoint": None, "snapshot": None, "result": None,
                    "reason": ORPHAN_REASON + " (no invocation was committed)",
                    "next_action": next_action})
        entries = state.read_journal(run)
        live = [entry for entry in entries if entry["type"] == "reservation"
                and state.receipt_for(entries, entry["invocation_id"]) is None]
        status = state.read_status(run)
        stale = status is not None and status["execution_status"] == "running"
        if (orphans or stale) and not live and run_id not in blocked_runs:
            write_status(run, **settled_status(run, program))
    return resolution.blocked


# The run segment -----------------------------------------------------------

class Refused(Exception):
    def __init__(self, kind: str, reason: str):
        super().__init__(reason)
        self.kind = kind


@dataclass
class Attempt:
    invocation: protocol.PreparedInvocation
    barrier: dict
    reserved: float
    process: Gated | None = None
    deadline: float = 0.0
    accepting: bool = False
    spawn_error: str | None = None
    declined: str | None = None
    rejected: list = field(default_factory=list)
    workers: dict = field(default_factory=dict)


class Segment:
    """One supervised run segment; runs inside the detached supervisor process."""

    def __init__(self, *, body: state.Body, run: state.Run, adapter: Adapter, command: str,
                 program: str, hooks: Mapping[str, Callable] | None = None):
        self.body, self.run, self.adapter = body, run, adapter
        self.command, self.program = command, program
        self.hooks = dict(hooks or {})
        self.request = state.effective_request(run)
        self.limits = self.request.data()["limits"]
        self.model = self.request.data()["execution"]["model"]
        self.serial = threading.Lock()
        self.wake = threading.Event()
        self.stop_event = threading.Event()
        self.active: Attempt | None = None
        self.launches = 0
        self.blocked: list = []
        self.mark = time.monotonic()
        self.server = control.Server(Path(run.dir, protocol.CONTROL_SOCKET), self.handle)

    # Lifecycle ---------------------------------------------------------------

    def execute(self) -> tuple[int, dict]:
        """Run the segment; every exit path closes the server and charges elapsed time once."""
        try:
            try:
                self.server.start()
            except (OSError, control.ControlError) as exc:
                write_status(self.run, "failed", reason=f"The control socket could not be "
                             f"created: {exc}; nothing was launched",
                             next_action="Check the run's operational directory, then resume")
                code = EXIT_UNRESOLVED
            else:
                try:
                    code = self._loop()
                except Exception as exc:
                    code = self._emergency(exc)
        finally:
            self.server.close()
            self._charge_remainder()
        status = state.read_status(self.run)
        return code, self._outcome(status)

    def _charge_remainder(self) -> None:
        elapsed = time.monotonic() - self.mark
        if elapsed > 0:
            try:
                state.append_journal(self.run, {"type": "charge", "invocation_id": None,
                                                "seconds": elapsed, "basis": "measured"})
            except Exception:
                traceback.print_exc()

    def _emergency(self, exc: Exception) -> int:
        traceback.print_exc()
        attempt = self.active
        if attempt is not None and attempt.process is not None:
            with self.serial:
                attempt.accepting = False
            result = attempt.process.finish(terminate=True, grace=self.limits["grace_seconds"])
            for worker in list(attempt.workers.values()):
                worker.close()
            if result["group"] == "exited":
                ownership.settle(self.body, attempt.barrier, "observed-exit", result["detail"])
        write_status(self.run, "failed", reason=f"The supervisor failed: {type(exc).__name__}: "
                     f"{exc}; see {Path(self.run.dir, SUPERVISOR_LOG)}",
                     next_action=f"Inspect the run and its supervisor log; "
                                 f"{resume_command(self.program, self.run)} settles recorded "
                                 "ownership and applies the recovery rules to what was recorded")
        return EXIT_UNRESOLVED

    def _hook(self, name: str, value) -> None:
        if name in self.hooks:
            self.hooks[name](value)

    def _stop_requested(self) -> bool:
        try:
            return ownership.stop_requested(self.run)
        except state.CorruptRecord:
            return True

    def _resume_command(self) -> str:
        return resume_command(self.program, self.run)

    def _allowance(self, entries) -> protocol.Allowance:
        """Remaining allowance counting this segment's elapsed, not yet charged time."""
        elapsed = {"type": "charge", "invocation_id": None, "basis": "measured",
                   "seconds": max(time.monotonic() - self.mark, 0.0)}
        return state.compute_allowance(self.limits, [*entries, elapsed])

    def _pending(self) -> recovery.Unresolved | None:
        return recovery.unresolved_attempt(self.run.run_id, state.read_journal(self.run))

    def _outcome(self, status: dict) -> dict:
        entries = state.read_journal(self.run)
        pending = recovery.unresolved_attempt(self.run.run_id, entries)
        questions = []
        if status["disposition"] == "await-decision":
            questions = entries[status["receipt"] - 1]["result"]["questions"]
        return {"schema_version": 1, "command": self.command, "outcome": status["execution_status"],
                "run_id": self.run.run_id, "execution_status": status["execution_status"],
                "disposition": status["disposition"], "checkpoint": status["checkpoint"],
                "stopping_reason": status["stopping_reason"], "reason": status["reason"],
                "next_action": status["next_action"],
                "next_command": state.next_command(self.program, self.run, status,
                                                   spent=bool(pending and pending.spent)),
                "launches": self.launches,
                "allowance": state.compute_allowance(self.limits, entries).to_json(),
                "questions": questions, "barriers": self.blocked,
                "unresolved_attempt": pending.to_json() if pending else None}

    # Terminal statuses -------------------------------------------------------

    def _ownership_blocked(self, blocked: list) -> int:
        self.blocked = blocked
        write_status(self.run, "ownership-blocked",
                     reason="Unresolved ownership blocks further work on body "
                            f"{self.body.body}: " + "; ".join(item["reason"] for item in blocked),
                     next_action=" ".join(item["required"] for item in blocked)
                     + f"; then resume with {self._resume_command()}")
        return EXIT_OWNERSHIP

    def _stopped(self, stopping_reason: str, reason: str) -> int:
        write_status(self.run, "stopped", stopping_reason=stopping_reason, reason=reason,
                     next_action=stopped_next_action(self.program, self.run, self._pending()))
        return EXIT_STOPPED

    def _exhausted(self, stopping_reason: str) -> int:
        write_status(self.run, "exhausted", stopping_reason=stopping_reason,
                     reason=f"The run's finite allowance is exhausted: {stopping_reason}; no "
                            "further invocation or reconciliation is launched",
                     next_action=exhausted_next_action(self.program, self.run, self._pending()))
        return EXIT_STOPPED

    def _unresolved(self, pending: recovery.Unresolved) -> int:
        """Stop without a launch: the run's unresolved attempt cannot be reconciled here."""
        entries = state.read_journal(self.run)
        write_status(self.run, "failed", reason=unresolved_reason(self.run, entries, pending),
                     next_action=pending_next_action(self.program, self.run, pending))
        return EXIT_UNRESOLVED

    def _running(self, reason: str) -> None:
        """Record that a live supervisor holds this run, up to its last receipt.

        Written at every reservation and again as soon as an attempt's receipt is
        committed, so a `running` status that predates this run's last receipt belongs to
        a supervisor that died before recording it (see cli inspection and recover).
        """
        write_status(self.run, "running", reason=reason,
                     next_action="Wait for the run to return, or stop it with "
                                 f"{self.program} stop --workspace {self.body.workspace} "
                                 f"--body {self.body.body} --run {self.run.run_id}")

    def _returned(self, accepted: protocol.AcceptedResult) -> int:
        result = accepted.data()
        next_action = returned_next_action(self.program, self.run, accepted.disposition, result)
        write_status(self.run, "returned", next_action=next_action,
                     reason=f"The method returned {accepted.disposition}: {result['reason']}")
        return EXIT_OK

    # The continuation loop ---------------------------------------------------

    def _loop(self) -> int:
        while True:
            blocked = ownership.resolve_barriers(self.body).blocked
            if blocked:
                return self._ownership_blocked(blocked)
            if self._stop_requested():
                return self._stopped("Stop requested", "A stop was requested; no further "
                                     "invocation is launched")
            entries = state.read_journal(self.run)
            allowance = self._allowance(entries)
            if allowance.remaining_invocations < 1:
                return self._exhausted(f"the invocation count limit "
                                       f"({self.limits['max_invocations']}) is exhausted")
            if allowance.remaining_seconds <= 0:
                return self._exhausted("the total execution time limit is exhausted")
            pending = recovery.unresolved_attempt(self.run.run_id, entries)
            if pending is not None and (pending.spent or pending.receipt is None):
                return self._unresolved(pending)
            code = self._attempt(entries, allowance, pending)
            if code is not None:
                return code

    @staticmethod
    def _last_checkpoint(entries) -> dict | None:
        returned = [entry for entry in entries
                    if entry["type"] == "receipt" and entry["outcome"] == "returned"]
        return returned[-1]["checkpoint"] if returned else None

    def _prior(self, entries, pending: recovery.Unresolved | None) -> tuple[dict, dict | None]:
        """Prepared-invocation fields for the next attempt and its `reconciles` target."""
        if pending is None:
            returned = [entry for entry in entries
                        if entry["type"] == "receipt" and entry["outcome"] == "returned"]
            if not returned:
                return {"kind": "advance"}, None
            prior = returned[-1]
            return {"kind": "advance",
                    "prior_receipt": str(state.journal_path(self.run, prior["seq"])),
                    "prior_invocation": str(protocol.invocation_dir(
                        self.body.dir, self.run.run_id, prior["invocation_id"])),
                    "prior_checkpoint": prior["checkpoint"]}, None
        target = state.Run(self.body, pending.run_id)
        checkpoint = self._last_checkpoint(entries)
        carried = None
        if pending.carried:
            carried = state.read_request(target)["assignment"]
            if checkpoint is None:
                checkpoint = self._last_checkpoint(state.read_journal(target))
        return {"kind": "reconcile",
                "prior_receipt": str(state.journal_path(target, pending.receipt)),
                "prior_invocation": str(protocol.invocation_dir(self.body.dir, pending.run_id,
                                                                pending.invocation_id)),
                "prior_checkpoint": checkpoint,
                "assignment": recovery.reconcile_assignment(self.request.data()["assignment"],
                                                            carried)}, {
            "run_id": pending.run_id, "invocation_id": pending.invocation_id}

    def _attempt(self, entries, allowance, pending: recovery.Unresolved | None) -> int | None:
        fields, reconciles = self._prior(entries, pending)
        invocation = protocol.prepare_invocation(
            self.request, run_id=self.run.run_id, operational_dir=self.body.dir,
            allowance=allowance, answers=state.read_pending_answers(self.run), **fields)
        try:
            spec = check_spec(self.adapter.prepare(invocation))
        except Exception as exc:
            write_status(self.run, "failed", reason=f"The adapter could not prepare the next "
                         f"invocation: {exc}; nothing was reserved or launched",
                         next_action="Correct the execution settings or adapter, then resume")
            return EXIT_UNRESOLVED
        self._hook("before_launch", invocation)
        attempt = self._launch(invocation, spec, reconciles)
        if attempt == "stopped":
            return self._stopped("Stop requested", "A stop was recorded before the next launch; "
                                 "no gate was released")
        if attempt == "exhausted":
            return self._exhausted("the total execution time limit is exhausted")
        ending = self._supervise(attempt)
        return self._settle(attempt, ending)

    def _launch(self, invocation, spec, reconciles=None) -> Attempt | str:
        """Reserve, then spawn gated, record identity and release.

        Returns "stopped" after a stop and "exhausted" when setup has consumed the
        remaining total allowance, both before anything is reserved. For a
        reconciliation the reservation names the attempt it reconciles: it is the
        durable recovery-used flag, committed before any gate is released.

        The allowance is re-assessed here, under launch serialization, from the
        committed journal plus this segment's elapsed uncharged time. Its end is a fixed
        monotonic instant, so time spent reserving, spawning and recording identity is
        taken from the invocation's window rather than added to it; a launch whose
        window has closed before release is declined with its gate unreleased.
        """
        with self.serial, ownership.control_lock(self.run).acquire(CONTROL_WAIT):
            if self._stop_requested():
                return "stopped"
            recorded = state.compute_allowance(self.limits, state.read_journal(self.run))
            budget_end = self.mark + recorded.remaining_seconds
            window = min(self.limits["invocation_seconds"], budget_end - time.monotonic())
            if window <= 0:
                return "exhausted"
            reservation = {"type": "reservation", "invocation_id": invocation.invocation_id,
                           "kind": invocation.kind, "reserved_seconds": window}
            if reconciles is not None:
                reservation["reconciles"] = reconciles
            state.append_journal(self.run, reservation)
            state.write_invocation(self.run, invocation)
            barrier = ownership.write_barrier(self.body, ownership.new_barrier(
                "coordinator", run_id=self.run.run_id, invocation_id=invocation.invocation_id))
            self._running(f"Invocation {invocation.invocation_id} is running under a live "
                          "supervisor")
            self._hook("after_reserve", invocation)
            attempt = Attempt(invocation, barrier, window)
            try:
                attempt.process = Gated(spec, invocation.invocation_dir,
                                        self.limits["output_stream_bytes"], self.wake)
            except (OSError, subprocess.SubprocessError, ValueError) as exc:
                attempt.spawn_error = f"the coordinator could not be spawned: {exc}"
                return attempt
            self._hook("after_spawn", attempt.process)
            try:
                identity = attempt.process.identify()
            except ownership.ObservationError as exc:
                attempt.spawn_error = f"the gated coordinator could not be identified: {exc}"
                return attempt
            attempt.deadline = min(time.monotonic() + window, budget_end)
            attempt.barrier = ownership.write_barrier(self.body, dict(
                barrier, state="launched", identity=identity.to_json(),
                deadline=ownership.process_deadline(attempt.deadline, self.limits["grace_seconds"])))
            self._hook("before_release", identity)
            if attempt.deadline - time.monotonic() <= 0:
                attempt.declined = ("the total execution time limit was exhausted before the gate "
                                    "was released; the coordinator never executed")
                return attempt
            attempt.process.release()
            attempt.accepting = True
            self.active = attempt
            self.launches += 1
            self._hook("after_release", invocation)
        return attempt

    def _supervise(self, attempt: Attempt) -> str:
        if attempt.spawn_error:
            return "spawn-failed"
        if attempt.declined:
            return "exhausted"
        process = attempt.process
        while True:
            if process.exited.is_set():
                return "exited"
            if self.stop_event.is_set() or self._stop_requested():
                return "stopped"
            if process.overflow.is_set():
                return "output-limit"
            remaining = attempt.deadline - time.monotonic()
            if remaining <= 0:
                return "timeout"
            self.wake.wait(min(remaining, TICK))
            self.wake.clear()

    def _settle(self, attempt: Attempt, ending: str) -> int | None:
        with self.serial:
            attempt.accepting = False
            workers = list(attempt.workers.values())
        invocation = attempt.invocation
        grace = self.limits["grace_seconds"]
        if attempt.process is not None:
            result = attempt.process.finish(terminate=ending != "exited", grace=grace)
        else:
            result = {"group": "exited", "detail": "no process was spawned", "members": [],
                      "signals": [], "returncode": None, "stdout_bytes": 0, "stderr_bytes": 0,
                      "overflow": False, "overflow_stream": None}
        worker_results = [worker.close() for worker in workers]
        if attempt.process is None:
            ownership.settle(self.body, attempt.barrier, "spawn-failed", attempt.spawn_error)
        elif result["group"] == "exited":
            basis = ("observed-exit" if attempt.process.released_monotonic is not None
                     else "never-released")
            attempt.barrier = ownership.settle(self.body, attempt.barrier, basis, result["detail"])
        harness = self._observe(attempt, result)
        accepted, failure = self._associate(attempt, ending, result)
        self._hook("before_receipt", invocation)
        if accepted is not None:
            receipt = state.record_returned(self.run, invocation, accepted)
            if invocation.data()["answers"]:
                state.clear_pending_answers(self.run, invocation.invocation_id)
        else:
            used = recovery.recovery_used(state.read_journal(self.run))
            receipt = state.record_failed(self.run, invocation, failure,
                                          failed_receipt_next_action(invocation.kind, used))
        self._hook("after_receipt", invocation)
        self._running(f"Invocation {invocation.invocation_id} settled; the supervisor is "
                      "recording its outcome and deciding the next step")
        now = time.monotonic()
        state.append_journal(self.run, {"type": "charge", "invocation_id": invocation.invocation_id,
                                        "seconds": max(now - self.mark, 0), "basis": "measured"})
        self.mark = now
        state.write_immutable(Path(invocation.invocation_dir, OBSERVATION_FILE), protocol.dumps({
            "schema_version": 1, "invocation_id": invocation.invocation_id, "ending": ending,
            "receipt": receipt, "failure": failure,
            "released_monotonic": attempt.process.released_monotonic if attempt.process else None,
            "reserved_seconds": attempt.reserved, "identity": attempt.barrier["identity"],
            "group": result["group"], "group_detail": result["detail"],
            "members": result["members"], "signals": result["signals"],
            "returncode": result["returncode"], "stdout_bytes": result["stdout_bytes"],
            "stderr_bytes": result["stderr_bytes"], "output_limit": self.limits["output_stream_bytes"],
            "overflow": result["overflow"], "rejected_submissions": attempt.rejected,
            "workers": worker_results,
            "harness": {"session_id": harness.session_id, "reported_model": harness.reported_model,
                        "errors": list(harness.errors),
                        "supported_worker_observations": list(harness.supported_worker_observations)}}))
        with self.serial:
            self.active = None
        return self._decide(attempt, ending, accepted, failure, result, harness)

    def _observe(self, attempt: Attempt, result: dict) -> HarnessObservation:
        if attempt.process is None:
            return HarnessObservation(errors=("no process was spawned",))
        try:
            events = Path(attempt.invocation.invocation_dir, STDOUT_FILE).read_bytes()
            observation = self.adapter.observe(events, result["returncode"])
            if not isinstance(observation, HarnessObservation):
                raise AdapterError("observe did not return a HarnessObservation")
            return observation
        except Exception as exc:
            return HarnessObservation(errors=(f"adapter observation failed: {exc}",))

    def _associate(self, attempt: Attempt, ending: str, result: dict):
        """Re-validate the submitted result after the whole group is gone."""
        if attempt.spawn_error:
            return None, attempt.spawn_error
        if attempt.declined:
            return None, attempt.declined
        if ending == "stopped":
            return None, "the invocation was terminated by an explicit stop"
        if ending == "timeout":
            return None, f"the invocation time limit of {attempt.reserved} seconds was reached"
        if ending == "output-limit":
            return None, (f"the {result['overflow_stream']} output limit of "
                          f"{self.limits['output_stream_bytes']} bytes was exceeded")
        if result["group"] != "exited":
            return None, (f"the process group did not end ({result['group']}: {result['detail']}); "
                          "a result is usable only once the whole recorded group is gone")
        data = state.read_committed(attempt.invocation.result_path)
        if data is None:
            return None, "the coordinator exited with no associated result"
        if result["returncode"] != 0:
            return None, (f"the coordinator exited with status {result['returncode']}; a submitted "
                          "result does not establish a usable return after a nonzero exit")
        try:
            return protocol.validate_result(data, attempt.invocation), None
        except ProtocolError as exc:
            return None, f"the submitted result is not usable once the process group ended: {exc}"

    def _decide(self, attempt, ending, accepted, failure, result, harness) -> int | None:
        blocked = ownership.resolve_barriers(self.body).blocked
        if blocked:
            return self._ownership_blocked(blocked)
        invocation_id = attempt.invocation.invocation_id
        if ending == "exhausted":
            return self._exhausted("the total execution time limit is exhausted")
        if ending == "stopped":
            return self._stopped("Stop requested", f"Invocation {invocation_id} was terminated "
                                 "by an explicit stop; no further invocation is launched")
        if ending == "timeout":
            entries = state.read_journal(self.run)
            if state.compute_allowance(self.limits, entries).remaining_seconds <= 0:
                return self._exhausted("the total execution time limit is exhausted")
            return self._stopped(f"The invocation time limit of {attempt.reserved} seconds was "
                                 "reached", f"Invocation {invocation_id} was terminated at its "
                                 "deadline; no further invocation is launched")
        if ending == "output-limit":
            return self._stopped(f"The {result['overflow_stream']} output limit of "
                                 f"{self.limits['output_stream_bytes']} bytes was exceeded",
                                 f"Invocation {invocation_id} was terminated as an operational "
                                 "limit; captured bytes are retained")
        if accepted is None:
            if attempt.invocation.kind == "reconcile":
                return self._unresolved(self._pending())
            return None  # the loop applies stop and limits, then the single reconciliation
        if harness.reported_model not in (None, self.model):
            return self._stopped(f"The harness reported model {harness.reported_model}, not the "
                                 f"requested {self.model}", "A reported model mismatch stops "
                                 "continuation for caller resolution")
        if accepted.disposition == "continue":
            return None
        return self._returned(accepted)

    # Control socket ----------------------------------------------------------

    def _ok(self, op: str, **fields) -> dict:
        return {"schema_version": 1, "ok": True, "op": op, "reason": f"{op} accepted", **fields}

    def _active(self, invocation_id: str) -> Attempt:
        attempt = self.active
        if (attempt is None or not attempt.accepting
                or attempt.invocation.invocation_id != invocation_id):
            raise Refused("inactive", f"invocation {invocation_id} is not the active invocation of "
                          f"run {self.run.run_id}")
        return attempt

    def handle(self, message) -> dict:
        op = message.get("op") if isinstance(message, dict) else None
        handlers = {"verify": self._verify, "submit": self._submit, "stop": self._stop,
                    "worker-launch": self._worker_launch, "worker-register": self._register,
                    "worker-settle": self._settle_native}
        try:
            if not isinstance(message, dict):
                fail("control request must be an object")
            protocol.require_version(message.get("schema_version"), "control request.schema_version")
            if op not in handlers:
                fail(f"unknown control operation {op!r}")
            return handlers[op](message)
        except Refused as exc:
            return control.error(op, exc.kind, str(exc))
        except protocol.AssociationError as exc:
            return control.error(op, "association", str(exc))
        except ProtocolError as exc:
            return control.error(op, "invalid", str(exc))
        except state.StateError as exc:
            return control.error(op, "rejected", str(exc))

    def _verify(self, message) -> dict:
        protocol.require_fields(message, "verify", ("schema_version", "op", "invocation_id"))
        invocation_id = protocol.require_uuid(message["invocation_id"], "verify.invocation_id")
        with self.serial:
            attempt = self._active(invocation_id)
            inv = attempt.invocation
            return self._ok("verify", active=True, run_id=inv.run_id, invocation_id=inv.invocation_id,
                            workspace=inv.workspace, body=inv.body, record=inv.record,
                            result_path=inv.result_path,
                            remaining_seconds=max(0.0, attempt.deadline - time.monotonic()))

    def _submit(self, message) -> dict:
        protocol.require_fields(message, "submit", ("schema_version", "op", "invocation_id", "result"))
        invocation_id = protocol.require_uuid(message["invocation_id"], "submit.invocation_id")
        result = message["result"]
        if not isinstance(result, dict) or result.get("invocation_id") != invocation_id:
            fail("submit.result must be the result object for submit.invocation_id")
        with self.serial:
            attempt = self._active(invocation_id)
            try:
                if os.path.lexists(attempt.invocation.result_path):
                    raise Refused("rejected", "a result is already recorded for this invocation; an "
                                  "invocation submits exactly one result")
                accepted = protocol.validate_result(protocol.dumps(result), attempt.invocation)
                state.write_immutable(attempt.invocation.result_path, accepted.document)
                self._hook("after_submit", attempt.invocation)
            except (Refused, ProtocolError) as exc:
                attempt.rejected.append(str(exc))
                raise
        return self._ok("submit", disposition=accepted.disposition,
                        result_path=attempt.invocation.result_path)

    def _stop(self, message) -> dict:
        protocol.require_fields(message, "stop", ("schema_version", "op", "run_id"))
        if message["run_id"] != self.run.run_id:
            raise Refused("rejected", f"this supervisor runs {self.run.run_id}, not {message['run_id']}")
        ownership.request_stop(self.run, "Stop requested over the control socket", wait=CONTROL_WAIT)
        self.stop_event.set()
        self.wake.set()
        attempt = self.active
        return self._ok("stop", acknowledged=True,
                        live_invocation=attempt.invocation.invocation_id if attempt else None)

    def _register(self, message) -> dict:
        protocol.require_fields(message, "worker-register",
                                ("schema_version", "op", "invocation_id", "handle"))
        invocation_id = protocol.require_uuid(message["invocation_id"], "worker-register.invocation_id")
        handle = message["handle"]
        with self.serial:
            self._active(invocation_id)
            if isinstance(handle, dict) and "worker" not in handle:
                with ownership.control_lock(self.run).acquire(CONTROL_WAIT):
                    if self._stop_requested():
                        raise Refused("rejected", "a stop was requested; no new worker may be "
                                      "dispatched")
                    barrier = ownership.register_native(self.body, self.run.run_id, invocation_id,
                                                        handle)
            else:
                barrier = ownership.register_native(self.body, self.run.run_id, invocation_id, handle)
        return self._ok("worker-register", worker=barrier["id"], state=barrier["state"])

    def _settle_native(self, message) -> dict:
        protocol.require_fields(message, "worker-settle", ("schema_version", "op", "invocation_id",
                                                           "worker", "evidence", "source"))
        invocation_id = protocol.require_uuid(message["invocation_id"], "worker-settle.invocation_id")
        if not isinstance(message["evidence"], str):
            fail("worker-settle.evidence must be the evidence file's text")
        source = protocol.require_text(message["source"], "worker-settle.source")
        with self.serial:
            self._active(invocation_id)
            barrier = ownership.settle_native(self.body, invocation_id, message["worker"],
                                              message["evidence"].encode("utf-8"), source)
        return self._ok("worker-settle", worker=barrier["id"], state=barrier["state"])

    def _worker_launch(self, message) -> dict:
        protocol.require_fields(message, "worker-launch",
                                ("schema_version", "op", "invocation_id", "request", "env"))
        invocation_id = protocol.require_uuid(message["invocation_id"], "worker-launch.invocation_id")
        request = validate_worker_request(message["request"], self.body.workspace)
        env = dict(_env(message["env"], "worker-launch.env"), **request["env"])
        wake = threading.Event()
        with self.serial:
            attempt = self._active(invocation_id)
            with ownership.control_lock(self.run).acquire(CONTROL_WAIT):
                if self._stop_requested():
                    raise Refused("rejected", "a stop was requested; no managed worker may be "
                                  "launched")
                if attempt.deadline - time.monotonic() <= 0:
                    raise Refused("rejected", "the coordinator's invocation deadline has passed; "
                                  "no managed worker is launched under an expired invocation")
                barrier = ownership.write_barrier(self.body, ownership.new_barrier(
                    "managed-worker", run_id=self.run.run_id, invocation_id=invocation_id,
                    description=f"managed worker {request['argv'][0]}"))
                directory = Path(attempt.invocation.invocation_dir, WORKERS_DIR, barrier["id"])
                state.ensure_private_dir(directory, self.body.git_dir)
                spec = LaunchSpec(argv=tuple(request["argv"]), stdin_bytes=request["stdin"].encode(),
                                  cwd=request["cwd"], env=env)
                try:
                    gated = Gated(spec, directory, self.limits["output_stream_bytes"], wake)
                except (OSError, subprocess.SubprocessError, ValueError) as exc:
                    ownership.settle(self.body, barrier, "spawn-failed", str(exc))
                    raise Refused("rejected", f"the managed worker could not be spawned: {exc}")
                try:
                    identity = gated.identify()
                except ownership.ObservationError as exc:
                    gated.finish(terminate=False, grace=self.limits["grace_seconds"])
                    ownership.settle(self.body, barrier, "never-released", str(exc))
                    raise Refused("rejected", f"the managed worker could not be identified: {exc}")
                now = time.monotonic()
                remaining = attempt.deadline - now
                deadline = now + min(request.get("seconds", remaining), remaining)
                barrier = ownership.write_barrier(self.body, dict(
                    barrier, state="launched", identity=identity.to_json(),
                    deadline=ownership.process_deadline(deadline, self.limits["grace_seconds"])))
                gated.release()
            worker = ManagedWorker(self, barrier, gated, deadline, wake)
            attempt.workers[barrier["id"]] = worker
        ending = worker.wait()
        result = worker.finish(terminate=ending != "exited")
        return self._ok("worker-launch", worker=barrier["id"], ending=ending,
                        returncode=result["returncode"], group=result["group"],
                        signals=result["signals"], overflow=result["overflow"],
                        stdout=str(directory / STDOUT_FILE), stderr=str(directory / STDERR_FILE))


# Detached supervisor -------------------------------------------------------

class _Interrupted(BaseException):
    """SIGINT reached the front-end while it waited for the supervisor's outcome."""


INTERRUPTED = object()


class InterruptScope:
    """SIGINT ownership for one front-end launch, from before the fork until its result
    is emitted.

    While installed, SIGINT is recorded and never raised, except inside `wait`: there
    an interrupt (or one recorded earlier, before or just after the fork) ends the wait
    so the front-end detaches. Repeated interrupts are only recorded, so none escapes
    the documented exit contract as a traceback, however many arrive.

    On exit the previous handler is restored, after the embedding caller's operation
    (the launch and its emitted result) is complete. With `retain`, for an executable
    exit boundary that ends the process once the result is emitted, the handler stays
    installed until exit instead. Outside the main thread nothing is installed and the
    caller keeps its own handling.
    """

    def __init__(self, *, retain: bool = False):
        self.retain = retain
        self.requested = False
        self.installed = False
        self._raising = False
        self._previous = None

    def __enter__(self) -> "InterruptScope":
        try:
            self._previous = signal.signal(signal.SIGINT, self._handle)
            self.installed = True
        except ValueError:  # not the main thread
            pass
        return self

    def __exit__(self, *exc) -> None:
        self._raising = False
        if self.installed and not self.retain:
            previous = signal.SIG_DFL if self._previous is None else self._previous
            with contextlib.suppress(ValueError):
                signal.signal(signal.SIGINT, previous)
            self.installed = False

    def _handle(self, signum, frame) -> None:
        self.requested = True
        if self._raising:
            self._raising = False
            raise _Interrupted

    def wait(self, operation: Callable[[], object]):
        """`operation()`'s value, or INTERRUPTED once SIGINT arrives before or during it."""
        value = INTERRUPTED
        try:
            try:
                self._raising = True
                if not self.requested:
                    value = operation()
            finally:
                self._raising = False
        except _Interrupted:
            pass
        return value


def detach(run: state.Run, lock: ownership.PermanentLock,
           work: Callable[[], tuple[int, dict]], *, command: str = "start",
           program: str = "weforge-run", interrupts: InterruptScope | None = None,
           hooks: Mapping[str, Callable] | None = None) -> tuple[int, dict | None]:
    """Run `work` in a detached supervisor that inherits `lock`; wait for its outcome.

    The supervisor starts its own session, so terminal signals and the death of
    this front-end leave it (and the body lock) in place until its segment ends.
    Returns (exit code, outcome) or (EXIT_UNRESOLVED, None) if it ended silently.

    Ctrl-C detaches this front-end instead of waiting: the supervisor ignores
    SIGINT by design, so reaping it here would block for the whole segment. The
    interrupted front-end reports that the run continues and names the exact
    stop command; ownership is untouched, because the body lock belongs to the
    supervisor from the moment it is detached.

    `interrupts` is the caller's scope when it also owns emitting the result; without
    one, this call owns SIGINT only for its own duration. The scope is installed
    before the fork, and SIGINT stays blocked across the fork until the supervisor
    ignores it and this front-end has handed the body lock over, so an interrupt at
    any point is only recorded and then detaches the wait.
    """
    hooks = hooks or {}
    with contextlib.ExitStack() as stack:
        scope = interrupts if interrupts is not None else stack.enter_context(InterruptScope())
        if "before_fork" in hooks:
            hooks["before_fork"](run)
        read, write = os.pipe()
        mask = signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})
        try:
            pid = os.fork()
        except BaseException:
            signal.pthread_sigmask(signal.SIG_SETMASK, mask)
            os.close(read)
            os.close(write)
            raise
        if pid == 0:
            os.close(read)
            _supervisor_process(run, write, work, mask)
        try:
            os.close(write)
            lock.detach()
            if "after_fork" in hooks:
                hooks["after_fork"](run)
        finally:
            signal.pthread_sigmask(signal.SIG_SETMASK, mask)
        with os.fdopen(read, "rb") as stream:
            data = scope.wait(stream.read)
        if data is INTERRUPTED:
            return EXIT_UNRESOLVED, _detached_outcome(run, command, program)
        os.waitpid(pid, 0)
    if not data:
        return EXIT_UNRESOLVED, None
    try:
        report = protocol.loads(data, "supervisor outcome")
        return report["exit_code"], report["outcome"]
    except (ProtocolError, KeyError, TypeError):
        return EXIT_UNRESOLVED, None


def _supervisor_process(run: state.Run, write: int, work, mask) -> None:
    code = EXIT_UNRESOLVED
    try:
        # SIGINT arrives blocked from the fork; ignore it before unblocking, so a pending
        # terminal interrupt is discarded rather than run through the front-end's handler.
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        signal.signal(signal.SIGHUP, signal.SIG_IGN)
        signal.pthread_sigmask(signal.SIG_SETMASK, mask)
        os.setsid()
        log = os.open(Path(run.dir, SUPERVISOR_LOG),
                      os.O_WRONLY | os.O_CREAT | os.O_APPEND | os.O_NOFOLLOW | os.O_CLOEXEC, 0o600)
        null = os.open(os.devnull, os.O_RDWR | os.O_CLOEXEC)
        os.dup2(null, 0)
        os.dup2(log, 1)
        os.dup2(log, 2)
        os.close(null)
        os.close(log)
        sys.stdout = open(1, "w", closefd=False)
        sys.stderr = open(2, "w", closefd=False)
        code, outcome = work()
        view = memoryview(protocol.dumps({"exit_code": code, "outcome": outcome}))
        try:
            while view:
                view = view[os.write(write, view):]
        except OSError:
            pass  # the front-end is gone; the outcome stays discoverable by inspect
    except BaseException:
        try:
            os.write(2, traceback.format_exc().encode())
        except OSError:
            pass
    finally:
        os._exit(code)
