{
  pkgs,
  agents,
  gascity,
  beads,
  version,
  revision,
}:
let
  python = pkgs.python3.withPackages (p: [ p.pyyaml ]);
  # Dolt v2.6.2 commands/version.go gates GetLatestRelease("dolthub", "dolt")
  # on versioncheck.disabled. env/config.go loads file configs only, and
  # utils/config/config_hierarchy.go reads those configs without an environment
  # override. There is no version-check environment opt-out to set here.
  withBinary =
    binary:
    pkgs.runCommand "weforge-gc"
      {
        passthru = { inherit withBinary; };
      }
      ''
        mkdir -p "$out/bin"
        substitute ${./gc-wrapper.sh} "$out/bin/gc" \
          --replace-fail '@sh@' '${pkgs.runtimeShell}' \
          --replace-fail '@binary@' '${binary}' \
          --replace-fail '@python@' '${python}' \
          --replace-fail '@realpath@' '${pkgs.coreutils}/bin/realpath' \
          --replace-fail '@util_linux@' '${pkgs.util-linux}' \
          --replace-fail '@procps@' '${pkgs.procps}' \
          --replace-fail '@lsof@' '${pkgs.lsof}' \
          --replace-fail '@version@' '${version}' \
          --replace-fail '@revision@' '${revision}'
        chmod +x "$out/bin/gc"
      '';
  wrapHarness =
    name: package: flags:
    pkgs.runCommand "weforge-${name}-${package.version}"
      {
        inherit (package) version;
        nativeBuildInputs = [ pkgs.makeWrapper ];
        meta.mainProgram = name;
      }
      ''
        mkdir -p "$out/bin"
        makeWrapper ${package}/bin/${name} "$out/bin/${name}" \
          --inherit-argv0 ${flags}
      '';
in
{
  gc = withBinary "${gascity.gc}/bin/gc";
  inherit (beads) bd dolt;
  claude = wrapHarness "claude" agents.claude-code "--set DISABLE_AUTOUPDATER 1";
  # Codex rust-v0.169.0: core/config.schema.json names this boolean, and
  # utils/cli/src/config_override.rs documents -c key=value. Pass the override
  # on the command line, without writing the account's ~/.codex/config.toml.
  codex = wrapHarness "codex" agents.codex "--add-flags '-c check_for_update_on_startup=false'";
  # Antigravity CLI, Gemini's harness, which serves a personal Google
  # subscription where Gemini CLI no longer does. agy 1.5.9's auto_updater.go
  # logs "Auto-update disabled via environment variable
  # AGY_CLI_DISABLE_AUTO_UPDATE" for the value true and not for 1; without the
  # switch it reaches the release server and stops only at the store's
  # read-only directory.
  agy = wrapHarness "agy" agents.antigravity-cli "--set AGY_CLI_DISABLE_AUTO_UPDATE true";
  # Heartwood 1.10.3 crates/radicle-cli/tests/commands/patch.rs: this test
  # waits for alice's and bob's routing tables to converge, not for bob's
  # clone of alice's repository, and its script then expects alice's first
  # push to sync with bob. On a loaded builder bob is still cloning and has
  # not announced the repository, alice's node knows no seed for it, and the
  # push prints "No seeds found" instead. nixpkgs already skips the package's
  # other timing-bound tests in checkFlags. Heartwood main has the test
  # unchanged as of 2026-11-06; drop this skip once a release waits for the
  # clone.
  radicle-node = pkgs.radicle-node.overrideAttrs (old: {
    checkFlags = old.checkFlags ++ [ "--skip=rad_patch_merge_unauthorized_branch" ];
  });
  inherit (pkgs)
    gh
    git
    jq
    tmux
    ;
  inherit python;
  toolset = pkgs.symlinkJoin {
    name = "weforge-toolset";
    paths = with pkgs; [
      bash
      coreutils
      findutils
      diffutils
      gnugrep
      gnused
      gawk
      curl
      util-linux
      procps
      lsof
    ];
  };
}
