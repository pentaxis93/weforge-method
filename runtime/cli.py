"""weforge-run command line.

Exit codes: 0 a usable returned disposition (start/resume), a completed inspection
or a recorded stop/worker action; 2 invalid input or preflight; 3 ownership
blocked; 4 stop or limit; 5 unresolved execution failure or unreadable state.
Machine output always carries a reason and next action; exit codes never
establish method success.

Adapters come from the fixed production mapping ADAPTERS or are injected
explicitly by callers (tests); there is no plugin loader.
"""
from __future__ import annotations

import argparse
import contextlib
import os
from pathlib import Path
import sys
from typing import Mapping, Sequence

from harnesses.claude import lifecycle as claude_lifecycle
from harnesses.codex import lifecycle as codex_lifecycle

from . import control, ownership, protocol, recovery, state, supervisor

EXIT_OK = 0
EXIT_INVALID = 2
EXIT_OWNERSHIP = 3
EXIT_STOPPED = 4
EXIT_UNRESOLVED = 5
MAX_INPUT = 16 * 1024 * 1024
OBSERVATION = ("Committed operational records only; read-only inspection does not probe locks, "
               "processes, sockets or supervisor liveness")

# Fixed production adapter mapping (backend -> adapter); no discovery, no plugin loader.
ADAPTERS: dict = {"codex": codex_lifecycle.ADAPTER, "claude": claude_lifecycle.ADAPTER}


class UsageError(Exception):
    pass


class UnknownRun(state.StateError):
    pass


class Failure(Exception):
    """A command outcome other than success, with its exit code."""

    def __init__(self, code: int, result: str, reason: str, next_action: str, **extra):
        super().__init__(reason)
        self.code, self.result, self.next_action, self.extra = code, result, next_action, extra


def invalid(reason: str, next_action: str, **extra) -> Failure:
    return Failure(EXIT_INVALID, "invalid-input", reason, next_action, **extra)


class _Parser(argparse.ArgumentParser):
    def error(self, message):
        raise UsageError(f"{self.prog}: {message}")


def _identity(parser: argparse.ArgumentParser, *, run_required: bool) -> None:
    parser.add_argument("--workspace", required=True, metavar="PATH")
    parser.add_argument("--body", required=True, metavar="BODY")
    parser.add_argument("--run", required=run_required, metavar="RUN")


def build_parser() -> argparse.ArgumentParser:
    parser = _Parser(prog="weforge-run",
                     description="Local runner for bounded fresh-coordinator advances.")
    commands = parser.add_subparsers(dest="command", required=True, metavar="COMMAND")
    menu = commands.add_parser("menu", help="read the configured worker routing menu")
    menu.add_argument("--json", action="store_true", help="machine-readable output (required)")
    dispatch = commands.add_parser("dispatch", help="dispatch one configured worker task")
    dispatch.add_argument("--request", required=True, metavar="REQUEST.json")
    dispatch.add_argument("--invocation", metavar="INVOCATION.json")
    start = commands.add_parser("start", help="start a run from a version 1 request")
    start.add_argument("--request", required=True, metavar="REQUEST.json")
    resume = commands.add_parser("resume", help="continue a run with fresh coordinators")
    _identity(resume, run_required=True)
    resume.add_argument("--answers", metavar="ANSWERS.json")
    resume.add_argument("--execution", metavar="EXECUTION.json")
    inspect = commands.add_parser("inspect", help="report operational records read-only")
    _identity(inspect, run_required=False)
    inspect.add_argument("--json", action="store_true", help="machine-readable output (required)")
    stop = commands.add_parser("stop", help="record a durable stop request")
    _identity(stop, run_required=True)
    worker = commands.add_parser("worker", help="managed and registered worker ownership")
    actions = worker.add_subparsers(dest="worker_command", required=True, metavar="ACTION")
    launch = actions.add_parser("launch", help="launch a managed worker")
    launch.add_argument("--invocation", required=True, metavar="INVOCATION.json")
    launch.add_argument("--request", required=True, metavar="WORKER.json")
    register = actions.add_parser("register", help="register an independently launched worker")
    register.add_argument("--invocation", required=True, metavar="INVOCATION.json")
    register.add_argument("--handle", required=True, metavar="HANDLE.json")
    settle = actions.add_parser("settle", help="settle a registered worker handle")
    settle.add_argument("--invocation", required=True, metavar="INVOCATION.json")
    settle.add_argument("--worker", required=True, metavar="ID")
    settle.add_argument("--evidence", required=True, metavar="FILE")
    return parser


