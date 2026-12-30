#!/usr/bin/env bash
# The routine for the patch series the pack carries against Gas City.
#
#   gascity-series.sh checkout <dir>   unpack the pinned release into <dir>, a
#                                      git repository whose first commit is the
#                                      base tree, and apply each patch of the
#                                      series as its own commit
#   gascity-series.sh test <dir>       run Gas City's whole suite in <dir> and
#                                      fail on failures outside the baseline
#   gascity-series.sh export <dir>     write each commit after series-base to the
#                                      patch file its position in the series
#                                      names
#   gascity-series.sh base-test <dir> run the suite on series-base beside <dir>
#   gascity-series.sh judge <log>     compare a go test -json log with the
#                                      baseline
#
# A patch is developed and rebased in the checkout, never by editing its file.
# The build and the routine read the same ordered list of patches.
# Git applies and formats patches, Go runs the tests, and judge compares their
# results with the recorded baseline.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
series="$here/gascity-series.txt"
baseline="$here/gascity-test-baseline.txt"

usage() {
  echo "usage: ${0##*/} [ --baseline <file> ] checkout <dir> | test <dir> | base-test <dir> | judge <log> | export <dir>" >&2
  exit 2
}

# Names in series order, without blank lines.
series_names() {
  grep -v '^[[:space:]]*$' "$series"
}

# Go, at the version the build uses.
in_go() {
  nix shell "$root#gascity-go" --command "$@"
}

git_in() {
  local dir=$1
  shift
  git -C "$dir" \
    -c user.name="WeForge Gas City series" \
    -c user.email="series@weforge.invalid" \
    -c commit.gpgsign=false \
    "$@"
}

checkout() {
  local dir=$1 src name
  if [ -e "$dir" ] && [ -n "$(ls -A "$dir" 2>/dev/null)" ]; then
    echo "${0##*/}: $dir exists and is not empty" >&2
    exit 1
  fi
  src=$(nix build --no-link --print-out-paths "$root#gc-unwrapped.src")
  mkdir -p "$dir"
  # Keep source executables executable, including generators the suite runs.
  # Store permissions are read-only, so make the copied tree editable too.
  cp -R --no-preserve=ownership "$src"/. "$dir"/
  chmod -R u+w "$dir"
  git init --quiet "$dir"
  # The fetched tree already contains only upstream's published source. Some
  # tracked generated assets match its ignore rules; the base must keep them.
  git_in "$dir" add --all --force
  git_in "$dir" commit --quiet --message "Gas City, the base tree"
  git_in "$dir" tag series-base
  for name in $(series_names); do
    git_in "$dir" am --quiet "$here/gascity-$name.patch"
  done
}

run_tests() (
  dir=$(cd "$1" && pwd)
  log="${dir%/}.test.json" status=0
  # Babbie's /tmp is in RAM. Keep Go's large build work on the checkout's
  # disk so compilation does not exhaust host memory.
  temporary=$(mktemp -d "${dir%/}.tmp.XXXXXX")
  test_temporary=""
  trap 'rm -rf "$temporary" "$test_temporary"' EXIT
  # Tests and their shells need local temporary files: Babbie's virtiofs
  # returns ESTALE when Bash reads an unlinked file for a large here-string.
  # These small files belong in /tmp; remove both trees even on failure.
  test_temporary=$(mktemp -d /tmp/gascity-test.XXXXXX)
  export GOTMPDIR="$temporary" TMPDIR="$test_temporary"
  tools="$temporary/tools"
  mkdir "$tools"
  # Some config tests remove every bd directory from PATH to test a missing
  # bd. A supervisor's merged tool directory also holds sh, which their
  # nested queries still need. Split those directories as the Nix build does,
  # keeping the same tools and lookup order, with bd in its own directory.
  suite_path=""
  index=0
  IFS=: read -r -a path_dirs <<< "$PATH"
  for entry in "${path_dirs[@]}"; do
    if [ -x "${entry:-.}/bd" ] && [ -x "${entry:-.}/sh" ]; then
      entry=$(cd "${entry:-.}" && pwd)
      mkdir "$tools/$index" "$tools/$index-bd"
      ln -s "$entry"/* "$tools/$index/"
      mv "$tools/$index/bd" "$tools/$index-bd/bd"
      entry="$tools/$index-bd:$tools/$index"
      index=$((index + 1))
    fi
    suite_path+="$entry:"
  done
  export PATH="${suite_path%:}"
  # Gas City is built static, with cgo off (gascity.nix); a package that
  # needs cgo's ICU headers does not build here otherwise.
  export CGO_ENABLED=0
  # Go exits 1 on test failures; judge decides whether they were expected.
  # Other statuses mean the suite could not run to completion.
  # These are whole packages, unsharded at nice 19 on a shared machine.
  # Upstream gives each shard 20 minutes; its 100k-sequence properties can
  # exceed Go's default ten-minute package bound here. Give the whole package
  # an hour so its later tests run too: a baseline cannot stand for tests a
  # timeout prevented from executing.
  # Test binaries use local TMPDIR. Go still puts its large compilation work
  # directories on disk.
  (cd "$dir" && in_go go test -json -count=1 -timeout 60m -p 3 -exec 'env -u GOTMPDIR' ./...) >"$log" || status=$?
  if [ "$status" -gt 1 ]; then
    echo "${0##*/}: go test exited $status; see $log" >&2
    exit 1
  fi
)

