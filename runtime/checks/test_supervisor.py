"""Real-process checks for supervision, the control socket, stop, limits, workers
and the four-disposition continuation loop (Task 1b).

Every enforced property runs real processes: gated fixture coordinators, a
detached supervisor, the real `bin/weforge-run` for worker commands and
subprocess front-ends that tests kill. Synchronization uses FIFOs, logs polled
to bounded deadlines and process observation, never sleeps assumed sufficient.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import contextlib
import errno
import io
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import threading
import time
import unittest
from unittest import mock
import uuid

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "fixtures"))
from test_runtime import QUESTION, CheckoutCase  # noqa: E402
from test_ownership import DEADLINE, TRY_LOCK, gone, wait_until  # noqa: E402
from adapter import CHILD, FixtureAdapter  # noqa: E402
from runtime import cli, control, ownership, protocol, state, supervisor  # noqa: E402

PROGRAM = "/opt/weforge dist/bin/weforge-run"
FRONTEND = HERE / "fixtures/frontend.py"
CLAUDE = {"backend": "claude", "model": "claude-opus-4-7", "effort": "high",
          "permissions": {"permission-mode": "acceptEdits"}}


def launched(log, tag="launch"):
    return {"do": "log", "path": log, "tag": tag}


def submit(disposition="continue", **fields):
    return {"do": "submit", "disposition": disposition, **fields}


def try_lock(path):
    completed = subprocess.run([sys.executable, "-I", "-S", "-c", TRY_LOCK, str(path)],
                               capture_output=True, text=True, timeout=DEADLINE)
    return completed.stdout.strip()


def die(*_):
    os.kill(os.getpid(), signal.SIGKILL)


class RunnerCase(CheckoutCase):
    LIMITS = {"grace_seconds": 0.5}

    def setUp(self):
        super().setUp()
        self.logs = self.tmp / "logs"
        self.logs.mkdir()
        self.request_path = self.write_request()
        self.addCleanup(self.quiesce)

    def write_request(self, name="request.json", **changes):
        changes.setdefault("limits", dict(self.LIMITS))
        path = self.tmp / name
        path.write_text(json.dumps(self.request_doc(**changes)))
        return path

    def log(self, name="launches"):
        return str(self.logs / f"{name}.jsonl")

    def lines(self, name="launches"):
        path = self.logs / f"{name}.jsonl"
        return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

    def cli(self, *argv, plans=None, hooks=None):
        adapters = {}
        if plans is not None:
            adapter = FixtureAdapter(plans)
            adapters = {"codex": adapter, "claude": adapter}
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = cli.main([str(arg) for arg in argv], program=PROGRAM, adapters=adapters,
                            hooks=hooks)
        return code, json.loads(out.getvalue())

    def start(self, plans, request=None, hooks=None):
        return self.cli("start", "--request", request or self.request_path, plans=plans,
                        hooks=hooks)

    def identity_args(self, body="HELP", run=None):
        return ["--workspace", self.ws, "--body", body, "--run", run or self.run_id(body)]

    def resume(self, plans, *extra, body="HELP", run=None):
        return self.cli("resume", *self.identity_args(body, run), *extra, plans=plans)

    def stop(self, body="HELP", run=None):
        return self.cli("stop", *self.identity_args(body, run))

    def body(self, body="HELP"):
        return state.lookup_body(self.checkout, body)

    def run_id(self, body="HELP"):
        return state.current_run_id(self.body(body))

    def run_of(self, body="HELP"):
        return state.Run(self.body(body), self.run_id(body))

    def entries(self, kind, body="HELP"):
        return [entry for entry in state.read_journal(self.run_of(body)) if entry["type"] == kind]

    def status(self, body="HELP"):
        return state.read_status(self.run_of(body))

    def invocation_dir(self, invocation_id, body="HELP"):
        return Path(self.run_of(body).dir, "invocations", invocation_id)

    def observation(self, invocation_id, body="HELP"):
        return json.loads((self.invocation_dir(invocation_id, body) / "observation.json").read_text())

    def frontend(self, plans, *argv, **options):
        config = json.dumps({"plans": plans, "program": PROGRAM, **options})
        proc = subprocess.Popen([sys.executable, "-B", str(FRONTEND), config, *map(str, argv)],
                                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, text=True)

        def reap():
            if proc.poll() is None:
                proc.kill()
            proc.communicate(timeout=DEADLINE)
        self.addCleanup(reap)
        return proc

    def finish(self, proc):
        out, err = proc.communicate(timeout=DEADLINE)
        return proc.returncode, (json.loads(out) if out.strip() else {"stderr": err})

    def release(self, fifo):
        deadline = time.monotonic() + DEADLINE
        while True:
            try:
                fd = os.open(fifo, os.O_WRONLY | os.O_NONBLOCK)
                break
            except OSError as exc:
                if exc.errno != errno.ENXIO or time.monotonic() > deadline:
                    raise
                time.sleep(0.01)
        os.close(fd)

    def fifo(self, name="gate.fifo"):
        path = self.tmp / name
        os.mkfifo(path)
        return path

    def wait_launches(self, count=1, name="launches"):
        wait_until(lambda: len(self.lines(name)) >= count, what=f"{count} launch(es)")

    def quiesce(self):
        """Stop any supervisor still owning a test body, then wait for its lock (bounded)."""
        for entry in state.read_registry(self.checkout):
            body = state.lookup_body(self.checkout, entry["body"])
            lock = ownership.body_lock(body)
            try:
                lock.acquire()
                lock.release()
                continue
            except ownership.LockBusy:
                pass
            current = state.current_run_id(body)
            if current:
                run = state.Run(body, current)
                with contextlib.suppress(Exception):
                    ownership.request_stop(run, "test cleanup")
                    control.request(str(Path(run.dir, protocol.CONTROL_SOCKET)),
                                    {"schema_version": 1, "op": "stop", "run_id": run.run_id},
                                    timeout=5)
            lock.acquire(wait=DEADLINE)
            lock.release()


class GateTests(RunnerCase):
    def test_eof_before_release_exits_without_effects(self):
        effect = self.tmp / "effect"
        spec = supervisor.LaunchSpec(
            argv=(sys.executable, "-I", "-S", "-c", "import sys; open(sys.argv[1], 'w').write('x')",
                  str(effect)), stdin_bytes=b"", cwd=str(self.ws), env=dict(os.environ))
        for release in (False, True):
            with self.subTest(release=release):
                directory = self.tmp / f"gated {release}"
                directory.mkdir()
                gated = supervisor.Gated(spec, directory, 4096, threading.Event())
                identity = gated.identify()
                self.assertEqual((identity.pgid, identity.sid), (gated.proc.pid,) * 2)
                gated.release() if release else gated.abandon()
                self.assertTrue(gated.exited.wait(DEADLINE))
                result = gated.finish(terminate=False, grace=0.5)
                self.assertEqual(result["group"], "exited")
                self.assertEqual(effect.exists(), release)
                self.assertEqual(result["returncode"], 0 if release else 125)


class GatedLaunchTests(RunnerCase):
    def test_child_runs_only_after_its_identity_is_durable(self):
        code, doc = self.start([[{"do": "check-barrier", "path": self.log()}, submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        [line] = self.lines()
        self.assertEqual(line["barrier_state"], "launched")
        self.assertEqual((line["barrier_pid"], line["barrier_start_time"]),
                         (line["pid"], line["start_time"]))
        self.assertEqual((line["pgid"], line["sid"]), (line["pid"], line["pid"]))
        deadline = line["barrier_deadline"]
        self.assertEqual(deadline["grace_seconds"], self.LIMITS["grace_seconds"])
        self.assertLess(deadline["monotonic"] - line["mono"], 900)
        self.assertGreater(deadline["monotonic"] - line["mono"], 900 - DEADLINE)

    def assert_cold_failure(self, basis):
        [barrier] = [doc for doc in ownership.list_barriers(self.body()) if doc["type"] == "coordinator"]
        self.assertNotEqual(barrier["state"], "settled")
        if barrier["identity"]:
            identity = ownership.Identity.from_json(barrier["identity"])
            wait_until(lambda: ownership.observe_group(identity).state == "exited",
                       what="gated child exit")
        self.assertEqual(self.lines(), [])
        [reservation] = self.entries("reservation")
        self.assertEqual(self.entries("receipt"), [])
        code, report = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0, report)
        self.assertEqual([item["barrier"]["id"] for item in report["barriers"]], [barrier["id"]])
        self.assertTrue(report["barriers"][0]["required"])
        code, doc = self.resume([[launched(self.log()), submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        [line] = self.lines()
        self.assertEqual(line["kind"], "reconcile")
        settled = ownership.read_barrier(self.body(), barrier["id"])
        self.assertEqual(settled["settlement"]["basis"], basis)
        orphan, reconciled = self.entries("receipt")
        self.assertEqual((orphan["invocation_id"], orphan["outcome"]),
                         (reservation["invocation_id"], "failed"))
        self.assertEqual((reconciled["kind"], reconciled["outcome"]), ("reconcile", "returned"))
        self.assertEqual(self.entries("reservation")[1]["reconciles"]["invocation_id"],
                         reservation["invocation_id"])
        self.assertEqual([entry for entry in self.entries("charge")
                          if entry["invocation_id"] == reservation["invocation_id"]], [])
        self.assertEqual(self.status()["disposition"], "fulfilled")

    def test_supervisor_death_after_durable_identity_never_executes_the_child(self):
        code, doc = self.start([[launched(self.log()), submit("fulfilled")]],
                               hooks={"before_release": die})
        self.assertEqual(code, 5, doc)
        self.assertEqual(doc["outcome"], "supervisor-lost")
        self.assert_cold_failure("observed-exit")

    def test_supervisor_death_before_identity_is_settled_as_never_released(self):
        code, doc = self.start([[launched(self.log()), submit("fulfilled")]],
                               hooks={"after_spawn": die})
        self.assertEqual(code, 5, doc)
        self.assert_cold_failure("never-released")


class ContinuationTests(RunnerCase):
    def test_continue_twice_then_fulfilled_launches_exactly_three(self):
        step = launched(self.log())
        code, doc = self.start([[step, submit()], [step, submit()], [step, submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        self.assertEqual((doc["execution_status"], doc["disposition"]), ("returned", "fulfilled"))
        self.assertIsNone(doc["next_command"])
        self.assertEqual(doc["launches"], 3)
        lines = self.lines()
        self.assertEqual(len(lines), 3)
        self.assertEqual(len({line["invocation_id"] for line in lines}), 3)
        self.assertEqual(len({line["pid"] for line in lines}), 3)
        self.assertEqual([line["used_invocations"] for line in lines], [0, 1, 2])
        self.assertEqual([line["prior_receipt"] is None for line in lines], [True, False, False])
        self.assertEqual(len(self.entries("reservation")), 3)
        receipts = self.entries("receipt")
        self.assertEqual([entry["disposition"] for entry in receipts],
                         ["continue", "continue", "fulfilled"])
        for line, previous in zip(lines[1:], receipts):
            self.assertEqual(line["prior_receipt"],
                             str(state.journal_path(self.run_of(), previous["seq"])))
            self.assertEqual(line["prior_invocation"],
                             str(self.invocation_dir(previous["invocation_id"])))
        attributed = [entry["invocation_id"] for entry in self.entries("charge")
                      if entry["invocation_id"]]
        self.assertEqual(sorted(attributed), sorted(line["invocation_id"] for line in lines))
        self.assertEqual(ownership.unresolved(self.body()), [])
        for line in lines:
            result = self.invocation_dir(line["invocation_id"]) / protocol.RESULT_FILE
            self.assertEqual(result.stat().st_mode & 0o777, 0o600)
        self.assertEqual(self.status()["disposition"], "fulfilled")

    def test_blocked_stops_without_polling(self):
        code, doc = self.start([[launched(self.log()), submit("blocked")]])
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "blocked")
        self.assertEqual(doc["next_command"][:2], [PROGRAM, "resume"])
        self.assertEqual(len(self.lines()), 1)

    def test_answers_round_trip_through_await_decision(self):
        plans = [[launched(self.log()), submit("await-decision", questions=[QUESTION])],
                 [launched(self.log()), submit("fulfilled")]]
        code, doc = self.start(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "await-decision")
        self.assertEqual(doc["questions"], [QUESTION])
        self.assertEqual(doc["next_command"][-2:], ["--answers", "ANSWERS.json"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 2, doc)
        unknown = self.tmp / "unknown answers.json"
        unknown.write_text(json.dumps({"schema_version": 1, "answers": [
            {"id": "Q9", "answer": "local", "source": "operator"}]}))
        self.assertEqual(self.resume(plans, "--answers", unknown)[0], 2)
        self.assertEqual(len(self.lines()), 1)
        answer = {"id": "Q1", "answer": "local", "source": "operator"}
        good = self.tmp / "answers.json"
        good.write_text(json.dumps({"schema_version": 1, "answers": [answer]}))
        code, doc = self.resume(plans, "--answers", good)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        self.assertEqual(self.lines()[1]["answers"], [answer])
        self.assertEqual(state.read_pending_answers(self.run_of()), [])

    def test_a_failed_attempt_does_not_consume_pending_answers(self):
        plans = [[launched(self.log()), submit("await-decision", questions=[QUESTION])],
                 [launched(self.log()), {"do": "exit", "code": 0}]]
        self.assertEqual(self.start(plans)[0], 0)
        answer = {"id": "Q1", "answer": "local", "source": "operator"}
        path = self.tmp / "answers.json"
        path.write_text(json.dumps({"schema_version": 1, "answers": [answer]}))
        code, doc = self.resume(plans, "--answers", path)
        self.assertEqual(code, 5, doc)
        self.assertEqual([line["kind"] for line in self.lines()], ["advance", "advance", "reconcile"])
        self.assertEqual([line["answers"] for line in self.lines()[1:]], [[answer], [answer]])
        self.assertEqual(state.read_pending_answers(self.run_of()), [answer])

    def assert_failed(self, plan, reason):
        """The advance and its single reconciliation (the same failing plan) both fail."""
        code, doc = self.start([plan])
        self.assertEqual(code, 5, doc)
        self.assertEqual(doc["execution_status"], "failed")
        self.assertRegex(doc["reason"], reason)
        self.assertRegex(doc["next_action"], "reconcil")
        receipts = self.entries("receipt")
        self.assertEqual([(receipt["kind"], receipt["outcome"]) for receipt in receipts],
                         [("advance", "failed"), ("reconcile", "failed")])
        directory = self.invocation_dir(receipts[0]["invocation_id"])
        self.assertTrue((directory / "stdout.log").exists() and (directory / "stderr.log").exists())
        self.assertEqual(ownership.unresolved(self.body()), [])
        code, doc = self.resume([plan])
        self.assertEqual(code, 5, doc)
        self.assertEqual(len(self.lines()), 2)
        self.assertEqual(len(self.entries("reservation")), 2)
        return directory

    def test_zero_exit_without_a_result_fails(self):
        directory = self.assert_failed([launched(self.log()), {"do": "stderr", "text": "diagnostic"},
                                        {"do": "exit", "code": 0}], "no associated result")
        self.assertEqual((directory / "stderr.log").read_text(), "diagnostic")

    def test_nonzero_exit_with_a_valid_result_fails(self):
        self.assert_failed([launched(self.log()), submit("fulfilled"), {"do": "exit", "code": 3}],
                           "status 3")

    def test_record_changed_after_return_is_not_usable(self):
        self.assert_failed([launched(self.log()), submit("fulfilled"),
                            {"do": "record", "append": "late\n"}], "record changed")

    def test_control_socket_accepts_only_the_active_invocation_and_valid_results(self):
        log = self.log("socket")
        plan = [{"do": "verify", "log": log, "tag": "own"},
                {"do": "verify", "log": log, "tag": "other", "invocation_id": str(uuid.uuid4())},
                submit("fulfilled", log=log, tag="foreign",
                       changes={"invocation_id": str(uuid.uuid4())}),
                submit("fulfilled", log=log, tag="foreign-run", changes={"run_id": str(uuid.uuid4())}),
                submit("fulfilled", log=log, tag="stale", checkpoint_sha="0" * 64),
                submit("fulfilled", log=log, tag="invalid", changes={"disposition": "done"}),
                submit("fulfilled", log=log, tag="valid"),
                submit("fulfilled", log=log, tag="again")]
        code, doc = self.start([plan])
        self.assertEqual(code, 0, doc)
        responses = {line["tag"]: line["response"] for line in self.lines("socket")}
        own = responses["own"]
        self.assertTrue(own["ok"] and own["active"])
        self.assertEqual((own["run_id"], own["body"]), (self.run_id(), "HELP"))
        expected = {"other": "inactive", "foreign": "inactive", "foreign-run": "association",
                    "stale": "association", "invalid": "invalid", "again": "rejected"}
        for tag, error in expected.items():
            with self.subTest(tag=tag):
                self.assertFalse(responses[tag]["ok"])
                self.assertEqual(responses[tag]["error"], error)
                self.assertTrue(responses[tag]["reason"])
        self.assertTrue(responses["valid"]["ok"])
        [receipt] = self.entries("receipt")
        stored = json.loads((self.invocation_dir(receipt["invocation_id"]) / "result.json").read_text())
        self.assertEqual(stored, receipt["result"])
        self.assertGreaterEqual(len(self.observation(receipt["invocation_id"])["rejected_submissions"]), 4)


class LimitTests(RunnerCase):
    def test_count_exhaustion_launches_nothing_more(self):
        request = self.write_request("limited.json", limits={"max_invocations": 2, "grace_seconds": 0.5})
        plans = [[launched(self.log()), submit()]]
        code, doc = self.start(plans, request=request)
        self.assertEqual(code, 4, doc)
        self.assertEqual(doc["execution_status"], "exhausted")
        self.assertRegex(doc["stopping_reason"], "invocation")
        self.assertEqual(doc["next_command"],
                         [PROGRAM, "start", "--request", str(Path(self.run_of().dir, "request.json"))])
        self.assertEqual(len(self.lines()), 2)
        self.assertEqual(len(self.entries("reservation")), 2)
        code, doc = self.resume(plans)
        self.assertEqual(code, 4, doc)
        self.assertEqual(len(self.lines()), 2)
        self.assertEqual(len(self.entries("reservation")), 2)

    def test_invocation_timeout_terminates_the_group_and_stops(self):
        request = self.write_request("timeout.json",
                                     limits={"invocation_seconds": 0.5, "grace_seconds": 0.3})
        started = time.monotonic()
        code, doc = self.start([[launched(self.log()), {"do": "sleep", "seconds": 30}]],
                               request=request)
        self.assertEqual(code, 4, doc)
        self.assertLess(time.monotonic() - started, DEADLINE)
        self.assertEqual(doc["execution_status"], "stopped")
        self.assertRegex(doc["stopping_reason"], "invocation time")
        [line] = self.lines()
        self.assertTrue(gone(line["pid"]))
        [receipt] = self.entries("receipt")
        self.assertEqual(receipt["outcome"], "failed")
        observation = self.observation(line["invocation_id"])
        self.assertEqual((observation["ending"], observation["signals"]), ("timeout", ["SIGTERM"]))
        self.assertEqual(len(self.entries("reservation")), 1)

    def test_total_time_exhaustion_launches_nothing_more(self):
        request = self.write_request("total.json", limits={"total_seconds": 1, "grace_seconds": 0.3})
        plans = [[launched(self.log()), {"do": "sleep", "seconds": 30}]]
        code, doc = self.start(plans, request=request)
        self.assertEqual(code, 4, doc)
        self.assertEqual(doc["execution_status"], "exhausted")
        [reservation] = self.entries("reservation")
        # The segment's setup before the reservation is taken from, not added to, the total.
        self.assertLessEqual(reservation["reserved_seconds"], 1)
        self.assertGreater(reservation["reserved_seconds"], 0.5)
        code, doc = self.resume(plans)
        self.assertEqual(code, 4, doc)
        self.assertEqual(len(self.lines()), 1)

    def test_output_overflow_stops_as_an_operational_limit(self):
        request = self.write_request("output.json",
                                     limits={"output_stream_bytes": 4096, "grace_seconds": 0.3})
        code, doc = self.start([[launched(self.log()), {"do": "stdout", "bytes": 200000},
                                 {"do": "sleep", "seconds": 30}]], request=request)
        self.assertEqual(code, 4, doc)
        self.assertEqual(doc["execution_status"], "stopped")
        self.assertRegex(doc["stopping_reason"], "output")
        [line] = self.lines()
        self.assertEqual((self.invocation_dir(line["invocation_id"]) / "stdout.log").stat().st_size,
                         4096)
        self.assertTrue(self.observation(line["invocation_id"])["overflow"])
        self.assertEqual(self.entries("receipt")[0]["outcome"], "failed")
        self.assertEqual(len(self.entries("reservation")), 1)


class SlowPreparation(FixtureAdapter):
    """Spends `seconds` of segment time in its first prepare, as a slow adapter would."""

    def __init__(self, plans, seconds):
        super().__init__(plans)
        self.seconds = seconds

    def prepare(self, invocation):
        if invocation.data()["allowance"]["used_invocations"] == 0:
            time.sleep(self.seconds)
        return super().prepare(invocation)


class SetupAccountingTests(RunnerCase):
    """Setup time counts against the allowance and is charged exactly once."""

    def start_with(self, adapter, request, hooks=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = cli.main(["start", "--request", str(request)], program=PROGRAM,
                            adapters={"codex": adapter, "claude": adapter}, hooks=hooks)
        return code, json.loads(out.getvalue())

    def charged(self):
        return sum(entry["seconds"] for entry in self.entries("charge"))

    def test_preparation_that_exhausts_the_allowance_launches_nothing(self):
        request = self.write_request("setup.json", limits={"total_seconds": 1, "grace_seconds": 0.3})
        adapter = SlowPreparation([[launched(self.log()), submit("fulfilled")]], 1.3)
        code, doc = self.start_with(adapter, request)
        self.assertEqual((code, doc["execution_status"], doc["launches"]), (4, "exhausted", 0), doc)
        self.assertEqual(self.entries("reservation"), [])
        self.assertEqual(self.lines(), [])
        [charge] = self.entries("charge")
        self.assertIsNone(charge["invocation_id"])
        self.assertGreaterEqual(charge["seconds"], 1.3)
        self.assertEqual(doc["allowance"]["remaining_seconds"], 0)

    def test_preparation_time_is_not_added_to_a_still_positive_budget(self):
        request = self.write_request("partial.json",
                                     limits={"total_seconds": 2.5, "grace_seconds": 0.3})
        adapter = SlowPreparation([[launched(self.log()), submit("fulfilled")]], 1.0)
        code, doc = self.start_with(adapter, request)
        self.assertEqual((code, doc["disposition"]), (0, "fulfilled"), doc)
        [reservation] = self.entries("reservation")
        self.assertLessEqual(reservation["reserved_seconds"], 1.5)
        [line] = self.lines()
        observation = self.observation(line["invocation_id"])
        self.assertEqual(observation["reserved_seconds"], reservation["reserved_seconds"])
        [attributed] = [entry for entry in self.entries("charge") if entry["invocation_id"]]
        self.assertGreaterEqual(attributed["seconds"], 1.0)
        self.assertLessEqual(self.charged(), 2.5)

    def test_time_between_reservation_and_gate_release_can_exhaust_the_launch(self):
        request = self.write_request("release.json", limits={"total_seconds": 1, "grace_seconds": 0.3})
        adapter = FixtureAdapter([[launched(self.log()), submit("fulfilled")]])
        code, doc = self.start_with(adapter, request,
                                    hooks={"before_release": lambda _: time.sleep(1.3)})
        self.assertEqual((code, doc["execution_status"], doc["launches"]), (4, "exhausted", 0), doc)
        self.assertEqual(self.lines(), [])
        [reservation] = self.entries("reservation")
        [receipt] = self.entries("receipt")
        self.assertEqual((receipt["invocation_id"], receipt["outcome"]),
                         (reservation["invocation_id"], "failed"))
        attributed = [entry for entry in self.entries("charge")
                      if entry["invocation_id"] == reservation["invocation_id"]]
        self.assertEqual(len(attributed), 1)
        self.assertGreaterEqual(attributed[0]["seconds"], 1.3)
        observation = self.observation(reservation["invocation_id"])
        self.assertEqual(observation["ending"], "exhausted")
        self.assertIsNone(observation["released_monotonic"])
        barrier = ownership.read_barrier(self.body(), reservation["invocation_id"])
        self.assertEqual((barrier["state"], barrier["settlement"]["basis"]),
                         ("settled", "never-released"))
        self.assertEqual(doc["unresolved_attempt"]["invocation_id"], reservation["invocation_id"])
        self.assertEqual(doc["next_command"][:2], [PROGRAM, "start"])

    def test_a_control_socket_that_fails_to_start_is_charged_and_inspectable(self):
        with mock.patch.object(socket.socket, "listen", side_effect=OSError(errno.EACCES, "injected")):
            code, doc = self.start([[launched(self.log()), submit("fulfilled")]])
        self.assertEqual((code, doc["execution_status"]), (5, "failed"), doc)
        self.assertRegex(doc["reason"], "control socket could not be created.*injected")
        self.assertEqual((self.lines(), self.entries("reservation")), ([], []))
        [charge] = self.entries("charge")
        self.assertEqual((charge["invocation_id"], charge["basis"]), (None, "measured"))
        self.assertGreater(charge["seconds"], 0)
        self.assertFalse(os.path.lexists(Path(self.run_of().dir, protocol.CONTROL_SOCKET)))
        code, report = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual((code, report["execution_status"]), (0, "failed"), report)
        self.assertRegex(report["reason"], "control socket")
        self.assertEqual(report["allowance"]["used_seconds"], charge["seconds"])

    def test_a_path_the_control_socket_refuses_to_replace_is_preserved(self):
        run = self.start([[launched(self.log()), submit("blocked")]])[1]["run_id"]
        occupied = Path(self.run_of().dir, protocol.CONTROL_SOCKET)
        occupied.write_text("not a socket\n")
        code, doc = self.resume([[launched(self.log()), submit("fulfilled")]], run=run)
        self.assertEqual((code, doc["execution_status"]), (5, "failed"), doc)
        self.assertRegex(doc["reason"], "not a socket")
        self.assertEqual(occupied.read_text(), "not a socket\n")
        self.assertEqual(len(self.lines()), 1)
        self.assertIsNone(self.entries("charge")[-1]["invocation_id"])


class ProcessGroupTests(RunnerCase):
    def test_surviving_grandchild_after_parent_exit_is_terminated_before_settlement(self):
        pidfile = self.tmp / "grandchild.pid"
        code, doc = self.start([[launched(self.log()),
                                 {"do": "grandchild", "pidfile": str(pidfile), "ignore_term": True},
                                 submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        self.assertTrue(gone(int(pidfile.read_text())))
        [line] = self.lines()
        observation = self.observation(line["invocation_id"])
        self.assertEqual(observation["ending"], "exited")
        self.assertEqual(observation["group"], "exited")
        self.assertEqual(observation["signals"], ["SIGTERM", "SIGKILL"])


class OwnershipCliTests(RunnerCase):
    def test_competing_starts_and_alias_bypass_are_refused_while_a_run_lives(self):
        gate = self.fifo()
        plan = [launched(self.log()), {"do": "fifo", "path": str(gate)}, submit("fulfilled")]
        front = self.frontend([plan], "start", "--request", self.request_path)
        self.wait_launches()
        run_id = self.run_id()
        code, doc = self.start([plan])
        self.assertEqual((code, doc["outcome"]), (3, "ownership-blocked"), doc)
        alias = self.write_request("alias.json", record="docs/work-link.md")
        self.assertEqual(self.start([plan], request=alias)[0], 3)
        renamed = self.write_request("renamed.json", body="OTHER", record="docs/work-link.md")
        code, doc = self.start([plan], request=renamed)
        self.assertEqual(code, 2, doc)
        self.assertIn("registered", doc["reason"])
        (self.ws / "public/docs/other.md").write_text("other\n")
        other = self.write_request("other.json", record="public/docs/other.md")
        self.assertEqual(self.start([plan], request=other)[0], 2)
        self.assertEqual(self.resume([plan], run=run_id)[0], 3)
        self.assertEqual(state.list_runs(self.body()), [run_id])
        self.release(gate)
        code, doc = self.finish(front)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        self.assertEqual(len(self.lines()), 1)

    def test_front_end_killed_while_the_invocation_lives(self):
        gate = self.fifo()
        plan = [launched(self.log()), {"do": "fifo", "path": str(gate)}, submit("fulfilled")]
        front = self.frontend([plan], "start", "--request", self.request_path)
        self.wait_launches()
        front.kill()
        front.wait(timeout=DEADLINE)
        lock_path = Path(self.body().dir, "body.lock")
        self.assertEqual(try_lock(lock_path), "blocked")
        [line] = self.lines()
        self.assertFalse(gone(line["pid"]))
        self.assertEqual(self.start([plan])[0], 3)
        self.release(gate)
        wait_until(lambda: (self.status() or {}).get("execution_status") == "returned",
                   what="returned status")
        wait_until(lambda: try_lock(lock_path) == "acquired", what="supervisor exit")
        self.assertEqual(self.status()["disposition"], "fulfilled")
        self.assertEqual(len(self.lines()), 1)


class StopTests(RunnerCase):
    def test_stop_during_a_live_invocation_terminates_and_launches_nothing_more(self):
        plans = [[launched(self.log()), {"do": "sleep", "seconds": 30}],
                 [launched(self.log()), submit("fulfilled")]]
        front = self.frontend(plans, "start", "--request", self.request_path)
        self.wait_launches()
        [line] = self.lines()
        code, doc = self.stop()
        self.assertEqual(code, 0, doc)
        self.assertEqual((doc["outcome"], doc["supervisor"]), ("stop-recorded", "acknowledged"))
        self.assertEqual(doc["live_invocation"], line["invocation_id"])
        code, doc = self.finish(front)
        self.assertEqual(code, 4, doc)
        self.assertEqual(doc["execution_status"], "stopped")
        self.assertTrue(gone(line["pid"]))
        self.assertEqual(len(self.entries("reservation")), 1)
        self.assertEqual(self.entries("receipt")[0]["outcome"], "failed")
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual([entry["kind"] for entry in self.entries("reservation")],
                         ["advance", "reconcile"])
        self.assertEqual(len(self.lines()), 2)

    def test_stop_launch_race_never_releases_a_gate_after_an_acknowledged_stop(self):
        for index, before in enumerate((1, 2, 3)):
            with self.subTest(launches_before_stop=before):
                body, record = f"RACE{index}", f"public/docs/race{index}.md"
                (self.ws / record).write_text(f"race {index}\n")
                request = self.write_request(f"race{index}.json", body=body, record=record,
                                             limits={"max_invocations": 8, "grace_seconds": 0.3})
                name = f"race{index}"
                plan = [launched(self.log(name)), {"do": "sleep", "seconds": 0.05}, submit()]
                front = self.frontend([plan], "start", "--request", request)
                self.wait_launches(before, name)
                code, doc = self.stop(body=body)
                acknowledged = time.monotonic()
                self.assertEqual(code, 0, doc)
                code, doc = self.finish(front)
                self.assertIn(code, (4,), doc)
                run = self.run_of(body)
                released = {}
                for path in Path(run.dir, "invocations").glob("*/observation.json"):
                    observation = json.loads(path.read_text())
                    released[observation["invocation_id"]] = observation["released_monotonic"]
                self.assertTrue(all(value is not None and value < acknowledged
                                    for value in released.values()), released)
                reserved = {entry["invocation_id"] for entry in self.entries("reservation", body)}
                self.assertEqual(reserved, set(released))
                executed = {line["invocation_id"] for line in self.lines(name)}
                self.assertLessEqual(executed, set(released))
                self.assertIn(self.status(body)["execution_status"], ("stopped", "exhausted"))

    def test_stop_recorded_just_before_the_launch_path_releases_no_gate(self):
        def stop_second(invocation):
            if invocation.data()["allowance"]["used_invocations"] == 1:
                body = state.lookup_body(self.checkout, "HELP")
                ownership.request_stop(state.Run(body, invocation.run_id),
                                       "Stop acknowledged just before the launch path")
        plans = [[launched(self.log()), submit()], [launched(self.log()), submit("fulfilled")]]
        code, doc = self.start(plans, hooks={"before_launch": stop_second})
        self.assertEqual(code, 4, doc)
        self.assertEqual((doc["execution_status"], doc["launches"]), ("stopped", 1))
        self.assertEqual(len(self.lines()), 1)
        self.assertEqual(len(self.entries("reservation")), 1)

    def test_interrupting_the_front_end_detaches_it_without_blocking_or_tracebacks(self):
        """Ctrl-C detaches: it neither waits out the segment nor escapes as a traceback."""
        plans = [[launched(self.log()), {"do": "sleep", "seconds": 30}]]
        front = self.frontend(plans, "start", "--request", self.request_path)
        self.wait_launches()
        front.send_signal(signal.SIGINT)
        front.send_signal(signal.SIGINT)  # a second Ctrl-C must not traceback either
        out, err = front.communicate(timeout=DEADLINE)  # long before the 30 s step ends
        self.assertNotIn("Traceback", err)
        doc = json.loads(out)
        self.assertEqual((front.returncode, doc["outcome"]), (5, "detached"), doc)
        self.assertIn("stop", doc["next_command"])
        self.assertTrue(doc["reason"] and doc["next_action"])
        # Ownership is intact: the supervisor still runs, still owns the body and answers.
        code, stopped = self.stop()
        self.assertEqual((code, stopped["supervisor"]), (0, "acknowledged"), stopped)

    def assert_detached_with_ownership(self, front):
        """No traceback, the documented detached result and exit, and a supervisor that owns."""
        out, err = front.communicate(timeout=DEADLINE)
        self.assertNotIn("Traceback", err)
        self.assertEqual(err, "")
        doc = json.loads(out)
        self.assertEqual((front.returncode, doc["outcome"]), (5, "detached"), doc)
        run_id = self.run_id()
        self.assertEqual(doc["run_id"], run_id)
        self.assertEqual(doc["next_command"], [PROGRAM, "stop", "--workspace", str(self.ws),
                                               "--body", "HELP", "--run", run_id])
        self.wait_launches()
        self.assertEqual(try_lock(Path(self.body().dir, "body.lock")), "blocked")
        # The fork-time mask never leaks: the supervisor ignores SIGINT without blocking it,
        # and its coordinator does not inherit it blocked.
        [line] = self.lines()
        supervisor_pid = int(Path(f"/proc/{line['pid']}/stat").read_text().rsplit(")", 1)[1].split()[1])
        sigint = 1 << (signal.SIGINT - 1)
        for pid in (supervisor_pid, line["pid"]):
            masks = {key: int(value, 16) & sigint for key, value in (
                row.split(":\t") for row in Path(f"/proc/{pid}/status").read_text().splitlines()
                if row.startswith(("SigBlk", "SigIgn")))}
            self.assertFalse(masks["SigBlk"], pid)
            if pid == supervisor_pid:
                self.assertTrue(masks["SigIgn"], pid)
        code, stopped = self.stop()
        self.assertEqual((code, stopped["supervisor"]), (0, "acknowledged"), stopped)

    def test_repeated_interrupts_at_every_front_end_window_stay_inside_the_contract(self):
        """Pre-fork, post-fork, result emission and the exit boundary: repeated SIGINT."""
        plans = [[launched(self.log()), {"do": "sleep", "seconds": 30}]]
        for point in ("before_fork", "after_fork", "before_emit", "exit"):
            with self.subTest(point=point):
                self.quiesce()
                (self.logs / "launches.jsonl").unlink(missing_ok=True)
                marker, fifo = self.tmp / f"{point}.marker", self.fifo(f"{point}.fifo")
                front = self.frontend(plans, "start", "--request", self.request_path,
                                      pauses={point: {"marker": str(marker), "fifo": str(fifo)}})
                if point in ("before_emit", "exit"):
                    self.wait_launches()  # the front-end waits for the outcome: detach it
                    front.send_signal(signal.SIGINT)
                wait_until(marker.exists, what=f"front-end paused at {point}")
                front.send_signal(signal.SIGINT)
                front.send_signal(signal.SIGINT)
                self.release(fifo)
                self.assert_detached_with_ownership(front)

    def test_an_embedding_caller_gets_its_interrupt_handler_back_after_the_result(self):
        def caller_handler(signum, frame):
            raise AssertionError("the launch owns SIGINT until its result is emitted")
        previous = signal.signal(signal.SIGINT, caller_handler)
        self.addCleanup(signal.signal, signal.SIGINT, previous)

        def owned(_doc):
            self.assertIsNot(signal.getsignal(signal.SIGINT), caller_handler)
            os.kill(os.getpid(), signal.SIGINT)  # recorded during emission, never raised
        code, doc = self.start([[launched(self.log()), submit("fulfilled")]],
                               hooks={"before_emit": owned})
        self.assertEqual((code, doc["disposition"]), (0, "fulfilled"), doc)
        self.assertIs(signal.getsignal(signal.SIGINT), caller_handler)

    def test_stop_without_a_supervisor_is_durable_until_explicit_resume(self):
        plans = [[launched(self.log()), submit("blocked")], [launched(self.log()), submit("fulfilled")]]
        self.assertEqual(self.start(plans)[0], 0)
        code, doc = self.stop()
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["supervisor"], "unreachable")
        self.assertTrue(ownership.stop_requested(self.run_of()))
        code, doc = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0)
        self.assertTrue(doc["stop_requested"])
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        self.assertEqual(len(self.lines()), 2)
        self.assertFalse(ownership.stop_requested(self.run_of()))


class ColdBarrierTests(RunnerCase):
    def test_live_owner_blocks_and_pid_identity_mismatch_is_settled_without_signalling(self):
        plans = [[launched(self.log()), submit("blocked")], [launched(self.log()), submit("fulfilled")]]
        self.assertEqual(self.start(plans)[0], 0)
        sleeper = subprocess.Popen([sys.executable, "-I", "-S", "-c", "import time; time.sleep(60)"],
                                   start_new_session=True)
        self.addCleanup(lambda: (sleeper.kill(), sleeper.wait(timeout=DEADLINE)))
        identity = ownership.identify(sleeper.pid).to_json()
        live = ownership.write_barrier(self.body(), dict(
            ownership.new_barrier("coordinator", run_id=self.run_id(),
                                  invocation_id=str(uuid.uuid4())),
            state="launched", identity=identity))
        code, doc = self.resume(plans)
        self.assertEqual(code, 3, doc)
        self.assertEqual([item["barrier"]["id"] for item in doc["barriers"]], [live["id"]])
        self.assertIsNone(sleeper.poll())
        self.assertEqual(len(self.lines()), 1)
        self.assertEqual(len(self.entries("reservation")), 1)
        ownership.write_barrier(self.body(), dict(live, identity=dict(
            identity, start_time=identity["start_time"] - 1)))
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        self.assertIsNone(sleeper.poll())
        self.assertEqual(ownership.read_barrier(self.body(), live["id"])["settlement"]["basis"],
                         "observed-exit")


class GroupNotGoneTests(RunnerCase):
    def test_a_result_is_not_usable_while_the_recorded_group_is_not_gone(self):
        for index, group in enumerate(("unknown", "alive")):
            with self.subTest(group=group):
                body, record = f"GROUP{index}", f"public/docs/group{index}.md"
                (self.ws / record).write_text(f"group {index}\n")
                request = self.write_request(f"group{index}.json", body=body, record=record)
                name = f"group{index}"
                plans = [[launched(self.log(name)), submit("fulfilled")]]

                def survivor(*_, **__):
                    return ownership.GroupObservation(group, "injected: a surviving member was "
                                                      "not observed to end", [4242])
                with mock.patch("runtime.ownership.observe_group", side_effect=survivor), \
                        mock.patch("runtime.ownership.terminate_group", side_effect=survivor):
                    code, doc = self.start(plans, request=request)
                self.assertEqual(code, 3, doc)
                self.assertEqual(doc["execution_status"], "ownership-blocked")
                self.assertIsNone(doc["disposition"])
                [receipt] = self.entries("receipt", body)
                self.assertEqual(receipt["outcome"], "failed")
                self.assertRegex(receipt["reason"], "process group did not end")
                code, doc = self.resume(plans, body=body)
                self.assertEqual(code, 0, doc)
                self.assertEqual([line["kind"] for line in self.lines(name)],
                                 ["advance", "reconcile"])


class ErrorContractTests(RunnerCase):
    def silent_supervisor(self, path, connections):
        """A listener on the control socket that closes every connection unanswered."""
        directory = os.open(Path(path).parent, os.O_RDONLY | os.O_DIRECTORY)
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        try:
            listener.bind(f"/proc/self/fd/{directory}/{Path(path).name}")
        finally:
            os.close(directory)
        listener.listen(8)
        listener.settimeout(DEADLINE)

        def serve():
            for _ in range(connections):
                try:
                    conn, _ = listener.accept()
                except OSError:
                    return
                conn.close()
        thread = threading.Thread(target=serve)
        thread.start()

        def cleanup():
            thread.join(DEADLINE)
            listener.close()
            with contextlib.suppress(FileNotFoundError):
                os.unlink(path)
        return cleanup

    def test_unanswered_control_requests_stay_inside_the_exit_contract(self):
        self.assertEqual(self.start([[launched(self.log()), submit("blocked")]])[0], 0)
        [line] = self.lines()
        invocation = self.invocation_dir(line["invocation_id"]) / protocol.INVOCATION_FILE
        handle, evidence, worker = (self.tmp / name for name in ("handle.json", "evidence.json",
                                                                 "worker.json"))
        handle.write_text(json.dumps({"schema_version": 1, "harness": "claude"}))
        evidence.write_text("{}")
        worker.write_text(json.dumps({"schema_version": 1, "argv": ["true"]}))
        cleanup = self.silent_supervisor(Path(self.run_of().dir, protocol.CONTROL_SOCKET), 3)
        try:
            for argv in (("launch", "--request", worker), ("register", "--handle", handle),
                         ("settle", "--worker", str(uuid.uuid4()), "--evidence", evidence)):
                with self.subTest(action=argv[0]):
                    code, doc = self.cli("worker", argv[0], "--invocation", invocation, *argv[1:])
                    self.assertEqual((code, doc["outcome"]), (5, "no-response"), doc)
                    self.assertTrue(doc["reason"] and doc["next_action"])
        finally:
            cleanup()

    def test_lock_path_anomalies_stay_inside_the_exit_contract(self):
        plans = [[launched(self.log()), submit("blocked")]]
        self.assertEqual(self.start(plans)[0], 0)
        run = self.run_of()
        for path, argv in ((Path(run.dir, ownership.CONTROL_LOCK), ("stop",)),
                           (Path(run.body.dir, ownership.BODY_LOCK), ("resume",))):
            with self.subTest(command=argv[0]):
                path.unlink()
                path.mkdir(mode=0o700)
                try:
                    code, doc = self.cli(*argv, *self.identity_args(), plans=plans)
                finally:
                    path.rmdir()
                self.assertEqual((code, doc["outcome"]), (5, "unreadable-state"), doc)
                self.assertTrue(doc["reason"] and doc["next_action"])
        self.assertEqual(len(self.lines()), 1)


class WorkerTests(RunnerCase):
    def evidence(self, worker, **changes):
        doc = {"schema_version": 1, "worker": worker, "harness": "claude", "handle": "agent-7",
               "terminal_status": "completed", "observed_by": "Claude TaskOutput for agent-7",
               "observation": "status: completed", **changes}
        path = self.tmp / f"evidence {uuid.uuid4().hex}.json"
        path.write_text(json.dumps(doc))
        return path

    def test_native_worker_blocks_until_terminal_evidence(self):
        native = self.log("native")
        plans = [[launched(self.log()), {"do": "native", "harness": "claude", "handle": "agent-7",
                                         "log": native}, submit()],
                 [launched(self.log()), submit("fulfilled")]]
        code, doc = self.start(plans)
        self.assertEqual(code, 3, doc)
        self.assertEqual((doc["execution_status"], doc["disposition"]), ("ownership-blocked", "continue"))
        [record] = self.lines("native")
        self.assertEqual(record["reserve"][0], 0, record)
        self.assertEqual(record["attach"][0], 0, record)
        worker = record["worker"]
        self.assertEqual([item["barrier"]["id"] for item in doc["barriers"]], [worker])
        self.assertIn("worker settle", doc["barriers"][0]["required"])
        self.assertEqual(self.resume(plans)[0], 3)
        self.assertEqual(len(self.lines()), 1)
        invocation = self.invocation_dir(record["invocation_id"]) / protocol.INVOCATION_FILE
        done = self.tmp / "done.txt"
        done.write_text("done\n")
        for bad in (done, self.evidence(worker, terminal_status="done"),
                    self.evidence(worker, handle="agent-8")):
            with self.subTest(evidence=bad.name):
                code, doc = self.cli("worker", "settle", "--invocation", invocation, "--worker",
                                     worker, "--evidence", bad)
                self.assertEqual(code, 2, doc)
        code, doc = self.cli("worker", "settle", "--invocation", invocation, "--worker", worker,
                             "--evidence", self.evidence(worker))
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["outcome"], "settled")
        code, doc = self.resume(plans)
        self.assertEqual(code, 0, doc)
        self.assertEqual(doc["disposition"], "fulfilled")
        self.assertEqual(len(self.lines()), 2)

    def test_inspect_reports_a_fresh_next_action_once_a_handle_is_settled(self):
        """The stored next action named a handle that is now settled; it must not be replayed."""
        native = self.log("native")
        plans = [[launched(self.log()), {"do": "native", "harness": "claude", "handle": "agent-7",
                                         "log": native}, submit()],
                 [launched(self.log()), submit("fulfilled")]]
        code, doc = self.start(plans)
        self.assertEqual(code, 3, doc)
        [record] = self.lines("native")
        worker = record["worker"]
        invocation = self.invocation_dir(record["invocation_id"]) / protocol.INVOCATION_FILE
        code, blocked = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0, blocked)
        self.assertEqual([item["barrier"]["id"] for item in blocked["barriers"]], [worker])
        self.assertIn("worker settle", blocked["next_action"])
        code, doc = self.cli("worker", "settle", "--invocation", invocation, "--worker", worker,
                             "--evidence", self.evidence(worker))
        self.assertEqual(code, 0, doc)
        code, settled = self.cli("inspect", "--workspace", self.ws, "--body", "HELP", "--json")
        self.assertEqual(code, 0, settled)
        self.assertEqual(settled["barriers"], [])
        self.assertNotIn("worker settle", settled["next_action"])
        self.assertNotEqual(settled["next_action"], blocked["next_action"])
        self.assertIn("resume", " ".join(settled["next_command"] or []))

    def stopped_segment(self, reason: str):
        """A Segment over a committed run with a durable stop, and its active invocation.

        The guards under test refuse at the control handler, before any gate. A
        live coordinator cannot exercise them: the supervisor terminates its
        attempt as soon as it observes a durable stop, so the window in which a
        running coordinator could call is a race, not a testable state. Nothing
        is launched here and no socket is bound.
        """
        self.assertEqual(self.start([[launched(self.log()), submit("fulfilled")]])[0], 0)
        invocation_id = self.entries("reservation")[0]["invocation_id"]
        segment = supervisor.Segment(body=self.body(), run=self.run_of(),
                                     adapter=FixtureAdapter([[]]), command="start",
                                     program=PROGRAM)
        segment._active = lambda wanted: mock.Mock(deadline=time.monotonic() + 60)
        ownership.request_stop(self.run_of(), reason)
        return segment, invocation_id

    def test_managed_worker_launch_is_refused_after_a_stop(self):
        """No new managed worker is dispatched after an acknowledged stop."""
        segment, invocation_id = self.stopped_segment("Stop recorded before the worker call")
        before = len(ownership.list_barriers(self.body()))
        response = segment.handle({
            "schema_version": 1, "op": "worker-launch", "invocation_id": invocation_id, "env": {},
            "request": {"schema_version": 1, "argv": [sys.executable, "-c", "pass"],
                        "cwd": str(self.ws)}})
        self.assertFalse(response["ok"], response)
        self.assertEqual(response["error"], "rejected")
        self.assertRegex(response["reason"], "stop was requested")
        self.assertEqual(len(ownership.list_barriers(self.body())), before)

    def test_native_reservation_is_refused_after_a_stop(self):
        """No new native handle is reserved after an acknowledged stop."""
        segment, invocation_id = self.stopped_segment("Stop recorded before the reservation")
        before = len(ownership.list_barriers(self.body()))
        response = segment.handle({"schema_version": 1, "op": "worker-register",
                                   "invocation_id": invocation_id,
                                   "handle": {"schema_version": 1, "harness": "claude",
                                              "description": "Native worker"}})
        self.assertFalse(response["ok"], response)
        self.assertEqual(response["error"], "rejected")
        self.assertRegex(response["reason"], "stop was requested")
        self.assertEqual(len(ownership.list_barriers(self.body())), before)

    def worker_request(self, plan):
        path = self.tmp / f"worker {uuid.uuid4().hex}.json"
        path.write_text(json.dumps({"schema_version": 1, "cwd": str(self.ws),
                                    "argv": [sys.executable, "-B", str(CHILD), "-", json.dumps(plan)]}))
        return path

    def test_managed_worker_is_supervised_and_settled(self):
        effect = self.tmp / "worker effect"
        request = self.worker_request([{"do": "write", "path": str(effect), "text": "worker ran"}])
        log = self.log("managed")
        code, doc = self.start([[launched(self.log()),
                                 {"do": "cli", "log": log, "args": ["worker", "launch", "--invocation",
                                                                    "{invocation}", "--request",
                                                                    str(request)]},
                                 submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        [entry] = self.lines("managed")
        self.assertEqual(entry["returncode"], 0, entry)
        output = entry["output"]
        self.assertEqual((output["outcome"], output["returncode"]), ("worker-exited", 0))
        self.assertEqual(effect.read_text(), "worker ran")
        barrier = ownership.read_barrier(self.body(), output["worker"])
        self.assertEqual((barrier["type"], barrier["settlement"]["basis"]),
                         ("managed-worker", "observed-exit"))
        self.assertEqual(barrier["deadline"]["grace_seconds"], self.LIMITS["grace_seconds"])
        coordinator = ownership.read_barrier(self.body(), entry["invocation_id"])
        self.assertGreaterEqual(coordinator["deadline"]["monotonic"], barrier["deadline"]["monotonic"])
        self.assertTrue(Path(output["stdout"]).is_relative_to(self.invocation_dir(entry["invocation_id"])))

    def test_running_managed_worker_is_terminated_when_its_coordinator_returns(self):
        pidfile = self.tmp / "worker.pid"
        request = self.worker_request([{"do": "pid", "path": str(pidfile)},
                                       {"do": "sleep", "seconds": 30}])
        code, doc = self.start([[launched(self.log()),
                                 {"do": "cli-spawn", "args": ["worker", "launch", "--invocation",
                                                              "{invocation}", "--request",
                                                              str(request)]},
                                 {"do": "wait-file", "path": str(pidfile)}, submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        self.assertTrue(gone(int(pidfile.read_text())))
        [barrier] = [doc for doc in ownership.list_barriers(self.body())
                     if doc["type"] == "managed-worker"]
        self.assertEqual(barrier["settlement"]["basis"], "observed-exit")


class PreflightCliTests(RunnerCase):
    def test_codex_and_claude_fail_preflight_without_an_adapter(self):
        for backend, execution in (("codex", self.request_doc()["execution"]), ("claude", CLAUDE)):
            with self.subTest(backend=backend):
                path = self.write_request(f"{backend}.json", execution=execution)
                code, doc = self.cli("start", "--request", path)
                self.assertEqual(code, 2, doc)
                self.assertIn("adapter not yet available", doc["reason"])
        self.assertFalse((self.ws / ".git/weforge").exists())

    def test_invalid_requests_exit_2_before_anything_is_created(self):
        malformed = self.tmp / "malformed.json"
        malformed.write_text("{")
        unknown = self.tmp / "unknown.json"
        unknown.write_text(json.dumps(dict(self.request_doc(), output_path="/tmp/x")))
        zero = self.write_request("zero.json", limits={"max_invocations": 0})
        for path in (self.tmp / "missing.json", malformed, unknown, zero):
            with self.subTest(path=path.name):
                code, doc = self.cli("start", "--request", path, plans=[[submit()]])
                self.assertEqual((code, doc["outcome"]), (2, "invalid-input"), doc)
        self.assertFalse((self.ws / ".git/weforge").exists())

    def test_resume_execution_override_changes_backend_but_not_limits(self):
        plans = [[launched(self.log()), submit("blocked")], [launched(self.log()), submit("fulfilled")]]
        self.assertEqual(self.start(plans)[0], 0)
        bad = self.tmp / "bad execution.json"
        bad.write_text(json.dumps(dict(CLAUDE, limits={"max_invocations": 99})))
        self.assertEqual(self.resume(plans, "--execution", bad)[0], 2)
        good = self.tmp / "execution.json"
        good.write_text(json.dumps(CLAUDE))
        code, doc = self.resume(plans, "--execution", good)
        self.assertEqual(code, 0, doc)
        self.assertEqual([(line["backend"], line["model"]) for line in self.lines()],
                         [("codex", "gpt-5.5"), ("claude", "claude-opus-4-7")])
        self.assertEqual(state.read_execution(self.run_of()), protocol.validate_execution(CLAUDE))
        self.assertEqual(state.read_request(self.run_of())["limits"]["max_invocations"], 8)


if __name__ == "__main__":
    unittest.main()