def emit(doc: dict) -> None:
    sys.stdout.write(protocol.dumps(doc).decode("utf-8"))
    sys.stdout.flush()


def outcome(command, result, reason, next_action, **extra) -> dict:
    return {"schema_version": 1, "command": command, "outcome": result, "reason": reason,
            "next_action": next_action, **extra}


def main(argv: Sequence[str] | None = None, *, program: str = "weforge-run",
         adapters: Mapping | None = None, hooks: Mapping | None = None,
         exit_boundary: bool = False) -> int:
    """Run one command and return its exit code.

    A launching command owns SIGINT from before its fork until its result is emitted,
    then restores the caller's handler. `exit_boundary` is for an executable that exits
    as soon as this returns: the launch keeps owning SIGINT until the process exits, so
    an interrupt after the result is emitted cannot escape the exit contract either.
    """
    try:
        args = build_parser().parse_args(argv)
    except UsageError as exc:
        emit(outcome(None, "invalid-input", str(exc),
                     "Correct the arguments; run weforge-run --help for usage"))
        return EXIT_INVALID
    if args.command == "inspect":
        return _inspect(args, program)
    adapters = ADAPTERS if adapters is None else adapters
    if args.command == "menu":
        # Keep existing command imports independent of the routing payload.
        from . import dispatch as routing_dispatch
        if not args.json:
            emit(outcome("menu", "invalid-input", "menu requires --json; no other output format exists",
                         "Repeat the command with --json"))
            return EXIT_INVALID
        try:
            emit(routing_dispatch.read_menu().document())
            return EXIT_OK
        except routing_dispatch.DispatchInput as exc:
            emit(outcome("menu", "invalid-input", str(exc),
                         "Correct the operator routing configuration and retry"))
            return EXIT_INVALID
    if args.command == "dispatch":
        from . import dispatch as routing_dispatch
        invocation = None
        if args.invocation is not None:
            try:
                invocation, _body, _run = _invocation_context(args.invocation)
            except Failure as exc:
                emit(routing_dispatch.envelope(
                    exc.result, str(exc), exc.next_action,
                    execution=routing_dispatch._empty_execution("managed")))
                return exc.code
            except state.CorruptRecord as exc:
                emit(routing_dispatch.envelope(
                    "unreadable-state", str(exc),
                    "Preserve the operational directory for diagnosis; no runner command repairs "
                    "committed records", execution=routing_dispatch._empty_execution("managed")))
                return EXIT_UNRESOLVED
            except state.StateError as exc:
                emit(routing_dispatch.envelope(
                    "unreadable-state", str(exc),
                    "Check and preserve the operational path named in the reason",
                    execution=routing_dispatch._empty_execution("managed")))
                return EXIT_UNRESOLVED
        code, document = routing_dispatch.dispatch_file(
            args.request, adapters, invocation=invocation, launch=_worker_launch_request)
        emit(document)
        return code
    command = " ".join(filter(None, (args.command, getattr(args, "worker_command", None))))
    try:
        try:
            if args.command == "start":
                return _start(args, program, adapters, hooks, exit_boundary)
            if args.command == "resume":
                return _resume(args, program, adapters, hooks, exit_boundary)
            if args.command == "stop":
                return _stop(args, program)
            return _worker(args, program)
        except ownership.LockBusy as exc:
            raise Failure(EXIT_OWNERSHIP, "ownership-blocked", str(exc),
                          "Wait for the other participant, then retry") from None
        except ownership.Unsupported as exc:
            raise Failure(EXIT_INVALID, "preflight-failed", str(exc),
                          "Use a supported local Linux checkout, or continue through the "
                          "explicit sequential path") from None
        except state.CorruptRecord as exc:
            raise Failure(EXIT_UNRESOLVED, "unreadable-state", str(exc),
                          "Preserve the operational directory for diagnosis; no runner command "
                          "repairs committed records") from None
        except state.StateError as exc:
            raise Failure(EXIT_UNRESOLVED, "unreadable-state", str(exc),
                          "Check the operational path named in the reason and preserve the "
                          "operational directory for diagnosis; no runner command repairs "
                          "operational state") from None
        except control.ControlError as exc:
            raise Failure(EXIT_UNRESOLVED, "no-response", str(exc),
                          "The supervisor's outcome for this request is unknown; inspect the run "
                          "before retrying") from None
        except OSError as exc:
            raise Failure(EXIT_UNRESOLVED, "unreadable-state",
                          f"operational state could not be accessed: {type(exc).__name__}: {exc}",
                          "Check access to the checkout's Git directory; preserve the operational "
                          "directory for diagnosis") from None
    except Failure as exc:
        emit(outcome(command, exc.result, str(exc), exc.next_action, **exc.extra))
        return exc.code


