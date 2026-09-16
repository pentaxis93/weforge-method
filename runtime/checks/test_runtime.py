"""Focused standard-library checks for the WeForge runner core (Task 1a).

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import contextlib
import hashlib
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
ROOT = Path(__file__).resolve().parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from runtime import cli, protocol, state  # noqa: E402

GIT_ENV = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
GIT_ENV.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
RECORD = "public/docs/work.md"
RECORD_BYTES = b"# Work\n\n### Current advance\n\nCheckpoint complete: help-ck-1\n"


def git(cwd, *args):
    return subprocess.run(["git", "-C", str(cwd), *args], check=True, env=GIT_ENV,
                          capture_output=True, text=True).stdout


def sha256(data):
    return hashlib.sha256(data).hexdigest()


class CheckoutCase(unittest.TestCase):
    """A disposable Git checkout whose paths contain spaces."""

    def setUp(self):
        self.tmp = Path(os.path.realpath(tempfile.mkdtemp(prefix="weforge run ")))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.ws = self.tmp / "work space"
        self.ws.mkdir()
        git(self.ws, "init", "-q")
        (self.ws / "public/docs").mkdir(parents=True)
        (self.ws / RECORD).write_bytes(RECORD_BYTES)
        (self.ws / "docs").mkdir()
        (self.ws / "docs/entry notes.md").write_text("entry\n")
        (self.ws / "docs/spec.md").write_text("spec\n")
        (self.ws / "docs/ref.md").write_text("reference\n")
        (self.ws / "docs/work-link.md").symlink_to("../public/docs/work.md")
        self.checkout = protocol.Checkout(workspace=str(self.ws), git_dir=str(self.ws / ".git"))

    def request_doc(self, **changes):
        doc = {
            "schema_version": 1,
            "workspace": str(self.ws),
            "body": "HELP",
            "record": RECORD,
            "entry": {"text": "Advance HELP once.\nReturn at the condition.",
                      "files": ["docs/entry notes.md"]},
            "assignment": {"work": "Plan HELP-1", "return_condition": "Plan recorded",
                           "unit": "HELP-1", "exclusions": ["No publication"]},
            "context": {"spec": "docs/spec.md", "references": ["docs/ref.md"],
                        "text": "Original supplied text\nkept verbatim"},
            "authority": {"request": "Plan HELP-1", "endpoint": "HELP-1 planned",
                          "constraints": ["Local only"],
                          "decisions": [{"id": "D1", "text": "Use JSON", "source": "operator"}]},
            "execution": {"backend": "codex", "model": "gpt-5.5", "effort": "high",
                          "permissions": {"sandbox": "workspace-write", "approval": "never"}},
        }
        doc.update(changes)
        return doc

    def request(self, **changes):
        return protocol.resolve_request(protocol.validate_request(self.request_doc(**changes)),
                                        self.checkout)

    def allowance(self, remaining_invocations=8, remaining_seconds=3600.0):
        return protocol.Allowance(used_invocations=8 - remaining_invocations,
                                  used_seconds=3600.0 - remaining_seconds,
                                  remaining_invocations=remaining_invocations,
                                  remaining_seconds=remaining_seconds,
                                  invocation_seconds=min(900.0, remaining_seconds))

    def prepare(self, request=None, **changes):
        arguments = dict(run_id=str(uuid.uuid4()),
                         operational_dir=str(self.ws / ".git/weforge/runs/HELP-key"),
                         kind="advance", allowance=self.allowance())
        arguments.update(changes)
        return protocol.prepare_invocation(request or self.request(), **arguments)


def result_for(invocation, record_bytes=RECORD_BYTES, **changes):
    doc = {
        "schema_version": 1,
        "run_id": invocation.run_id,
        "invocation_id": invocation.invocation_id,
        "workspace": invocation.workspace,
        "body": invocation.body,
        "checkpoint": {"id": "help-ck-3", "phase": "returned", "record": invocation.record,
                       "sha256": sha256(record_bytes)},
        "disposition": "continue",
        "reason": "Plan recorded",
        "next_action": "Implement HELP-1 within the carried endpoint",
        "evidence": ["public/docs/plans/HELP-1.md"],
        "questions": [],
    }
    doc.update(changes)
    return doc


def encode(doc):
    return json.dumps(doc).encode()


QUESTION = {"id": "Q1", "text": "Which endpoint?", "context": "Two targets exist",
            "options": ["local", "remote"], "blocked_work": "Delivery planning"}


class StrictJsonTests(unittest.TestCase):
    def test_rejects_duplicate_keys_at_any_depth(self):
        for text in (b'{"a": 1, "a": 2}', b'{"a": {"b": 1, "b": 1}}', b'[{"x": 0, "x": 0}]'):
            with self.subTest(text=text), self.assertRaisesRegex(protocol.ProtocolError, "duplicate"):
                protocol.loads(text, "request")

    def test_rejects_non_finite_numbers(self):
        for text in (b'{"a": NaN}', b'{"a": Infinity}', b'{"a": -Infinity}', b'{"a": 1e999}'):
            with self.subTest(text=text), self.assertRaises(protocol.ProtocolError):
                protocol.loads(text, "request")

    def test_rejects_invalid_encoding_and_syntax(self):
        for text in (b"\xff{}", b"{", b""):
            with self.subTest(text=text), self.assertRaises(protocol.ProtocolError):
                protocol.loads(text, "request")

    def test_accepts_plain_json(self):
        self.assertEqual(protocol.loads(b'{"a": [1, 2.5, "x"]}', "request"), {"a": [1, 2.5, "x"]})


class RequestValidationTests(CheckoutCase):
    def test_defaults_are_filled_and_recorded(self):
        doc = protocol.validate_request(self.request_doc())
        self.assertEqual(doc["limits"], {"invocation_seconds": 900, "total_seconds": 3600,
                                         "max_invocations": 8, "grace_seconds": 5,
                                         "output_stream_bytes": 10 * 1024 * 1024})

    def test_positive_finite_overrides_are_recorded(self):
        doc = protocol.validate_request(self.request_doc(
            limits={"invocation_seconds": 0.5, "max_invocations": 2, "output_stream_bytes": 4096}))
        self.assertEqual(doc["limits"]["invocation_seconds"], 0.5)
        self.assertEqual(doc["limits"]["max_invocations"], 2)
        self.assertEqual(doc["limits"]["output_stream_bytes"], 4096)
        self.assertEqual(doc["limits"]["total_seconds"], 3600)

    def test_rejects_unknown_versions(self):
        for version in (2, 0, "1", True, 1.0, None):
            with self.subTest(version=version), self.assertRaisesRegex(protocol.ProtocolError, "schema_version"):
                protocol.validate_request(self.request_doc(schema_version=version))
        doc = self.request_doc()
        del doc["schema_version"]
        with self.assertRaisesRegex(protocol.ProtocolError, "schema_version"):
            protocol.validate_request(doc)

    def test_rejects_unknown_fields_at_every_level(self):
        cases = [
            ("output_path", "/tmp/elsewhere.json", None),
            ("assignment", None, {"work": "w", "return_condition": "r", "retry": True}),
            ("limits", None, {"tokens": 100}),
            ("execution", None, {"backend": "codex", "model": "m", "effort": "high",
                                 "permissions": {"sandbox": "read-only"}, "fallback_model": "x"}),
            ("entry", None, {"text": "t", "command": "rm -rf /"}),
        ]
        for key, value, nested in cases:
            with self.subTest(key=key), self.assertRaisesRegex(protocol.ProtocolError, "unknown"):
                protocol.validate_request(self.request_doc(**{key: nested if nested else value}))

    def test_rejects_missing_required_inputs(self):
        for key in ("workspace", "body", "record", "entry", "assignment", "context",
                    "authority", "execution"):
            doc = self.request_doc()
            del doc[key]
            with self.subTest(key=key), self.assertRaisesRegex(protocol.ProtocolError, key):
                protocol.validate_request(doc)
        nested = [("assignment", "return_condition"), ("execution", "model"),
                  ("execution", "permissions"), ("execution", "effort"),
                  ("authority", "endpoint"), ("entry", "text")]
        for parent, key in nested:
            doc = self.request_doc()
            del doc[parent][key]
            with self.subTest(parent=parent, key=key), self.assertRaisesRegex(protocol.ProtocolError, key):
                protocol.validate_request(doc)

    def test_rejects_nan_infinite_nonpositive_and_mistyped_limits(self):
        for key in ("invocation_seconds", "total_seconds", "grace_seconds"):
            for value in (0, -1, -0.5, float("nan"), float("inf"), True, "900", None, 10 ** 400):
                with self.subTest(key=key, value=value), self.assertRaisesRegex(protocol.ProtocolError, key):
                    protocol.validate_request(self.request_doc(limits={key: value}))
        for key in ("max_invocations", "output_stream_bytes"):
            for value in (0, -3, 1.5, 2.0, True, "8", float("inf")):
                with self.subTest(key=key, value=value), self.assertRaisesRegex(protocol.ProtocolError, key):
                    protocol.validate_request(self.request_doc(limits={key: value}))

    def test_rejects_malformed_ids_and_paths(self):
        cases = [
            {"body": ""}, {"body": "HE LP"}, {"body": "-HELP"}, {"body": "a/b"},
            {"body": "../x"}, {"body": 7},
            {"workspace": "relative/checkout"}, {"workspace": ""},
            {"workspace": "/tmp/a\x00b"}, {"workspace": "/tmp/a\nb"},
            {"record": ""}, {"record": "a\x00b"}, {"record": ["public/docs/work.md"]},
            {"entry": {"text": "t", "files": [""]}},
            {"entry": {"text": "t", "files": "docs/spec.md"}},
            {"assignment": {"work": "w", "return_condition": "r", "unit": "has space"}},
            {"authority": {"request": "r", "endpoint": "e",
                           "decisions": [{"id": "D1", "text": "a"}, {"id": "D1", "text": "b"}]}},
        ]
        for change in cases:
            with self.subTest(change=change), self.assertRaises(protocol.ProtocolError):
                protocol.validate_request(self.request_doc(**change))

    def test_accepts_paths_with_spaces(self):
        doc = protocol.validate_request(self.request_doc(record="public/my docs/work file.md"))
        self.assertEqual(doc["record"], "public/my docs/work file.md")
        self.assertIn(" ", doc["workspace"])

    def test_rejects_incompatible_execution_settings(self):
        base = {"backend": "codex", "model": "gpt-5.5", "effort": "high",
                "permissions": {"sandbox": "workspace-write"}}
        cases = [
            {"backend": "gemini"},
            {"model": "--dangerously-bypass-approvals-and-sandbox"},
            {"model": "gpt 5"},
            {"effort": ""},
            {"permissions": {}},
            {"permissions": {"sandbox": {"nested": True}}},
            {"permissions": {"sandbox": "--yolo"}},
            {"permissions": {"sandbox": 3}},
            {"permissions": {"allowed_tools": []}},
            {"plugin_skills": [{"plugin": "superpowers", "skill": "brainstorming"}]},
            {"plugin_skills": [{"plugin": "superpowers@market", "skill": "Bad Skill"}]},
            {"plugin_skills": [{"plugin": "superpowers@market", "skill": "brainstorming"},
                               {"plugin": "superpowers@market", "skill": "brainstorming"}]},
        ]
        for change in cases:
            with self.subTest(change=change), self.assertRaisesRegex(protocol.ProtocolError, "execution"):
                protocol.validate_request(self.request_doc(execution={**base, **change}))

    def test_accepts_explicit_backend_settings(self):
        execution = {"backend": "claude", "model": "claude-opus-5[1m]", "effort": "max",
                     "permissions": {"permission_mode": "acceptEdits",
                                     "allowed_tools": ["Read", "Bash(git status:*)"],
                                     "strict": True},
                     "plugin_skills": [{"plugin": "superpowers@claude-plugins", "skill": "brainstorming"}]}
        doc = protocol.validate_request(self.request_doc(execution=execution))
        self.assertEqual(doc["execution"], execution)

    def test_rejects_non_object_request(self):
        for value in ([], "request", None, 1):
            with self.subTest(value=value), self.assertRaises(protocol.ProtocolError):
                protocol.validate_request(value)


class RequestResolutionTests(CheckoutCase):
    def test_canonicalizes_record_through_symlink_aliases(self):
        for record in (RECORD, "docs/work-link.md", "./public/docs/../docs/work.md",
                       str(self.ws / "docs/work-link.md")):
            with self.subTest(record=record):
                self.assertEqual(self.request(record=record).record, RECORD)

    def test_rejects_records_outside_or_absent(self):
        (self.tmp / "outside.md").write_text("outside\n")
        (self.ws / "docs/escape.md").symlink_to(self.tmp / "outside.md")
        for record in ("../outside.md", str(self.tmp / "outside.md"), "docs/escape.md",
                       "public/docs/missing.md", "docs", ".git/config", "."):
            with self.subTest(record=record), self.assertRaisesRegex(protocol.ProtocolError, "record"):
                self.request(record=record)

    def test_resolves_input_files_to_absolute_canonical_paths(self):
        doc = self.request().data()
        self.assertEqual(doc["workspace"], str(self.ws))
        self.assertEqual(doc["entry"]["files"], [str(self.ws / "docs/entry notes.md")])
        self.assertEqual(doc["context"]["spec"], str(self.ws / "docs/spec.md"))
        self.assertEqual(doc["context"]["references"], [str(self.ws / "docs/ref.md")])
        self.assertEqual(doc["context"]["text"], "Original supplied text\nkept verbatim")

    def test_rejects_missing_unreadable_or_irregular_input_files(self):
        cases = [{"entry": {"text": "t", "files": ["docs/missing.md"]}},
                 {"entry": {"text": "t", "files": ["docs"]}},
                 {"context": {"spec": "docs/nope.md"}},
                 {"authority": {"request": "r", "endpoint": "e", "references": ["missing"]}}]
        if os.geteuid() != 0:
            locked = self.ws / "docs/locked.md"
            locked.write_text("secret\n")
            locked.chmod(0)
            cases.append({"entry": {"text": "t", "files": ["docs/locked.md"]}})
        for change in cases:
            with self.subTest(change=change), self.assertRaises(protocol.ProtocolError):
                self.request(**change)

    def test_checkout_must_be_the_request_workspace(self):
        other = protocol.Checkout(workspace=str(self.tmp), git_dir=str(self.tmp / ".git"))
        with self.assertRaisesRegex(protocol.ProtocolError, "workspace"):
            protocol.resolve_request(protocol.validate_request(self.request_doc()), other)
        alias = self.tmp / "alias ws"
        alias.symlink_to(self.ws)
        request = protocol.resolve_request(
            protocol.validate_request(self.request_doc(workspace=str(alias))), self.checkout)
        self.assertEqual(request.workspace, str(self.ws))

    def test_normalized_document_revalidates_unchanged(self):
        request = self.request(limits={"max_invocations": 3})
        again = protocol.validate_request(protocol.loads(request.document, "request"))
        self.assertEqual(again, request.data())
        self.assertEqual((request.workspace, request.git_dir, request.body),
                         (str(self.ws), str(self.ws / ".git"), "HELP"))


class PreparedInvocationTests(CheckoutCase):
    def test_fresh_uuids_and_contained_absolute_result_destination(self):
        request = self.request()
        run_id = str(uuid.uuid4())
        first = self.prepare(request, run_id=run_id)
        second = self.prepare(request, run_id=run_id)
        self.assertNotEqual(first.invocation_id, second.invocation_id)
        self.assertEqual(uuid.UUID(first.invocation_id).version, 4)
        operational = self.ws / ".git/weforge/runs/HELP-key"
        self.assertEqual(Path(first.invocation_dir),
                         operational / run_id / "invocations" / first.invocation_id)
        self.assertTrue(os.path.isabs(first.result_path))
        self.assertEqual(Path(first.result_path), Path(first.invocation_dir) / "result.json")
        self.assertTrue(protocol.new_run_id() != protocol.new_run_id())

    def test_carries_identity_prior_refs_allowance_context_and_answers(self):
        request = self.request()
        checkpoint = {"id": "help-ck-2", "phase": "returned", "record": RECORD,
                      "sha256": sha256(RECORD_BYTES)}
        answers = [{"id": "Q1", "answer": "local", "source": "operator"}]
        operational = self.ws / ".git/weforge/runs/HELP-key"
        receipt = str(operational / str(uuid.uuid4()) / "journal/00000002.json")
        failed = str(operational / str(uuid.uuid4()) / "invocations" / str(uuid.uuid4()))
        invocation = self.prepare(request, kind="reconcile", prior_receipt=receipt,
                                  prior_invocation=failed, prior_checkpoint=checkpoint,
                                  answers=answers, allowance=self.allowance(3, 120.0))
        doc = invocation.data()
        expected = request.data()
        self.assertEqual(doc["protocol_version"], 1)
        self.assertEqual(doc["attempt_kind"], "reconcile")
        self.assertEqual((doc["workspace"], doc["body"], doc["record"]), (str(self.ws), "HELP", RECORD))
        self.assertEqual(doc["operational_dir"], str(operational))
        self.assertEqual(doc["prior"], {"receipt": receipt, "invocation": failed,
                                        "checkpoint": checkpoint})
        self.assertEqual(doc["allowance"]["remaining_invocations"], 3)
        self.assertEqual(doc["allowance"]["invocation_seconds"], 120.0)
        self.assertEqual(doc["answers"], answers)
        for key in ("entry", "assignment", "context", "authority", "execution", "limits"):
            self.assertEqual(doc[key], expected[key], key)

    def test_rejects_invalid_construction(self):
        request = self.request()
        wrong_record = {"id": "c", "phase": "returned", "record": "docs/spec.md", "sha256": "0" * 64}
        not_returned = {"id": "c", "phase": "in-progress", "record": RECORD, "sha256": "0" * 64}
        operational = self.ws / ".git/weforge/runs/HELP-key"
        receipt = str(operational / str(uuid.uuid4()) / "journal/00000001.json")
        failed = str(operational / str(uuid.uuid4()) / "invocations" / str(uuid.uuid4()))
        cases = [
            {"kind": "retry"},
            {"kind": "reconcile"},
            {"kind": "reconcile", "prior_receipt": receipt},
            {"kind": "reconcile", "prior_invocation": failed},
            {"prior_receipt": "journal/00000002.json"},
            {"prior_receipt": str(self.tmp / "elsewhere/journal/00000001.json")},
            {"prior_invocation": str(self.tmp / "elsewhere")},
            {"prior_invocation": "invocations/x"},
            {"assignment": {}},
            {"assignment": {"work": "Retry everything"}},
            {"allowance": self.allowance(0, 100.0)},
            {"allowance": self.allowance(2, 0.0)},
            {"allowance": protocol.Allowance(0, 0, 1, 10 ** 400, 900)},
            {"allowance": protocol.Allowance(10 ** 400, 10 ** 400, 1, 900, 900)},
            {"operational_dir": "relative/dir"},
            {"run_id": "not-a-uuid"},
            {"prior_checkpoint": wrong_record},
            {"prior_checkpoint": not_returned},
            {"answers": [{"id": "Q1", "answer": "a", "source": "s"},
                         {"id": "Q1", "answer": "b", "source": "s"}]},
        ]
        for change in cases:
            with self.subTest(change=change), self.assertRaises(protocol.ProtocolError):
                self.prepare(request, **change)

    def test_assignment_override_replaces_only_the_assignment(self):
        request = self.request()
        override = {"work": "Reconcile once", "return_condition": "State recorded",
                    "exclusions": ["No publication", "Do not retry"]}
        doc = self.prepare(request, assignment=override).data()
        self.assertEqual(doc["assignment"], override)
        for key in ("entry", "context", "authority", "execution", "limits"):
            self.assertEqual(doc[key], request.data()[key], key)
        self.assertEqual(self.prepare(request).data()["assignment"], request.data()["assignment"])

    def test_prepared_invocation_is_immutable(self):
        invocation = self.prepare()
        with self.assertRaises(AttributeError):
            invocation.result_path = "/tmp/elsewhere.json"
        doc = invocation.data()
        doc["result_path"] = "/tmp/elsewhere.json"
        self.assertNotEqual(invocation.data()["result_path"], "/tmp/elsewhere.json")

    def test_parse_round_trip_and_tamper_rejection(self):
        invocation = self.prepare()
        self.assertEqual(protocol.parse_invocation(invocation.document), invocation)
        tampered = invocation.data()
        tampered["result_path"] = str(self.tmp / "result.json")
        with self.assertRaisesRegex(protocol.ProtocolError, "result_path"):
            protocol.parse_invocation(encode(tampered))


class ResultValidationTests(CheckoutCase):
    def setUp(self):
        super().setUp()
        self.invocation = self.prepare()

    def assertAssociation(self, data):
        with self.assertRaises(protocol.AssociationError):
            protocol.validate_result(data, self.invocation)

    def assertMalformed(self, data):
        with self.assertRaises(protocol.ProtocolError) as caught:
            protocol.validate_result(data, self.invocation)
        self.assertNotIsInstance(caught.exception, protocol.AssociationError)

    def test_accepts_each_disposition(self):
        for disposition in ("continue", "blocked", "fulfilled"):
            with self.subTest(disposition=disposition):
                accepted = protocol.validate_result(
                    encode(result_for(self.invocation, disposition=disposition)), self.invocation)
                self.assertEqual(accepted.disposition, disposition)
                self.assertEqual(accepted.record_bytes, RECORD_BYTES)
                self.assertEqual(accepted.checkpoint["sha256"], sha256(RECORD_BYTES))
        accepted = protocol.validate_result(encode(result_for(
            self.invocation, disposition="await-decision", questions=[QUESTION])), self.invocation)
        self.assertEqual(accepted.data()["questions"], [QUESTION])

    def test_rejects_old_result_from_prior_invocation(self):
        old = self.prepare(run_id=self.invocation.run_id)
        self.assertAssociation(encode(result_for(old)))

    def test_rejects_wrong_run_or_invocation(self):
        self.assertAssociation(encode(result_for(self.invocation, run_id=str(uuid.uuid4()))))
        self.assertAssociation(encode(result_for(self.invocation, invocation_id=str(uuid.uuid4()))))

    def test_rejects_wrong_workspace_or_body(self):
        alias = self.tmp / "alias"
        alias.symlink_to(self.ws)
        self.assertAssociation(encode(result_for(self.invocation, workspace=str(alias))))
        self.assertAssociation(encode(result_for(self.invocation, workspace=str(self.tmp))))
        self.assertAssociation(encode(result_for(self.invocation, body="OTHER")))

    def test_rejects_wrong_record_path(self):
        for record in ("docs/spec.md", "docs/work-link.md", str(self.ws / RECORD)):
            doc = result_for(self.invocation)
            doc["checkpoint"]["record"] = record
            with self.subTest(record=record):
                self.assertAssociation(encode(doc))

    def test_rejects_record_changed_after_return(self):
        data = encode(result_for(self.invocation))
        with open(self.ws / RECORD, "ab") as handle:
            handle.write(b"later edit\n")
        self.assertAssociation(data)

    def test_rejects_record_replaced_by_symlink_with_same_bytes(self):
        data = encode(result_for(self.invocation))
        copy = self.ws / "public/docs/copy.md"
        copy.write_bytes(RECORD_BYTES)
        (self.ws / RECORD).unlink()
        (self.ws / RECORD).symlink_to("copy.md")
        self.assertAssociation(data)

    def test_rejects_malformed_hashes(self):
        for digest in ("ABC", sha256(RECORD_BYTES).upper(), 5):
            doc = result_for(self.invocation)
            doc["checkpoint"]["sha256"] = digest
            with self.subTest(digest=digest):
                self.assertMalformed(encode(doc))

    def test_rejects_two_or_unknown_dispositions(self):
        self.assertMalformed(encode(result_for(self.invocation, disposition=["continue", "fulfilled"])))
        self.assertMalformed(encode(result_for(self.invocation, disposition="continue,fulfilled")))
        self.assertMalformed(encode(result_for(self.invocation, disposition="done")))
        text = encode(result_for(self.invocation)).decode()
        doubled = text.replace('"disposition": "continue"',
                               '"disposition": "continue", "disposition": "fulfilled"')
        self.assertNotEqual(text, doubled)
        self.assertMalformed(doubled.encode())
        doc = result_for(self.invocation)
        del doc["disposition"]
        self.assertMalformed(encode(doc))

    def test_rejects_unknown_or_missing_fields_and_versions(self):
        self.assertMalformed(encode(result_for(self.invocation, status="ok")))
        doc = result_for(self.invocation)
        del doc["evidence"]
        self.assertMalformed(encode(doc))
        self.assertMalformed(encode(result_for(self.invocation, schema_version=2)))
        self.assertMalformed(b'["not", "an", "object"]')
        self.assertMalformed(b"{")

    def test_rejects_non_returned_phase(self):
        doc = result_for(self.invocation)
        doc["checkpoint"]["phase"] = "in-progress"
        self.assertMalformed(encode(doc))

    def test_questions_shape_follows_disposition(self):
        cases = [
            result_for(self.invocation, disposition="await-decision", questions=[]),
            result_for(self.invocation, disposition="continue", questions=[QUESTION]),
            result_for(self.invocation, disposition="await-decision",
                       questions=[{k: v for k, v in QUESTION.items() if k != "blocked_work"}]),
            result_for(self.invocation, disposition="await-decision", questions=[QUESTION, QUESTION]),
            result_for(self.invocation, disposition="await-decision",
                       questions=[{**QUESTION, "priority": "high"}]),
        ]
        for doc in cases:
            with self.subTest(doc=doc["questions"]):
                self.assertMalformed(encode(doc))


class AnswersTests(unittest.TestCase):
    QUESTIONS = [QUESTION, {**QUESTION, "id": "Q2"}]

    def answers(self, *items, **changes):
        doc = {"schema_version": 1, "answers": list(items)}
        doc.update(changes)
        return encode(doc)

    def test_accepts_answers_by_saved_question_id(self):
        answers = protocol.validate_answers(self.answers(
            {"id": "Q2", "answer": "remote", "source": "operator", "rationale": "Cheaper"}),
            self.QUESTIONS)
        self.assertEqual(answers, ({"id": "Q2", "answer": "remote", "source": "operator",
                                    "rationale": "Cheaper"},))

    def test_rejects_unknown_duplicate_or_malformed_answers(self):
        good = {"id": "Q1", "answer": "local", "source": "operator"}
        cases = [
            self.answers({**good, "id": "Q9"}),
            self.answers(good, good),
            self.answers({"id": "Q1", "answer": "local"}),
            self.answers({**good, "priority": 1}),
            self.answers(),
            self.answers(good, schema_version=2),
            self.answers(good, extra=True),
            b'{"schema_version": 1, "answers": [], "answers": []}',
        ]
        for data in cases:
            with self.subTest(data=data), self.assertRaises(protocol.ProtocolError):
                protocol.validate_answers(data, self.QUESTIONS)


class DiscoveryTests(CheckoutCase):
    def test_discovers_canonical_top_level_and_git_dir(self):
        self.assertEqual(state.discover_checkout(str(self.ws)), self.checkout)

    def test_symlink_alias_resolves_to_same_identity(self):
        alias = self.tmp / "alias checkout"
        alias.symlink_to(self.ws)
        self.assertEqual(state.discover_checkout(str(alias)), self.checkout)

    def test_ignores_caller_git_environment(self):
        other = self.tmp / "other"
        other.mkdir()
        git(other, "init", "-q")
        with mock.patch.dict(os.environ, GIT_DIR=str(other / ".git"), GIT_WORK_TREE=str(other)):
            self.assertEqual(state.discover_checkout(str(self.ws)), self.checkout)

    def test_rejects_subdirectory_missing_relative_and_non_checkout(self):
        plain = self.tmp / "plain dir"
        plain.mkdir()
        for path in (str(self.ws / "docs"), str(self.tmp / "missing"), str(plain), "work space",
                     str(self.ws / RECORD)):
            with self.subTest(path=path), self.assertRaises(state.StateError):
                state.discover_checkout(path)

    def test_linked_worktree_has_its_own_git_dir(self):
        git(self.ws, "-c", "user.name=t", "-c", "user.email=t@example.invalid",
            "commit", "-q", "--allow-empty", "-m", "init")
        linked = self.tmp / "linked tree"
        git(self.ws, "worktree", "add", "-q", "-b", "linked", str(linked))
        checkout = state.discover_checkout(str(linked))
        self.assertEqual(checkout.workspace, str(linked))
        self.assertNotEqual(checkout.git_dir, self.checkout.git_dir)
        self.assertTrue(checkout.git_dir.startswith(str(self.ws / ".git/worktrees") + os.sep))


class RegistryTests(CheckoutCase):
    def test_single_body_per_record_and_alias_rejection(self):
        body = state.register_body(self.request())
        self.assertEqual(state.register_body(self.request()), body)
        self.assertEqual(state.register_body(self.request(record="docs/work-link.md")), body)
        with self.assertRaisesRegex(state.AliasRejected, "HELP"):
            state.register_body(self.request(body="HELP2"))
        (self.ws / "public/docs/other.md").write_text("other\n")
        with self.assertRaisesRegex(state.AliasRejected, "HELP"):
            state.register_body(self.request(record="public/docs/other.md"))
        self.assertEqual(state.lookup_body(self.checkout, "HELP"), body)
        self.assertIsNone(state.lookup_body(self.checkout, "HELP2"))

    def test_body_key_is_derived_from_canonical_record_and_body(self):
        key = state.body_key(RECORD, "HELP")
        self.assertEqual(key, state.body_key(RECORD, "HELP"))
        self.assertTrue(key.startswith("HELP-"))
        self.assertNotEqual(key, state.body_key("public/docs/other.md", "HELP"))
        body = state.register_body(self.request())
        self.assertEqual(body.key, key)
        self.assertEqual(Path(body.dir), self.ws / ".git/weforge/runs" / key)

    def test_lookup_before_registration_creates_nothing(self):
        self.assertIsNone(state.lookup_body(self.checkout, "HELP"))
        self.assertFalse((self.ws / ".git/weforge").exists())

    def test_corrupt_registry_is_reported(self):
        (self.ws / ".git/weforge").mkdir(mode=0o700)
        (self.ws / ".git/weforge/registry.json").write_text('{"schema_version": 1, "bodies": 3}')
        with self.assertRaises(state.CorruptRecord):
            state.lookup_body(self.checkout, "HELP")


class StateCase(CheckoutCase):
    def setUp(self):
        super().setUp()
        self.req = self.request()
        self.body = state.register_body(self.req)
        self.run = state.create_run(self.body, self.req)

    def prepared(self, **changes):
        allowance = state.compute_allowance(self.req.data()["limits"], state.read_journal(self.run))
        arguments = dict(run_id=self.run.run_id, operational_dir=self.body.dir, kind="advance",
                         allowance=allowance)
        arguments.update(changes)
        return protocol.prepare_invocation(self.req, **arguments)


def modes(root):
    found = {}
    for directory, names, files in os.walk(root):
        found[directory] = os.lstat(directory).st_mode
        for name in files:
            path = os.path.join(directory, name)
            found[path] = os.lstat(path).st_mode
    return found


class PermissionTests(CheckoutCase):
    def test_private_directories_and_files_under_permissive_and_restrictive_umasks(self):
        for mask in (0o000, 0o277):
            previous = os.umask(mask)
            try:
                request = self.request()
                body = state.register_body(request)
                run = state.create_run(body, request)
                invocation = protocol.prepare_invocation(
                    request, run_id=run.run_id, operational_dir=body.dir, kind="advance",
                    allowance=state.compute_allowance(request.data()["limits"], []))
                state.write_invocation(run, invocation)
                state.append_journal(run, {"type": "reservation",
                                           "invocation_id": invocation.invocation_id,
                                           "kind": "advance", "reserved_seconds": 900})
            finally:
                os.umask(previous)
        found = modes(self.ws / ".git/weforge")
        self.assertGreater(len(found), 16)
        for path, mode in found.items():
            expected = 0o700 if stat.S_ISDIR(mode) else 0o600
            with self.subTest(path=path):
                self.assertEqual(stat.S_IMODE(mode), expected)
                self.assertFalse(stat.S_ISLNK(mode))


class PersistenceTests(StateCase):
    def test_create_run_records_request_status_and_current_run(self):
        self.assertEqual(state.current_run_id(self.body), self.run.run_id)
        self.assertEqual(state.list_runs(self.body), [self.run.run_id])
        self.assertEqual(state.read_request(self.run), self.req.data())
        status = state.read_status(self.run)
        self.assertEqual(status["execution_status"], "prepared")
        self.assertIsNone(status["disposition"])

    def test_immutable_files_refuse_replacement(self):
        with self.assertRaises(FileExistsError):
            state.write_immutable(Path(self.run.dir) / "request.json", b"{}")
        self.assertEqual(state.read_request(self.run), self.req.data())
        invocation = self.prepared()
        state.write_invocation(self.run, invocation)
        with self.assertRaises(FileExistsError):
            state.write_invocation(self.run, invocation)
        self.assertEqual(state.read_invocation(self.run, invocation.invocation_id), invocation)

    def test_invocation_from_another_run_is_rejected(self):
        other = self.prepared(run_id=str(uuid.uuid4()))
        with self.assertRaises(state.StateError):
            state.write_invocation(self.run, other)

    def test_interrupted_replacement_keeps_committed_status_and_retains_temporary(self):
        committed = state.read_status(self.run)
        changed = dict(committed, execution_status="running", reason="Supervisor active",
                       next_action="Wait or stop the run")
        with mock.patch("runtime.state.os.replace", side_effect=OSError("injected")):
            with self.assertRaises(OSError):
                state.write_status(self.run, changed)
        self.assertEqual(state.read_status(self.run), committed)
        temporaries = state.list_temporaries(self.body)
        self.assertEqual(len(temporaries), 1)
        self.assertIn("status.json", temporaries[0])
        with mock.patch("runtime.state.os.fsync", side_effect=OSError("injected")):
            with self.assertRaises(OSError):
                state.write_status(self.run, changed)
        self.assertEqual(state.read_status(self.run), committed)
        self.assertEqual(len(state.list_temporaries(self.body)), 2)
        state.write_status(self.run, changed)
        self.assertEqual(state.read_status(self.run), changed)

    def test_incomplete_temporaries_are_never_read_as_committed(self):
        run_dir = Path(self.run.dir)
        (run_dir / ".tmp.status.json.deadbeef").write_bytes(b'{"execution_status": "retur')
        state.append_journal(self.run, {"type": "charge", "invocation_id": None, "seconds": 1,
                                        "basis": "measured"})
        (run_dir / "journal/.tmp.00000002.json.cafe").write_bytes(b"{")
        self.assertEqual(state.read_status(self.run)["execution_status"], "prepared")
        self.assertEqual([entry["seq"] for entry in state.read_journal(self.run)], [1])

    def test_replacement_fsyncs_file_and_containing_directory(self):
        real_fsync = os.fsync
        kinds = []

        def spy(fd):
            kinds.append(stat.S_IFMT(os.fstat(fd).st_mode))
            return real_fsync(fd)

        with mock.patch("runtime.state.os.fsync", side_effect=spy):
            state.write_status(self.run, state.read_status(self.run))
        self.assertIn(stat.S_IFREG, kinds)
        self.assertIn(stat.S_IFDIR, kinds)
        self.assertLess(kinds.index(stat.S_IFREG), len(kinds) - 1 - kinds[::-1].index(stat.S_IFDIR))

    def test_status_validation(self):
        status = state.read_status(self.run)
        for change in ({"execution_status": "done"}, {"execution_status": "returned"},
                       {"disposition": "fulfilled"}, {"receipt": 0}, {"extra": 1}):
            with self.subTest(change=change), self.assertRaises(protocol.ProtocolError):
                state.write_status(self.run, dict(status, **change))

    def test_journal_is_append_only_and_ordered(self):
        invocation = self.prepared()
        entries = [
            {"type": "reservation", "invocation_id": invocation.invocation_id, "kind": "advance",
             "reserved_seconds": 900},
            {"type": "charge", "invocation_id": invocation.invocation_id, "seconds": 3.5,
             "basis": "measured"},
            {"type": "receipt", "invocation_id": invocation.invocation_id, "kind": "advance",
             "outcome": "failed", "disposition": None, "checkpoint": None, "snapshot": None,
             "result": None, "reason": "No associated result", "next_action": "Reconcile once"},
        ]
        self.assertEqual([state.append_journal(self.run, entry) for entry in entries], [1, 2, 3])
        self.assertEqual(state.read_journal(self.run), [dict(entry, seq=index + 1)
                                                        for index, entry in enumerate(entries)])
        with self.assertRaises(FileExistsError):
            state.write_immutable(Path(self.run.dir) / "journal/00000001.json", b"{}")
        bad = [{"type": "note"}, {**entries[0], "reserved_seconds": 0},
               {**entries[0], "reserved_seconds": 10 ** 400}, {**entries[1], "seconds": 10 ** 400},
               {**entries[1], "basis": "guessed"}, {**entries[2], "outcome": "returned"},
               {**entries[0], "seq": 9}]
        for entry in bad:
            with self.subTest(entry=entry), self.assertRaises(protocol.ProtocolError):
                state.append_journal(self.run, entry)
        self.assertEqual(len(state.read_journal(self.run)), 3)

    def test_journal_gap_is_reported_as_corrupt(self):
        for _ in range(2):
            state.append_journal(self.run, {"type": "charge", "invocation_id": None, "seconds": 1,
                                            "basis": "measured"})
        (Path(self.run.dir) / "journal/00000001.json").unlink()
        with self.assertRaisesRegex(state.CorruptRecord, "gap"):
            state.read_journal(self.run)

    def test_returned_receipt_stores_checkpoint_snapshot(self):
        invocation = self.prepared()
        state.write_invocation(self.run, invocation)
        accepted = protocol.validate_result(encode(result_for(
            invocation, disposition="await-decision", questions=[QUESTION])), invocation)
        seq = state.record_returned(self.run, invocation, accepted)
        receipt = state.read_journal(self.run)[seq - 1]
        self.assertEqual(receipt["outcome"], "returned")
        self.assertEqual(receipt["disposition"], "await-decision")
        self.assertEqual(receipt["checkpoint"], accepted.checkpoint)
        self.assertEqual(receipt["result"]["questions"], [QUESTION])
        snapshot = Path(self.run.dir) / receipt["snapshot"]
        self.assertEqual(snapshot.read_bytes(), RECORD_BYTES)
        self.assertEqual(stat.S_IMODE(snapshot.stat().st_mode), 0o600)
        failed = state.record_failed(self.run, self.prepared(), "Exit 0 without a result",
                                     "Reconcile the attempt once")
        self.assertEqual(state.read_journal(self.run)[failed - 1]["outcome"], "failed")


class AllowanceTests(unittest.TestCase):
    LIMITS = dict(protocol.DEFAULT_LIMITS)
    A, B = str(uuid.uuid4()), str(uuid.uuid4())

    def reservation(self, invocation, seconds=900, kind="advance"):
        entry = {"type": "reservation", "invocation_id": invocation, "kind": kind,
                 "reserved_seconds": seconds}
        if kind == "reconcile":
            entry["reconciles"] = {"run_id": str(uuid.uuid4()), "invocation_id": self.A}
        return entry

    def charge(self, invocation, seconds, basis="measured"):
        return {"type": "charge", "invocation_id": invocation, "seconds": seconds, "basis": basis}

    def test_defaults_without_entries(self):
        allowance = state.compute_allowance(self.LIMITS, [])
        self.assertEqual((allowance.remaining_invocations, allowance.remaining_seconds,
                          allowance.invocation_seconds), (8, 3600, 900))

    def test_unsettled_reservation_is_charged_conservatively(self):
        allowance = state.compute_allowance(self.LIMITS, [self.reservation(self.A)])
        self.assertEqual((allowance.used_invocations, allowance.used_seconds), (1, 900))

    def test_settlement_and_unattributed_charges(self):
        allowance = state.compute_allowance(self.LIMITS, [
            self.reservation(self.A), self.charge(self.A, 12.5),
            self.reservation(self.B, kind="reconcile"), self.charge(self.B, 900, "unknown"),
            self.charge(None, 30)])
        self.assertEqual((allowance.used_invocations, allowance.used_seconds), (2, 942.5))
        self.assertEqual(allowance.remaining_seconds, 3600 - 942.5)

    def test_exhaustion_floors_at_zero(self):
        limits = dict(self.LIMITS, max_invocations=2, total_seconds=100)
        allowance = state.compute_allowance(limits, [
            self.reservation(self.A, 100), self.charge(None, 50), self.reservation(self.B, 1)])
        self.assertEqual((allowance.remaining_invocations, allowance.remaining_seconds,
                          allowance.invocation_seconds), (0, 0, 0))

    def test_duplicate_reservation_is_corrupt(self):
        with self.assertRaises(state.CorruptRecord):
            state.compute_allowance(self.LIMITS, [self.reservation(self.A), self.reservation(self.A)])


PROGRAM = "/opt/weforge dist/bin/weforge-run"


def run_cli(*argv):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = cli.main(list(argv), program=PROGRAM)
    return code, json.loads(out.getvalue())


def fingerprint(root):
    """Everything but access times: type, mode, size, mtime, ctime, inode, content."""
    found = {}
    for directory, dirs, files in os.walk(root):
        for path in [directory, *(os.path.join(directory, name) for name in dirs + files)]:
            info = os.lstat(path)
            entry = (stat.S_IFMT(info.st_mode), stat.S_IMODE(info.st_mode), info.st_size,
                     info.st_mtime_ns, info.st_ctime_ns, info.st_ino, info.st_nlink)
            if stat.S_ISREG(info.st_mode):
                entry += (sha256(Path(path).read_bytes()),)
            elif stat.S_ISLNK(info.st_mode):
                entry += (os.readlink(path),)
            found[os.path.relpath(path, root)] = entry
    return found


def pycache(root):
    return [directory for directory, dirs, _ in os.walk(root) if "__pycache__" in dirs]


def copy_distribution(target):
    """Copy exactly the installed payload that `runtime/distribution.json` declares."""
    for relative in json.loads((ROOT / "runtime/distribution.json").read_text()):
        destination = target / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / relative, destination)
    return target / "bin/weforge-run"


class InspectWithoutRecordsTests(CheckoutCase):
    def test_reports_plainly_when_no_operational_records_exist(self):
        code, doc = run_cli("inspect", "--workspace", str(self.ws), "--body", "HELP", "--json")
        self.assertEqual(code, 0)
        self.assertEqual(doc["outcome"], "inspected")
        self.assertEqual(doc["operational_records"], "absent")
        self.assertIn("No operational records", doc["reason"])
        self.assertTrue(doc["next_action"])
        self.assertEqual(doc["next_command"], [PROGRAM, "start", "--request", "REQUEST.json"])
        self.assertIsNone(doc["run_id"])
        self.assertFalse((self.ws / ".git/weforge").exists())

    def test_invalid_input_is_machine_readable_exit_2(self):
        plain = self.tmp / "plain"
        plain.mkdir()
        cases = [
            ("inspect", "--workspace", str(self.ws), "--body", "HE LP", "--json"),
            ("inspect", "--workspace", str(plain), "--body", "HELP", "--json"),
            ("inspect", "--workspace", str(self.ws), "--body", "HELP", "--run", "x", "--json"),
            ("inspect", "--workspace", str(self.ws), "--body", "HELP"),
            ("inspect", "--body", "HELP", "--json"),
            (), ("frobnicate",), ("worker",),
        ]
        for argv in cases:
            with self.subTest(argv=argv):
                code, doc = run_cli(*argv)
                self.assertEqual(code, 2)
                self.assertEqual(doc["outcome"], "invalid-input")
                self.assertTrue(doc["reason"] and doc["next_action"])

    def test_commands_reject_invalid_input_before_creating_records(self):
        invocation = str(self.tmp / "invocation file.json")
        cases = [
            ("start", "--request", str(self.tmp / "request file.json")),
            ("resume", "--workspace", str(self.ws), "--body", "HELP", "--run", str(uuid.uuid4()),
             "--answers", "ANSWERS.json", "--execution", "EXECUTION.json"),
            ("stop", "--workspace", str(self.ws), "--body", "HELP", "--run", str(uuid.uuid4())),
            ("worker", "launch", "--invocation", invocation, "--request", "WORKER.json"),
            ("worker", "register", "--invocation", invocation, "--handle", "HANDLE.json"),
            ("worker", "settle", "--invocation", invocation, "--worker", "w1", "--evidence", "E"),
        ]
        for argv in cases:
            with self.subTest(argv=argv[:2]):
                code, doc = run_cli(*argv)
                self.assertEqual(code, 2)
                self.assertEqual(doc["outcome"], "invalid-input")
                self.assertTrue(doc["reason"] and doc["next_action"])
        self.assertFalse((self.ws / ".git/weforge").exists())


class InspectRecordsTests(StateCase):
    def returned(self, disposition="await-decision"):
        invocation = self.prepared()
        state.write_invocation(self.run, invocation)
        state.append_journal(self.run, {"type": "reservation", "invocation_id": invocation.invocation_id,
                                        "kind": "advance", "reserved_seconds": 900})
        questions = [QUESTION] if disposition == "await-decision" else []
        accepted = protocol.validate_result(encode(result_for(
            invocation, disposition=disposition, questions=questions)), invocation)
        seq = state.record_returned(self.run, invocation, accepted)
        state.append_journal(self.run, {"type": "charge", "invocation_id": invocation.invocation_id,
                                        "seconds": 40, "basis": "measured"})
        status = self.status("returned", disposition=disposition, checkpoint=accepted.checkpoint,
                             receipt=seq, stopping_reason=disposition)
        state.write_status(self.run, status)
        return accepted, status

    def status(self, execution, **changes):
        status = dict(state.read_status(self.run), execution_status=execution,
                      reason=f"Recorded {execution}", next_action=f"Act on {execution}")
        status.update(changes)
        return status

    def inspect(self, *extra):
        return run_cli("inspect", "--workspace", str(self.ws), "--body", "HELP", *extra, "--json")

    def test_reports_prepared_run(self):
        code, doc = self.inspect()
        self.assertEqual(code, 0)
        self.assertEqual(doc["operational_records"], "present")
        self.assertEqual((doc["run_id"], doc["execution_status"], doc["record"]),
                         (self.run.run_id, "prepared", RECORD))
        self.assertEqual(doc["operational_dir"], self.body.dir)
        self.assertEqual(doc["next_command"], [PROGRAM, "resume", "--workspace", str(self.ws),
                                               "--body", "HELP", "--run", self.run.run_id])
        self.assertEqual(doc["allowance"]["remaining_invocations"], 8)
        self.assertIsNone(doc["checkpoint"])

    def test_reports_checkpoint_questions_and_answer_command(self):
        accepted, status = self.returned()
        code, doc = self.inspect()
        self.assertEqual(code, 0)
        self.assertEqual(doc["checkpoint"], accepted.checkpoint)
        self.assertEqual((doc["execution_status"], doc["disposition"], doc["stopping_reason"]),
                         ("returned", "await-decision", "await-decision"))
        self.assertEqual((doc["reason"], doc["next_action"]), (status["reason"], status["next_action"]))
        self.assertEqual(doc["questions"], [QUESTION])
        self.assertEqual(doc["next_command"][-2:], ["--answers", "ANSWERS.json"])
        self.assertEqual(doc["allowance"]["used_seconds"], 40)
        self.assertEqual([(attempt["kind"], attempt["outcome"], attempt["disposition"])
                          for attempt in doc["attempts"]], [("advance", "returned", "await-decision")])

    def test_exact_next_command_for_every_stopping_status(self):
        resume = [PROGRAM, "resume", "--workspace", str(self.ws), "--body", "HELP",
                  "--run", self.run.run_id]
        for disposition, expected in (("continue", resume), ("blocked", resume),
                                      ("fulfilled", None),
                                      ("await-decision", [*resume, "--answers", "ANSWERS.json"])):
            with self.subTest(disposition=disposition):
                accepted, _ = self.returned(disposition)
                code, doc = self.inspect()
                self.assertEqual((code, doc["execution_status"], doc["disposition"]),
                                 (0, "returned", disposition))
                self.assertEqual(doc["next_command"], expected)
        cases = [
            (self.status("stopped", stopping_reason="stop requested"), resume),
            (self.status("exhausted", stopping_reason="count exhausted"),
             [PROGRAM, "start", "--request", str(Path(self.run.dir) / "request.json")]),
            (self.status("failed", stopping_reason="no associated result"), resume),
            (self.status("ownership-blocked", stopping_reason="unresolved handle"), None),
        ]
        for status, expected in cases:
            with self.subTest(status=status["execution_status"], disposition=status["disposition"]):
                state.write_status(self.run, status)
                code, doc = self.inspect()
                self.assertEqual(code, 0)
                self.assertEqual(doc["execution_status"], status["execution_status"])
                self.assertEqual(doc["stopping_reason"], status["stopping_reason"])
                self.assertEqual(doc["next_command"], expected)
                self.assertEqual(doc["checkpoint"], accepted.checkpoint)

    def test_a_running_status_older_than_the_last_receipt_is_reported_as_stale(self):
        accepted, _ = self.returned("await-decision")
        # A live supervisor records `running` again as soon as it commits a receipt, so a
        # status still naming the receipt before it is one its supervisor never recorded.
        state.write_status(self.run, self.status("running", receipt=None, disposition=None,
                                                 checkpoint=None))
        code, doc = self.inspect()
        self.assertEqual(code, 0)
        self.assertTrue(doc["status_stale"])
        self.assertEqual((doc["recorded_execution_status"], doc["execution_status"]),
                         ("running", "returned"))
        self.assertEqual((doc["disposition"], doc["checkpoint"]),
                         ("await-decision", accepted.checkpoint))
        self.assertEqual(doc["questions"], [QUESTION])
        self.assertEqual(doc["next_command"][-2:], ["--answers", "ANSWERS.json"])
        self.assertIn("no invocation of this run is running", doc["reason"])

    def test_a_running_status_naming_the_last_receipt_is_live_not_stale(self):
        self.returned("continue")
        state.write_status(self.run, self.status("running"))
        code, doc = self.inspect()
        self.assertEqual(code, 0)
        self.assertFalse(doc["status_stale"], doc)
        self.assertEqual((doc["execution_status"], doc["recorded_execution_status"]),
                         ("running", None))
        self.assertIsNone(doc["next_command"])

    def test_selects_named_run_and_lists_all(self):
        second = state.create_run(self.body, self.req)
        code, doc = self.inspect()
        self.assertEqual((code, doc["run_id"]), (0, second.run_id))
        self.assertEqual(sorted(doc["runs"]), sorted([self.run.run_id, second.run_id]))
        code, doc = self.inspect("--run", self.run.run_id)
        self.assertEqual((code, doc["run_id"]), (0, self.run.run_id))

    def test_unknown_run_is_invalid_input(self):
        code, doc = self.inspect("--run", str(uuid.uuid4()))
        self.assertEqual((code, doc["outcome"]), (2, "invalid-input"))

    def test_unreadable_committed_record_exits_5(self):
        (Path(self.run.dir) / "status.json").write_text('{"schema_version": 1')
        code, doc = self.inspect()
        self.assertEqual((code, doc["outcome"]), (5, "unreadable-state"))
        self.assertIn("status", doc["reason"])
        self.assertTrue(doc["next_action"])

    def test_reports_retained_temporaries(self):
        (Path(self.run.dir) / ".tmp.status.json.abc").write_text("{")
        code, doc = self.inspect()
        self.assertEqual(code, 0)
        self.assertEqual(doc["execution_status"], "prepared")
        self.assertEqual(len(doc["temporaries"]), 1)


class ReaderTotalityTests(StateCase):
    """Readers and inspect stay inside the error contract for damaged operational state."""

    def replace_with_file(self, path):
        shutil.rmtree(path)
        Path(path).write_text("not a directory\n")

    def lock_out(self, path):
        if os.geteuid() == 0:
            self.skipTest("root bypasses directory permissions")
        os.chmod(path, 0)
        self.addCleanup(os.chmod, path, 0o700)

    def inspect(self):
        return run_cli("inspect", "--workspace", str(self.ws), "--body", "HELP", "--json")

    def assertUnreadable(self):
        code, doc = self.inspect()
        self.assertEqual((code, doc["outcome"]), (5, "unreadable-state"))
        self.assertTrue(doc["reason"] and doc["next_action"])

    def test_list_runs_on_file_or_unreadable_body_directory(self):
        self.lock_out(self.body.dir)
        with self.assertRaises(state.CorruptRecord):
            state.list_runs(self.body)
        self.assertUnreadable()
        os.chmod(self.body.dir, 0o700)
        self.replace_with_file(self.body.dir)
        with self.assertRaises(state.CorruptRecord):
            state.list_runs(self.body)
        self.assertUnreadable()

    def test_read_journal_on_file_or_unreadable_journal(self):
        journal = Path(self.run.dir, "journal")
        self.lock_out(journal)
        with self.assertRaises(state.CorruptRecord):
            state.read_journal(self.run)
        self.assertUnreadable()
        os.chmod(journal, 0o700)
        self.replace_with_file(journal)
        with self.assertRaises(state.CorruptRecord):
            state.read_journal(self.run)
        self.assertUnreadable()

    def test_list_runs_names_the_path_each_failed_observation_probed(self):
        request = os.path.join(self.run.dir, "request.json")

        class Unobservable:
            name, path = self.run.run_id, self.run.dir

            def is_dir(self, follow_symlinks=True):
                raise PermissionError(13, "injected directory observation")

        with mock.patch("runtime.state._scan", return_value=[Unobservable()]):
            with self.assertRaises(state.CorruptRecord) as caught:
                state.list_runs(self.body)
        self.assertIn(f"{self.run.dir} is unreadable", str(caught.exception))
        self.assertNotIn("request.json", str(caught.exception))
        with mock.patch("runtime.state.os.lstat",
                        side_effect=PermissionError(13, "injected request observation")):
            with self.assertRaises(state.CorruptRecord) as caught:
                state.list_runs(self.body)
        self.assertIn(f"{request} is unreadable", str(caught.exception))

    def test_list_temporaries_on_unreadable_operational_directory(self):
        self.lock_out(state.weforge_dir(self.body))
        with self.assertRaises(state.CorruptRecord):
            state.list_temporaries(self.body)
        os.chmod(state.weforge_dir(self.body), 0o700)
        # Through the CLI: only the temporaries scan reads the invocations directory.
        invocations = Path(self.run.dir, "invocations")
        self.lock_out(invocations)
        before = fingerprint(self.ws)
        code, doc = self.inspect()
        self.assertEqual((code, doc["outcome"]), (5, "unreadable-state"), doc)
        self.assertIn(str(invocations), doc["reason"])
        self.assertTrue(doc["next_action"])
        self.assertEqual(fingerprint(self.ws), before)

    def test_out_of_range_journal_number_is_unreadable_state(self):
        Path(self.run.dir, "journal/00000001.json").write_text(
            '{"type": "reservation", "invocation_id": "%s", "kind": "advance", '
            '"reserved_seconds": 1%s, "seq": 1}' % (uuid.uuid4(), "0" * 400))
        with self.assertRaises(state.CorruptRecord):
            state.read_journal(self.run)
        self.assertUnreadable()

    def test_unexpected_os_error_is_exit_5(self):
        with mock.patch("runtime.state.read_status", side_effect=PermissionError("injected")):
            self.assertUnreadable()


class ReadOnlyInspectionTests(StateCase):
    def setUp(self):
        super().setUp()
        self.entry = copy_distribution(self.tmp / "dist copy")
        self.decoy = self.tmp / "decoy cwd"
        (self.decoy / "runtime").mkdir(parents=True)
        (self.decoy / "runtime/__init__.py").write_text("raise SystemExit(99)\n")
        (self.decoy / "runtime/cli.py").write_text("raise SystemExit(98)\n")
        (self.decoy / "harnesses/codex").mkdir(parents=True)
        (self.decoy / "harnesses/codex/lifecycle.py").write_text("raise SystemExit(97)\n")

    def launch(self, entry, workspace):
        env = dict(GIT_ENV, PYTHONPATH=str(self.decoy))
        env.pop("PYTHONDONTWRITEBYTECODE", None)
        return subprocess.run([str(entry), "inspect", "--workspace", str(workspace), "--body", "HELP",
                               "--json"], cwd=self.decoy, env=env, capture_output=True, text=True,
                              timeout=60)

    def assertReadOnly(self, workspace, entry=None):
        roots = [workspace, self.entry.parents[1]]
        before = [fingerprint(root) for root in roots]
        completed = self.launch(entry or self.entry, workspace)
        after = [fingerprint(root) for root in roots]
        self.assertEqual(completed.returncode, 0, completed.stderr + completed.stdout)
        self.assertEqual(before, after)
        for root in roots:
            self.assertEqual(pycache(root), [])
        return json.loads(completed.stdout)

    def test_inspect_with_records_changes_nothing(self):
        invocation = self.prepared()
        state.write_invocation(self.run, invocation)
        state.append_journal(self.run, {"type": "reservation", "invocation_id": invocation.invocation_id,
                                        "kind": "advance", "reserved_seconds": 900})
        (Path(self.run.dir) / ".tmp.status.json.left").write_text("{")
        doc = self.assertReadOnly(self.ws)
        self.assertEqual(doc["run_id"], self.run.run_id)
        self.assertEqual(doc["next_command"][0], str(self.entry))

    def test_inspect_without_records_changes_nothing(self):
        fresh = self.tmp / "fresh checkout"
        fresh.mkdir()
        git(fresh, "init", "-q")
        doc = self.assertReadOnly(fresh)
        self.assertEqual(doc["operational_records"], "absent")
        self.assertFalse((fresh / ".git/weforge").exists())

    def test_symlinked_entry_resolves_its_own_distribution(self):
        links = self.tmp / "link dir"
        links.mkdir()
        (links / "weforge-run").symlink_to(self.entry)
        doc = self.assertReadOnly(self.ws, links / "weforge-run")
        self.assertEqual(doc["next_command"][0], str(self.entry))

    def test_help_runs_from_the_declared_payload_alone(self):
        roots = [self.entry.parents[1]]
        before = [fingerprint(root) for root in roots]
        env = dict(GIT_ENV, PYTHONPATH=str(self.decoy))
        completed = subprocess.run([str(self.entry), "--help"], cwd=self.decoy, env=env,
                                   capture_output=True, text=True, timeout=60)
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("inspect", completed.stdout)
        self.assertEqual(before, [fingerprint(root) for root in roots])
        self.assertEqual(pycache(self.entry.parents[1]), [])

    def test_adapters_and_resolver_load_from_the_declared_payload(self):
        dist = self.entry.parents[1]
        probe = (
            "import sys\n"
            "sys.dont_write_bytecode = True\n"
            "sys.path.insert(0, sys.argv[1])\n"
            "from runtime import cli\n"
            "from harnesses.claude import lifecycle as claude\n"
            "from harnesses.codex import lifecycle as codex\n"
            "for module in (cli, claude, codex):\n"
            "    assert module.__file__.startswith(sys.argv[1] + '/'), module.__file__\n"
            "assert str(codex.RESOLVER).startswith(sys.argv[1] + '/'), codex.RESOLVER\n"
            "try:\n"
            "    codex.resolve_installed_skill('unqualified', 'skill')\n"
            "except ValueError as exc:\n"
            "    assert 'NAME@MARKETPLACE' in str(exc), exc\n"
            "else:\n"
            "    raise AssertionError('resolver accepted an unqualified plugin')\n"
        )
        env = dict(GIT_ENV, PYTHONPATH=str(self.decoy))
        completed = subprocess.run([sys.executable, "-c", probe, str(dist)], cwd=self.decoy,
                                   env=env, capture_output=True, text=True, timeout=60)
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertEqual(pycache(dist), [])

    def test_entry_is_executable_and_disables_bytecode_before_imports(self):
        source = (ROOT / "bin/weforge-run").read_text()
        self.assertTrue(os.access(ROOT / "bin/weforge-run", os.X_OK))
        self.assertTrue(source.startswith("#!/usr/bin/env python3\n"))
        self.assertLess(source.index("sys.dont_write_bytecode = True"), source.index("import runtime"))


class BoundaryTests(unittest.TestCase):
    def test_runtime_has_no_method_or_markdown_dependency(self):
        for path in (ROOT / "runtime").glob("*.py"):
            text = path.read_text()
            with self.subTest(path=path.name):
                self.assertNotIn("methodologies", text)
                self.assertNotIn("superpowers", text.lower())
                self.assertNotRegex(text, r"(?m)^\s*(import|from)\s+(markdown|mistune|commonmark)")


if __name__ == "__main__":
    unittest.main()
