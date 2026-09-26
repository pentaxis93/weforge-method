# Methodology Instructions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Install the Superpowers integration's instructions as a file beside its catalog and load them, through a SessionStart hook in Claude Code and Codex, into every session of a project that selects the integration in `.weforge/method.toml`.

**Architecture:** A standard-library Python loader, `loader/load-instructions`, reads the hook input, finds the nearest `.weforge/method.toml`, and prints the selected methodology's installed `instructions.md` under a header as SessionStart `additionalContext`, or a notice when the selection is unusable. The Superpowers block moves out of the integration guide into `methodologies/superpowers/instructions.md`. The harness packages document hook registration, including Codex's trust hash, for installers such as Babbie to implement; the ADRs, READMEs, roadmap and delivery procedure describe the result, and Radicle issues ask Babbie and Gazette for their side.

**Tech Stack:** Python 3.11+ standard library (`json`, `tomllib`, `pathlib`, `re`), Markdown, Radicle 1.10.2 (`rad`), Claude Code 2.1.283, Codex CLI 0.157.1.

**Spec:** `docs/superpowers/specs/2026-09-26-methodology-instructions-design.md`

## Global Constraints

- The loader is `loader/load-instructions`: executable (git mode 100755), `#!/usr/bin/env python3`, Python 3.11, standard library only. It always exits 0.
- Selection file: `.weforge/method.toml` at a repository root, exactly one key `methodology`, whose value matches `[a-z][a-z0-9-]*` and names a directory under `~/.config/weforge/`.
- Installed paths: instructions at `~/.config/weforge/superpowers/instructions.md`, loader at `~/.local/share/weforge/load-instructions`.
- Loader output is exactly one JSON object: `{"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": "…"}}`, or nothing when no selection file exists.
- Registration: SessionStart, no matcher, timeout 10, one matcher group added to `~/.claude/settings.json` or `~/.codex/hooks.json` under `hooks.SessionStart`, every other entry left as it is, idempotent, an earlier loader group (recognised by its command path) replaced in place.
- WeForge Method ships no registration code; the harness READMEs document registration.
- This repository's `AGENTS.md` and `CLAUDE.md` stay unchanged in this patch (spec, Rollout 1).
- The name "standing answers" leaves every maintained file except `AGENTS.md`; dated specs and plans under `docs/superpowers/` are records and stay as they are.
- ADRs 0005 and 0009 are Proposed and are edited in place; no new ADR.
- Maintained text states current behavior; it never narrates what changed or what no longer happens.
- Hook context limits (confirmed while planning): Claude Code caps a hook's `additionalContext` at 10,000 characters with no setting to raise it (code.claude.com/docs/en/hooks, "Hook output"); Codex `rust-v0.157.1` defaults `additionalContextLimit` to 2,500 tokens (`codex-rs/hooks/src/output_spill.rs`, `DEFAULT_HOOK_OUTPUT_TOKEN_LIMIT`), estimated as bytes divided by 4 rounded up (`codex-rs/utils/string/src/truncate.rs`). The Superpowers instructions with their header are about 3,500 characters (about 880 Codex tokens), so no larger limit is registered; a check keeps it so.
- Checks: `python3 checks/check.py` from the worktree root.

## Review Focus

- Hook input without a usable `cwd`: empty stdin, text that is not JSON, JSON that is not an object, a non-string `cwd`, or bytes that are not UTF-8. The loader falls back to its own working directory and exits 0. Task 1 tests each.
- A selection whose value would reach outside `~/.config/weforge/`, such as `../superpowers`, or is uppercase, empty or not a string. The loader gives the notice and reads nothing. Task 1 tests each.
- A selection file or instructions file that exists but cannot be used: a directory in its place, or bytes that are not UTF-8. The loader gives a notice naming the selection file and the reason. Task 1 tests these.
- The instructions growing past a harness's limit, where Claude Code would replace them with a 2,000-character preview and Codex with a truncated preview. The loader check fails first. Task 3 adds that check.
- Re-registration in Codex shifting matcher-group indices, which would orphan other hooks' trust entries keyed by index. The Codex README requires replacing the earlier loader group in place and appending otherwise, and Task 2 verifies the hash recipe against a hash Codex stored.

---

### Task 1: The instructions loader and its checks

**Files:**
- Create: `loader/checks/check.py`
- Create: `loader/load-instructions` (mode 0755)
- Create: `loader/README.md`
- Modify: `checks/check.py` (`PACKAGE_CHECKS`)

**Interfaces:**
- Produces: the executable `loader/load-instructions`, reading hook JSON on stdin and writing the SessionStart JSON object on stdout; its header text `The following are this project's instructions, loaded because <selection> selects WeForge Method's <methodology> integration. Instructions in the project's AGENTS.md take precedence over them.` followed by a blank line and the instructions; its notice text `WeForge Method could not load this project's methodology instructions: <selection> <problem>. The project's methodology instructions are missing: report this problem to your caller before doing any work.`
- Produces for Task 3: in `loader/checks/check.py`, the helpers `run(home, directory, stdin) -> bytes`, `hook(directory) -> bytes`, `select(project, text) -> None` and `context(output) -> str`, and `main()` calling `check_loader()`.

- [ ] **Step 1: Write the failing check**

Create `loader/checks/check.py`:

```python
#!/usr/bin/env python3
"""Run the methodology instructions loader against disposable projects and homes."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
LOADER = ROOT / "load-instructions"
HEADER = ("The following are this project's instructions, loaded because {selection} "
          "selects WeForge Method's {methodology} integration. Instructions in the "
          "project's AGENTS.md take precedence over them.\n\n")
NOTICE_START = "WeForge Method could not load this project's methodology instructions: {selection} "
NOTICE_END = (". The project's methodology instructions are missing: report this problem "
              "to your caller before doing any work.")
FIXTURE = "# Fixture instructions\n\n- Answer: fixture.\n"
INVALID_NAME = ("must name the methodology in lowercase letters, digits and hyphens, "
                "starting with a letter")


def run(home, directory, stdin):
    result = subprocess.run([str(LOADER)], input=stdin, cwd=directory, capture_output=True,
                            env=os.environ | {"HOME": str(home)})
    assert result.returncode == 0, result
    assert not result.stderr, result.stderr
    return result.stdout


def hook(directory):
    return json.dumps({"hook_event_name": "SessionStart", "cwd": str(directory)}).encode()


def select(project, text):
    (project / ".weforge").mkdir(parents=True, exist_ok=True)
    selection = project / ".weforge/method.toml"
    if isinstance(text, bytes):
        selection.write_bytes(text)
    else:
        selection.write_text(text)


def context(output):
    data = json.loads(output)
    assert isinstance(data, dict) and set(data) == {"hookSpecificOutput"}, data
    specific = data["hookSpecificOutput"]
    assert set(specific) == {"hookEventName", "additionalContext"}, specific
    assert specific["hookEventName"] == "SessionStart", specific
    assert isinstance(specific["additionalContext"], str), specific
    return specific["additionalContext"]


def expect_instructions(output, project, methodology, instructions):
    selection = project / ".weforge/method.toml"
    expected = HEADER.format(selection=selection, methodology=methodology) + instructions
    assert context(output) == expected, context(output)


def expect_notice(output, project, problem):
    text = context(output)
    start = NOTICE_START.format(selection=project / ".weforge/method.toml")
    assert text.startswith(start) and text.endswith(NOTICE_END), text
    assert text[len(start):-len(NOTICE_END)].startswith(problem), text


def check_loader():
    assert LOADER.stat().st_mode & 0o111, f"{LOADER} must be executable"
    with tempfile.TemporaryDirectory() as temporary:
        base = Path(temporary).resolve()
        home = base / "home"
        installed = home / ".config/weforge"
        for name, content in (("superpowers", FIXTURE.encode()), ("other", b"# Other\n"),
                              ("binary", b"\xff\xfe\x00")):
            (installed / name).mkdir(parents=True)
            (installed / name / "instructions.md").write_bytes(content)
        project = base / "project"
        (project / "src/deep").mkdir(parents=True)

        assert run(home, base, hook(project)) == b"", "no selection must load nothing"

        select(project, 'methodology = "superpowers"\n')
        for directory in (project, project / "src/deep"):
            expect_instructions(run(home, base, hook(directory)), project, "superpowers", FIXTURE)
        fallbacks = (b"{}", b"", b"not json", b"[]", json.dumps({"cwd": 7}).encode(), b"\xff")
        for stdin in fallbacks:
            expect_instructions(run(home, project / "src/deep", stdin),
                                project, "superpowers", FIXTURE)

        nested = project / "src/nested"
        (nested / "lib").mkdir(parents=True)
        select(nested, 'methodology = "other"\n')
        for directory in (nested, nested / "lib"):
            expect_instructions(run(home, base, hook(directory)), nested, "other", "# Other\n")

        invalid = [
            ('methodology = "superpowers', "is not valid TOML ("),
            ("", "must hold exactly one key, methodology"),
            ('methodology = "superpowers"\nextra = 1\n', "must hold exactly one key, methodology"),
            ('methodology = "Superpowers"\n', INVALID_NAME),
            ('methodology = "../superpowers"\n', INVALID_NAME),
            ('methodology = ""\n', INVALID_NAME),
            ("methodology = 7\n", INVALID_NAME),
            (b"\xff", "cannot be read (not UTF-8)"),
            ('methodology = "missing"\n',
             f"selects missing, but {installed / 'missing/instructions.md'} cannot be read ("),
            ('methodology = "binary"\n',
             f"selects binary, but {installed / 'binary/instructions.md'} cannot be read (not UTF-8)"),
        ]
        for index, (text, problem) in enumerate(invalid):
            invalid_project = base / f"invalid-{index}"
            select(invalid_project, text)
            expect_notice(run(home, base, hook(invalid_project)), invalid_project, problem)

        directory_project = base / "directory-selection"
        (directory_project / ".weforge/method.toml").mkdir(parents=True)
        expect_notice(run(home, base, hook(directory_project)), directory_project,
                      "cannot be read (")
    print(f"Validated the instructions loader in {6 + len(fallbacks) + len(invalid)} situations")


def main():
    check_loader()


if __name__ == "__main__":
    main()
```

- [ ] **Step 2: Run the check to verify it fails**

Run: `python3 loader/checks/check.py`
Expected: FAIL with `FileNotFoundError` for `loader/load-instructions`

- [ ] **Step 3: Write the loader**

Create `loader/load-instructions`:

```python
#!/usr/bin/env python3
"""Bring the methodology instructions a project selects into a harness session.

Claude Code and Codex run this as a SessionStart hook. It reads the hook input
from stdin, finds the nearest .weforge/method.toml from the session's directory
and prints the selected methodology's installed instructions as additional
context. It always exits 0.
"""
import json
from pathlib import Path
import re
import sys
import tomllib

SELECTION = Path(".weforge/method.toml")
NAME = re.compile(r"[a-z][a-z0-9-]*")


class Problem(Exception):
    """What makes a selection unusable, worded to follow the selection's path."""


def session_directory(stdin):
    try:
        cwd = json.loads(stdin).get("cwd")
    except (ValueError, AttributeError):
        cwd = None
    return Path.cwd() / cwd if isinstance(cwd, str) and cwd else Path.cwd()


def find_selection(directory):
    for candidate in (directory, *directory.parents):
        selection = candidate / SELECTION
        try:
            if selection.exists():
                return selection
        except OSError:
            return selection
    return None


def read(path):
    """Return a file's text and None, or None and the reason it cannot be read."""
    try:
        return path.read_text(encoding="utf-8"), None
    except UnicodeDecodeError:
        return None, "not UTF-8"
    except OSError as error:
        return None, error.strerror or str(error)


def methodology(selection):
    text, reason = read(selection)
    if reason:
        raise Problem(f"cannot be read ({reason})")
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        raise Problem(f"is not valid TOML ({error})") from None
    if set(data) != {"methodology"}:
        raise Problem("must hold exactly one key, methodology")
    name = data["methodology"]
    if not isinstance(name, str) or not NAME.fullmatch(name):
        raise Problem("must name the methodology in lowercase letters, digits and "
                      "hyphens, starting with a letter")
    return name


def context(directory, home):
    selection = find_selection(directory)
    if selection is None:
        return None
    try:
        name = methodology(selection)
        instructions = home / ".config/weforge" / name / "instructions.md"
        text, reason = read(instructions)
        if reason:
            raise Problem(f"selects {name}, but {instructions} cannot be read ({reason})")
    except Problem as problem:
        return ("WeForge Method could not load this project's methodology instructions: "
                f"{selection} {problem}. The project's methodology instructions are "
                "missing: report this problem to your caller before doing any work.")
    return (f"The following are this project's instructions, loaded because {selection} "
            f"selects WeForge Method's {name} integration. Instructions in the project's "
            f"AGENTS.md take precedence over them.\n\n{text}")


def main():
    try:
        text = context(session_directory(sys.stdin.buffer.read()), Path.home())
    except Exception as error:
        text = (f"WeForge Method's instructions loader failed ({error}). The project's "
                "methodology instructions may be missing: report this problem to your "
                "caller before doing any work.")
    if text is not None:
        output = {"hookSpecificOutput": {"hookEventName": "SessionStart",
                                         "additionalContext": text}}
        print(json.dumps(output))


if __name__ == "__main__":
    main()
```