# Shared helpers ------------------------------------------------------------

def _read_input(path: str, what: str) -> bytes:
    try:
        with open(path, "rb") as handle:
            data = handle.read(MAX_INPUT + 1)
    except OSError as exc:
        raise invalid(f"{what} {path} cannot be read: {exc}", f"Supply a readable {what} file") from None
    if len(data) > MAX_INPUT:
        raise invalid(f"{what} {path} exceeds {MAX_INPUT} bytes", f"Supply a smaller {what} file")
    return data


def _adapter(adapters: Mapping, execution: Mapping):
    backend = execution["backend"]
    adapter = adapters.get(backend)
    if adapter is None:
        raise Failure(EXIT_INVALID, "preflight-failed",
                      f"The {backend} adapter not yet available in this runner version; no "
                      "process was launched",
                      "Use the explicit sequential path until the harness lifecycle adapter for "
                      f"{backend} is installed")
    try:
        adapter.preflight(dict(execution))
    except supervisor.AdapterError as exc:
        raise Failure(EXIT_INVALID, "preflight-failed", f"{backend} adapter preflight failed: {exc}",
                      "Correct the execution settings; access is never broadened to pass "
                      "preflight") from None
    return adapter


_resume_command = supervisor.resume_command


def _locate(args):
    try:
        body_id = protocol.validate_body(args.body, "--body")
        run_id = protocol.validate_run_id(args.run, "--run")
        checkout = state.discover_checkout(os.path.abspath(args.workspace))
    except (protocol.ProtocolError, state.StateError) as exc:
        raise invalid(str(exc), "Correct the workspace, body or run argument") from None
    body = state.lookup_body(checkout, body_id)
    if body is None:
        raise invalid(f"body {body_id} has no operational records in this checkout",
                      "Start a run with a version 1 request")
    if run_id not in state.list_runs(body):
        raise invalid(f"run {run_id} has no committed operational records for body {body_id}",
                      "Inspect the body to list its runs")
    return checkout, body, state.Run(body, run_id)


@contextlib.contextmanager
def _owned(body: state.Body, program: str):
    """Hold the body lock (never waiting) after proving it excludes another process."""
    lock = ownership.body_lock(body)
    try:
        lock.acquire()
    except ownership.LockBusy:
        raise Failure(EXIT_OWNERSHIP, "ownership-blocked",
                      f"Body {body.body} is owned by a live supervisor or another participant in "
                      "this checkout",
                      f"Wait for it to return, inspect it with {program} inspect --workspace "
                      f"{body.workspace} --body {body.body} --json, or stop its run") from None
    try:
        ownership.contention_probe(lock)
        yield lock
    finally:
        lock.release()


def _recover_or_block(body: state.Body, program: str) -> None:
    blocked = supervisor.recover(body, program)
    if not blocked:
        return
    reason = ("Unresolved ownership blocks work on body "
              f"{body.body}: " + "; ".join(item["reason"] for item in blocked))
    next_action = " ".join(item["required"] for item in blocked)
    current = state.current_run_id(body)
    if current:
        supervisor.write_status(state.Run(body, current), "ownership-blocked", reason=reason,
                                next_action=next_action)
    raise Failure(EXIT_OWNERSHIP, "ownership-blocked", reason, next_action, barriers=blocked)


def _carried(body: state.Body) -> dict | None:
    """The prior current run's unresolved attempt, as the new run's carry entry."""
    current = state.current_run_id(body)
    if current is None:
        return None
    pending = recovery.unresolved_attempt(current, state.read_journal(state.Run(body, current)))
    if pending is None:
        return None
    if pending.receipt is None:
        raise Failure(EXIT_UNRESOLVED, "unresolved",
                      f"Attempt {pending.invocation_id} of run {current} has no recorded outcome",
                      "Inspect the body's barriers and run; a new run starts only once the prior "
                      "attempt's outcome is recorded", run_id=current)
    return recovery.carry_entry(pending)


