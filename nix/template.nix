{
  pkgs,
  source,
}:
let
  inherit (pkgs) lib;
  factory = source + "/factory";
  shared = factory + "/template";
  # Every file a city is made from, as its path under the template.
  files = map (path: lib.removePrefix "${toString shared}/" (toString path)) (
    lib.filesystem.listFilesRecursive shared
  );
  # One copy: the shared files with the provider's lines put in.
  copy =
    provider:
    let
      lines = builtins.fromTOML (builtins.readFile (factory + "/providers/${provider}.toml"));
      filled =
        file:
        builtins.replaceStrings
          [
            "@provider@"
            "@capacity@\n"
            "@routes@\n"
          ]
          [
            provider
            lines.capacity
            lines.routes
          ]
          (builtins.readFile (shared + "/${file}"));
    in
    lib.concatMapStrings (file: ''
      install -D -m 0644 ${builtins.toFile "template-file" (filled file)} "$out/${provider}/${file}"
    '') files;
in
{
  template = pkgs.runCommand "weforge-template" { } (
    lib.concatMapStrings copy [
      "claude"
      "codex"
    ]
  );
  defaults = pkgs.runCommand "weforge-defaults" { } ''
    mkdir -p "$out"
    cp ${factory + "/defaults"}/*.toml "$out/"
  '';
}
