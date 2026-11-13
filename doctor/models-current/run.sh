#!/bin/sh
# Exit 0 = level, 1 = warning, 2 = nothing readable or invalid input.
# The command's first line counts each kind; remaining lines give details.
set -u
exec weforge-capacity models --city "${GC_CITY_PATH:?GC_CITY_PATH is not set}"