# The judge is separate from suite execution so a recorded log can be judged
# again and the comparison can be tested without running Gas City's suite.
judge() {
  local log=$1 issues
  if ! jq -e -s 'any(.[]; .Action == "pass" or .Action == "fail")' "$log" >/dev/null; then
    echo "${0##*/}: go test produced no result; see $log" >&2
    return 1
  fi
  issues=$(jq -r -s --rawfile baseline "$baseline" '
    ($baseline | split("\n") | map(sub("  #.*$"; "")
      | select(test("^[[:space:]]*(#|$)") | not))) as $recorded
    | [.[] | select(.Action == "fail")] as $failed
    # Report the package itself only if no failed test explains its failure.
    | [$failed[] | select(.Test != null) | .Package] as $with_tests
    | [$failed[] | if .Test != null then "\(.Package) \(.Test)"
        elif (.Package | IN($with_tests[])) then empty else .Package end]
    | unique[]
    | select(IN($recorded[]) | not)
    | "failing outside the baseline: " + .
  ' "$log")
  if [ -n "$issues" ]; then
    printf '%s\n' "$issues" >&2
    return 1
  fi
  echo "no failure outside the baseline"
}

run_test() {
  local dir=$1
  run_tests "$dir"
  judge "${dir%/}.test.json"
}

base_test() (
  dir=$(cd "$1" && pwd)
  base_dir=$(mktemp -d "${dir}.base.XXXXXX")
  # Always remove the temporary worktree, including when judgment fails, so
  # the patched checkout and its uncommitted work stay available.
  trap 'git_in "$dir" worktree remove --force "$base_dir"; rm -rf "$base_dir"' EXIT
  git_in "$dir" worktree add --quiet --detach "$base_dir" series-base
  run_tests "$base_dir"
  judge "${base_dir}.test.json"
)

export_series() {
  local dir=$1 commits names i name commit
  commits=$(git_in "$dir" rev-list --reverse series-base..HEAD)
  names=$(series_names)
  if [ "$(printf '%s\n' "$commits" | grep -c .)" != "$(printf '%s\n' "$names" | grep -c .)" ]; then
    echo "${0##*/}: $dir holds a different number of commits after the tag than the series has patches" >&2
    exit 1
  fi
  i=1
  for name in $names; do
    commit=$(printf '%s\n' "$commits" | sed -n "${i}p")
    # --text: Gas City marks its generated client -diff, which git would write
    # as a binary delta, and the build's patch(1) cannot apply one.
    git_in "$dir" format-patch --stdout --no-signature --zero-commit \
      --no-numbered --full-index --text -1 "$commit" >"$here/gascity-$name.patch"
    i=$((i + 1))
  done
}

args=()
while [ $# -gt 0 ]; do
  case "$1" in
    --baseline)
      [ $# -ge 2 ] || usage
      baseline=$2
      shift 2 ;;
    -*) usage ;;
    *) args+=("$1"); shift ;;
  esac
done
[ "${#args[@]}" -eq 2 ] || usage
case "${args[0]}" in
  checkout) checkout "${args[1]}" ;;
  test) run_test "${args[1]}" ;;
  base-test) base_test "${args[1]}" ;;
  judge) judge "${args[1]}" ;;
  export) export_series "${args[1]}" ;;
  *) usage ;;
esac
