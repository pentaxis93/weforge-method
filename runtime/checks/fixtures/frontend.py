#!/usr/bin/env python3
"""Run the runner front-end in its own process with an injected FixtureAdapter.

argv: CONFIG_JSON ({"plans": [...], "program": PATH, "pause": {...}, "pauses": {...}})
followed by runner arguments. `pause` ({"index", "marker", "fifo"}) holds the supervisor
inside its before-launch hook at the invocation with that ordinal: it writes the marker
file and then blocks reading the FIFO, so a test can observe the run between two attempts.

`pauses` maps a front-end point to {"marker", "fifo"} and holds the front-end there the
same way, so a test can signal it at that point: `before_fork`, `after_fork` and
`before_emit` are runner hooks; `exit` is this executable's own exit boundary, after
the runner returned its exit code and before the process exits. Like `bin/weforge-run`,
this front-end is an executable exit boundary.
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
    prepared = 0

    def before_launch(invocation):
        # The public v2 invocation has no allowance ordinal.  Count launches in
        # this fixture process solely to place the test gate.
        global prepared
        if prepared == pause["index"]:
            Path(pause["marker"]).write_text("paused\n")
            with open(pause["fifo"], "rb") as handle:
                handle.read()
        prepared += 1
    hooks["before_launch"] = before_launch


def hold(point):
    Path(point["marker"]).write_text("paused\n")
    with open(point["fifo"], "rb") as handle:
        handle.read()


pauses = config.get("pauses", {})
for name in ("before_fork", "after_fork", "before_emit"):
    if name in pauses:
        hooks[name] = lambda _value, point=pauses[name]: hold(point)
code = cli.main(sys.argv[2:], program=config.get("program", "weforge-run"),
                adapters={"codex": adapter, "claude": adapter}, hooks=hooks, exit_boundary=True)
if "exit" in pauses:
    hold(pauses["exit"])
raise SystemExit(code)
