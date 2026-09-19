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

`submit` never writes the owning record. The separate `checkpoint` command is
the bridge-local, guarded writer for a managed stage: it verifies the live
invocation, compares the expected record digest twice, atomically replaces the
one complete current block, and reads the completed replacement back.

    runtime_bridge.py verify    --invocation INVOCATION.json
    runtime_bridge.py preflight --invocation INVOCATION.json
    runtime_bridge.py submit    --invocation INVOCATION.json
                                --disposition continue|await-decision|blocked|fulfilled
                                --reason TEXT --next-action TEXT
                                [--checkpoint ID] [--evidence PATH]... [--questions FILE]
    runtime_bridge.py checkpoint --invocation INVOCATION.json --phase PHASE
                                --expected-sha256 DIGEST --notes JSON_OBJECT

Exit codes: 0 accepted; 2 invalid input, an unusable prepared invocation, or an
unsupported configuration (unreadable context, or harness permissions that refuse
the control-socket connect); 3 the record or its current-advance block cannot
produce a valid result; 4 the supervisor refused the association (a stale or
inactive invocation); 5 the control socket is unreachable or the exchange failed.

Python 3.11+ standard library only.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import socket
import stat
import sys
import tempfile

sys.dont_write_bytecode = True

SCHEMA_VERSION = 1
DISPOSITIONS = ("continue", "await-decision", "blocked", "fulfilled")
HEADING = "### Current advance"
MARKER = "Checkpoint complete:"
ATX_HEADING = re.compile(r"#{1,6}\s")
FENCE = re.compile(r"(`{3,}|~{3,})(.*)$")
ACKNOWLEDGED_FIELDS = ("decisions", "answers")
QUESTION_REQUIRED = ("id", "text", "blocked_work")
QUESTION_OPTIONAL = ("context", "options")
QUESTION_ID = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9._-]{0,62}[A-Za-z0-9])?")
# The advance state contract's own vocabulary, named in a refusal so the retry
# both real backends paid on their first await-decision is answered locally.
QUESTION_ALIASES = {"question": "text", "why_unsettled": "context",
                    "dependent_work": "blocked_work", "independent_work": "blocked_work",
                    "independent_work_permitted": "blocked_work"}
REQUIRED = ("protocol_version", "run_id", "invocation_id", "workspace", "body", "record",
            "control_socket", "assignment")
TEMPORARY_MARKS = (".next.", ".read.")
TIMEOUT = 30.0
MAX_MESSAGE = 16 * 1024 * 1024
CHECKPOINT_PHASES = ("prepared", "in-progress", "returned")
NOTE_FIELDS = {"observation": "Observation", "execution": "Execution observations",
               "decisions": "Decisions", "evidence": "Evidence",
               "continuation": "Continuation"}

EXIT_OK = 0
EXIT_INVALID = 2
EXIT_CHECKPOINT = 3
EXIT_ASSOCIATION = 4
EXIT_CONTROL = 5

# The supervisor's refusal kinds, mapped so a caller can branch on the exit code
# rather than on the reason text. An unknown kind stays an unresolved control
# failure rather than being reported as a stale invocation.
ERROR_EXITS = {"association": EXIT_ASSOCIATION, "inactive": EXIT_ASSOCIATION,
               "invalid": EXIT_INVALID, "rejected": EXIT_INVALID,
               "internal": EXIT_CONTROL}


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
    if document["protocol_version"] not in (1, 2):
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
    for index, answer in enumerate(answers):
        if not isinstance(answer, dict):
            raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} has malformed answers[{index}]")
        for name in ("id", "answer", "source"):
            if not isinstance(answer.get(name), str) or not answer[name].strip():
                raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} has malformed "
                                  f"answers[{index}].{name}")
    assignment = document["assignment"]
    if not isinstance(assignment, dict) or not isinstance(assignment.get("work"), str) \
            or not assignment["work"].strip():
        raise BridgeError(EXIT_INVALID, f"the prepared invocation {path} has malformed assignment.work")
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


