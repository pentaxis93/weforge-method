#!/bin/sh
# Doctor check: the WeForge pack's formulas win in every rig (gascity-pilot).
#
# A rig's own imports are a higher formula layer than the city's packs, and a
# rig's gc import, the gascity roles pack, carries the gascity pack's formulas
# with it, so a rig that does not import the WeForge pack beside gc runs the
# gascity pack's publish helper and do-work instead of the pack's. See
# docs/delivery.md, "Where the pack's formulas win".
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
shaped=0
examined=0
failed=""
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
    if ! gc --city "$city" formula --rig "$name" show publish --json 2>/dev/null \
        | grep -q '"id":"publish.push","title":"Propose the assembled change"'; then
        failed="$failed $name"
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
if [ -n "$failed" ]; then
    echo "rigs resolving the gascity pack's publish helper:$failed"
    echo "Each rig must import the WeForge pack beside gc: add [rigs.imports.weforge-method] with the city's source and version to each such rig in city.toml, and [defaults.rig.imports.weforge-method] for rigs added later; then run gc import install. See docs/delivery.md."
    exit 2
fi
echo "the WeForge pack's formulas win in every rig ($examined rigs)"
