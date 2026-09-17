"""Test adapter explicitly injected by runner tests (never loaded by the runner).

Each runner call receives one selected stage.  The fixture deliberately does
not infer a later stage from old allowance accounting; callers provide the
single plan to execute for that call.
"""
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from runtime import protocol  # noqa: E402
from runtime.supervisor import (AdapterError, Capabilities, HarnessObservation,  # noqa: E402
                                LaunchSpec)

CHILD = HERE / "child.py"


class FixtureAdapter:
    def __init__(self, plans, *, preflight_error=None, reported_model=None):
        self.plans = list(plans)
        self.prepared = 0
        self.preflight_error = preflight_error
        self.reported_model = reported_model

    def preflight(self, execution):
        if self.preflight_error:
            raise AdapterError(self.preflight_error)
        return Capabilities(backend=execution["backend"])

    def prepare(self, invocation):
        index = min(self.prepared, len(self.plans) - 1)
        self.prepared += 1
        plan = self.plans[min(index, len(self.plans) - 1)]
        path = Path(invocation.invocation_dir, protocol.INVOCATION_FILE)
        return LaunchSpec(argv=(sys.executable, "-B", str(CHILD), str(path), json.dumps(plan)),
                          stdin_bytes=b"fixture prompt\n", cwd=invocation.workspace,
                          env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))

    def observe(self, events, returncode):
        return HarnessObservation(session_id=f"fixture-{returncode}",
                                  reported_model=self.reported_model)
