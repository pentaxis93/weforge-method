# Derive a part's beads and build inputs

Turn a part of an approved plan into its epic, tasks, convoy and build inputs,
so the Mayor can sling the convoy with the printed variables. The command
rearranges the spec and plan's text into upstream's three files and runs
upstream's bead creation script.

```sh
gc weforge-method derive <plan> --part <n> [--city <path>] [--dry-run]
```

- `<plan>` is the approved plan. Its header names the feature with `Slug:` and
  its spec with `**Spec:**`, both backticked. The spec's path is relative to
  the repository that holds the plan, which may describe another rig's part.
- `--part <n>` selects `### Part <n>: <repository>, <title>`. Its prose comes
  before `**Requirements**`, followed by the numbered requirements. Its
  `#### Task <n>.<m>: <title>` sections each name `**Covers:**` numbers and a
  `Verify:` paragraph; they are numbered consecutively from `<n>.1`.
  Between its heading and `**Requirements**` a part may say its place in the
  order: `**Waits on:**`, then `nothing`, or items separated by commas, each
  `Part <n> merged` or `Part <n> closed`, with another feature's slug before
  `Part` where the part is not this plan's. It may run on to the next lines, up
  to a blank line or a line that opens with `**`. Any other wording is refused.
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.
- `--dry-run` reads the inputs and prints the part, convoy, task results and
  sling variables that a real run would give. It writes nothing: no artifact
  directory, no `requirements.md`, `implementation-plan.md` or `tasks.md`, no
  epic, task or convoy, and no bead. It does not run upstream's bead script,
  so it does not check that the script is present or that the script would
  accept `tasks.md`; a real run does both.

The part's repository must be a rig in that city. Upstream's script creates
beads in a rig's scope alone; the command refuses a repository that is not a
rig. The Mayor charges a hand with such a part instead, and its beads are made
by the forms the skill `weforge-method.loop` gives for a repository that is not
a rig.

## What it does

In this order, stopping at the first command that fails:

1. Reads the plan's part and the spec's Intent and Non-goals, finds the rig
   by its name in `gc rig list --json`, and checks that the rig's checkout
   holds an `AGENTS.md` with a `Checks:` line.
2. Finds exactly one city-scope feature epic labelled with the slug. Its
   priority is used for the part and its tasks.
3. Finds the rig's part epic by its slug and `member:<repository>` labels
   and its `weforge.plan.part` number. Reuses a single live match or creates
   a part if none matches. Several matches or a closed match stop both a
   preview and a real run before any file or bead changes. A closed part's
   saved task keys still point to its old work. An old part with no number
   is left as it is.
4. Records the order that a `**Waits on:**` line gives, as [`wait
   --for`](../wait/help.md#what-a-bead-waits-for) does. Each part it names is
   the one bead with that feature's slug and number, in any scope, so derive a
   plan's parts in the order they wait in. A part that already has
   `weforge.wait.for` keeps it, since the Mayor may have mended it, and a dry run
   does not read the order.
5. Resolves the rig's existing `worktrees` directory and, unless this command
   is a dry run, writes `requirements.md`, `implementation-plan.md` and
   `tasks.md` under `weforge-build.<slug>.<n>/` there. On a rerun, carries the
   status, `created_beads_at` and Created Beads record from the old `tasks.md`.
6. Unless this command is a dry run, finds `create_beads_from_tasks.py` beside
   the first formula search path returned by `gc formula show
   build-from-convoy --json` that supplies it. Runs it on `tasks.md`, first
   with `--dry-run`, then for real. Both calls use `--force` once the carried
   status is `created`; upstream's script reuses the recorded task keys and
   makes only new ones.
7. Labels the convoy with the slug and `member:<repository>` and records the
   part on it as `weforge.publish.part` when absent, leaving any existing
   record alone. Puts tasks without a parent beneath the part. On a rerun,
   rewrites a changed title or brief only while its task is open and
   unassigned. Names removed tasks and leaves them for the Mayor.
8. Prints the part, convoy, task results and sling variables. The Mayor starts
   the build with `gc sling <rig>/gc.run-operator <convoy> --on <continuation>`,
   using the city's continuation formula and one `--var key=value` for each
   printed variable, including the forge's flags.

Every `gc` call names the city. The feature epic lookup reads the city's
store; each part and task operation names `bd --rig <rig>`. All generated
files stay in the build directory under the rig's worktrees directory.

## Output

On standard output, one line each, with task results between the convoy and
rig lines. Paths are absolute:

```text
part: <id>
convoy: <id>
linked: <bead>
recorded: weforge.wait.for
made: <task number> <id>
rewrote: <task number> <id>
removed: <task number> <id>
left: <task number> <id> claimed
rig: <rig>
var: artifact_root=<dir>/
var: requirements_path=<dir>/requirements.md
var: plan_path=<dir>/implementation-plan.md
var: decomposition_path=<dir>/tasks.md
var: interaction_mode=autonomous
var: push=true
var: open_pr=true
```

Each task result appears only when that action applies. A dry run prints
`part: would be made` or `convoy: would be made` when no existing ID is
available, and `made: <task number> would be made` for new tasks. A proposed
parent update is `would parent: <task number> <id>`; a proposed title or brief
rewrite adds `would rewrite` to its `rewrote:` line. These are previews; no
store change has been made.

## Exit status

`0` done; `1` a child command or file write failed, with its message on
standard error; `2` invalid arguments or a refusal, such as an unreadable
section, a repository that is not a rig, a rig without an `AGENTS.md`
`Checks:` line, an absent or ambiguous feature epic or part, a missing
worktrees directory, or an upstream script that cannot be found.
