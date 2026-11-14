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
      };
      checks.${system}.programs = self.packages.${system}.default.overrideAttrs (_: {
        doCheck = true;
      });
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
