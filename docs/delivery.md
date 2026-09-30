# Delivering WeForge Method to Babbie

WeForge Method is delivered to the Orca controller that Babbie Ops runs, where
Claude Code and Codex sessions start. Babbie keeps a Git checkout of this
repository's `main` at one path inside the controller, and the controller image
holds the two managed files that register the
[instructions loader](../loader/README.md) from that checkout:
`/etc/claude-code/managed-settings.d/weforge-method.json` and
`/etc/codex/requirements.toml`, as the
[Claude](../harnesses/claude/README.md#instructions-loader) and
[Codex](../harnesses/codex/README.md#instructions-loader) harness packages
describe. Both harnesses have the `weforge` plugin installed from the checkout.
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
result. The loader, the instructions and the capability catalog are read from
the checkout, so they change when it moves; the managed files change only with
the controller image. The controller keeps running throughout.

## Prerequisite

Babbie issue `a0ac0640a501e13aee3a39f37c4d3e98ef3c3e64` in `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` asks Babbie
for this arrangement: the checkout, the two managed files, the plugin installed
and updated in both harnesses, the `library` skill placed from
`pentaxis93-library`, and the earlier placement removed.
`rad issue show a0ac0640a501e13aee3a39f37c4d3e98ef3c3e64 --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` tells
whether it is solved. Until it is, delivery cannot run: ship ends at the merge
and says so, and Babbie's controller keeps the last revision it placed.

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
3. Read the checkout's path from the loader's registration, and confirm that the
   checkout is at the merged commit:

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
   update commands ([Claude Code](../harnesses/claude/README.md#install),
   [Codex](../harnesses/codex/README.md#install)). A registration that is
   missing, doubled or points elsewhere, an untrusted hook, or a skill that
   shares a name with one of the plugin's is Babbie's to correct: request it
   through a Radicle issue in Babbie Ops, `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`,
   as the [weforge:radicle](../weforge/skills/radicle/SKILL.md) skill
   describes.
5. Start fresh Claude Code and Codex sessions in a project that selects the
   integration, since running sessions keep the skills and context they loaded.
   In each, first confirm that the session holds the instructions header naming
   the project's `.weforge/method.toml` and the integration's directory in the
   checkout, and, when `workspace.toml` names a directory, the Workspace section
   with its paths, then that the plugin's skills are listed under `weforge:`,
   then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios),
   starting with **Instructions arrive**.

Delivery is complete when the installation check passes and every qualification
step succeeds. If a step fails, inspect what the earlier steps changed on the
target before running anything again.
