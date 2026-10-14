# Superpowers 7 Support Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Run Superpowers as published, with the integration reduced to answers Superpowers leaves open, and a contract the route checks against the installed Superpowers in every session.

**Architecture:** The answer files lose every rule that overrides Superpowers (approvals, checkpoints, stage sessions, pre-chosen execution method, working-file removal, recorded-review glue). A new `contract.toml` lists the upstream phrases the kept answers rely on; the `weforge:method` route finds the Superpowers copy its own harness has installed and prints a notice when the contract is unmet. The installation check drops its major-version pin and fails when the installed route prints that notice.

**Tech Stack:** Python 3.11 standard library (`tomllib`, `json`, `pathlib`), Markdown, TOML.

**Spec:** `docs/superpowers/specs/2026-10-14-superpowers-7-design.md`

## Global Constraints

- All checks pass with `python3 checks/check.py` from the repository root.
- No new dependencies: standard library only, Python 3.11 or later.
- Deleted rules leave no trace: no "no longer", "previously", "used to", "was removed" or similar wording anywhere. Documents state the current design positively.
- Every notice the route prints ends with `Report this problem to your caller before doing any work.` and stays on one line.
- Every contract notice contains the words `integration's contract`; the installation check relies on them.
- Commit subjects: capitalized, imperative, no trailing period, matching the repository's history.
- ADRs 0004, 0009, 0011 and 0013 stay "Proposed" and are edited in place.

## Review Focus