def _refuse_spent(run: state.Run, entries, program: str) -> None:
    pending = recovery.unresolved_attempt(run.run_id, entries)
    if pending is not None and pending.spent:
        raise Failure(EXIT_UNRESOLVED, "unresolved",
                      f"Attempt {pending.invocation_id} of run {run.run_id} has no usable result "
                      "and the run's single reconciliation is spent; resume never reconciles it "
                      "again or retries its work",
                      supervisor.pending_next_action(program, run, pending), run_id=run.run_id,
                      next_command=supervisor.start_command(program, run))


def _launch(command: str, body: state.Body, run: state.Run, adapter, program: str, hooks,
            lock: ownership.PermanentLock, exit_boundary: bool) -> int:
    """Detach the supervisor and emit its result, owning SIGINT for that whole lifetime."""
    def work():
        return supervisor.Segment(body=body, run=run, adapter=adapter, command=command,
                                  program=program, hooks=hooks).execute()
    hooks = hooks or {}
    with supervisor.InterruptScope(retain=exit_boundary) as interrupts:
        code, doc = supervisor.detach(run, lock, work, command=command, program=program,
                                      interrupts=interrupts, hooks=hooks)
        if doc is None:
            try:
                status = state.read_status(run)
                recorded = status["execution_status"] if status else "none"
            except state.StateError as exc:
                recorded = f"unreadable ({exc})"
            doc = outcome(command, "supervisor-lost",
                          f"The supervisor of run {run.run_id} ended without reporting an "
                          f"outcome; recorded status: {recorded}",
                          f"Inspect the run; {_resume_command(program, run)} resolves any live or "
                          "unresolved ownership before further work", run_id=run.run_id)
            code = EXIT_UNRESOLVED
        if "before_emit" in hooks:
            hooks["before_emit"](doc)
        emit(doc)
        return code


# start / resume ------------------------------------------------------------

def _start(args, program: str, adapters: Mapping, hooks, exit_boundary: bool) -> int:
    data = _read_input(args.request, "--request")
    try:
        doc = protocol.validate_request(protocol.loads(data, "request"))
        checkout = state.discover_checkout(doc["workspace"])
        request = protocol.resolve_request(doc, checkout)
    except (protocol.ProtocolError, state.StateError) as exc:
        raise invalid(str(exc), "Correct the request, then start again") from None
    ownership.preflight(checkout.git_dir)
    adapter = _adapter(adapters, doc["execution"])
    try:
        body = ownership.register(request)
    except state.AliasRejected as exc:
        raise invalid(str(exc), "Use the body ID registered for this record; an alias cannot "
                      "bypass exclusion") from None
    with _owned(body, program) as lock:
        _recover_or_block(body, program)
        run = state.create_run(body, request, carried=_carried(body))
        return _launch("start", body, run, adapter, program, hooks, lock, exit_boundary)


def _resume(args, program: str, adapters: Mapping, hooks, exit_boundary: bool) -> int:
    checkout, body, run = _locate(args)
    current = state.current_run_id(body)
    if run.run_id != current:
        raise invalid(f"run {run.run_id} is superseded by the current run {current}",
                      "Resume the current run, or start a new run")
    answers_data = _read_input(args.answers, "--answers") if args.answers else None
    execution = None
    if args.execution:
        try:
            execution = protocol.validate_execution(protocol.loads(
                _read_input(args.execution, "--execution"), "execution"), "--execution")
        except protocol.ProtocolError as exc:
            raise invalid(str(exc), "--execution may change only backend, model, effort, "
                          "permissions and plugin skills; authority and limits are fixed") from None
    effective = execution or state.effective_request(run).data()["execution"]
    ownership.preflight(checkout.git_dir)
    adapter = _adapter(adapters, effective)
    with _owned(body, program) as lock:
        _recover_or_block(body, program)
        entries = state.read_journal(run)
        receipts = [entry for entry in entries if entry["type"] == "receipt"]
        last = receipts[-1] if receipts else None
        if last and last["disposition"] == "fulfilled":
            raise invalid(f"run {run.run_id} is fulfilled; the method's verdict is preserved",
                          "Start a new run for further work")
        limits = state.read_request(run)["limits"]
        allowance = state.compute_allowance(limits, entries)
        if allowance.remaining_invocations < 1 or allowance.remaining_seconds <= 0:
            command = [program, "start", "--request", str(Path(run.dir, state.REQUEST_FILE))]
            reason = f"run {run.run_id} has exhausted its finite allowance; resume cannot extend it"
            supervisor.write_status(run, "exhausted", stopping_reason="allowance exhausted",
                                    reason=reason,
                                    next_action="Start a new run with fresh finite allowance")
            raise Failure(EXIT_STOPPED, "exhausted", reason,
                          f"Start a new run with fresh finite allowance: {' '.join(command)}",
                          run_id=run.run_id, next_command=command)
        _refuse_spent(run, entries, program)
        awaiting = bool(last and last["disposition"] == "await-decision")
        answers = ()
        if answers_data is not None:
            if not awaiting:
                raise invalid("no saved questions await answers in this run",
                              "Resume without --answers")
            try:
                answers = protocol.validate_answers(answers_data, last["result"]["questions"])
            except protocol.ProtocolError as exc:
                raise invalid(str(exc), "Answer saved questions by their IDs") from None
        elif awaiting and not state.read_pending_answers(run):
            ids = ", ".join(question["id"] for question in last["result"]["questions"])
            raise invalid(f"run {run.run_id} awaits a decision on question(s) {ids}",
                          f"{_resume_command(program, run)} --answers ANSWERS.json")
        if execution is not None:
            state.write_execution(run, execution)
        if answers:
            state.write_pending_answers(run, answers)
        ownership.clear_stop(run)
        return _launch("resume", body, run, adapter, program, hooks, lock, exit_boundary)


