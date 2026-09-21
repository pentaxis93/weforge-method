"""Method boundary checks: the bridge, its checkpoint validation and the real socket (Task 3).

Every case runs a real supervisor, a real gated coordinator process and the real
control socket. The coordinator is a small driver that writes the owning record
exactly as the method's replacement procedure would, then runs the installed
bridge as its own process; those cases mock nothing in the control exchange, the
supervisor or the result store. A few in-process checks inject a bridge-local
failure that a real sandbox would produce (a refused connect, a listing failure).

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
import uuid

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE / "fixtures"))
from test_runtime import RECORD  # noqa: E402
from test_supervisor import PROGRAM, RunnerCase  # noqa: E402
from harnesses.claude import lifecycle as claude_lifecycle  # noqa: E402
from harnesses.codex import lifecycle as codex_lifecycle  # noqa: E402
from runtime import cli, protocol, state  # noqa: E402
from runtime.supervisor import Capabilities, HarnessObservation, LaunchSpec  # noqa: E402

BRIDGE = ROOT / "methodologies/superpowers/skills/weforge-superpowers/references/runtime_bridge.py"

# The coordinator: write the owning record, run the bridge, record its outcome.
# Placeholders are substituted from the prepared invocation the runner issued.
DRIVER = r'''
import json, os, subprocess, sys
sys.dont_write_bytecode = True
inv_path, bridge, plan = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
inv = json.loads(open(inv_path, encoding="utf-8").read())
record = os.path.join(inv["workspace"], inv["record"])
checkpoint = plan.get("checkpoint", "ck-" + inv["invocation_id"][:8])


def fill(text):
    return (text.replace("{invocation}", plan.get("block_invocation", inv["invocation_id"]))
                .replace("{run}", inv["run_id"]).replace("{checkpoint}", checkpoint))


if "record_text" in plan:
    temporary = record + ".next.driver"
    open(temporary, "w", encoding="utf-8").write(fill(plan["record_text"]))
    os.rename(temporary, record)
if "candidate_text" in plan:  # an abandoned replacement candidate beside the record
    open(record + ".next.abandoned", "w", encoding="utf-8").write(fill(plan["candidate_text"]))

for relative in plan.get("remove", []):  # make a supplied context file unreadable
    try:
        os.remove(os.path.join(inv["workspace"], relative))
    except FileNotFoundError:
        pass

argument = inv_path
if plan.get("stale"):  # a prepared invocation whose identity is no longer active
    argument = os.path.join(inv["invocation_dir"], "stale.json")
    open(argument, "w", encoding="utf-8").write(json.dumps(dict(inv, invocation_id=plan["stale"])))

argv = [sys.executable, "-B", bridge, plan.get("op", "submit"), "--invocation", argument]
for name, value in plan.get("options", []):
    argv += [name, fill(value)]
if "questions" in plan:
    path = os.path.join(inv["invocation_dir"], "questions.json")
    open(path, "w", encoding="utf-8").write(json.dumps(plan["questions"]))
    argv += ["--questions", path]
# Tests run inside a real managed stage too.  The driver is a separate fixture
# stage, so give it its own matching ambient identity instead of accidentally
# inheriting the outer coordinator's invocation.
environment = dict(os.environ, WEFORGE_INVOCATION=inv_path, WEFORGE_ROLE="stage")
if plan.get("stale"):
    environment.pop("WEFORGE_INVOCATION", None)
    environment.pop("WEFORGE_ROLE", None)
done = subprocess.run(argv, capture_output=True, text=True, env=environment)
# One line per attempt, so a later reconciliation never hides the first attempt.
with open(plan["log"], "a", encoding="utf-8") as handle:
    handle.write(json.dumps(
        {"returncode": done.returncode, "stdout": done.stdout, "stderr": done.stderr,
         "invocation_id": inv["invocation_id"], "answers": inv["answers"]}) + "\n")
if "after_text" in plan:  # the record changes after the return was submitted
    open(record, "a", encoding="utf-8").write(plan["after_text"])
sys.exit(plan.get("exit", 0))
'''

FIELDS = ("Invocation", "Run", "Checkpoint", "Predecessor", "Phase", "Assignment",
          "Observation", "Execution observations", "Decisions", "Continuation", "Evidence")


def semantic_notes(**fields):
    """The bridge accepts one exact notes object, including empty semantic arrays."""
    result = {"observation": [], "execution": [], "decisions": [], "evidence": [],
              "continuation": []}
    result.update(fields)
    return json.dumps(result)

RETURN_OPTIONS = [("--disposition", "continue"), ("--reason", "Plan recorded"),
                  ("--next-action", "Implement HELP-1"), ("--checkpoint", "{checkpoint}")]


def record_text(*, marker="{checkpoint}", heading="### Current advance", tail="", extra=(),
                **fields):
    """An owning record whose current-advance block carries the given fields."""
    lines = ["# Work", "", heading]
    for label in FIELDS:
        value = fields.get(label.lower().replace(" ", "_"))
        if value is not None:
            lines.append(f"{label}: {value}")
    lines.extend(extra)
    if marker is not None:
        lines.append(f"Checkpoint complete: {marker}")
    return "\n".join([*lines, "", tail, ""])


def complete(**changes):
    """A complete returned block for the active invocation."""
    fields = {"invocation": "{invocation}", "run": "{run}", "checkpoint": "{checkpoint}",
              "predecessor": "none", "phase": "returned", "assignment": "Plan HELP-1",
              "observation": "plan linked under HELP-1", "decisions": "none outstanding",
              "continuation": "implement HELP-1", "evidence": "public/docs/plans/HELP-1.md"}
    fields.update(changes)
    return record_text(**fields)


class BridgeAdapter:
    """Injected adapter whose coordinator runs the real bridge (never loaded by the runner)."""

    def __init__(self, plans):
        self.plans = list(plans)

    def preflight(self, execution):
        return Capabilities(backend=execution["backend"])

    def prepare(self, invocation):
        index = 0
        plan = self.plans[min(index, len(self.plans) - 1)]
        path = Path(invocation.invocation_dir, protocol.INVOCATION_FILE)
        return LaunchSpec(argv=(sys.executable, "-I", "-S", "-c", DRIVER, str(path), str(BRIDGE),
                                json.dumps(plan)),
                          stdin_bytes=b"", cwd=invocation.workspace,
                          env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))

    def observe(self, events, returncode):
        return HarnessObservation(session_id="bridge")


class BoundaryCase(RunnerCase):
    """A real run whose coordinator drives the installed bridge."""

    def setUp(self):
        super().setUp()
        doc = json.loads(self.request_path.read_text())
        doc["stage"]["entry"]["files"] = ["docs/entry notes.md"]
        doc["stage"]["context"] = {"spec": "docs/spec.md", "references": ["docs/ref.md"]}
        self.request_path.write_text(json.dumps(doc))

    def drive(self, *argv, plans):
        argv = list(argv)
        if "HELP" in argv and state.read_registry(self.checkout):
            argv[argv.index("HELP")] = self.body().body
        if argv[0] == "resume" and "--stage" not in argv:
            argv += ["--stage", self.write_stage(self.inspect()["stage_basis"])]
        adapter = BridgeAdapter(plans)
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            code = cli.main([str(arg) for arg in argv], program=PROGRAM,
                            adapters={"codex": adapter, "claude": adapter}, hooks=None)
        return code, json.loads(buffer.getvalue())

    def advance(self, *plans):
        if state.read_registry(self.checkout) and self.run_id():
            return self.drive("resume", *self.identity_args(), plans=plans)
        return self.drive("start", "--request", self.request_path, plans=plans)

    def log_path(self, name="bridge"):
        return str(self.logs / f"{name}.json")

    def bridge_log(self, name="bridge", attempt=0):
        """One attempt's bridge outcome; attempt 0 is the advance, 1 its reconciliation."""
        lines = (self.logs / f"{name}.json").read_text().splitlines()
        return json.loads(lines[attempt])

    def record_bytes(self):
        return (self.ws / RECORD).read_bytes()

    def checkpoint_id(self, name="bridge"):
        return "ck-" + self.bridge_log(name)["invocation_id"][:8]

    def assertNoResultStored(self):
        run = self.run_of()
        for entry in state.read_journal(run):
            if entry["type"] != "reservation":
                continue
            path = Path(protocol.invocation_dir(self.body().dir, run.run_id,
                                                entry["invocation_id"]), protocol.RESULT_FILE)
            self.assertFalse(path.exists(), f"a refused return stored {path}")