def fence_mark(line: str):
    """(character, length, info) of a code-fence line, or None.

    A fence may be indented up to three spaces; a closing fence repeats the same
    character at least as many times and carries no info string.
    """
    stripped = line.lstrip(" ")
    if len(line) - len(stripped) > 3:
        return None
    match = FENCE.match(stripped)
    if match is None:
        return None
    return match.group(1)[0], len(match.group(1)), match.group(2).strip()


def field_segments(values: list) -> list:
    """One segment per non-empty line of a field. Lines are never merged.

    An earlier version joined a non-bulleted continuation line into the previous
    segment so that a wrapped value stayed intact. That inferred intent from
    layout, and indentation does not tell two unrelated decisions from one
    wrapped sentence: two adjacent continuation lines merged into a single
    segment, letting a still-pending question be credited with the next
    decision's answer and source. Nothing is merged now, so a wrapped or split
    acknowledgement is refused rather than accepted — the safe direction, since
    this field is the only durable record that a question was answered.
    """
    return [text for text in (value.strip() for value in values) if text]


def parse_block(text: str, note: str = "") -> tuple:
    """Return (fields, segments, marker, block text) for the current-advance block.

    The block runs from its heading to its own matching completion marker and
    ends at the next ATX heading of any level, so a marker or a field line in a
    later section never completes or overrides this block. Fenced code spans
    (``` or ~~~) inside the block are literal content: a heading-like comment, a
    field-like line or a quoted marker inside a fence is never mistaken for
    structure, so a checkpoint may quote command output safely. A repeated field
    label is refused rather than silently resolved last-wins, matching the
    strictness this bridge applies to duplicate keys on the wire.

    `fields` joins each label's continuation lines for whole-value comparisons;
    `segments` keeps every line separate and never merges them, so an
    acknowledgement must be recorded on one line instead of assembled from
    unrelated decisions.

    The scan for the heading is fence-aware for the same reason the block body
    is: a record that *documents* this block format inside a fenced example
    would otherwise be counted as carrying two blocks and every return refused.
    The method's own documents do exactly that.
    """
    lines = text.splitlines()
    starts, scan = [], None
    for number, line in enumerate(lines):
        mark = fence_mark(line)
        if scan is not None:  # inside a fence every line is literal content
            if mark is not None and mark[0] == scan[0] and mark[1] >= scan[1] and not mark[2]:
                scan = None
            continue
        if mark is not None:
            scan = mark
        elif line.strip() == HEADING:
            starts.append(number)
    if not starts:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the owning record has no '{HEADING}' block; a runtime return requires "
                          "one complete current-advance block" + note)
    if len(starts) > 1:
        raise BridgeError(EXIT_CHECKPOINT,
                          f"the owning record has {len(starts)} '{HEADING}' blocks; exactly one is "
                          "authoritative, so reconcile them before returning" + note)
    start = starts[0]
    fields, raw, marker, block, label, fence = {}, {}, None, [], None, None
    for line in lines[start + 1:]:
        mark = fence_mark(line)
        if fence is not None:  # inside a fence every line is literal content
            block.append(line)
            if mark is not None and mark[0] == fence[0] and mark[1] >= fence[1] and not mark[2]:
                fence = None
            continue
        if mark is not None:
            fence, label = mark, None
            block.append(line)
            continue
        if ATX_HEADING.match(line):
            break  # the next section of any level ends this block
        block.append(line)
        if line.startswith(MARKER):
            marker = line[len(MARKER):].strip()
            break
        if not line.strip():
            label = None
            continue
        if line[:1].isspace() and label:  # a continuation of the previous field
            fields[label] = f"{fields[label]} {line.strip()}"
            raw[label].append(line)
            continue
        name, separator, value = line.partition(":")
        if separator and name.strip():
            label = name.strip().lower()
            if label in fields:
                raise BridgeError(EXIT_CHECKPOINT,
                                  f"the current-advance block repeats the field {label!r}; one "
                                  "field cannot carry two values" + note)
            fields[label] = value.strip()
            raw[label] = [value]
        else:
            label = None
    segments = {name: field_segments(values) for name, values in raw.items()}
    return fields, segments, marker, "\n".join(block)


