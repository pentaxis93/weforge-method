#!/usr/bin/env python3
"""Run the runner front-end in its own process with an injected FixtureAdapter.

argv: CONFIG_JSON ({"plans": [...], "program": PATH, "pause": {...}}) followed by runner
arguments. `pause` ({"index", "marker", "fifo"}) holds the supervisor inside its
before-launch hook at the invocation with that ordinal: it writes the marker file and
then blocks reading the FIFO, so a test can observe the run between two attempts.
"""
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[2]), str(HERE)]

from adapter import FixtureAdapter  # noqa: E402
from runtime import cli  # noqa: E402

config = json.loads(sys.argv[1])
adapter = FixtureAdapter(config["plans"])
hooks = {}
pause = config.get("pause")
if pause:
    def before_launch(invocation):
        if invocation.data()["allowance"]["used_invocations"] == pause["index"]:
            Path(pause["marker"]).write_text("paused\n")
            with open(pause["fifo"], "rb") as handle:
                handle.read()
    hooks["before_launch"] = before_launch
raise SystemExit(cli.main(sys.argv[2:], program=config.get("program", "weforge-run"),
                          adapters={"codex": adapter, "claude": adapter}, hooks=hooks))
