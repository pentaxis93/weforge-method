#!/bin/sh
# Read-only publish gate. The dispatcher supplies the iteration, not the root.
# gc resolves a check's path against the formula, so this stays as glue.
exec weforge-merged-check "$@"
