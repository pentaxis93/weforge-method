"""Ownership contention remains enforced around every selected v2 stage."""
import unittest

from test_supervisor import RunnerCase, launched, submit
from runtime import state


class ContentionTests(RunnerCase):
    def test_competing_stage_start_is_refused_while_a_supervisor_owns_the_body(self):
        gate = self.fifo()
        competing = self.tmp / "competing.json"
        competing.write_text(self.request_path.read_text())
        front = self.frontend([[launched(self.log()), {"do": "fifo", "path": str(gate)}, submit("fulfilled")]],
                              "start", "--request", self.request_path)
        self.wait_launches()
        code, refused = self.start([[submit("fulfilled")]], request=competing)
        self.assertEqual((code, refused["outcome"]), (3, "ownership-blocked"))
        self.assertEqual(len(state.list_runs(self.body())), 1)
        self.release(gate)
        code, complete = self.finish(front)
        self.assertEqual((code, complete["disposition"]), (0, "fulfilled"))

    def test_fulfilled_contract_allows_a_new_selected_contract(self):
        self.assertEqual(self.start([[submit("fulfilled")]])[0], 0)
        fresh = self.write_request("fresh.json")
        code, doc = self.start([[submit("fulfilled")]], request=fresh)
        self.assertEqual((code, doc["disposition"]), (0, "fulfilled"))
        self.assertEqual(len(state.list_runs(self.body())), 2)


if __name__ == "__main__":
    unittest.main()
