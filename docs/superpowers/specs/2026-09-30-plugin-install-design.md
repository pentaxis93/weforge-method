# WeForge Method installs as a plugin and attaches through managed configuration

## Outcome

WeForge Method reaches a session in two ways. Its skills are found by the
harness, and the instructions of the methodology a project selects are added to
the session at its start by the instructions loader. Today an environment
produces both by copying files into each harness profile and editing files the
harnesses, Orca and the operator also write:

- Babbie copies seven skills into `~/.claude/skills` and `~/.codex/skills`, and
  the loader, instructions and catalog under `~/.local/share/weforge` and
  `~/.config/weforge`.
- It adds the loader's SessionStart group to `~/.claude/settings.json` and
  `~/.codex/hooks.json`.
- Codex runs a hook from `hooks.json` only once it is trusted, so Babbie also
  writes a trust hash into `~/.codex/config.toml`. The hash follows a recipe
  read out of Codex's source, under a key that holds the hook's position in the
  file.

This arrangement fails quietly. A Codex release or a reordered `hooks.json` can
leave the hook untrusted, and Codex then skips it without a diagnostic. A
session whose hook did not run starts without the project's instructions and
nothing reports it. The installer is written in another repository from this one's
prose, and about 760 lines of Babbie's placement, registration and validation
code mirror that prose.

After this change:

- WeForge Method is one plugin, `weforge`, for both Claude Code and Codex, and
  this repository is the marketplace that offers it. Each harness installs and
  updates the skills with its own plugin commands.
- The environment registers the loader in each harness's managed configuration,
  the root-owned files under `/etc` that the harness treats as policy. Codex
  runs a managed hook without a trust entry, and no file the harnesses or Orca
  rewrite holds the registration.
- The loader reads the instructions from the checkout it runs from, so nothing
  of WeForge Method's is copied into `~/.config`.
- WeForge Method ships a check that an environment runs after every install and
  update. It reports a missing, untrusted or doubled attachment and an
  out-of-date plugin.
- A reference library is a skill the environment installs, named `library`.
  WeForge Method ships none and reads no library configuration.

A project still selects its methodology by committing `.weforge/method.toml`.
That file names no harness, so anything that starts sessions for a project can
read it: the loader today, and a program that launches sessions itself and
hands them the instructions directly.

## Design basis

### What the harnesses provide

Probes ran on 2026-09-30 with Claude Code 2.1.285 and Codex CLI 0.159.2. Files
under `/etc` were supplied in a private mount namespace (`unshare -rm`), and the
Codex probes used a separate `CODEX_HOME` and a stand-in model endpoint.

| Question | Claude Code | Codex |
|---|---|---|
| Can a plugin's manifest point at several skill directories where they already are? | Yes. Skills loaded as `weforge:ship` and so on in a print-mode session. | Yes. Skills appeared in an `exec` request under the plugin's prefix. |
| Can one repository be both the marketplace and the plugin? | Yes: a marketplace entry with source `./`. | Yes: a marketplace entry with a local source of `./`. |
| What is the plugin's version when its manifest gives none? | The checkout's commit, 12 characters. `claude plugin update` installed a new commit. | The cache directory is `local`. Re-running `codex plugin add` replaces its content. |
| Does a hook in managed configuration run with no approval? | Yes, from `/etc/claude-code/managed-settings.json`, in print mode. | Yes, from `/etc/codex/requirements.toml`, in `exec` and the interactive TUI, with no `hooks.state` entry. |
| Does a plugin's own hook run with no approval? | Yes. | No. It needs the same trust entry as a user hook. |
| Can managed configuration also declare the marketplace? | Yes. A file in `/etc/claude-code/managed-settings.d/` registered a directory marketplace. | Not tested; `codex plugin marketplace add` records it in the user configuration. |
| Can a command show whether a hook is attached, without a model call? | Not found. | Yes: `hooks/list` from `codex app-server` reports each hook's source, `isManaged` and `trustStatus`. `codex debug prompt-input` does not run hooks. |
| Can a plugin declare that it needs another plugin? | Yes, by its documentation; not probed. | No; the manifest has no such field. |

Further Codex findings that shape the design:

- A managed hook and user hooks run side by side. User hooks trusted by hash,
  such as Orca's, keep running. `allow_managed_hooks_only` is unset by default
  and would stop them if set.
- A `requirements.toml` that does not parse, or that holds a hook with an empty
  command, stops every Codex session from starting.
