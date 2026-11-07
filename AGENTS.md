# Project instructions

WeForge Method is the WeForge pack: the Gas City pack by which a city works
the WeForge way, from an idea, through design and implementation, to a change
merged on the Radicle forge and delivered. It connects upstream methodologies
to the forge and the project's delivery target, and supplies the practices that
carry an open patch to delivery. Its skills and
documents are read at the moment someone acts on them, so they are plain, exact
and usable there. A change is good when work in WeForge projects goes better
because of it.

Architecture decisions are recorded in [docs/adr/](docs/adr/). A change that
meets [ADR 0001](docs/adr/0001-record-architecture-decisions.md)'s test adds an
ADR in the same change.

Decisions that bind more than one WeForge repository are recorded in weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that touches such a decision cites the record there or proposes one.

[docs/roadmap.md](docs/roadmap.md) describes the project's direction and current
capabilities.

Checks: `nix flake check`. The [Superpowers integration](methodologies/superpowers/README.md)
is kept as material for adoption; its qualification scenarios need the retired
route and do not run.

Delivery target and procedure: [docs/delivery.md](docs/delivery.md).

## Sessions

WeForge's sessions start through the weforge city on Babbie: `gc session new
claude` in `~/cities/weforge`, or `gc session new <rig>/claude` for a session in
a rig's scope. The city gives a session the WeForge pack's skills and its scope
in the planning store; weforge-commons' CONTRIBUTING.md
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) says how the work runs. `gc session new
claude` starts the core pack's pool worker, which claims work; it is not a
person's session.

A person's session is the hand, which this pack declares at the city and in
every rig. It claims nothing, never drains and waits for its charge in its first
message. `gc weforge-method hand <rig|city> <slug> [--repo <path>]
[--no-attach]` makes the change's worktree and starts it there; its help is
[commands/hand/help.md](commands/hand/help.md).