class SubmissionTests(BoundaryCase):
    def test_complete_returned_block_submits_a_usable_result(self):
        plan = {"log": self.log_path(), "record_text": complete(),
                "options": [("--disposition", "fulfilled"), ("--reason", "Endpoint verified"),
                            ("--next-action", "No further advance"),
                            ("--checkpoint", "{checkpoint}"),
                            ("--evidence", "public/docs/plans/HELP-1.md")]}
        code, doc = self.advance(plan)
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        status = self.status()
        self.assertEqual(status["execution_status"], "returned")
        self.assertEqual(status["checkpoint"]["id"], self.checkpoint_id())

    def test_a_fenced_heading_comment_does_not_end_the_block(self):
        """Quoted command output inside the block is literal content, not a new section."""
        fenced = ["Check output:", "```bash", "# Validated 8 skill definitions",
                  "python3 methodologies/superpowers/checks/check.py", "```"]
        code, doc = self.advance(
            {"log": self.log_path(), "record_text": complete(extra=fenced),
             "options": [("--disposition", "fulfilled"), ("--reason", "Endpoint verified"),
                         ("--next-action", "No further advance"),
                         ("--checkpoint", "{checkpoint}")]})
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertEqual(doc["disposition"], "fulfilled")

    def test_a_fenced_example_block_is_not_counted_as_a_second_block(self):
        """A record that documents the block format inside a fence still has one block."""
        documented = ["Example of the format:", "```markdown", "### Current advance",
                      "Phase: returned", "Checkpoint complete: example-id", "```"]
        code, doc = self.advance(
            {"log": self.log_path(), "record_text": complete(extra=documented),
             "options": [("--disposition", "fulfilled"), ("--reason", "Endpoint verified"),
                         ("--next-action", "No further advance"),
                         ("--checkpoint", "{checkpoint}")]})
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertEqual(doc["disposition"], "fulfilled")

    def test_verify_reports_the_live_invocation(self):
        plan = {"log": self.log_path(), "op": "verify", "exit": 7}
        code, doc = self.advance(plan)
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertIn(log["invocation_id"], log["stdout"])
        self.assertEqual(code, 5, doc)  # the coordinator exited nonzero: no usable return


class PreflightTests(BoundaryCase):
    def test_preflight_reports_readable_context_and_a_reachable_socket(self):
        code, doc = self.advance({"log": self.log_path(), "op": "preflight", "exit": 7})
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertIn("reachable", log["stdout"])
        self.assertEqual(code, 5, doc)  # the coordinator exited nonzero: no usable return

    def test_preflight_refuses_an_unreadable_context_file(self):
        """An inaccessible input is an unsupported configuration (2), not a checkpoint (3)."""
        self.advance({"log": self.log_path(), "op": "preflight", "remove": ["docs/ref.md"],
                      "exit": 7})
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 2, log["stderr"])
        self.assertRegex(log["stderr"], "unsupported configuration")


