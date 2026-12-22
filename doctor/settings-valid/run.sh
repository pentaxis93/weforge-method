#!/bin/sh
# Doctor check: the city's weforge.toml, where it has one, is valid.
#
# Exit 0 = OK, 2 = Error. First line of stdout = message; remaining lines =
# details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
lines=$(weforge-settings check --city "$city" 2>&1)
status=$?
case $status in
0) echo "weforge.toml is valid or absent"
    exit 0 ;;
1) echo "weforge.toml is invalid: no setting in it holds" ;;
*) echo "weforge-settings check could not run" ;;
esac
[ -z "$lines" ] || printf '%s\n' "$lines"
exit 2
