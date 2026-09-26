# Delivering WeForge Method to Babbie

WeForge Method is delivered to Babbie's Claude Code and Codex controller
profiles. Babbie follows this repository's `main`, so a merge here reaches it
without a change in Babbie, within the limits below. Babbie Ops names the
repository in its `recipes/orca/sources.json`, and its `p93-orca host refresh`
places whatever `main` holds. A user timer, `p93-refresh.timer`, runs the
refresh hourly, so a merge reaches the controller within the hour on its own.
Delivery runs the refresh at once and verifies what it placed.

The refresh fetches `main` from the host's Radicle node storage,
`~/.radicle/storage/z2LuffJQq988nTwt4xePkdaD8kpYE`, into a clone under
`/var/mnt/stores/orca/sources/weforge-method`. From that clone it places the
Superpowers integration's capability catalog,
`methodologies/superpowers/agent-types.toml`, then the skills declared by
`weforge/skills.json`, `harnesses/codex/skills.json` and
`harnesses/claude/skills.json` in both harness profiles. The catalog's host
path is `/var/mnt/stores/orca/controller-profile/.config/weforge/superpowers/agent-types.toml`,
which Orca sees as `/var/lib/orca/.config/weforge/superpowers/agent-types.toml`;
both harnesses expand `~/.config/weforge/superpowers/agent-types.toml` to that
file. Other files in `.config/weforge/`, such as `routing.json`, belong to other
tools and stay as they are. The controller keeps running throughout, since its
home is the profile mount.

## What Babbie accepts

Babbie validates a Method revision before placing any of it: the three
manifests and the skills they declare, with their names, frontmatter and
regular tracked files; the catalog's version 1, its exact fields, harnesses
`claude` and `codex`, efforts `low`, `medium`, `high` and `xhigh`, and safe tier
and model names; and every source and destination path. A revision it rejects
leaves the profile exactly at the last revision it accepted, and the refresh
reports the error. A Method change that Babbie's validator would reject, such as
adding an effort level or a catalog field, therefore needs the matching Babbie
change merged first and present in the host checkout the refresh runs from.
Request it through a Radicle issue in Babbie Ops,
`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`, as the radicle skill describes.

Babbie deletes only the Method state it names as retired. The retired skill
names are `RETIRED_SKILLS` in its `recipes/orca/p93_orca/placement.py`, and a
manifest that declares one of them is rejected, so a new skill cannot reuse a
retired name without a Babbie change. A skill this repository stops declaring
stays installed in both profiles until Babbie adds its name there, so retiring
a skill needs the same kind of request.

## Procedure

Delivery follows the merge, as ship's final step. Babbie's
`recipes/orca/README.md` and `recipes/orca/SSH.md` describe host access, the
refresh and its output, and operational limits. The commands below run from
inside the controller and reach the host through `ssh babbie-host`; Babbie's
commands run in its host checkout, `/var/home/core/src/pentaxis93-babbie-ops`.

1. Run `python3 checks/check.py` in the merged revision. Confirm that the
   host's node storage holds the merged commit as `main`:

       ssh babbie-host 'git --git-dir ~/.radicle/storage/z2LuffJQq988nTwt4xePkdaD8kpYE rev-parse refs/heads/main'

   Confirm that the host checkout is clean and at Babbie's `main`, since the
   refresh runs Babbie's validator and placement from it. The first command
   prints nothing, and the other two print the same commit:

       ssh babbie-host 'cd /var/home/core/src/pentaxis93-babbie-ops && git status --porcelain && git rev-parse HEAD && git --git-dir ~/.radicle/storage/z3JziWtUUNHnQpkWwN7dzXu8aeofd rev-parse refs/heads/main'

2. Record the state that placement must leave unchanged. Inside the controller
   the profile is the home directory, so this command lists the type, mode, path
   and symlink target of everything under both harnesses' skills and plugins and
   `.config/weforge`, then the SHA-256 of each file, and ends with a line holding
   the controller's image ID and start time:

       mkdir -p /tmp/weforge-delivery && (cd ~ && {
         find .claude/skills .codex/skills .claude/plugins .codex/plugins .config/weforge -printf '%y %m %p %l\n' | sort
         find .claude/skills .codex/skills .claude/plugins .codex/plugins .config/weforge -type f -print0 | sort -z | xargs -0 sha256sum
         ssh babbie-host 'podman inspect orca-controller --format "{{.Image}} {{.State.StartedAt}}"'
       } > /tmp/weforge-delivery/before.txt)

   If the last line is not the image ID and start time, run it again.

3. Run the refresh and keep the JSON it prints:

       ssh babbie-host 'cd /var/home/core/src/pentaxis93-babbie-ops && recipes/orca/p93-orca host refresh --json'

   Its `result.sources["weforge-method"]` entry must report the merged commit as
   `revision` and no `error`. It may report `changed: false` if the timer has
   already placed the merge. An error in another source fails the command
   without affecting the Method; report it with the delivery.
4. Compare every declared skill file and its mode in both profiles with the
   merged revision. Compare the catalog's bytes and SHA-256 with its
   `methodologies/superpowers/agent-types.toml`, and check its mode 0644 and the
   0700 mode of its `weforge` and `weforge/superpowers` directories, and confirm
   that `routing.json` is unchanged. Each skill the merge stopped declaring is
   gone, or a Babbie issue requests its retirement.
5. Run the refresh again and expect `changed: false` for `weforge-method`. Run
   the step 2 command again, writing `/tmp/weforge-delivery/after.txt`, and
   compare:

       diff /tmp/weforge-delivery/before.txt /tmp/weforge-delivery/after.txt

   Lines for the declared skills and the catalog may differ only where the merge
   changed them, and lines for a skill Babbie retires only where the refresh
   lists it as removed. Under `plugins/` the harnesses update their own
   marketplaces and plugin caches, so differences there that the harnesses'
   updates explain are expected, and placement writes nothing there. Any other
   difference is a placement failure. A differing last line means the controller
   restarted, and the delivery failed.
6. Start fresh Claude Code and Codex sessions in a project that selects the
   integration, since running sessions keep the skills they loaded. In each,
   confirm that the declared skills are discovered, then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios).

Delivery is complete when every readback and qualification step succeeds. If
the refresh rejects the revision, the profile still holds the last accepted one:
fix the Method, or request the Babbie change it needs, and deliver again. For any
other failure, inspect what the earlier steps changed on the target before
running anything again.
