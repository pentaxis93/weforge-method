#!/usr/bin/env python3
"""Check integration packaging and local references; behavioral trials are separate."""
from pathlib import Path
import contextlib
import io
import importlib.util
import json
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
METHOD_ROOT = ROOT.parents[1]


def main():
    names = json.loads((ROOT / "skills.json").read_text())
    assert isinstance(names, list) and names and all(isinstance(n, str) for n in names)
    assert names == sorted(set(names)), "Manifest must be sorted and unique"
    assert "weforge-run" in names, "The installed package must declare its runner interface"
    assert set(names) == {p.name for p in (ROOT / "skills").iterdir() if p.is_dir()}
    for name in names:
        assert re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name), name
        path = ROOT / "skills" / name / "SKILL.md"
        text = path.read_text()
        assert text.startswith("---\n"), path
        front = text.split("---", 2)[1]
        assert re.search(r"^name: " + re.escape(name) + r"$", front, re.M), path
        assert re.search(r"^description: .+", front, re.M), path
        assert text.split("---", 2)[2].strip(), path
    run_skill = ROOT / "skills/weforge-run/SKILL.md"
    run_links = set(re.findall(r"\[[^]\n]+\]\(([^)]+)\)", run_skill.read_text()))
    assert "../weforge-superpowers/references/runtime.md#request-patterns" in run_links, \
        "The installed runner interface must link the canonical request contract and example"
    links = 0
    for path in ROOT.rglob("*.md"):
        for target in re.findall(r"\[[^]\n]+\]\(([^)]+)\)", path.read_text()):
            if "://" in target or target.startswith("#"):
                continue
            target = target.split("#", 1)[0]
            assert (path.parent / target).exists(), f"{path}: missing {target}"
            links += 1
    print(f"Validated {len(names)} skill definitions and {links} local links")
    policy = ROOT / "skills/weforge-superpowers"
    payload = ("SKILL.md", "references/advance-state.md", "references/assessment.md",
               "references/preparation.md", "references/routing.md",
               "references/runtime.md", "references/runtime_bridge.py")
    for relative in payload:
        assert (policy / relative).exists(), f"missing declared payload file {relative}"
    bridge = (policy / "references/runtime_bridge.py").read_text()
    compile(bridge, "runtime_bridge.py", "exec")
    assert not re.search(r"(?m)^\s*(from|import)\s+runtime\b", bridge), \
        "the installed bridge must stay independent of the runner package"
    # Assert against the parser the bridge actually builds: a bare substring search
    # is satisfied by the module docstring, which proves nothing about the surface.
    spec = importlib.util.spec_from_file_location("weforge_runtime_bridge",
                                                  policy / "references/runtime_bridge.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    parser = module.build_parser()
    for command in ("submit", "verify", "preflight"):
        argv = [command, "--invocation", "invocation.json"]
        if command == "submit":
            argv += ["--disposition", "fulfilled", "--reason", "complete",
                     "--next-action", "none"]
        # Parse only: this checks the public CLI without reading files or sending
        # protocol messages, and fails if a required command is unregistered.
        try:
            with contextlib.redirect_stderr(io.StringIO()):
                args = parser.parse_args(argv)
        except SystemExit as exc:
            raise AssertionError(f"the bridge parser must offer {command}") from exc
        assert args.command == command, f"the bridge parser must offer {command}"
    for name in ("weforge-superpowers/SKILL.md", "orchestrate/SKILL.md", "progress/SKILL.md"):
        assert "references/runtime.md" in (ROOT / "skills" / name).read_text(), \
            f"{name} must link the runtime reference for source discovery"
    composers = {"plan-work": ("preparation.md", "assessment.md"),
                 "orchestrate": ("preparation.md", "assessment.md"),
                 "reshape": ("assessment.md",), "converge": ("assessment.md",)}
    for name, references in composers.items():
        text = (ROOT / "skills" / name / "SKILL.md").read_text()
        for reference in references:
            assert f"weforge-superpowers/references/{reference}" in text, \
                f"{name} must link the shared {reference} practice"
    print(f"Validated {len(payload)} policy payload files and their shared references")
    harness = METHOD_ROOT / "harnesses/codex"
    harness_names = json.loads((harness / "skills.json").read_text())
    assert harness_names == ["codex-worker"]
    definition = (harness / "skills/codex-worker/SKILL.md").read_text()
    assert re.search(r"^name: codex-worker$", definition.split("---", 2)[1], re.M)
    assert "weforge-run menu --json" in definition
    assert "weforge-run dispatch --request" in definition
    assert "resolve_plugin_skill.py" in definition
    assert "codex exec" not in definition, \
        "installed worker guidance must not bypass configured dispatch"
    workaround = (harness / "workarounds/plugin-skills-in-exec.md").read_text()
    assert all(field in workaround for field in (
        "Status: active", "Observed Codex version: 0.154.0",
        "https://github.com/openai/codex/issues/37143",
        "https://github.com/openai/codex/issues/41842", "Retirement criteria",
    ))
    orchestrate = (ROOT / "skills/orchestrate/SKILL.md").read_text()
    assert "weforge-run menu --json" in orchestrate
    assert "weforge-run dispatch --request" in orchestrate
    assert "## Model preferences" not in orchestrate
    assert "Prefer native subagent" not in orchestrate
    assert not (ROOT / "skills/orchestrate/references/codex-runner.md").exists()
    subprocess.run(["python3", str(harness / "checks/check.py")], check=True)
    print("Validated Codex harness package and resolver behavior")
    distribution = json.loads((METHOD_ROOT / "runtime/distribution.json").read_text())
    assert isinstance(distribution, list) and all(isinstance(p, str) for p in distribution)
    assert distribution == sorted(set(distribution)), "Distribution must be sorted and unique"
    staged = subprocess.run(["git", "-C", str(METHOD_ROOT), "ls-files", "-s", "-z", "--", *distribution],
                            check=True, capture_output=True, text=True).stdout
    modes = {entry.split("\t", 1)[1]: entry.split()[0] for entry in staged.split("\0") if entry}
    assert set(modes) == set(distribution), f"untracked payload: {set(distribution) - set(modes)}"
    assert all(mode in ("100644", "100755") for mode in modes.values()), "payload must be regular files"
    assert modes["bin/weforge-run"] == "100755", "the installed command must be executable"
    assert not any("checks" in Path(p).parts or "qualification" in p for p in distribution), \
        "tests and qualification artifacts stay in source"
    production = {p.relative_to(METHOD_ROOT).as_posix() for p in (METHOD_ROOT / "runtime").glob("*.py")}
    required = production | {"bin/weforge-run", "runtime/README.md", "runtime/distribution.json",
                             "harnesses/claude/lifecycle.py", "harnesses/codex/lifecycle.py",
                             "harnesses/codex/skills/codex-worker/resolve_plugin_skill.py"}
    assert required <= set(distribution), f"distribution omits {sorted(required - set(distribution))}"
    print(f"Validated {len(distribution)} declared runtime distribution files")

if __name__ == "__main__":
    main()