def temporaries_note(invocation: dict) -> str:
    """A sentence naming abandoned candidates, appended to every checkpoint refusal.

    Diagnostic only: if the candidates cannot be listed, the note is omitted so the
    primary refusal and its exit code stand unchanged.
    """
    try:
        leftovers = abandoned_temporaries(invocation)
    except Exception:
        return ""
    if not leftovers:
        return ""
    return (f" Abandoned replacement temporaries remain beside the record "
            f"({', '.join(leftovers)}); they are never authoritative, so recover the "
            "checkpoint from observed facts instead of from a candidate.")


def noted(error: BridgeError, invocation: dict) -> BridgeError:
    """The same refusal and exit code, naming any abandoned candidates."""
    return BridgeError(error.code, f"{error}{temporaries_note(invocation)}")


def acknowledges(segments: dict, answer: dict) -> bool:
    """True when one line of a decision field records this answer's ID, text and source.

    All three must occur on exactly one line — or one bullet item, taken
    unmerged — of the `Decisions`/`Answers` field. Adjacency on a single line is
    what makes the match evidence of recording rather than incidental
    co-occurrence: sources used here are short English words like `caller` or
    `operator` that recur naturally in decision prose, so a field merely saying
    "Q1 is a known caller-visible issue, still pending review" names an ID and a
    source while recording no answer at all. Searching the whole block, the whole
    joined field, or any span assembled across lines would let one decision
    borrow another's wording. The ID is matched as a delimited token because the
    block carries UUIDs a short ID can hide inside.

    The runner clears pending answers on any accepted result and parses no
    Markdown, so this is the sole enforcement of the rule that a failed process
    must never lose or silently consume a supplied answer.
    """
    identifier = str(answer.get("id", "")).strip()
    source = str(answer.get("source", "")).strip()
    text = str(answer.get("answer", "")).strip()
    if not identifier or not source or not text:
        return False
    token = re.compile(rf"(?<![0-9A-Za-z_-]){re.escape(identifier)}(?![0-9A-Za-z_-])")
    for name in ACKNOWLEDGED_FIELDS:
        for segment in segments.get(name, ()):
            folded = segment.casefold()
            if token.search(segment) and source.casefold() in folded and text.casefold() in folded:
                return True
    return False


