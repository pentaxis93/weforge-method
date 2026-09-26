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
`methodologies/superpowers/agent-types.toml`, its instructions,
`methodologies/superpowers/instructions.md`, and the
[instructions loader](../loader/load-instructions), then the skills declared by
`weforge/skills.json`, `harnesses/codex/skills.json`,
`harnesses/claude/skills.json` and `methodologies/superpowers/skills.json` in
both harness profiles. The catalog and instructions are mode 0644 in 0700
directories; the loader is mode 0755 in a
0700 directory. The catalog's host path is
`/var/mnt/stores/orca/controller-profile/.config/weforge/superpowers/agent-types.toml`,
which Orca sees as `/var/lib/orca/.config/weforge/superpowers/agent-types.toml`;
both harnesses expand `~/.config/weforge/superpowers/agent-types.toml` to that
file. The instructions are beside the catalog in
`.config/weforge/superpowers/instructions.md`. The loader is at
`.local/share/weforge/load-instructions` in the controller profile. The
environment, not Method, writes `.config/weforge/superpowers/library.toml` when
it offers a reference library, as
[ADR 0010](adr/0010-the-superpowers-integration-consults-a-configured-reference-library.md)
describes. The profile is `/var/mnt/stores/orca/controller-profile` on the host
and `/var/lib/orca` inside the controller, so the hook command is
`/var/lib/orca/.local/share/weforge/load-instructions`. Babbie registers that
command as a SessionStart hook in `.claude/settings.json` and
`.codex/hooks.json`, with the Codex trust entry in `.codex/config.toml`, as the
[Claude](../harnesses/claude/README.md#instructions-loader) and
[Codex](../harnesses/codex/README.md#instructions-loader) harness packages
describe. Other files in `.config/weforge/`, such as `routing.json`, belong to
other tools and stay as they are. The controller keeps running throughout,
since its home is the profile mount.

## What Babbie accepts

Babbie validates a Method revision before placing any of it: the four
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

## Prerequisites

Babbie issue `ac622c448a04fdc7dc2b7bb3af342c64c19c3b8b` in
`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` asks Babbie to place the instructions
and loader and to register the hook. Check whether it is solved:

    rad issue show ac622c448a04fdc7dc2b7bb3af342c64c19c3b8b --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd

Babbie issue `6552b935625544ec46fbc0846c1a3ac49b0ca2ae` in
`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` asks Babbie to place the Superpowers
integration's skills and a reference library catalogue. Check whether it is
solved:

    rad issue show 6552b935625544ec46fbc0846c1a3ac49b0ca2ae --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd

Until both issues are solved, delivery cannot run, and ship ends at the merge
and says so.

## Procedure

Delivery follows the merge, as ship's final step. Babbie's
`recipes/orca/README.md` and `recipes/orca/SSH.md` describe host access, the
refresh and its output, and operational limits. The commands below run from
inside the controller and reach the host through `ssh babbie-host`; Babbie's
commands run in its host checkout, `/var/home/core/src/pentaxis93-babbie-ops`.

1. Confirm that the prerequisites are solved. Run `python3 checks/check.py` in
   the merged revision. Confirm that the host's node storage holds the merged
   commit as `main`:

       ssh babbie-host 'git --git-dir ~/.radicle/storage/z2LuffJQq988nTwt4xePkdaD8kpYE rev-parse refs/heads/main'

   Confirm that the host checkout is clean and at Babbie's `main`, since the
   refresh runs Babbie's validator and placement from it. The first command
   prints nothing, and the other two print the same commit:

       ssh babbie-host 'cd /var/home/core/src/pentaxis93-babbie-ops && git status --porcelain && git rev-parse HEAD && git --git-dir ~/.radicle/storage/z3JziWtUUNHnQpkWwN7dzXu8aeofd rev-parse refs/heads/main'

2. Record the state before placement, including what must remain unchanged.
   Inside the controller the profile is the home directory, so this command
   lists the type, mode, path and symlink target of everything under both
   harnesses' skills and plugins, `.config/weforge`, `.local/share/weforge`,
   and the three hook and trust files, then the SHA-256 of each file. Missing
   paths get an `absent` line. The record ends with the controller's image ID
   and start time. The command also copies the hook and trust files into
   `/tmp/weforge-delivery/before/`, for step 5 to compare entry by entry:

       record=before && mkdir -p /tmp/weforge-delivery/$record && (cd ~ && {
         paths=(.claude/skills .codex/skills .claude/plugins .codex/plugins .config/weforge .local/share/weforge .claude/settings.json .codex/hooks.json .codex/config.toml)
         present=()
         for path in "${paths[@]}"; do
           if test -e "$path" || test -L "$path"; then present+=("$path"); else printf 'absent %s\n' "$path"; fi
         done
         find "${present[@]}" -printf '%y %m %p %l\n' | sort
         find "${present[@]}" -type f -print0 | sort -z | xargs -0 sha256sum
         ssh babbie-host 'podman inspect orca-controller --format "{{.Image}} {{.State.StartedAt}}"'
       } > /tmp/weforge-delivery/$record.txt
       for file in .claude/settings.json .codex/hooks.json .codex/config.toml; do
         if test -f "$file"; then cp --parents "$file" /tmp/weforge-delivery/$record/; fi
       done)

   If the last line is not the image ID and start time, run it again.

3. Run the refresh and keep the JSON it prints:

       ssh babbie-host 'cd /var/home/core/src/pentaxis93-babbie-ops && recipes/orca/p93-orca host refresh --json'

   Its `result.sources["weforge-method"]` entry must report the merged commit as
   `revision` and no `error`. It may report `changed: false` if the timer has
   already placed the merge. An error in another source fails the command
   without affecting the Method; report it with the delivery.
4. Compare every declared skill file and its mode in both profiles with the
   merged revision. Compare the bytes and SHA-256 of the catalog, instructions
   and loader with `methodologies/superpowers/agent-types.toml`,
   `methodologies/superpowers/instructions.md` and `loader/load-instructions` in
   that revision. Check their modes 0644, 0644 and 0755, and the 0700 mode of
   the `.config/weforge`, `.config/weforge/superpowers` and
   `.local/share/weforge` directories. Read
   `.config/weforge/superpowers/library.toml`: it holds exactly
   `format_version = 1` and a `catalogue` naming an existing file, as the
   [library skill](../methodologies/superpowers/skills/library/SKILL.md)
   requires. Confirm that `routing.json` is unchanged.
   Each skill the merge stopped declaring is gone, or a Babbie issue requests
   its retirement. Read back `.claude/settings.json` and `.codex/hooks.json`:
   each holds exactly one SessionStart group running
   `/var/lib/orca/.local/share/weforge/load-instructions`, with no matcher and a
   timeout of 10. Read back the
   `hooks.state."/var/lib/orca/.codex/hooks.json:session_start:N:0"` trust entry
   for that group's index in `.codex/config.toml` and verify its hash with the
   Codex harness package's recipe.
5. Run the refresh again and expect `changed: false` for `weforge-method`. Run
   the step 2 command again with `record=after`, and compare the records:

       diff /tmp/weforge-delivery/before.txt /tmp/weforge-delivery/after.txt

   Lines for the declared skills and the catalog may differ only where the merge
   changed them, and lines for a skill Babbie retires only where the refresh
   lists it as removed. Differences under `.config/weforge` and
   `.local/share/weforge` may reflect placement of the catalog, instructions
   and loader, or Babbie's writing of the environment's `library.toml`. Under
   `plugins/` the harnesses update their own marketplaces and plugin caches, so
   differences there that the harnesses' updates explain are expected, and
   placement writes nothing there. The lines for
   `.claude/settings.json`, `.codex/hooks.json` and `.codex/config.toml` are
   judged by comparing their copies instead. Placement may change only the
   loader's SessionStart group and its trust entry, and Codex itself records
   each project directory it trusts in `config.toml`'s `projects` tables, so
   the comparison sets those aside and prints each file with any other change:

       python3 - <<'EOF'
       import json
       from pathlib import Path
       import tomllib

       LOADER = "/var/lib/orca/.local/share/weforge/load-instructions"
       TRUST = "/var/lib/orca/.codex/hooks.json:session_start:{}:0"

       def remove_loader(settings):
           """Remove the loader's SessionStart group and return its index."""
           groups = settings.get("hooks", {}).get("SessionStart", [])
           for index, group in enumerate(groups):
               if any(hook.get("command") == LOADER for hook in group.get("hooks", [])):
                   del groups[index]
                   if not groups:
                       del settings["hooks"]["SessionStart"]
                   return index
           return None

       def entries(record):
           def load(name, parse):
               path = Path("/tmp/weforge-delivery", record, name)
               return parse(path.read_bytes()) if path.exists() else {}
           claude = load(".claude/settings.json", json.loads)
           codex = load(".codex/hooks.json", json.loads)
           config = load(".codex/config.toml", lambda data: tomllib.loads(data.decode()))
           remove_loader(claude)
           index = remove_loader(codex)
           if index is not None:
               config.get("hooks", {}).get("state", {}).pop(TRUST.format(index), None)
           config.pop("projects", None)
           return {"settings.json": claude, "hooks.json": codex, "config.toml": config}

       before, after = entries("before"), entries("after")
       for name in before:
           if before[name] != after[name]:
               print(f"{name} changed beyond the loader's entries")
       EOF

   Any other difference, and any file the comparison prints, is a placement
   failure. A differing last line means the controller restarted, and the
   delivery failed.
6. Start fresh Claude Code and Codex sessions in a project that selects the
   integration, since running sessions keep the skills and context they loaded.
   In each, first confirm that the session holds the instructions header naming
   the project's `.weforge/method.toml`, then that the declared skills are
   discovered, including `library`, then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios),
   including the three library scenarios.

Delivery is complete when every readback and qualification step succeeds. If
the refresh rejects the revision, the profile still holds the last accepted one:
fix the Method, or request the Babbie change it needs, and deliver again. For any
other failure, inspect what the earlier steps changed on the target before
running anything again.
