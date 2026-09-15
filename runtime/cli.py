"""weforge-run command line: argument parsing and read-only inspection.

Exit codes: 0 usable result or completed inspection, 2 invalid input/preflight,
3 ownership blocked, 4 stop/limit, 5 unresolved failure or unreadable state.
Machine output always carries a reason and next action. Task 1a implements
inspect only; every other command parses and exits 2 until Task 1b.
"""
from __future__ import annotations

import argparse
import os
import sys
from typing import Sequence

from . import protocol, state

EXIT_OK = 0
EXIT_INVALID = 2
EXIT_OWNERSHIP = 3
EXIT_STOPPED = 4
EXIT_UNRESOLVED = 5
OBSERVATION = ("Committed operational records only; read-only inspection does not probe locks, "
               "processes, sockets or supervisor liveness")


class UsageError(Exception):
    pass


class UnknownRun(state.StateError):
    pass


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


def main(argv: Sequence[str] | None = None, *, program: str = "weforge-run") -> int:
    try:
        args = build_parser().parse_args(argv)
    except UsageError as exc:
        emit(outcome(None, "invalid-input", str(exc),
                     "Correct the arguments; run weforge-run --help for usage"))
        return EXIT_INVALID
    if args.command == "inspect":
        return _inspect(args, program)
    name = " ".join(filter(None, (args.command, getattr(args, "worker_command", None))))
    emit(outcome(name, "not-implemented", f"weforge-run {name} is not implemented until Task 1b",
                 "Use inspect for read-only discovery, or the explicit sequential path, "
                 "until Task 1b provides this command"))
    return EXIT_INVALID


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
            "receipt": None, "outcome": None, "disposition": None})
        if entry["type"] == "reservation":
            attempt["reservation"] = entry["seq"]
        else:
            attempt.update(receipt=entry["seq"], outcome=entry["outcome"],
                           disposition=entry["disposition"])
    return list(attempts.values())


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
        "temporaries": [],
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
                  runs=runs, temporaries=state.list_temporaries(body))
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
    report.update(run_id=selected, attempts=_attempts(journal),
                  allowance=state.compute_allowance(request["limits"], journal).to_json(),
                  checkpoint=returned[-1]["checkpoint"] if returned else None)
    if status is None:
        report.update(reason="The run request is committed without an execution status; no "
                             "launch outcome is recorded",
                      next_action="Resume the run so the runner reconciles its recorded state",
                      next_command=state.next_command(program, run, None))
        return report
    receipt = _status_receipt(journal, status)
    report.update(execution_status=status["execution_status"], disposition=status["disposition"],
                  stopping_reason=status["stopping_reason"], reason=status["reason"],
                  next_action=status["next_action"],
                  next_command=state.next_command(program, run, status))
    if status["checkpoint"] is not None:
        report["checkpoint"] = status["checkpoint"]
    if status["disposition"] == "await-decision" and receipt is not None:
        report["questions"] = receipt["result"]["questions"]
    return report