def validate_block(invocation: dict, record: bytes, wanted: str | None) -> str:
    """Validate the read-back block and return the checkpoint ID it completed."""
    note = temporaries_note(invocation)

    def refusal(message: str) -> BridgeError:
        return BridgeError(EXIT_CHECKPOINT, message + note)

    try:
        text = record.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise refusal(f"the owning record is not UTF-8: {exc}") from None
    fields, segments, marker, _ = parse_block(text, note)
    if marker is None:
        raise refusal("the current-advance block has no matching completion marker of its own; an "
                      "incomplete block cannot produce a valid result, and the last complete "
                      "checkpoint stands.")
    missing = [name for name in ("invocation", "run", "checkpoint", "phase") if name not in fields]
    if missing:
        raise refusal("the current-advance block is missing required runtime field(s): "
                      f"{', '.join(missing)}. A runtime return names its run, invocation, "
                      "checkpoint and phase explicitly.")
    if marker != fields["checkpoint"]:
        raise refusal(f"the completion marker {marker!r} does not match the block's checkpoint "
                      f"{fields['checkpoint']!r}; a mismatched marker does not complete this "
                      "checkpoint.")
    if fields["phase"] != "returned":
        raise refusal(f"the current-advance block records phase {fields['phase']!r}; only a "
                      "returned checkpoint carries a result's disposition.")
    if fields["invocation"] != invocation["invocation_id"]:
        raise refusal(f"the block's invocation {fields['invocation']!r} is not this prepared "
                      f"invocation {invocation['invocation_id']!r}; a stale checkpoint cannot "
                      "return for this advance.")
    if fields["run"] != invocation["run_id"]:
        raise refusal(f"the block's run {fields['run']!r} is not this run "
                      f"{invocation['run_id']!r}.")
    if wanted is not None and wanted != fields["checkpoint"]:
        raise refusal(f"the returned checkpoint {wanted!r} is not the one read back from the "
                      f"record ({fields['checkpoint']!r}).")
    unacknowledged = [str(answer.get("id")) for answer in invocation["answers"]
                      if not (isinstance(answer, dict) and acknowledges(segments, answer))]
    if unacknowledged:
        raise refusal("the returned checkpoint does not acknowledge the supplied answer(s) "
                      f"{', '.join(unacknowledged)} in a "
                      f"{' or '.join(ACKNOWLEDGED_FIELDS)} field; record the question ID, the "
                      "answer text and its supplied source together on exactly one line, or one "
                      "bullet item, so no supplied answer is silently consumed. Lines are never "
                      "joined for this check: an acknowledgement wrapped or split across two "
                      "lines is refused, so keep each one on a single line. Re-stating the open "
                      "question, or naming the ID and source without the answer, is not an "
                      "acknowledgement.")
    return fields["checkpoint"]


# Generated checkpoints -----------------------------------------------------

def _current_bounds(text: str) -> tuple[int, int]:
    """Return character offsets for exactly one complete current block.

    Offsets are character offsets only while decoding/encoding the same UTF-8
    text; surrounding bytes (including CRLF and final newline) are therefore
    retained exactly when the slices are joined again.
    """
    # Parse before locating offsets: this makes the replacement boundary obey the
    # same fence and heading rules as validation.  A literal marker in a fenced
    # example is content, never a truncation point for history preservation.
    _fields, _segments, marker, _block = parse_block(text)
    if marker is None:
        raise BridgeError(EXIT_CHECKPOINT, "the predecessor block is incomplete or ambiguous (has no "
                          "matching completion marker); preserve and reconcile it before generating "
                          "another checkpoint")
    offset, start, fence = 0, None, None
    for line in text.splitlines(keepends=True):
        raw = line.rstrip("\r\n")
        mark = fence_mark(raw)
        if fence is not None:
            if mark is not None and mark[0] == fence[0] and mark[1] >= fence[1] and not mark[2]:
                fence = None
            offset += len(line)
            continue
        if mark is not None:
            fence = mark
        elif raw.strip() == HEADING:
            start = offset
            break
        offset += len(line)
    if start is None:  # parse_block already gave the more specific diagnostic.
        raise BridgeError(EXIT_CHECKPOINT, "the owning record must contain exactly one current "
                          "advance before the bridge can replace it")
    offset = start + len(text[start:].splitlines(keepends=True)[0])
    fence = None
    for line in text[start:].splitlines(keepends=True)[1:]:
        raw = line.rstrip("\r\n")
        mark = fence_mark(raw)
        if fence is not None:
            if mark is not None and mark[0] == fence[0] and mark[1] >= fence[1] and not mark[2]:
                fence = None
        elif mark is not None:
            fence = mark
        elif raw.startswith(MARKER):
            return start, offset + len(line)
        offset += len(line)
    raise BridgeError(EXIT_CHECKPOINT, "the current advance is incomplete; preserve and reconcile it "
                      "before generating another checkpoint")


