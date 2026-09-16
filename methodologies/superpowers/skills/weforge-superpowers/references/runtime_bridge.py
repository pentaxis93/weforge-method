#!/usr/bin/env python3
"""Submit a method return to a live weforge-run supervisor.

This is the method side of the runtime boundary. The runner owns operational
facts and never parses Markdown; this bridge owns the Markdown boundary: it
reads the owning record back, validates the runtime-specific current-advance
block (explicit run, invocation and checkpoint identities, `Phase: returned` and
the block's own matching completion marker), hashes the exact record bytes and
submits one version 1 result over the run's control socket. The supervisor
stores it atomically, so the coordinator needs no write access to Git metadata.

It deliberately does not import the runner. The installed method payload is a
skill directory that travels on its own, and the runner is a separate
distribution that may be absent, pinned elsewhere or unimportable from here; the
control exchange is a small, fully specified wire contract (one JSON object out,
the write side shut down, one JSON object back), so it is reimplemented here
rather than imported. The runner must not depend on the method, and the method
must not depend on the runner's Python packaging.

This bridge never writes the owning record. When a return cannot be emitted the
last complete checkpoint and its linked evidence stay exactly as the method left
them, and the failure names what must be reconciled.

    runtime_bridge.py verify    --invocation INVOCATION.json
    runtime_bridge.py preflight --invocation INVOCATION.json
    runtime_bridge.py submit    --invocation INVOCATION.json
                                --disposition continue|await-decision|blocked|fulfilled
                                --reason TEXT --next-action TEXT
                                [--checkpoint ID] [--evidence PATH]... [--questions FILE]

Exit codes: 0 accepted; 2 invalid input or an unusable prepared invocation;
3 the record or its current-advance block cannot produce a valid result;
4 the supervisor refused the association (a stale or inactive invocation);
5 the control socket is unreachable or the exchange failed.

Python 3.11+ standard library only.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import socket
import stat
import sys

sys.dont_write_bytecode = True

SCHEMA_VERSION = 1
DISPOSITIONS = ("continue", "await-decision", "blocked", "fulfilled")
HEADING = "### Current advance"
MARKER = "Checkpoint complete:"
REQUIRED = ("protocol_version", "run_id", "invocation_id", "workspace", "body", "record",
            "control_socket")
TEMPORARY_MARKS = (".next.", ".read.")
TIMEOUT = 30.0
MAX_MESSAGE = 16 * 1024 * 1024

EXIT_OK = 0
EXIT_INVALID = 2
EXIT_CHECKPOINT = 3
EXIT_ASSOCIATION = 4
EXIT_CONTROL = 5


class BridgeError(Exception):
    """A failure with the exit code that describes it."""

    def __init__(self, code: int, message: str):
        super().__init__(message)
        self.code = code


def _unique(pairs):
    seen = {}
    for key, value in pairs:
        if key in seen:
            raise ValueError(f"duplicate key {key!r}")
        seen[key] = value
    return seen


def _reject_constant(name):
    raise ValueError(f"{name} is not a finite JSON number")


def loads(data, what: str, code: int = EXIT_INVALID):
    """Parse JSON rejecting duplicate keys and non-finite numbers, as the runner does."""
    try:
        text = data.decode("utf-8") if isinstance(data, (bytes, bytearray)) else data
        return json.loads(text, object_pairs_hook=_unique, parse_constant=_reject_constant)
    except (UnicodeDecodeError, ValueError, RecursionError) as exc:
        raise BridgeError(code, f"{what} is not valid UTF-8 JSON: {exc}") from None


# The prepared invocation ----------------------------------------------------

def read_invocation(path: str) -> dict:
    """Read the prepared invocation the runner wrote for this coordinator."""
    try:
        data = Path(path).read_bytes()
    except OSError as exc:
        raise BridgeError(EXIT_INVALID,
                          f"the prepared invocation {path} is unreadable: {exc}") from None
    document = loads(data, f"the prepared invocation {path}")
    if not isinstance(document, dict):
        raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} is not an object")
    missing = [field for field in REQUIRED if field not in document]
    if missing:
        raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} is missing required "
                                        f"field(s): {', '.join(missing)}")
    if document["protocol_version"] != SCHEMA_VERSION:
        raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} uses protocol version "
                                        f"{document['protocol_version']!r}; this bridge speaks "
                                        f"version {SCHEMA_VERSION}")
    for field in ("run_id", "invocation_id", "workspace", "body", "record", "control_socket"):
        if not isinstance(document[field], str) or not document[field]:
            raise BridgeError(EXIT_INVALID,
                              f"the prepared invocation {path} has no usable {field}")
    answers = document.get("answers", [])
    if not isinstance(answers, list):
        raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} has malformed answers")
    document["answers"] = answers
    return document


# The owning record ----------------------------------------------------------

def read_record(invocation: dict) -> bytes:
    """Read the exact authoritative bytes of the owning record.

    The runner re-reads and re-hashes the same path after the process group
    ends, so this resolves the canonical regular file and follows no symlink.
    """
    path = os.path.join(invocation["workspace"], invocation["record"])
    if os.path.realpath(path) != path:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the owning record {invocation['record']} does not resolve to its "
                          "canonical path; reconcile discovery before returning")
    try:
        handle = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC)
    except OSError as exc:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the owning record {invocation['record']} is unreadable: {exc}; the "
                          "last complete checkpoint is preserved") from None
    with os.fdopen(handle, "rb") as opened:
        if not stat.S_ISREG(os.fstat(opened.fileno()).st_mode):
            raise BridgeError(EXIT_CHECKPOINT,
                              f"the owning record {invocation['record']} is not a regular file")
        return opened.read()


def abandoned_temporaries(invocation: dict) -> list:
    """Replacement temporaries left beside the owning record; never authoritative."""
    path = Path(invocation["workspace"], invocation["record"])
    try:
        siblings = sorted(entry.name for entry in path.parent.iterdir())
    except OSError:
        return []
    return [name for name in siblings
            if name != path.name and name.startswith(path.name)
            and any(mark in name[len(path.name):] for mark in TEMPORARY_MARKS)]


def parse_block(text: str) -> tuple:
    """Return (fields, marker, block text) for the one current-advance block.

    The block runs from its heading to its own matching completion marker and
    ends at the next heading: a marker in another block or an example never
    completes this one.
    """
    lines = text.splitlines()
    starts = [number for number, line in enumerate(lines) if line.strip() == HEADING]
    if not starts:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the owning record has no '{HEADING}' block; a runtime return requires "
                          "one complete current-advance block")
    if len(starts) > 1:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the owning record has {len(starts)} '{HEADING}' blocks; exactly one is "
                          "authoritative, so reconcile them before returning")
    start = starts[0]
    end = len(lines)
    for number in range(start + 1, len(lines)):
        if lines[number].startswith("### "):
            end = number
            break
    fields, marker, block, label = {}, None, [], None
    for line in lines[start + 1:end]:
        block.append(line)
        if line.startswith(MARKER):
            marker = line[len(MARKER):].strip()
            break
        if not line.strip():
            label = None
            continue
        if line[:1].isspace() and label:  # a continuation of the previous field
            fields[label] = f"{fields[label]} {line.strip()}"
            continue
        name, separator, value = line.partition(":")
        if separator and name.strip():
            label = name.strip().lower()
            fields[label] = value.strip()
        else:
            label = None
    return fields, marker, "\n".join(block)


def validate_block(invocation: dict, record: bytes, wanted: str | None) -> str:
    """Validate the read-back block and return the checkpoint ID it completed."""
    try:
        text = record.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise BridgeError(EXIT_CHECKPOINT, f"the owning record is not UTF-8: {exc}") from None
    fields, marker, block = parse_block(text)
    leftovers = abandoned_temporaries(invocation)
    note = ""
    if leftovers:
        note = (f" Abandoned replacement temporaries remain beside the record "
                f"({', '.join(leftovers)}); they are never authoritative, so recover the "
                "checkpoint from observed facts instead of from a candidate.")
    if marker is None:
        raise BridgeError(EXIT_CHECKPOINT,
                          "the current-advance block has no matching completion marker of its own; "
                          "an incomplete block cannot produce a valid result, and the last complete "
                          "checkpoint stands." + note)
    missing = [name for name in ("invocation", "run", "checkpoint", "phase") if name not in fields]
    if missing:
        raise BridgeError(EXIT_CHECKPOINT,
                          "the current-advance block is missing required runtime field(s): "
                          f"{', '.join(missing)}. A runtime return names its run, invocation, "
                          "checkpoint and phase explicitly." + note)
    if marker != fields["checkpoint"]:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the completion marker {marker!r} does not match the block's checkpoint "
                          f"{fields['checkpoint']!r}; a mismatched marker does not complete this "
                          "checkpoint." + note)
    if fields["phase"] != "returned":
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the current-advance block records phase {fields['phase']!r}; only a "
                          "returned checkpoint carries a result's disposition.")
    if fields["invocation"] != invocation["invocation_id"]:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the block's invocation {fields['invocation']!r} is not this prepared "
                          f"invocation {invocation['invocation_id']!r}; a stale checkpoint cannot "
                          "return for this advance.")
    if fields["run"] != invocation["run_id"]:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the block's run {fields['run']!r} is not this run "
                          f"{invocation['run_id']!r}.")
    if wanted is not None and wanted != fields["checkpoint"]:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the returned checkpoint {wanted!r} is not the one read back from the "
                          f"record ({fields['checkpoint']!r}).")
    unacknowledged = [answer.get("id") for answer in invocation["answers"]
                      if isinstance(answer, dict) and str(answer.get("id")) not in block]
    if unacknowledged:
        raise BridgeError(EXIT_CHECKPOINT,
                          "the returned checkpoint does not acknowledge the supplied answer(s) "
                          f"{', '.join(str(name) for name in unacknowledged)}; record each answer "
                          "and its source against the question ID before returning, so no supplied "
                          "answer is silently consumed.")
    return fields["checkpoint"]


def read_questions(path: str | None, disposition: str) -> list:
    """Read saved questions; await-decision requires them and the others forbid them."""
    questions = []
    if path is not None:
        try:
            data = Path(path).read_bytes()
        except OSError as exc:
            raise BridgeError(EXIT_INVALID,
                              f"the questions file {path} is unreadable: {exc}") from None
        document = loads(data, f"the questions file {path}")
        questions = document.get("questions", document) if isinstance(document, dict) else document
        if not isinstance(questions, list):
            raise BridgeError(EXIT_INVALID, f"{path} must hold a list of saved questions")
    if disposition == "await-decision" and not questions:
        raise BridgeError(EXIT_CHECKPOINT,
                          "await-decision requires the saved question(s) that block the next "
                          "advance; supply them with --questions")
    if disposition != "await-decision" and questions:
        raise BridgeError(EXIT_INVALID,
                          f"questions are carried only by await-decision, not {disposition}")
    return questions


# The control exchange -------------------------------------------------------

def exchange(path: str, message: dict, timeout: float = TIMEOUT) -> dict:
    """One JSON object out, the write side shut down, one JSON object back.

    The run directory is longer than the Unix socket path limit, so the socket
    is reached through the directory's own file descriptor.
    """
    directory, name = os.path.dirname(path) or ".", os.path.basename(path)
    try:
        opened = os.open(directory, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
    except OSError as exc:
        raise BridgeError(EXIT_CONTROL, f"the run's control directory {directory} is unreachable: "
                                        f"{exc}; no live supervisor owns this invocation") from None
    connection = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM | socket.SOCK_CLOEXEC)
    connection.settimeout(timeout)
    chunks, size = [], 0
    try:
        try:
            connection.connect(f"/proc/self/fd/{opened}/{name}")
        finally:
            os.close(opened)
        connection.sendall(json.dumps(message, allow_nan=False).encode("utf-8"))
        connection.shutdown(socket.SHUT_WR)
        while True:
            chunk = connection.recv(65536)
            if not chunk:
                break
            size += len(chunk)
            if size > MAX_MESSAGE:
                raise BridgeError(EXIT_CONTROL, "the control response exceeds the message limit")
            chunks.append(chunk)
    except TimeoutError:
        raise BridgeError(EXIT_CONTROL,
                          f"no control response from {path} within {timeout} seconds") from None
    except OSError as exc:
        raise BridgeError(EXIT_CONTROL, f"the control exchange with {path} failed: {exc}; the "
                                        "supervisor may have ended") from None
    finally:
        connection.close()
    response = loads(b"".join(chunks), "the control response", EXIT_CONTROL)
    if not isinstance(response, dict):
        raise BridgeError(EXIT_CONTROL, "the control response is not an object")
    if not response.get("ok"):
        raise BridgeError(EXIT_ASSOCIATION,
                          f"the supervisor refused {message['op']} "
                          f"({response.get('error', 'unknown')}): "
                          f"{response.get('reason', 'no reason given')}")
    return response


def verify(invocation: dict) -> dict:
    """Confirm this invocation is the live one before any return is emitted."""
    return exchange(invocation["control_socket"],
                    {"schema_version": SCHEMA_VERSION, "op": "verify",
                     "invocation_id": invocation["invocation_id"]})


# Commands -------------------------------------------------------------------

def command_verify(args) -> int:
    invocation = read_invocation(args.invocation)
    response = verify(invocation)
    json.dump({"bridge": "verify", "invocation_id": invocation["invocation_id"],
               "run_id": invocation["run_id"], "record": invocation["record"],
               "remaining_seconds": response.get("remaining_seconds"),
               "reason": "this invocation is the live one"}, sys.stdout, indent=2)
    sys.stdout.write("\n")
    return EXIT_OK


def command_preflight(args) -> int:
    """Probe that the configured permissions read the context and reach the socket."""
    invocation = read_invocation(args.invocation)
    unreadable = []
    entry = invocation.get("entry") or {}
    context = invocation.get("context") or {}
    wanted = [*(entry.get("files") or []), *(context.get("references") or [])]
    if context.get("spec"):
        wanted.append(context["spec"])
    for relative in wanted:
        path = os.path.join(invocation["workspace"], relative)
        try:
            with open(path, "rb") as handle:
                handle.read(1)
        except OSError as exc:
            unreadable.append(f"{relative} ({exc.strerror})")
    try:
        read_record(invocation)
    except BridgeError as exc:
        unreadable.append(str(exc))
    if unreadable:
        raise BridgeError(EXIT_CHECKPOINT,
                          "the configured harness permissions do not read this invocation's "
                          f"context: {'; '.join(unreadable)}. An inaccessible input is an explicit "
                          "unsupported configuration; report it instead of broadening access.")
    response = verify(invocation)
    json.dump({"bridge": "preflight", "invocation_id": invocation["invocation_id"],
               "context_files": len(wanted), "control_socket": "reachable",
               "remaining_seconds": response.get("remaining_seconds")}, sys.stdout, indent=2)
    sys.stdout.write("\n")
    return EXIT_OK


def command_submit(args) -> int:
    invocation = read_invocation(args.invocation)
    if args.disposition not in DISPOSITIONS:
        raise BridgeError(EXIT_INVALID,
                          f"--disposition must be exactly one of {', '.join(DISPOSITIONS)}")
    questions = read_questions(args.questions, args.disposition)
    verify(invocation)  # never emit a return for an invocation that is no longer live
    record = read_record(invocation)
    checkpoint = validate_block(invocation, record, args.checkpoint)
    result = {
        "schema_version": SCHEMA_VERSION,
        "run_id": invocation["run_id"],
        "invocation_id": invocation["invocation_id"],
        "workspace": invocation["workspace"],
        "body": invocation["body"],
        "checkpoint": {"id": checkpoint, "phase": "returned", "record": invocation["record"],
                       "sha256": hashlib.sha256(record).hexdigest()},
        "disposition": args.disposition,
        "reason": args.reason,
        "next_action": args.next_action,
        "evidence": list(args.evidence or []),
        "questions": questions,
    }
    response = exchange(invocation["control_socket"],
                        {"schema_version": SCHEMA_VERSION, "op": "submit",
                         "invocation_id": invocation["invocation_id"], "result": result})
    json.dump({"bridge": "submit", "invocation_id": invocation["invocation_id"],
               "checkpoint": checkpoint, "disposition": response.get("disposition"),
               "result_path": response.get("result_path"),
               "reason": "the supervisor stored this result"}, sys.stdout, indent=2)
    sys.stdout.write("\n")
    return EXIT_OK


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="runtime_bridge.py", description=__doc__.split("\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("verify", "preflight"):
        command = commands.add_parser(name)
        command.add_argument("--invocation", required=True)
    submit = commands.add_parser("submit")
    submit.add_argument("--invocation", required=True)
    submit.add_argument("--disposition", required=True)
    submit.add_argument("--reason", required=True)
    submit.add_argument("--next-action", dest="next_action", required=True)
    submit.add_argument("--checkpoint")
    submit.add_argument("--evidence", action="append", default=[])
    submit.add_argument("--questions")
    return parser


def main(argv=None) -> int:
    args = build_parser().parse_args(argv)
    handlers = {"verify": command_verify, "preflight": command_preflight, "submit": command_submit}
    try:
        return handlers[args.command](args)
    except BridgeError as exc:
        sys.stderr.write(f"runtime_bridge: {exc}\n")
        return exc.code


if __name__ == "__main__":
    sys.exit(main())