class BlockValidationTests(BoundaryCase):
    def refuse(self, plan, *, pattern):
        """The bridge refuses; no result is stored and the record keeps its last checkpoint."""
        plan.setdefault("log", self.log_path())
        plan.setdefault("options", RETURN_OPTIONS)
        code, doc = self.advance(plan)
        log = self.bridge_log()
        self.assertNotEqual(log["returncode"], 0, log["stdout"])
        self.assertRegex(log["stderr"], pattern)
        self.assertNoResultStored()
        return code, doc, log

    def test_a_marker_in_another_block_does_not_complete_this_one(self):
        text = complete(marker=None) + "\n### Earlier advance\nCheckpoint complete: {checkpoint}\n"
        self.refuse({"record_text": text}, pattern="completion marker")

    def test_a_mismatched_marker_is_not_a_complete_checkpoint(self):
        self.refuse({"record_text": complete(marker="help-ck-other")}, pattern="completion marker")

    def test_a_block_without_its_marker_is_incomplete(self):
        self.refuse({"record_text": complete(marker=None)}, pattern="completion marker")

    def test_phase_must_be_returned_to_emit_a_result(self):
        self.refuse({"record_text": complete(phase="in-progress")}, pattern="phase")

    def test_a_later_heading_of_any_level_ends_the_block(self):
        """A later section neither completes an unfinished block nor overrides its fields."""
        text = (complete(marker=None)
                + "\n## Later roadmap section\nPhase: returned\n"
                  "Checkpoint complete: {checkpoint}\n")
        self.refuse({"record_text": text}, pattern="completion marker")

    def test_a_repeated_field_label_is_refused(self):
        """Duplicate labels are refused, as duplicate keys are on the wire."""
        text = complete().replace("Phase: returned", "Phase: returned\nPhase: in-progress")
        self.refuse({"record_text": text}, pattern="repeats the field")

    def test_a_block_naming_another_invocation_is_stale(self):
        self.refuse({"record_text": complete(), "block_invocation": str(uuid.uuid4())},
                    pattern="invocation")

    def test_an_interrupted_replacement_keeps_the_last_complete_checkpoint(self):
        """The candidate holds the returned block; the authoritative record does not."""
        _, _, log = self.refuse({"record_text": complete(phase="in-progress", marker=None),
                                 "candidate_text": complete()},
                                pattern="completion marker")
        self.assertRegex(log["stderr"], r"\.next\.")  # the abandoned candidate is named
        self.assertIn(b"Phase: in-progress", self.record_bytes())
        self.assertNotIn(b"Phase: returned", self.record_bytes())

    def test_an_unreadable_record_refusal_names_abandoned_candidates(self):
        """Removing the record after writing a candidate: read_record refuses with the note."""
        _, _, log = self.refuse({"record_text": complete(), "candidate_text": complete(),
                                 "remove": [RECORD]},
                                pattern="owning record .* is unreadable")
        self.assertEqual(log["returncode"], 3, log["stderr"])
        self.assertRegex(log["stderr"], r"Abandoned replacement temporaries remain .*\.next\.")

    def test_a_refused_return_preserves_the_record_and_its_evidence(self):
        self.refuse({"record_text": complete(marker=None)}, pattern="completion marker")
        self.assertIn(b"public/docs/plans/HELP-1.md", self.record_bytes())


class AssociationTests(BoundaryCase):
    def test_a_stale_invocation_id_is_refused_by_the_live_supervisor(self):
        stale = str(uuid.uuid4())
        self.advance({"log": self.log_path(), "record_text": complete(), "stale": stale,
                      "block_invocation": stale, "options": RETURN_OPTIONS})
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 4, log["stderr"])
        self.assertRegex(log["stderr"], "not the active invocation|inactive")

    def test_a_record_changed_after_the_return_is_not_usable(self):
        code, doc = self.advance(
            {"log": self.log_path(), "record_text": complete(),
             "after_text": "\nEdited after the return\n",
             "options": [("--disposition", "fulfilled"), ("--reason", "Endpoint verified"),
                         ("--next-action", "No further advance"),
                         ("--checkpoint", "{checkpoint}")]})
        self.assertEqual(self.bridge_log()["returncode"], 0)  # the submission itself succeeded
        self.assertNotEqual(code, 0, doc)
        self.assertRegex(json.dumps(doc), "record|sha256|not usable")


