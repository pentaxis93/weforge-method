# Beads (bd) and Dolt pinned to the releases every machine that syncs the
# planning store runs (weforge-commons ADR 0012): bd refuses a database that a
# newer bd has migrated, so the channel's versions cannot be taken as they come.
#
# Dolt is the project's own static release build, verified by its published
# SHA-256. bd is built from its v1.3.2 tag with two of upstream's later changes
# backported, which take INFORMATION_SCHEMA.TABLES and COLUMNS out of an open
# of a current store:
# #7592 reads the column sentinel with SHOW COLUMNS behind a read of its
# carrier table, and #7596 reads the per-open table probes with SHOW TABLES and
# a schemata read. Both are in 1.4.0, whose migrations the pin keeps out. The
# build is the release's: cgo on and the pure-Go regex engine (gms_pure_go),
# so the binary links only against glibc's own libraries, with no ICU. Its
# version stays 1.3.2, the schema it writes; the build field names the series
# (ADR 0042).
{ pkgs, go }:
let
  version = "1.3.2";
  # The patches, in the order they apply.
  series = [
    "7592"
    "7596"
  ];

  dolt = pkgs.stdenvNoCC.mkDerivation rec {
    pname = "dolt";
    version = "2.6.2";
    src = pkgs.fetchurl {
      url = "https://github.com/dolthub/dolt/releases/download/v${version}/dolt-linux-amd64.tar.gz";
      sha256 = "e27a7957b8626946a5022fe0ad6ce4bfb3c8f51544c7f1372b0e6db14c1549cf";
    };
    installPhase = ''
      install -Dm755 bin/dolt "$out/bin/dolt"
    '';
    meta.mainProgram = "dolt";
  };
in
{
  bd = (pkgs.buildGoModule.override { inherit go; }) {
    pname = "beads";
    inherit version;
    src = pkgs.fetchFromGitHub {
      owner = "gastownhall";
      repo = "beads";
      tag = "v${version}";
      hash = "sha256-f36v59+mSjI0SkwmUditpZwob0tqNosKUrRywEXxUQw=";
    };
    patches = map (name: ./. + "/beads-${name}.patch") series;
    vendorHash = "sha256-akJBtvchASCHKCmzuD77n6WKD/jLN1n01WyyCXXR2xY=";
    subPackages = [ "cmd/bd" ];
    tags = [ "gms_pure_go" ];
    env.CGO_ENABLED = "1";
    ldflags = [
      "-s"
      "-w"
      "-X main.Version=${version}"
      "-X main.Build=weforge.${pkgs.lib.concatStringsSep "." series}"
      "-X main.Commit=9b65b9e198acbcc98e7fd3a87a5d55baa065a572"
    ];
    # The two patches change internal/storage/schema, and the open path of
    # internal/storage/uow tests against their probes. The schema package runs
    # whole, with the pinned Dolt for its cases that run the Dolt CLI, and the
    # patches' case in uow by name. Upstream's cases against a running Dolt
    # server (internal/storage/dolt) start it in a container, which the sandbox
    # cannot, so they run outside it, by name, with a container runtime and
    # their image (dolthub/dolt-sql-server at the tag internal/testutil names)
    # pulled; without the image they skip, and the package still passes.
    nativeCheckInputs = [ dolt ];
    checkPhase = ''
      runHook preCheck
      export HOME="$TMPDIR/home"
      mkdir -p "$HOME"
      go test -count=1 -tags gms_pure_go -p "$NIX_BUILD_CORES" ./internal/storage/schema
      go test -count=1 -tags gms_pure_go -v ./internal/storage/uow -run '^TestInitSchemaConvergenceProbeRunsWithNoSessionDatabase$'
      runHook postCheck
    '';
    meta.mainProgram = "bd";
  };

  inherit dolt;
}