def _notes(raw: str) -> dict:
    """Read the one strict semantic-notes object accepted by checkpoint.

    Values are rendered only as indented Markdown bullets.  Reject every line
    separator recognized by Python's Markdown-oriented ``splitlines`` rather
    than trying to blacklist field labels: literal punctuation is ordinary
    evidence, while a separator could make it parser structure.
    """
    value = loads(raw, "--notes")
    if not isinstance(value, dict):
        raise BridgeError(EXIT_INVALID, "--notes must be an object with exactly "
                          + ", ".join(NOTE_FIELDS))
    unknown = sorted(set(value) - set(NOTE_FIELDS))
    missing = sorted(set(NOTE_FIELDS) - set(value))
    if unknown or missing:
        details = []
        if unknown:
            details.append("unknown field(s): " + ", ".join(unknown))
        if missing:
            details.append("missing field(s): " + ", ".join(missing))
        raise BridgeError(EXIT_INVALID, "--notes must contain exactly the semantic fields; "
                          + "; ".join(details))
    result = {}
    separators = "\n\r\v\f\x1c\x1d\x1e\x85\u2028\u2029"
    for name in NOTE_FIELDS:
        entries = value[name]
        if not isinstance(entries, list):
            raise BridgeError(EXIT_INVALID, f"--notes.{name} must be an array of single-line strings")
        checked = []
        for index, entry in enumerate(entries):
            if not isinstance(entry, str) or not entry.strip():
                raise BridgeError(EXIT_INVALID, f"--notes.{name}[{index}] must be nonempty text")
            if any(separator in entry for separator in separators):
                raise BridgeError(EXIT_INVALID, f"--notes.{name}[{index}] must be a single-line string")
            checked.append(entry)
        result[name] = checked
    return result


def _next_checkpoint(invocation: dict, text: str) -> str:
    prefix = re.escape(invocation["invocation_id"])
    found = [int(value) for value in re.findall(rf"(?m)^Checkpoint:\s*{prefix}-(\d+)\s*$", text)]
    if len(found) != len(set(found)):
        raise BridgeError(EXIT_CHECKPOINT, "checkpoint suffix history is ambiguous; reconcile it "
                          "before writing another checkpoint")
    return f"{invocation['invocation_id']}-{max(found, default=0) + 1}"


def _replace_record(invocation: dict, expected: bytes, replacement: bytes) -> bytes:
    path = Path(invocation["workspace"], invocation["record"])
    current = read_record(invocation)
    if current != expected:
        raise BridgeError(EXIT_CHECKPOINT, "the owning record changed during checkpoint preparation; "
                          "reconcile the stale edit without overwriting it")
    mode = stat.S_IMODE(path.stat().st_mode)
    fd, temporary = tempfile.mkstemp(prefix=f".{path.name}.next.", dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as output:
            os.fchmod(output.fileno(), mode)
            output.write(replacement)
            output.flush()
            os.fsync(output.fileno())
        # Do this after candidate construction and directly before replacement:
        # otherwise a cooperating writer in that window could be overwritten.
        if read_record(invocation) != expected:
            raise BridgeError(EXIT_CHECKPOINT, "the owning record changed during checkpoint preparation; "
                              "reconcile the stale edit without overwriting it")
        os.replace(temporary, path)
        directory = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
        try:
            os.fsync(directory)
        finally:
            os.close(directory)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)
    return read_record(invocation)


def _managed_stage_context(path: str, action: str) -> None:
    """Reject ambient runtime identity unless it is the owning stage's identity."""
    role = os.environ.get("WEFORGE_ROLE")
    inherited = os.environ.get("WEFORGE_INVOCATION")
    if role == "worker":
        raise BridgeError(EXIT_INVALID, f"a managed worker cannot {action} a runtime "
                          + ("checkpoint" if action == "write" else "result"))
    if inherited and role != "stage":
        raise BridgeError(EXIT_INVALID, "WEFORGE_INVOCATION requires WEFORGE_ROLE=stage; remove "
                          "role-less inherited runtime context and retry from the owning coordinator")
    if role not in (None, "stage"):
        raise BridgeError(EXIT_INVALID, "WEFORGE_ROLE must be stage when runtime context is present")
    if role == "stage" and (not inherited or not os.path.isabs(inherited)
                            or os.path.realpath(inherited) != os.path.realpath(path)):
        raise BridgeError(EXIT_INVALID, f"the {action} invocation conflicts with the runner-provided "
                          "stage context")