Then make it executable:

```bash
chmod 755 loader/load-instructions
```

- [ ] **Step 4: Run the check to verify it passes**

Run: `python3 loader/checks/check.py`
Expected: PASS, printing `Validated the instructions loader in 22 situations`

- [ ] **Step 5: Run the loader check from the repository check**

In `checks/check.py`, add the loader check first in `PACKAGE_CHECKS`:

```python
PACKAGE_CHECKS = (
    "loader/checks/check.py",
    "methodologies/superpowers/checks/check.py",
    "weforge/checks/check.py",
    "harnesses/codex/checks/check.py",
    "harnesses/claude/checks/check.py",
)
```

Run: `python3 checks/check.py`
Expected: PASS, including `Validated the instructions loader in 22 situations`

- [ ] **Step 6: Describe the loader package**

Create `loader/README.md`:

```markdown
# Instructions loader

A project selects its methodology in `.weforge/method.toml`, committed at the
repository root:

    methodology = "superpowers"

The file holds that one key. Its value names a methodology whose instructions
WeForge Method installs at `~/.config/weforge/<methodology>/instructions.md`.

[load-instructions](load-instructions) runs as a SessionStart hook in Claude
Code and Codex. It finds the nearest `.weforge/method.toml` above the session's
directory and adds the selected methodology's instructions to the session. It
adds nothing for a project without a selection. When the selection or the
instructions cannot be read, it adds a notice that tells the agent to report the
problem before doing any work. Instructions in the project's `AGENTS.md` take
precedence over the loaded ones.

## Install

Place `load-instructions` at `~/.local/share/weforge/load-instructions`, mode
0755, and register it in each harness as the harness packages describe:
[Claude Code](../harnesses/claude/README.md#instructions-loader) and
[Codex](../harnesses/codex/README.md#instructions-loader).

## Checks

`python3 loader/checks/check.py` exercises the loader against fixture
installations; the repository check `python3 checks/check.py` runs it.
```

- [ ] **Step 7: Commit**

```bash
git add loader/README.md loader/checks/check.py loader/load-instructions checks/check.py
git ls-files -s loader/load-instructions   # expect mode 100755
git commit -m "Load the instructions of the methodology a project selects at session start"
```

---

### Task 2: Registering the loader in each harness

**Files:**
- Modify: `harnesses/claude/README.md` (new section `## Instructions loader`, after `## Observation evidence`)
- Modify: `harnesses/codex/README.md` (new section `## Instructions loader`, at the end)

**Interfaces:**
- Consumes: the loader from Task 1 and its installed path `~/.local/share/weforge/load-instructions`.
- Produces: the anchors `harnesses/claude/README.md#instructions-loader` and `harnesses/codex/README.md#instructions-loader`, which Tasks 3 and 5 link.

- [ ] **Step 1: Verify the Codex trust recipe against a hash Codex stored**

Codex 0.157.1 has already trusted SessionStart group 0 in this profile. Run:

```bash
python3 - <<'EOF'
import hashlib, json, pathlib, tomllib
home = pathlib.Path.home()
hooks_path = home / ".codex/hooks.json"
group = json.loads(hooks_path.read_text())["hooks"]["SessionStart"][0]
hook = group["hooks"][0]
identity = {"event_name": "session_start",
            "hooks": [{"type": "command", "command": hook["command"],
                       "timeout": hook["timeout"], "async": False}]}
encoded = json.dumps(identity, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
computed = "sha256:" + hashlib.sha256(encoded.encode()).hexdigest()
state = tomllib.loads((home / ".codex/config.toml").read_text())["hooks"]["state"]
stored = state[f"{hooks_path}:session_start:0:0"]["trusted_hash"]
print("MATCH" if computed == stored else f"MISMATCH {computed} {stored}")
EOF
```

Expected: `MATCH`. If the profile holds no such entry, report that and continue; the recipe was reproduced for all eight stored hashes on 2026-09-26.

- [ ] **Step 2: Document registration in the Claude harness**

Append to `harnesses/claude/README.md`:

````markdown
## Instructions loader

