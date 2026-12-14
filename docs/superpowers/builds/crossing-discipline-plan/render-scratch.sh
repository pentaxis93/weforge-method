#!/bin/sh
# Render the pack's six prompts in a scratch city that imports the pack by
# path, with every gc call under env -i, so that nothing of a running city is
# read. Usage: render-scratch.sh <pack checkout> <empty scratch directory>
# The prompts go to <scratch directory>/out; the scratch city's rig is r.
# The scratch city's Mayor is a two-line prompt that calls the pack's
# fragment; a city's own Mayor prompt is first rendered by render-live.sh.
set -eu
WM=$(cd "$1" && pwd -P)
mkdir -p "$2"
R=$(cd "$2" && pwd -P)
mkdir -p "$R/city/.gc" "$R/city/agents/mayor" "$R/rig" "$R/home" "$R/run" "$R/tmp" "$R/out"
cat > "$R/city/city.toml" <<TOML
[workspace]
provider = "claude"

[providers.claude]
base = "builtin:claude"

[[rigs]]
name = "r"
default_branch = "main"
[rigs.imports]
[rigs.imports.weforge-method]
source = "$WM"
TOML
cat > "$R/city/pack.toml" <<TOML
[pack]
name = "probe"
schema = 2

[imports.weforge-method]
source = "$WM"

[[named_session]]
template = "mayor"
mode = "always"

[[named_session]]
name = "liaison"
template = "weforge-method.liaison"
mode = "always"
TOML
cat > "$R/city/.gc/site.toml" <<TOML
workspace_name = "probe"

[[rig]]
name = "r"
path = "$R/rig"
TOML
printf '# Mayor\n\n{{ template "weforge-method-mayor" . }}\n' > "$R/city/agents/mayor/prompt.template.md"
GC=$(command -v gc)
GIT=$(command -v git)
run() {
    env -i PATH="$(dirname "$GC"):$(dirname "$GIT"):/run/current-system/sw/bin" \
        HOME="$R/home" GC_HOME="$R/home/.gc" XDG_RUNTIME_DIR="$R/run" \
        TMUX_TMPDIR="$R/tmp" TMPDIR="$R/tmp" "$@"
}
run git -C "$R/rig" init -q -b main
run gc --city "$R/city" import install > "$R/import.out" 2> "$R/import.err" ||
    { echo "gc import install failed; read $R/import.err"; exit 1; }
failed=0
for agent in mayor liaison weforge-method.hand weforge-method.hand-codex \
    r/weforge-method.hand r/weforge-method.hand-codex; do
    name=$(printf %s "$agent" | tr / _)
    run gc --city "$R/city" prime --strict "$agent" > "$R/out/$name.out" 2> "$R/out/$name.err" ||
        { echo "$agent: gc prime --strict exited $?"; failed=1; }
done
[ "$failed" = 0 ] || { echo "not every prompt rendered"; exit 1; }
echo "rendered six prompts into $R/out; the rig is r"
