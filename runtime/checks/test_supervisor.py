"""Real-process regression coverage for protocol-2 stage supervision."""
import contextlib
import errno
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import unittest
from unittest import mock

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "fixtures"))
from test_runtime import CheckoutCase, RECORD  # noqa: E402
from test_ownership import DEADLINE, wait_until  # noqa: E402
from adapter import FixtureAdapter  # noqa: E402
from runtime import cli, dispatch, ownership, state  # noqa: E402

PROGRAM = "/opt/weforge dist/bin/weforge-run"
FRONTEND = HERE / "fixtures/frontend.py"
CLAUDE = {"backend": "claude", "model": "fixture-claude", "effort": "high",
          "permissions": {"permission_mode": "acceptEdits"}}


def launched(log, tag="launch"):
    return {"do": "log", "path": log, "tag": tag}


def submit(disposition="continue", **fields):
    return {"do": "submit", "disposition": disposition, **fields}


class RunnerCase(CheckoutCase):
    """A v2 run fixture with one caller-selected stage per public command."""

    def setUp(self):
        super().setUp()
        self.logs = self.tmp / "logs"
        self.logs.mkdir()
        self.config = self.tmp / "routing.json"
        self.config.write_text(json.dumps({
            "schema_version": 5,
            "long_running_coordinator": {"harness": "claude", "model": "claude-opus-5[1m]", "effort": "high"},
            "harness_permissions": {
                "codex": {"sandbox": "workspace-write", "approval": "never"},
                "claude": {"permission_mode": "acceptEdits"},
            },
            "models": {
                "mechanical": {"harness": "codex", "model": "fixture-codex"},
                "focused": {"harness": "codex", "model": "fixture-codex"},
                "general": {"harness": "claude", "model": "fixture-claude"},
                "advanced": {"harness": "claude", "model": "fixture-claude"},
            },
        }))
        # A RunnerCase creates its own coordinator/run.  Keep a parent stage's
        # ambient identity out of that fixture while dedicated tests provide
        # their own worker/stage contexts explicitly.
        environment = dict(os.environ, WEFORGE_ROUTING_CONFIG=str(self.config))
        environment.pop("WEFORGE_INVOCATION", None)
        environment.pop("WEFORGE_ROLE", None)
        self.route_env = mock.patch.dict(os.environ, environment, clear=True)
        self.route_env.start()
        self.addCleanup(self.route_env.stop)
        self.request_path = self.write_request()
        self.addCleanup(self.quiesce)

    def discovery(self):
        code, doc = self.cli("discover", "--workspace", self.ws, "--record", RECORD, "--json")
        self.assertEqual(code, 0, doc)
        return doc

    def stage(self, basis, *, category="implementation", assignment=None, **changes):
        doc = {
            "practice": "fixture",
            "entry": {"text": "Execute the concrete fixture stage."},
            "assignment": assignment or {"work": "Advance FIX-1", "return_condition": "Fixture recorded"},
            "context": {},
            "route": {"schema_version": 4,
                      "tier": "general" if category == "implementation" else "advanced",
                      "effort": "high", "reason": "Fixture stage is concrete",
                      "config_sha256": dispatch.read_menu().digest},
            "basis": basis,
        }
        doc.update(changes)
        return doc

    def request_doc(self, **changes):
        doc = {
            "schema_version": 2, "workspace": str(self.ws), "record": RECORD, "unit": "FIX-1",
            "authority": {"request": "Ship fixture", "endpoint": "Verified fixture shipping"},
            "stage": self.stage(self.discovery()["stage_basis"]),
        }
        doc.update(changes)
        return doc

    def write_request(self, name="request.json", **changes):
        path = self.tmp / name
        path.write_text(json.dumps(self.request_doc(**changes)))
        return path

    def write_stage(self, basis, name="stage.json", **changes):
        path = self.tmp / name
        path.write_text(json.dumps(self.stage(basis, **changes)))
        return path

    def log(self, name="launches"):
        return str(self.logs / f"{name}.jsonl")

    def lines(self, name="launches"):
        path = self.logs / f"{name}.jsonl"
        return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

    def cli(self, *argv, plans=None, hooks=None):
        adapters = {} if plans is None else {"codex": FixtureAdapter(plans), "claude": FixtureAdapter(plans)}
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = cli.main([str(arg) for arg in argv], program=PROGRAM, adapters=adapters, hooks=hooks)
        return code, json.loads(out.getvalue())

    def start(self, plans, request=None, hooks=None):
        return self.cli("start", "--request", request or self.request_path, plans=plans, hooks=hooks)

    def identity_args(self, body=None, run=None):
        body = body or self.body().body
        return ["--workspace", self.ws, "--body", body, "--run", run or self.run_id(body)]

    def inspect(self, body=None, run=None):
        code, doc = self.cli("inspect", *self.identity_args(body, run), "--json")
        self.assertEqual(code, 0, doc)
        return doc

    def resume(self, plans, *extra, body=None, run=None, stage=None):
        body = body or self.body().body
        run = run or self.run_id(body)
        stage = stage or self.write_stage(self.inspect(body, run)["stage_basis"], f"stage-{run}.json")
        return self.cli("resume", *self.identity_args(body, run), "--stage", stage, *extra, plans=plans)

    def stop(self, body=None, run=None):
        return self.cli("stop", *self.identity_args(body, run))

    def body(self, body=None):
        if body is not None:
            return state.lookup_body(self.checkout, body)
        return state.lookup_body(self.checkout, state.read_registry(self.checkout)[0]["body"])

    def run_id(self, body=None):
        return state.current_run_id(self.body(body))

    def run_of(self, body=None):
        body = self.body(body)
        return state.Run(body, self.run_id(body.body))

    def entries(self, kind, body=None):
        return [entry for entry in state.read_journal(self.run_of(body)) if entry["type"] == kind]

    def status(self, body=None):
        return state.read_status(self.run_of(body))

    def invocation_dir(self, invocation_id, body=None):
        return Path(self.run_of(body).dir, "invocations", invocation_id)

    def frontend(self, plans, *argv, **options):
        config = json.dumps({"plans": plans, "program": PROGRAM, **options})
        proc = subprocess.Popen([sys.executable, "-B", str(FRONTEND), config, *map(str, argv)],
                                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                text=True, env=dict(os.environ, WEFORGE_ROUTING_CONFIG=str(self.config)))
        self.addCleanup(self._reap, proc)
        return proc

    @staticmethod
    def _reap(proc):
        if proc.poll() is None:
            proc.kill()
        proc.communicate(timeout=DEADLINE)

    def finish(self, proc):
        out, err = proc.communicate(timeout=DEADLINE)
        return proc.returncode, (json.loads(out) if out.strip() else {"stderr": err})

    def fifo(self, name="gate.fifo"):
        path = self.tmp / name
        os.mkfifo(path)
        return path

    def release(self, fifo):
        end = time.monotonic() + DEADLINE
        while True:
            try:
                fd = os.open(fifo, os.O_WRONLY | os.O_NONBLOCK)
                break
            except OSError as exc:
                if exc.errno != errno.ENXIO or time.monotonic() > end:
                    raise
                time.sleep(.01)
        os.close(fd)

    def wait_launches(self, count=1, name="launches"):
        wait_until(lambda: len(self.lines(name)) >= count, what=f"{count} launch(es)")

    def quiesce(self):
        for entry in state.read_registry(self.checkout):
            body = state.lookup_body(self.checkout, entry["body"])
            run_id = state.current_run_id(body)
            if run_id:
                with contextlib.suppress(Exception):
                    ownership.request_stop(state.Run(body, run_id), "test cleanup")