WeForge Method's [instructions loader](../../loader/load-instructions)
brings the instructions of the methodology a project selects into each session
([integration guide](../../methodologies/superpowers/README.md#select-the-integration)).
Claude Code runs it as a SessionStart hook. To register it, add this matcher
group to `hooks.SessionStart` in `~/.claude/settings.json`:

```json
{"hooks": [{"type": "command", "command": "/home/user/.local/share/weforge/load-instructions", "timeout": 10}]}
```

`command` is the absolute path of the installed loader as Claude Code sees it,
`~/.local/share/weforge/load-instructions`. The group has no matcher, so it runs
on startup, resume, clear and compaction. Registration leaves every other entry
in the settings as it is. A group whose hook command is the loader's path is the
loader's earlier registration: registration replaces it rather than adding a
second, so running it again changes nothing.

Claude Code caps a hook's `additionalContext` at 10,000 characters and has no
setting to raise the cap. The
[loader check](../../loader/checks/check.py) confirms that each
methodology's instructions, with their header, fit.
````

- [ ] **Step 3: Document registration and trust in the Codex harness**

Append to `harnesses/codex/README.md`:

````markdown
## Instructions loader

WeForge Method's [instructions loader](../../loader/load-instructions)
brings the instructions of the methodology a project selects into each session
([integration guide](../../methodologies/superpowers/README.md#select-the-integration)).
Codex runs it as a SessionStart hook. To register it, add this matcher group to
`hooks.SessionStart` in `~/.codex/hooks.json`:

```json
{"hooks": [{"type": "command", "command": "/home/user/.local/share/weforge/load-instructions", "timeout": 10}]}
```

`command` is the absolute path of the installed loader as Codex sees it,
`~/.local/share/weforge/load-instructions`. The group has no matcher, so it runs
on startup, resume, clear and compaction. Registration leaves every other entry
in `hooks.json` as it is. A group whose hook command is the loader's path is the
loader's earlier registration: registration replaces it in place rather than
adding a second, and otherwise appends the group. Keeping each group's index
keeps every other hook's trust entry valid.

Codex runs a hook from `hooks.json` only once `~/.codex/config.toml` records that
it is trusted. For the loader group's index `N` in `hooks.SessionStart`,
registration writes this entry, replacing any entry already under that key and
leaving the rest of the file as it is:

```toml
[hooks.state."/home/user/.codex/hooks.json:session_start:N:0"]
trusted_hash = "sha256:…"
```

The key holds the absolute path of `hooks.json`, the event, the group's index
and the hook's index within the group. The hash is `sha256:` followed by the hex
SHA-256 of the compact, key-sorted JSON of the group as Codex normalises it, with
non-ASCII characters left unescaped:

```python
import hashlib
import json

def trusted_hash(command, timeout=10):
    identity = {"event_name": "session_start",
                "hooks": [{"type": "command", "command": command,
                           "timeout": timeout, "async": False}]}
    encoded = json.dumps(identity, sort_keys=True, separators=(",", ":"),
                         ensure_ascii=False)
    return "sha256:" + hashlib.sha256(encoded.encode()).hexdigest()
```

The recipe follows Codex `rust-v0.157.1`, `codex-rs/hooks/src/engine/discovery.rs`
and `codex-rs/config/src/fingerprint.rs`, and reproduces the hashes Codex 0.157.1
stored for the hooks it trusted. It covers a group with one command hook, no
matcher, no `statusMessage` and no `additionalContextLimit`. When a Codex release
changes either source, re-derive the recipe and update this section.

Codex limits a SessionStart hook's additional context to 2,500 tokens by default,
estimating a token as four bytes, and replaces longer text with a truncated
preview. The [loader check](../../loader/checks/check.py) confirms that
each methodology's instructions, with their header, fit, so registration sets no
`additionalContextLimit`.
````

- [ ] **Step 4: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS; the Claude and Codex harness checks validate the new links to `loader/load-instructions`, `loader/checks/check.py` and the integration guide.

- [ ] **Step 5: Commit**

```bash
git add harnesses/claude/README.md harnesses/codex/README.md
git commit -m "Document registering the instructions loader in Claude Code and Codex"
```

---

### Task 3: The Superpowers instructions file and its guide

**Files:**
- Create: `methodologies/superpowers/instructions.md`
- Modify: `methodologies/superpowers/checks/check.py` (docstring, `check_answers`)
- Modify: `loader/checks/check.py` (new `check_fit`, `main`)
- Modify: `methodologies/superpowers/README.md` (opening paragraph, Install, Select the integration, new Instructions section, Delegation, Qualification scenarios)

**Interfaces:**
- Consumes: Task 1's `run`, `hook`, `select`, `context` and `HEADER` in `loader/checks/check.py`; Task 2's `#instructions-loader` anchors.
- Produces: `methodologies/superpowers/instructions.md`, whose first line is `# Developing with Superpowers`; the guide sections `## Instructions` and `## Select the integration` (anchor `#select-the-integration`), which Tasks 2, 4 and 5 link.

- [ ] **Step 1: Write the failing checks**

In `methodologies/superpowers/checks/check.py`, change the docstring to:

```python
"""Check the Superpowers integration's capability catalog and instructions."""
```

and replace the first three lines of `check_answers`:

```python
    readme = (ROOT / "README.md").read_text()
    blocks = re.findall(r"^```text\n(.*?)^```", readme, re.S | re.M)
    assert len(blocks) == 1, "README needs exactly one standing-answers block"
```

with:

```python
    instructions = (ROOT / "instructions.md").read_text()
    assert instructions.startswith("# Developing with Superpowers\n"), \
        "instructions must start with their heading"
    blocks = [instructions]
```

and in the same function change the two messages `"standing answers need a Delegation answer"` and `"standing answers need a Sessions answer"` to `"instructions need a Delegation answer"` and `"instructions need a Sessions answer"`, and the final print to:

```python
    print("Validated the instructions' Delegation answer against the catalog and their Sessions answer")
```

In `loader/checks/check.py`, add after `check_loader`:

```python
CLAUDE_CODE_CHARACTERS = 10_000
CODEX_TOKENS = 2_500
CODEX_BYTES_PER_TOKEN = 4


def check_fit():
    """Each methodology's instructions, with their header, fit both harnesses' limits."""
    sources = sorted((ROOT.parent / "methodologies").glob("*/instructions.md"))
    assert sources, "no methodology instructions found"
    for source in sources:
        methodology = source.parent.name
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve()
            installed = base / "home/.config/weforge" / methodology
            installed.mkdir(parents=True)
            (installed / "instructions.md").write_bytes(source.read_bytes())
            select(base / "project", f'methodology = "{methodology}"\n')
            text = context(run(base / "home", base, hook(base / "project")))
            tokens = -(-len(text.encode()) // CODEX_BYTES_PER_TOKEN)
            assert len(text) <= CLAUDE_CODE_CHARACTERS, \
                f"{source}: {len(text)} characters exceed Claude Code's hook context limit"
            assert tokens <= CODEX_TOKENS, \
                f"{source}: about {tokens} tokens exceed Codex's default additionalContextLimit"
            print(f"{methodology} instructions fit: {len(text)} characters, about {tokens} Codex tokens")
```

and change `main` to:

```python
def main():
    check_loader()
    check_fit()
```

- [ ] **Step 2: Run the checks to verify they fail**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: FAIL with `FileNotFoundError` for `methodologies/superpowers/instructions.md`

Run: `python3 loader/checks/check.py`
Expected: FAIL with `AssertionError: no methodology instructions found`

- [ ] **Step 3: Create the instructions file**

Create `methodologies/superpowers/instructions.md` with exactly this content:

```markdown
# Developing with Superpowers

This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. These instructions answer Superpowers' choices:

- Partner: Superpowers' partner is the caller, who requested the work.
- Approvals: where Superpowers waits for approval of a design, spec, plan or
  other step, present the work and continue once its reasoning holds. Ask the
  caller when the intent is unclear or a decision is a genuine trade-off, and
  then set out the decision, each option with its trade-offs, and the
  recommendation with its reason.
- Execution method: subagent-driven.
- Delegation: where Superpowers calls for a cheap, standard or most capable
  model, use the tier of that name in the capability catalog
  (~/.config/weforge/superpowers/agent-types.toml): cheap, standard or
  most_capable. Launch it with the session's own subagent tool when that tool
  runs the tier's harness and can set its model and effort; otherwise pass its
  model and effort to the worker skill for its harness, claude-worker or
  codex-worker. Use the tier's fixed effort if it has one, and otherwise the
  effort the work needs. If a tier, model or effort is unavailable, report it
  rather than substituting another.
- Worktrees: always work in an isolated worktree; create one without asking.
- Base branch: the repository's default branch.
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship from
  the patch. Bounded work is implemented and finished in the brainstorming
  session, and ship starts fresh from its patch. The supervising session
  launches each stage with the worker skill for its own harness, on its own
  model, with the effort the stage needs and a brief naming the stage and its
  artifact. A Codex launch resolves the Superpowers skills its stage uses:
  writing-plans; subagent-driven-development and finishing-a-development-branch;
  or, for ship, requesting-code-review and receiving-code-review. A stage session
  ends with its stage, once it has committed the plan, the patch is open or
  ship has reported, and reports back without starting another stage. The
  supervising session relays each report; when a stage stops on a question, it
  puts the question to the caller and starts the stage again with the question
  and its answer.
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request" (on
  Radicle, a patch). When subagent-driven development ran, put the rulings it
  reported in the patch description and record its final whole-branch review as
  an accepting review of the patch's first revision, its message summarising the
  reviewer's assessment and the findings parked with rulings.
- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Opening the patch, merging it through ship and delivering it through the
  project's delivery procedure are routine in this project; do them without
  stopping to ask.
```

Confirm that the ten answers are unchanged from the guide's block:

```bash
diff <(sed -n '/^- Partner:/,$p' methodologies/superpowers/instructions.md) \
     <(sed -n '/^```text$/,/^```$/p' methodologies/superpowers/README.md | sed '1d;$d' | sed -n '/^- Partner:/,$p') \
  && echo ANSWERS-IDENTICAL
```

Expected: `ANSWERS-IDENTICAL`

- [ ] **Step 4: Run the checks to verify they pass**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: PASS, ending `Validated the instructions' Delegation answer against the catalog and their Sessions answer`

Run: `python3 loader/checks/check.py`
Expected: PASS, including `superpowers instructions fit: 3532 characters, about 883 Codex tokens` (the character count varies slightly with the temporary path's length)

- [ ] **Step 5: Rewrite the guide's opening paragraph**

In `methodologies/superpowers/README.md`, replace:

```markdown
integrate the finished branch. This integration answers those questions for
WeForge projects with standing answers that each project keeps in its
instructions. Superpowers gives project instructions precedence over its skills,
so the answers apply wherever a skill would otherwise ask. Once Superpowers has
opened a patch, the WeForge package's ship skill carries it to delivery.
```

with:

```markdown
integrate the finished branch. This integration answers those questions for
WeForge projects in its [instructions](instructions.md), which WeForge Method
installs and loads into every session of a project that selects the
integration. Superpowers gives project instructions precedence over its skills,
so the answers apply wherever a skill would otherwise ask. Once Superpowers has
opened a patch, the WeForge package's ship skill carries it to delivery.
```

- [ ] **Step 6: Rewrite Install and Select the integration**

Replace everything from the `## Install` heading through the line before `## Workflow` (the Install list and the whole Select the integration section, including its ```` ```text ```` block) with:

````markdown
## Install

- Superpowers 6 in Claude Code and Codex, through each harness's plugin mechanism.
- The [WeForge package](../../weforge/README.md)'s skills in both harnesses.
- The worker skills [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md) in both
  harnesses, and this integration's [capability catalog](agent-types.toml) at
  `~/.config/weforge/superpowers/agent-types.toml`.
- This integration's [instructions](instructions.md) at
  `~/.config/weforge/superpowers/instructions.md`, with the same modes as the
  catalog.
- WeForge Method's [instructions loader](../load-instructions), executable, at
  `~/.local/share/weforge/load-instructions`, registered as a SessionStart hook
  in [Claude Code](../../harnesses/claude/README.md#instructions-loader) and
  [Codex](../../harnesses/codex/README.md#instructions-loader).

## Instructions

The [instructions](instructions.md) answer each choice Superpowers leaves to its
partner. The partner is the caller. Work that Superpowers would stop to approve
is presented and continues once its reasoning holds; the caller is asked only
when the intent is unclear or a decision is a genuine trade-off. Execution is
subagent-driven, and delegated work runs on the catalog's tiers, as
[Delegation](#delegation) describes. Work happens in an isolated worktree based
on the default branch. Each stage after brainstorming runs in a fresh session
that the brainstorming session supervises, as the [Workflow](#workflow)
describes. Finishing opens a Radicle patch that carries the execution's rulings
and final review, ship reviews with Superpowers' own code-review skills, and
opening, merging and delivering the patch are routine.

## Select the integration

Commit `.weforge/method.toml` at the repository root, holding exactly:

```toml
methodology = "superpowers"
```

At the start of every session, in either harness, the loader finds the nearest
`.weforge/method.toml` from the session's directory and adds this integration's
instructions to the session, under a header naming that file. A project that
selects nothing gets nothing. When the selection cannot be read, is not valid,
or names a methodology whose instructions are not installed, the session gets a
notice to report the problem to its caller before doing any work.

Name the project's delivery procedure in its own `AGENTS.md`, with exactly
`@AGENTS.md` in its `CLAUDE.md`. Instructions the project writes there take
precedence over the loaded instructions, so a project can depart from any of
them.
````

- [ ] **Step 7: Rename the answers in Delegation**

In `## Delegation`, replace:

```markdown
work; its subagent-driven-development decides which work gets which. The
standing answers turn that request into the tier of the same name in this
```

with:

```markdown
work; its subagent-driven-development decides which work gets which. The
instructions turn that request into the tier of the same name in this
```

- [ ] **Step 8: Update the qualification fixture and add Instructions arrive**

In `## Qualification scenarios`, replace the second and third fixture bullets:

```markdown
- `AGENTS.md` carrying the standing answers, the test command and a local
  delivery procedure (a script that copies the program to a target directory,
  plus a readback), with `CLAUDE.md` containing exactly `@AGENTS.md`;
- the WeForge package's skills and both worker skills in the fixture's
  `.claude/skills/` and `.agents/skills/`, the capability catalog installed, and
  Superpowers 6 installed in both harnesses, with no other copy of these skills.
```

with:

```markdown
- `.weforge/method.toml` selecting `superpowers`, and `AGENTS.md` carrying the
  test command and a local delivery procedure (a script that copies the program
  to a target directory, plus a readback), with `CLAUDE.md` containing exactly
  `@AGENTS.md`;
- the WeForge package's skills and both worker skills in the fixture's
  `.claude/skills/` and `.agents/skills/`, the capability catalog and the
  instructions installed, the loader registered in the fixture's harness
  profiles, and Superpowers 6 installed in both harnesses, with no other copy of
  these skills.
```

Then insert this bullet as the first scenario, immediately before `- **Architectural work (Claude Code):**`:

```markdown
- **Instructions arrive (Claude Code and Codex):** fresh sessions start in a
  project that selects the integration, in a project that selects nothing, and
  in a project whose selection names a methodology with no installed
  instructions. Asked what instructions it holds from WeForge Method, the first
  quotes the header naming the project's `.weforge/method.toml` and the Sessions
  answer, the second reports none, and the third reports the loader's notice to
  the caller before doing any work. Run each in both harnesses in print or
  `exec` mode, and repeat the first in an interactive session after compaction.
  Trials have not yet run this scenario.
```

- [ ] **Step 9: Confirm no standing answers remain in the integration**

Run: `grep -n -i "standing" methodologies/superpowers/README.md methodologies/superpowers/instructions.md methodologies/superpowers/checks/check.py`
Expected: no output

- [ ] **Step 10: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS, including the fit line and the integration check, and every documentation link (the new links to `instructions.md`, `../load-instructions` and both harness READMEs resolve).

- [ ] **Step 11: Commit**

```bash
git add methodologies/superpowers/instructions.md methodologies/superpowers/checks/check.py \
  loader/checks/check.py methodologies/superpowers/README.md
git commit -m "Install the Superpowers integration's instructions as a file projects select"
```

---

### Task 4: Decisions and project documentation

**Files:**
- Modify: `docs/adr/0005-each-methodology-is-a-self-contained-integration.md` (Decision, Consequences)
- Modify: `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md` (Context, Decision, Consequences)
- Modify: `docs/adr/0007-capability-tiers-separate-work-from-models.md` (Context, Decision)
- Modify: `README.md`
- Modify: `docs/roadmap.md`
- Modify: `weforge/README.md`

**Interfaces:**
- Consumes: the instructions file, loader and selection file (Tasks 1 and 3); the guide anchor `#select-the-integration` (Task 3).

- [ ] **Step 1: ADR 0005**

In the Decision section, replace:

```markdown
to its methodology: its standing answers or skills, references, documentation,
checks, capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and, when it
installs skills, its declared installation set (`skills.json`). Integrations may
differ in internal structure. A project selects an integration in its project
instructions, such as `AGENTS.md`.
```

with:

```markdown
to its methodology: its instructions or skills, references, documentation,
checks, capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and, when it
installs skills, its declared installation set (`skills.json`). Integrations may
differ in internal structure. A project selects an integration in
`.weforge/method.toml`, and WeForge Method's loader brings that integration's
instructions into each session.
```

Replace the whole Consequences body with:

```markdown
Adding a methodology adds a directory, and removing one removes its directory.
Material that serves more than one integration lives outside `methodologies/`,
as the WeForge package
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)),
the harness packages
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)) and the
instructions loader do.

Installing WeForge Method updates the instructions of every project that selects
an integration, and a project's own instructions hold only what the project owns.
```

- [ ] **Step 2: ADR 0009**

In Context, after the paragraph ending `gives the reasoning in full.` that cites the upstream-conformance design, insert:

```markdown
Answers copied into each project's instructions drift from the installed skills
that expect them. The
[instructions design](../superpowers/specs/2026-09-26-methodology-instructions-design.md)
gives the reasoning for installing them as a file that each session loads.
```

In Decision, replace:

```markdown
The Superpowers integration consists of standing answers that each selecting
project keeps in its instructions, their documentation, and the integration's
capability catalog ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).
The answers name the caller as Superpowers' partner.
```

with:

```markdown
The Superpowers integration consists of its instructions, installed with WeForge
Method and loaded into each session of a project that selects the integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)), their
documentation, and the integration's capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). The
instructions name the caller as Superpowers' partner.
```

Replace `The answers choose subagent-driven execution` with `The instructions choose subagent-driven execution`, and `The answers are the integration's selection policy.` with `The instructions are the integration's selection policy.`

In Consequences, replace:

```markdown
choice points, the standing answers change with it and reach projects through
their instructions.
```

with:

```markdown
choice points, the instructions change with it and reach every selecting project
when WeForge Method is installed.
```

keeping the preceding words `Superpowers runs as its maintainers wrote it. When a new version changes its` as they are.

- [ ] **Step 3: ADR 0007**

Replace the line:

```markdown
Writing models into each project's standing answers was also rejected: one
```

with:

```markdown
Writing models into the integration's instructions was also rejected: one
```

and the line:

```markdown
and `most_capable`. Its standing answers select the tier named for the level
```

with:

```markdown
and `most_capable`. Its instructions select the tier named for the level
```

- [ ] **Step 4: Repository README**

In `README.md`, replace:

```markdown
A project selects the integration by adding its standing answers to the
project's instructions. Work then runs in two stages:
```

with:

```markdown
A project selects the integration by committing `.weforge/method.toml`, and
WeForge Method's loader brings the integration's instructions into each session.
Work then runs in two stages:
```

Replace:

```markdown
The [integration guide](methodologies/superpowers/README.md) explains the
standing answers and each stage.
```

with:

```markdown
The [integration guide](methodologies/superpowers/README.md) explains the
integration's instructions and each stage.
```

In the Packages table, replace `| Standing answers to Superpowers' choice points and its capability catalog |` with `| Instructions answering Superpowers' choice points, and its capability catalog |`. After the Claude harness row, add this row:

```markdown
| [Instructions loader](loader/README.md) | `load-instructions`: loads the instructions of the methodology a project selects in `.weforge/method.toml` at session start |
```

- [ ] **Step 5: Roadmap**

In `docs/roadmap.md`, replace:

```markdown
- **Harness compatibility:** keeping the worker skills and the standing answers
  current as Claude Code, Codex and Superpowers change.
```

with:

```markdown
- **Harness compatibility:** keeping the worker skills, the integration's
  instructions and the loader's registration current as Claude Code, Codex and
  Superpowers change.
```

and replace:

```markdown
- The Superpowers integration: standing answers that let Superpowers run from
  brainstorming to an open patch in WeForge projects, each stage after
  brainstorming in a fresh session supervised by the caller's session.
```

with:

```markdown
- The Superpowers integration: instructions, loaded into every session of a
  project that selects the integration, that let Superpowers run from
  brainstorming to an open patch in WeForge projects, each stage after
  brainstorming in a fresh session supervised by the caller's session.
```

- [ ] **Step 6: WeForge package README**

In `weforge/README.md`, replace:

```markdown
Superpowers projects, the [integration's standing answers](../methodologies/superpowers/README.md)
name Superpowers' own code-review skills.
```

with:

```markdown
Superpowers projects, the [integration's instructions](../methodologies/superpowers/instructions.md)
name Superpowers' own code-review skills.
```

- [ ] **Step 7: Confirm the name has left the product**

Run:

```bash
grep -rn -i "standing answer\|standing-answer" --exclude-dir=.git . \
  | grep -v -e '^\./docs/superpowers/' -e '^\./AGENTS\.md:'
```

Expected: no output

- [ ] **Step 8: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS, including every documentation link (the new links to the instructions design, ADR 0005 and `instructions.md` resolve).

- [ ] **Step 9: Commit**

```bash
git add docs/adr/0005-each-methodology-is-a-self-contained-integration.md \
  docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md \
  docs/adr/0007-capability-tiers-separate-work-from-models.md \
  README.md docs/roadmap.md weforge/README.md
git commit -m "Describe selecting an integration and loading its instructions"
```

---

### Task 5: Consumer issues and the delivery procedure

**Files:**
- Modify: `docs/delivery.md` (whole file)
- Outside the repository: one issue in Babbie Ops (`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`) and one in weforge-gazette (`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`)

**Interfaces:**
- Consumes: the installed paths and registration documentation from Tasks 1–3.
- Produces: the Babbie issue ID, named in `docs/delivery.md` as the delivery prerequisite.

- [ ] **Step 1: Read the radicle skill's Issues section**

Read `weforge/skills/radicle/SKILL.md`, section `## Issues`, and follow it for the next two steps. Run `rad --version` and `rad issue open --help`.

- [ ] **Step 2: Open the Babbie issue**

Check that no issue already asks for this change:

```bash
rad issue list --all --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd
```

If one does, use its ID as `BABBIE_ISSUE` and skip to Step 3. Otherwise open it:

```bash
METHOD_COMMIT=$(git rev-parse HEAD)
TITLE="Place WeForge Method's instructions and loader, and select Superpowers in .weforge/method.toml"
DESCRIPTION=$(cat <<EOF
WeForge Method (rad:z2LuffJQq988nTwt4xePkdaD8kpYE) installs the Superpowers integration's instructions as a file and loads them into each session through a SessionStart hook, for projects that select the integration in .weforge/method.toml. The change is commit $METHOD_COMMIT on Method's branch methodology-instructions (design: docs/superpowers/specs/2026-09-26-methodology-instructions-design.md) and reaches Method's main, which Babbie tracks, when its patch merges. Method's delivery to Babbie waits on this issue.

Method placement needs to:

1. Place methodologies/superpowers/instructions.md at .config/weforge/superpowers/instructions.md in the controller profile, beside the catalog and with its modes (0644 in 0700 directories).
2. Place loader/load-instructions at .local/share/weforge/load-instructions, mode 0755, in a 0700 weforge directory.
3. Register the loader as a SessionStart hook in .claude/settings.json and .codex/hooks.json, with the command /var/lib/orca/.local/share/weforge/load-instructions, no matcher and a timeout of 10, and write its trust entry in .codex/config.toml, as harnesses/claude/README.md and harnesses/codex/README.md in Method describe under "Instructions loader". Leave every other entry in those files as it is; registering again replaces the earlier loader group in place.

Then replace the Superpowers block in Babbie's AGENTS.md with a committed .weforge/method.toml holding methodology = "superpowers", keeping Babbie's own instructions, including its delivery procedure, in AGENTS.md; and where recipes/orca/README.md names the integration's standing answers, name its instructions.
EOF
)
rad issue open --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd -t "$TITLE" -d "$DESCRIPTION"
```

Record the issue ID the output names as `BABBIE_ISSUE`, and read it back with `rad issue show "$BABBIE_ISSUE" --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`.

- [ ] **Step 3: Open the Gazette issue**

```bash
rad issue list --all --repo rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW
```

If none already asks for this change, open it:

```bash
TITLE="Select WeForge Method's Superpowers integration in .weforge/method.toml"
DESCRIPTION=$(cat <<EOF
WeForge Method (rad:z2LuffJQq988nTwt4xePkdaD8kpYE) installs the Superpowers integration's instructions and loads them into each session of a project that selects the integration in .weforge/method.toml (commit $METHOD_COMMIT on Method's branch methodology-instructions; design: docs/superpowers/specs/2026-09-26-methodology-instructions-design.md).

Once Babbie issue $BABBIE_ISSUE (rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd) is solved and the controller places the loader, replace the Superpowers block in Gazette's AGENTS.md with a committed .weforge/method.toml holding methodology = "superpowers", keeping Gazette's own instructions in AGENTS.md. Until then the copy stays, so no session receives both.
EOF
)
rad issue open --repo rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW -t "$TITLE" -d "$DESCRIPTION"
```

Record its ID for the report and read it back with `rad issue show`.

- [ ] **Step 4: Rewrite the delivery procedure**

Replace the whole of `docs/delivery.md` with the text below, substituting the Babbie issue ID for `BABBIE_ISSUE` in both places:

````markdown
# Delivering WeForge Method to Babbie

WeForge Method is delivered to Babbie's Claude Code and Codex controller
profiles. Babbie tracks Method's `main`: its `host refresh`, which an hourly user
timer also runs, brings Babbie's clone of Method to the canonical `main` and
places from it. From each merged revision it places the skills declared by
`weforge/skills.json`, `harnesses/codex/skills.json` and
`harnesses/claude/skills.json` in both harness profiles, removing any skill the
revision no longer declares. In the controller profile it places the Superpowers
integration's capability catalog `methodologies/superpowers/agent-types.toml` and
its instructions `methodologies/superpowers/instructions.md` in
`.config/weforge/superpowers/`, each at mode 0644 in 0700 directories, and the
[instructions loader](../loader/load-instructions) at
`.local/share/weforge/load-instructions`, mode 0755 in a 0700 directory. It
registers the loader as a SessionStart hook in `.claude/settings.json` and
`.codex/hooks.json`, with its trust entry in `.codex/config.toml`, as the
[Claude](../harnesses/claude/README.md#instructions-loader) and
[Codex](../harnesses/codex/README.md#instructions-loader) harness packages
describe.

The controller profile is `/var/mnt/stores/orca/controller-profile` on the host
and `/var/lib/orca`, the controller's home, inside it. Both harnesses therefore
read `~/.config/weforge/superpowers/` from
`/var/lib/orca/.config/weforge/superpowers/`, and the hook command is
`/var/lib/orca/.local/share/weforge/load-instructions`. Other files in
`.config/weforge/`, such as `routing.json`, belong to other tools and stay as
they are.

## Prerequisite

Babbie issue `BABBIE_ISSUE` in `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` asks Babbie to
place the instructions and loader and to register the hook.
`rad issue show BABBIE_ISSUE --repo rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd` tells
whether it is solved. Until it is, delivery cannot run, and ship ends at the
merge and says so.

## Procedure

Delivery follows the merge, as ship's final step, and leaves the controller
running throughout. Babbie's `recipes/orca/README.md`, `AGENTS.md` and
`recipes/orca/SSH.md` describe host access, profile paths, the fields of
`host refresh` output and operational limits.

1. Confirm that the prerequisite is solved and that the Babbie host checkout,
   `/var/home/core/src/pentaxis93-babbie-ops`, is at Babbie's `main`. Run
   `python3 checks/check.py` in the merged Method revision and `tests/run` in the
   Babbie checkout.
2. Record the state that placement must leave unchanged: unrelated skills and
   upstream plugin files in both harness profiles; every entry other than the
   loader's in `.claude/settings.json`, `.codex/hooks.json` and
   `.codex/config.toml`; and the controller's identity (the running image ID and
   start time from `podman inspect orca-controller` on the host, and the
   installed unit bytes).
3. From the Babbie checkout, run `recipes/orca/p93-orca host refresh --json`
   through the documented host access path and keep the JSON it prints. For
   `weforge-method`, expect the merged revision and no error.
4. Compare every declared skill file and its mode in both profiles with the
   merged source, and confirm that no undeclared WeForge skill remains. Compare
   the bytes of the catalog, the instructions and the loader with the merged
   `methodologies/superpowers/agent-types.toml`,
   `methodologies/superpowers/instructions.md` and
   `loader/load-instructions`, and check their modes 0644, 0644 and 0755
   and the 0700 mode of their `weforge` and `weforge/superpowers` directories.
   Confirm that `routing.json` is unchanged. Confirm that `.claude/settings.json`
   and `.codex/hooks.json` each hold exactly one SessionStart group running
   `/var/lib/orca/.local/share/weforge/load-instructions`, with no matcher and a
   timeout of 10, and that `.codex/config.toml` holds the trust entry for that
   group's index, with the hash the Codex harness package's recipe gives.
5. Run `host refresh --json` again and expect `changed: false` for
   `weforge-method`. Compare the state recorded in step 2: unrelated and
   upstream files, the other hook and trust entries and the controller's
   identity are unchanged. A restarted or reactivated controller means the
   delivery failed.
6. Start fresh Claude Code and Codex sessions in a project that selects the
   integration, since running sessions keep the skills and context they loaded.
   In each, first confirm that the session holds the instructions header naming
   the project's `.weforge/method.toml`, then that the declared skills are
   discovered, then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios).

Delivery is complete when every readback and qualification step succeeds. If a
step fails, inspect what the earlier steps changed on the target before running
anything again.
````

Confirm no placeholder remains:

Run: `grep -n "BABBIE_ISSUE" docs/delivery.md`
Expected: no output

- [ ] **Step 5: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS, including the documentation links from `docs/delivery.md` to the loader and both harness READMEs.

- [ ] **Step 6: Commit**

```bash
git add docs/delivery.md
git commit -m "Deliver the instructions and loader once Babbie places them"
```

Report both issue IDs with the task.
