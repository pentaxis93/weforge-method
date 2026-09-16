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
    payload = ("SKILL.md", "references/advance-state.md", "references/runtime.md",
               "references/runtime_bridge.py")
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
    print(f"Validated {len(payload)} policy payload files and their runtime references")
    harness = METHOD_ROOT / "harnesses/codex"
    harness_names = json.loads((harness / "skills.json").read_text())
    assert harness_names == ["codex-worker"]
    definition = (harness / "skills/codex-worker/SKILL.md").read_text()
    assert re.search(r"^name: codex-worker$", definition.split("---", 2)[1], re.M)
    assert 'cd "$worker_worktree"' in definition
    assert "Under a runtime coordinator" in definition, \
        "worker guidance must register with a runtime coordinator before dispatch"
    workaround = (harness / "workarounds/plugin-skills-in-exec.md").read_text()
    assert all(field in workaround for field in (
        "Status: active", "Observed Codex version: 0.154.0",
        "https://github.com/openai/codex/issues/37143",
        "https://github.com/openai/codex/issues/41842", "Retirement criteria",
    ))
    orchestrate = (ROOT / "skills/orchestrate/SKILL.md").read_text()
    assert "Use codex-worker" in orchestrate
    assert not (ROOT / "skills/orchestrate/references/codex-runner.md").exists()
    subprocess.run(["python3", str(harness / "checks/check.py")], check=True)
    print("Validated Codex harness package and resolver behavior")

if __name__ == "__main__":
    main()