# stop ----------------------------------------------------------------------

def _stop(args, program: str) -> int:
    _, body, run = _locate(args)
    ownership.request_stop(run, "Stop requested with weforge-run stop")
    live, reached = None, "unreachable"
    try:
        response = control.request(Path(run.dir, protocol.CONTROL_SOCKET),
                                   {"schema_version": 1, "op": "stop", "run_id": run.run_id},
                                   timeout=10)
        if response.get("ok"):
            reached, live = "acknowledged", response.get("live_invocation")
        else:
            reached = "refused"
    except control.Unreachable:
        pass
    except control.ControlError:
        reached = "no-response"
    detail = {"acknowledged": f"the live supervisor is terminating invocation {live}" if live
              else "the live supervisor launches nothing further",
              "unreachable": "no live supervisor was reachable",
              "refused": "the supervisor refused the notification",
              "no-response": "the supervisor did not answer"}[reached]
    emit(outcome("stop", "stop-recorded",
                 f"The stop is durably recorded and no gate is released until an explicit resume "
                 f"clears it; {detail}",
                 f"Inspect the run; {_resume_command(program, run)} clears the stop explicitly",
                 run_id=run.run_id, supervisor=reached, live_invocation=live))
    return EXIT_OK


# worker --------------------------------------------------------------------

def _invocation_context(path: str):
    data = _read_input(path, "--invocation")
    try:
        invocation = protocol.parse_invocation(data)
        checkout = state.discover_checkout(invocation.workspace)
    except (protocol.ProtocolError, state.StateError) as exc:
        raise invalid(str(exc), "Pass the prepared invocation file of the active invocation") from None
    body = state.lookup_body(checkout, invocation.body)
    if (body is None or body.record != invocation.record
            or body.dir != invocation.data()["operational_dir"]):
        raise invalid("the invocation does not belong to a registered body of its checkout",
                      "Pass the prepared invocation file of the active invocation")
    run = state.Run(body, invocation.run_id)
    stored = state.read_invocation(run, invocation.invocation_id)
    if stored is None or stored.document != invocation.document:
        raise invalid("the invocation file is not a prepared invocation recorded for this body",
                      "Pass the prepared invocation file of the active invocation")
    return invocation, body, run


def _no_response(invocation_id: str, action: str, exc: Exception, detail: str) -> Failure:
    return Failure(EXIT_UNRESOLVED, "no-response",
                   f"The supervisor of invocation {invocation_id} did not answer the {action}: {exc}",
                   f"Its outcome is unknown; inspect the body's barriers before retrying ({detail})")


def _ask(invocation, message: dict, timeout: float) -> dict:
    return control.request(invocation.control_socket, dict(message, schema_version=1), timeout)


def _answer(command: str, response: dict, result: str, **fields) -> int:
    if response.get("ok"):
        emit(outcome(command, result, response.get("reason", f"{command} accepted"),
                     "Continue the coordinator's work", **fields))
        return EXIT_OK
    kind = response.get("error")
    code = EXIT_INVALID if kind in ("invalid", "association") else (
        EXIT_UNRESOLVED if kind == "internal" else EXIT_OWNERSHIP)
    raise Failure(code, "invalid-input" if code == EXIT_INVALID else "refused",
                  str(response.get("reason")), "Correct the request or inspect the run's ownership",
                  error=kind)


