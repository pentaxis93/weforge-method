#!/bin/sh
# Doctor check: nothing ran in the last day that the city's policy did not let
# through.
#
# Runs the policy audit over the last day (`weforge-policy audit --since 1d`)
# and reads its lines; see doctor/policy-audit/help.md. The audit itself exits 0
# whatever it finds, so this check reads its findings.
#
# Exit 0 = no findings, 1 = Warning (one or more findings), 2 = Error (the audit
# failed). First line of stdout = the audit's count line; remaining lines = the
# findings.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
if ! lines=$(weforge-policy audit --since 1d --city "$city" 2>&1); then
    echo "weforge-policy audit failed for $city"
    [ -z "$lines" ] || printf '%s\n' "$lines"
    exit 2
fi
# The count line is the audit's last. In a city with no policy the audit prints
# one line saying so and counts nothing; that line is the first line, and there
# are no findings.
count=$(printf '%s\n' "$lines" | grep '^audit: ' | tail -n 1)
if [ -n "$count" ]; then
    printf '%s\n' "$count"
else
    printf '%s\n' "$lines" | head -n 1
fi
findings=$(printf '%s\n' "$lines" | grep '^finding: ')
if [ -n "$findings" ]; then
    printf '%s\n' "$findings"
    exit 1
fi
exit 0
