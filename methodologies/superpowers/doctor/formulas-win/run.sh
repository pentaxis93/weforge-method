#!/bin/sh
# Doctor check: the Superpowers integration's formulas win in every rig.
#
# A rig's own imports are a higher formula layer than the city's packs, so a rig
# that does not import the integration beside gc, superpowers and the WeForge
# pack compiles Superpowers' formulas with upstream's check paths, which name a
# directory only an installed copy fills and importing the pack does not, and
# cannot resolve the continuation. This check reads the compiled formulas in
# every rig. See docs/delivery.md, "Where the pack's formulas win".
#
# Exit 0 = OK, 1 = Warning, 2 = Error. First line of stdout = message;
# remaining lines = details.
set -u
city=${GC_CITY_PATH:?GC_CITY_PATH is not set}
if ! rigs=$(gc --city "$city" rig list --json); then
    echo "gc rig list failed for $city"
    exit 2
fi
# gc 1.5.1 prints one line of JSON: {"city_name":...,"ok":true,"rigs":[{...},...],...}.
# Anything else is refused rather than read as a city without rigs.
case $rigs in
    *'"ok":true'*'"rigs":['*) ;;
    *)
        echo "unrecognized gc rig list output for $city"
        echo "Expected one line of JSON with \"ok\":true and a \"rigs\" array; got: $(printf '%s' "$rigs" | head -c 200)"
        exit 2 ;;
esac
continuation=superpowers-build-from-convoy
shadowed="superpowers-development
superpowers-development-item
superpowers-code-review
superpowers-task-review"
shaped=0
examined=0
upstream_rigs=""
lacking_rigs=""
details=""
IFS='
'
for object in $(printf '%s' "$rigs" | grep -o '{[^{}]*}'); do
    # A rig object carries "hq"; the envelope's summary object does not.
    case $object in
        *'"hq":true'*) shaped=$((shaped + 1)); continue ;;
        *'"hq":'*) shaped=$((shaped + 1)) ;;
        *) continue ;;
    esac
    name=$(printf '%s' "$object" | sed -n 's/.*"name":"\([^"]*\)".*/\1/p')
    [ -n "$name" ] || continue
    examined=$((examined + 1))
    # Match the key form only: the formulas' prose names .gc/scripts/checks/ too.
    upstream=0
    for formula in $shadowed; do
        if ! shown=$(gc --city "$city" formula --rig "$name" show "$formula" --json 2>/dev/null); then
            upstream=1
            details="${details:+$details; }$name: $formula does not resolve"
        elif printf '%s' "$shown" | grep -qF '"gc.check_path":".gc/scripts/checks/'; then
            upstream=1
            details="${details:+$details; }$name: $formula checks through .gc/scripts/checks/"
        elif ! printf '%s' "$shown" | grep -q '"gc.check_path":"[^"]*/assets/scripts/checks/'; then
            upstream=1
            details="${details:+$details; }$name: $formula has no check path through assets/scripts/checks/"
        fi
    done
    [ "$upstream" -eq 0 ] || upstream_rigs="$upstream_rigs $name"
    if ! gc --city "$city" formula --rig "$name" show "$continuation" --json >/dev/null 2>&1; then
        lacking_rigs="$lacking_rigs $name"
        details="${details:+$details; }$name: $continuation does not resolve"
    fi
done
case $rigs in
    *'"rigs":[{'*)
        if [ "$shaped" -eq 0 ]; then
            echo "unrecognized gc rig list output for $city"
            echo "The rigs array holds objects, but none of them is shaped like a rig."
            exit 2
        fi ;;
esac
if [ -n "$upstream_rigs" ] || [ -n "$lacking_rigs" ]; then
    summary=""
    [ -z "$upstream_rigs" ] || summary="rigs resolving upstream's check paths:$upstream_rigs"
    [ -z "$lacking_rigs" ] || summary="${summary:+$summary; }rigs lacking $continuation:$lacking_rigs"
    echo "$summary"
    echo "$details"
    echo "Each rig must import weforge-superpowers beside gc, superpowers and weforge-method: add [rigs.imports.weforge-superpowers] with the city's source and version to each such rig in city.toml, and [defaults.rig.imports.weforge-superpowers] for rigs added later, under a binding name that sorts after superpowers, so that its layer wins; then run gc import install. See docs/delivery.md."
    exit 2
fi
echo "the Superpowers integration's formulas win in every rig ($examined rigs)"
