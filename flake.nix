{
  description = "WeForge Method's programs for the WeForge pack";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      beads = import ./nix/beads.nix { inherit pkgs; };
      gascity = pkgs.callPackage ./nix/gascity.nix { };
      rust-bin = rust-overlay.lib.mkRustBin { } pkgs;
      toolchain = rust-bin.stable."1.98.1".minimal;
      package = (pkgs.makeRustPlatform {
        cargo = toolchain;
        rustc = toolchain;
      }).buildRustPackage {
        pname = "weforge-method";
        version = "0.1.0";
        WEFORGE_BUILD_COMMIT = self.rev or "unknown";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        doCheck = false;
        nativeCheckInputs = [
          pkgs.curl
          pkgs.git
          beads.bd
          beads.dolt
        ];
        cargoTestFlags = [
          "--"
          "--include-ignored"
        ];
        preCheck = "export HOME=$TMPDIR";
        postInstall = "rm $out/bin/weforge-test-double";
        meta.mainProgram = "weforge-forge";
      };
    in
    {
      packages.${system} = {
        default = package;
        weforge-method = package;
        gc-unwrapped = gascity.gc;
        inherit (beads) bd dolt;
      };
      checks.${system} = {
        programs = self.packages.${system}.default.overrideAttrs (_: {
          doCheck = true;
        });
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
          gc_version=$(${self.packages.${system}.gc-unwrapped}/bin/gc version)
          bd_version=$(${self.packages.${system}.bd}/bin/bd version)
          dolt_version=$(${self.packages.${system}.dolt}/bin/dolt version)
          [[ "$gc_version" == "1.5.1+7497" ]] || { echo "gc reports: $gc_version"; exit 1; }
          [[ "$bd_version" == "bd version 1.3.2 "* ]] || { echo "bd reports: $bd_version"; exit 1; }
          [[ "$dolt_version" == "dolt version 2.6.2"* ]] || { echo "dolt reports: $dolt_version"; exit 1; }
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
          beads.bd
          beads.dolt
        ];
      };
    };
}
