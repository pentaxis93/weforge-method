{
  pkgs,
  source,
  gascityPacks,
  gascitySource,
  python,
}:
pkgs.runCommand "weforge-packs" { } ''
  copy_local() {
    local src="$1" dest="$2"
    mkdir -p "$dest"
    cp "$src/pack.toml" "$dest/pack.toml"
    for entry in agents assets commands doctor formulas orders skills template-fragments; do
      if [ -d "$src/$entry" ]; then
        cp -R "$src/$entry" "$dest/$entry"
      fi
    done
  }
  copy_local ${source} "$out/weforge-method"
  copy_local ${source}/methodologies/superpowers "$out/weforge-superpowers"
  cp -R ${gascityPacks}/gascity "$out/gascity"
  cp -R ${gascityPacks}/superpowers "$out/superpowers"
  cp -R ${gascitySource}/internal/bootstrap/packs/core "$out/core"
  cp -R ${gascitySource}/examples/bd "$out/bd"
  chmod -R u+w "$out"
  find "$out/core" "$out/bd" -type f \( -name '*.go' -o -name BUILD.bazel \) -delete

  # The city never needs Python on PATH: upstream's executable shebangs and
  # shell command words point to the same interpreter the gc wrapper supplies.
  ${python}/bin/python3 - "$out" ${python}/bin/python3 <<'PY'
  import pathlib
  import re
  import sys

  root = pathlib.Path(sys.argv[1])
  interpreter = sys.argv[2]
  command = re.compile(r"(^|[\s(|;&`])python3(?=$|[\s()|;&`\"'<>])")
  for name in ("gascity", "superpowers", "core", "bd"):
      for path in (root / name).rglob("*"):
          if not path.is_file():
              continue
          text = path.read_text()
          bound = text.replace("#!/usr/bin/env python3\n", "#!" + interpreter + "\n")
          bound = command.sub(lambda match: match[1] + interpreter, bound)
          if bound != text:
              path.write_text(bound)
  PY
''
