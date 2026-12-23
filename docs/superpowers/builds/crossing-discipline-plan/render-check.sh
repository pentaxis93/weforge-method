#!/bin/sh
# Say whether each of the six rendered prompts holds the shared passages once,
# whole, in order and with the caller's own part in place. Usage:
#   render-check.sh <pack checkout> <directory of the rendered prompts> <rig>
# What a prompt must hold is built from the checkout's sources, so the checkout
# must be at the commit the prompts were rendered from. A checkout that holds
# none of the relationships beside the boundary is checked for the boundary and
# its form for a person alone.
set -eu
W=$1
O=$2
RIG=$3
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
body() { sed '1,/^\*\/ -}}$/d;$d' "$1"; }
squash() { tr -s '[:space:]' ' ' | sed -e 's/^ //' -e 's/ $//'; }

names='what-and-how to-a-person'
for name in nothing-checks-itself reason-sets-reach unequal-clocks; do
    if test -e "$W/template-fragments/weforge-method-$name.template.md"; then
        names="$names nothing-checks-itself reason-sets-reach unequal-clocks"
        break
    fi
done
for name in $names; do
    file="$W/template-fragments/weforge-method-$name.template.md"
    body "$file" > "$T/$name"
    heading=$(head -n 1 "$T/$name")
    case "$heading" in
        '## '*|'### '*) printf '%s\n' "$heading" >> "$T/headings" ;;
        *) printf 'missing heading in %s\n' "$name" >&2; exit 2 ;;
    esac
    printf '/^{{ template "weforge-method-%s" \\. }}$/{\nr %s/%s\nd\n}\n' \
        "$name" "$T" "$name" >> "$T/expand"
done

first_call='^{{ template "weforge-method-what-and-how" \. }}$'
expected() {
    # Up to and with the next section's heading, so that the block is in place.
    sed -n "/$2/,\$p" "$1" | sed -n '1,/^## /p' |
        sed -f "$T/expand" | squash
}
expected "$W/agents/liaison/prompt.template.md" '^# Liaison$' > "$T/liaison"
expected "$W/template-fragments/weforge-method-mayor.template.md" "$first_call" > "$T/mayor"
expected "$W/agents/hand/prompt.template.md" "$first_call" > "$T/hand"
pair="$(squash < "$T/what-and-how") $(squash < "$T/to-a-person") ### "
topology=''
if test -f "$T/nothing-checks-itself"; then
    topology="$(squash < "$T/nothing-checks-itself") $(squash < "$T/reason-sets-reach") $(squash < "$T/unequal-clocks")"
fi
for want in liaison mayor hand; do
    case "$(cat "$T/$want")" in
        *"$pair"*"$topology ## "*) ;;
        *) printf '%s: unexpected source order\n' "$want" >&2; exit 2 ;;
    esac
done
passed=0
check() {
    result=$O/$1.out
    errors_file=$O/$1.err
    if ! test -s "$result" || ! test -f "$errors_file"; then
        printf '%s: missing prompt or stderr\n' "$1"
        return
    fi
    counts=''
    once=yes
    while IFS= read -r heading; do
        count=$(grep -Fxc -- "$heading" "$result" || true)
        counts="${counts}${counts:+,}$count"
        if test "$count" != 1; then once=no; fi
    done < "$T/headings"
    whole=no
    if squash < "$result" | grep -q -F -- "$(cat "$T/$2")"; then whole=yes; fi
    errors=$(grep -c 'gc: prompt template\|gc: shared template' "$errors_file" || true)
    words=$(wc -w < "$result")
    printf '%s: heading counts %s, whole sequence %s, template errors %s, words %s\n' \
        "$1" "$counts" "$whole" "$errors" "$words"
    if test "$once" = yes && test "$whole" = yes && test "$errors" = 0; then
        passed=$((passed + 1))
    fi
}
check mayor mayor
check liaison liaison
check weforge-method.hand hand
check weforge-method.hand-codex hand
check "${RIG}_weforge-method.hand" hand
check "${RIG}_weforge-method.hand-codex" hand
echo "$passed of 6 prompts pass"
test "$passed" = 6