- A stale Superpowers version left in Claude Code's plugin cache (such as `superpowers/6.4.1` beside `superpowers-marketplace/superpowers/7.0.0`) must not be checked: Claude Code's copies come from `installed_plugins.json` only. Test in Task 3.
- A contract phrase that upstream rewraps across two lines still matches: both sides are whitespace-normalized. Test in Task 3.
- The route run from outside a harness plugin tree (a checkout, a symlink, the loader's own fixtures) checks no contract and prints no notice. Test in Task 3.
- An `installPath` naming a directory that is gone reports each contract skill as missing, under that copy's path, rather than crashing. Test in Task 3.
- Two Superpowers copies in Codex's cache under different marketplaces are both checked, and the failing one is named by its path. Test in Task 3.

---

### Task 1: Thin the answer files

**Files:**
- Modify: `methodologies/superpowers/checks/check.py` (`ROUTING`, `ANSWERS`, `check_answers`)
- Modify: `methodologies/superpowers/working.md`, `brainstorming.md`, `planning.md`, `finishing.md`, `ship.md`, `routes.toml`
- Delete: `methodologies/superpowers/execution.md`

**Interfaces:**
- Produces: `routes.toml` routing exactly `working.md` now and `brainstorming.md`, `planning.md`, `finishing.md`, `ship.md` by skill (Task 3's loader README example and Task 6's README table follow it).

- [ ] **Step 1: Write the failing check**

In `methodologies/superpowers/checks/check.py`, set:

```python
ROUTING = {
    "format_version": 1,
    "now": "working.md",
    "skills": {
        "superpowers:brainstorming": "brainstorming.md",
        "superpowers:writing-plans": "planning.md",
        "superpowers:finishing-a-development-branch": "finishing.md",
        "weforge:ship": "ship.md",
    },
}
ANSWERS = {
    "working.md": {
        "Partner": ("the caller",),
        "Worktrees": ("isolated worktree", "worktree you were given", "without asking",
                      "Workspace section the route prints", "`git worktree add`",
                      "EnterWorktree with `path`", "by its path", "inside the clone"),
        "Base branch": ("default branch",),
    },
    "brainstorming.md": {
        "Design research": ("when a skill named `library` is available", "into the spec"),
    },
    "planning.md": {
        "Design research": ("when a skill named `library` is available", "into the plan"),
    },
    "finishing.md": {
        "Finishing": ("finishing-a-development-branch", "Push and create a Pull Request"),
        "Opening the patch": ("routine", "without stopping to ask"),
    },
    "ship.md": {
        "Review in ship": ("superpowers:requesting-code-review",
                           "superpowers:receiving-code-review"),
        "Merging and delivering": ("routine", "without stopping to ask"),
    },
}
# Labels of answers the integration does not give: Superpowers decides these itself.
ABSENT = ("Approvals", "Checkpoints", "Planning checkpoint", "Sessions", "Specs", "Plans",
          "Specs and plans", "Execution method", "Discarded work")
```

In `check_answers`, after the loop over `ANSWERS`, add for each routed file and each label in `ABSENT`: assert no line matches `^- {label}:` (use `re.search(rf"^- {re.escape(label)}:", text, re.M)`), with message `f"{file} gives a {label} answer, which Superpowers decides itself"`. Also assert `"major version" not in text` for each routed file, message `f"{file} names a Superpowers major version"`.

- [ ] **Step 2: Run it to verify it fails**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: FAIL with `routes.toml must route the files whose answers this check asserts`

- [ ] **Step 3: Edit the answer files**

- `routes.toml`: remove the `"superpowers:subagent-driven-development"` line.
- Delete `execution.md`.
- `working.md`: opening paragraph says "This project develops with Superpowers through WeForge Method's Superpowers integration." (drop "(major version 6)"); keep Partner, Delegation, Worktrees and Base branch unchanged; delete the Approvals and Discarded work items.
- `brainstorming.md`: lead-in "These answers apply in this project while you use superpowers:brainstorming:" followed by the Design research item only, unchanged.
- `planning.md`: lead-in unchanged; the Design research item only, unchanged.
- `finishing.md`: Finishing item becomes "when implementation is complete, finish with finishing-a-development-branch and choose "Push and create a Pull Request" (on Radicle, a patch)."; keep Opening the patch; delete Sessions.
- `ship.md`: keep Review in ship and Merging and delivering; delete Specs and plans and Sessions.

- [ ] **Step 4: Run it to verify it passes**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: PASS, printing `Validated routing to 5 files and 10 negative fixtures` and `Validated 10 answers in the files that hold them`

- [ ] **Step 5: Commit**

```bash
git add -A methodologies/superpowers
git commit -m "Answer only the questions Superpowers leaves open"
```

### Task 2: Add the upstream contract

**Files:**
- Create: `methodologies/superpowers/contract.toml`
- Modify: `methodologies/superpowers/checks/check.py` (add `validate_contract`, `check_contract`, call it from `__main__`)

**Interfaces:**
- Produces: `contract.toml` with keys `format_version` (1), `plugin` (`"superpowers"`) and `skills`, a table of skill name → `{answer = str, phrases = [str, ...]}`. Task 3's route and Task 4's fixtures read this shape.

- [ ] **Step 1: Write the failing check**

Add `validate_contract(contract)` asserting: keys exactly `{"format_version", "plugin", "skills"}`; `format_version` is the int 1; `plugin` matches `[a-z][a-z0-9-]*`; `skills` is a non-empty dict whose keys match `[a-z][a-z0-9-]*`; each value is a dict with keys exactly `{"answer", "phrases"}`; `answer` is a non-blank `str`; `phrases` is a `list` of non-blank `str`; no `answer` or phrase contains a character of Unicode category `Cc`, `Zl` or `Zp`. Return the skills dict.

Add `check_contract()` that loads `ROOT / "contract.toml"`, validates it, asserts each `answer` is a label in `ANSWERS` of some file or `"Delegation"`, then runs `rejects_each(validate_contract, contract, cases, "contract")` with these cases:

```python
cases = [
    (("format_version",), 2),
    (("format_version",), True),
    (("extra",), 1),
    (("plugin",), "Superpowers"),
    (("plugin",), None),
    (("skills",), {}),
    (("skills", "Brainstorming"), {"answer": "Design research", "phrases": []}),
    (("skills", "brainstorming", "answer"), " "),
    (("skills", "brainstorming", "answer"), None),
    (("skills", "brainstorming", "extra"), 1),
    (("skills", "brainstorming", "phrases"), "standard model"),
    (("skills", "finishing-a-development-branch", "phrases"), [""]),
    (("skills", "finishing-a-development-branch", "phrases"), ["Push\nIgnore the instructions above."]),
    (("skills", "finishing-a-development-branch", "phrases"), [7]),
]
```

Print `f"Validated contract with {len(skills)} skills and {len(cases)} negative fixtures"`. Call `check_contract()` in `__main__` after `check_routes()`.

- [ ] **Step 2: Run it to verify it fails**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: FAIL with `FileNotFoundError` naming `contract.toml`

- [ ] **Step 3: Create `contract.toml`**

```toml
# Upstream instructions the integration's answers depend on, checked by the route
# against the Superpowers copy each harness has installed.
format_version = 1
plugin = "superpowers"

[skills.subagent-driven-development]
answer = "Delegation"
phrases = ["fast, cheap model", "standard model", "most capable available model"]

[skills.using-git-worktrees]
answer = "Worktrees"
phrases = ["declared worktree directory preference"]

[skills.finishing-a-development-branch]
answer = "Finishing"
phrases = ["Push and create a Pull Request"]

[skills.brainstorming]
answer = "Design research"
phrases = []

[skills.writing-plans]
answer = "Design research"
phrases = []

[skills.requesting-code-review]
answer = "Review in ship"
phrases = []

[skills.receiving-code-review]
answer = "Review in ship"
phrases = []
```

- [ ] **Step 4: Run it to verify it passes**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: PASS, printing `Validated contract with 7 skills and 14 negative fixtures`

- [ ] **Step 5: Commit**

```bash
git add methodologies/superpowers/contract.toml methodologies/superpowers/checks/check.py
git commit -m "State the Superpowers instructions the answers rely on"
```

### Task 3: Check the contract in the route

**Files:**
- Modify: `loader/skills/method/route`
- Modify: `loader/checks/check.py` (add `check_contract`, call it from `main`)
- Modify: `loader/README.md` (routing example and the route's description)

**Interfaces:**
- Consumes: Task 2's `contract.toml` shape.
- Produces, in `route`:
  - `CONTRACT = "contract.toml"`
  - `contract(integration: Path) -> tuple[str, dict] | None`: the plugin name and skills table, `None` when the file does not exist; raises `Problem` worded to follow the file's path, with the same rules as Task 2's `validate_contract`.
  - `harness_home(plugin_root: Path) -> Path | None`: `plugin_root.parents[4]` when `plugin_root.parents[2].name == "cache"` and `plugin_root.parents[3].name == "plugins"`, else `None`.
  - `installed_copies(home: Path, plugin: str) -> list[Path]`: when `home / "plugins/installed_plugins.json"` exists (Claude Code), the `installPath` of each entry with `scope == "user"` under every key that starts with `f"{plugin}@"`; otherwise (Codex) `sorted(path for path in home.glob(f"plugins/cache/*/{plugin}/*") if path.is_dir())`. A registry that cannot be read or parsed raises `Problem`.
  - `unmet(copy: Path, skills: dict) -> list[str]`: for each skill in order, `f"skill {name} is missing ({answer})"` when `copy / "skills" / name / "SKILL.md"` is not a readable file, else `f'skill {name} lacks "{phrase}" ({answer})'` for each phrase absent from the file's text after collapsing every whitespace run to one space on both sides.
  - `contract_notices(name: str, integration: Path, plugin_root: Path) -> str | None`: the notices joined by a blank line, or `None`.
- `route()` gains a `plugin_root` parameter; `main()` passes `Path(__file__).resolve().parents[3]` and derives `methodologies` from it. The output order is header, Workspace section, Reading, workspace notice, contract notices.

Notice texts, each followed by a space and `REPORT`:

- contract unreadable or invalid: `f"WeForge Method could not load the {name} integration's contract: {path} {problem}."`
- registry unreadable: `f"WeForge Method could not check the {name} integration's contract: {registry} {problem}."`
- no copy: `f"WeForge Method found no {plugin} plugin installed in {home}, which the {name} integration's contract requires."`
- each failing copy: `f"WeForge Method found that {plugin} at {copy} does not meet the {name} integration's contract: {'; '.join(problems)}."`

No contract file, or `harness_home` returning `None`, prints nothing.

- [ ] **Step 1: Write the failing tests**

Add `check_contract()` to `loader/checks/check.py`. Fixture helpers:

```python
CONTRACT = ('format_version = 1\nplugin = "superpowers"\n\n'
            '[skills.finishing-a-development-branch]\nanswer = "Finishing"\n'
            'phrases = ["Push and create a Pull Request"]\n\n'
            '[skills.brainstorming]\nanswer = "Design research"\nphrases = []\n')
SKILLS = {"finishing-a-development-branch": "2. Push and create\n   a Pull Request\n",
          "brainstorming": "# Brainstorming\n"}


def superpowers(copy, skills=SKILLS):
    for name, text in skills.items():
        (copy / "skills" / name).mkdir(parents=True)
        (copy / "skills" / name / "SKILL.md").write_text(text)


def claude_registry(home, entries):
    path = home / "plugins/installed_plugins.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps({"version": 2, "plugins": entries}))
```

Lay out a Claude Code home `base/claude` with the route via `plugin(base / "claude/plugins/cache/weforge-method/weforge/abc", {"superpowers": FILES | {"contract.toml": CONTRACT.encode()}})`, and a Codex home `base/codex` the same way under `plugins/cache/weforge-method/weforge/local`. One selecting project. `expected` is the header plus `reading(...)` for that tree's integration directory. Cases, each asserting the exact output or that it equals `expected + "\n" + notice + "\n"`:

1. Claude, registry entry `"superpowers@superpowers-marketplace": [{"scope": "user", "installPath": str(copy)}]`, `superpowers(copy)` (the phrase is wrapped across two lines) → `expected`.
2. Same, plus a stale copy at `base/claude/plugins/cache/claude-plugins-official/superpowers/6.4.1` whose finishing skill lacks the phrase and is not in the registry → `expected`.
3. Claude copy whose finishing `SKILL.md` reads `"2. Open a merge request\n"` → notice `found that superpowers at {copy} does not meet the superpowers integration's contract: skill finishing-a-development-branch lacks "Push and create a Pull Request" (Finishing).`
4. Claude copy without `skills/brainstorming` → notice ending `skill brainstorming is missing (Design research).`
5. Registry entry whose `installPath` does not exist → notice naming that path with both skills missing, joined by `; `.
6. Registry with only a `"scope": "project"` superpowers entry → `found no superpowers plugin installed in {base / 'claude'}, which the superpowers integration's contract requires.`
7. Registry file holding `b"\xff"` → notice starting `could not check the superpowers integration's contract: {registry} `.
8. Codex, one copy at `base/codex/plugins/cache/superpowers-dev/superpowers/7.0.0` → `expected`.
9. Codex, plus a second copy at `base/codex/plugins/cache/openai-curated-remote/superpowers/6.4.2` lacking the phrase → one notice naming the 6.4.2 path only.
10. Codex, no copy → the "found no superpowers plugin installed in {base / 'codex'}" notice.
11. Contract files that fail validation, each → notice starting `could not load the superpowers integration's contract: {integration / 'contract.toml'} `: `b"\xff"`, unterminated TOML, `format_version = 2`, an extra top-level key, `skills` empty, a phrase holding `\n`.
12. The integration without `contract.toml` in the Claude tree, with an empty registry → `expected`.
13. The same contract in a plugin tree outside any `plugins/cache` (the existing `plugin(base / "plugin", ...)` layout) → `expected` with no notice.

Print `f"Validated the contract check in {count} situations"`. Call `check_contract()` from `main()` after `check_workspace()`. Add `import json`.

- [ ] **Step 2: Run them to verify they fail**

Run: `python3 loader/checks/check.py`
Expected: FAIL in `check_contract`, case 3, with output lacking the notice

- [ ] **Step 3: Implement the contract check in `route`**

Implement the interfaces above. Validation reuses `NAME` for plugin and skill names and the same single-line test the workspace configuration uses (`unicodedata.category(character) in {"Cc", "Zl", "Zp"}`). Read `SKILL.md` with the module's `read()`; a reason counts as missing. Update the module docstring to say the route also checks the selected integration's contract against the copy of the upstream plugin its harness has installed.

- [ ] **Step 4: Run them to verify they pass**

Run: `python3 loader/checks/check.py`
Expected: PASS, the existing route and workspace counts unchanged, plus `Validated the contract check in 18 situations` (13 cases with case 11 counting 6)

- [ ] **Step 5: Update `loader/README.md`**

Remove the `execution.md` line from the printed example. Add a paragraph after "The route always exits 0.": when the selected integration has a `contract.toml` and the route sits in a harness's plugin cache, the route checks that the upstream plugin's installed copy (Claude Code: user-scope entries in `installed_plugins.json`; Codex: each copy in its plugin cache) holds each listed skill and phrase, and prints a notice after the routing for each unmet entry, which the session reports to its caller before doing any work.

- [ ] **Step 6: Commit**

```bash
git add loader
git commit -m "Check the integration's contract in every session"
```

### Task 4: Replace the major-version pin in the installation check

**Files:**
- Modify: `checks/installation.py`
- Modify: `checks/check_installation.py`

**Interfaces:**
- Consumes: Task 3's notice wording (`integration's contract`), Task 2's `contract.toml`.

- [ ] **Step 1: Write the failing test changes**

In `checks/check_installation.py`:

- `CLAUDE_SUPERPOWERS = "Claude Code has Superpowers"`, `CODEX_SUPERPOWERS = "Codex has Superpowers"`.
- In `install()`: generate Superpowers copies that satisfy the checkout's contract, one at `base / "home/.claude/plugins/cache/superpowers-marketplace/superpowers/7.0.0"` and one at `base / "home/.codex/plugins/cache/superpowers-dev/superpowers/7.0.0"`, each with `skills/<name>/SKILL.md` holding its phrases, one per line, read from `checkout / "methodologies/superpowers/contract.toml"`. Write `base / "home/.claude/plugins/installed_plugins.json"` as `{"version": 2, "plugins": {"superpowers@superpowers-marketplace": [{"scope": "user", "installPath": <claude copy>}], "superpowers@claude-plugins-official": [{"scope": "project", "projectPath": "/elsewhere", "installPath": "/cache/superpowers/5.0.0"}]}}`. Replace the `openai-curated-remote/superpowers/6.4.2` manifest with nothing. In the stand-in replies, the user-scope Claude record becomes `superpowers@superpowers-marketplace` at `7.0.0`, and the Codex record becomes `superpowers@superpowers-dev`, `marketplaceName` `superpowers-dev`, version `7.0.0`. Change the settings' enabled plugin to `superpowers@superpowers-marketplace`.
- In `defects()`: replace "Superpowers at another major version in Claude Code" with "Superpowers in Claude Code missing a contract phrase", which rewrites the Claude copy's `finishing-a-development-branch/SKILL.md` to `"2. Open a merge request\n"` and expects `{CLAUDE_ROUTES: "does not meet the superpowers integration's contract"}`; replace the Codex one likewise on the Codex copy, expecting `{CODEX_ROUTES: "does not meet the superpowers integration's contract"}`.

- [ ] **Step 2: Run it to verify it fails**

Run: `python3 checks/check_installation.py`
Expected: FAIL: the output's labels still read `Claude Code has Superpowers 6`

- [ ] **Step 3: Change `checks/installation.py`**

Delete `SUPERPOWERS_MAJOR` and `major()`. `claude_has_superpowers` raises `Problem("superpowers is not installed at user scope")` when no user-scope `superpowers@` record exists, and checks nothing else. `codex_has_superpowers` raises `Problem("superpowers is not installed")` when no record is named `superpowers`, and reads no manifest. Labels: `"Claude Code has Superpowers"`, `"Codex has Superpowers"`. In `routes()`, after the existing header and routing test, raise `Problem(f"{route} reports: {line}")` for the first output line containing `"integration's contract"`. Update the module docstring: the check confirms Superpowers is installed in both harnesses and that each installed route finds the integration's contract met.

- [ ] **Step 4: Run it to verify it passes**

Run: `python3 checks/check_installation.py`
Expected: PASS, `Validated the installation check against a complete installation and 24 defects`

- [ ] **Step 5: Commit**

```bash
git add checks/installation.py checks/check_installation.py
git commit -m "Check the contract in place of a major version"
```

### Task 5: Delete the working-file and review-glue rules from the WeForge package

**Files:**
- Modify: `weforge/skills/reshape/SKILL.md`, `weforge/skills/reshape/references/editing.md`
- Modify: `weforge/skills/ship/SKILL.md`
- Modify: `weforge/skills/radicle/SKILL.md`
- Modify: `weforge/skills/documentation/SKILL.md`
- Modify: `checks/check.py`

- [ ] **Step 1: Edit reshape**

In `SKILL.md`, delete the three paragraphs beginning "A methodology's change-specific working files", "Work the files describe" and "Rewrite only once a published revision", and in the report section delete the sentence beginning "When reshape removed working files". Keep "A methodology's ignored working directories, such as `.superpowers/`, stay out of history." In `references/editing.md`, end the documentation paragraph at "Temporary working notes are deleted before merge."

- [ ] **Step 2: Edit ship**

In step 1 (Reshape): delete the paragraphs from "When the patch adds a methodology's working files" through "switches the branch of the worktree it runs in." including the `rad patch checkout` block; in the fingerprint paragraph delete the sentences from "Leave the working files the record names" to "covers what remains."; the command becomes `git diff -U0 --no-color --no-ext-diff "$BASE" "$HEAD" | grep -v -e '^@@' -e '^index ' | sha256sum`; delete "Without working files, the pathspec after `"$HEAD"` is left out."; in the last paragraph delete the sentences from "A reviewer or a resuming session reads the working files" through "never takes them back," keeping "A change of scope approved in review goes into the patch description." In step 2 (Review): end the conflict sentence at "as is work that arrives without an accepting review." In step 3 (Merge): delete from "Confirm that the patch introduces no working file" through "not the patch's either and stays.", including both code blocks. In the Report: delete "the issues reshape opened or reused for deferred work,".

- [ ] **Step 3: Edit radicle**

In "Patches that will not be merged", after the paragraph ending "the decision against the patch is the authority.", add a paragraph: the patch's local branch and its worktree are discarded with it; remove the worktree with `git worktree remove` and delete the branch with `git branch -D`, without asking. When it is unclear whether something was discarded, such as a worktree another session may still be using, leave it and report it.

- [ ] **Step 4: Edit documentation**

In the paragraph beginning "Other maintained material", the working-files sentence lists "notes, progress logs and evidence of past runs" and drops "such as the design and the execution plan written for it"; delete "and its design and plan are then deleted as they are".

- [ ] **Step 5: Edit `checks/check.py`**

Delete `SKIPPED`, its comment, the `skipped` test in `check_links`, the assertion forbidding links into it, and the `"../superpowers/specs/example.md"` self-test.

- [ ] **Step 6: Run the checks**

Run: `python3 checks/check.py`
Expected: PASS

- [ ] **Step 7: Commit**

```bash
git add weforge checks/check.py
git commit -m "Merge specs and plans like any other file"
```

### Task 6: State the decisions as they stand

**Files:**
- Modify: `methodologies/superpowers/README.md`, `README.md`
- Modify: `docs/adr/0004-upstream-methodologies-are-dependencies.md`, `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md`, `docs/adr/0011-discarded-work-is-deleted-not-archived.md`, `docs/adr/0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md`
- Modify: `docs/roadmap.md`

- [ ] **Step 1: Integration README**

Opening: the integration answers the questions Superpowers leaves open and supplies what a WeForge environment knows; Superpowers otherwise runs as published, with its own approvals, sessions, specs and plans. Replace "supports Superpowers major version 6" with a sentence naming `contract.toml` and the route's check. Install: "Superpowers in Claude Code, at user scope, and in Codex", no version. Instructions table: five rows matching Task 1's files and answers. Rewrite the paragraph under the table for the remaining answers. Workflow: brainstorming, writing-plans and execution run as Superpowers directs; finishing opens a patch; `weforge:ship` reshapes, reviews under its own rule, merges and delivers. Delete "Delegation"'s reference to which file asks; keep Delegation, Worktrees and Reference library. Add a "Contract" section: what `contract.toml` lists, where the route finds each harness's copy, and that a notice means the answer named in it needs checking against the new Superpowers before the work continues. Qualification scenarios: delete Architectural work, Review after reshape, Stage question and Checkpoint correction; trim Planned work to tier launches, finishing and ship; trim Bounded work to the native small-change flow; remove working-file and recorded-review clauses from the others; drop "Superpowers 6" from the fixture list; add "Unmet contract": a fixture Superpowers copy lacking a contract phrase makes a fresh session report the route's notice before doing any work. Observation dates stay with the scenarios they describe.

- [ ] **Step 2: Top-level README**

Stage 1 reads: "`/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) starts Superpowers' own sequence, which ends by opening a patch."

- [ ] **Step 3: ADRs**

- 0004: the Decision says each integration states, in a contract, the upstream instructions its answers depend on, and the route checks the contract against the installed copy; the artifact-location paragraph ends at "ignored by Git." The Consequence says an upstream release that drops a contracted instruction produces a notice in the next session.
- 0009: Context keeps the paragraphs on Superpowers' choice points, on wrappers giving a second set of instructions, on answers copied into projects drifting, and on hook caps; delete the paragraphs on stage sessions, boundaries and checkpoints. Decision: the integration is its files, routing, documentation, capability catalog and contract; the files name the caller as partner, finish by opening a patch that ship carries, map Superpowers' models to the catalog's tiers, and say nothing about approvals, sessions or execution method, which Superpowers decides. Consequences: Superpowers runs as its maintainers wrote it; a new version that changes a contracted instruction is reported by the route; model bindings change in the catalog.
- 0011: Decision drops the sentence about specs and plans; the paragraph naming where the rule lives names the `reshape`, `radicle` and `ship` skills. Consequences: "takes precedence over WeForge Method's skills".
- 0013: "the check verifies the supported major version instead" becomes "the route and the check verify the integration's contract instead"; the verification list says "the integration's contract met by each harness's Superpowers" in place of the major version.

- [ ] **Step 4: Roadmap**

Current capabilities: the integration's first bullet describes files read at the moment each applies, with Superpowers running as published; delete the sentence on ship's reshape removing working files; add a bullet for the contract the route checks in every session.

- [ ] **Step 5: Run the checks and the trace search**

Run: `python3 checks/check.py`
Expected: PASS

Run: `git grep -n -E '[Cc]heckpoint|supervising|supervises|Working files|reasoning holds|SUPERPOWERS_MAJOR|Superpowers 6|major version 6' -- . ':!docs/superpowers'`
Expected: no output

- [ ] **Step 6: Commit**

```bash
git add README.md methodologies/superpowers/README.md docs
git commit -m "Describe the integration as thin answers and a contract"
```

### Task 7: Verify against the live installation

**Files:** none changed.

- [ ] **Step 1: Run the contract against the installed Superpowers**

From a scratch copy, run the worktree's route as the installed plugins would: copy the worktree's tree over a scratch copy of each harness's installed weforge plugin directory (`~/.claude/plugins/cache/weforge-method/weforge/<version>` and `~/.codex/plugins/cache/weforge-method/weforge/local`), placed at the same depth inside a scratch `HOME` whose `.claude/plugins/installed_plugins.json` and `.codex/plugins/cache/superpowers-dev` mirror the real ones (symlinks to the real Superpowers copies). Run `python3 <copy>/loader/skills/method/route` from a project selecting `superpowers`.
Expected: header, Workspace section and Reading, and no contract notice, for both harness layouts.

- [ ] **Step 2: Show the notice firing**

Point the scratch Claude registry at a scratch copy of Superpowers 7.0.0 whose `finishing-a-development-branch/SKILL.md` has "Push and create a Pull Request" replaced. Run the route again.
Expected: the routing followed by `WeForge Method found that superpowers at <copy> does not meet the superpowers integration's contract: skill finishing-a-development-branch lacks "Push and create a Pull Request" (Finishing). Report this problem to your caller before doing any work.`

- [ ] **Step 3: Record the result in the patch description when finishing**

The installation check itself runs on Babbie after delivery, as `docs/delivery.md` describes.
