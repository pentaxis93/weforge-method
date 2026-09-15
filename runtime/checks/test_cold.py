"""Cold restart after supervisor death at each consequential point, and journal and
write faults (Task 1c).

Each death is a real SIGKILL of the detached supervisor from a fault-injection
hook. Storage faults are injected into the supervisor's own writes (the patched
functions are inherited by its fork) or into direct state writes. The next
command's cold path must make no unsafe handoff, charge conservatively and take
the correct unresolved or reconcile decision; no fault may commit partial state
or lose answers.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import errno
import json
import os
from pathlib import Path
import signal
import sys
import time
import unittest
from unittest import mock

sys.dont_write_bytecode = True
from test_ownership import gone, start_time, wait_until  # noqa: E402
from test_recovery import ReconciliationCase  # noqa: E402
from test_runtime import QUESTION, StateCase  # noqa: E402
from test_supervisor import PROGRAM, die, launched, submit  # noqa: E402
from runtime import ownership, state  # noqa: E402

REAL_LINK, REAL_FSYNC, REAL_REPLACE, REAL_WRITE = os.link, os.fsync, os.replace, os.write


def fail_once(real, matches):
    """Wrap an os function to raise EIO the first time `matches(*args)` holds."""
    fired = []

    def wrapper(*args, **kwargs):
        if not fired and matches(*args):
            fired.append(args)
            raise OSError(errno.EIO, "injected storage failure")
        return real(*args, **kwargs)
    return wrapper


def linking(predicate):
    return fail_once(REAL_LINK, lambda src, dst, *_: predicate(Path(dst), Path(src).read_bytes()))


def fd_path(fd):
    try:
        return os.readlink(f"/proc/self/fd/{fd}")
    except OSError:
        return ""


class ColdCase(ReconciliationCase):
    def inspect(self):
        code, report = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0, report)
        return report

    def assert_lost(self, code, doc):
        self.assertEqual((code, doc["outcome"]), (5, "supervisor-lost"), doc)

    def reap_later(self, pid):
        """Kill a process the dead supervisor left, by identity, if a test fails early."""
        started = start_time(pid)

        def cleanup():
            try:
                if start_time(pid) == started:
                    os.kill(pid, signal.SIGKILL)
            except (OSError, IndexError, ValueError):
                pass
        self.addCleanup(cleanup)

    def used_seconds(self):
        run = self.run_of()
        return state.compute_allowance(state.read_request(run)["limits"],
                                       state.read_journal(run)).used_seconds

    def assert_reconciled(self, orphan, effects):
        """The orphan got a failed receipt, no charge, and exactly one reconciliation."""
        first = self.entries("receipt")[0]
        self.assertEqual((first["invocation_id"], first["outcome"]),
                         (orphan["invocation_id"], "failed"))
        self.assertEqual(self.kinds(), ["advance", "reconcile"])
        self.assertEqual(self.entries("reservation")[1]["reconciles"]["invocation_id"],
                         orphan["invocation_id"])
        [reconciled] = self.lines("reconcile")
        self.assertEqual(len(reconciled["effects"]), effects)
        self.assertEqual(len(self.lines("effects")), effects)
        self.assertEqual([entry for entry in self.entries("charge")
                          if entry["invocation_id"] == orphan["invocation_id"]], [])
        self.assertEqual(self.status()["disposition"], "fulfilled")


class ColdRestartTests(ColdCase):
    def test_death_after_reservation_before_spawn(self):
        plans = [self.fails(), self.reconciles()]
        code, doc = self.start(plans, hooks={"after_reserve": die})
        self.assert_lost(code, doc)
        [orphan] = self.entries("reservation")
        self.assertEqual(self.lines(), [])
        report = self.inspect()
        self.assertEqual((report["execution_status"], report["status_stale"]), ("running", False))
        [barrier] = report["barriers"]
        self.assertIn("never released", barrier["required"])
        self.assertEqual(self.used_seconds(), orphan["reserved_seconds"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual([line["kind"] for line in self.lines()], ["reconcile"])
        self.assertEqual(ownership.read_barrier(self.body(), orphan["invocation_id"])
                         ["settlement"]["basis"], "never-released")
        self.assert_reconciled(orphan, effects=0)

    def test_death_after_release_blocks_until_the_orphan_ends(self):
        gate = self.fifo()
        plans = [[launched(self.log()), self.effect(), {"do": "fifo", "path": str(gate)},
                  {"do": "exit", "code": 0}], self.reconciles()]
        code, doc = self.start(plans, hooks={"after_release": die})
        self.assert_lost(code, doc)
        self.wait_launches()
        [line] = self.lines()
        self.reap_later(line["pid"])
        wait_until(lambda: self.lines("effects"), what="the orphan's effect")
        report = self.inspect()
        self.assertEqual((report["execution_status"], report["status_stale"]), ("running", False))
        [barrier] = report["barriers"]
        self.assertIn("deadline", barrier["required"])
        code, doc = self.resume(plans)
        self.assertEqual((code, doc["outcome"]), (3, "ownership-blocked"), doc)
        self.assertFalse(gone(line["pid"]))
        self.assertEqual((len(self.entries("reservation")), self.entries("receipt")), (1, []))
        self.release(gate)
        wait_until(lambda: gone(line["pid"]), what="orphan exit")
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assert_reconciled(self.entries("reservation")[0], effects=1)

    def test_orphan_past_its_deadline_is_terminated_without_a_model(self):
        request = self.write_request("short.json",
                                     limits={"invocation_seconds": 2.5, "grace_seconds": 0.3})
        pidfile = self.tmp / "grandchild.pid"
        plans = [[launched(self.log()), self.effect(),
                  {"do": "grandchild", "pidfile": str(pidfile), "ignore_term": True},
                  {"do": "ignore-term"}, {"do": "sleep", "seconds": 30}], self.reconciles()]
        code, doc = self.start(plans, request=request, hooks={"after_release": die})
        self.assert_lost(code, doc)
        wait_until(pidfile.exists, what="grandchild")
        [line] = self.lines()
        grandchild = int(pidfile.read_text())
        for pid in (line["pid"], grandchild):
            self.reap_later(pid)
        code, doc = self.resume(plans)
        self.assertEqual(code, 3, doc)
        self.assertFalse(gone(line["pid"]) or gone(grandchild))
        self.assertEqual(len(self.entries("reservation")), 1)
        barrier = ownership.read_barrier(self.body(), line["invocation_id"])
        end = barrier["deadline"]["monotonic"] + barrier["deadline"]["grace_seconds"]
        wait_until(lambda: time.monotonic() > end, what="deadline plus grace")
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        settlement = ownership.read_barrier(self.body(), line["invocation_id"])["settlement"]
        self.assertEqual(settlement["basis"], "deadline-terminated")
        self.assertIn("SIGKILL", settlement["detail"])
        wait_until(lambda: gone(line["pid"]) and gone(grandchild), what="group exit")
        self.assert_reconciled(self.entries("reservation")[0], effects=1)

    def test_death_after_result_submission_before_exit(self):
        plans = [[launched(self.log()), self.effect(), submit("fulfilled")], self.reconciles()]
        code, doc = self.start(plans, hooks={"after_submit": die})
        self.assert_lost(code, doc)
        [line] = self.lines()
        wait_until(lambda: gone(line["pid"]), what="coordinator exit")
        self.assertTrue((self.invocation_dir(line["invocation_id"]) / "result.json").exists())
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertRegex(self.entries("receipt")[0]["reason"], "outcome was not observed")
        self.assert_reconciled(self.entries("reservation")[0], effects=1)

    def test_death_after_exit_before_receipt(self):
        plans = [[launched(self.log()), self.effect(), submit("fulfilled")], self.reconciles()]
        code, doc = self.start(plans, hooks={"before_receipt": die})
        self.assert_lost(code, doc)
        [orphan] = self.entries("reservation")
        self.assertEqual(ownership.read_barrier(self.body(), orphan["invocation_id"])["state"],
                         "settled")
        report = self.inspect()
        self.assertTrue(report["status_stale"], report)
        self.assertEqual((report["recorded_execution_status"], report["execution_status"]),
                         ("running", "failed"))
        self.assertEqual(report["next_command"][:2], [PROGRAM, "resume"])
        self.assertEqual(self.used_seconds(), orphan["reserved_seconds"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assert_reconciled(orphan, effects=1)


class StaleStatusTests(ColdCase):
    """Supervisor death after a receipt but before its status write."""

    def stale(self, plans):
        code, doc = self.start(plans, hooks={"after_receipt": die})
        self.assert_lost(code, doc)
        self.assertEqual(self.status()["execution_status"], "running")
        report = self.inspect()
        self.assertTrue(report["status_stale"], report)
        self.assertEqual(report["recorded_execution_status"], "running")
        self.assertRegex(report["reason"], "no invocation of this run is running")
        [orphan] = self.entries("reservation")
        self.assertEqual(self.used_seconds(), orphan["reserved_seconds"])
        return report, orphan

    def test_a_stale_running_status_over_a_returned_verdict_is_repaired(self):
        plans = [[launched(self.log()), submit("fulfilled")]]
        report, _ = self.stale(plans)
        self.assertEqual((report["execution_status"], report["disposition"]), ("returned", "fulfilled"))
        self.assertIsNone(report["next_command"])
        code, doc = self.resume(plans)
        self.assertEqual((code, doc["outcome"]), (2, "invalid-input"), doc)
        status = self.status()
        self.assertEqual((status["execution_status"], status["disposition"]), ("returned", "fulfilled"))
        self.assertFalse(self.inspect()["status_stale"])
        self.assertEqual(len(self.lines()), 1)

    def test_a_stale_running_status_over_a_failed_attempt_leads_to_its_reconciliation(self):
        plans = [self.fails(), self.reconciles()]
        report, orphan = self.stale(plans)
        self.assertEqual(report["execution_status"], "failed")
        self.assertEqual(report["next_command"][:2], [PROGRAM, "resume"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assert_reconciled(orphan, effects=1)

    def test_a_stale_running_status_over_continue_leads_to_a_fresh_advance(self):
        plans = [[launched(self.log()), submit("continue")], [launched(self.log()), submit("fulfilled")]]
        report, _ = self.stale(plans)
        self.assertEqual((report["execution_status"], report["disposition"]), ("returned", "continue"))
        self.assertEqual(report["next_command"][:2], [PROGRAM, "resume"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(self.kinds(), ["advance", "advance"])


class SupervisorWriteFaultTests(ColdCase):
    def test_a_failed_receipt_write_commits_nothing_partial_and_loses_no_answers(self):
        plans = [[launched(self.log()), submit("await-decision", questions=[QUESTION])],
                 [launched(self.log()), self.effect(), submit("fulfilled")], self.reconciles()]
        self.assertEqual(self.start(plans)[0], 0)
        answer = {"id": "Q1", "answer": "local", "source": "operator"}
        path = self.tmp / "answers.json"
        path.write_text(json.dumps({"schema_version": 1, "answers": [answer]}))
        receipt = linking(lambda dst, data: dst.parent.name == "journal"
                          and b'"type": "receipt"' in data)
        with mock.patch("runtime.state.os.link", side_effect=receipt):
            code, doc = self.resume(plans, "--answers", path)
        self.assertEqual((code, doc["execution_status"]), (5, "failed"), doc)
        second = self.lines()[1]
        self.assertIsNone(state.receipt_for(state.read_journal(self.run_of()),
                                            second["invocation_id"]))
        self.assertTrue(any("/journal/.tmp." in path for path in state.list_temporaries(self.body())))
        self.assertEqual(state.read_pending_answers(self.run_of()), [answer])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        third = self.lines()[2]
        self.assertEqual((third["kind"], third["answers"]), ("reconcile", [answer]))
        self.assertEqual(state.read_pending_answers(self.run_of()), [])
        self.assertEqual(len(self.lines("effects")), 1)

    def test_the_recovery_flag_commits_before_any_reconciliation_launches(self):
        plans = [self.fails(), self.reconciles()]
        flag = linking(lambda dst, data: dst.parent.name == "journal" and b'"reconciles"' in data)
        with mock.patch("runtime.state.os.link", side_effect=flag):
            code, doc = self.start(plans)
        self.assertEqual((code, doc["launches"]), (5, 1), doc)
        self.assertEqual(self.kinds(), ["advance"])
        self.assertEqual(len(self.lines()), 1)
        self.assertTrue(any("/journal/.tmp." in path for path in state.list_temporaries(self.body())))
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(self.kinds(), ["advance", "reconcile"])
        self.assert_one_effect()

    def test_an_interrupted_result_commit_is_never_read_as_a_result(self):
        plans = [[launched(self.log()), self.effect(), submit("fulfilled")], self.reconciles()]
        fsync = fail_once(REAL_FSYNC, lambda fd: ".tmp.result.json." in fd_path(fd))
        with mock.patch("runtime.state.os.fsync", side_effect=fsync):
            code, doc = self.start(plans)
        self.assertEqual(code, 0, doc)
        first = self.lines()[0]
        directory = self.invocation_dir(first["invocation_id"])
        self.assertFalse((directory / "result.json").exists())
        self.assertTrue(list(directory.glob(".tmp.result.json.*")))
        failed, returned = self.entries("receipt")
        self.assertEqual((failed["outcome"], returned["kind"]), ("failed", "reconcile"))
        self.assert_one_effect()


class StorageFaultTests(StateCase):
    def entry(self):
        return {"type": "charge", "invocation_id": None, "seconds": 1, "basis": "measured"}

    def test_journal_append_faults_commit_nothing_and_keep_the_sequence(self):
        faults = {
            "link": ("runtime.state.os.link", fail_once(REAL_LINK, lambda *_: True)),
            "fsync": ("runtime.state.os.fsync", fail_once(REAL_FSYNC, lambda *_: True)),
            "partial write": ("runtime.state.os.write",
                              fail_once(REAL_WRITE, lambda fd, data: len(data) > 8)),
        }
        for name, (target, side_effect) in faults.items():
            with self.subTest(fault=name):
                with mock.patch(target, side_effect=side_effect):
                    with self.assertRaises(OSError):
                        state.append_journal(self.run, self.entry())
                self.assertEqual(state.read_journal(self.run), [])
        temporaries = state.list_temporaries(self.body)
        self.assertEqual(len(temporaries), 3)
        self.assertEqual(state.append_journal(self.run, self.entry()), 1)
        self.assertEqual([entry["seq"] for entry in state.read_journal(self.run)], [1])

    def test_answer_write_faults_never_lose_or_consume_answers(self):
        answers = [{"id": "Q1", "answer": "local", "source": "operator"}]
        state.write_pending_answers(self.run, answers)
        replace = fail_once(REAL_REPLACE, lambda *_: True)
        with mock.patch("runtime.state.os.replace", side_effect=replace):
            with self.assertRaises(OSError):
                state.write_pending_answers(self.run, [dict(answers[0], answer="remote")])
        self.assertEqual(state.read_pending_answers(self.run), answers)
        replace = fail_once(REAL_REPLACE, lambda *_: True)
        with mock.patch("runtime.state.os.replace", side_effect=replace):
            with self.assertRaises(OSError):
                state.clear_pending_answers(self.run, self.run.run_id)
        self.assertEqual(state.read_pending_answers(self.run), answers)


if __name__ == "__main__":
    unittest.main()