class DecisionTests(BoundaryCase):
    QUESTION = [{"id": "Q1", "text": "Which output format?", "context": "Two options exist",
                 "options": ["plain", "table"], "blocked_work": "TALLY-3 implementation"}]

    def await_decision(self, log="one"):
        return {"log": self.log_path(log), "record_text": complete(decisions="Q1 saved"),
                "questions": self.QUESTION,
                "options": [("--disposition", "await-decision"),
                            ("--reason", "Output format is unresolved"),
                            ("--next-action", "Answer Q1"), ("--checkpoint", "{checkpoint}")]}

    def answers_file(self):
        path = self.tmp / "answers.json"
        path.write_text(json.dumps({"schema_version": 1, "answers": [
            {"id": "Q1", "answer": "keep the existing plain output format",
             "source": "caller"}]}))
        return str(path)

    def test_await_decision_carries_its_saved_questions(self):
        code, doc = self.advance(self.await_decision("bridge"))
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertEqual(doc["disposition"], "await-decision")
        _, report = self.drive("inspect", "--workspace", self.ws, "--body", "HELP", "--json",
                               plans=[{}])
        self.assertEqual([question["id"] for question in report["questions"]], ["Q1"])

    def test_await_decision_without_questions_is_refused(self):
        self.advance({"log": self.log_path(), "record_text": complete(),
                      "options": [("--disposition", "await-decision"), ("--reason", "Unresolved"),
                                  ("--next-action", "Answer it"),
                                  ("--checkpoint", "{checkpoint}")]})
        log = self.bridge_log()
        self.assertEqual(log["returncode"], 3, log["stderr"])
        self.assertRegex(log["stderr"], "question")
        self.assertNotRegex(log["stderr"], "Abandoned")
        self.advance({"log": self.log_path("candidate"), "record_text": complete(),
                      "candidate_text": complete(),
                      "options": [("--disposition", "await-decision"), ("--reason", "Unresolved"),
                                  ("--next-action", "Answer it"),
                                  ("--checkpoint", "{checkpoint}")]})
        log = self.bridge_log("candidate")
        self.assertEqual(log["returncode"], 3, log["stderr"])
        self.assertRegex(log["stderr"], r"question.*Abandoned replacement temporaries remain .*\.next\.")

    def test_supplied_answers_must_be_acknowledged_by_the_checkpoint(self):
        """Invocation 1 saves Q1; the resumed invocation must record the supplied answer."""
        self.advance(self.await_decision("one"))
        self.assertEqual(self.bridge_log("one")["returncode"], 0)
        # The resumed coordinator returns a checkpoint that never mentions Q1.
        self.drive("resume", *self.identity_args(), "--answers", self.answers_file(),
                   plans=[{"log": self.log_path("two"),
                           "record_text": complete(decisions="none outstanding"),
                           "options": RETURN_OPTIONS}])
        log = self.bridge_log("two")
        self.assertEqual(log["answers"], [{"id": "Q1",
                                           "answer": "keep the existing plain output format",
                                           "source": "caller"}])
        self.assertNotEqual(log["returncode"], 0, log["stdout"])
        self.assertRegex(log["stderr"], "Q1")

    def test_restating_the_open_question_does_not_acknowledge_the_answer(self):
        """'Q1 saved' names the ID but records neither the answer nor its source."""
        self.advance(self.await_decision("one"))
        self.drive("resume", *self.identity_args(), "--answers", self.answers_file(),
                   plans=[{"log": self.log_path("two"),
                           "record_text": complete(decisions="Q1 saved"),
                           "options": RETURN_OPTIONS}])
        log = self.bridge_log("two")
        self.assertNotEqual(log["returncode"], 0, log["stdout"])
        self.assertRegex(log["stderr"], "Q1")

    def test_incidental_co_occurrence_does_not_acknowledge_the_answer(self):
        """An ID and a source in prose, recording no answer, is not an acknowledgement."""
        self.advance(self.await_decision("one"))
        self.drive("resume", *self.identity_args(), "--answers", self.answers_file(),
                   plans=[{"log": self.log_path("two"),
                           "record_text": complete(
                               decisions="Q1 is a known caller-visible issue, still pending "
                                         "review."),
                           "options": RETURN_OPTIONS}])
        log = self.bridge_log("two")
        self.assertNotEqual(log["returncode"], 0, log["stdout"])
        self.assertRegex(log["stderr"], "Q1")

    def test_one_decision_cannot_borrow_another_decisions_wording(self):
        """The answer must be recorded in the answered question's own list item."""
        self.advance(self.await_decision("one"))
        decisions = ("\n  - Q1 still pending review"
                     "\n  - Q9 answered: keep the existing plain output format (source: caller)")
        self.drive("resume", *self.identity_args(), "--answers", self.answers_file(),
                   plans=[{"log": self.log_path("two"),
                           "record_text": complete(decisions=decisions),
                           "options": RETURN_OPTIONS}])
        log = self.bridge_log("two")
        self.assertNotEqual(log["returncode"], 0, log["stdout"])
        self.assertRegex(log["stderr"], "Q1")

    def test_a_wrapped_acknowledgment_is_refused(self):
        """Adjacent unindented continuation lines are two decisions, never one."""
        self.advance(self.await_decision("one"))
        decisions = ("Q1 is a known caller-visible issue, still pending review."
                     "\n  Q9 answered: keep the existing plain output format (source: caller)")
        self.drive("resume", *self.identity_args(), "--answers", self.answers_file(),
                   plans=[{"log": self.log_path("two"),
                           "record_text": complete(decisions=decisions),
                           "options": RETURN_OPTIONS}])
        log = self.bridge_log("two")
        self.assertNotEqual(log["returncode"], 0, log["stdout"])
        self.assertRegex(log["stderr"], "one line")

    def test_a_bulleted_acknowledgment_is_accepted(self):
        """One bullet item carrying the ID, answer and source still returns."""
        self.advance(self.await_decision("one"))
        decisions = ("\n  - Q9 still pending review"
                     "\n  - Q1 answered: keep the existing plain output format (source: caller)")
        code, doc = self.drive(
            "resume", *self.identity_args(), "--answers", self.answers_file(),
            plans=[{"log": self.log_path("two"), "record_text": complete(decisions=decisions),
                    "options": [("--disposition", "fulfilled"), ("--reason", "Endpoint verified"),
                                ("--next-action", "No further advance"),
                                ("--checkpoint", "{checkpoint}")]}])
        log = self.bridge_log("two")
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertEqual(doc["disposition"], "fulfilled")

    def test_an_acknowledged_answer_returns_normally(self):
        self.advance(self.await_decision("one"))
        acknowledged = complete(decisions="Q1 answered: keep the existing plain output format "
                                          "(source: caller)")
        code, doc = self.drive(
            "resume", *self.identity_args(), "--answers", self.answers_file(),
            plans=[{"log": self.log_path("two"), "record_text": acknowledged,
                    "options": [("--disposition", "fulfilled"), ("--reason", "Endpoint verified"),
                                ("--next-action", "No further advance"),
                                ("--checkpoint", "{checkpoint}")]}])
        log = self.bridge_log("two")
        self.assertEqual(log["returncode"], 0, log["stderr"])
        self.assertEqual(doc["disposition"], "fulfilled")


