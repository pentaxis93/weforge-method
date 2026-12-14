#!/bin/sh
# Render the six prompts of a running city from its delivered pack. It reads
# the city and changes nothing. Usage:
#   render-live.sh <city> <rig> <empty private directory>
# A rendered prompt of a live city holds a person's own pack's text: keep the
# directory private, paste nothing from it, and remove it after the check.
set -eu
CITY=$1
RIG=$2
O=$3
mkdir -p "$O"
chmod 700 "$O"
failed=0
for agent in mayor liaison weforge-method.hand weforge-method.hand-codex \
    "$RIG/weforge-method.hand" "$RIG/weforge-method.hand-codex"; do
    name=$(printf %s "$agent" | tr / _)
    gc --city "$CITY" prime --strict "$agent" > "$O/$name.out" 2> "$O/$name.err" ||
        { echo "$agent: gc prime --strict exited $?"; failed=1; }
done
[ "$failed" = 0 ] || { echo "not every prompt rendered"; exit 1; }
echo "rendered six prompts into $O; the rig is $RIG"
