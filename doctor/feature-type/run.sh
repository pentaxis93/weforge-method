#!/bin/sh
# Doctor check: no scope of the city holds a bead of type feature.
#
# Exit 0 = OK, 1 = Warning. It informs and never holds an upgrade, so a check
# that cannot run is a warning too. First line of stdout = message; remaining
# lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
lines=$(weforge-settings feature-type --city "$city" 2>&1)
status=$?
case $status in
0) [ -n "$lines" ] || lines="no scope holds a bead of type feature" ;;
1) ;;
*) echo "weforge-settings feature-type could not run" ;;
esac
[ -z "$lines" ] || printf '%s\n' "$lines"
[ "$status" -eq 0 ] && exit 0
exit 1
