# A second build of the factory that differs in a step's prompt, for a check's
# account to move to, with its own revision. The check's machine fetches
# nothing, so it is given this store path.
{ runCommand, factory }:
runCommand "weforge-factory-second" { } ''
  cp -a ${factory} $out
  chmod -R u+w $out
  prompt=$out/packs/weforge-method/assets/workflows/publish/merge.md
  test -f "$prompt"
  echo 'A line the second build adds.' >> "$prompt"
  sed -i 's|^revision = .*|revision = "2222222222222222222222222222222222222222"|' \
    $out/share/weforge-factory/release.toml
''
