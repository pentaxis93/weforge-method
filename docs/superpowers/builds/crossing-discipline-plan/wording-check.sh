#!/bin/sh
# Compare the texts with the wording the operator approved, the seven blocks
# of the spec's "The wording". Run from the repository's root:
#   sh docs/superpowers/builds/crossing-discipline-plan/wording-check.sh
# The two fragments must equal their blocks line for line; the liaison's
# prompt, the Mayor's fragment and the hand's prompt must hold theirs word for
# word, however the lines are wrapped.
set -eu
SPEC=docs/superpowers/specs/2026-12-13-crossing-discipline-design.md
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
body() { sed '1,/^\*\/ -}}$/d;$d' "$1"; }
squash() { tr -s '[:space:]' ' ' < "$1" | sed 's/^ //;s/ $//'; }
bad=0
exact() {
    body "$1" | diff -q - "$T/block$2" > /dev/null ||
        { echo "$1: its body is not block $2, line for line"; bad=1; }
}
held() {
    squash "$1" | grep -q -F -- "$(squash "$T/block$2")" ||
        { echo "$1: does not hold block $2 word for word"; bad=1; }
}
exact template-fragments/weforge-method-what-and-how.template.md 1
exact template-fragments/weforge-method-to-a-person.template.md 2
held agents/liaison/prompt.template.md 3
held agents/liaison/prompt.template.md 4
held agents/liaison/prompt.template.md 5
held template-fragments/weforge-method-mayor.template.md 6
held agents/hand/prompt.template.md 7
[ "$bad" = 0 ] && echo "the wording is the spec's: 7 blocks of 7"
exit "$bad"