def _worker_launch_request(invocation, request: dict) -> dict:
    """Use the one existing worker-launch control exchange for every managed caller."""
    data = invocation.data()
    timeout = data["allowance"]["invocation_seconds"] + data["limits"]["grace_seconds"] + 30
    return _ask(invocation, {"op": "worker-launch", "invocation_id": invocation.invocation_id,
                             "request": request, "env": dict(os.environ)}, timeout)


def _offline(body: state.Body, program: str, action):
    """Apply a handle change without a live supervisor, under the body lock."""
    with _owned(body, program):
        try:
            return action()
        except (protocol.ProtocolError, state.AliasRejected) as exc:
            raise invalid(str(exc), "Correct the handle or evidence file") from None
        except state.CorruptRecord:
            raise
        except state.StateError as exc:
            raise invalid(str(exc), "Inspect the body's barriers for the registered handle") from None


def _worker(args, program: str) -> int:
    invocation, body, run = _invocation_context(args.invocation)
    inv_id = invocation.invocation_id
    if args.worker_command == "launch":
        try:
            request = protocol.loads(_read_input(args.request, "--request"), "worker request")
        except protocol.ProtocolError as exc:
            raise invalid(str(exc), "Supply a version 1 worker request") from None
        try:
            response = _worker_launch_request(invocation, request)
        except control.Unreachable:
            raise Failure(EXIT_OWNERSHIP, "ownership-blocked",
                          f"no live supervisor holds invocation {inv_id}; managed workers launch "
                          "only under the active invocation", "Launch workers from the active "
                          "coordinator") from None
        except control.ControlError as exc:
            raise _no_response(inv_id, "worker launch", exc, "a launched managed worker stays an "
                               "ownership barrier until its group is observed gone") from None
        fields = {key: response.get(key) for key in ("worker", "ending", "returncode", "group",
                                                     "signals", "overflow", "stdout", "stderr")}
        return _answer("worker launch", response, "worker-exited" if response.get("ending") ==
                       "exited" else "worker-terminated", **fields)
    if args.worker_command == "register":
        try:
            handle = protocol.loads(_read_input(args.handle, "--handle"), "handle")
        except protocol.ProtocolError as exc:
            raise invalid(str(exc), "Supply a version 1 handle file") from None
        try:
            response = _ask(invocation, {"op": "worker-register", "invocation_id": inv_id,
                                         "handle": handle}, control.CONNECTION_TIMEOUT)
        except control.Unreachable:
            if not isinstance(handle, dict) or "worker" not in handle:
                raise Failure(EXIT_OWNERSHIP, "ownership-blocked",
                              f"no live supervisor holds invocation {inv_id}; a native worker is "
                              "reserved only by the active invocation before dispatch",
                              "Reserve workers from the active coordinator") from None
            barrier = _offline(body, program, lambda: ownership.register_native(
                body, run.run_id, inv_id, handle))
            response = {"ok": True, "reason": "handle attached without a live supervisor",
                        "worker": barrier["id"], "state": barrier["state"]}
        except control.ControlError as exc:
            raise _no_response(inv_id, "worker registration", exc, "the handle may or may not be "
                               "recorded") from None
        return _answer("worker register", response,
                       "reserved" if response.get("state") == "pending" else "registered",
                       worker=response.get("worker"), state=response.get("state"))
    evidence = _read_input(args.evidence, "--evidence")
    source = os.path.abspath(args.evidence)
    try:
        text = evidence.decode("utf-8")
    except UnicodeDecodeError:
        raise invalid("the evidence file is not UTF-8 JSON", "Supply version 1 terminal evidence") from None
    try:
        response = _ask(invocation, {"op": "worker-settle", "invocation_id": inv_id,
                                     "worker": args.worker, "evidence": text, "source": source},
                        control.CONNECTION_TIMEOUT)
    except control.Unreachable:
        barrier = _offline(body, program, lambda: ownership.settle_native(
            body, inv_id, args.worker, evidence, source))
        response = {"ok": True, "reason": "native handle settled from terminal evidence without a "
                    "live supervisor", "worker": barrier["id"], "state": barrier["state"]}
    except control.ControlError as exc:
        raise _no_response(inv_id, "worker settlement", exc, "the handle may or may not be "
                           "settled") from None
    return _answer("worker settle", response, "settled", worker=response.get("worker"),
                   state=response.get("state"))


# Inspection ----------------------------------------------------------------

