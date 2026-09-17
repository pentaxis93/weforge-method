#!/usr/bin/env python3
"""Fixture coordinator and managed worker for runner tests.

argv: INVOCATION.json (or "-" for a managed worker) and a JSON plan, a list of
steps run in order. Steps only touch paths supplied by the test, the owning
record named by the invocation, and the runner's control socket.
"""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))
from runtime import control, recovery  # noqa: E402

BIN = ROOT / "bin" / "weforge-run"
DEADLINE = 15.0


def append(path, doc):
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
    try:
        os.write(fd, (json.dumps(doc) + "\n").encode())
    finally:
        os.close(fd)


def write_atomic(path, text):
    temp = f"{path}.{os.getpid()}.tmp"
    Path(temp).write_text(text)
    os.rename(temp, path)


def wait_file(path):
    deadline = time.monotonic() + DEADLINE
    while not os.path.exists(path):
        if time.monotonic() > deadline:
            sys.exit(f"fixture: {path} never appeared")
        time.sleep(0.005)


class Child:
    def __init__(self, invocation_path):
        self.path = invocation_path
        self.inv = {} if invocation_path == "-" else json.loads(Path(invocation_path).read_text())

    def identity(self):
        fields = Path(f"/proc/{os.getpid()}/stat").read_text().rsplit(")", 1)[1].split()
        return {"pid": os.getpid(), "pgid": int(fields[2]), "sid": int(fields[3]),
                "start_time": int(fields[19])}

    def base(self, tag):
        inv = self.inv
        return {"tag": tag, **self.identity(), "mono": time.monotonic(),
                "invocation_id": inv.get("invocation_id"), "kind": inv.get("attempt_kind"),
                "answers": inv.get("answers"),
                "used_invocations": inv.get("allowance", {}).get("used_invocations"),
                "prior_receipt": inv.get("prior", {}).get("receipt"),
                "prior_invocation": inv.get("prior", {}).get("invocation"),
                "assignment": inv.get("assignment"),
                "backend": inv.get("execution", {}).get("backend"),
                "model": inv.get("execution", {}).get("model")}

    def ask(self, message):
        return control.request(self.inv["control_socket"], dict(message, schema_version=1),
                               timeout=DEADLINE)

    def argv(self, args):
        return [arg.replace("{invocation}", self.path) for arg in args]

    def run_cli(self, args):
        completed = subprocess.run([sys.executable, str(BIN), *self.argv(args)],
                                   capture_output=True, text=True, timeout=60)
        try:
            output = json.loads(completed.stdout)
        except ValueError:
            output = completed.stdout
        return completed.returncode, output, completed.stderr

    def result(self, step):
        inv = self.inv
        record = Path(inv["workspace"], inv["record"]).read_bytes()
        doc = {"schema_version": inv.get("protocol_version", 1), "run_id": inv["run_id"], "invocation_id": inv["invocation_id"],
               "workspace": inv["workspace"], "body": inv["body"],
               "checkpoint": {"id": f"fixture-{inv['invocation_id'][:8]}", "phase": "returned",
                              "record": inv["record"],
                              "sha256": step.get("checkpoint_sha")
                              or hashlib.sha256(record).hexdigest()},
               "disposition": step["disposition"],
               "reason": step.get("reason", f"Fixture returned {step['disposition']}"),
               "next_action": step.get("next_action", "Fixture next action"),
               "evidence": [], "questions": step.get("questions", [])}
        doc.update(step.get("changes", {}))
        return doc

    # Steps -------------------------------------------------------------------

    def step_log(self, step):
        append(step["path"], self.base(step.get("tag", "launch")))

    def step_check_barrier(self, step):
        path = Path(self.inv["operational_dir"], "barriers", f"{self.inv['invocation_id']}.json")
        barrier = json.loads(path.read_text())
        identity = barrier["identity"] or {}
        append(step["path"], dict(self.base("barrier"), barrier_state=barrier["state"],
                                  barrier_pid=identity.get("pid"),
                                  barrier_start_time=identity.get("start_time"),
                                  barrier_deadline=barrier.get("deadline")))

    def step_submit(self, step):
        result = self.result(step)
        response = self.ask({"op": "submit", "invocation_id": result["invocation_id"],
                             "result": result})
        if "log" in step:
            append(step["log"], dict(self.base(step.get("tag", "submit")), response=response))
        elif not response.get("ok"):
            sys.stderr.write(json.dumps(response) + "\n")
            sys.exit(9)

    def step_verify(self, step):
        response = self.ask({"op": "verify",
                             "invocation_id": step.get("invocation_id", self.inv["invocation_id"])})
        append(step["log"], dict(self.base(step.get("tag", "verify")), response=response))

    def step_effect(self, step):
        """An observable append-only external effect, following the assignment.

        A coordinator given any assignment but the runner's reconciliation template
        performs the effect (so a blind retry repeats it). Under the template it only
        reads the effect evidence of the prior attempt and records it in the owning
        record through the "method", never performing the effect.
        """
        inv = self.inv
        if inv["assignment"]["work"] != recovery.RECONCILE_WORK:
            append(step["path"], {"invocation_id": inv["invocation_id"], "effect": "published"})
            return
        prior = json.loads(Path(inv["prior"]["invocation"], "invocation.json").read_text())
        path = Path(step["path"])
        effects = ([json.loads(line) for line in path.read_text().splitlines()]
                   if path.exists() else [])
        append(step["log"], dict(self.base("reconcile"), prior_kind=prior["attempt_kind"],
                                 prior_invocation_id=prior["invocation_id"], effects=effects))
        with open(Path(inv["workspace"], inv["record"]), "a") as handle:
            handle.write(f"Reconciled {len(effects)} observed effect(s) after "
                         f"{prior['invocation_id']}\n")

    def step_record(self, step):
        with open(Path(self.inv["workspace"], self.inv["record"]), "a") as handle:
            handle.write(step["append"])

    def step_fifo(self, step):
        with open(step["path"], "rb") as handle:
            handle.read()

    def step_grandchild(self, step):
        code = ("import os, signal, sys, time\n"
                + ("signal.signal(signal.SIGTERM, signal.SIG_IGN)\n" if step.get("ignore_term")
                   else "")
                + "open(sys.argv[1] + '.tmp', 'w').write(str(os.getpid()))\n"
                + "os.rename(sys.argv[1] + '.tmp', sys.argv[1])\n"
                + "time.sleep(60)\n")
        subprocess.Popen([sys.executable, "-I", "-S", "-c", code, step["pidfile"]],
                         stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)
        wait_file(step["pidfile"])

    def step_wait_file(self, step):
        wait_file(step["path"])

    def step_pid(self, step):
        write_atomic(step["path"], str(os.getpid()))

    def step_write(self, step):
        write_atomic(step["path"], step["text"])

    def step_stdout(self, step):
        remaining, chunk = step["bytes"], b"x" * 65536
        while remaining:
            count = min(remaining, len(chunk))
            sys.stdout.buffer.write(chunk[:count])
            remaining -= count
        sys.stdout.flush()

    def step_stderr(self, step):
        sys.stderr.write(step["text"])
        sys.stderr.flush()

    def step_ignore_term(self, step):
        signal.signal(signal.SIGTERM, signal.SIG_IGN)

    def step_sleep(self, step):
        time.sleep(step["seconds"])

    def step_exit(self, step):
        sys.stdout.flush()
        os._exit(step["code"])

    def step_cli(self, step):
        returncode, output, stderr = self.run_cli(step["args"])
        append(step["log"], dict(self.base(step.get("tag", "cli")), returncode=returncode,
                                 output=output, stderr=stderr))

    def step_cli_spawn(self, step):
        subprocess.Popen([sys.executable, str(BIN), *self.argv(step["args"])],
                         stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)

    def step_native(self, step):
        directory = Path(step["log"]).parent
        reserve = directory / f"handle-{os.getpid()}-reserve.json"
        reserve.write_text(json.dumps({"schema_version": 1, "harness": step["harness"],
                                       "description": "Fixture native worker"}))
        code, first, _ = self.run_cli(["worker", "register", "--invocation", self.path,
                                       "--handle", str(reserve)])
        worker = first.get("worker") if isinstance(first, dict) else None
        attach = directory / f"handle-{os.getpid()}-attach.json"
        attach.write_text(json.dumps({"schema_version": 1, "worker": worker,
                                      "harness": step["harness"], "handle": step["handle"]}))
        code2, second, _ = self.run_cli(["worker", "register", "--invocation", self.path,
                                         "--handle", str(attach)])
        append(step["log"], dict(self.base("native"), worker=worker, reserve=[code, first],
                                 attach=[code2, second]))


def main():
    child = Child(sys.argv[1])
    for step in json.loads(sys.argv[2]):
        getattr(child, "step_" + step["do"].replace("-", "_"))(step)


if __name__ == "__main__":
    main()
