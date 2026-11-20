#!/bin/sh
# Exit 0 = level, 1 = warning, 2 = failure.
# The command's first line counts each; remaining lines name the findings.
set -u
exec weforge-policy check --city "${GC_CITY_PATH:?GC_CITY_PATH is not set}"
