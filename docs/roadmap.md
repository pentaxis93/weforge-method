# WeForge Method direction

WeForge Method gives WeForge projects established development methodologies,
as the WeForge pack in a Gas City city, with the Radicle forge and each
project's delivery target. A city imports its methodology beside the pack, and
Superpowers is the methodology the city imports. It carries work from an idea to
an implemented and reviewed feature, and the WeForge pack carries it through
merge and delivery.

## Open direction

- **GitHub, the next part:** reviews and issues through the forge contract, the
  skills made one text for both forges, and a test that there is one path to a
  forge. The adapter below is proven on a real repository before support ships.
- **Decision framing:** a WeForge skill for presenting a decision: the decision,
  each option with its trade-offs, and the recommended option with its reason.
- **First release:** `v0.1.0`, versioned as [ADR 0002](adr/0002-release-with-semantic-versioning.md)
  describes, with its public API declared: the pack's import name, commands,
  programs' contracts and skills' names.
- **The workspace configuration:** deciding whether the pack should use the
  `worktrees` setting in `~/.config/weforge/workspace.toml`. The pack accepts
  that setting but leaves it unused. The close's sweep and the wake's doctor
  run both read `scratch` when the file supplies it
  ([ADR 0039](adr/0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md)).
- **The remote work app:** the operator's phone and watch app, through which they
  see the city's state at a glance and act. It replaces the channel's carrier,
  currently a Healthchecks check, and leaves the tool, the message, the
  escalation bead and the documents as they are
  ([ADR 0021](adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md)).
- **Further methodologies:** a methodology joins as a pack beside the WeForge
  pack when a WeForge project calls for one, and changes nothing in the WeForge
  pack.

## Current capabilities

