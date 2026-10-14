# Delivering WeForge Method to Babbie

WeForge Method is delivered to the Orca controller that Babbie Ops runs, where
Claude Code and Codex sessions start. Babbie keeps a Git checkout of this
repository's `main` at one path inside the controller, and the controller image
holds `/etc/claude-code/managed-settings.d/weforge-method.json`, which declares
the checkout as the `weforge-method` marketplace and enables the `weforge`
plugin, as the [Claude](../harnesses/claude/README.md#install) harness package
describes. Both harnesses have the `weforge` plugin installed from the checkout.
Babbie also writes the environment's `~/.config/weforge/workspace.toml`, which
names its scratch and worktrees directories
([ADR 0012](adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md));
delivery does not place it.

A merge to `main` is delivered when the checkout holds the merged commit, both
harnesses' plugins are updated from it and the
[installation check](../checks/installation.py) passes. Babbie's
`p93-orca host refresh`, which a user timer also runs hourly, moves the checkout
and runs each harness's update commands, so a merge reaches the controller
within the hour on its own. Delivery runs the refresh at once and verifies the
result. Claude Code sessions read the skills, the integrations' files and the
capability catalog from the checkout, so fresh sessions read them when the
checkout moves. Codex sessions read its installed copy, which
`codex plugin add weforge@weforge-method` replaces. The managed file changes
only with the controller image. The controller keeps running throughout.

## Prerequisite

Babbie issue `855cd6555312c57e1f2b67e69a18811a08c7c2ce` in
`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` asks Babbie to remove the SessionStart hook
entries from `/etc/claude-code/managed-settings.d/weforge-method.json` and
`/etc/codex/requirements.toml`, keeping the drop-in's marketplace and plugin
entries, and to add the WeForge Method pointer to Babbie's own `AGENTS.md`.
The following command tells whether it is solved:

```sh
rad issue show 855cd6555312c57e1f2b67e69a18811a08c7c2ce \
  --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd
```

Until it is solved, ship ends at the merge and says so; delivery's procedure and
verification wait for the issue. The hourly refresh moves the checkout
and updates both plugins on its own, so the merged revision reaches the
controller regardless. In that window, the managed SessionStart hooks run a
command absent from the checkout, and Babbie's own sessions read no methodology
instructions because its `AGENTS.md` has no WeForge Method pointer yet.

## Procedure

Delivery follows the merge, as ship's final step. Babbie's
`recipes/orca/README.md` and `recipes/orca/SSH.md` describe host access, the
refresh and its output, and operational limits. The commands below run from
inside the controller and reach the host through `ssh babbie-host`; Babbie's
commands run in its host checkout, `/var/home/core/src/pentaxis93-babbie-ops`.

1. Run `python3 checks/check.py` in the merged revision. Confirm that the
   host's node storage holds the merged commit as `main`:

       ssh babbie-host 'git --git-dir ~/.radicle/storage/z2LuffJQq988nTwt4xePkdaD8kpYE rev-parse refs/heads/main'

2. Run the refresh and keep the JSON it prints:

       ssh babbie-host 'cd /var/home/core/src/pentaxis93-babbie-ops && recipes/orca/p93-orca host refresh --json'

   Its `result.sources["weforge-method"]` entry must report the merged commit as
   `revision` and no `error`. It may report `changed: false` if the timer has
   already moved the checkout. An error in another source fails the command
   without affecting the Method; report it with the delivery.
3. Read the checkout's path from the managed file's marketplace entry, and
   confirm that the checkout is at the merged commit:

       checkout=$(python3 -c 'import json; print(json.load(open("/etc/claude-code/managed-settings.d/weforge-method.json"))["extraKnownMarketplaces"]["weforge-method"]["source"]["path"])')
       git -C "$checkout" rev-parse HEAD

   When `~/.config/weforge/workspace.toml` exists, read it: it holds
   `format_version = 1` and at most `scratch` and `worktrees`, each an absolute
   path or a path beginning `~/`, as the
   [loader](../loader/README.md#workspace-configuration) requires. Confirm that
   each named directory exists.
4. Run the installation check from the checkout:

       python3 "$checkout/checks/installation.py"

   Every line begins `ok:` and the command exits 0. A `FAIL:` line names what is
   wrong. A plugin behind the checkout is brought up to date with its harness's
   update command ([Claude Code](../harnesses/claude/README.md#install),
   [Codex](../harnesses/codex/README.md#install)), and a user-scope Claude Code
   record beside the managed one is removed as the Claude Code package
   describes. A managed declaration that is missing or points elsewhere, or a
   skill that shares a name with one of the plugin's, is Babbie's to correct:
   request it through a Radicle issue in Babbie Ops,
   `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`, as the
   [weforge:radicle](../weforge/skills/radicle/SKILL.md) skill describes.
5. Start fresh Claude Code and Codex sessions in a project connected to the
   integration, since running sessions keep the skills they loaded. In each,
   give a request and confirm that the session uses `weforge:method`, and that
   the route's output names the project's `.weforge/method.toml` and the
   integration's directory in the checkout for Claude Code and in the installed
   copy for Codex, and, when `workspace.toml` names a directory, holds the
   Workspace section with its paths. Then confirm that the plugin's skills are
   listed under `weforge:`, and run the
   integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios),
   starting with **Pointer followed**.

Delivery is complete when the installation check passes and every qualification
step succeeds. If a step fails, inspect what the earlier steps changed on the
target before running anything again.
