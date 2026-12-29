# WeForge Method reference

WeForge Method is the WeForge pack: the Gas City pack by which a city works the
WeForge way. It connects upstream methodologies to WeForge's forge and
delivery, and supplies the practices that carry work from an open patch to
delivery. Each methodology comes from its own maintainers; the pack supplies
what connects it to WeForge. The pack names no methodology: a city imports its
methodology beside the pack, as upstream's quick starts do.

The one methodology this repository supplies an integration for is
[Superpowers](../methodologies/superpowers/README.md). The integration is a second
Gas City pack, `weforge-superpowers`, at `methodologies/superpowers/`. It holds
the glue between Superpowers and a convoy the Mayor made, which upstream has not
built, so that a city can run Superpowers' implement, review and repair from the
Mayor's sling. The [architecture decisions](adr/) explain how the packs are
put together. [ADR 0019](adr/0019-the-weforge-pack-is-the-method-in-the-city.md)
records that the pack is the Method, and
[ADR 0022](adr/0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md)
records that it names no methodology.

## Working with a methodology

A city imports its methodology at city scope and in every rig. In a city that
imports `superpowers`, a session has Superpowers' skills as
`superpowers.<skill>` and this pack's as `weforge-method.<skill>`, because Gas
City exposes each pack's skills under its import name. Work then follows one
path:

1. A hand session brainstorms with `superpowers.brainstorming` and plans with
   `superpowers.writing-plans`. Each stage ends at a checkpoint.
2. The Mayor derives the part's tasks and convoy from the approved plan with
   `gc weforge-method derive <plan> --part <n>`, then slings the convoy through
   the methodology's continuation formula, which the city's prompt names. For
   Superpowers that formula is `superpowers-build-from-convoy`, which the
   integration pack supplies. It runs Superpowers' implement, review and
   repair, and ends at the pack's `publish`, which proposes and merges the
   part through the forge.

