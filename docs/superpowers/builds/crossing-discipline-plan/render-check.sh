#!/bin/sh
# Say whether each of the six rendered prompts holds the two passages once,
# in order, in their place, with the caller's own part after them. Usage:
#   render-check.sh <pack checkout> <directory of the rendered prompts> <rig>
# What a prompt must hold is built from the checkout's own sources: the
# caller's text around its two calls, with each call replaced by its
# fragment's passage. So the check holds no wording of its own, and the
# checkout must be at the commit the prompts were rendered from.
set -eu
W=$1
O=$2
RIG=$3
BOUNDARY=$W/template-fragments/weforge-method-what-and-how.template.md
PERSON=$W/template-fragments/weforge-method-to-a-person.template.md
BOUNDARY_CALL='^{{ template "weforge-method-what-and-how" \. }}$'
PERSON_CALL='^{{ template "weforge-method-to-a-person" \. }}$'
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
# A fragment's passage: what stands between its comment and its last line.
body() { sed '1,/^\*\/ -}}$/d;$d' "$1"; }
squash() { tr -s '[:space:]' ' ' | sed -e 's/^ //' -e 's/ $//'; }
body "$BOUNDARY" > "$T/boundary"
body "$PERSON" > "$T/person"
B=$(head -n 1 "$T/boundary")
P=$(head -n 1 "$T/person")
[ -n "$B" ] && [ -n "$P" ] || { echo "a fragment's heading could not be read"; exit 2; }
# What a caller renders from its first line of interest to its next section:
# its own text, with each call replaced by the passage it calls.
expected() {
    sed -n "/$2/,\$p" "$1" | sed -n '1,/^## /p' | sed '$d' |
        sed -e "/$BOUNDARY_CALL/{r $T/boundary" -e 'd' -e '}' |
        sed -e "/$PERSON_CALL/{r $T/person" -e 'd' -e '}' | squash
}
expected "$W/agents/liaison/prompt.template.md" '^# Liaison$' > "$T/liaison"
expected "$W/template-fragments/weforge-method-mayor.template.md" "$BOUNDARY_CALL" > "$T/mayor"
expected "$W/agents/hand/prompt.template.md" "$BOUNDARY_CALL" > "$T/hand"
for want in liaison mayor hand; do
    grep -q -F -- "$(squash < "$T/boundary") $(squash < "$T/person") ###" "$T/$want" ||
        { echo "$want: its source does not hold the two calls and an own part after them"; exit 2; }
done
passed=0
check() {
    out=$O/$1.out
    [ -s "$out" ] || { echo "$1: no rendered prompt"; return; }
    nb=$(grep -c -x -F -- "$B" "$out" || true)
    np=$(grep -c -x -F -- "$P" "$out" || true)
    whole=no
    squash < "$out" | grep -q -F -- "$(cat "$T/$2")" && whole=yes
    errors=$(grep -c 'gc: prompt template\|gc: shared template' "$O/$1.err" || true)
    [ "$nb" = 1 ] && [ "$np" = 1 ] && [ "$whole" = yes ] && [ "$errors" = 0 ] &&
        passed=$((passed + 1))
    echo "$1: boundary $nb, form for a person $np, passages and own part as the sources give them $whole, template errors $errors"
}
check mayor mayor
check liaison liaison
check weforge-method.hand hand
check weforge-method.hand-codex hand
check "${RIG}_weforge-method.hand" hand
check "${RIG}_weforge-method.hand-codex" hand
echo "$passed of 6 prompts pass"
[ "$passed" = 6 ]
