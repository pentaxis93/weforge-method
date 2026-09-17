"""Cold-supervisor loss regressions for caller-selected protocol-2 stages."""
import os
import signal
import unittest

from test_supervisor import RunnerCase, launched, submit


def die(*_):
    os.kill(os.getpid(), signal.SIGKILL)


class ColdRestartTests(RunnerCase):
    def test_loss_before_gate_release_records_no_effect_and_next_stage_is_explicit(self):
        effect = self.tmp / "must-not-exist"
        code, lost = self.start([[{"do": "effect", "path": str(effect)}, submit("fulfilled")]],
                                hooks={"before_launch": die})
        self.assertEqual((code, lost["outcome"]), (5, "supervisor-lost"))
        self.assertFalse(effect.exists())
        report = self.inspect()
        self.assertEqual(report["stage_basis"]["run_id"], lost["run_id"])
        code, selected = self.resume([[launched(self.log()), submit("fulfilled")]])
        self.assertEqual((code, selected["disposition"], selected["launches"]), (0, "fulfilled", 1))
        self.assertEqual(len(self.lines()), 1)

    def test_a_cold_observation_never_replays_the_failed_stage(self):
        code, lost = self.start([[launched(self.log(), "first"), {"do": "exit", "code": 1}]])
        self.assertEqual((code, lost["outcome"]), (5, "failed"))
        report = self.inspect()
        self.assertEqual(report["stage_basis"]["run_id"], lost["run_id"])
        self.assertEqual(len(self.lines()), 1)
        # Calling inspect again is read-only; it cannot turn a failed stage into
        # an automatic retry or a reconciliation launch.
        self.assertEqual(self.inspect()["receipt"]["invocation_id"], lost["receipt"]["invocation_id"])
        self.assertEqual(len(self.lines()), 1)


if __name__ == "__main__":
    unittest.main()
