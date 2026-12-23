# A city made from the template renders its Mayor's prompt whole, with no pack
# of an owner's, with the example's and with each faulty pack of the doctor
# check's fixtures.
{
  pkgs,
  tools,
  package,
  packs,
  template,
  defaults,
}:
pkgs.runCommand "weforge-own-pack-check" { } ''
  test_root="$TMPDIR/own-pack"
  mkdir -p "$test_root"/{home,gc,runtime,tmux,tmp,work}
  chmod 700 "$test_root/runtime"
  export HOME="$test_root/home"
  export GC_HOME="$test_root/gc"
  export XDG_RUNTIME_DIR="$test_root/runtime"
  export TMUX_TMPDIR="$test_root/tmux"
  export TMPDIR="$test_root/tmp"
  export GC_DISABLE_USAGE_METRICS=1
  export DO_NOT_TRACK=1
  export DOLT_DISABLE_EVENT_FLUSH=1
  export PATH="${tools.gc}/bin:${tools.bd}/bin:${tools.dolt}/bin:${tools.jq}/bin:${tools.git}/bin:${tools.tmux}/bin:${tools.toolset}/bin:${pkgs.coreutils}/bin:${tools.claude}/bin:${tools.codex}/bin:${package}/bin"
  ${tools.python}/bin/python3 ${./own-pack.py} \
    ${packs} ${template} ${defaults} ${../../tests/fixtures/own-pack} ${../../README.md} \
    "$test_root/work"
  touch "$out"
''
