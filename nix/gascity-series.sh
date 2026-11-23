#!/usr/bin/env bash
# The routine for the patch series the pack carries against Gas City.
#
#   gascity-series.sh checkout <dir>   unpack the line's source into <dir>, a
#                                      git repository whose first commit is the
#                                      base tree, and apply each patch of the
#                                      series as its own commit
#   gascity-series.sh test <dir>       run Gas City's whole suite in <dir> and
#                                      fail on failures outside the line's
#                                      baseline or violations of its must-pass
#                                      list
#   gascity-series.sh export <dir>     write each commit after series-base to the
#                                      patch file its position in the series
#                                      names
#   gascity-series.sh base <commit>    print upstream base metadata as JSON
#   gascity-series.sh base-test <dir> run the suite on series-base beside <dir>
#   gascity-series.sh judge <log>     compare a go test -json log with the
#                                      baseline and must-pass list
#
# A patch is developed and rebased in the checkout, never by editing its file.
# --line selects release or main; otherwise gascity-line.txt selects it.
# Each line's series lists one patch name per line, which the build reads too.
# Git applies and formats patches, Go runs the tests, and judge compares their
# results with the recorded baseline and the tests that must pass.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
series="$here/gascity-series.txt"
baseline="$here/gascity-test-baseline.txt"

usage() {
  echo "usage: ${0##*/} [ --line release|main ] [ --baseline <file> ] [ --must-pass <file> ] checkout <dir> | test <dir> | base-test <dir> | judge <log> | base <commit> | export <dir>" >&2
  exit 2
}

# Names in series order, without blank lines.
series_names() {
  grep -v '^[[:space:]]*$' "$series"
}

# Go, at the version the build uses.
in_go() {
  nix shell "$root#$go_attr" --command "$@"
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
  src=$(nix build --no-link --print-out-paths "$root#$source_attr.src")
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
    git_in "$dir" am --quiet "$patch_dir/gascity-$name.patch"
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
  # The release is built static, with cgo off (gascity.nix); a package that
  # needs cgo's ICU headers does not build here otherwise.
  export CGO_ENABLED=0
  # Go exits 1 on test failures; judge decides whether they were expected.
  # Other statuses mean the suite could not run to completion.
  # These are whole packages, unsharded at nice 19 on a shared machine.
  # Upstream gives each shard 20 minutes; its 100k-sequence properties can
  # exceed Go's default ten-minute package bound here. Give the whole package
  # an hour so its later tests run too: a baseline cannot stand for tests a
  # timeout prevented from executing.
  # Go 1.27's testing.TempDir follows GOTMPDIR too. Drop it only when running
  # test binaries so their fixtures use TMPDIR on local storage, while the
  # go command still puts compilation's large work directories on disk.
  (cd "$dir" && in_go go test -json -count=1 -timeout 60m -p 3 -exec 'env -u GOTMPDIR' ./...) >"$log" || status=$?
  if [ "$status" -gt 1 ]; then
    echo "${0##*/}: go test exited $status; see $log" >&2
    exit 1
  fi
)

# The judge is separate from suite execution so a recorded log can be judged
# again and the comparison can be tested without running Gas City's suite.
judge() (
  log=$1
  must_pass=${2:-$must_pass}
  issues=$(mktemp)
  trap 'rm -f "$issues"' EXIT
  if ! jq -e -s 'any(.[]; .Action == "pass" or .Action == "fail")' "$log" >/dev/null; then
    echo "${0##*/}: go test produced no result; see $log" >&2
    exit 1
  fi
  jq -r -s --rawfile baseline "$baseline" --rawfile must_pass "$must_pass" '
    def entries:
      split("\n") | map(sub("  #.*$"; "")
        | select(test("^[[:space:]]*(#|$)") | not));
    # A package entry includes its build. A test entry includes only that
    # test and its slash-delimited subtests; a failed package build prevents
    # every named test of that package from passing too.
    def matches($entry; $failure):
      ($entry | split(" ")) as $e | ($failure | split(" ")) as $f
      | $e[0] == $f[0] and
        ($e[1] == null or $f[1] == null or $e[1] == $f[1]
          or ($f[1] | startswith($e[1] + "/")));
    # A "class <package> controller-lock-contention" line covers the failures
    # of that package whose own output shows the controller-lock refusal or a
    # timed-out status probe, which the unchanged base produces under load in
    # a set that shifts between runs. Only a test that failed is covered by its
    # own output, so the output of a passing subtest covers nothing; a covered
    # failed subtest covers its parents. Must-pass is checked apart from the
    # baseline and still applies.
    def contended: test("holds this city.s controller lock|runtime status probe timed out");
    def ancestors: split("/") as $p
      | [range(1; ($p | length) + 1) as $n | $p[:$n] | join("/")];
    ($baseline | entries | unique) as $lines
    | [$lines[] | select(startswith("class ") | not)] as $recorded
    | [$lines[] | select(startswith("class "))
        | select(test("^class [^ ]+ controller-lock-contention( |$)") | not)]
      as $unknown_classes
    | ([$lines[] | select(test("^class [^ ]+ controller-lock-contention( |$)"))
        | split(" ")[1]] | unique) as $class_packages
    | ($must_pass | entries | unique) as $required
    | [.[] | select(.Action == "fail")] as $failed
    | ([$failed[] | select(.Test != null) | "\(.Package) \(.Test)"]) as $failed_tests
    | ([.[] | select(.Action == "output" and .Test != null
          and (.Package | IN($class_packages[])) and (.Output | contended)
          and ("\(.Package) \(.Test)" | IN($failed_tests[])))
        | .Package as $pkg | .Test | ancestors[] | "\($pkg) \(.)"] | unique) as $contended
    | ([$failed[] | select(.Test != null) | .Package] | unique) as $with_tests
    | [$failed[] | if .Test != null then "\(.Package) \(.Test)"
        elif (.Package | IN($with_tests[])) then empty else .Package end]
      | unique as $failures
    | ([$failures[] | select((IN($recorded[]) or IN($contended[])) | not)
          | "failing outside the baseline: " + .]
       + [$unknown_classes[] | "unknown baseline class: " + .]
       + [$failures[] as $f | $required[] | select(matches(.; $f))
          | "must-pass failure: " + $f]
       + [$recorded[] as $r | $required[] | select(matches(.; $r))
          | "must-pass baseline entry: " + $r])
    | unique[]
  ' "$log" >"$issues"
  if [ -s "$issues" ]; then
    cat "$issues" >&2
    exit 1
  fi
  echo "no failure outside the baseline or must-pass rule"
)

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
  judge "${base_dir}.test.json" /dev/null
)

