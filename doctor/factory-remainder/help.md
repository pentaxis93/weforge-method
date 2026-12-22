A city is made from the installed template by copying it. What Gas City can
layer reaches the city by reference through its `factory` link; a few lines
cannot, and stay the city's own copy: the first two entries of `city.toml`'s
`include`, the sources under its `[defaults.rig.imports]`, and the sources of
the imports `pack.toml` took from the template. An upgrade changes none of
them, so this check names each one that no longer reads as the installed
template's copy for the city's `[workspace] provider`,
`factory/template/<provider>/`. Set the line to what the finding shows after
`is not`, or keep it if you meant to change it. Your rigs, your overrides, your
own imports, your providers' tables and your capacity rows are never read.

`no factory link` means that `factory` at the city's root does not lead to an
installed factory. Link it to the factory's profile:
`ln -s ~/.local/state/nix/profiles/weforge-factory <city>/factory`.

The check rewrites nothing, and only ever warns.
`weforge-settings remainder --city <city>` prints the same lines.
