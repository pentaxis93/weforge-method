# The one environment an account installs, as a Nix profile: every tool and
# program in one bin, the packs, the supervisor's unit with its starter, and the
# account contract. A city's `factory` link names each of them by these paths,
# which hold still across versions.
{
  lib,
  runCommand,
  writeText,
  runtimeShell,
  coreutils,
  getent,
  systemd,
  source,
  tools,
  programs,
  packs,
  version,
  revision,
  # The commit of the gascity packs.
  gascityPacks,
}:
let
  # A step's check gets only the directories where the supervisor finds gc, bd,
  # dolt and jq, so whatever a check or a session calls by name is in this one.
  # No language runtime: the upstream packs name their Python by its store path.
  # The first package that has a name keeps it.
  packages = [
    tools.gc
    tools.bd
    tools.dolt
    tools.claude
    tools.codex
    tools.agy
    tools.gh
    tools.radicle-node
    tools.git
    tools.jq
    tools.tmux
    tools.toolset
    programs
  ];

  starter = runCommand "weforge-supervisor" { } ''
    substitute ${source + "/factory/weforge-supervisor.in"} "$out" \
      --replace-fail '@sh@' '${runtimeShell}' \
      --replace-fail '@self@' "$out" \
      --replace-fail '@printenv@' '${coreutils}/bin/printenv' \
      --replace-fail '@getent@' '${getent}/bin/getent' \
      --replace-fail '@id@' '${coreutils}/bin/id' \
      --replace-fail '@cut@' '${coreutils}/bin/cut'
    chmod 0555 "$out"
  '';

  # Stops everything of a city's account, run as it. Not on the account's PATH:
  # it is for whoever runs the machine, and `weforge-stop` in bin stops a build.
  stop = runCommand "weforge-factory-stop" { } ''
    substitute ${source + "/factory/weforge-factory-stop.in"} "$out" \
      --replace-fail '@systemctl@' '${systemd}/bin/systemctl' \
      --replace-fail '@tmux@' '${tools.tmux}/bin/tmux' \
      --replace-fail '@python@' '${tools.python}/bin/python3' \
      --replace-fail '@proc@' '/proc' \
      --replace-fail '@wait@' '120'
    chmod 0555 "$out"
  '';

  unit = builtins.readFile (source + "/factory/weforge-factory.service.in");

  # The two pins that capacity's routes record for a city of the factory's.
  release = writeText "release.toml" ''
    revision = "${revision}"
    gascity_packs = "${gascityPacks.rev}"
  '';
in
runCommand "weforge-factory-${version}"
  {
    meta.mainProgram = "gc";
  }
  ''
    mkdir -p "$out/bin" "$out/libexec" "$out/share/weforge-factory" "$out/share/systemd/user"
    # Each name links to the package's own file. symlinkJoin would copy a
    # package's relative link as written, which then points nowhere.
    for package in ${lib.escapeShellArgs packages}; do
      for file in "$package"/bin/*; do
        name=''${file##*/}
        # Of util-linux, what NixOS wraps setuid: a copy here would stand in
        # front of the machine's on a session's PATH, and fail for want of it.
        case $name in
        chfn | chsh | login | mount | newgrp | passwd | sg | su | sudo | umount | wall | write)
          continue
          ;;
        esac
        if [ ! -e "$out/bin/$name" ]; then
          ln -s "$file" "$out/bin/$name"
        fi
      done
    done
    # The pin moves the city that follows the pack by packs.lock, which no city
    # of the factory's does.
    rm "$out/bin/weforge-pin"

    cp -R ${packs} "$out/packs"
    cp ${source + "/factory/weforge.example.toml"} "$out/weforge.example.toml"
    cp ${source + "/factory/manifest.toml"} "$out/share/weforge-factory/manifest.toml"
    cp ${release} "$out/share/weforge-factory/release.toml"
    cp ${writeText "weforge-factory.service" unit} "$out/share/systemd/user/weforge-factory.service"
    cp -P ${starter} "$out/libexec/weforge-supervisor"
    cp ${stop} "$out/libexec/weforge-factory-stop"
  ''