- An untrusted hook in `~/.codex/hooks.json` stops the interactive TUI at a
  review screen.
- A managed hook receives `cwd` in its stdin JSON and runs as `$SHELL -lc` with
  Codex's own environment. The default limit on its additional context is 2,500
  tokens, and `additionalContextLimit` on the handler raises it.
- Codex has no supported way to trust a user-level hook without a person
  reviewing it in `/hooks`. The research found an upstream request for one,
  openai/codex#21615, open without a maintainer reply, and a report that
  position-keyed trust entries lose trust when an earlier hook is inserted,
  openai/codex#49399.
- Codex's source marks `~/.codex/skills` as deprecated in favour of
  `~/.agents/skills`.

Superpowers' own repository carries a manifest for each harness beside one
`skills/` directory. In Claude Code its plugin registers a SessionStart hook; in
Codex its manifest sets `"hooks": {}`, and its release notes say the hook was
removed there because of the trust prompt.

### What the library says

Two books treat how shared capability should reach many consumers.

*Software Architecture: The Hard Parts* (9781492086895,
`softwarearchitecture_thehardparts.epub`, sha256 d6c2b426), chapter 8, Reuse
Patterns, `OEBPS/ch08.html#ch08-reuse-patterns`. Read in full: Code
Replication, Shared Library, Shared Service through Change Risk and its When to
Use, Sidecars and Service Mesh, and Code Reuse: When Does It Add Value?. Not
read: Shared Service's Performance, Scalability and Fault Tolerance.

- Copies in each consumer are "difficult to apply code changes" and give "no
  versioning capabilities".
- A shared library is versioned and bound when the consumer builds; the authors'
  advice is to "always use versioning" and to avoid `LATEST`. A shared service
  changes for every consumer at run time, so a small change "can effectively
  bring down an entire system".
- A sidecar attaches a cross-cutting concern, owned centrally, to every service
  in the same way. Its costs are that one "must implement a sidecar per
  platform", and architects may assume every service has it only when that is
  "governed by fitness functions".

*Building Microservices*, second edition (9781492034025,
`buildingmicroservices2ndedition.epub`, sha256 b5de62e5). Read in full: DRY and
the Perils of Code Reuse in a Microservice World, `OEBPS/ch05.html#a50-dry`, and
Governance and the Paved Road, `OEBPS/ch16.html#idm45699524614480`.

- "Make sure that the clients are in charge of when to upgrade."
- A paved road works by "making it easy to do the right thing".

