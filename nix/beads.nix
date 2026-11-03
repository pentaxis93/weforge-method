# Beads (bd) and Dolt pinned to the releases every machine that syncs the
# planning store runs (weforge-commons ADR 0012): bd refuses a database that a
# newer bd has migrated, so the channel's versions cannot be taken as they come.
# Both are the projects' own release builds, verified by their published
# SHA-256; bd links only against libc, and Dolt is static.
{ pkgs }:
{
  bd = pkgs.stdenv.mkDerivation rec {
    pname = "beads";
    version = "1.3.2";
    src = pkgs.fetchurl {
      url = "https://github.com/gastownhall/beads/releases/download/v${version}/beads_${version}_linux_amd64.tar.gz";
      sha256 = "c6ea3281f6ff82628351b2d0967c9eb85862c8a0ec0ebc24e63e645c8b02462e";
    };
    sourceRoot = ".";
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    installPhase = ''
      install -Dm755 bd "$out/bin/bd"
    '';
    meta.mainProgram = "bd";
  };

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
}