class QuestionValidationTests(unittest.TestCase):
    """The accepted saved-question fields are refused locally, before the exchange."""

    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("weforge_bridge_under_test", BRIDGE)
        cls.bridge = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.bridge)

    def read(self, questions):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary, "questions.json")
            path.write_text(json.dumps(questions))
            return self.bridge.read_questions(str(path), "await-decision")

    def refuse(self, questions, pattern):
        with self.assertRaises(self.bridge.BridgeError) as caught:
            self.read(questions)
        self.assertEqual(caught.exception.code, self.bridge.EXIT_INVALID)
        self.assertRegex(str(caught.exception), pattern)

    def test_the_five_accepted_fields_are_read(self):
        question = {"id": "Q1", "text": "Which output format?", "blocked_work": "TALLY-3",
                    "context": "Two options exist", "options": ["plain", "table"]}
        self.assertEqual(self.read([question]), [question])
        self.assertEqual(self.read({"questions": [question]}), [question])

    def test_advance_state_vocabulary_is_refused_and_named(self):
        """The retry both real backends paid is answered locally, naming the field."""
        self.refuse([{"id": "Q1", "question": "Which format?", "dependent_work": "TALLY-3"}],
                    "dependent_work.*question|question.*dependent_work")
        self.refuse([{"id": "Q1", "text": "Which format?", "blocked_work": "TALLY-3",
                      "why_unsettled": "unclear"}], "why_unsettled")

    def test_malformed_questions_are_refused(self):
        for questions, pattern in (
                ([{"id": "Q1", "text": "Which?"}], "missing required field"),
                ([{"id": "Q 1", "text": "Which?", "blocked_work": "w"}], "id"),
                ([{"id": "Q1", "text": "", "blocked_work": "w"}], "text"),
                ([{"id": "Q1", "text": "Which?", "blocked_work": "w", "options": []}], "options"),
                ([{"id": "Q1", "text": "a", "blocked_work": "w"},
                  {"id": "Q1", "text": "b", "blocked_work": "w"}], "repeats"),
                (["not an object"], "must be an object")):
            with self.subTest(questions=questions):
                self.refuse(questions, pattern)


class RefusalNoteTests(unittest.TestCase):
    """A failure to list candidates never replaces the primary refusal or its exit code."""

    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("weforge_bridge_notes", BRIDGE)
        cls.bridge = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.bridge)

    def submit(self, disposition):
        with tempfile.TemporaryDirectory() as temporary:
            invocation = Path(temporary, "invocation.json")
            invocation.write_text(json.dumps({
                "protocol_version": 1, "run_id": "run", "invocation_id": "inv",
                "workspace": temporary, "body": "HELP", "record": "absent.md",
                "control_socket": str(Path(temporary, "control.sock")),
                "assignment": {"work": "Plan HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "submit", "--invocation", str(invocation), "--disposition", disposition,
                "--reason", "r", "--next-action", "n"])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    self.assertRaises(self.bridge.BridgeError) as caught:
                self.bridge.command_submit(args)
        return caught.exception

    def test_listing_failures_preserve_the_primary_error(self):
        broken = mock.patch.object(self.bridge, "abandoned_temporaries",
                                   side_effect=RuntimeError("listing failed"))
        with broken:
            refused = self.submit("await-decision")
        self.assertEqual(refused.code, self.bridge.EXIT_CHECKPOINT)
        self.assertRegex(str(refused), "requires the saved question")
        with broken, mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
            refused = self.submit("continue")
        self.assertEqual(refused.code, self.bridge.EXIT_CHECKPOINT)
        self.assertRegex(str(refused), "owning record absent.md is unreadable")


class ControlPermissionTests(unittest.TestCase):
    """A sandbox refusing the control connection is a configuration (2), not a lost supervisor."""

    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("weforge_bridge_permissions", BRIDGE)
        cls.bridge = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.bridge)

    def test_preflight_reports_a_refused_connect_as_an_unsupported_configuration(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / RECORD).parent.mkdir(parents=True)
            (root / RECORD).write_text("# Work\n")
            run = root / "run"
            run.mkdir()
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({
                "protocol_version": 1, "run_id": "run", "invocation_id": "inv",
                "workspace": temporary, "body": "HELP", "record": RECORD,
                "control_socket": str(run / "control.sock"), "assignment": {"work": "Plan HELP"}}))
            before = {path: (path.read_bytes(), path.stat().st_mtime_ns)
                      for path in root.rglob("*") if path.is_file()}
            refused = OSError(1, "Operation not permitted")
            connection = mock.MagicMock()
            connection.connect.side_effect = PermissionError(*refused.args)
            args = self.bridge.build_parser().parse_args(
                ["preflight", "--invocation", str(invocation)])
            with mock.patch.object(self.bridge.socket, "socket", return_value=connection), \
                    self.assertRaises(self.bridge.BridgeError) as caught:
                self.bridge.command_preflight(args)
            after = {path: (path.read_bytes(), path.stat().st_mtime_ns)
                     for path in root.rglob("*") if path.is_file()}
        self.assertEqual(caught.exception.code, self.bridge.EXIT_INVALID)
        message = str(caught.exception)
        self.assertIn(str(run / "control.sock"), message)
        self.assertRegex(message, "connect")
        self.assertRegex(message, "unsupported configuration")
        self.assertNotRegex(message, "supervisor may have ended")
        self.assertEqual(after, before, "a refused preflight writes nothing")
        connection.close.assert_called_once()

    def test_an_unreachable_socket_stays_a_control_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            with self.assertRaises(self.bridge.BridgeError) as caught:
                self.bridge.exchange(str(Path(temporary, "control.sock")),
                                     {"op": "verify"}, timeout=1)
        self.assertEqual(caught.exception.code, self.bridge.EXIT_CONTROL)


