"""Record contracts added by Task 1b: the control socket in prepared invocations,
retry-safe receipts, pending answers and execution overrides.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import json
from pathlib import Path
import sys
import unittest
import uuid

sys.dont_write_bytecode = True
from test_runtime import (QUESTION, RECORD_BYTES, CheckoutCase, StateCase,  # noqa: E402
                          encode, result_for)
from runtime import protocol, state  # noqa: E402

CLAUDE = {"backend": "claude", "model": "claude-opus-4-7", "effort": "high",
          "permissions": {"permission-mode": "acceptEdits", "allowed-tools": ["Read", "Edit"]}}


class InvocationSocketTests(CheckoutCase):
    def test_control_socket_is_derived_inside_the_run_directory(self):
        invocation = self.prepare()
        doc = invocation.data()
        self.assertEqual(doc["control_socket"], str(Path(doc["run_dir"]) / protocol.CONTROL_SOCKET))
        self.assertEqual(invocation.control_socket, doc["control_socket"])
        self.assertEqual(protocol.parse_invocation(invocation.document), invocation)
        tampered = dict(doc, control_socket=str(self.tmp / "elsewhere.sock"))
        with self.assertRaisesRegex(protocol.ProtocolError, "control_socket"):
            protocol.parse_invocation(encode(tampered))
        missing = {key: value for key, value in doc.items() if key != "control_socket"}
        with self.assertRaisesRegex(protocol.ProtocolError, "control_socket"):
            protocol.parse_invocation(encode(missing))


class ExecutionOverrideTests(StateCase):
    def test_validate_execution_accepts_only_execution_settings(self):
        self.assertEqual(protocol.validate_execution(CLAUDE)["backend"], "claude")
        bad = [dict(CLAUDE, limits={"max_invocations": 99}),
               dict(CLAUDE, authority={"request": "x", "endpoint": "y"}),
               dict(CLAUDE, backend="gemini"), dict(CLAUDE, permissions={}),
               dict(CLAUDE, model="--dangerously-skip-permissions"), [CLAUDE]]
        for doc in bad:
            with self.subTest(doc=doc), self.assertRaises(protocol.ProtocolError):
                protocol.validate_execution(doc)

    def test_override_changes_execution_but_never_authority_or_limits(self):
        original = self.req.data()
        self.assertEqual(state.effective_request(self.run).data(), original)
        self.assertIsNone(state.read_execution(self.run))
        state.write_execution(self.run, CLAUDE)
        effective = state.effective_request(self.run)
        self.assertEqual(effective.data()["execution"], protocol.validate_execution(CLAUDE))
        for key in ("workspace", "body", "record", "entry", "assignment", "context", "authority",
                    "limits"):
            self.assertEqual(effective.data()[key], original[key], key)
        self.assertEqual((effective.workspace, effective.git_dir, effective.body, effective.record),
                         (self.req.workspace, self.req.git_dir, self.req.body, self.req.record))
        self.assertEqual(state.read_request(self.run)["execution"], original["execution"])
        self.assertEqual(state.read_execution(self.run), protocol.validate_execution(CLAUDE))

    def test_malformed_override_is_corrupt(self):
        Path(self.run.dir, "execution.json").write_text('{"schema_version": 1, "execution": 3}')
        with self.assertRaises(state.CorruptRecord):
            state.effective_request(self.run)


class PendingAnswersTests(StateCase):
    ANSWERS = [{"id": "Q1", "answer": "local", "source": "operator"}]

    def test_answers_persist_until_a_valid_result_acknowledges_them(self):
        self.assertEqual(state.read_pending_answers(self.run), [])
        state.write_pending_answers(self.run, self.ANSWERS)
        self.assertEqual(state.read_pending_answers(self.run), self.ANSWERS)
        self.assertEqual(state.read_pending_answers(self.run), self.ANSWERS)
        state.clear_pending_answers(self.run, str(uuid.uuid4()))
        self.assertEqual(state.read_pending_answers(self.run), [])

    def test_malformed_pending_answers_are_corrupt(self):
        Path(self.run.dir, "answers.json").write_text(json.dumps(
            {"schema_version": 1, "answers": [{"id": "Q1"}], "acknowledged_by": None}))
        with self.assertRaises(state.CorruptRecord):
            state.read_pending_answers(self.run)


class ReceiptTests(StateCase):
    def reserve(self, run=None):
        run = run or self.run
        allowance = state.compute_allowance(self.req.data()["limits"], state.read_journal(run))
        invocation = protocol.prepare_invocation(self.req, run_id=run.run_id,
                                                 operational_dir=self.body.dir, kind="advance",
                                                 allowance=allowance)
        state.write_invocation(run, invocation)
        state.append_journal(run, {"type": "reservation", "invocation_id": invocation.invocation_id,
                                   "kind": "advance", "reserved_seconds": 900})
        return invocation

    def receipts(self):
        return [entry for entry in state.read_journal(self.run) if entry["type"] == "receipt"]

    def accept(self, invocation, **changes):
        return protocol.validate_result(encode(result_for(invocation, **changes)), invocation)

    def test_record_returned_is_retry_safe(self):
        invocation = self.reserve()
        accepted = self.accept(invocation, disposition="await-decision", questions=[QUESTION])
        first = state.record_returned(self.run, invocation, accepted)
        self.assertEqual(state.record_returned(self.run, invocation, accepted), first)
        self.assertEqual(len(self.receipts()), 1)
        self.assertEqual(state.receipt_for(state.read_journal(self.run), invocation.invocation_id)["seq"],
                         first)
        self.assertIsNone(state.receipt_for(state.read_journal(self.run), str(uuid.uuid4())))

    def test_retry_after_a_committed_snapshot_completes_the_receipt(self):
        invocation = self.reserve()
        accepted = self.accept(invocation)
        state.write_immutable(Path(invocation.invocation_dir, state.SNAPSHOT_FILE), RECORD_BYTES)
        seq = state.record_returned(self.run, invocation, accepted)
        self.assertEqual([entry["seq"] for entry in self.receipts()], [seq])

    def test_conflicting_snapshot_is_rejected_without_a_receipt(self):
        invocation = self.reserve()
        accepted = self.accept(invocation)
        state.write_immutable(Path(invocation.invocation_dir, state.SNAPSHOT_FILE), b"other bytes")
        with self.assertRaisesRegex(state.StateError, "snapshot"):
            state.record_returned(self.run, invocation, accepted)
        self.assertEqual(self.receipts(), [])

    def test_identity_checks(self):
        invocation, other = self.reserve(), self.reserve()
        with self.assertRaisesRegex(state.StateError, "invocation"):
            state.record_returned(self.run, invocation, self.accept(other))
        other_run = state.create_run(self.body, self.req)
        foreign = self.reserve(other_run)
        with self.assertRaisesRegex(state.StateError, "run"):
            state.record_returned(self.run, foreign, self.accept(foreign))
        with self.assertRaisesRegex(state.StateError, "run"):
            state.record_failed(self.run, foreign, "No result", "Reconcile once")
        self.assertEqual(self.receipts(), [])

    def test_at_most_one_receipt_per_invocation(self):
        failed = self.reserve()
        seq = state.record_failed(self.run, failed, "Exit 0 without a result", "Reconcile once")
        self.assertEqual(state.record_failed(self.run, failed, "Exit 0 without a result",
                                             "Reconcile once"), seq)
        with self.assertRaises(state.StateError):
            state.record_failed(self.run, failed, "Another reason", "Reconcile once")
        with self.assertRaises(state.StateError):
            state.record_returned(self.run, failed, self.accept(failed))
        returned = self.reserve()
        state.record_returned(self.run, returned, self.accept(returned))
        with self.assertRaises(state.StateError):
            state.record_failed(self.run, returned, "No result", "Reconcile once")
        with self.assertRaises(state.StateError):
            state.record_returned(self.run, returned, self.accept(returned, disposition="blocked"))
        self.assertEqual(len(self.receipts()), 2)


if __name__ == "__main__":
    unittest.main()