- The factory's one definition: the flake pins Gas City, `bd`, Dolt, the
  harnesses and their tools, ships the packs and their programs, and builds them
  into one environment that an account installs as a profile of its own, with
  its supervisor's unit and a manifest of everything an install places outside
  the Nix store. A NixOS module gives a named account the same. It is built and
  checked on x86-64 Linux alone
  ([README](../README.md#install-the-factory),
  [ADR 0060](adr/0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md)).
- The city template, one copy for Claude and one for Codex: `gc init --from`
  makes a city that holds only its owner's choices and imports everything
  WeForge decides through its `factory` link, with the Mayor's prompt in the
  pack and doctor checks for what an upgrade cannot reach.
- The city's settings file, `weforge.toml`: its integrations, each off without
  a file, and its autonomy, each setting off without its line and held by the
  program that performs the act, so that a city made from the template merges
  nothing, publishes no issue store and takes no decision from its owner's
  silence.
  `gc weforge-method autonomy` prints the settings
  ([ADR 0061](adr/0061-a-city-s-integrations-and-its-autonomy-are-set-in-its-own-settings-file-and-the-program-that-performs-an-act-holds-its-cautious-default.md)).
- The upgrade at its owner's command: `gc weforge-method upgrade` checks a
  revision in a scratch copy of each of the account's cities, waits for a seam
  between builds, switches the profile and rolls back to the generation before,
  and nothing else moves an installed factory
  ([ADR 0062](adr/0062-the-factory-is-upgraded-at-its-owner-s-command.md)).
- A person's own pack: a city's owner imports a pack of their own, whose
  charter opens the Mayor's prompt and whose strategy tool the Mayor serves at
  seven strategy hooks from the stores, with `gc weforge-method strategy`, the
  doctor check `mayor-prompt` and an example to copy
  ([README](../README.md#a-persons-own-pack),
  [ADR 0028](adr/0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md)).
- A GitHub adapter of the forge contract, built and not yet proven against
  GitHub: a project that names GitHub is proposed, checked, waited for and
  merged as a pull request by the factory's own App, registered with
  `weforge-github-register` and given its tokens by `weforge-github-token`.
- The WeForge pack, which imports nothing and which a city imports as
  `weforge-method`, by path from the installed factory or by a pin in
  `packs.lock`: a `publish` formula, a `bridge` order, a `move-parts` command,
  a merge gate and the `formulas-win` doctor check, which carry work through
  the forge and the planning store and check that the pack's formulas win in
  every rig.
- The pack's programs in Rust: `weforge-forge`, `weforge-bridge`,
  `weforge-merged-check`, `weforge-move-parts`, `weforge-hand`, `weforge-stop`,
  `weforge-close`, `weforge-channel`, `weforge-watchdog`, `weforge-wake`,
  `weforge-derive`, `weforge-evidence-check`, `weforge-capacity`, `weforge-pin`,
  `weforge-policy`, `weforge-launch`, `weforge-own-pack`, `weforge-wait`,
  `weforge-benchmark`, `weforge-city-move`, `weforge-packet`, `weforge-item`,
  `weforge-settings`, `weforge-github-token`, `weforge-identity`,
  `weforge-github-register`, `weforge-github-send` and `weforge-upgrade`.
  The flake's `weforge-method` package installs all twenty-eight programs, and
  `nix flake check` tests them. The pack calls them by name on `PATH`.
- Packets: `gc weforge-method packet` (`weforge-packet`) cuts the packet a design
  or a morning formulation starts from, outside the context of the session that
  cuts it. It
  scans the repositories a city's `packets.toml` names, pairs rules with their
  enforcers, finds the readers of renamed names, gates every file by default-deny
  and the output's destination, and has one read-only selector, on the model
  `capacity.toml` gives the `research` kind, widen the selection from a staged
  workspace. A packet is held to the size the reading app takes, the rules,
  their enforcing code and the direct hits first, and it names what it leaves
  out. Every cut is logged with its manifest. `packet audit`, `packet miss`
  and `packet stats` count recall misses apart from precision waste, sliced by
  material and traced to the steps that caused them, and `packet miss close`
  closes a miss as fixed only on a checked rerun or a passing test.
- The benchmark (`weforge-benchmark`): counts of a command's config loads and of
  the bd processes a hook and a tick start, a process ledger, a timed reading of
  the city under normal load that is judged against the figures and kept as one
  result file, and a watch that tells the Mayor when the tick or the hooks slow
  and when they recover. The `benchmark` order runs the watch every 15 minutes
  and, after it, starts a reading once per deploy side and once a week between
  deploys; it does nothing until the city's override sets `WEFORGE_BENCHMARK=on`.
- Derived builds: `gc weforge-method derive <plan> --part <n>` re-arranges the
  approved spec and plan's part into upstream's three files outside the checkout,
  runs upstream's bead creation script unmodified, puts the tasks beneath the
  part and prints the convoy and sling variables. Build files stay under the
  rig's worktrees directory at `weforge-build.<slug>.<part number>/`. A part
  must be a rig's; a hand takes a non-rig part, its beads made by the forms of
  the skill `weforge-method.loop`. Earlier approved plans retain their committed
  inputs.
- Published evidence: publish rewrites the final report by slug, gates it with
  `weforge-evidence-check` against store IDs from every city scope, and commits
  it last under `docs/evidence/` by month and slug. The build's other working
  files are not committed, so the evidence names them as text, and the check
  refuses a relative link the delivery tree does not resolve.
- The Mayor's instruction layers: Gas City's verbatim template and shipped
  `gc.mayor` skill supply upstream coordination, the city's prompt supplies
  its facts and settings, and the fragment holds WeForge's duties. The fragment
  delegates derivation and slinging, and requires record first: the briefing,
  the operator's decisions and the Mayor's, each with its reason, have records
  before action.
- The Mayor's handoff at a seam, when nothing is in its own hands: the advisory
  makes a handoff due and then overdue, without forcing one mid-exchange.
  Stores hold the position and decisions, the `gc handoff` note what is in
  motion and where its record is, and memory the lessons and standing rules
  ([ADR 0025](adr/0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md)).
- The Mayor's channel: the MCP server `weforge-channel serve` and its tool
  `escalate`, which send the operator one proposal under lazy consensus and
  record it as a bead labelled `escalation`, and the command `gc weforge-method
  escalate` for the lifecycle's drill. Healthchecks is the carrier. A proposal
  reaches a running liaison first, and the carrier at once when none runs. The
  Mayor's fragment gives the Mayor its instructions, and every sender of the
  pack mails the Mayor.
- The liaison: the city-scoped agent `weforge-method.liaison`, the operator's
  standing session, which talks with the operator and carries their intent to
  the Mayor. A city declares its named session beside the Mayor's and turns it
  off with a patch of the agent that sets `suspended = true`. Its channel offers
  the tool `alert`. The liaison keeps work in motion in its own store and
  takes one item up from its record with `gc weforge-method item`.
  `/weforge-method.leave-note` prepares the conversation to be left by
  capturing work that still needs an item. The liaison chooses when to take
  `/weforge-method.fresh-start` at a boundary with no item in hand. The
  operator may also call it. The skill `weforge-method.notebook` keeps the
  liaison's notebook, its one memory, `weforge-method.handover` says what
  a feature's handover holds, and `weforge-method.derivation` is the method by
  which a design whose principles are settled is derived, reviewed and
  approved, and the one text of that method, which whatever carries a design to
  its designer is to carry whole. A person's own pack may define
  `liaison-charter` to open its prompt.
- The watchdog: the `watchdog` order, which reaches the operator by the same
  carrier when the Mayor cannot act, and runs the lifecycle's clock. It delivers
  a proposal a running liaison has not taken within the bound,
  `WEFORGE_WATCHDOG_LIAISON_BOUND`, `15m` by default. It mails the Mayor once
  when an order has failed three runs in a row, as the event log records them.
  Its conditions are the Mayor (its session, mail unread for an hour, a turn
  owed for 30 minutes, a passed proposal still open), the store, the
  escalations, the wake's sweep (a completed run of its core cases within an
  hour) and the orders.
- The wake: `weforge-wake` and three city-scoped orders. The city's watch is
  Gas City's: the controller and programs notice, the Mayor judges, and the city
  runs no patrol agent ([ADR 0049](adr/0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md)). `wake-closed` mails
  for a build that merges or fails outside a retry attempt. A session that
  dies is restarted by the controller, and no order listens for a crash. The
  five-minute `wake-sweep` covers a
  charged hand that has not started, is quiet or is gone, read from its
  assignment and the charge's record, a charge it cannot read, a session that
  does not come back, a waiting prompt, a blocked step no lane mailed, a down
  health check and a dated check whose due date has come. It offers the Mayor
  the next piece of work, tells it of a piece left ready for a day, and tells
  the liaison when nothing is ready. A mail holds one key for its
  condition and comes again while the condition stands; a build's failed closes
  fold into the mail of its root's close. The sweep's cases only judge; the
  run then sends what they found, each case's first mail before any case's
  second, nudges each recipient once, and leaves to the next run what its
  time does not allow. The sweep also nudges an idle Mayor or liaison, once, for mail from others it has
  left unread for two minutes, so that a mail that arrived during a turn opens
  a turn once the session is idle, and restarts a Mayor whose turn has been
  owed for 15 minutes. It mails the Mayor once for each start of the controller,
  and `wake-doctor` mails it each failing check of `gc doctor` that bears on
  the watch, every 30 minutes. The sweep tells the Mayor of mail that a session
  holding work leaves unread, of mail no session will take and of stranded
  features and work that waits on nothing that can be checked, and acts on none
  of it; `gc weforge-method lost` lists the last two
  ([ADR 0053](adr/0053-mail-no-session-takes-and-a-wait-that-names-nothing-are-told-to-the-mayor-by-the-wake-s-sweep.md)). `gc weforge-method prompt` reads and answers a
  waiting prompt. The Mayor's fragment describes the response and the charge's
  record ([ADR 0024](adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md), amended by
  [ADR 0049](adr/0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md)).
- The queue of work: every open feature at P0 to P3 is accounted for from the
  planning stores. Ready means startable: the order between a plan's parts is
  a recorded wait, met by a merge or a close, which `derive` writes and `gc
  weforge-method wait --for` states by hand. A feature that nothing will move is
  named as stranded, with its remedy. The program offers the next piece and the
  Mayor starts it; nothing is held
  ([ADR 0055](adr/0055-ready-means-startable-and-no-open-change-is-passed-over.md)).
- The capacity card: `gc weforge-method capacity` opens with the next piece of
  work, the pieces left a day and the stranded features, then reads queues,
  pipeline, progress, routes and what is running from the city's and rigs' stores and
  local state, each provider's meter as it is now, or as of a stated time or
  missing where it cannot be read now, and the machine's load, memory and Nix
  build from the host. The `capacity-meter` order records
  provider gauges hourly outside git and the store, the record of the city's
  burn from which the card draws the day's rate. The city's `capacity.toml`
  names its targets, readers and classes of model, and either groups of roles
  or, under `[policy]`, kinds of work; the Mayor chooses what to lift.
  With groups, the Mayor may also swap one between providers. With kinds, the
  classes are the tiers, kinds stand in place of groups and assignment in place
  of the swap, and the card shows each convoy kind's tier, its models' proofs
  and each rig's standing assignment
  ([ADR 0026](adr/0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md),
  amended by
  [ADR 0052](adr/0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-refused-at-the-harness-s-doors-and-reported.md)).
- The route tool: `gc weforge-method route` shows and proves routes, writes the
  included routes fragment and reloads softly. In a table of groups, `route
  set` moves a group or role to a proven model within the table's range. In a
  table of kinds it is refused, and `route assign` chooses the providers that
  implement and review a part's build, by which subscription has room or as the
  Mayor names them with a reason, two different ones where the city can. It
  never chooses the tier. Such a table is the city's model policy: each kind of
  work names its tier (a model and its effort) and why, and `gc weforge-method
  policy` is the one place a kind becomes a provider, model and effort. A
  request above its tier is refused at the doors Claude Code and Codex show,
  `policy audit` reports what ran, and the Mayor, or a person at a terminal,
  moves one piece of work one tier with a recorded reason
  ([ADR 0052](adr/0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-refused-at-the-harness-s-doors-and-reported.md)).
  The `models-current` check warns about newer models, unknown configured
  models and stale model lists. The `policy` check warns of a city with no
  policy, an agent no kind lists and a fragment out of date, and fails a second
  model above its tier and the subagent model's force variable.
- Standing route proofs: a proof belongs to a group on a model at its effort,
  or in a table of kinds to a kind on a model at its tier's effort, on its
  provider's harness and version; a proof recorded for a group is read as its
  kind's. A pair stays proven across pin moves and is due a smoke test when its
  effort or harness command or version changes. A new model is a new, unproven
  pair. A pinned city's `pin` order's city-scope `route-audit` task is information for the
  Mayor and holds no pair back. The smallest ready real part is the smoke test,
  alone in its rig; already running builds continue. `declared-wiring` replaces
  this rule
  ([ADR 0027](adr/0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md),
  amended by
  [ADR 0052](adr/0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-refused-at-the-harness-s-doors-and-reported.md)).
- The bridge's outcome: each run declares its failed scopes in gc's order
  outcome, and the same failure on three runs in a row mails the Mayor once.
- The hand, the pack's session for a person: the agent `weforge-method.hand` at
  the city and `<rig>/weforge-method.hand` in every rig, interactive, taking
  its charge from its hook and never draining, and the command `gc weforge-method
  hand`, which makes a feature's worktree and starts or attaches to the hand in
  it. A person's own pack may define `hand-design-research`, rendered at the
  end of every hand's charge.
- The close: `weforge-close`, run as `gc weforge-method close hand|build|sweep`,
  removes what merged work left, a dispatched part's or a hand's: the session,
  the worktrees, the branches local and on the forge, the convoy, the build's
  working directory and the part. It removes only what it can prove is merged
  or empty, lists what it leaves and why, and discards unmerged work only on a
  decision recorded on the bead. publish's pointers and `ship` run it after a
  confirmed merge, and `gc weforge-method close sweep` follows `gc rig remove`
  ([ADR 0030](adr/0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md)).
  The sweep also removes what a closed feature keeps under the environment's
  scratch directory, named by its slug, and the Mayor runs it after closing a
  feature's epic; the wake's doctor run tells the Mayor when the scratch share
  is 70 percent full
  ([ADR 0039](adr/0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md)).
  The `left-behind` check reports what a sweep would remove.
- The forge contract's `delete-ref` and `branches`: `weforge-forge delete-ref`
  deletes one ref only while the forge holds the leased commit, and `branches`
  lists the node's branches but the default branch and the patches' heads. The
  close is their caller.
- The pack's skills, found under the import name: `weforge-method.ship`,
  `weforge-method.reshape`, `weforge-method.radicle`,
  `weforge-method.documentation`, `weforge-method.notebook`,
  `weforge-method.items`, `weforge-method.leave-note`,
  `weforge-method.fresh-start`, `weforge-method.handover`,
  `weforge-method.harnesses`,
  [`weforge-method.derivation`](../skills/derivation/SKILL.md),
  `weforge-method.packet`, and
  [`weforge-method.design-desk`](../skills/design-desk/SKILL.md).
- The design desk: each feature's brainstorm hand prepares its design, takes its
  packet to the operator and its spec back, has the spec reviewed by a model of
  another family, triages the review and brings the spec to the liaison for
  approval, so that a design waits on no one else's conversation
  ([ADR 0064](adr/0064-each-change-s-brainstorm-hand-is-its-design-s-desk-and-the-liaison-keeps-the-approval.md)).
  `gc weforge-method wait --on` records its wait on the operator or the
  liaison.
- What the city has learned about running a coding harness's CLI, agy and
  codex among them: its model and effort forms, the traps that give another
  model or a run that never ends, and how to read what a run used, in the
  skill `weforge-method.harnesses`, one file to a harness.
- The Superpowers integration pack, `weforge-superpowers` at
  `methodologies/superpowers/`, which a city imports beside the WeForge pack:
  the continuation formula `superpowers-build-from-convoy`, which runs
  Superpowers' implement, review and repair from a convoy the Mayor made; the
  shadow of the four Superpowers formulas' check paths; and its doctor check,
  `weforge-superpowers:formulas-win`. Each piece is staged as a contribution to
  upstream.
- Documentation conventions: the documentation skill says where each document
  goes, how a project keeps it current and when `docs/` grows into a tree sorted
  by the reader's need.
- Issues and beads: where a planning store is provided, the work that answers
  an issue is a bead naming the issue as its external reference, one comment
  on the issue says it is taken up, and the merge resolves it, as the
  `weforge-method.radicle` skill describes. A feature's slug, as the skill
  `weforge-method.loop` defines it, names its branch, worktree, spec, plan and
  issues.
- Delivery by the flake: a merge to `main` reaches an installed factory at its
  owner's command. WeForge's own city still pins the pack in `packs.lock` and
  takes the programs from its machine's system until it moves, and `weforge-pin`
  moves that pin ([delivery](delivery.md#until-the-cutover)).
- Architecture decisions that explain how the pack is built.

The [integration's README](../methodologies/superpowers/README.md) describes the
integration pack. The [delivery procedure](delivery.md) describes how a merge
reaches an installed factory, how that is verified, and the route WeForge's own
city takes until it moves.