class StageSupervisorTests(RunnerCase):
    def test_continue_returns_once_and_resume_uses_a_new_stage(self):
        code, first = self.start([[launched(self.log()), submit("continue")]])
        self.assertEqual(code, 0, first)
        self.assertEqual((first["launches"], first["disposition"]), (1, "continue"))
        code, second = self.resume([[launched(self.log()), submit("fulfilled")]])
        self.assertEqual(code, 0, second)
        self.assertEqual((second["launches"], second["disposition"]), (1, "fulfilled"))
        self.assertEqual(len(self.entries("reservation")), 2)

    def test_failure_returns_without_automatic_recovery(self):
        code, failed = self.start([[launched(self.log()), {"do": "exit", "code": 1}]])
        self.assertEqual(code, 5, failed)
        self.assertEqual((len(self.entries("reservation")), len(self.lines())), (1, 1))

    def test_stop_between_stages_waits_for_explicit_resume(self):
        self.assertEqual(self.start([[submit("continue")]])[0], 0)
        self.assertEqual(self.stop()[0], 0)
        self.assertTrue(self.inspect()["stop_requested"])
        self.assertEqual(self.lines(), [])
        code, resumed = self.resume([[launched(self.log()), submit("fulfilled")]])
        self.assertEqual((code, resumed["disposition"]), (0, "fulfilled"))

    def test_stop_interrupts_a_live_stage(self):
        gate = self.fifo()
        front = self.frontend([[launched(self.log()), {"do": "fifo", "path": str(gate)}, submit("fulfilled")]],
                              "start", "--request", self.request_path)
        self.wait_launches()
        self.assertEqual(self.stop()[0], 0)
        code, doc = self.finish(front)
        self.assertEqual((code, doc["outcome"]), (4, "stopped"))

    def test_progress_reports_live_route_status_elapsed_and_logs_without_polluting_stdout(self):
        gate = self.fifo("progress.fifo")
        front = self.frontend([[launched(self.log()), {"do": "fifo", "path": str(gate)},
                                submit("fulfilled")]],
                              "start", "--request", self.request_path, "--progress")
        self.wait_launches()
        time.sleep(1.1)  # leave the detached front-end waiting through one progress interval
        self.release(gate)
        stdout, stderr = front.communicate(timeout=DEADLINE)
        self.assertEqual(front.returncode, 0, stderr)
        self.assertEqual(json.loads(stdout)["disposition"], "fulfilled")
        self.assertRegex(stderr, r"route: .+; status: running; elapsed: [0-9.]+s; logs: ")
        self.assertIn(str(self.run_of().dir), stderr)

    def test_a_broken_progress_sink_cannot_break_supervision_output(self):
        class BrokenSink:
            def write(self, _text):
                raise BrokenPipeError("closed")

            def flush(self):
                raise BrokenPipeError("closed")

        with mock.patch.object(cli.sys, "stderr", BrokenSink()):
            cli._progress(type("ProgressRun", (), {"dir": "/tmp/weforge-progress"})(), "waiting")

    def test_large_output_is_captured_without_a_quota_termination(self):
        code, doc = self.start([[{"do": "stdout", "bytes": 11 * 1024 * 1024}, submit("fulfilled")]])
        self.assertEqual(code, 0, doc)
        self.assertGreater((self.invocation_dir(doc["receipt"]["invocation_id"]) / "stdout.log").stat().st_size,
                           10 * 1024 * 1024)

    def test_v1_public_start_is_refused(self):
        legacy = self.tmp / "legacy.json"
        legacy.write_text(json.dumps({"schema_version": 1}))
        code, doc = self.cli("start", "--request", legacy, plans=[[submit()]])
        self.assertEqual((code, doc["outcome"]), (2, "invalid-input"))
        self.assertIn("retired", doc["reason"])


if __name__ == "__main__":
    unittest.main()