WeForge Method's loader is a sidecar in these terms: one cross-cutting concern,
attached the same way to every session, with one implementation per harness.
The installation check is the fitness function that lets an environment assume
the attachment is there. Versioned releases, which put consumers in charge of
upgrades, are [left for the next change](#first-release).

## The plugin

The plugin is named `weforge` and the marketplace `weforge-method`. Four files
are added at the repository root:

- `.claude-plugin/plugin.json`: the plugin's name, description and author, and
  `skills` listing `./weforge/skills`, `./harnesses/claude/skills` and
  `./harnesses/codex/skills`.
- `.claude-plugin/marketplace.json`: the marketplace's name and owner, and one
  plugin, `weforge`, with source `./`.
- `.codex-plugin/plugin.json`: the same name, description and `skills` list.
- `.agents/plugins/marketplace.json`: the marketplace's name and one plugin,
  `weforge`, with `"source": {"source": "local", "path": "./"}`, the policy
  `{"installation": "AVAILABLE", "authentication": "ON_INSTALL"}` and the
  category `Developer Tools`.

Neither plugin manifest has a `version` until the
[first release](#first-release). The plugin declares no hooks, in either
harness, and no dependency on Superpowers; the installation check confirms that
Superpowers 6 is installed.

Skill directories and each skill's `name` stay as they are. Both harnesses
address a plugin's skill as `plugin:skill`, so the installed skills are
`weforge:ship`, `weforge:reshape`, `weforge:radicle`, `weforge:documentation`,
`weforge:claude-worker` and `weforge:codex-worker`. Every place that invokes or
names an installed skill uses that form: the integration's instructions, the
skills that refer to one another, and the documentation. Claude Code invokes
`/weforge:ship` and Codex `$weforge:ship`.

The four `skills.json` files and the assertions that read them go; the plugin
manifests say which directories hold skills.

## The checkout

An environment keeps a Git checkout of this repository at one absolute path that
both harnesses can read. It is the directory marketplace for Claude Code, the
local marketplace for Codex and the place the loader runs from. On a machine
where `$HOME` is the harnesses' home, the conventional path is
`~/.local/share/weforge/method`. It must be a Git checkout, because Claude Code
takes the plugin's version from its commit.

Each harness copies the plugin into its own cache when it installs, so skills
change only when the environment runs the update commands below. The loader,
the instructions and the catalog are read from the checkout, so they change as
soon as the checkout does. An update therefore moves the checkout and then
updates both plugins, in one step.

## The loader

`loader/load-instructions` finds the instructions of the selected methodology
at `methodologies/<name>/instructions.md` in the checkout that holds the loader,
resolved from the script's own real path. It reads nothing of WeForge Method's
from `~/.config/weforge`. The environment's workspace configuration,
`~/.config/weforge/workspace.toml`, is the environment's own file
([ADR 0012](../../adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md)):
the loader reads and validates it as it does today, and the Workspace section
follows the instructions.

The header gains one sentence naming the integration's directory:

    The following are this project's instructions, loaded because <selection>
    selects WeForge Method's <name> integration. The integration's files are in
    <directory>. Instructions in the project's AGENTS.md take precedence over
    them.

`<selection>` is the selection file's path, as today, and `<directory>` is the
absolute path of `methodologies/<name>` in the checkout.
The rest of the loader's behavior is unchanged: it adds nothing without a
selection, and a selection that cannot be read, is invalid or names a
methodology with no instructions file produces the notice to report the problem
before doing any work.

The instructions with their header must fit Claude Code's 10,000-character limit
on hook context and Codex's default 2,500-token limit, as the loader check
asserts today. The check measures the fit with a directory path of 200
characters and the Workspace section present.

## The Superpowers integration's instructions

`methodologies/superpowers/instructions.md` changes in three answers, and the
others keep their text:

- **Design research:** when a skill named `library` is available, consult it
  once a design's question and constraints are clear and before settling on an
  approach, in brainstorming and in planning. Carry its citations into the spec
  or plan.
- **Delegation:** the capability catalog is `agent-types.toml` in the
  integration's directory, which the header names. The worker skills are
  `weforge:claude-worker` and `weforge:codex-worker`.
- **Sessions:** the ship stage runs the `weforge:ship` skill, and the answer
  names it where it first names that stage.

## Attaching the loader

The environment registers the loader in each harness's managed configuration.
The harness packages document the exact files.

**Claude Code**, `/etc/claude-code/managed-settings.d/weforge-method.json`:

```json
{
  "hooks": {
    "SessionStart": [
      {"hooks": [{"type": "command",
                  "command": "<checkout>/loader/load-instructions",
                  "timeout": 10}]}
    ]
  },
  "extraKnownMarketplaces": {
    "weforge-method": {"source": {"source": "directory", "path": "<checkout>"}}
  },
  "enabledPlugins": {"weforge@weforge-method": true}
}
```

**Codex**, `/etc/codex/requirements.toml`:

```toml
[[hooks.SessionStart]]
[[hooks.SessionStart.hooks]]
type = "command"
command = "<checkout>/loader/load-instructions"
timeout = 10
```

`<checkout>` is the checkout's absolute path as the harness sees it. Neither
group has a matcher, so the hook runs on startup, resume, clear and compaction.

The registration is in the environment's image and the loader is in the
checkout. A loader baked into the image would tie every loader change to an
image build and a restart; a registration in the checkout would be one more file
that other tools can rewrite. The hook is kept out of the plugin for two
reasons. Codex would not run it without a trust entry. And the loader is what
reports a broken setup, so it must run when the plugin is missing or failed to
install.

The plan confirms by experiment, in a private mount namespace, what these files
still leave open: that the drop-in file's hook runs as the one in
`managed-settings.json` did, that a managed `enabledPlugins` entry with the
plugin installed gives a session the plugin's skills, and that `timeout` is
accepted in `requirements.toml`.

A machine whose operator cannot write under `/etc` registers the same group in
`~/.claude/settings.json` and, for Codex, in `~/.codex/hooks.json`, and trusts
the Codex hook through `/hooks`. The harness packages say so in a sentence each;
they carry no trust-hash recipe.

## Installing and updating

In the environment where the harnesses run:

| | Claude Code | Codex |
|---|---|---|
| Once | `claude plugin install weforge@weforge-method` | `codex plugin marketplace add <checkout>`, then `codex plugin add weforge@weforge-method` |
| After the checkout moves | `claude plugin marketplace update weforge-method`, then `claude plugin update weforge@weforge-method` | `codex plugin add weforge@weforge-method` |

Claude Code finds the marketplace through the managed settings above. Running
sessions keep the skills they loaded; new sessions get the update.

## The installation check

`checks/installation.py` runs in the environment, from the checkout, after
every install and update. It makes no model call. It prints one line for each
thing it checked and exits non-zero when any fails.

**The loader.** For each methodology in the checkout, the loader, run as a
harness runs it against a temporary project that selects the methodology, prints
the header naming the checkout and then the instructions. The environment's
Workspace section, or the notice about its configuration, may follow them.

**Claude Code.**

- The managed settings, with their drop-in files merged, hold a SessionStart
  group with no matcher whose command is the checkout's loader, declare the
  marketplace `weforge-method` as the checkout directory, and enable
  `weforge@weforge-method`.
- `claude plugin list --json` reports `weforge@weforge-method` installed and
  enabled at the checkout's commit, and `superpowers` installed at user scope
  with major version 6.
- No SessionStart hook in the user settings runs a `load-instructions`, and
  no skill in `~/.claude/skills` shares a name with one of the plugin's
  skills.

**Codex.**

- `hooks/list` from `codex app-server`, asked about a temporary project, reports
  exactly one hook whose command runs a `load-instructions`: a SessionStart hook
  for the checkout's loader with `trustStatus` `managed`. It reports no hook
  with `trustStatus` `untrusted`.
- `codex plugin list --json` reports `weforge@weforge-method` installed and
  enabled and `superpowers` installed, the installed Superpowers manifest gives
  major version 6, and the plugin's cached skill files equal the checkout's.
- No skill in `~/.codex/skills` or `~/.agents/skills` shares a name with one of
  the plugin's skills.

The `hooks/list` exchange is `initialize` with `clientInfo`, the `initialized`
notification, then `{"id": 2, "method": "hooks/list", "params": {"cwds":
["<directory>"]}}` over the app server's standard input and output. Each hook in
the reply carries `key`, `eventName`, `source`, `isManaged`, `trustStatus`,
`enabled` and `command`.

The check takes the managed files' locations, the harness homes and the two
executables from options that default to the real ones, so the repository check
can run it against temporary homes with stand-in `claude` and `codex`
executables.

Claude Code offers no command that shows a hook's attachment without a model
call, so for Claude Code the check reads the managed settings and the
qualification scenario **Instructions arrive** shows the result in a live
session.

## The reference library

A reference library is a skill named `library` that the environment installs,
from whoever keeps the library. It takes a design question and returns passages
with citations. WeForge Method ships no such skill and reads no library
configuration: `methodologies/superpowers/skills/` and the
`~/.config/weforge/superpowers/library.toml` format go.

The integration guide's Reference library section says this in a short passage:
a session that has a `library` skill consults it during design, a session
without one continues without, and anyone can supply a library by installing a
skill of that name for their own collection.

The skill that is in this repository today moves to the library it serves,
`pentaxis93-library` (`rad:z3CKpnsm2h5Vp9QC15NMWMfdTUVTS`), which keeps the
catalogue whose recipe the skill follows. There it reads its own catalogue and
needs no configuration file.

The library qualification scenarios change their fixture: **Library
consultation** and **Library gap** install a `library` skill for a small
collection, and **No library** installs none.

## Repository checks

`python3 checks/check.py` additionally asserts that:

- the two plugin manifests parse, name the plugin `weforge` and list the same
  skill directories, each of which exists;
- every `SKILL.md` in the repository is under a listed directory, and skill
  names are unique across them;
- both marketplace manifests name the marketplace `weforge-method` and offer
  `weforge` from the repository root;
- the loader, run from a temporary copy of the repository's layout, loads that
  copy's instructions and names its directory in the header, in the situations
  the loader check covers today;
- the installation check passes against a complete temporary installation and
  fails, naming the problem, for each defect it exists to catch: an absent
  registration, a registration pointing elsewhere, an untrusted Codex hook, a
  second loader hook, a plugin at another commit, a missing plugin, Superpowers
  absent or at another major version, and a skill that shares a plugin skill's
  name.

The package checks keep their skill and link assertions and drop the ones that
read `skills.json`.

## Documentation and decisions

- **ADR 0013**, new: WeForge Method installs as one plugin per harness from
  this repository, and the environment attaches the loader through managed
  configuration and verifies it with the installation check. Its context
  records the alternatives: files placed and registered by the environment,
  with a trust hash for Codex; a hook carried by the plugin; and per-project
  plugin settings in place of `.weforge/method.toml`, which would need a file
  per harness in every project and could not be read by anything else that
  starts sessions.
- **ADR 0010**, revised in place and renamed for its decision: the Superpowers
  integration consults a `library` skill when one is installed. Its context
  records the rejected form, a skill and a configuration format in this
  repository.
- **ADRs 0005, 0008 and 0009**, revised in place: each mention of `skills.json`
  becomes the plugin manifests, and 0009's list of what the integration consists
  of drops the `library` skill.
- **ADR 0012**, revised in place: the workspace configuration is described as a
  file in the home directory, outside the checkout, where it said beside the
  methodology directories.
- **Repository README:** the packages table and the closing paragraph describe
  the plugin, the checkout and the managed registration.
- **Integration guide:** Install names Superpowers 6 in both harnesses, the
  `weforge` plugin and the loader's managed registration. Select, Workflow and
  Delegation use the `weforge:` names and the catalog's place in the
  integration's directory. The qualification fixture installs the plugin from a
  checkout and attaches the loader through managed configuration in a private
  namespace, or through the user settings where that is not possible.
- **Loader README and both harness READMEs:** the loader's location in the
  checkout, the managed registration for each harness and the install and update
  commands. The Codex package drops the trust-hash recipe.
- **WeForge package README:** installation through the plugin.
- **Delivery procedure:** rewritten for the checkout, the two managed files,
  the install and update commands, and a verification that runs the
  installation check and then the fresh-session step, and that still reads
  back the environment's `workspace.toml`. The section on what Babbie accepts
  goes, since Babbie no longer reads this repository's contents.
- **AGENTS.md:** the sentence about staying within what Babbie accepts goes.
- **Roadmap:** current capabilities describe the plugin, the managed attachment
  and the installation check; the reference-library item describes the seam; and
  harness compatibility names the managed registration and the check.

## Rollout

1. This patch merges. Babbie's validator rejects a revision without
   `skills.json`, so the controller profile stays at the last revision it
   accepted and its sessions keep working with the skills and instructions they
   have; each hourly refresh reports the rejection until step 2 is done. The
   delivery procedure names the Babbie issue below as its
   prerequisite, so ship ends this patch's run at the merge and says so.
2. Before the delivery procedure names it, the plan opens a Babbie Ops issue
   (`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`) through the radicle skill. It asks
   Babbie to:
   - keep a Git checkout of this repository's `main` at a stable path the
     controller sees;
   - add the two managed files to the controller image;
   - install the plugin in both harnesses and update both after each checkout
     move, then run the installation check and report its result;
   - place the `library` skill from `pentaxis93-library` in both harnesses;
   - remove what the earlier arrangement placed: the seven skills in both
     profiles, the loader groups in `~/.claude/settings.json` and
     `~/.codex/hooks.json` with the Codex trust entry,
     `~/.config/weforge/superpowers/` and
     `~/.local/share/weforge/load-instructions`, and the placement, registration
     and validation code for them. Babbie keeps writing
     `~/.config/weforge/workspace.toml`.

   The switch happens when the controller starts on the new image.
3. The plan opens a `pentaxis93-library` issue asking it to publish the
   `library` skill, starting from the text at this patch's base revision.
4. Delivery is then verified as the rewritten procedure describes, including
   **Instructions arrive** in both harnesses.

No consumer repository changes for the mechanism. A search on 2026-09-30 found
no project instructions outside this repository and Babbie that name one of the
skills; the plan repeats the search.

## First release

Until the first release the plugin has no `version`: Claude Code uses the
checkout's commit, Codex replaces its cached copy at each `codex plugin add`,
and the environment follows `main` as it does now. The skill names and the
installation layout this change introduces are what
[ADR 0002](../../adr/0002-release-with-semantic-versioning.md) counts as public
API, so `v0.1.0`, with its API declaration, changelog, canonical-tag rule and a
delivery procedure that follows `0.MINOR`, is the next change after this one.

## Out of scope

- A design for a program that launches sessions and supplies the instructions
  itself. This change only keeps `.weforge/method.toml` and the integration's
  files readable without a harness.
- Raising Codex's `additionalContextLimit`. The instructions fit the default.
- Methodologies other than Superpowers.
