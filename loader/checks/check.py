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
        (installed / "folder/instructions.md").mkdir(parents=True)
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

        # A harness may run the hook from a directory that has since been removed.
        removed = base / "removed"
        removed.mkdir()
        result = subprocess.run(["sh", "-c", 'rmdir "$PWD" && exec "$0"', str(LOADER)],
                                input=hook(project), cwd=removed, capture_output=True,
                                env=os.environ | {"HOME": str(home)})
        assert result.returncode == 0 and not result.stderr, result
        expect_instructions(result.stdout, project, "superpowers", FIXTURE)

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
            ('methodology = "folder"\n',
             f"selects folder, but {installed / 'folder/instructions.md'} cannot be read ("),
        ]
        for index, (text, problem) in enumerate(invalid):
            invalid_project = base / f"invalid-{index}"
            select(invalid_project, text)
            expect_notice(run(home, base, hook(invalid_project)), invalid_project, problem)

        directory_project = base / "directory-selection"
        (directory_project / ".weforge/method.toml").mkdir(parents=True)
        expect_notice(run(home, base, hook(directory_project)), directory_project,
                      "cannot be read (")

        unreadable_count = 0
        if os.geteuid() == 0:
            print("Skipped unreadable .weforge directory: root can read mode 000 directories")
        else:
            unreadable_project = base / "unreadable-directory"
            weforge = unreadable_project / ".weforge"
            weforge.mkdir(parents=True)
            weforge.chmod(0o000)
            try:
                expect_notice(run(home, base, hook(unreadable_project)), unreadable_project,
                              "cannot be read (")
                unreadable_count = 1
            finally:
                weforge.chmod(0o700)
    print(f"Validated the instructions loader in "
          f"{7 + len(fallbacks) + len(invalid) + unreadable_count} situations")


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


def main():
    check_loader()
    check_fit()


if __name__ == "__main__":
    main()
