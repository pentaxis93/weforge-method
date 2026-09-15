#!/usr/bin/env python3
"""Run the runner front-end in its own process with an injected FixtureAdapter.

argv: CONFIG_JSON ({"plans": [...], "program": PATH}) followed by runner arguments.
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
raise SystemExit(cli.main(sys.argv[2:], program=config.get("program", "weforge-run"),
                          adapters={"codex": adapter, "claude": adapter}))
