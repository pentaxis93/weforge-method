#!/usr/bin/env bash
# Read-only publish gate. The dispatcher supplies the iteration, not the root.
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
exec python3 - "$SCRIPT_DIR/../forge" <<'PY'
import json
import os
import subprocess
import sys


def fail(message):
    print(f"merged-check: {message}", file=sys.stderr)
    raise SystemExit(1)


def read_json(*argv):
    result = subprocess.run(argv, capture_output=True, text=True)
    if result.returncode != 0:
        fail(f"{argv[0]} exited {result.returncode}: {result.stderr[-400:]}")
    return json.loads(result.stdout)


def metadata(bead):
    # Match build-artifact-valid.sh's list-or-object show and root lookup.
    if isinstance(bead, list):
        bead = bead[0] if bead else {}
    if not isinstance(bead, dict) or not isinstance(bead.get("metadata"), dict):
        fail("bead metadata is missing or malformed")
    return bead["metadata"]


try:
    bead_id = os.environ.get("GC_BEAD_ID")
    if not bead_id:
        fail("GC_BEAD_ID is required")
    root = metadata(read_json("gc", "bd", "show", bead_id, "--json"))
    root_id = root.get("gc.root_bead_id")
    if root_id:
        if not isinstance(root_id, str):
            fail("gc.root_bead_id must be a string")
        if root_id != bead_id:
            root = metadata(read_json("gc", "bd", "show", root_id, "--json"))
    proposal = root.get("weforge.forge.propose.id")
    if not isinstance(proposal, str) or not proposal.strip():
        fail("workflow root has no recorded proposal")
    tested = root.get("weforge.publish.tested_commit")
    if not isinstance(tested, str) or not tested.strip():
        fail("workflow root has no tested commit")
    # Read the forge from the repository the merge step uses; gc runs this
    # check in the rig's checkout, which is the default.
    repository = root.get("weforge.publish.repository", ".")
    if not isinstance(repository, str) or not repository.strip():
        fail("weforge.publish.repository must be a nonempty path")
    # WEFORGE_FORGE_CMD is one executable path, never a shell command string.
    forge = os.environ.get("WEFORGE_FORGE_CMD") or sys.argv[1]
    state = read_json(forge, "--repo", repository, "state", proposal)
    if not isinstance(state, dict):
        fail("forge state must be an object")
    commit = state.get("merged_commit")
    if (state.get("status") != "merged" or state.get("head") != tested
            or not isinstance(commit, str)
            or not commit.strip() or state.get("ci") not in ("pass", "none")):
        fail("proposal is not merged at the tested head with a commit and passing or absent CI")
except (OSError, ValueError, TypeError) as exc:
    fail(str(exc))
print("proposal merged; publish gate passed")
PY
