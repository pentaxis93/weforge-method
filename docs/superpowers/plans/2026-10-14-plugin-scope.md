# Plugin Scope Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Resolve issue `b30b9cc149e9001fa739e9810c1744064ee9e359`: the documented Claude Code plugin commands bring the record the managed settings use to the checkout's commit, leave no user-scope record, and the installation check fails on a stray one.

**Architecture:** An experiment in a disposable `CLAUDE_CONFIG_DIR` establishes how Claude Code 2.1.299 creates, updates and removes the managed-scope record. `harnesses/claude/README.md` ("Install") then documents the commands the experiment proves, `docs/delivery.md` follows it, and `checks/installation.py` requires exactly one `weforge@weforge-method` record, at managed scope, at the checkout's commit.

**Tech Stack:** Claude Code 2.1.299 plugin CLI; Python 3.11 standard library; Markdown.

**Spec:** Issue `b30b9cc149e9001fa739e9810c1744064ee9e359` in `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` with its 2026-10-14 comment (`rad issue show b30b9cc149e9001fa739e9810c1744064ee9e359` in `/var/home/core/src/weforge-method`). Babbie Ops issue `65ceb180c9090d249e5ae7360c2f12e9299d4d67` consumes the result.

## Global Constraints

- No experiment or check touches `/var/lib/orca/.claude` (running sessions use it) or moves the checkout `/var/lib/orca/.local/share/weforge/method`. Every `claude` command in the experiment runs with `CLAUDE_CONFIG_DIR` set to a directory under `/var/mnt/scratch/work/plugin-scope-experiment/`. No credentials are copied anywhere.
- The managed settings in `/etc/claude-code/managed-settings.d/weforge-method.json` apply to every `CLAUDE_CONFIG_DIR`; they declare the marketplace `weforge-method` at `/var/lib/orca/.local/share/weforge/method` and enable `weforge@weforge-method`.
- `python3 checks/check.py` passes from the repository root.
- Documents state the current design positively: no "no longer", "previously", "used to" wording.
- Prose has no em dashes and no hard line breaks inside paragraphs other than wrapping.
- Commit subjects: capitalized, imperative, no trailing period, at most 50 characters.
- Backwards compatibility of the check's public behaviour: it still prints one `ok:`/`FAIL:` line per thing checked and exits non-zero on any failure.

---

### Task 1: Establish the plugin-scope behaviour by experiment

**Files:**
- Create: `/var/mnt/scratch/work/plugin-scope-experiment/findings.md` (outside the repository; the controller copies what the README needs)

**Interfaces:**
- Produces: answers to the four open questions, each with the exact commands run, their stdout/stderr and the `installed_plugins.json` state before and after. Task 2 transcribes the commands and observations into the README.

- [ ] **Step 1: Prepare**

Create `/var/mnt/scratch/work/plugin-scope-experiment/`. Record `claude --version`. Every `claude` command below runs as `CLAUDE_CONFIG_DIR=<dir> claude ...` with `<dir>` a fresh subdirectory per experiment (`e1`, `e2`, ...). After each command record exit code, stdout, stderr and `cat <dir>/plugins/installed_plugins.json` (and `known_marketplaces.json`).

- [ ] **Step 2: E1, how the managed record arises (question 1)**

In a fresh dir: `claude plugin list --json`; `claude plugin marketplace list`. Then `claude plugin marketplace add /var/lib/orca/.local/share/weforge/method` and list again. Then `claude plugin update weforge@weforge-method --scope managed` and list again. Report at which step a `managed`-scope record for `weforge@weforge-method` first appears, if at all, and its `version` and `installPath`. If no non-session command creates it, run `claude -p 'ok' --max-turns 1` in the dir without credentials and report whether a record appears before the command fails on authentication; do not copy credentials.

- [ ] **Step 3: E2, install and update against a current and a stale managed record (question 2)**

