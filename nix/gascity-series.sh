#!/usr/bin/env bash
# The routine for the patch series the pack carries against Gas City.
#
#   gascity-series.sh checkout <dir>   unpack the tag's source into <dir>, a
#                                      git repository whose first commit is the
#                                      tag's tree, and apply each patch of the
#                                      series as its own commit
#   gascity-series.sh test <dir>       run Gas City's whole suite in <dir> and
#                                      fail on any failing test that is not in
#                                      gascity-test-baseline.txt
#   gascity-series.sh export <dir>     write each commit after the tag to the
#                                      patch file its position in the series
#                                      names
#
# A patch is developed and rebased in the checkout, never by editing its file.
# The list of patches is gascity-series.txt, one name a line, which the build
# (gascity.nix) reads too. This script decides nothing of its own: git applies
# and formats the patches, go runs the tests, and comm compares the failures
# with the baseline.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
series="$here/gascity-series.txt"
baseline="$here/gascity-test-baseline.txt"

usage() {
  echo "usage: ${0##*/} checkout <dir> | test <dir> | export <dir>" >&2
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
  dir=$1
  shift
  git -C "$dir" \
    -c user.name="WeForge Gas City series" \
    -c user.email="series@weforge.invalid" \
    -c commit.gpgsign=false \
    "$@"
}

checkout() {
  dir=$1
  if [ -e "$dir" ] && [ -n "$(ls -A "$dir" 2>/dev/null)" ]; then
    echo "${0##*/}: $dir exists and is not empty" >&2
    exit 1
  fi
  src=$(nix build --no-link --print-out-paths "$root#gc-unwrapped.src")
  mkdir -p "$dir"
  cp -R --no-preserve=mode,ownership "$src"/. "$dir"/
  git init --quiet "$dir"
  git_in "$dir" add --all
  git_in "$dir" commit --quiet --message "Gas City, the tag's tree"
  git_in "$dir" tag series-base
  for name in $(series_names); do
    git_in "$dir" am --quiet "$here/gascity-$name.patch"
  done
}

run_tests() {
  dir=$1
  log="${dir%/}.test.json"
  export HOME="${HOME:-$dir/.home}"
  # The release is built static, with cgo off (gascity.nix); a package that
  # needs cgo's ICU headers does not build here otherwise.
  export CGO_ENABLED=0
  # The suite fails where the baseline says it does; the comparison below
  # decides, not go's exit status.
  (cd "$dir" && in_go go test -json -count=1 -p 3 ./...) >"$log" || true
  if ! jq -e -s 'any(.[]; .Action == "pass" or .Action == "fail")' "$log" >/dev/null; then
    echo "${0##*/}: go test produced no result; see $log" >&2
    exit 1
  fi
  # A failing test by package and name; a package that failed with none of its
  # tests failing (a build failure) by package alone.
  jq -r -s '
    [ .[] | select(.Action == "fail") ] as $failed
    | ( [ $failed[] | select(.Test != null) | .Package ] | unique ) as $with_tests
    | $failed[]
    | if .Test != null then "\(.Package) \(.Test)"
      elif (.Package | IN($with_tests[])) then empty
      else .Package end
  ' "$log" | LC_ALL=C sort -u
}

run_test() {
  dir=$1
  failing=$(mktemp)
  recorded=$(mktemp)
  trap 'rm -f "$failing" "$recorded"' EXIT
  run_tests "$dir" >"$failing"
  grep -v '^#' "$baseline" | LC_ALL=C sort -u >"$recorded"
  new=$(LC_ALL=C comm -13 "$recorded" "$failing")
  if [ -n "$new" ]; then
    echo "failing outside the baseline:" >&2
    echo "$new" >&2
    exit 1
  fi
  echo "no failure outside the baseline ($(wc -l <"$failing") failing, $(wc -l <"$recorded") recorded)"
}

export_series() {
  dir=$1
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

[ $# -eq 2 ] || usage
case "$1" in
  checkout) checkout "$2" ;;
  test) run_test "$2" ;;
  export) export_series "$2" ;;
  *) usage ;;
esac
