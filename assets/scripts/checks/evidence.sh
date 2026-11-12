#!/bin/sh
# The dispatcher supplies the iteration; the checker resolves its helper root.
exec weforge-evidence-check --bead "$GC_BEAD_ID"
