#!/bin/sh
# Doctor check: no upgrade of the installed factory waits.
#
# Exit 0 = OK, 1 = Warning, 2 = Error. First line of stdout = message;
# remaining lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
if [ ! -L "$city/factory" ] && [ ! -e "$city/factory" ]; then
    echo "this city runs no installed factory"
    exit 0
fi
lines=$(weforge-upgrade --check 2>&1)
status=$?
case $status in
0) echo "no upgrade of the factory waits"
    exit 0 ;;
1) echo "an upgrade of the factory waits" ;;
*) echo "weforge-upgrade --check could not run"
    status=2 ;;
esac
[ -z "$lines" ] || printf '%s\n' "$lines"
exit "$status"
