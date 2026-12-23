{
  description = "WeForge Method's programs for the WeForge pack";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # llm-agents' README requires unstable nixpkgs for follows; keep its own pin.
    llm-agents.url = "github:numtide/llm-agents.nix";
    gascity-packs = {
      url = "github:gastownhall/gascity-packs/0b0d96250f661a1e4f22bd9c89227dcbe58e4adc";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      llm-agents,
      gascity-packs,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        # nixpkgs flags Radicle's private-repository transport. The factory
        # ships it for the public forge; permit only this locked version.
        config.permittedInsecurePackages = [
          "radicle-node-${nixpkgs.legacyPackages.${system}.radicle-node.version}"
        ];
      };
      # bd is built with the Go of Gas City's release line, which its go.mod names.
      beads = import ./nix/beads.nix {
        inherit pkgs;
        go = gascityRelease.go;
      };
      gascityLine = pkgs.lib.strings.trim (builtins.readFile ./nix/gascity-line.txt);
      gascityRelease = pkgs.callPackage ./nix/gascity.nix { line = "release"; };
      gascityMain = pkgs.callPackage ./nix/gascity.nix { line = "main"; };
      gascity = if gascityLine == "release" then gascityRelease
        else if gascityLine == "main" then gascityMain
        else throw "nix/gascity-line.txt must name release or main";
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
      tools = import ./nix/tools.nix {
        inherit pkgs gascity beads version;
        agents = llm-agents.packages.${system};
        revision = self.rev or "unknown";
      };
      packs = import ./nix/packs.nix {
        inherit pkgs;
        source = ./.;
        gascityPacks = gascity-packs;
        gascitySource = gascity.gc.src;
        python = tools.python;
      };
      city = import ./nix/template.nix {
        inherit pkgs;
        source = ./.;
      };
      rust-bin = rust-overlay.lib.mkRustBin { } pkgs;
      toolchain = rust-bin.stable."1.98.1".minimal;
      package = (pkgs.makeRustPlatform {
        cargo = toolchain;
        rustc = toolchain;
      }).buildRustPackage {
        pname = "weforge-method";
        inherit version;
        WEFORGE_BUILD_COMMIT = self.rev or "unknown";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        doCheck = false;
        nativeCheckInputs = [
          pkgs.curl
          pkgs.git
          pkgs.jq
          pkgs.openssl
          tools.python
          tools.gc
          beads.bd
          beads.dolt
        ];
        # The tests mostly wait, on their stand-ins, on bd and Dolt and on their
        # own time budgets, so nextest runs every test of every binary from one
        # queue, two to each build core. .config/nextest.toml says which start
        # first and which run alone.
        useNextest = true;
        cargoTestFlags = [
          "--run-ignored"
          "all"
        ];
        preCheck = ''
          export HOME=$TMPDIR
          NIX_BUILD_CORES=$((2 * NIX_BUILD_CORES))
        '';
        # nextest runs no documentation tests.
        postCheck = "cargo test --doc --offline --release --target ${pkgs.stdenv.hostPlatform.rust.rustcTargetSpec}";
        postInstall = "rm $out/bin/weforge-test-double";
        meta.mainProgram = "weforge-forge";
        meta.license = pkgs.lib.licenses.mit;
      };
      # The repository's check holds main to rustfmt and strict Clippy, so a
      # change that needs them clean meets no debt from the base.
      lintToolchain = toolchain.override {
        extensions = [
          "clippy"
          "rustfmt"
        ];
      };
      lint = (pkgs.makeRustPlatform {
        cargo = lintToolchain;
        rustc = lintToolchain;
      }).buildRustPackage {
        pname = "weforge-method-lint";
        inherit version;
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        buildPhase = ''
          runHook preBuild
          cargo fmt --check
          cargo clippy --all-targets --offline -- -D warnings
          runHook postBuild
        '';
        doCheck = false;
        installPhase = "touch $out";
      };
      factory = pkgs.callPackage ./nix/factory.nix {
        source = ./.;
        inherit tools packs version;
        inherit (city) template defaults;
        programs = package;
        revision = self.rev or "unknown";
        gascity = gascity.gc;
        gascityPacks = gascity-packs;
      };
    in
    {
      packages.${system} =
        {
          # What an account installs, and the programs alone, which a city that
          # follows the pack by its pin still takes.
          inherit factory;
          default = factory;
          weforge-method = package;
          gc-unwrapped = gascity.gc;
          gascity-go = gascity.go;
          gc-unwrapped-release = gascityRelease.gc;
          gc-unwrapped-main = gascityMain.gc;
          gascity-go-release = gascityRelease.go;
          gascity-go-main = gascityMain.go;
          inherit packs;
          inherit (city) template defaults;
          # A virtual machine that gives an account the factory and makes a
          # city from each copy of the template. Not one of `checks`, for its
          # length.
          account-check = pkgs.callPackage ./nix/checks/account.nix {
            inherit (self.packages.${system}) factory;
            module = self.nixosModules.default;
          };
          # A virtual machine whose city the machine module declares, held to
          # its own account and apart from an ordinary one. Not one of `checks`,
          # for its length.
          hosting-check = pkgs.callPackage ./nix/checks/hosting.nix {
            inherit (self.packages.${system}) factory;
            module = self.nixosModules.default;
          };
        }
        // tools;
      # Gives a named account the factory and applies the account contract.
      nixosModules.default = import ./nix/module.nix {
        factory = system: self.packages.${system}.factory;
      };
      checks.${system} = {
        programs = self.packages.${system}.weforge-method.overrideAttrs (_: {
          doCheck = true;
          GASCITY_PACKS_SRC = gascity-packs;
          GASCITY_SRC = gascity.gc.src;
        });
        inherit lint;
        # The machine module's declaration of a city, without a machine.
        module-eval = pkgs.callPackage ./nix/checks/module-eval.nix {
          inherit system;
          inherit (nixpkgs.lib) nixosSystem;
          module = self.nixosModules.default;
        };
        python-bound = pkgs.runCommand "weforge-python-bound" { } ''
          packs=${self.packages.${system}.packs}
          ${tools.python}/bin/python3 - "$packs" <<'PY'
          import pathlib
          import re
          import sys

          command = re.compile(r"(^|[\s(|;&`])python3(?=$|[\s()|;&`\"'<>])")
          unbound = []
          for path in pathlib.Path(sys.argv[1]).rglob("*"):
              if not path.is_file():
                  continue
              for number, line in enumerate(path.read_text().splitlines(), 1):
                  if line.startswith("#!"):
                      code = line
                  else:
                      code = line.split("#", 1)[0]
                  if command.search(code):
                      unbound.append(f"{path}:{number}: {line}")
          if unbound:
              raise SystemExit("Unbound Python commands:\n" + "\n".join(unbound))
          PY

          test_root="$TMPDIR/python-bound"
          mkdir -p "$test_root"/{home,gc,runtime,tmux,tmp,stub}
          export HOME="$test_root/home"
          export GC_HOME="$test_root/gc"
          export XDG_RUNTIME_DIR="$test_root/runtime"
          export TMUX_TMPDIR="$test_root/tmux"
          export TMPDIR="$test_root/tmp"
          export GC_DISABLE_USAGE_METRICS=1
          export DO_NOT_TRACK=1
          export DOLT_DISABLE_EVENT_FLUSH=1
          cp ${./docs/superpowers/builds/factory-definition-flake/requirements.md} "$test_root/requirements.md"
          ${tools.jq}/bin/jq -n '{metadata: {
            "gc.build.artifact_schema": "gc.build.requirements.v1",
            "gc.build.artifact_path_keys": "gc.implementation.summary_path",
            "gc.root_bead_id": "factory-root"
          }}' > "$test_root/step.json"
          ${tools.jq}/bin/jq -n --arg path "$test_root/requirements.md" \
            '{metadata: {"gc.implementation.summary_path": $path}}' > "$test_root/root.json"
          cat > "$test_root/stub/gc" <<'SH'
          #!${pkgs.runtimeShell}
          case "$*" in
            'bd show factory-step --json') cat "$test_root/step.json" ;;
            'bd show factory-root --json') cat "$test_root/root.json" ;;
            *) echo "Unexpected gate command: $*" >&2; exit 99 ;;
          esac
          SH
          chmod +x "$test_root/stub/gc"
          export test_root
          export PATH="${tools.gc}/bin:${tools.bd}/bin:${tools.dolt}/bin:${tools.jq}/bin:${tools.toolset}/bin"
          if command -v python3; then
            echo "Python leaked onto the check PATH" >&2
            exit 1
          fi
          "$packs/gascity/assets/scripts/validate_build_artifact.py" \
            --schema gc.build.requirements.v1 --path "$test_root/requirements.md"
          PATH="$test_root/stub:$PATH" GC_BEAD_ID=factory-step \
            bash "$packs/gascity/assets/scripts/checks/build-artifact-valid.sh"
          touch "$out"
        '';
        # The installed factory's layout, and every check it ships started as Gas
        # City starts a step's check.
        factory =
          pkgs.runCommand "weforge-factory-check"
            {
              nativeBuildInputs = [
                pkgs.shellcheck
                pkgs.systemd
              ];
            }
            ''
              ${tools.python}/bin/python3 ${./nix/factory-check.py} \
                ${factory} ${package} ${version} ${self.rev or "unknown"} \
                ${./factory/weforge-factory.service.in} \
                ${./factory/weforge-supervisor.in} \
                ${./docs/superpowers/builds/factory-definition-flake/requirements.md} \
                ${pkgs.runtimeShell} "$TMPDIR/factory"
              touch "$out"
            '';
        # Each copy of the template makes a city that lints, loads WeForge's
        # defaults and takes its owner's overrides.
        template = pkgs.runCommand "weforge-template-check" { } ''
          test_root="$TMPDIR/template"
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
          export PATH="${tools.gc}/bin:${tools.bd}/bin:${tools.dolt}/bin:${tools.jq}/bin:${tools.git}/bin:${tools.tmux}/bin:${tools.toolset}/bin:${tools.claude}/bin:${tools.codex}/bin:${package}/bin"
          ${tools.python}/bin/python3 ${./nix/template-check.py} \
            ${packs} ${city.template} ${city.defaults} "$test_root/work"
          touch "$out"
        '';
        own-pack = import ./nix/checks/own-pack.nix {
          inherit pkgs tools package packs;
          inherit (city) template defaults;
        };
        pins = pkgs.runCommand "weforge-pins" { } ''
          pins_tmp="$TMPDIR"
          export HOME="$pins_tmp/home"
          export GC_HOME="$pins_tmp/gc"
          export XDG_RUNTIME_DIR="$pins_tmp/runtime"
          export TMUX_TMPDIR="$pins_tmp/tmux"
          export TMPDIR="$pins_tmp/tmp"
          mkdir -p "$HOME" "$GC_HOME" "$XDG_RUNTIME_DIR" "$TMUX_TMPDIR" "$TMPDIR"
          export GC_DISABLE_USAGE_METRICS=1
          export DO_NOT_TRACK=1
          export DOLT_DISABLE_EVENT_FLUSH=1
          gc_version=$(${self.packages.${system}.gc}/bin/gc version)
          bd_version=$(${self.packages.${system}.bd}/bin/bd version)
          dolt_version=$(${self.packages.${system}.dolt}/bin/dolt version)
          expected_gc=$'${gascity.gc.version}\nweforge-factory ${version} ${self.rev or "unknown"}'
          [[ "$gc_version" == "$expected_gc" ]] || { echo "gc reports: $gc_version"; exit 1; }
          [[ "$(${self.packages.${system}.gc}/bin/gc --version)" == "$expected_gc" ]]
          [[ "$bd_version" == "bd version 1.3.2 "* ]] || { echo "bd reports: $bd_version"; exit 1; }
          [[ "$dolt_version" == "dolt version 2.6.2"* ]] || { echo "dolt reports: $dolt_version"; exit 1; }
          claude_version=$(${self.packages.${system}.claude}/bin/claude --version)
          codex_version=$(${self.packages.${system}.codex}/bin/codex --version)
          rad_version=$(${self.packages.${system}.radicle-node}/bin/rad --version)
          agy_version=$(HOME="$pins_tmp/agy-home" ${self.packages.${system}.agy}/bin/agy --version)
          [[ "$claude_version" == "${self.packages.${system}.claude.version} (Claude Code)" ]]
          [[ "$codex_version" == "codex-cli ${self.packages.${system}.codex.version}" ]]
          [[ "$agy_version" == "${self.packages.${system}.agy.version}" ]]
          ${pkgs.gnugrep}/bin/grep -q 'AGY_CLI_DISABLE_AUTO_UPDATE.*true' ${self.packages.${system}.agy}/bin/agy
          [[ "$rad_version" == "rad ${pkgs.radicle-node.version}"* ]]

          probe() {
            ${pkgs.coreutils}/bin/env -u GC_HOME -u GC_DISABLE_USAGE_METRICS \
              -u DO_NOT_TRACK -u DOLT_DISABLE_EVENT_FLUSH -u WEFORGE_PYTHON \
              HOME="$TMPDIR/h" PATH=/caller \
              GC_SUPERVISOR_SYSTEMD_UNIT=gascity.service \
              GC_SUPERVISOR_SYSTEMD_SCOPE=system "$@" \
              ${self.packages.${system}.gc.withBinary "${pkgs.coreutils}/bin/env"}/bin/gc
          }
          has_line() {
            ${pkgs.gnugrep}/bin/grep -Fx -- "$2" <<< "$1"
          }
          mkdir -p "$TMPDIR/h/.gc" "$TMPDIR/other"
          own=$(probe)
          has_line "$own" GC_SUPERVISOR_SYSTEMD_UNIT=weforge-factory.service
          has_line "$own" GC_SUPERVISOR_SYSTEMD_SCOPE=user
          has_line "$own" GC_DISABLE_USAGE_METRICS=1
          has_line "$own" DO_NOT_TRACK=1
          has_line "$own" DOLT_DISABLE_EVENT_FLUSH=1
          has_line "$own" WEFORGE_PYTHON=${self.packages.${system}.python}/bin/python3
          has_line "$own" PATH=/caller:${pkgs.util-linux}/bin:${pkgs.procps}/bin:${pkgs.lsof}/bin:/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin
          other=$(probe GC_HOME="$TMPDIR/other")
          if ${pkgs.gnugrep}/bin/grep -q '^GC_SUPERVISOR_SYSTEMD_' <<< "$other"; then
            echo "another GC_HOME inherited delegation" >&2
            exit 1
          fi
          explicit=$(probe GC_HOME="$TMPDIR/h/.gc")
          has_line "$explicit" GC_SUPERVISOR_SYSTEMD_UNIT=weforge-factory.service
          has_line "$explicit" GC_SUPERVISOR_SYSTEMD_SCOPE=user
          ln -s "$TMPDIR/h/.gc" "$TMPDIR/alias"
          alias=$(probe GC_HOME="$TMPDIR/alias")
          has_line "$alias" GC_SUPERVISOR_SYSTEMD_UNIT=weforge-factory.service
          kept=$(probe GC_DISABLE_USAGE_METRICS=0 DO_NOT_TRACK= \
            DOLT_DISABLE_EVENT_FLUSH=0 WEFORGE_PYTHON=/chosen/python)
          has_line "$kept" GC_DISABLE_USAGE_METRICS=0
          has_line "$kept" DO_NOT_TRACK=
          has_line "$kept" DOLT_DISABLE_EVENT_FLUSH=0
          has_line "$kept" WEFORGE_PYTHON=/chosen/python
          metrics=$(${self.packages.${system}.gc.withBinary "${beads.bd}/bin/bd"}/bin/gc metrics)
          [[ "$metrics" == *OFF* ]] || { echo "bd metrics reports: $metrics"; exit 1; }
          touch "$out"
        '';
      };
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          (rust-bin.stable."1.98.1".default.override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
          })
          pkgs.git
          pkgs.jq
          beads.bd
          beads.dolt
        ];
      };
    };
}
