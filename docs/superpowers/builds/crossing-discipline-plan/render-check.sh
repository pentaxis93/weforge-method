#!/bin/sh
# Say whether each rendered prompt shows the two passages once and in order.
# Usage: render-check.sh <pack checkout> <directory of <name>.out and <name>.err>
# The two headings are read from the fragments, so the check holds no wording.
set -eu
heading() { sed -n '/^\*\/ -}}$/{n;p;q;}' "$1"; }
B=$(heading "$1/template-fragments/weforge-method-what-and-how.template.md")
P=$(heading "$1/template-fragments/weforge-method-to-a-person.template.md")
[ -n "$B" ] && [ -n "$P" ] || { echo "a fragment's heading could not be read"; exit 2; }
bad=0
count=0
for out in "$2"/*.out; do
    name=$(basename "$out" .out)
    [ "$name" = import ] && continue
    count=$((count + 1))
    nb=$(grep -c -x -F -- "$B" "$out" || true)
    np=$(grep -c -x -F -- "$P" "$out" || true)
    lb=$(grep -n -x -F -- "$B" "$out" | head -n 1 | cut -d: -f1)
    lp=$(grep -n -x -F -- "$P" "$out" | head -n 1 | cut -d: -f1)
    order=no
    [ "$nb" = 1 ] && [ "$np" = 1 ] && [ "$lb" -lt "$lp" ] && order=yes
    own=no
    if [ -n "$lp" ]; then
        next=$(sed -n "$((lp + 1)),\$p" "$out" | grep -m 1 '^#\{1,6\} ' || true)
        case $next in '### '*) own=yes ;; esac
    fi
    raw=$(grep -c -F '{{' "$out" || true)
    errors=$(grep -c 'gc: prompt template\|gc: shared template' "$2/$name.err" || true)
    [ "$order" = yes ] && [ "$own" = yes ] && [ "$raw" = 0 ] && [ "$errors" = 0 ] || bad=1
    echo "$name: boundary $nb, form for a person $np, in order $order, own part next $own, raw template lines $raw, template errors $errors"
done
echo "$count prompts read"
exit "$bad"
