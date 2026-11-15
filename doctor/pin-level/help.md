`gc weforge-method pin` keeps the city's pin level with weforge-method. This
check runs `weforge-pin --check`, which reads three commits and changes
nothing: the pin in the city's `packs.lock`, the head of the forge's default
branch in the checkout the city imports the pack from, and the commit the
installed `weforge-forge` was built from. It passes when the pin is the head
and the installed programs are the head's.

It warns, naming which is behind, when the pin is not the head, when the
installed programs differ from the head under the paths Babbie builds from, or
when a move to the head is unfinished. For the programs it also says whether a
waiting task records it (`gc --city <city> bd list --label weforge-pin`). It
warns too while an order's override in `city.toml` sets `PATH` (`weforge-pin --check`
names each such order), since that is how a program runs ahead of Babbie's, and
the override is there to be removed.
It is an error when the pin or the head cannot be read. An installed build that
cannot be read counts as behind.

The pin follows by itself: the `pin` order moves it to the head once the
installed programs are the head's. A warning for the installed programs is the
Mayor's to carry by `docs/delivery.md`. `docs/superpowers/specs/2026-11-12-clean-close-design.md`,
"The pin follows the pack", gives the rule.
