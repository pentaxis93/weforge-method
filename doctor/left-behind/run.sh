#!/bin/sh
# Doctor check: nothing merged is left behind in the city or a rig.
#
# Runs the close sweep's dry run (`weforge-close sweep --dry-run`) and reads
# its lines; see doctor/left-behind/help.md.
#
# Exit 0 = nothing left behind, 1 = Warning (the sweep only lists something),
# 2 = Error (the sweep would remove, close, record or move something, litter
# shows in a checkout, the sweep failed, or it did not finish in its time).
# First line of stdout = the count of each; remaining lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
# The dry run's time, in seconds: under `gc doctor`'s default budget of a
# minute, with room to read what it printed. A caller that gives the check
# longer gives the sweep longer with WEFORGE_LEFT_BEHIND_WITHIN.
within=${WEFORGE_LEFT_BEHIND_WITHIN:-50}
# Standard error is read with the lines it counts. The program's errors begin
# `close sweep:`, a prefix the counts below do not name; keep it so. Bounded,
# the sweep says on `reading:` lines what it reads as it begins each step and
# each build, cuts its store reads at its time, and stops there saying what it
# was reading. `timeout` is the backstop, a few seconds later, for a call the
# sweep does not bound; its trace's last line says where it was.
lines=$(WEFORGE_CLOSE_WITHIN=$within timeout $((within + 5)) \
    weforge-close sweep --dry-run --city "$city" 2>&1)
status=$?
said=$(printf '%s\n' "$lines" | grep -v '^reading:')
out=$(printf '%s\n' "$lines" | grep '^close sweep: out of time after ' | tail -n 1)
if [ "$status" -eq 124 ] || [ -n "$out" ]; then
    reading=$(printf '%s\n' "$lines" | grep '^reading:' | tail -n 1)
    echo "weforge-close sweep --dry-run did not finish within ${within}s for $city; it was reading ${reading#reading: } (give it longer with WEFORGE_LEFT_BEHIND_WITHIN and --check-timeout)"
    exit 2
fi
if [ "$status" -ne 0 ]; then
    echo "weforge-close sweep --dry-run failed for $city"
    [ -z "$said" ] || printf '%s\n' "$said"
    exit 2
fi
lines=$said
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
