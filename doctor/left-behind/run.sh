#!/bin/sh
# Doctor check: nothing merged is left behind in the city or a rig.
#
# Runs the close sweep's dry run (`weforge-close sweep --dry-run`) and reads
# its lines; see doctor/left-behind/help.md.
#
# Exit 0 = nothing left behind, 1 = Warning (the sweep only lists something),
# 2 = Error (the sweep would remove, close, record or move something, litter
# shows in a checkout, or the sweep failed). First line of stdout = the count
# of each; remaining lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
# Standard error is read with the lines it counts. The program's errors begin
# `close sweep:`, a prefix the counts below do not name; keep it so.
if ! lines=$(weforge-close sweep --dry-run --city "$city" 2>&1); then
    echo "weforge-close sweep --dry-run failed for $city"
    [ -z "$lines" ] || printf '%s\n' "$lines"
    exit 2
fi
count() {
    printf '%s\n' "$lines" | grep -c "^$1:"
}
remove=$(count would-remove)
close=$(count would-close)
record=$(count would-record)
move=$(count would-move)
untracked=$(count untracked)
left=$(count left)
echo "$remove would-remove, $close would-close, $record would-record, $move would-move, $untracked untracked, $left left"
printf '%s\n' "$lines" | grep -E '^(would-remove|would-close|would-record|would-move|untracked|left):'
if [ $((remove + close + record + move + untracked)) -gt 0 ]; then
    exit 2
fi
if [ "$left" -gt 0 ]; then
    exit 1
fi
exit 0