base() (
  commit=$1
  temp=$(mktemp -d -t gascity-base.XXXXXX)
  trap 'rm -rf "$temp"' EXIT
  git clone --quiet --no-checkout https://github.com/gastownhall/gascity.git "$temp/repo"
  rev=$(git -C "$temp/repo" rev-parse --verify "$commit^{commit}")
  timestamp=$(git -C "$temp/repo" show -s --format=%ct "$rev")
  commit_time=$(date -u -d "@$timestamp" +%Y-%m-%dT%H:%M:%SZ)
  commit_date=$(date -u -d "@$timestamp" +%Y%m%d)
  # All stable tags count, including releases that are not ancestors of main.
  latest=$(git -C "$temp/repo" tag --list \
    | grep -E '^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$' \
    | sort -V | tail -n 1)
  IFS=. read -r major minor patch <<<"${latest#v}"
  next_patch="$major.$minor.$((patch + 1))"
  hash=$(nix flake prefetch "github:gastownhall/gascity/$rev" --json | jq -er .hash)
  jq -n --arg rev "$rev" --arg hash "$hash" \
    --arg commitTime "$commit_time" --arg commitDate "$commit_date" \
    --arg nextPatch "$next_patch" \
    '{rev: $rev, hash: $hash, commitTime: $commitTime, commitDate: $commitDate, nextPatch: $nextPatch}'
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
      --no-numbered --full-index --text -1 "$commit" >"$patch_dir/gascity-$name.patch"
    i=$((i + 1))
  done
}

line=$(cat "$here/gascity-line.txt" 2>/dev/null || echo release)
baseline_override=""
must_pass_override=""
args=()
while [ $# -gt 0 ]; do
  case "$1" in
    --line|--baseline|--must-pass)
      [ $# -ge 2 ] || usage
      case "$1" in
        --line) line=$2 ;;
        --baseline) baseline_override=$2 ;;
        --must-pass) must_pass_override=$2 ;;
      esac
      shift 2 ;;
    -*) usage ;;
    *) args+=("$1"); shift ;;
  esac
done
case "$line" in
  release)
    must_pass=/dev/null
    patch_dir=$here
    source_attr=gc-unwrapped-release
    go_attr=gascity-go-release
    ;;
  main)
    patch_dir="$here/gascity-main"
    series="$here/gascity-main/series.txt"
    baseline="$here/gascity-main/test-baseline.txt"
    must_pass="$here/gascity-main/must-pass.txt"
    source_attr=gc-unwrapped-main
    go_attr=gascity-go-main
    ;;
  *) usage ;;
esac
[ -z "$baseline_override" ] || baseline=$baseline_override
[ -z "$must_pass_override" ] || must_pass=$must_pass_override
[ "${#args[@]}" -eq 2 ] || usage
case "${args[0]}" in
  checkout) checkout "${args[1]}" ;;
  test) run_test "${args[1]}" ;;
  base-test) base_test "${args[1]}" ;;
  base) base "${args[1]}" ;;
  judge) judge "${args[1]}" ;;
  export) export_series "${args[1]}" ;;
  *) usage ;;
esac
