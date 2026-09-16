"""The single persisted reconciliation of an unsuccessful attempt (Task 1c).

Real gated fixture coordinators under a detached supervisor. The observable
effect is an append-only file the fixture writes when it follows any assignment
but the runner's reconciliation template, so a blind retry of the original
assignment shows up as a second effect.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import json
from pathlib import Path
import sys
import unittest
from unittest import mock
import uuid

sys.dont_write_bytecode = True
from test_runtime import StateCase, run_cli  # noqa: E402
from test_supervisor import PROGRAM, RunnerCase, launched, submit  # noqa: E402
from runtime import ownership, protocol, recovery, state  # noqa: E402


# Pure derivation over journal entries ---------------------------------------

class Journal:
    """Builds journal entry lists the way the supervisor commits them."""

    def __init__(self):
        self.entries = []

    def add(self, entry):
        self.entries.append(dict(entry, seq=len(self.entries) + 1))
        return self

    def attempt(self, kind="advance", outcome="failed", reconciles=None):
        invocation = str(uuid.uuid4())
        reservation = {"type": "reservation", "invocation_id": invocation, "kind": kind,
                       "reserved_seconds": 900}
        if reconciles is not None:
            reservation["reconciles"] = reconciles
        self.add(reservation)
        if outcome is not None:
            self.add({"type": "receipt", "invocation_id": invocation, "kind": kind,
                      "outcome": outcome})
        return invocation

    def reconcile(self, outcome, target, run_id="r"):
        return self.attempt("reconcile", outcome, {"run_id": run_id, "invocation_id": target})


class UnresolvedDerivationTests(unittest.TestCase):
    RUN = str(uuid.uuid4())

    def unresolved(self, journal):
        return recovery.unresolved_attempt(self.RUN, journal.entries)

    def test_usable_last_attempt_leaves_nothing_unresolved(self):
        journal = Journal()
        self.assertIsNone(self.unresolved(journal))
        journal.attempt(outcome="returned")
        self.assertIsNone(self.unresolved(journal))

    def test_a_failed_advance_may_be_reconciled_once(self):
        journal = Journal()
        failed = journal.attempt()
        pending = self.unresolved(journal)
        self.assertEqual((pending.run_id, pending.invocation_id, pending.kind),
                         (self.RUN, failed, "advance"))
        self.assertEqual(pending.receipt, 2)
        self.assertFalse(pending.spent or pending.carried)

    def test_an_unreceipted_attempt_is_unresolved_without_a_receipt(self):
        journal = Journal()
        orphan = journal.attempt(outcome=None)
        pending = self.unresolved(journal)
        self.assertEqual((pending.invocation_id, pending.receipt), (orphan, None))

    def test_a_reconciliation_without_a_usable_result_is_spent(self):
        journal = Journal()
        failed = journal.attempt()
        reconcile = journal.reconcile("failed", failed)
        pending = self.unresolved(journal)
        self.assertEqual((pending.invocation_id, pending.kind, pending.spent),
                         (reconcile, "reconcile", True))
        journal = Journal()
        journal.reconcile(None, journal.attempt())
        self.assertTrue(self.unresolved(journal).spent)

    def test_only_an_independently_successful_advance_restores_the_reconciliation(self):
        journal = Journal()
        journal.reconcile("returned", journal.attempt())
        again = journal.attempt()
        pending = self.unresolved(journal)
        self.assertEqual((pending.invocation_id, pending.spent), (again, True))
        journal = Journal()
        journal.reconcile("returned", journal.attempt())
        journal.attempt(outcome="returned")
        later = journal.attempt()
        pending = self.unresolved(journal)
        self.assertEqual((pending.invocation_id, pending.spent), (later, False))

    def test_a_carried_attempt_is_reconciled_once_in_the_new_run(self):
        prior_run, target = str(uuid.uuid4()), str(uuid.uuid4())
        carry = {"type": "carry", "run_id": prior_run, "invocation_id": target,
                 "kind": "reconcile", "receipt": 7}
        journal = Journal().add(carry)
        pending = self.unresolved(journal)
        self.assertEqual((pending.run_id, pending.invocation_id, pending.kind, pending.receipt),
                         (prior_run, target, "reconcile", 7))
        self.assertTrue(pending.carried)
        self.assertFalse(pending.spent)
        journal.reconcile("failed", target, prior_run)
        self.assertTrue(self.unresolved(journal).spent)
        journal = Journal().add(carry)
        journal.reconcile("returned", target, prior_run)
        self.assertIsNone(self.unresolved(journal))
        self.assertEqual(recovery.carry_entry(pending), {k: v for k, v in carry.items()})


class TemplateTests(unittest.TestCase):
    ORIGINAL = {"work": "Publish HELP-1", "return_condition": "Published", "unit": "HELP-1",
                "exclusions": ["No force push"]}

    def test_template_is_fixed_and_carries_original_exclusions_and_unit(self):
        assignment = recovery.reconcile_assignment(self.ORIGINAL)
        self.assertEqual(assignment["work"], recovery.RECONCILE_WORK)
        self.assertEqual(assignment["return_condition"], recovery.RECONCILE_RETURN)
        self.assertEqual(assignment["unit"], "HELP-1")
        self.assertEqual(assignment["exclusions"],
                         ["No force push", *recovery.RECONCILE_EXCLUSIONS])
        self.assertNotIn("Publish HELP-1", json.dumps(assignment))
        without_unit = {key: value for key, value in self.ORIGINAL.items() if key != "unit"}
        self.assertNotIn("unit", recovery.reconcile_assignment(without_unit))
        text = " ".join([recovery.RECONCILE_WORK, recovery.RECONCILE_RETURN,
                         *recovery.RECONCILE_EXCLUSIONS])
        for phrase in ("previous", "logs", "checkpoint", "effect", "blocked", "retry",
                       "publication", "receipt or readback", "endpoint"):
            self.assertIn(phrase, text)
        self.assertNotIn("superpowers", text.lower())


class JournalEntryTests(StateCase):
    def reservation(self, **changes):
        return dict({"type": "reservation", "invocation_id": str(uuid.uuid4()), "kind": "advance",
                     "reserved_seconds": 900}, **changes)

    def test_reconcile_reservations_name_the_attempt_they_reconcile(self):
        target = {"run_id": self.run.run_id, "invocation_id": str(uuid.uuid4())}
        state.append_journal(self.run, self.reservation(kind="reconcile", reconciles=target))
        for bad in (self.reservation(kind="reconcile"),
                    self.reservation(reconciles=target),
                    self.reservation(kind="reconcile", reconciles={"run_id": self.run.run_id}),
                    self.reservation(kind="reconcile", reconciles=dict(target, extra=1)),
                    self.reservation(kind="reconcile",
                                     reconciles=dict(target, invocation_id="x"))):
            with self.subTest(entry=bad), self.assertRaises(protocol.ProtocolError):
                state.append_journal(self.run, bad)

    def test_carry_entries_are_validated_and_do_not_consume_allowance(self):
        carry = {"type": "carry", "run_id": str(uuid.uuid4()), "invocation_id": str(uuid.uuid4()),
                 "kind": "advance", "receipt": 3}
        for bad in (dict(carry, kind="retry"), dict(carry, receipt=0), dict(carry, receipt=None),
                    dict(carry, run_id="x"), dict(carry, extra=1)):
            with self.subTest(entry=bad), self.assertRaises(protocol.ProtocolError):
                state.append_journal(self.run, bad)
        state.append_journal(self.run, carry)
        allowance = state.compute_allowance(self.req.data()["limits"], state.read_journal(self.run))
        self.assertEqual((allowance.used_invocations, allowance.used_seconds), (0, 0))

    def test_a_carried_run_records_its_facts_before_it_becomes_current(self):
        invocation = str(uuid.uuid4())
        state.append_journal(self.run, self.reservation(invocation_id=invocation))
        state.append_journal(self.run, {
            "type": "receipt", "invocation_id": invocation, "kind": "advance", "outcome": "failed",
            "disposition": None, "checkpoint": None, "snapshot": None, "result": None,
            "reason": "no usable result", "next_action": "reconcile it"})
        pending = recovery.unresolved_attempt(self.run.run_id, state.read_journal(self.run))
        carry = recovery.carry_entry(pending)
        # A failed carry append and an interruption while staging publish nothing: discovery
        # offers no incomplete run, the old unresolved attempt stays current and carryable, and
        # the staged material is retained as a diagnostic temporary.
        for failing, error in (("runtime.state.append_journal", OSError("injected")),
                               ("runtime.state.write_status", KeyboardInterrupt())):
            with self.subTest(failing=failing):
                temporaries = set(state.list_temporaries(self.body))
                with mock.patch(failing, side_effect=error):
                    with self.assertRaises(type(error)):
                        state.create_run(self.body, self.req, carried=carry)
                self.assertEqual(state.list_runs(self.body), [self.run.run_id])
                self.assertEqual(state.current_run_id(self.body), self.run.run_id)
                self.assertEqual(recovery.unresolved_attempt(
                    self.run.run_id, state.read_journal(self.run)), pending)
                [staged] = set(state.list_temporaries(self.body)) - temporaries
                self.assertTrue(Path(self.body.git_dir, staged).is_dir(), staged)
                code, report = run_cli("inspect", "--workspace", str(self.ws), "--body", "HELP",
                                       "--json")
                self.assertEqual(code, 0, report)
                self.assertEqual((report["runs"], report["run_id"]),
                                 ([self.run.run_id], self.run.run_id))
                self.assertEqual(report["unresolved_attempt"]["invocation_id"], invocation)
                self.assertIn(staged, report["temporaries"])
        with mock.patch("runtime.state.set_current_run", side_effect=OSError("injected")):
            with self.assertRaises(OSError):
                state.create_run(self.body, self.req, carried=carry)
        self.assertEqual(state.current_run_id(self.body), self.run.run_id)
        run = state.create_run(self.body, self.req, carried=carry)
        self.assertEqual(state.current_run_id(self.body), run.run_id)
        [entry] = state.read_journal(run)
        self.assertEqual(entry, dict(carry, seq=1))


# Real processes ---------------------------------------------------------------

class ReconciliationCase(RunnerCase):
    def effect(self):
        return {"do": "effect", "path": str(self.logs / "effects.jsonl"),
                "log": self.log("reconcile")}

    def fails(self, effect=True):
        """An advance that performs its effect, then exits 0 without returning a result."""
        return [launched(self.log()), *([self.effect()] if effect else []), {"do": "exit", "code": 0}]

    def reconciles(self, disposition="fulfilled"):
        return [launched(self.log()), self.effect(), submit(disposition)]

    def invocation(self, invocation_id, body="HELP", run=None):
        run = run or self.run_of(body)
        return json.loads(Path(run.dir, "invocations", invocation_id, "invocation.json").read_text())

    def kinds(self, body="HELP"):
        return [entry["kind"] for entry in self.entries("reservation", body)]

    def assert_one_effect(self):
        effects = self.lines("effects")
        self.assertEqual(len(effects), 1, effects)
        return effects[0]


class ReconciliationTests(ReconciliationCase):
    def test_reconciliation_reads_the_observed_effect_and_never_repeats_it(self):
        code, doc = self.start([self.fails(), self.reconciles("fulfilled")])
        self.assertEqual(code, 0, doc)
        self.assertEqual((doc["execution_status"], doc["disposition"]), ("returned", "fulfilled"))
        self.assertEqual(doc["launches"], 2)
        effect = self.assert_one_effect()
        first, second = self.lines()
        self.assertEqual(effect["invocation_id"], first["invocation_id"])
        self.assertEqual((first["kind"], second["kind"]), ("advance", "reconcile"))
        [reconciled] = self.lines("reconcile")
        self.assertEqual(reconciled["effects"], [effect])
        self.assertEqual(reconciled["prior_invocation_id"], first["invocation_id"])
        reservations = self.entries("reservation")
        self.assertEqual(self.kinds(), ["advance", "reconcile"])
        self.assertEqual(reservations[1]["reconciles"],
                         {"run_id": self.run_id(), "invocation_id": first["invocation_id"]})
        failed, returned = self.entries("receipt")
        self.assertEqual((failed["outcome"], returned["outcome"]), ("failed", "returned"))
        request = state.read_request(self.run_of())
        invocation = self.invocation(second["invocation_id"])
        self.assertEqual(invocation["assignment"],
                         recovery.reconcile_assignment(request["assignment"]))
        self.assertEqual(invocation["assignment"]["exclusions"][:1],
                         request["assignment"]["exclusions"])
        for key in ("authority", "entry", "context", "execution", "limits"):
            self.assertEqual(invocation[key], request[key], key)
        self.assertEqual(invocation["prior"]["receipt"],
                         str(state.journal_path(self.run_of(), failed["seq"])))
        self.assertEqual(invocation["prior"]["invocation"],
                         str(self.invocation_dir(first["invocation_id"])))
        self.assertIsNone(invocation["prior"]["checkpoint"])
        self.assertEqual(ownership.unresolved(self.body()), [])
        code, report = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0, report)
        self.assertEqual([attempt["reconciles"] for attempt in report["attempts"]],
                         [None, reservations[1]["reconciles"]])
        self.assertIsNone(report["unresolved_attempt"])

    def test_a_reconciliation_that_returns_continue_allows_another_advance(self):
        plans = [self.fails(), self.reconciles("continue"), [launched(self.log()), submit("fulfilled")]]
        code, doc = self.start(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        self.assertEqual(self.kinds(), ["advance", "reconcile", "advance"])
        self.assert_one_effect()
        third = self.lines()[2]
        receipts = self.entries("receipt")
        self.assertEqual(third["prior_receipt"], str(state.journal_path(self.run_of(), receipts[1]["seq"])))
        self.assertEqual(third["assignment"], state.read_request(self.run_of())["assignment"])

    def test_a_failed_reconciliation_stops_unresolved_without_a_third_launch(self):
        plans = [self.fails(), [launched(self.log()), self.effect(), {"do": "exit", "code": 0}],
                 self.reconciles()]
        code, doc = self.start(plans)
        self.assertEqual(code, 5, doc)
        self.assertEqual(doc["execution_status"], "failed")
        self.assertEqual(doc["launches"], 2)
        start = [PROGRAM, "start", "--request", str(Path(self.run_of().dir, "request.json"))]
        self.assertEqual(doc["next_command"], start)
        self.assertRegex(doc["next_action"], "reconciliation is spent")
        self.assert_one_effect()
        self.assertEqual(self.kinds(), ["advance", "reconcile"])
        code, doc = self.resume(plans)
        self.assertEqual((code, doc["outcome"]), (5, "unresolved"), doc)
        self.assertEqual(doc["next_command"], start)
        self.assertEqual(len(self.lines()), 2)
        self.assertEqual(len(self.entries("reservation")), 2)
        code, report = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0, report)
        self.assertEqual(report["next_command"], start)
        unresolved = report["unresolved_attempt"]
        self.assertEqual((unresolved["kind"], unresolved["spent"]), ("reconcile", True))

    def test_no_second_reconciliation_without_an_independently_successful_advance(self):
        plans = [self.fails(), self.reconciles("continue"), self.fails(effect=False),
                 self.reconciles()]
        code, doc = self.start(plans)
        self.assertEqual(code, 5, doc)
        self.assertEqual(self.kinds(), ["advance", "reconcile", "advance"])
        self.assertRegex(doc["next_action"], "reconciliation is spent")
        self.assertEqual(self.resume(plans)[0], 5)
        self.assertEqual(len(self.lines()), 3)

    def test_an_independent_success_restores_a_later_single_reconciliation(self):
        plans = [self.fails(), self.reconciles("continue"), [launched(self.log()), submit()],
                 self.fails(effect=False), self.reconciles("fulfilled")]
        code, doc = self.start(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(self.kinds(), ["advance", "reconcile", "advance", "advance", "reconcile"])
        self.assertEqual(self.entries("reservation")[4]["reconciles"]["invocation_id"],
                         self.lines()[3]["invocation_id"])
        self.assert_one_effect()

    def test_a_stop_after_a_failure_outranks_its_reconciliation(self):
        def stop_reconcile(invocation):
            if invocation.kind == "reconcile":
                ownership.request_stop(state.Run(self.body(), invocation.run_id), "operator stop")
        plans = [self.fails(), self.reconciles()]
        code, doc = self.start(plans, hooks={"before_launch": stop_reconcile})
        self.assertEqual(code, 4, doc)
        self.assertEqual((doc["execution_status"], doc["launches"]), ("stopped", 1))
        self.assertEqual(self.kinds(), ["advance"])
        self.assertRegex(doc["next_action"], "reconciliation")
        self.assertEqual(doc["next_command"][:2], [PROGRAM, "resume"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(self.kinds(), ["advance", "reconcile"])
        self.assert_one_effect()

    def test_exhaustion_after_a_failure_outranks_reconciliation_and_a_new_start_reconciles(self):
        request = self.write_request("one.json", limits={"max_invocations": 1, "grace_seconds": 0.5})
        plans = [self.fails(), self.reconciles()]
        code, doc = self.start(plans, request=request)
        self.assertEqual(code, 4, doc)
        self.assertEqual(doc["execution_status"], "exhausted")
        self.assertEqual(self.kinds(), ["advance"])
        self.assertRegex(doc["next_action"], "reconcil")
        first = self.run_of()
        [failed] = self.entries("receipt")
        self.assertEqual(self.resume(plans)[0], 4)
        self.assertEqual(len(self.lines()), 1)
        code, doc = self.start([self.reconciles()], request=Path(first.dir, "request.json"))
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        second = self.run_of()
        self.assertNotEqual(second.run_id, first.run_id)
        journal = state.read_journal(second)
        self.assertEqual(journal[0], {"type": "carry", "run_id": first.run_id,
                                      "invocation_id": failed["invocation_id"], "kind": "advance",
                                      "receipt": failed["seq"], "seq": 1})
        self.assertEqual(self.kinds(), ["reconcile"])
        self.assertEqual(self.entries("reservation")[0]["reconciles"],
                         {"run_id": first.run_id, "invocation_id": failed["invocation_id"]})
        invocation = self.invocation(self.lines()[1]["invocation_id"])
        self.assertEqual(invocation["prior"]["receipt"], str(state.journal_path(first, failed["seq"])))
        self.assertEqual(invocation["prior"]["invocation"],
                         str(Path(first.dir, "invocations", failed["invocation_id"])))
        self.assert_one_effect()

    def test_a_carried_reconciliation_carries_both_runs_exclusions(self):
        def assignment(*exclusions):
            return {"work": "Publish HELP-1", "return_condition": "Published",
                    "exclusions": list(exclusions)}
        first = self.write_request("first.json", assignment=assignment("No force push"),
                                   limits={"max_invocations": 1, "grace_seconds": 0.5})
        code, doc = self.start([self.fails()], request=first)
        self.assertEqual((code, doc["execution_status"]), (4, "exhausted"), doc)
        second = self.write_request("second.json", assignment=assignment("No deletion"))
        code, doc = self.start([self.reconciles()], request=second)
        self.assertEqual(code, 0, doc)
        self.assertEqual(self.kinds(), ["reconcile"])
        invocation = self.invocation(self.lines()[1]["invocation_id"])
        self.assertEqual(invocation["assignment"]["exclusions"],
                         ["No deletion", "No force push", *recovery.RECONCILE_EXCLUSIONS])

    def test_a_new_start_after_a_failed_reconciliation_carries_the_facts_once(self):
        plans = [self.fails(), [launched(self.log()), {"do": "exit", "code": 0}]]
        self.assertEqual(self.start(plans)[0], 5)
        first = self.run_of()
        spent = self.entries("reservation")[1]["invocation_id"]
        code, doc = self.start([self.reconciles("fulfilled")])
        self.assertEqual(code, 0, doc)
        self.assertEqual(self.kinds(), ["reconcile"])
        self.assertEqual(self.entries("reservation")[0]["reconciles"],
                         {"run_id": first.run_id, "invocation_id": spent})
        [reconciled] = self.lines("reconcile")
        self.assertEqual((reconciled["prior_kind"], reconciled["prior_invocation_id"]),
                         ("reconcile", spent))
        self.assert_one_effect()


if __name__ == "__main__":
    unittest.main()
