#!/bin/sh
# Doctor check: every proposal that waits for its owner can be watched, and the
# owner's word on it read.
#
# Exit 0 = OK, 1 = Warning, 2 = Error. First line of stdout = message;
# remaining lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
lines=$(weforge-wait check --city "$city" 2>&1)
status=$?
case $status in
0 | 1 | 2) [ -z "$lines" ] || printf '%s\n' "$lines" ;;
*) echo "weforge-wait check could not run"
    [ -z "$lines" ] || printf '%s\n' "$lines"
    status=2 ;;
esac
exit "$status"