Construct a dir whose `plugins/installed_plugins.json` holds only a managed record at the checkout's commit (from E1, or by writing the record by hand after `marketplace add`, with `installPath` under the dir's `plugins/cache/weforge-method/weforge/<12 hex>`, copied from `/var/lib/orca/.claude/plugins/cache/weforge-method/weforge/<12 hex>`). Run `claude plugin install weforge@weforge-method` and report whether a user-scope record appears. Repeat in a dir whose managed record is stale (version and installPath for `41e9272ee2d4`, whose cache directory exists in the controller's cache). Then in the stale dir run `claude plugin update weforge@weforge-method` (no scope) and report which record moved; then `claude plugin update weforge@weforge-method --scope managed` and report. Also run `claude plugin update weforge@weforge-method --scope managed` in a fresh dir where `marketplace add` has not run, to learn whether the update needs the marketplace added first.

- [ ] **Step 4: E3, removing a stray user record (question 3)**

In a dir with both records at the same commit, run `claude plugin uninstall weforge@weforge-method --scope user` and report: exit code, which records remain, whether the managed record's `installPath` directory still exists, and what `claude plugin list --json` prints after.

- [ ] **Step 5: Write findings**

Write `findings.md` with one section per question: the answer in one or two sentences, then the evidence. Add a final section "Commands to document" giving the install-once sequence and the after-move sequence the evidence supports, and a "Caveats" section for anything observed that the README should warn about (for example `readFromFolder`, whether `marketplace update` is needed for a directory marketplace). Leave the experiment directories in place.

---

### Task 2: Document the proven commands and tighten the check

Task 1's findings (`/var/mnt/scratch/work/plugin-scope-experiment/findings.md`, Claude Code 2.1.299, 2026-10-14) established:

- No plugin command creates the managed-scope record. A session start records the marketplace from the managed declaration, and the next session start adds the managed record to `plugins/installed_plugins.json`; a `claude -p` run that fails on login counts as a session start. `claude plugin install` and `uninstall` reject `--scope managed`; `claude plugin update --scope managed` fails with `not_installed` until the record exists.
- `claude plugin install weforge@weforge-method` always adds a user-scope record beside the managed one. `claude plugin update weforge@weforge-method` without `--scope` serves the user record when one exists and leaves the managed record behind; with only a managed record it updates that one.
- `claude plugin update weforge@weforge-method --scope managed` moves the managed record to the checkout's commit, exits 0 also when already current (`"updateOutcome":"up_to_date"` with `--json`), and needs no `marketplace add` or `marketplace update` first.
- `claude plugin uninstall weforge@weforge-method --scope user` removes exactly the user record and leaves the managed record and its `installPath` directory; it exits 1 (`"failureCode":"not_installed_at_scope"`) when there is no user record. A session start also drops a user record beside a managed one, keeping the managed record's version.
- Sessions load the plugin's skills from the checkout, which `claude plugin list --json` reports as `readFromFolder`, never from `installPath`. A managed record a session start created has no directory at `installPath` until an update moves the version.

**Files:**
- Modify: `harnesses/claude/README.md` (the "Install" section only)
- Modify: `docs/delivery.md` (step 4 of the Procedure)
- Modify: `checks/installation.py` (module docstring, `claude_has_plugin`, `claude_routes`, the thing name for the Claude Code route check in `main`)
- Modify: `checks/check_installation.py` (the Claude Code route cases and a new stray-record case)

**Interfaces:**
- Produces: the documented after-move command `claude plugin update weforge@weforge-method --scope managed`, which Babbie Ops issue 65ceb18 adopts.

- [ ] **Step 1: Write the failing check cases**

In `checks/check_installation.py`, in `defects`, add:

```python
        ("a user-scope Claude Code record beside the managed one",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.append(record("weforge@")(r) | {"scope": "user"})),
         {CLAUDE_PLUGIN: "also installed at user scope"}),
        ("the Claude Code plugin at user scope only",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("weforge@")(r).update(scope="user")),
         {CLAUDE_PLUGIN: "installed at user scope, not managed"}),
```

Remove the two cases that act on `claude_copy(base, commit)` ("a Claude Code copy missing a routed file" and "a Claude Code copy whose route writes to stderr"), and add one Codex case that keeps the stderr path covered:

```python
        ("a Codex copy whose route writes to stderr",
         lambda base: (codex_copy(base) / "loader/skills/method/route").write_text(
             (codex_copy(base) / "loader/skills/method/route").read_text()
             + "\nimport sys; sys.stderr.write('warning\\n')\n"),
         {CODEX_COPY: "differs from the checkout in loader", CODEX_ROUTES: "wrote to stderr"}),
```

If `codex_cache_is_current` does not compare `loader`, drop the `CODEX_COPY` entry from that case's expectations rather than widening the comparison. Rename `CLAUDE_ROUTES` to the new thing name from Step 2. Run `python3 checks/check_installation.py` and confirm it fails on the two new Claude cases.

- [ ] **Step 2: Tighten `checks/installation.py`**

`claude_has_plugin` requires exactly one `weforge@weforge-method` record (after `claude_plugins` drops project records): none at all fails `weforge@weforge-method is not installed`; a record at a scope other than `managed` beside the managed one fails `weforge@weforge-method is also installed at user scope; remove it with claude plugin uninstall weforge@weforge-method --scope user` (naming the scope found); records without a managed one fail `weforge@weforge-method is installed at user scope, not managed` (naming the scope found); then the enabled and version checks as today, against the managed record. Keep the messages worded to follow the thing's name.

`claude_routes` runs the route only from the checkout in place, with `CLAUDECODE=1` and `CLAUDE_CONFIG_DIR`, after confirming the plugin is installed (so a missing plugin still reports `is not installed` for this thing, as the existing "the Claude Code plugin missing" case expects). It reads no `installPath`. Rename the thing in `main` from `Claude Code's copy of the plugin routes the {name} integration` to `The checkout routes the {name} integration as Claude Code runs it`, and update `CLAUDE_ROUTES` in the test to match. Update the module docstring: Claude Code has the plugin at the checkout's revision at managed scope and no other, and the route check for Claude Code runs the checkout in place.

`python3 checks/check_installation.py` passes; then `python3 checks/check.py` passes.

- [ ] **Step 3: Rewrite "Install" in `harnesses/claude/README.md`**

Replace the section from `## Install` to the end of the file with the text below, keeping the JSON block as it is today. Wrap paragraphs at 80 columns like the rest of the file; no em dashes; no "no longer"/"previously" wording.

```markdown
## Install

An environment keeps a Git checkout of this repository at one absolute path,
`<checkout>` below; `~/.local/share/weforge/method` is the conventional one. The
checkout is a marketplace, `weforge-method`, that offers one plugin, `weforge`,
with this repository's skills. The skills are invoked under the plugin's name,
as `/weforge:ship`.

The environment declares the marketplace and enables the plugin in Claude
Code's managed settings, the root-owned files under `/etc/claude-code` that
Claude Code treats as policy, in a file of its own,
`/etc/claude-code/managed-settings.d/weforge-method.json`:

(the JSON block, unchanged)

`<checkout>` is the checkout's absolute path as Claude Code sees it. Claude Code
merges the file with its other managed settings, so the entries share no file
with settings that Claude Code or other tools rewrite.

Claude Code installs the plugin from that declaration itself, at session start:
one session start records the marketplace, and the next adds a managed-scope
record for the plugin to `plugins/installed_plugins.json` under the
configuration directory (observed on 2026-10-14 with Claude Code 2.1.299; a
`claude -p` run that stops at the login prompt counts as a session start). No
plugin command installs at the managed scope: `claude plugin install` and
`claude plugin uninstall` accept only `user`, `project` and `local`, and
`claude plugin update --scope managed` fails until the record exists.
`claude plugin list --json` then reports one entry for `weforge@weforge-method`,
with `"scope": "managed"` and the first 12 characters of the checkout's commit
as `version`.

After the checkout moves to another commit:

```sh
claude plugin update weforge@weforge-method --scope managed
```

The command moves the managed record to the checkout's commit, reports both
versions, and exits 0 when the record is already current. It needs no
`claude plugin marketplace add` or `marketplace update` before it. Without
`--scope`, `update` serves a user-scope record when one exists and leaves the
managed record where it was.

A session reads the plugin's skills from the checkout itself, which
`claude plugin list --json` reports as `readFromFolder`, and never from the
copy under `installPath`, which a record a session start created does not even
have on disk. A new session therefore has the checkout's skills as soon as the
checkout moves, and the update brings the installation record to the same
commit. Running sessions keep the skills they loaded.

`claude plugin install weforge@weforge-method` adds a user-scope record beside
the managed one. The record diverts the unscoped `update`, and the next session
start drops it while the managed record keeps its version, so a checkout move
followed by the unscoped update leaves the managed record stale. Remove such a
record with:

```sh
claude plugin uninstall weforge@weforge-method --scope user
```

It leaves the managed record and its directory in place, and exits 1 when there
is no user-scope record.

`python3 checks/installation.py`, run from the checkout after every install and
update, reads the managed settings and `claude plugin list --json`. It reports a
marketplace declared elsewhere, a plugin that is not enabled, missing, at
another commit or recorded at a scope other than managed, a checkout whose
route, run as Claude Code runs it in place, does not print an integration's
routing, and a skill in `~/.claude/skills` that shares a name with one of the
plugin's.
```

- [ ] **Step 4: Update `docs/delivery.md`**

In step 4 of the Procedure, replace the sentence beginning `A plugin behind the checkout, or an installed copy that does not route an integration, is brought up to date` with: `A plugin behind the checkout is brought up to date with its harness's update command ([Claude Code](../harnesses/claude/README.md#install), [Codex](../harnesses/codex/README.md#install)), and a user-scope Claude Code record beside the managed one is removed as the Claude Code package describes.` Keep the rest of the step. Confirm `python3 checks/check.py` still passes (it checks links).

- [ ] **Step 5: Commit**

One commit, subject `Update the plugin at the managed scope`, body naming the four files and that it resolves issue b30b9cc149e9001fa739e9810c1744064ee9e359.
