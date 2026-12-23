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
  order and what it asks of its builder, each line at most once:

  ```text
  **Waits on:** Part 2 merged, Part 3 closed
  **Weight:** routine
  ```

  `**Waits on:**` is `nothing`, or items separated by commas, each
  `Part <n> merged` or `Part <n> closed`, with another feature's slug before
  `Part` where the part is not this plan's. It may run on to the next lines, up
  to a blank line or a line that opens with `**`. `**Weight:**` is `routine` or
  `complex`. Any other wording is refused, as is a part that waits on itself.

  The `**Waits on:**` line of every part of the plan is read before any store,
  those of parts that cannot be derived among them: a part of the plan that no
  heading names, and a circle among the parts, are refused.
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

1. Reads the plan's part and the spec's Intent and Non-goals, and finds the
   rig by its name in `gc rig list --json`.
2. Finds exactly one city-scope feature epic labelled with the slug. Its
   priority is used for the part and its tasks.
3. Finds the rig's part epic by its slug and `member:<repository>` labels
   and its `weforge.plan.part` number. Reuses a single live match or creates
   a part if none matches. Several matches or a closed match stop both a
   preview and a real run before any file or bead changes. A closed part's
   saved task keys still point to its old work. An old part with no number
   is left as it is.
4. Where the part has either line, records it on the part's bead
   ([the order and the weight](#the-order-and-the-weight)).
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
7. Puts tasks without a parent beneath the part. On a rerun, rewrites a
   changed brief only while its task is open and unassigned. Names removed
   tasks and leaves them for the Mayor.
8. Prints the part, convoy, task results and sling variables. The Mayor
   slings the convoy through the city's continuation with the upstream
   Mayor skill's sling and these variables, including the forge's flags.
   This command prepares the inputs; the Mayor starts the build.

Every `gc` call names the city. The feature epic lookup reads the city's
store; each part and task operation names `bd --rig <rig>`. All generated
files stay in the build directory under the rig's worktrees directory.

## The order and the weight

Each part a `**Waits on:**` line names is one bead: the one with that feature's
slug and `weforge.plan.part`, closed ones included, in a rig's scope, or in the
city's beneath the feature's epic. Several are refused. So is none, naming the
part to make first: derive a plan's parts in the order they wait in. The order
is then checked as [`wait --for`](../wait/help.md#what-a-bead-waits-for) checks
it, and written by the same rules to `weforge.wait.for`, the blocking edges
first. The weight is written to `weforge.plan.weight`.

A new part takes its weight as it is made, and its order next. A run that stops
between them leaves a part with no order, which the next run writes. A part
that is there gets a key it does not have. A key it holds is left, with its
edges, whatever the plan says, since the Mayor may have mended it; where it
differs from the plan's, `left: part <n> <key>` says so. A part with neither
line gets no key.

A dry run makes every check and writes nothing. A part the plan names that no
store holds yet is no refusal there, so a plan can be checked whole before any
part of it exists.

## Output

On standard output, one line each, with task results between the convoy and
rig lines. Paths are absolute:

```text
part: <id>
convoy: <id>
waits on: [<slug> ]part <n>, not made yet
would link: <bead>
would record: <key>
linked: <bead>
recorded: <key>
left: part <n> <key>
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

The lines of the order and the weight come first: `waits on:`, `would link:`
and `would record:` in a dry run, `linked:` and `recorded:` in a real one, and
`left:` in both.

Each task result appears only when that action applies. A dry run prints
`part: would be made` or `convoy: would be made` when no existing ID is
available, and `made: <task number> would be made` for new tasks. A proposed
parent update is `would parent: <task number> <id>`; a proposed brief rewrite
adds `would rewrite` to its `rewrote:` line. These are previews; no store
change has been made.

## Exit status

`0` done; `1` a child command or file write failed, with its message on
standard error; `2` invalid arguments or a refusal, such as an unreadable
section, a repository that is not a rig, an absent or ambiguous feature epic
or part, a missing worktrees directory, or an upstream script that cannot
be found.