def command_checkpoint(args) -> int:
    """Generate a strict managed checkpoint and atomically replace only its block."""
    _managed_stage_context(args.invocation, "write")
    invocation = read_invocation(args.invocation)
    if args.phase not in CHECKPOINT_PHASES:
        raise BridgeError(EXIT_INVALID, "--phase must be one of " + ", ".join(CHECKPOINT_PHASES))
    if not re.fullmatch(r"[0-9a-f]{64}", args.expected_sha256):
        raise BridgeError(EXIT_INVALID, "--expected-sha256 must be a lowercase SHA-256 digest")
    verify(invocation)
    expected = read_record(invocation)
    if hashlib.sha256(expected).hexdigest() != args.expected_sha256:
        raise BridgeError(EXIT_CHECKPOINT, "the expected record digest is stale; re-read and "
                          "reconcile before checkpoint replacement")
    try:
        text = expected.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise BridgeError(EXIT_CHECKPOINT, f"the owning record is not UTF-8: {exc}") from None
    try:
        start, end = _current_bounds(text)
        fields, _segments, marker, _block = parse_block(text)
    except BridgeError as exc:
        if f"no '{HEADING}' block" not in str(exc):
            raise
        start = end = None
        fields, marker = {}, None
    if start is not None:
        required = ("invocation", "checkpoint", "predecessor", "phase", "assignment")
        missing = [name for name in required if not fields.get(name)]
        if marker != fields.get("checkpoint") or missing or fields.get("phase") not in CHECKPOINT_PHASES:
            detail = ("missing required field(s): " + ", ".join(missing)) if missing else \
                "has no matching completion marker or supported phase"
            raise BridgeError(EXIT_CHECKPOINT, "the predecessor block is incomplete or ambiguous (" +
                              detail + "); preserve and reconcile it before generating another checkpoint")
        if "run" in fields and not fields["run"].strip():
            raise BridgeError(EXIT_CHECKPOINT, "the predecessor block has an empty run identity; preserve "
                              "and reconcile it before generating another checkpoint")
    notes = _notes(args.notes)
    checkpoint = _next_checkpoint(invocation, text)
    assignment = invocation["assignment"]["work"]
    if "\n" in assignment or "\r" in assignment:
        raise BridgeError(EXIT_INVALID, "the prepared assignment must be single-line text")
    lines = [HEADING, f"Invocation: {invocation['invocation_id']}", f"Run: {invocation['run_id']}",
             f"Checkpoint: {checkpoint}", f"Predecessor: {fields.get('checkpoint', 'none')}",
             f"Phase: {args.phase}", f"Assignment: {assignment}"]
    for key, label in NOTE_FIELDS.items():
        values = notes[key] or (["none recorded"] if key != "continuation" else ["continue under the assignment"])
        lines.append(f"{label}:")
        lines.extend(f"  - {value}" for value in values)
    lines.append(f"{MARKER} {checkpoint}")
    newline = "\r\n" if "\r\n" in text else "\n"
    current = newline.join(lines) + newline
    if start is None:
        replacement = (current + newline + text).encode("utf-8")
    else:
        old = text[start:end].rstrip("\r\n")
        history = "### Advance history" + newline + "#### Previous complete advance" + newline
        history += old.replace(HEADING + newline, "", 1) + newline + newline
        replacement = (text[:start] + history + current + text[end:]).encode("utf-8")
    # Refuse malformed generated structure before touching the authoritative path.
    candidate, _segments, candidate_marker, _block = parse_block(replacement.decode("utf-8"))
    required = ("invocation", "run", "checkpoint", "predecessor", "phase", "assignment")
    if (candidate_marker != checkpoint or candidate.get("checkpoint") != checkpoint
            or candidate.get("phase") != args.phase
            or any(not candidate.get(name) for name in required)):
        raise BridgeError(EXIT_CHECKPOINT, "the generated checkpoint candidate is incomplete or ambiguous")
    readback = _replace_record(invocation, expected, replacement)
    if readback != replacement:
        raise BridgeError(EXIT_CHECKPOINT, "the authoritative record differs from the generated checkpoint "
                          "candidate after replacement; preserve and reconcile the external edit")
    readback_text = readback.decode("utf-8")
    checked, _segments, read_marker, _block = parse_block(readback_text)
    if read_marker != checkpoint or checked.get("checkpoint") != checkpoint or checked.get("phase") != args.phase:
        raise BridgeError(EXIT_CHECKPOINT, "the replacement did not read back as the generated checkpoint")
    json.dump({"bridge": "checkpoint", "checkpoint": checkpoint, "phase": args.phase,
               "record": invocation["record"], "sha256": hashlib.sha256(readback).hexdigest()}, sys.stdout)
    sys.stdout.write("\n")
    return EXIT_OK


