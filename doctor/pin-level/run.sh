#!/bin/sh
# Doctor check: the city's pin is level with the pack and its installed
# programs.
#
# Runs `weforge-pin --check`, which also names each order whose override in
# city.toml sets PATH; see doctor/pin-level/help.md.
#
# Exit 0 = level, 1 = Warning (the pin or the installed programs are behind
# the head, a move is unfinished, or an order's override sets PATH), 2 = Error
# (the pin or the head could not be read). First line of stdout = the message;
# remaining lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
lines=$(weforge-pin --check --city "$city" 2>&1)
status=$?
case $status in
0) message="The pin is level with the pack" ;;
1) message="The pin or the installed programs are behind the pack" ;;
*) echo "weforge-pin --check could not read the pin or the head"
    [ -z "$lines" ] || printf '%s\n' "$lines"
    exit 2 ;;
esac
# `weforge-pin --check` names each order whose override sets PATH on a line of
# its own; they do not change its status, so a warning is raised for them here.
if printf '%s\n' "$lines" | grep -q '^override: '; then
    message="$message; an order's override sets PATH"
    [ "$status" -ne 0 ] || status=1
fi
echo "$message"
[ -z "$lines" ] || printf '%s\n' "$lines"
exit "$status"
