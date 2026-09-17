"""Protocol-2 interruption keeps ownership until observed or explicitly stopped."""
import os
import signal
from pathlib import Path

from runtime import ownership
from test_supervisor import RunnerCase, launched, submit
from test_ownership import wait_until


class StageOwnershipTests(RunnerCase):
    def test_lost_coordinator_does_not_replace_or_kill_supervised_stage(self):
        gate = self.fifo()
        front = self.frontend([[launched(self.log()), {'do':'fifo','path':str(gate)}, submit('continue')]],
                              'start','--request',self.request_path)
        self.wait_launches()
        first = self.lines()[0]['invocation_id']
        front.kill(); front.communicate(timeout=10)
        report = self.inspect()
        self.assertEqual(report['execution_status'], 'running')
        self.assertEqual(len(report['unsettled_attempts']), 1)
        self.release(gate)
        wait_until(lambda: self.inspect()['receipt'] is not None, what='supervised receipt after caller loss')
        self.assertEqual(self.inspect()['receipt']['invocation_id'], first)
        def ownership_released():
            lock = ownership.body_lock(self.body())
            try:
                lock.acquire()
            except ownership.LockBusy:
                return False
            lock.release()
            return True
        wait_until(ownership_released, what='supervisor cleanup and ownership release')
        code, result = self.resume([[launched(self.log()), submit('fulfilled')]])
        self.assertEqual(code, 0, result)
        self.assertEqual(len(self.lines()), 2)

    def test_lost_supervisor_keeps_live_stage_as_barrier_until_explicit_stop(self):
        gate = self.fifo()
        def lose_supervisor(_invocation):
            os.kill(os.getpid(), signal.SIGKILL)
        code, lost = self.start([[launched(self.log()), {'do':'fifo','path':str(gate)}, submit('continue')]],
                                hooks={'after_release': lose_supervisor})
        self.assertEqual(code, 5, lost)
        self.wait_launches()
        barrier = ownership.unresolved(self.body())[0]
        self.assertIsNone(barrier['deadline'])
        observation = ownership.resolve_barriers(self.body())
        self.assertEqual(len(observation.blocked), 1)
        code, refused = self.resume([[launched(self.log()), submit('fulfilled')]])
        self.assertEqual(code, 3, refused)
        self.assertEqual(len(self.lines()), 1)
        self.assertEqual(self.stop()[0], 0)
        self.assertFalse(ownership.unresolved(self.body()))
        # Cold settlement creates new evidence. A selection made before that
        # receipt must be rejected; the coordinator then reads the new basis.
        code, refreshed = self.resume([[submit('fulfilled')]])
        self.assertEqual(code, 2, refreshed)
        code, result = self.resume([[launched(self.log()), submit('fulfilled')]])
        self.assertEqual(code, 0, result)
        self.assertEqual(len(self.lines()), 2)
