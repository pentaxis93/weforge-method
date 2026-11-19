#!/bin/sh
# Exit 0 = whole, 1 = shared-name warning, 2 = prompt or check failure.
set -u
exec weforge-own-pack check --city "${GC_CITY_PATH:?GC_CITY_PATH is not set}"