def _inspect(args, program: str) -> int:
    if not args.json:
        emit(outcome("inspect", "invalid-input", "inspect requires --json; no other output "
                     "format exists", "Repeat the command with --json"))
        return EXIT_INVALID
    try:
        body_id = protocol.validate_body(args.body, "--body")
        run_id = None if args.run is None else protocol.validate_run_id(args.run, "--run")
        checkout = state.discover_checkout(os.path.abspath(args.workspace))
    except (protocol.ProtocolError, state.StateError) as exc:
        emit(outcome("inspect", "invalid-input", str(exc),
                     "Correct the workspace, body or run argument"))
        return EXIT_INVALID
    try:
        report = inspect_body(checkout, body_id, run_id, program)
    except UnknownRun as exc:
        emit(outcome("inspect", "invalid-input", str(exc),
                     "Inspect without --run to list recorded runs"))
        return EXIT_INVALID
    except (state.StateError, protocol.ProtocolError) as exc:
        emit(outcome("inspect", "unreadable-state", str(exc),
                     "Preserve the operational directory for diagnosis; no runner command "
                     "repairs committed records"))
        return EXIT_UNRESOLVED
    except OSError as exc:
        emit(outcome("inspect", "unreadable-state",
                     f"operational state could not be read: {type(exc).__name__}: {exc}",
                     "Check access to the checkout's Git directory and preserve the operational "
                     "directory for diagnosis; no runner command repairs committed records"))
        return EXIT_UNRESOLVED
    emit(report)
    return EXIT_OK


def _attempts(journal: list) -> list:
    attempts = {}
    for entry in journal:
        if entry["type"] not in ("reservation", "receipt"):
            continue
        attempt = attempts.setdefault(entry["invocation_id"], {
            "invocation_id": entry["invocation_id"], "kind": entry["kind"], "reservation": None,
            "reconciles": None, "receipt": None, "outcome": None, "disposition": None})
        if entry["type"] == "reservation":
            attempt.update(reservation=entry["seq"], reconciles=entry.get("reconciles"))
        else:
            attempt.update(receipt=entry["seq"], outcome=entry["outcome"],
                           disposition=entry["disposition"])
    return list(attempts.values())


STALE_NOTE = ("no invocation of this run is running: no reserved attempt is both without a receipt "
              "and covered by an unsettled process barrier, so its supervisor ended before "
              "recording this status (or is recording it now)")


def _unsettled_attempts(body: state.Body, journal: list) -> tuple[list, list]:
    """Reserved attempts without a receipt: (possibly running, certainly not running).

    An attempt can still be running while its coordinator barrier is unsettled; a settled
    barrier means its process group is gone and a missing one that it never launched.
    """
    running, ended = [], []
    for entry in journal:
        if entry["type"] != "reservation" or state.receipt_for(journal, entry["invocation_id"]):
            continue
        barrier = ownership.read_barrier(body, entry["invocation_id"])
        live = barrier is not None and barrier["state"] != "settled"
        (running if live else ended).append(entry["invocation_id"])
    return running, ended


def _status_receipt(journal: list, status: dict) -> dict | None:
    seq = status["receipt"]
    if seq is None:
        return None
    if seq > len(journal) or journal[seq - 1]["type"] != "receipt":
        raise state.CorruptRecord(f"status references journal entry {seq}, which is not a "
                                  "committed receipt")
    receipt = journal[seq - 1]
    if status["disposition"] is not None and (
            receipt["outcome"] != "returned" or receipt["disposition"] != status["disposition"]
            or receipt["checkpoint"] != status["checkpoint"]):
        raise state.CorruptRecord(f"status disagrees with its receipt (journal entry {seq})")
    return receipt


