#!/bin/sh
# Compare the texts with the wording the operator approved, the seven blocks
# of the spec's "The wording", and with the place each block has. Run from the
# repository's root:
#   sh docs/superpowers/builds/crossing-discipline-plan/wording-check.sh
# The two fragments must equal their blocks line for line. The liaison's first
# two paragraphs, and each caller's own part from the call of the form for a
# person to its next section, must equal their blocks paragraph for paragraph,
# however the lines are wrapped.
set -eu
SPEC=docs/superpowers/specs/2026-12-13-crossing-discipline-design.md
LIAISON=agents/liaison/prompt.template.md
MAYOR=template-fragments/weforge-method-mayor.template.md
HAND=agents/hand/prompt.template.md
BOUNDARY_CALL='^{{ template "weforge-method-what-and-how" \. }}$'
PERSON_CALL='^{{ template "weforge-method-to-a-person" \. }}$'
TOPOLOGY_CALL='^{{ template "weforge-method-nothing-checks-itself" \. }}$'
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
sed -n '/^## The wording$/,/^## The trial$/p' "$SPEC" |
    csplit -s -z -n 2 -f "$T/piece" - '/^````/' '{*}'
n=0
for piece in "$T"/piece*; do
    [ "$(head -n 1 "$piece")" = '````markdown' ] || continue
    n=$((n + 1))
    sed 1d "$piece" > "$T/block$n"
done
[ "$n" = 7 ] || { echo "the spec's wording holds $n blocks, not 7"; exit 2; }
# A fragment's passage: what stands between its comment and its last line.
body() { sed '1,/^\*\/ -}}$/d;$d' "$1"; }
# One line for each paragraph, whatever its wrapping.
paragraphs() {
    { sed -e 's/^[[:space:]]*$/@PARAGRAPH@/' | tr '\n' ' '; echo; } |
        sed -e 's/@PARAGRAPH@/\n/g' |
        sed -e 's/^ *//' -e 's/ *$//' -e 's/  */ /g' -e '/^$/d'
}
# A caller's own part: from the call of the form for a person to the first call
# of the relationships beside the boundary, or to its next section.
own() { sed -n "/$PERSON_CALL/,/$TOPOLOGY_CALL\|^## /p" "$1" | sed '1d;$d'; }
bad=0
same() {
    diff -q "$1" "$2" > /dev/null || { echo "$3"; bad=1; }
}
body template-fragments/weforge-method-what-and-how.template.md > "$T/got1"
body template-fragments/weforge-method-to-a-person.template.md > "$T/got2"
same "$T/got1" "$T/block1" "the boundary's fragment is not block 1, line for line"
same "$T/got2" "$T/block2" "the form for a person's fragment is not block 2, line for line"
sed -n "/^# Liaison\$/,/$BOUNDARY_CALL/p" "$LIAISON" | sed '1d;$d' | paragraphs | sed -n '1,2p' > "$T/got34"
{ cat "$T/block3"; echo; cat "$T/block4"; } | paragraphs > "$T/want34"
same "$T/got34" "$T/want34" "$LIAISON: its first two paragraphs are not blocks 3 and 4"
own "$LIAISON" | paragraphs > "$T/got5"
own "$MAYOR" | paragraphs > "$T/got6"
own "$HAND" | paragraphs > "$T/got7"
for k in 5 6 7; do paragraphs < "$T/block$k" > "$T/want$k"; done
same "$T/got5" "$T/want5" "$LIAISON: its own part, after the two calls, is not block 5"
same "$T/got6" "$T/want6" "$MAYOR: its own part, after the two calls, is not block 6"
same "$T/got7" "$T/want7" "$HAND: its own part, after the two calls, is not block 7"
[ "$bad" = 0 ] && echo "the wording is the spec's and in its place: 7 blocks of 7"
exit "$bad"