class IndependenceTests(unittest.TestCase):
    def test_the_bridge_does_not_import_the_runner(self):
        self.assertNotRegex(BRIDGE.read_text(), r"(?m)^\s*(from|import)\s+runtime\b")

    def test_the_bridge_runs_where_the_runner_is_absent(self):
        """The installed payload has no runner beside it; the bridge must still run."""
        with tempfile.TemporaryDirectory() as temporary:
            copy = Path(temporary, "runtime_bridge.py")
            shutil.copy(BRIDGE, copy)
            invocation = Path(temporary, "invocation.json")
            invocation.write_text("{}")
            done = subprocess.run([sys.executable, "-I", "-B", str(copy), "verify",
                                   "--invocation", str(invocation)],
                                  capture_output=True, text=True, cwd=temporary, timeout=60)
        self.assertNotIn("ModuleNotFoundError", done.stderr)
        self.assertNotEqual(done.returncode, 0)
        self.assertRegex(done.stderr, "invocation")


class GeneratedCheckpointTests(unittest.TestCase):
    """The bridge owns canonical managed checkpoint replacement, not submit()."""

    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("weforge_generated_checkpoint", BRIDGE)
        cls.bridge = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.bridge)

    def test_checkpoint_writes_semantic_bullets_and_preserves_a_complete_predecessor(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text(complete().replace("{invocation}", "old-inv").replace("{run}", "old-run")
                              .replace("{checkpoint}", "old-inv-1") + "\n## Kept\nEvidence stays\n")
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                "--notes", semantic_notes(observation=["record reconciled"], evidence=["tests planned"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
                self.bridge.command_checkpoint(args)
            written = record.read_text()
        self.assertIn("### Advance history", written)
        self.assertIn("Checkpoint: old-inv-1", written)
        self.assertIn("Checkpoint: 123e4567-e89b-12d3-a456-426614174000-1", written)
        self.assertIn("Phase: prepared", written)
        self.assertIn("Observation:\n  - record reconciled", written)
        self.assertIn("Evidence:\n  - tests planned", written)
        self.assertIn("## Kept\nEvidence stays", written)

    def test_first_checkpoint_seeds_an_record_without_a_current_block(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text("# Work\n\nExisting record content.\n")
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                "--notes", semantic_notes(observation=["first use"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
                self.bridge.command_checkpoint(args)
            fields, _segments, marker, _block = self.bridge.parse_block(record.read_text())
            self.assertEqual(fields["predecessor"], "none")
            self.assertEqual(marker, fields["checkpoint"])
            self.assertIn("Existing record content.", record.read_text())

    def test_checkpoint_preserves_a_complete_standalone_predecessor_without_run(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            standalone = complete().replace("Run: {run}\n", "").replace("{invocation}", "old") \
                .replace("{checkpoint}", "old-1")
            record.write_text(standalone)
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                "--notes", semantic_notes(observation=["legacy retained"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
                self.bridge.command_checkpoint(args)
            written = record.read_text()
            self.assertIn("### Advance history", written)
            self.assertIn("Checkpoint: old-1", written)
            self.assertIn("Run: run", written)

    def test_notes_require_exact_arrays_and_reject_markdown_line_separators(self):
        before = semantic_notes(observation=["ordinary\u2028Run: injected"])
        for raw, pattern in (
                ("[]", "object"),
                (json.dumps({"observation": []}), "missing"),
                (json.dumps({"observation": [], "execution": [], "decisions": [], "evidence": [],
                            "continuation": [], "unknown": []}), "unknown"),
                (json.dumps({"observation": "no", "execution": [], "decisions": [], "evidence": [],
                            "continuation": []}), "array"),
                (before, "single-line")):
            with self.subTest(raw=raw), self.assertRaisesRegex(self.bridge.BridgeError, pattern):
                self.bridge._notes(raw)
        self.assertEqual(self.bridge._notes(semantic_notes(observation=["literal # and: punctuation"])),
                         {"observation": ["literal # and: punctuation"], "execution": [],
                          "decisions": [], "evidence": [], "continuation": []})

    def test_checkpoint_refuses_stale_digest_without_replacing_the_record(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text(complete().replace("{invocation}", "old").replace("{run}", "old")
                              .replace("{checkpoint}", "old-1"))
            before = record.read_bytes()
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", "0" * 64, "--notes", semantic_notes(observation=["reconciled"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}), \
                    self.assertRaisesRegex(self.bridge.BridgeError, "digest"):
                self.bridge.command_checkpoint(args)
            self.assertEqual(record.read_bytes(), before)

    def test_checkpoint_refuses_a_readback_that_differs_from_its_exact_candidate(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text(complete().replace("{invocation}", "old").replace("{run}", "old")
                              .replace("{checkpoint}", "old-1"))
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                "--notes", semantic_notes(observation=["reconciled"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}), \
                    mock.patch.object(self.bridge, "_replace_record", return_value=b"externally changed"), \
                    self.assertRaisesRegex(self.bridge.BridgeError, "differs"):
                self.bridge.command_checkpoint(args)

    def test_checkpoint_preserves_a_fenced_predecessor_as_one_complete_history_block(self):
        """A literal completion marker in a fenced example cannot split history."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            predecessor = complete().replace("{invocation}", "old").replace("{run}", "old") \
                .replace("{checkpoint}", "old-1")
            record.write_text(predecessor.replace("Checkpoint complete: old-1",
                "```text\nCheckpoint complete: literal-example\n```\nCheckpoint complete: old-1"))
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "in-progress",
                "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                "--notes", semantic_notes(observation=["work observed"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
                try:
                    self.bridge.command_checkpoint(args)
                except self.bridge.BridgeError as exc:
                    self.fail(f"fenced predecessor must be preserved, not rejected: {exc}")
            written = record.read_text()
        self.assertIn("Checkpoint complete: literal-example", written)
        self.assertEqual(written.count("Checkpoint complete: old-1"), 1)
        self.assertNotIn("Checkpoint complete: old-1\n```\n", written)

    def test_checkpoint_refuses_an_incomplete_predecessor_with_no_runtime_identity(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text("# Work\n\n### Current advance\nCheckpoint: old-1\n"
                              "Checkpoint complete: old-1\n")
            before = record.read_bytes()
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", __import__("hashlib").sha256(before).hexdigest(),
                "--notes", semantic_notes(observation=["reconciled"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}), \
                    self.assertRaisesRegex(self.bridge.BridgeError, "predecessor.*missing"):
                self.bridge.command_checkpoint(args)
            self.assertEqual(record.read_bytes(), before)

    def test_checkpoint_preserves_record_mode(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text(complete().replace("{invocation}", "old").replace("{run}", "old")
                              .replace("{checkpoint}", "old-1"))
            os.chmod(record, 0o640)
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            args = self.bridge.build_parser().parse_args([
                "checkpoint", "--invocation", str(invocation), "--phase", "prepared",
                "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                "--notes", semantic_notes(observation=["reconciled"])])
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
                self.bridge.command_checkpoint(args)
            self.assertEqual(stat.S_IMODE(record.stat().st_mode), 0o640)

    def test_checkpoint_generates_the_prepared_in_progress_returned_chain(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "docs" / "roadmap.md"
            record.parent.mkdir()
            record.write_text(complete().replace("{invocation}", "old").replace("{run}", "old")
                              .replace("{checkpoint}", "old-1"))
            invocation = root / "invocation.json"
            invocation.write_text(json.dumps({"protocol_version": 2, "run_id": "run",
                "invocation_id": "123e4567-e89b-12d3-a456-426614174000", "workspace": temporary,
                "body": "HELP", "record": "docs/roadmap.md", "control_socket": "unused",
                "assignment": {"work": "Implement HELP"}}))
            with mock.patch.dict(self.bridge.os.environ, {}, clear=True), \
                    mock.patch.object(self.bridge, "verify", return_value={"ok": True}):
                for phase in ("prepared", "in-progress", "returned"):
                    args = self.bridge.build_parser().parse_args([
                        "checkpoint", "--invocation", str(invocation), "--phase", phase,
                        "--expected-sha256", __import__("hashlib").sha256(record.read_bytes()).hexdigest(),
                        "--notes", semantic_notes(observation=["checkpointed"])])
                    self.bridge.command_checkpoint(args)
                    fields, _segments, marker, _block = self.bridge.parse_block(record.read_text())
                    self.assertEqual((fields["phase"], marker), (phase, fields["checkpoint"]))

    def test_replacement_refuses_a_cooperating_edit_before_rename(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            record = root / "roadmap.md"
            record.write_bytes(b"old")
            invocation = {"workspace": temporary, "record": "roadmap.md"}
            real_fsync = self.bridge.os.fsync
            changed = False

            def edit_before_rename(fd):
                nonlocal changed
                if not changed:
                    changed = True
                    record.write_bytes(b"cooperating edit")
                return real_fsync(fd)

            with mock.patch.object(self.bridge.os, "fsync", side_effect=edit_before_rename), \
                    self.assertRaisesRegex(self.bridge.BridgeError, "changed during checkpoint"):
                self.bridge._replace_record(invocation, b"old", b"replacement")
            self.assertEqual(record.read_bytes(), b"cooperating edit")


class DispatchContextTests(unittest.TestCase):
    def test_stage_environment_is_inherited_and_conflicts_are_refused(self):
        invocation = "/tmp/prepared-invocation.json"
        sentinel = object()
        with mock.patch.dict(os.environ, {"WEFORGE_INVOCATION": invocation,
                                          "WEFORGE_ROLE": "stage"}, clear=False), \
                mock.patch("runtime.dispatch.resolve_invocation_context", return_value=sentinel):
            self.assertIs(cli.dispatch_context(None), sentinel)
            self.assertIs(cli.dispatch_context(invocation), sentinel)

    def test_worker_environment_cannot_dispatch_or_submit_a_checkpoint(self):
        with mock.patch.dict(os.environ, {"WEFORGE_INVOCATION": "/tmp/invocation.json",
                                          "WEFORGE_ROLE": "worker"}, clear=False):
            with self.assertRaisesRegex(cli.Failure, "worker"):
                cli.dispatch_context(None)

    def test_roleless_inherited_invocation_is_refused(self):
        with mock.patch.dict(os.environ, {"WEFORGE_INVOCATION": "/tmp/invocation.json"},
                             clear=True):
            with self.assertRaisesRegex(cli.Failure, "WEFORGE_ROLE"):
                cli.dispatch_context(None)

    def test_stage_submit_must_match_its_inherited_invocation(self):
        spec = importlib.util.spec_from_file_location("weforge_submit_context", BRIDGE)
        bridge = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(bridge)
        args = bridge.build_parser().parse_args([
            "submit", "--invocation", "/tmp/other.json", "--disposition", "continue",
            "--reason", "work remains", "--next-action", "continue"])
        with mock.patch.dict(os.environ, {"WEFORGE_ROLE": "stage",
                                          "WEFORGE_INVOCATION": "/tmp/current.json"}, clear=True), \
                self.assertRaisesRegex(bridge.BridgeError, "conflicts"):
            bridge.command_submit(args)

    def test_standalone_worker_adapter_scrubs_inherited_stage_context(self):
        for lifecycle in (codex_lifecycle, claude_lifecycle):
            with mock.patch.dict(os.environ, {"WEFORGE_ROLE": "stage",
                                              "WEFORGE_INVOCATION": "/tmp/live.json"}, clear=True):
                spec = lifecycle.ADAPTER.prepare_worker(
                    {"backend": lifecycle.ADAPTER.backend,
                     "model": ("gpt-5.6-terra" if lifecycle.ADAPTER.backend == "codex"
                               else "claude-opus-5"), "effort": "high",
                     "permissions": ({"sandbox": "workspace-write", "approval": "never"}
                                     if lifecycle.ADAPTER.backend == "codex"
                                     else {"permission_mode": "acceptEdits"})},
                    "/tmp", "work", [], [], "/tmp/output")
            self.assertEqual(spec.env["WEFORGE_ROLE"], "worker")
            self.assertNotIn("WEFORGE_INVOCATION", spec.env)


class StageInstructionTests(unittest.TestCase):
    def test_documented_stage_and_menu_examples_use_the_executable_contract(self):
        import hashlib
        import re
        from runtime import dispatch, stages
        references = ROOT / "methodologies/superpowers/skills/weforge-superpowers/references"
        menu_doc = json.loads(re.findall(r"```json\n(.*?)\n```", (references / "routing.md").read_text(), re.S)[0])
        raw = protocol.dumps(menu_doc)
        models, profiles, version, coordinator = dispatch._validate_config(menu_doc)
        menu = dispatch.Menu("/example/routing.json", hashlib.sha256(raw).hexdigest(), raw,
                             models, profiles, version, coordinator)
        examples = [json.loads(block) for block in re.findall(
            r"```json\n(.*?)\n```", (references / "runtime.md").read_text(), re.S)]
        stage = examples[0]["stage"]
        stage["route"]["config_sha256"] = menu.digest
        stages.validate_stage(stage, fresh=True)
        for practice in ("plan-work", "ship"):
            execution, route = dispatch.resolve_stage_route(menu, practice, stage["route"])
            self.assertEqual(route["tier"], "advanced")
            self.assertEqual(execution["backend"], "codex")
        selector = examples[1]
        selector["route"]["config_sha256"] = menu.digest
        for practice in (selector["practice"], "converge"):
            execution, route = dispatch.resolve_stage_route(menu, practice, selector["route"])
            self.assertEqual(execution["model"], "claude-opus-5[1m]")
            self.assertEqual(route["assignment"], "long_running_coordinator")
        worker = dict(stage["route"], schema_version=3, tier="general", effort="medium")
        execution, route = dispatch.resolve_route(menu, worker)
        self.assertEqual((route["schema_version"], route["tier"], route["effort"]), (3, "general", "medium"))
        self.assertNotIn("practice", route)

    def test_checkpoint_help_exposes_the_exact_notes_schema_and_phase_order(self):
        done = subprocess.run([sys.executable, "-B", str(BRIDGE), "checkpoint", "--help"],
                              capture_output=True, text=True, check=True)
        self.assertIn("--phase {prepared,in-progress,returned}", done.stdout)
        self.assertIn("optional in-progress at consequential progress", done.stdout)
        self.assertIn("exactly these keys: observation, execution, decisions, evidence, continuation",
                      done.stdout)
        self.assertIn('"observation":["observation note"]', done.stdout)
        self.assertIn('"continuation":["continuation note"]', done.stdout)

    def test_stage_adapters_require_all_bridge_checkpoint_phases(self):
        for lifecycle in (codex_lifecycle, claude_lifecycle):
            prompt = lifecycle.RUNTIME_BLOCK
            self.assertIn("`prepared`", prompt)
            self.assertIn("`in-progress`", prompt)
            self.assertIn("`returned`", prompt)
            self.assertIn("runtime_bridge.py checkpoint", prompt)
            self.assertIn("runtime_bridge.py checkpoint --help", prompt)
            self.assertIn("do not\nguess its note format", prompt)
            self.assertIn("`observation`,\n`execution`, `decisions`, `evidence`, and `continuation`",
                          prompt)
            self.assertIn("necessary scoped commits", prompt)
            self.assertIn("owning-record change is stage-owned work", prompt)
            self.assertIn("`git status`", prompt)
            self.assertIn("even\nwhen code was committed earlier", prompt)
            readback = prompt.index("After the returned\ncheckpoint is read back")
            stage_owned = prompt.index("owning-record change is stage-owned work")
            commits = prompt.index("necessary scoped commits")
            status = prompt.index("`git status`")
            submit = prompt.index("`runtime_bridge.py submit`")
            self.assertLess(readback, stage_owned)
            self.assertLess(stage_owned, commits)
            self.assertLess(commits, status)
            self.assertLess(status, submit)

    def test_runtime_reference_requires_the_checkpoint_command_before_submission(self):
        reference = (ROOT / "methodologies/superpowers/skills/weforge-superpowers/references/runtime.md").read_text()
        self.assertIn('"$BRIDGE" checkpoint', reference)
        self.assertIn("weforge-superpowers/references/runtime_bridge.py", reference)
        self.assertIn("checkpoint --help", reference)
        self.assertNotIn("<method-skill-directory>/runtime_bridge.py", reference)
        self.assertRegex(reference, r"prepared[\s\S]*in-progress[\s\S]*returned")
        self.assertIn("owning-record\nchange is stage-owned work", reference)
        self.assertIn("`git status` before submitting", reference)
        readback = reference.index("After the returned checkpoint is written **and read back**")
        stage_owned = reference.index("owning-record\nchange is stage-owned work")
        commits = reference.index("necessary scoped commits")
        status = reference.index("`git status` before submitting")
        submit = reference.index('python3 "$BRIDGE" submit')
        self.assertLess(readback, stage_owned)
        self.assertLess(stage_owned, commits)
        self.assertLess(commits, status)
        self.assertLess(status, submit)

    def test_managed_checkpoint_boundary_preserves_standalone_procedures(self):
        advance_state = (ROOT / "methodologies/superpowers/skills/weforge-superpowers/"
                         "references/advance-state.md").read_text()
        ship = (ROOT / "methodologies/superpowers/skills/ship/SKILL.md").read_text()
        self.assertIn("In a managed stage, only the bridge writes or replaces the managed",
                      advance_state)
        self.assertIn("`### Current advance` block", advance_state)
        self.assertIn("Standalone advances\nstill use the manual replacement procedure below", advance_state)
        self.assertIn("do not add, copy, or\nhand-write another managed current-advance block", ship)


if __name__ == "__main__":
    unittest.main()