def validate_question(value, where: str) -> dict:
    """Refuse a saved question locally, naming the offending field.

    The runner accepts exactly these five fields. Validating here means the
    refusal arrives before submit verifies the invocation, reads the record or
    exchanges a result with the supervisor. The coordinator has already written
    its checkpoint; the bridge never writes the record. Both real backends paid a
    retry on their first `await-decision` by using the advance state contract's
    own vocabulary, so the aliases below are named in the refusal.
    """
    if not isinstance(value, dict):
        raise BridgeError(EXIT_INVALID, f"{where} must be an object")
    unknown = sorted(set(value) - set(QUESTION_REQUIRED) - set(QUESTION_OPTIONAL))
    if unknown:
        hint = "".join(f" {name!r} is recorded as {QUESTION_ALIASES[name]!r} here;"
                       for name in unknown if name in QUESTION_ALIASES)
        raise BridgeError(EXIT_INVALID,
                          f"{where} has unknown field(s): {', '.join(unknown)}.{hint} a saved "
                          f"question carries exactly {', '.join(QUESTION_REQUIRED)} and optionally "
                          f"{', '.join(QUESTION_OPTIONAL)}")
    missing = [name for name in QUESTION_REQUIRED if name not in value]
    if missing:
        raise BridgeError(EXIT_INVALID,
                          f"{where} is missing required field(s): {', '.join(missing)}")
    if not isinstance(value["id"], str) or not QUESTION_ID.fullmatch(value["id"]):
        raise BridgeError(EXIT_INVALID, f"{where}.id must be an identifier of letters, digits, "
                                        "'.', '_' or '-'")
    for name in ("text", "blocked_work", "context"):
        if name in value and (not isinstance(value[name], str) or not value[name].strip()):
            raise BridgeError(EXIT_INVALID, f"{where}.{name} must be nonempty text")
    if "options" in value:
        options = value["options"]
        if not isinstance(options, list) or not options:
            raise BridgeError(EXIT_INVALID, f"{where}.options must be a nonempty list")
        for index, option in enumerate(options):
            if not isinstance(option, str) or not option.strip():
                raise BridgeError(EXIT_INVALID, f"{where}.options[{index}] must be nonempty text")
    return value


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
        seen = set()
        for index, question in enumerate(questions):
            validate_question(question, f"{path} question[{index}]")
            if question["id"] in seen:
                raise BridgeError(EXIT_INVALID,
                                  f"{path} repeats the question ID {question['id']!r}; an answer "
                                  "is supplied by ID, so each must be unique")
            seen.add(question["id"])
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
        except PermissionError as exc:
            # A sandbox refusal (EPERM/EACCES), not a lost supervisor: nothing to reconcile.
            raise BridgeError(EXIT_INVALID,
                              f"the configured harness permissions refuse connect() to the "
                              f"control socket {path}: {exc}. An inaccessible control socket is "
                              "an explicit unsupported configuration to report; never broaden "
                              "access to resolve it, and do not mistake it for a lost supervisor "
                              "or a checkpoint to reconcile.") from None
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
        kind = response.get("error", "unknown")
        raise BridgeError(ERROR_EXITS.get(kind, EXIT_CONTROL),
                          f"the supervisor refused {message['op']} ({kind}): "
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
    authority = invocation.get("authority") or {}
    wanted = [*(entry.get("files") or []), *(context.get("references") or []),
              *(authority.get("references") or [])]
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
        raise BridgeError(EXIT_INVALID,
                          "the configured harness permissions do not read this invocation's "
                          f"context: {'; '.join(unreadable)}. An inaccessible input is an explicit "
                          "unsupported configuration to report; never broaden access to resolve "
                          "it, and do not mistake it for a checkpoint to reconcile.")
    response = verify(invocation)
    json.dump({"bridge": "preflight", "invocation_id": invocation["invocation_id"],
               "context_files": len(wanted), "control_socket": "reachable",
               "remaining_seconds": response.get("remaining_seconds")}, sys.stdout, indent=2)
    sys.stdout.write("\n")
    return EXIT_OK


def command_submit(args) -> int:
    _managed_stage_context(args.invocation, "submit")
    invocation = read_invocation(args.invocation)
    if args.disposition not in DISPOSITIONS:
        raise BridgeError(EXIT_INVALID,
                          f"--disposition must be exactly one of {', '.join(DISPOSITIONS)}")
    try:
        questions = read_questions(args.questions, args.disposition)
    except BridgeError as exc:
        raise noted(exc, invocation) from None
    verify(invocation)  # never emit a return for an invocation that is no longer live
    try:
        record = read_record(invocation)
    except BridgeError as exc:
        raise noted(exc, invocation) from None
    checkpoint = validate_block(invocation, record, args.checkpoint)
    result = {
        "schema_version": invocation["protocol_version"],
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
    note_fields = ", ".join(NOTE_FIELDS)
    note_example = json.dumps({name: [f"{name} note"] for name in NOTE_FIELDS},
                              separators=(",", ":"))
    checkpoint = commands.add_parser(
        "checkpoint",
        description="Generate and read back one guarded managed-stage checkpoint.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=("Use phases in order: prepared, optional in-progress at consequential progress, "
                "then returned.\n"
                "--notes is inline JSON with exactly these keys: " + note_fields + ".\n"
                "Every value is an array of nonempty, single-line strings. Example:\n  "
                + note_example),
    )
    checkpoint.add_argument("--invocation", required=True,
                            help="absolute prepared invocation.json path")
    checkpoint.add_argument("--phase", required=True, choices=CHECKPOINT_PHASES,
                            help="checkpoint phase; use prepared, optional in-progress at consequential "
                                 "progress, then returned")
    checkpoint.add_argument("--expected-sha256", required=True,
                            help="current owning-record SHA-256 (64 lowercase hexadecimal digits)")
    checkpoint.add_argument("--notes", required=True,
                            help="inline JSON object with exactly: " + note_fields)
    return parser


def main(argv=None) -> int:
    args = build_parser().parse_args(argv)
    handlers = {"verify": command_verify, "preflight": command_preflight, "submit": command_submit,
                "checkpoint": command_checkpoint}
    try:
        return handlers[args.command](args)
    except BridgeError as exc:
        sys.stderr.write(f"runtime_bridge: {exc}\n")
        return exc.code


if __name__ == "__main__":
    sys.exit(main())