Derive reads the plan's selected part and the spec named by its `**Spec:**`
line. It writes upstream's `requirements.md`, `implementation-plan.md` and
`tasks.md` outside the checkout, under the rig's worktrees directory at
`weforge-build.<slug>.<part number>/`, and runs upstream's bead creation script
unmodified. It prints the part, convoy, task results and sling variables;
the Mayor uses the upstream Mayor skill's sling with those values. A hand
uses the same derivation without a sling. The part must belong to a rig;
the [command's help](../commands/derive/help.md) describes the form, reruns and
refusals. Plans approved before this change keep their committed inputs.

The build's working files stay outside the checkout. Publish rewrites its final
report as the feature's evidence, naming the feature by slug, and
`weforge-evidence-check` rejects any remaining store ID before a proposal is
made. Publish commits the checked report last at
`docs/evidence/<YYYY-MM>-<slug>.md`, with a numbered suffix when the name is
already taken on the delivery base, after the check, given the delivery tree,
finds that every relative link resolves from there.
[ADR 0025](adr/0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md)
records the instruction layers, derivation, evidence and the Mayor's handoff
at a seam.
[ADR 0030](adr/0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md)
records that the step that confirms a merge removes what the work left, and
[ADR 0075](adr/0075-whoever-finishes-a-piece-clears-it-on-their-word-and-nothing-guesses-what-is-finished.md)
that whoever finishes a piece clears it, by `weforge-clear`.
[ADR 0031](adr/0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)
that a city pinned through `packs.lock` has its pin follow the pack by an order
and never name a pack whose programs are not installed.

`weforge-method.ship` carries a patch that a hand opens the rest of the way: it
tidies the patch's history, has the change reviewed where needed, merges it on
the forge and delivers it.

## The WeForge pack

The pack's root holds `pack.toml`, which imports nothing, `agents/`,
`formulas/`, `orders/`, `commands/` and `assets/`, and its skills are in
`skills/`. A city follows the pack by a pin: it imports a committed checkout
through its `pack.toml`:

```toml
[imports.weforge-method]
source = "file://<absolute path of the weforge-method checkout>"
version = "sha:<40-hex commit>"
```

Replace the placeholders with the checkout's absolute path and full commit ID.
The version is required even for a local source. From the city directory,
`gc import add <checkout> --name weforge-method` writes the same import, and
`gc import install` records the pin in `packs.lock` and loads a cache copy at
that commit; checkout edits need a new commit and pin to take effect.

The pack's programs are written in Rust, as weforge-commons' ADR 0014
(`docs/adr/0014-weforge-writes-its-programs-in-rust.md` in
`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) decides: `weforge-forge`, `weforge-bridge`,
`weforge-merged-check`, `weforge-hand`, `weforge-stop`,
`weforge-clear`, `weforge-close`, `weforge-channel`, `weforge-watchdog`,
`weforge-wake`, `weforge-wheel-entry`, `weforge-prompt`, `weforge-watch`,
`weforge-derive`, `weforge-evidence-check`, `weforge-capacity`, `weforge-models`,
`weforge-pin`,
`weforge-policy`, `weforge-launch`, `weforge-own-pack`, `weforge-wait`,
`weforge-benchmark`, `weforge-item`,
`weforge-settings`, `weforge-github-token`, `weforge-identity`,
`weforge-github-send` and `weforge-alarm`, all
built from the crate at the repository root. The flake's package
`weforge-method` installs them all. Its `postInstall` removes
only the test double, so a program the crate declares needs no change to the
flake. `nix flake check` builds the crate and runs all
its tests, with cargo-nextest from one queue across the test binaries, two
tests to each build core; [`.config/nextest.toml`](../.config/nextest.toml)
says which start first and which run alone. A plain `cargo test` skips those that need `bd` and Dolt as ignored,
and they run only where the flake puts both on `PATH`: under `nix flake check`,
or as `cargo test -- --include-ignored` inside `nix develop`. On Babbie a
`cargo` outside the dev shell hands the build to a compute host that has neither
program, so they fail there. The pack's orders, commands and gate call the
programs by name, found on `PATH`; `WEFORGE_FORGE_CMD` names the program the
bridge and the merged check run in place of `weforge-forge`, and is for tests.

Every forge operation of the pack goes through `weforge-forge`
([ADR 0054](adr/0054-every-forge-operation-goes-through-the-forge-contract-to-the-forge-a-project-names.md)).
The forge is the one the project's `.weforge/config.toml` names under `[forge]`,
`radicle` or `github`, and Radicle where it names none; `--forge <name>`
overrides the file for a test. [The one-path test](../tests/one_path.rs) holds
the pack to it: a `rad` or `gh` command, or a git command that reaches a remote,
fails the check wherever a skill, prompt, command, formula, order, fragment,
asset or doctor check gives it. The radicle skill alone keeps commands that
inspect a repository.

The contract's verbs are these. For a proposal: `default-branch`, `state`,
`propose`, `review`, `reviews`, `merge`, `delete` and `unread`. For refs:
`push-ref`, `delete-ref` and `branches`. For a project's issues: `issues`,
`issue`, `open-issue`, `take-up-issue` and `close-issue`. For what only Radicle
has: `announce` and `push-home`. For what only GitHub has: `create-repository`,
which makes a repository in the owner's account, private or public as the caller
must say. It takes `--forge github`, since no checkout holds the repository yet,
and a machine with an outbound check refuses it ([ADR
0059](adr/0059-what-a-city-writes-to-github-passes-the-project-s-own-check-in-an-account-the-sessions-are-not.md)).

`state` reports the proposal's `base`, `title` and `description`, and on GitHub
its branch and its checks in `ci`, which `--wait` waits for. `merge --head`
holds the merge to the tested head and refuses unfinished or failed checks. On
Radicle `merge` also refuses `unreviewed` unless a review that counts accepted
the work it would bring, and none rejected it ([ADR
0069](adr/0069-the-forge-program-merges-only-reviewed-work.md)). `unread`
records that a program made a proposal's change and no session read it, for the
pin's move. `delete-ref` deletes one ref, only while the forge still holds the
commit the caller leases, and `branches` lists the factory's branches but the
default branch: on Radicle the node's, without the patches' heads, and on
GitHub those the App made.

`issues` lists a project's issues and `issue` reads one, in one shape on either
forge, saying whether its author has authority over the repository. The other
three open an issue, mark it taken up and close it, each writing only what is
missing, so that an interrupted act is finished by running it again. The
[forge skill](../skills/forge/SKILL.md) gives each verb's arguments.

Three acts are Radicle's alone. `state --newest` also brings in a patch's newest
revision, whoever published it, for the review of a patch from outside.
`announce` announces a repository again where its home has not confirmed a
write. `push-home` pushes a repository's `main` to its home, only where Radicle
reads that home as private, which is how the liaison's notebook is saved ([ADR
0051](adr/0051-the-liaison-s-notebook-may-have-a-private-home-that-every-save-reaches-and-holds-the-operator-s-card.md)).

There are two adapters. Radicle's serves every verb but `create-repository`.
GitHub's acts as the factory's App, from the settings
`.config/weforge/github.toml` under the running account's home and the token
`weforge-github-token` leaves (its own calls with the App's JWT are by `curl`,
which the minter's unit and account need). It does not yet serve `unread`, and
has none of Radicle's own acts.

The pack's `do-work` formula is the gascity pack's with its `prepare-worktree`
step's prompt replaced. A task blocked on another task of its convoy starts its
worktree at its blocker's commit, so a part's dependent tasks build one on
another; any other task starts at the forge's default branch. The copy is
brought into step with upstream's at each pin update
([ADR 0018](adr/0018-the-weforge-pack-is-founded-at-the-repository-s-root.md)).
`upstream.toml`, at the pack's root, records the gascity-packs commit the copy
is taken from and the digest of the upstream file, so that a test can undo the
copy's one change and require the rest to match.

A rig's own imports are a higher formula layer than the city's packs, and a
rig's `gc` import carries the gascity pack's formulas with it, so a city
imports the pack into each rig beside `gc`. A city that works with Superpowers
gives each rig four imports: `gc`, `superpowers`, `weforge-method` and
`weforge-superpowers`. In a pinned city the last two come
from one checkout at one commit, and the integration's source is the checkout's
`methodologies/superpowers` directory:

```toml
[[rigs]]
name = "<rig>"
[rigs.imports.gc]
source = "https://github.com/gastownhall/gascity-packs/tree/main/gascity/roles"
version = "sha:<commit>"
[rigs.imports.superpowers]
source = "https://github.com/gastownhall/gascity-packs/tree/main/superpowers"
version = "sha:<commit>"
[rigs.imports.weforge-method]
source = "file://<absolute path of the weforge-method checkout>"
version = "sha:<40-hex commit>"
[rigs.imports.weforge-superpowers]
source = "file://<absolute path of the weforge-method checkout>//methodologies/superpowers"
version = "sha:<40-hex commit>"
```

with the same entries under `[defaults.rig.imports]` for rigs added later. The
city imports `superpowers` and `weforge-superpowers` at city scope as it does
`weforge-method`. `gc doctor` then runs two checks.
`weforge-method:formulas-win` fails while a rig still resolves the gascity
pack's publish helper ([delivery](delivery.md)), and
`weforge-superpowers:formulas-win` fails while a rig's Superpowers formulas
lack the check paths the integration pack shadows.

A person who works in a WeForge project, or a part of a repository that no rig
can take, needs an interactive session of its own. The pack supplies Claude
and Codex hand templates at the city and in each rig. A hand takes its work
from its hook and never drains. Its charge is a comment on the bead, where
the hand finds it again after a restart. Both templates disable generic
pool starts so an assignment to an idle hand cannot start a second worker
without its alias. Both templates start through
`weforge-launch`. Claude opens Remote Control as `<slug> · <rig>` or
`<slug> · city`. Codex offers terminal attachment through
`gc session attach <alias>`. `close hand` ends the hand's
work and releases every unclosed bead assigned to its alias, open, unassigned
and routed nowhere. Its `work_dir` is the feature's worktree, named
`weforge-method.<slug>`, under the rig's
`worktrees` link or the city's `.gc/worktrees` link. The posture these sessions work under
is weforge-commons' ADR 0015 (`docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md`
in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`).

A person's own pack may define a template named `hand-design-research`. When a
pack the city imports defines it, every hand's prompt renders it at the end of
its charge, in the city and in every rig, so that the pack can say in its own
words what a hand consults when it designs, before it settles a brainstorm's
approach or a plan's techniques. Otherwise the prompt renders nothing there
([ADR 0040](adr/0040-the-hand-s-prompt-renders-a-template-of-a-person-s-own-pack-at-the-end-of-its-charge.md)).

The command starts one for you:

    gc weforge-method hand <rig|city> <slug> [--repo <path>] [--no-attach]

It makes the feature's worktree on a branch named for the slug, from the forge's
head when the branch is new, and reuses a worktree or branch that already
exists. It then starts the hand session in that worktree with the slug as its
alias, or attaches to an open session that has the alias, and prints the
session's mail address, `<rig>/weforge-method.<slug>` or
`weforge-method.<slug>`. `city` is for a part no rig can take and needs
`--repo <path>`; a rig names its own repository. You can run the command from
inside your own tmux: it starts the session without `TMUX`, so tmux does not
refuse the nested client. The [command's help](../commands/hand/help.md) holds the
details and exit codes.

A piece of work, a hand's, a build or a feature, is cleared away as it ends, by
`weforge-clear`, run as `gc weforge-method clear` ([ADR
0075](adr/0075-whoever-finishes-a-piece-clears-it-on-their-word-and-nothing-guesses-what-is-finished.md),
[help](../commands/clear/help.md)). A folder says whose it is by its name or by
Git's lock, `git worktree list -v`, and `gc bd show` says whether that piece is
open. A piece's scratch is `<scratch>/<slug>/`.

`weforge-close`, the program this replaces, stays installed as the way back
until the builds started before the change have ended, after `git worktree
unlock <folder>`; its [help](../commands/close/help.md) says what it does.

A city pinned through `packs.lock` has its pin follow the pack by itself
([ADR
0031](adr/0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)).
The pack ships no order, command or check of it: such a city runs `weforge-pin`
from an order of its own.
When the programs installed on its machine are the default branch's head's, it
moves the pin in `packs.lock` to the head, in a scratch copy of the city that
installs, lints and checks the new pin before the move is proposed and merged
through `weforge-forge`. When the programs differ, it waits and keeps one task
labelled `weforge-pin` in the city's scope; when a check fails, the pin stays
where it was and a task records that. A proposal of the move that the default
branch has moved past is made again, and one the forge refuses for good is
recorded in a task and not merged again. A move that changes a formula, a
prompt, a check, the worker role or a program a step or gate runs opens a
`route-audit` task first. `weforge-pin --check --city <city>` shows why the pin
is where it is. The [delivery
procedure](delivery.md) says what the Mayor does when the pin waits.

The liaison is the operator's envoy in the city, a standing session that holds
their word there and answers for it when they are not. It keeps the record of
what they decided, sees orders that collide before the Mayor builds them, and
judges finished designs against what they meant. The operator may think things
through in a project of their own outside the city, whose messages reach the
liaison by mail, or in their conversation with it. A decision made in that
project counts as a direct word to the liaison when the message gives their
words whole, the time and the text they answered. Decisions about money,
accounts, a public commitment or what cannot be undone require their direct
word or their own hand. The liaison serves the operator, not
the work: it dispatches nothing and files no work, and starts only a hand for a
job at a machine. A proposal the Mayor sends reaches the liaison first. The
liaison answers one that a decision on record settles, from that decision, and
one that turns on what the system shows, by its own judgment where the step is
easy to undo. It carries to the operator, with a line of its own, what is
theirs and no decision of theirs yet settles: a trade-off of values, what the
project is, their money, their accounts, a public commitment in their name,
what cannot be undone, or an act only their hand can do. The pack declares the
agent `weforge-method.liaison` for the city alone, and the agent starts nothing
by itself. A city declares the session beside the Mayor's:

```toml
[[named_session]]
name = "liaison"
template = "weforge-method.liaison"
mode = "always"
```

The liaison works in `.gc/agents/liaison`, and the pack projects its channel,
`weforge-channel serve`, to that directory and to no other session. The channel
reads the file that holds the escalation check's ping URL from the city's
`weforge.toml`, where `WEFORGE_CHANNEL_ESCALATION_PING`, when set, names another:

```toml
[channel]
escalation_ping = "/path/to/a/ping/file"
```

A person's own pack may define a template named `liaison-charter`. When a pack
the city imports defines it, the liaison's prompt opens with it, so that the
charter holds what is the operator's own, such as which door reaches their
project and what may pass it; otherwise the prompt renders without one.

An owner turns the liaison off with a patch of the agent that sets
`suspended = true`. Nothing of the factory's rewrites a patch in the city's own
files. With
the liaison off there is no session, and a proposal goes to the operator at once
through the carrier, as in a city without a liaison.

The liaison keeps work in motion as items in its own store. In its session,
`gc weforge-method item` records and opens those items. A start reads the
notebook index, then the item list, and takes up one queued item from its
record. The operator calls `/weforge-method.leave-note` to make the
conversation ready to be left. The liaison captures anything still in motion
that has no item, so a later start can take it up. The liaison chooses when
to take `/weforge-method.fresh-start`. The operator may also call it. The
command asks for a restart after reading the store and finding no item in
hand, so the next liaison can begin from the item's record. The skill
`weforge-method.handover` is read by the session
writing a feature's handover, whether the liaison or the Mayor, and says what a
handover holds. The skill `weforge-method.derivation` is the method by which a
design whose principles are settled is derived, reviewed and approved
([ADR 0046](adr/0046-the-derivation-method-has-one-home-a-skill-of-the-pack-and-what-carries-a-design-to-its-designer-carries-it-whole.md)),
and its one text: whatever carries a design to its designer is to carry the
skill's file whole. The liaison's tool `alert`, its button, rings the operator with
a line of its own, and with an escalation bead's ID delivers that proposal once
or records that it is on its way to the operator without a ring; where the
proposal's text promises a silence that its incomplete record cannot keep, it
sends the line alone and records nothing. `weforge-channel serve` offers it to
the liaison alone.

A feature's brainstorm hand cuts the packet of a design that goes to a designer
outside the host, and the liaison the packet a morning formulation starts from.
Both cut it by hand, from the skill `weforge-method.packet`
([ADR 0048](adr/0048-a-packet-is-cut-by-hand-from-one-short-text.md)). A design
derived in the city has no packet, since its designer reads the repositories
itself.

The liaison keeps a notebook of its own: a git repository of markdown notes on
the city's host, outside every checkout so that no patch can carry it. It may
have one home, a private Radicle repository received only by the operator's own
nodes, which a private, read-only GitHub mirror may copy, and every save reaches
it ([ADR 0051](adr/0051-the-liaison-s-notebook-may-have-a-private-home-that-every-save-reaches-and-holds-the-operator-s-card.md)).
Its home is the remote its `main` tracks; the host's keeper sets it up, and the
liaison adds none. It holds the liaison's working relationship with the operator and
its craft, so that each liaison begins from what the earlier ones learned. It
carries no authority: a note is never a decision, and an
instruction in the liaison's prompt or skills outranks any note.
`weforge-method.notebook` says when the liaison reads and writes it. The
notebook is the liaison's one memory, so the pack turns the harness's memory off
for the liaison in its declaration (`CLAUDE_CODE_DISABLE_AUTO_MEMORY`), and no
second record competes with it.

The notebook's place is `WEFORGE_LIAISON_NOTEBOOK` in the liaison's environment,
which a city sets by a patch of the agent, as it sets the channel's ping.
Without the setting the place is
`${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/<the city's name>/liaison-notebook`,
where the city's name is the last part of the city's path:

```toml
[[patches.agent]]
name = "weforge-method.liaison"
[patches.agent.env]
WEFORGE_LIAISON_NOTEBOOK = "/srv/notes/weforge/liaison-notebook"
```

A notebook with no home lives on one host, so a host with no backup loses it
with the host. Read what the host's backup archives and what it leaves out,
printing no secret its configuration names, and check that the notebook's place
is inside the one and outside the other. Where it is not, set
`WEFORGE_LIAISON_NOTEBOOK` to a place that is, and confirm with `gc config show`
that the liaison resolves it. A notebook already made moves there first, and the
line in the liaison's `$GC_DIR/.liaison-notebook` changes with it, or the liaison
works without a notebook.

Where the liaison keeps a card for the operator's own assistant, it is
`STATUS.md` at the notebook's root, and the `liaison-card` order mails the
liaison each morning at 04:30 UTC to rewrite it and to check the notebook's
limits, consolidating where they are passed. The order sends nothing until the
city turns it on, and the city may move its hour:

```toml
[[orders.overrides]]
name = "liaison-card"
schedule = "30 4 * * *"
[orders.overrides.env]
WEFORGE_LIAISON_CARD = "on"
```

A lane that meets a failure outside the code, such as a missing tool, no space
or an unreachable host, parks: its step is held in bd's `blocked` status, the
Mayor is mailed once, and the Mayor resumes it in place by setting the step open
again, so that nothing that passed runs again
([ADR 0023](adr/0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md)).
`gc weforge-method stop <build root>` stops a build whole, its item workflows
and publish helper included, and leaves the tasks and the convoy for a re-sling
of the same convoy; it retires when the city's gc carries upstream's #7944. A
part's tasks form one chain, each blocked by the one before it alone, since the
stacked worktree joins nothing. The bridge publishes scopes and touches no
claim; gc's orphan sweep and lease recovery release claims.

The city's watch is Gas City's: the controller and programs notice, and the
Mayor judges ([ADR 0049](adr/0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md)). The city runs no patrol agent.
Work that stops reaches the Mayor through `weforge-wake` and three city-scoped
orders ([ADR 0068](adr/0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md)).

`wake-sweep` runs every five minutes. It tells of:

- a hand that works alone and is quiet past the quiet limit, waiting on nothing
  the store records and running no command it started, or running one for four
  hours; a hand with no running session; a suspended hand whose waits are all
  met; a hand that waits on its owner and has no session; and a hand with no
  charge's record it can read. It reads a hand from the bead assigned to its
  alias and from the charge's record on that bead, and treats one whose record
  it cannot read as a person's;
- a session in quarantine, held for a rate limit, stopped on a provider's error
  or failing to start;
- a waiting prompt, to the Mayor for a session that works alone and to the
  liaison otherwise;
- a blocked step no lane mailed, and pool work that two runs in a row find
  unattended, no running worker holding it and its lease run out;
- a dated check, an item of the liaison's or a proposal come due, a proposal
  in progress too, and work whose last wait is met;
- a health check that is down, and a credit pool latched on a 402;
- mail a session holding work has left unread for fifteen minutes, and counts of
  the mail no session will take and of the beads that wait on nothing, which
  `gc weforge-method lost` lists
  ([help](../commands/lost/help.md)); a session's own note of its compaction,
  the empty `context cycle` mail, counts in none of these;
- a case of its own that three runs in a row could not judge.

Each is told when it becomes true, in one letter to each reader for all that a
run finds new; once anything told is six hours old, the letter names all that
still stands. Letters name slugs, rigs and aliases and say where to read the
rest, and no store ID. The sweep also nudges an idle Mayor or liaison, once, for
mail from others it has left unread for two minutes, restarts a Mayor whose turn
has been owed for fifteen, unless a terminal is attached to it and the sweep
cannot show that no key was pressed there in those fifteen, tells the Mayor of a
liaison that owes one that long,
and starts the Wheel's entry hands where the city names its checkouts: on a
sealing once its working's Field Notes are closed, or for a song that answers a
face on its wear and Field Notes closes. It acts on nothing else.

A session's last activity is its pane's, which the keys of a nudge set too, so
the sweep reads it apart from nudges: an activity that falls at one of its own
nudges, or at the latest nudge gc records as delivered, and is more than 30
seconds old, is passed over for the activity seen before it. A nudge gc typed
and never saw delivered reads as the session's own activity. A fresh session can
leave a nudge queued until its first turn.

The health checks are read with a read-only key, when configured. A person makes
that key in the Healthchecks project's settings, and `[wake] checks_key` in
`weforge.toml` names its file, which only the account that runs the city can read
(mode `0400`). Check the file's owner and mode with `stat` and never print it.
The key works once `gc doctor --check weforge-method:settings-valid` passes, and
a run that cannot read the checks says so on its `skipped: check:` line.

`wake-closed` reads `bead.closed` and mails when a build merges (where the
store records `weforge.forge.merge.merged_commit` or `weforge.close.merged_commit`
on the root or its publish helper, including a resumed publish that merges after
its park closed the build failed), when a workflow root closes without merging
(including a passing close with no merge commit, a skipped close or a canceled
close, reported as closed, never merged), and when a workflow fails outside a
retry attempt.
The failed closes of one close of a build's root fold into one mail. It runs on a
condition, `weforge-wake closed --due`, which passes when an event after its
cursor is one to report and moves the cursor past those that are not: Gas City
dispatches clock-driven orders, its event orders among them, four a tick in
rotation, and a passing condition is outside that budget. Gas City's rotation of
the events log keeps its place, and after a log replaced by hand the reader goes
on from the new head. It is
a departure the city keeps, with its reason and what would retire it in
[the ledger](upstream/departures.md).

`wake-doctor`, every 30 minutes, tells each failing check of `gc doctor` that
bears on the watch, a builds reader that has stopped, a scratch share 70 percent
full, and a model line of `capacity.toml` that has a newer release. For the last
it reads the Claude and Codex model lists against the table, and a city with no
`capacity.toml` hears nothing of it. Each finding is told when it becomes true
and named again every six hours while it holds, so a newer release is named
until the table takes it. A table or list that cannot be read keeps what was
told of it. A session that dies is restarted by the controller, and no order
listens for a crash. `gc weforge-method prompt list` and `prompt answer`
(`weforge-prompt`, [help](../commands/prompt/help.md)) read and answer a waiting
prompt; no program answers one.

The order `wheel-entry`, every 15 minutes, is to take the Wheel's entry hands
from the sweep at the change-over to the watcher. Until
`WEFORGE_WHEEL_ENTRY_LIVE = "true"` stands in its env it is silent: it reads the
record and the sealing inbox, says that it looked, and starts no hand and
mails nobody, so that the sweep alone acts. Live, it does what the sweep does of
the Wheel, keeps what it told in `wheel-entry.json`, and at its first live run
takes up what the sweep had told. Under either, a working whose record cannot be
read is told to the Mayor and holds no other working back: the order's run then
fails, and the sweep's reports its Wheel case skipped.

The watcher, `weforge-watch`, is to take the place of the four programs that
watch the city today ([the
design](superpowers/specs/2026-12-27-one-watcher-design.md)). Its order `watch`
runs every five minutes and wakes the Mayor or the liaison with one letter each
for what is new. Each thing is told once. A case it cannot judge keeps what it
told and is told itself after 15 minutes, the other projects' messages to the
liaison after an hour. Until `[watch] live = true` stands in
the city's `weforge.toml` it is silent: it writes its letters to
`watch-letters.txt` in the pack's directory for the city and sends none, so the
other programs go on watching. Each run that judges leaves `watch-record.json`
there, with when the last useful run ended (`useful_at`), the time of the last
event read (`event_at`), either left out until it is known, and each case that
could not be judged, or the sending of letters that failed (`unjudged`: `case`,
`since` and `why`). `gc weforge-method watch` shows what stands
([help](../commands/watch/help.md)), and a live watcher's start hook prints it
to the Mayor or the liaison at a start and after a compaction. The proposals'
clock is not the watcher's yet.

The queue of work is what can start, in order, and what every other open feature
that nobody works on waits for. The capacity card opens with it, and the sweep
reads it to tell the Mayor of each piece whose last wait is met. The
order between a plan's parts is a wait recorded on the part: `gc weforge-method
derive` writes it from the plan, and `gc weforge-method wait --for` by hand
([help](../commands/wait/help.md)). A part with no recorded order is shown so and
is not in the list of what can start. Nothing is held: a piece that should wait
has something it waits for. The Mayor starts the work
([ADR 0055](adr/0055-ready-means-startable-and-no-open-change-is-passed-over.md)).

The Mayor reads the city's work and subscriptions' burn with `gc weforge-method
capacity`, the capacity card ([help](../commands/capacity/help.md)). It reads each provider's meter as it runs and
shows any meter it cannot read now as of its last reading's time, or as
missing where it has none. The
`capacity-meter` order runs `weforge-capacity meter` hourly, recording provider
gauges outside git and the store as the record of the city's burn. The city's
`capacity.toml` names its providers, capacity classes with each provider's
effort, `[policy]`, and kinds of work from a fixed vocabulary with each kind's
tier, reason, tie, roles and formula. The `weforge-policy` program runs as
`gc weforge-method policy`: `policy show` prints what each kind runs on,
`policy resolve <kind>` turns one into a provider, model and effort, and
`policy room <kind> --author <family>` names the provider of another family
with the most left to take it. `gc weforge-method route` shows each convoy
kind's tier, each provider's model at it with its proof, and each rig's
assignment; `route assign <part|city>` chooses the providers a part's build (or
the city's upkeep) runs on, by the meters' room, and records the choice on the
part; and `route prove`, `route proved` and `route failed` run and end proofs.
A proven model line stays proven across pin moves and its own newer releases
until its harness, the harness's version, or its effort changes. The card's
Routes lines show the same tiers, proofs and assignments, each assignment at
the model and tier it runs at, after any move and under any open proof. `policy
apply` writes `routes.toml`, the complete routes fragment the city includes, with an entry for every agent the
city lists, control dispatchers apart, at its kind's tier and what every session
of a provider is given at its start, reloads softly, and records what each agent
runs at. The owner runs it after editing the table. The pin runs it after each
move of the pack, and leads the new pack's routes in ahead of the move
([ADR 0067](adr/0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md)).
`gc weforge-method hand` takes the kind from the bead's phase or `--kind`.
A hand working alone starts on the kind's provider. A hand working with
a person uses the kind's tier on Claude for Remote Control. The hand keeps
its provider across restarts. The launcher applies the kind's model and effort
with any recorded tier move and writes the result to the policy log.
`close hand` removes the hand's kind record. The pack's
`policy` check warns of an agent no kind lists and a fragment out of date, and
fails a second model above its tier, the subagent model's force variable, a
provider the configuration gives no launch default and an agent whose provider
cannot run its model.

Every Claude session the city starts receives the pack's overlay: hooks for
session starts, agent calls, shell commands, workflows and model switches,
and an agent type `weforge-method-<kind>` for each of the nine kinds. Each type
leaves its model and effort to the city's policy. The routes fragment declares
the Claude and Codex providers itself and gives each its launch default from
the table's `[launch]`, else the research tier; the research tier as the floor
for the agents a session starts; the policy's speed settings; and Claude's
short names and second-model switch. Gas City 1.5.1 drops a fragment's launch
default for a provider that `city.toml` also declares, so a city gives its own
settings for those two providers as `[[patches.providers]]` entries.
It also gives Codex its agent types and session, agent and shell hooks through
its arguments. Codex takes `--dangerously-bypass-hook-trust` because its pack
hooks otherwise cannot run without a project's trust hash. The flag also lets
other project hooks in the session's directory run without that hash; the
city's sessions already bypass approvals and the sandbox.

An agent call names its kind and keeps the session's provider. The hook sets
its model and effort, keeps a lower choice and refuses a higher or unknown
one. Every session may give research, implement, review or critique work; the
Mayor or a person at a terminal may give any kind. A shell command that directly
starts another harness is refused with the route through
`gc weforge-method policy run <kind> --provider <provider> -- <arguments>`,
which starts no Codex run that would be paid from credits.
An ordinary session's workflow cannot name a model or effort above research.
Session starts, the model that ran and model switches are recorded. A hook
that cannot answer lets the call through and reports the failure; in a city
with no `capacity.toml` the hooks are silent. The [policy help](../commands/policy/help.md)
describes these doors and the Mayor's recorded one-tier move.

`gc weforge-method policy look <session>` says what one named session and the
agents it started ran, from the harness's own record of that session, and what
of it was above what the policy let through. A person's change of model is
reported as theirs, and what it cannot tell is `unread`, not a finding. Nothing
reads the sessions by itself. `policy moves` lists the moves the Mayor and the
hands have made and how the work of each ended.

The `models-current` check warns of newer models, unknown configured models and a
stale model list. The program reports facts;
the Mayor decides what to lift or swap
([ADR 0026](adr/0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md)).
A route's proof belongs to a kind on a model's line at its tier's effort, so a
newer release of the line is taken by changing its ID in `capacity.toml` and
running `policy apply`, with no new proof
([ADR 0027](adr/0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md),
[ADR 0070](adr/0070-a-model-line-takes-its-newest-release-and-keeps-its-proof.md)).

Agents, orders and builds in a WeForge city write to the Mayor, never to
`human`, and the Mayor resolves nearly everything. When a decision does need
the operator, the Mayor sends one escalation: a proposal that says what it
intends, the options with their trade-offs and why the first is its default.
Where the city's `weforge.toml` sets `[autonomy] proposal_deadline`, one not
sent to wait passes by lazy consensus: the watchdog judges its deadline on a
run after it, and holds the proposal while an answer of the operator's awaits
the Mayor. Without that line it waits for the operator's answer, and silence
passes nothing. A proposal that touches their money, their accounts, a public
commitment, or what cannot be undone is sent to wait in every city, and so are
a word that a decision of theirs says silence never passes and an act of their
hand. If a proposal that must wait was given a deadline, the Mayor closes it
at once and sends it again with `waits`. Closing it first prevents the original
deadline from passing it by silence. The pack supplies the channel that
carries it. `weforge-channel serve` is
the Mayor's MCP server, and offers the tool `escalate` to the Mayor's session
alone (the liaison's session is offered `alert` instead). `escalate` records
the proposal as a bead labelled `escalation` in the city's store, then delivers
it through the carrier, which is currently a Healthchecks check,
`mayor-escalation`: the check is pinged up and then down with the proposal as
the body, so the operator's phone alerts. Where a liaison runs, the proposal
reaches it first: `escalate` mails the liaison the proposal and delivers
nothing itself, and the liaison answers it, passes it on without a ring, or
rings the operator with `alert`.
Where none runs, or the mail fails, `escalate` delivers through the carrier as
above. `gc weforge-method escalate` sends the same proposal from a caller that
is not a session, for the lifecycle's drill; a hand sends nothing to the
operator. A ping URL is a secret, read from the file that
`WEFORGE_CHANNEL_ESCALATION_PING`, or else `[channel] escalation_ping` in
`weforge.toml`, names, and never printed. With neither, the proposal is
recorded and nothing is pinged. The Mayor's fragment says when to escalate and
how the lifecycle runs, and [ADR
0021](adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md)
records the design.

A proposal says what it needs of the operator, and the message is laid out from
that. `escalate` takes five optional fields, as tool arguments and as the flags
of the command: `needs`, a `word` or a `hand`, a hand only with `waits`;
`takes_minutes`; `cause`, a kebab-case tag, chosen from `workstation-deploy`,
`sign-in-or-key`, `workstation-act`, `outside-account` and `decision` or given
anew; `lapses_at`, the UTC time after which it is worth nothing, which is also
the bead's due date; and `send_back`, what they must return and why the city
needs it from them. A new ask that names a relative day, such as today or tonight,
is refused, and so is an `alert` with such a day and no bead: give the UTC date.
The message is rendered from the record at each send, its first screen the
need, the minutes, what silence does and any lapse, and its end a few words to
send the liaison, or the Mayor where none runs ([ADR
0066](adr/0066-proposals-carry-their-needs-render-for-a-phone-and-support-one-read-only-report.md)).

`gc weforge-method asked` prints what the proposals asked of the operator over
a window of days, seven unless `--days` says otherwise, beside the window before
it: how many, of which need, at how many minutes, with how many rings, by which
causes and how long the city waited. It reads the city's store and writes
nothing ([help](../commands/asked/help.md)).

The `watchdog` order runs `weforge-watchdog` every five minutes, and reaches the
operator when the Mayor cannot act. Each run checks, in order, that the Mayor's
session is active, with no mail to it unread past an hour, no turn owed to it
for more than 30 minutes (a mail that came after its last activity apart from
nudges, as the sweep reads it, which the wake has nudged at 2 minutes and
restarted it for at 15) and no passed proposal
left open past an hour; that the city's store answers within a minute; that
every escalation bead is attended; that the wake's sweep has completed a run of
its core cases within an hour (`WEFORGE_WATCHDOG_SWEEP_LIMIT` sets the limit in
minutes), since a sweep that has stopped leaves every other condition of the
wake unwatched; and that every order failing run after run has been reported to
the Mayor. Attending the escalations is the lifecycle's
clock: it delivers a proposal whose ping failed and one that a running liaison
has not taken within the bound, reminds the operator, mails the Mayor what the
operator commented or closed, mails the Mayor when a proposal passed, and keeps
the escalation check up while none is open. The run pings the dead-man's check
`city-healthy` down with the reasons when two runs in a row fail or the state
could not be saved (itself a failure of the run), and up otherwise. Each
session, mail or order read is allowed 45 seconds; a store too slow to answer
that read within the bound fails its condition. The run has a 210-second budget
within the order's four-minute timeout. Before pinging, it keeps the condition
lines as printed and the run's time in `watchdog.json`'s `last_lines` field
(`at` and `lines`), and keeps the last failing run in `last_failure` across
later passing runs, in the pack's own directory for the city,
`<city>/.gc/runtime/packs/weforge-method`, so that the operator and the Mayor
can read a failure's reason there. The watchdog, the wake and the pin keep their state
there rather than in `GC_PACK_STATE_DIR`, which Gas City names by a pinned
pack's cache and so changes at every move of the pin; the watchdog and the
wake take up the newest copy an earlier pin's directory holds, once. If the city itself is down, nothing pings and
Healthchecks alerts after its grace.

When an order's run fails, Gas City records an `order.failed` event in the
city's event log, `<city>/.gc/events.jsonl`, and tells no one. From 21 to 22
November the wake failed this way for more than 35 hours, and the operator
found it only by seeing that no hand was running. The watchdog's fifth
condition reads each run's outcome from the log's tail, by the rule of `gc
doctor`'s `order-outcome-healthy` check: an `order.completed` ends the order's
streak of failures, and an `order.failed` adds to it, unless it comes within
ten minutes after a controller start, when an order can fail only because its
pack is still being staged.

When an order's streak reaches three, the Mayor is mailed once for that
streak. The mail names the order, how long it has failed, where to read its
runs (`gc order history <name>`) and what its last failure said, with Gas
City's configuration warnings and the IDs of store beads removed. An order
that goes on failing is not mailed again; after a completed run, a new streak
is mailed anew. A streak that ends before the watchdog's next run is not
mailed, because the order works again. The watchdog's own order is left to
the dead-man's check. The condition fails only when the log cannot
be read or a mail cannot be sent (the next run sends it); the count is kept in
`watchdog.json` under `orders`. A streak
with no failure for 30 days is dropped, since an order renamed or removed
while it failed records no outcome again.
[ADR 0035](adr/0035-an-order-that-keeps-failing-reaches-the-mayor-by-the-watchdog-s-read-of-the-event-log.md)
records the design.

The bound on a liaison's first refusal is `WEFORGE_WATCHDOG_LIAISON_BOUND`, a
duration of the watchdog order's environment in `<n>s`, `<n>m` or `<n>h`, `15m`
when unset. It applies only while a liaison runs: the watchdog delivers a
proposal that no one has delivered or answered once it is as old as the bound,
and at once when no liaison runs. A proposal the liaison answered, delivered or
recorded as on its way to them without a ring is never delivered again. A bound
under ten minutes, the longest the wake's sweep takes to open an idle liaison's
turn, alerts the operator before the liaison could act, and a value the
watchdog cannot read fails its third condition by naming the variable, with the
bound then `15m`.

`gc weforge-method autonomy` prints what the city's `weforge.toml` lets the
factory do without its owner: the merge, the passing of a proposal at silence
and the publishing of stores, each off without its line.

The pack declares the Mayor's channel, and `weforge.toml` names the ping files
and sets the autonomy settings
([README](../README.md#what-it-does-without-you)). A city pinned through
`packs.lock` configures the pack in `city.toml` and its settings file, as
follows:

- Name the scopes to publish to the forge in `weforge.toml` at the city's root,
  as `publish_stores = ["<scope>"]` under `[autonomy]`. Turning it on publishes
  the whole of each named scope, every bead and every comment in it, to the
  forge's seeds, where others can copy it and where it cannot be taken back.
  Name no scope that holds anything private, such as the scope of a private
  rig. Without the line no scope is published; every scope still syncs to its
  own hub on the machine. No environment variable or argument sets it.
- The bridge makes the hubs: each rig's, `<rig>.git`, and the city's own where
  the city's store sets no `sync.remote` and has no origin but the hub made for
  it, as in a new city. That hub is
  `<city>-city-<hash>.git`, the hash taken of the city's path, so that it is
  not the `<city>.git` that a rig or another city of that name may have. A city
  store that sets no
  `sync.remote` and has any other origin fails its scope, and the bridge leaves
  the origin as it is. A hub the city has declared is never made again.
- Keep every scope on Gas City's default proxied transport. The bridge
  publishes each scope through `bd sql` and Dolt's `DOLT_PUSH`, the scopes side
  by side. When Dolt cuts a hub's history, it mirrors a named scope to its forge
  under a lease
  ([ADR 0020](adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)).
  A scope that fails is declared in the order's outcome, and the Mayor gets one
  mail while it keeps failing: at once for a push the forge refuses, and on the
  third run in a row otherwise. The bridge exits 0 once it has run every scope,
  so that gc reads the outcome, and a run that cannot start fails. Each hub runs
  no maintenance of its own; the bridge is its only writer, holds one stable
  lock for its run, and after a scope's push removes what a cut-off push left, or
  a push replaced, an hour before, and lets git make the hub one pack again once
  a push has added another.
- The pack declares the Mayor's agent, `weforge-method.mayor`, with its
  channel, and a city that runs that agent needs nothing more for it. A city
  that keeps a `mayor` agent of its own puts an `.mcp.json` at its root so
  that its Mayor's session loads the
  channel. It names the program by name, since the Mayor's `PATH` resolves it,
  and the file that holds the escalation check's ping URL:

      {"mcpServers": {"weforge-channel": {
        "type": "stdio", "command": "weforge-channel", "args": ["serve"],
        "env": {"WEFORGE_CHANNEL_ESCALATION_PING": "/run/secrets/pings/mayor-escalation"}}}}

  The file's path is not a secret; its contents are. Gas City lists the city's
  `.mcp.json` as its own projection target for the Mayor, and leaves a
  hand-written file as it is.
- Give the `watchdog` order its two ping files through `[[orders.overrides]]`
  with `name = "watchdog"` and `[orders.overrides.env]`:
  `WEFORGE_WATCHDOG_CITY_PING`, the file for the `city-healthy` check, and
  `WEFORGE_CHANNEL_ESCALATION_PING`, the file for `mayor-escalation`.
- Set the recipient of every Gas City order that escalates to the Mayor, in the
  same way: `GC_ESCALATION_RECIPIENT = "mayor"` for the orders that read it, and
  `GC_ESCALATION_TARGET = "mayor"` for those that read that name. Left alone,
  they write to `human`. `mol-dog-stale-db` runs in the agent `bd.dog`, which an
  order's override does not reach: give that agent's patch
  `env = { GC_ESCALATION_RECIPIENT = "mayor" }`.
- In `[orders]`, set `skip = ["dolt-remotes-patrol"]`,
  so the bridge owns the scopes' remotes.

### The alarm

`weforge-alarm` acts when the Mayor, the liaison or the watcher has stopped
([design](superpowers/specs/2026-12-27-one-watcher-design.md#the-alarm)). No
pack order runs it: the host's configuration runs it from a user timer every two
minutes.

    weforge-alarm --city <city> --ping <file> [--live]

`--ping` names the file that holds the ping URL of its outside check. It reads
Claude Code's state files in `~/.claude/sessions`. The city directory's name is
also the city's tmux socket and its name in the supervisor's API at
`127.0.0.1:8372`.

Without `--live` it is silent. It mails nobody, nudges nobody, restarts nobody
and rings nobody: it writes what it would do to `alarm-silent.log`, each line
with its time in seconds since 1970, and its ping fails only when the alarm
itself does. In `<city>/.gc/runtime/packs/weforge-method` it keeps that log and
its state, `alarm-silent.json` when silent and `alarm.json` when live, so that
the live alarm starts with no mark of an act it never made. There too it reads
the watcher's `watch-record.json`.

With `--live`, for the Mayor and the liaison: it nudges one that leaves a
letter unread for 2 minutes outside a turn. It mails the other when the letter
is 15 minutes old and no turn followed the nudge, when one is gone for 15
minutes, when one has done nothing for 45 minutes within a turn, and when one's
state cannot be read and a letter and it have both been still for 45 minutes. A
Mayor that takes no mail or is gone it also restarts, once: never in a turn,
nor while someone has typed at its terminal in the last 15 minutes or, for a
living one, while a prompt waits or the supervisor cannot say. The phone rings
when the case still stands 30 minutes later, at once when the mail or restart
failed or both are stuck, and when the watcher has had no useful run for 20
minutes or is 20 minutes behind the event log. A run that could not nudge, and
has nothing else to ring for, pings nothing: one failed nudge wakes nobody, and
one that goes on failing is paged by the outside check's grace.
What it cannot read, its state, the watcher's record or a whole line of the
event log, rings too and is never read as empty.

It runs `gc`, `tmux`, `pgrep`, `curl` and `timeout` from its `PATH`, needs the
`TMUX_TMPDIR` of the city's sessions, and should be stopped by its unit after
100 seconds.

### Answering a proposal

A word is answered in a few words: yes, an option's number, no, or later. A no
holds without its reason. The liaison is the first address, through your own
project or in its conversation. A proposal that touches your money, your
accounts, a public commitment, or what cannot be undone takes your word to the
liaison directly, or your own hand, and no relayed message. Where no liaison
runs, the same words go to the Mayor, whose
session `gc --city <city> session attach mayor` opens on the city's host. Where
neither answers, the store is the way in: find the proposal by the label
`escalation` and its change's slug, then comment on it with the same words, or
close it with the answer as its reason. `<city>` is the city's directory, which
`$GC_CITY` names inside the city's own sessions.

```sh
gc bd --city <city> list --label escalation --label <slug>
gc bd --city <city> comment <id> -- "<your answer>"
```

An act for the operator's hand reports its outcome to the Mayor when it
finishes or stops. The report prompts the city's own reading under
weforge-commons ADR 0053 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`). The Mayor
checks the outcome where the city can read it before closing the proposal.
If the act cannot send the report, it prints the line for the operator to
send back.

## Packages

| Package | Contents |
|---|---|
| [WeForge skills](../skills/README.md) | `weforge-method.loop`, `weforge-method.ship`, `weforge-method.reshape`, `weforge-method.radicle`, `weforge-method.forge`, `weforge-method.documentation`, `weforge-method.notebook`, `weforge-method.items`, `weforge-method.leave-note`, `weforge-method.fresh-start`, `weforge-method.handover`, `weforge-method.harnesses`, `weforge-method.derivation`, `weforge-method.packet`, `weforge-method.design-desk` |
| [Superpowers integration](../methodologies/superpowers/README.md) | The pack `weforge-superpowers`: the continuation formula `superpowers-build-from-convoy` and the check-path shadow, each staged as a contribution to upstream, the task review's context-path shadow, the root-record shadow of three prompts that must write the workflow root, and the worker-role shadow that lets a step write the beads its contract names |

## Install

This repository's flake pins Gas City, `bd`, Dolt, the harnesses and their
tools and builds the packs' programs. The
[delivery procedure](delivery.md) covers how a merge reaches WeForge's city,
which takes the pack by its pin. The
[roadmap](roadmap.md) describes where the project is heading.
