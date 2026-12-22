#!/bin/sh
# Doctor check: the lines the city copied from the installed template still match it.
#
# Exit 0 = OK, 1 = Warning. It informs and never holds an upgrade, so a check
# that cannot run is a warning too. First line of stdout = message; remaining
# lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
lines=$(weforge-settings remainder --city "$city" 2>&1)
status=$?
case $status in
0) [ -n "$lines" ] || lines="the city's copied lines that are WeForge's match the installed template" ;;
1) ;;
*) echo "weforge-settings remainder could not run" ;;
esac
[ -z "$lines" ] || printf '%s\n' "$lines"
[ "$status" -eq 0 ] && exit 0
exit 1
