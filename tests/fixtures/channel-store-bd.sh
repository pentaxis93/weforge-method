#!/bin/sh
{ pwd; echo "BEADS_DIR=$BEADS_DIR"; echo "ACTOR=$BEADS_ACTOR"; for a in "$@"; do echo "arg:$a"; done; echo --; } >> "$STUB_LOG"
cat "$STUB_REPLY"