def inspect_body(checkout: protocol.Checkout, body_id: str, run_id: str | None,
                 program: str) -> dict:
    """Compose the inspection report from committed records; opens files read-only."""
    report = {
        "schema_version": 1, "command": "inspect", "outcome": "inspected",
        "workspace": checkout.workspace, "body": body_id, "observation": OBSERVATION,
        "operational_records": "absent", "operational_dir": None, "record": None, "runs": [],
        "run_id": None, "execution_status": None, "disposition": None, "checkpoint": None,
        "stopping_reason": None, "questions": [], "allowance": None, "attempts": [],
        "unresolved_attempt": None, "temporaries": [], "barriers": [], "stop_requested": False,
        "status_stale": False, "recorded_execution_status": None,
    }
    start = [program, "start", "--request", "REQUEST.json"]
    body = state.lookup_body(checkout, body_id)
    if body is None:
        report.update(
            reason=f"No operational records exist for body {body_id} in this checkout; it has "
                   "no runtime participation",
            next_action="Start a run with a version 1 request, or continue through the "
                        "explicit sequential path",
            next_command=start)
        return report
    runs = state.list_runs(body)
    report.update(operational_records="present", operational_dir=body.dir, record=body.record,
                  runs=runs, temporaries=state.list_temporaries(body),
                  barriers=[{"barrier": doc, "required": ownership.required_observation(body, doc)}
                            for doc in ownership.unresolved(body)])
    if run_id is not None and run_id not in runs:
        raise UnknownRun(f"run {run_id} has no committed operational records for body {body_id}")
    selected = run_id or state.current_run_id(body)
    if selected is None:
        if runs:
            report.update(reason="No current-run pointer is committed", next_command=None,
                          next_action="Inspect one of the listed runs with --run RUN")
        else:
            report.update(reason="The body is registered for runtime participation but no run "
                                 "is recorded",
                          next_action="Start a run with a version 1 request", next_command=start)
        return report
    if selected not in runs:
        raise state.CorruptRecord(f"current-run pointer names {selected}, which has no "
                                  "committed request")
    run = state.Run(body, selected)
    request = state.read_request(run)
    status = state.read_status(run)
    journal = state.read_journal(run)
    returned = [entry for entry in journal
                if entry["type"] == "receipt" and entry["outcome"] == "returned"]
    pending = recovery.unresolved_attempt(selected, journal)
    report.update(run_id=selected, attempts=_attempts(journal),
                  allowance=state.compute_allowance(request["limits"], journal).to_json(),
                  checkpoint=returned[-1]["checkpoint"] if returned else None,
                  unresolved_attempt=pending.to_json() if pending else None,
                  stop_requested=ownership.stop_requested(run))
    if status is None:
        report.update(reason="The run request is committed without an execution status; no "
                             "launch outcome is recorded",
                      next_action="Resume the run so the runner reconciles its recorded state",
                      next_command=state.next_command(program, run, None))
        return report
    receipt = _status_receipt(journal, status)
    spent = bool(pending and pending.spent)
    receipts = [entry for entry in journal if entry["type"] == "receipt"]
    # A live supervisor records `running` again as soon as it commits a receipt, so a
    # `running` status that predates this run's last receipt is one it never recorded.
    behind = status["receipt"] != (receipts[-1]["seq"] if receipts else None)
    running, ended = _unsettled_attempts(body, journal)
    if status["execution_status"] == "running" and not running and (ended or behind):
        derived = supervisor.settled_status(run, program)
        last = receipts[-1] if receipts else None
        disposition = last["disposition"] if last and last["outcome"] == "returned" else None
        report.update(status_stale=True, recorded_execution_status=status["execution_status"],
                      execution_status=derived["execution"], disposition=disposition,
                      stopping_reason=derived["stopping_reason"],
                      reason=f"The recorded status is running, but {STALE_NOTE}. "
                             + derived["reason"],
                      next_action=derived["next_action"],
                      next_command=state.next_command(
                          program, run, dict(status, execution_status=derived["execution"],
                                             disposition=disposition), spent=spent))
        if disposition == "await-decision":
            report["questions"] = last["result"]["questions"]
        return report
    report.update(execution_status=status["execution_status"], disposition=status["disposition"],
                  stopping_reason=status["stopping_reason"], reason=status["reason"],
                  next_action=status["next_action"],
                  next_command=state.next_command(program, run, status, spent=spent))
    if (status["execution_status"] == "ownership-blocked" and not report["barriers"]
            and ownership.list_barriers(body)):
        # `barriers` beside this is recomputed live from the barrier records, so replaying a
        # stored next action that still instructs settling a now-settled handle would
        # contradict it. Once every barrier this body recorded is settled, derive the action
        # and command from what the records now imply instead of replaying stored text.
        derived = supervisor.settled_status(run, program)
        last = receipts[-1] if receipts else None
        disposition = last["disposition"] if last and last["outcome"] == "returned" else None
        report.update(reason=derived["reason"], next_action=derived["next_action"],
                      next_command=state.next_command(
                          program, run, dict(status, execution_status=derived["execution"],
                                             disposition=disposition), spent=spent))
    if status["checkpoint"] is not None:
        report["checkpoint"] = status["checkpoint"]
    if status["disposition"] == "await-decision" and receipt is not None:
        report["questions"] = receipt["result"]["questions"]
    return report
