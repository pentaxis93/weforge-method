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

    def test_harness_recursive_cleanup_leaves_supervisor_outside_caller_tree(self):
        gate = self.fifo()
        front = self.frontend([[launched(self.log()), {'do': 'fifo', 'path': str(gate)}, submit('continue')]],
                              'start', '--request', self.request_path)
        self.wait_launches()
        # Harness background cleanup can signal all descendants, even those in
        # another session/process group. The supervisor must not be among them.
        parents = {}
        for status in Path('/proc').glob('[0-9]*/status'):
            try:
                parent = next(line for line in status.read_text().splitlines() if line.startswith('PPid:'))
                parents[int(status.parent.name)] = int(parent.split()[1])
            except (OSError, StopIteration, ValueError):
                continue
        descendants = {front.pid}
        while True:
            expanded = descendants | {pid for pid, parent in parents.items() if parent in descendants}
            if expanded == descendants:
                break
            descendants = expanded
        for pid in sorted(descendants, reverse=True):
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        front.communicate(timeout=10)
        self.release(gate)
        wait_until(lambda: self.inspect()['receipt'] is not None, what='receipt after harness tree cleanup')
        self.assertEqual(self.inspect()['receipt']['disposition'], 'continue')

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
