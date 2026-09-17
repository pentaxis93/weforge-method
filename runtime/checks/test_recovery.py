"""Protocol-2 recovery selection and legacy journal derivation regressions."""
import unittest
import uuid

from test_supervisor import RunnerCase, launched, submit
from runtime import recovery, state


def reservation(invocation_id, *, run_id="run", kind="advance"):
    return {"type": "reservation", "seq": 1, "run_id": run_id,
            "invocation_id": invocation_id, "kind": kind}


def receipt(invocation_id, *, outcome="failed", disposition=None):
    return {"type": "receipt", "seq": 2, "invocation_id": invocation_id,
            "outcome": outcome, "disposition": disposition, "result": None,
            "checkpoint": None, "reason": "fixture", "next_action": "inspect", "snapshot": None}


class LegacyJournalDerivationTests(unittest.TestCase):
    """Historical v1 journal inspection remains read-only and meaningful."""

    def test_unreceipted_attempt_is_reported_as_unresolved(self):
        invocation_id = str(uuid.uuid4())
        pending = recovery.unresolved_attempt("run", [reservation(invocation_id)])
        self.assertEqual((pending.run_id, pending.invocation_id, pending.kind),
                         ("run", invocation_id, "advance"))
        self.assertIsNone(pending.receipt)

    def test_a_settled_success_has_no_unresolved_attempt(self):
        invocation_id = str(uuid.uuid4())
        self.assertIsNone(recovery.unresolved_attempt(
            "run", [reservation(invocation_id), receipt(invocation_id, outcome="returned", disposition="continue")]))


class SelectedRecoveryStageTests(RunnerCase):
    def test_failed_stage_returns_then_a_caller_selected_recovery_stage_runs_once(self):
        code, failed = self.start([[launched(self.log(), "failed"), {"do": "exit", "code": 1}]])
        self.assertEqual((code, failed["launches"]), (5, 1))
        self.assertEqual(len(self.lines()), 1)
        code, repaired = self.resume([[launched(self.log(), "recovery"), submit("fulfilled")]])
        self.assertEqual((code, repaired["disposition"], repaired["launches"]), (0, "fulfilled", 1))
        self.assertEqual([line["tag"] for line in self.lines()], ["failed", "recovery"])
        self.assertEqual(len(self.entries("reservation")), 2)

    def test_no_runner_generated_reconcile_reservation_or_work_budget(self):
        code, failed = self.start([[{"do": "exit", "code": 1}]])
        self.assertEqual(code, 5, failed)
        entries = self.entries("reservation")
        self.assertEqual([entry["kind"] for entry in entries], ["advance"])
        self.assertNotIn("reconciles", entries[0])
        self.assertFalse(any(entry["type"] == "charge" for entry in state.read_journal(self.run_of())))


if __name__ == "__main__":
    unittest.main()
