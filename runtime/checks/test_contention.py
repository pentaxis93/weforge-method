"""Contention for one body: competing backends, direct practice entry and record
aliases (Task 1c).

A live run holds its body through a real detached supervisor and a gated fixture
coordinator waiting on a FIFO; every competing command runs as a separate
front-end command against the same checkout. Real cross-CLI contention belongs to
the harness adapters.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import os
import sys
import unittest

sys.dont_write_bytecode = True
from test_runtime import RECORD  # noqa: E402
from test_supervisor import CLAUDE, RunnerCase, launched, submit  # noqa: E402
from runtime import state  # noqa: E402

PRACTICE = {"text": "Apply the requested practice to this body once, then return", "files": []}


class ContentionTests(RunnerCase):
    def live_run(self):
        """A run holding the body, its coordinator parked on a FIFO."""
        gate = self.fifo()
        plan = [launched(self.log()), {"do": "fifo", "path": str(gate)}, submit("fulfilled")]
        front = self.frontend([plan], "start", "--request", self.request_path)
        self.wait_launches()
        return gate, front, plan

    def assert_blocked(self, code, doc):
        self.assertEqual((code, doc["outcome"]), (3, "ownership-blocked"), doc)
        self.assertTrue(doc["reason"] and doc["next_action"])

    def assert_untouched(self, runs=1):
        self.assertEqual(len(state.read_registry(self.checkout)), 1)
        self.assertEqual(len(state.list_runs(self.body())), runs)

    def finish_live(self, gate, front):
        self.release(gate)
        code, doc = self.finish(front)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")

    def test_a_competing_start_on_another_backend_is_refused(self):
        gate, front, plan = self.live_run()
        other = self.write_request("claude.json", execution=CLAUDE)
        self.assert_blocked(*self.start([plan], request=other))
        self.assert_untouched()
        self.finish_live(gate, front)
        self.assertEqual([line["backend"] for line in self.lines()], ["codex"])

    def test_a_one_invocation_direct_entry_start_is_refused_while_a_run_lives(self):
        gate, front, plan = self.live_run()
        practice = self.write_request(
            "practice.json", entry=PRACTICE,
            assignment={"work": "Apply the practice to HELP", "return_condition": "Applied"},
            limits={"max_invocations": 1, "grace_seconds": 0.5})
        self.assert_blocked(*self.start([plan], request=practice))
        self.assert_untouched()
        self.finish_live(gate, front)
        code, doc = self.start([[launched(self.log()), submit("fulfilled")]], request=practice)
        self.assertEqual(code, 0, doc)
        self.assertEqual(len(self.lines()), 2)
        self.assertEqual(state.read_request(self.run_of())["limits"]["max_invocations"], 1)
        self.assert_untouched(runs=2)

    def test_record_aliases_never_bypass_the_live_owner(self):
        (self.ws / "docs/dir-link").symlink_to("../public/docs")
        gate, front, plan = self.live_run()
        aliases = ["docs/work-link.md", "docs/dir-link/work.md", "public/docs/../docs/work.md",
                   str(self.ws / RECORD)]
        for index, record in enumerate(aliases):
            with self.subTest(record=record):
                request = self.write_request(f"alias{index}.json", record=record)
                self.assert_blocked(*self.start([plan], request=request))
        os.link(self.ws / RECORD, self.ws / "public/docs/hard.md")
        request = self.write_request("hard.json", record="public/docs/hard.md")
        code, doc = self.start([plan], request=request)
        self.assertEqual((code, doc["outcome"]), (2, "invalid-input"), doc)
        self.assertIn("registered", doc["reason"])
        self.assert_untouched()
        self.finish_live(gate, front)


if __name__ == "__main__":
    unittest.main()
