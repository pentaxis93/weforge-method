# Project instructions

This repository is the one definition of WeForge's factory: a Nix flake that
pins Gas City, its tools and the coding agents, ships the packs and their
programs, and holds the template a city is made from. WeForge Method is its
pack: the Gas City pack by which a city works the WeForge way, from an idea,
through design and implementation, to a feature merged on the forge the project
names, Radicle for this repository, and delivered. It connects upstream
methodologies to the forge and the project's delivery target, and supplies the
practices that carry an open patch to delivery. Its skills and documents are
read at the moment someone acts on them, so they are plain, exact and usable
there. A change to it is good when work in WeForge projects goes better because
of it.

Architecture decisions are recorded in [docs/adr/](docs/adr/). A change that
meets [ADR 0001](docs/adr/0001-record-architecture-decisions.md)'s test adds an
ADR in the same change.

Decisions that bind more than one WeForge repository are recorded in weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that touches such a decision cites the record there or proposes one.

[docs/roadmap.md](docs/roadmap.md) describes the project's direction and current
capabilities.

Checks: `nix flake check`. The [Superpowers integration](methodologies/superpowers/README.md)
is a second pack in this repository, and `nix flake check` runs its tests.

Delivery target and procedure: an account's installed factory, moved by its
owner's command, in [docs/delivery.md](docs/delivery.md), which holds the other
route WeForge's own city takes until it moves.

## Branches

Kind: delivery. The canonical home is `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` on
Radicle, as `seed.weforge.build` serves it. GitHub holds a read-only mirror of
`main` and the tags, which only the mirror writes.

A change lands by a patch to `main`, once it has passed
[the elegance gate](skills/loop/SKILL.md#the-elegance-gate), `nix flake check`
passes and a model of another family than its author's has reviewed it.

Work is saved once it is on `main` there, or in an open patch there that says
when it lands. A change still in work is on its branch there, owned by an open
bead of the city's that says what lands it. Push before you end, hand off, or
restart. A branch that `main` lacks and that no such patch or bead owns is
stranded, and is discarded only on the Mayor's recorded decision.

Only a tool writes `patches/<id>`: Radicle makes it for a patch's head. There
are no submodules. weforge-commons ADR 0054
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) records the rule.

## Sessions

WeForge's sessions start through the weforge city on Babbie, and a person's
session is the hand, which this pack declares at the city and in every rig. It
takes its charge from its hook and never drains.
`gc weforge-method hand <rig|city> <slug> [--repo <path>] [--no-attach]` makes
the feature's worktree and starts the hand there; its help is
[commands/hand/help.md](commands/hand/help.md). `gc session new claude` in
`~/cities/weforge` and `gc session new <rig>/claude` start the core pack's pool
worker, which claims routed work, runs it and drains; it is not a person's
session. The city gives a session the WeForge pack's skills and its scope in the
planning store. The skill [`weforge-method.loop`](skills/loop/SKILL.md) says how
the work runs, and weforge-commons' CONTRIBUTING.md
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) holds WeForge's own arrangements.
