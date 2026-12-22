#!/bin/sh
# Doctor check: every template the city and its own packs define is called.
#
# Exit 0 = OK, 1 = Warning. It informs and never holds an upgrade, so a check
# that cannot run is a warning too. First line of stdout = message; remaining
# lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
lines=$(weforge-settings template-names --city "$city" 2>&1)
status=$?
case $status in
0) [ -n "$lines" ] || lines="every template the city and its packs define is called" ;;
1) ;;
*) echo "weforge-settings template-names could not run" ;;
esac
[ -z "$lines" ] || printf '%s\n' "$lines"
[ "$status" -eq 0 ] && exit 0
exit 1
