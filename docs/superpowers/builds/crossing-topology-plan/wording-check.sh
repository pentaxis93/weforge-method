#!/bin/sh
# Compare the three relationships' fragments with the wording the operator
# approved, the Mayor's and the hand's callers with their text at the build's
# base plus the three calls, and then run the predecessor's own comparison. Run
# from the repository's root, at the build and not after later edits:
#   sh docs/superpowers/builds/crossing-topology-plan/wording-check.sh <base>
set -eu
base=$1
spec=docs/superpowers/specs/2026-12-17-crossing-topology-design.md
git diff --exit-code "$base" -- "$spec" \
    docs/superpowers/specs/2026-12-13-crossing-discipline-design.md \
    docs/superpowers/plans/2026-12-14-crossing-discipline.md
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
awk -v out="$work" '
    /^## The wording$/ { wording=1; next }
    wording && /^### What the fragments add/ { exit }
    BEGIN { fence=sprintf("%c%c%c%c", 96, 96, 96, 96) }
    wording && $0 == fence "markdown" { block++; copying=1; next }
    copying && $0 == fence { copying=0; next }
    copying { print > (out "/" block) }
' "$spec"
if ! test -f "$work/3" || test -e "$work/4"; then
    printf '%s\n' 'expected exactly three approved blocks' >&2
    exit 2
fi
index=0
for name in nothing-checks-itself reason-sets-reach unequal-clocks; do
    index=$((index + 1))
    sed 's/<approval-date>/2026-12-17/g' "$work/$index" > "$work/expected"
    cmp "$work/expected" "template-fragments/weforge-method-$name.template.md"
done
calls=$(printf '{{ template "weforge-method-%s" . }}\n\n' \
    nothing-checks-itself reason-sets-reach unequal-clocks)
compare_caller() {
    git show "$base:$1" > "$work/old"
    awk -v heading="$2" -v calls="$calls" '
        $0 == heading { print calls "\n"; found++ }
        { print }
        END { if (found != 1) exit 2 }
    ' "$work/old" > "$work/expected"
    cmp "$work/expected" "$1"
}
compare_caller template-fragments/weforge-method-mayor.template.md '## Your WeForge role'
compare_caller agents/hand/prompt.template.md '## What a hand keeps'
sh docs/superpowers/builds/crossing-discipline-plan/wording-check.sh
printf '%s\n' 'crossing-topology wording: 3 of 3 files match'
