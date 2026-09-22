#!/usr/bin/env python3
"""Check integration packaging and local references; behavioral trials are separate."""
from pathlib import Path
import json
import re
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
METHOD_ROOT = ROOT.parents[1]
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
BYPASS = {"codex": "--dangerously-bypass-approvals-and-sandbox",
          "claude": "--dangerously-skip-permissions"}
# Arguments the delegation reference relies on: noninteractive mode, captured
# events, the last message, the working directory and a prompt on stdin.
ESSENTIAL = {"codex": ("exec", "--json", "--output-last-message", "--cd", "-"),
             "claude": ("--print", "--output-format", "stream-json", "--verbose")}
PLACEHOLDERS = {"model", "effort", "workspace", "output_dir"}
EFFORTS = {"low", "medium", "high", "xhigh"}
RETIRED_NAMES = ("weforge-run", "runtime_bridge", "--invocation", "advance-state",
                 "--once", "dispatch request", "Current advance")
CURRENT_DOCUMENTS = ("methodologies/superpowers/checks/README.md", "docs/delivery.md")
CURRENT_RETIRED = ("weforge-run dispatch", "weforge-run menu", "dispatch request", "--once",
                   "Current advance", "receipt", "runtime/checks")
RETIRED_PATHS = ("runtime", "bin/weforge-run", "harnesses/claude/lifecycle.py",
                 "harnesses/codex/lifecycle.py", "methodologies/superpowers/skills/weforge-run",
                 "methodologies/superpowers/skills/weforge-superpowers/references/runtime.md",
                 "methodologies/superpowers/skills/weforge-superpowers/references/runtime_bridge.py",
                 "methodologies/superpowers/skills/weforge-superpowers/references/advance-state.md",
                 "methodologies/superpowers/skills/weforge-superpowers/references/durable-state.md")


def check_links(root):
    count = 0
    for path in root.rglob("*.md"):
        for target in LINK.findall(path.read_text()):
            if "://" in target or target.startswith("#"):
                continue
            target = target.split("#", 1)[0]
            assert (path.parent / target).exists(), f"{path}: missing {target}"
            count += 1
    return count


def check_skills():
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
    print(f"Validated {len(names)} skill definitions and {check_links(ROOT)} local links")


def check_policy():
    policy = ROOT / "skills/weforge-superpowers"
    payload = ("SKILL.md", "references/assessment.md",
               "references/preparation.md", "references/routing.md")
    for relative in payload:
        assert (policy / relative).exists(), f"missing declared payload file {relative}"
    composers = {"plan-work": ("preparation.md", "assessment.md"),
                 "orchestrate": ("preparation.md", "assessment.md", "routing.md"),
                 "reshape": ("assessment.md", "routing.md"),
                 "converge": ("assessment.md", "routing.md")}
    for name, references in composers.items():
        text = (ROOT / "skills" / name / "SKILL.md").read_text()
        for reference in references:
            assert f"weforge-superpowers/references/{reference}" in text, \
                f"{name} must link the shared {reference} practice"
    assert "references/routing.md" in (policy / "SKILL.md").read_text(), \
        "the policy must link the delegation reference"
    print(f"Validated {len(payload)} policy payload files and their shared references")


def check_routing():
    config = tomllib.loads((ROOT / "skills/orchestrate/routing.toml").read_text())
    assert isinstance(config.get("selection_guidance"), str) and config["selection_guidance"].strip()
    tiers, harnesses = config.get("tiers"), config.get("harnesses")
    assert isinstance(tiers, dict) and tiers, "routing.toml needs at least one tier"
    assert config.get("default_tier") in tiers, "default_tier must name a tier"
    for name, tier in tiers.items():
        for field in ("description", "harness", "model"):
            assert isinstance(tier.get(field), str) and tier[field].strip(), f"tier {name} needs {field}"
        assert set(tier) <= {"description", "harness", "model", "effort"}, f"tier {name}: unknown field"
        assert tier.get("effort", "high") in EFFORTS, f"tier {name}: unsupported effort"
        assert tier["harness"] in harnesses, f"tier {name}: no launch entry for {tier['harness']}"
    for name, harness in harnesses.items():
        launch = harness.get("launch")
        assert isinstance(launch, list) and launch and all(isinstance(a, str) for a in launch), name
        assert launch[0] == name, f"harness {name} must launch its own executable"
        assert BYPASS.get(name) in launch, f"harness {name} must carry its permission-bypass flag"
        for argument in ESSENTIAL.get(name, ()):
            assert argument in launch, f"harness {name} launch lacks {argument}"
        text = " ".join(launch)
        assert "{model}" in text and "{effort}" in text, f"harness {name} must take model and effort"
        unknown = set(re.findall(r"\{([^}]*)\}", text)) - PLACEHOLDERS
        assert not unknown, f"harness {name} uses unknown placeholders {sorted(unknown)}"
    print(f"Validated routing.toml with {len(tiers)} tiers and {len(harnesses)} harness launches")


def check_retirement():
    for relative in RETIRED_PATHS:
        assert not (METHOD_ROOT / relative).exists(), f"retired {relative} is present"
    maintained = ["methodologies/superpowers/skills", "harnesses", "README.md",
                  "methodologies/superpowers/README.md"]
    for name in RETIRED_NAMES:
        found = subprocess.run(["git", "-C", str(METHOD_ROOT), "grep", "-l", "-F", "-e", name,
                                "--", *maintained], capture_output=True, text=True)
        assert found.returncode == 1, f"maintained files still name {name}: {found.stdout.split()}"
    for relative in CURRENT_DOCUMENTS:
        current = (METHOD_ROOT / relative).read_text()
        for name in CURRENT_RETIRED:
            assert name not in current, f"{relative} names {name}"
    print("Validated WeForge Run and durable-state reference retirement")


def check_record_cleanup():
    for relative in ("docs/plans", "docs/evidence"):
        assert not (METHOD_ROOT / relative).exists(), f"retired {relative} is present"
    found = subprocess.run(["git", "-C", str(METHOD_ROOT), "grep", "-I", "-l", "-i",
                            "--untracked", "-F", "authoritative work record", "--", ".",
                            ":(exclude)methodologies/superpowers/checks/check.py"],
                           capture_output=True, text=True)
    assert found.returncode == 1, f"retired record wording: {found.stdout} {found.stderr}"
    print("Validated workflow record cleanup")


def check_codex_harness():
    harness = METHOD_ROOT / "harnesses/codex"
    assert json.loads((harness / "skills.json").read_text()) == ["codex-worker"]
    definition = (harness / "skills/codex-worker/SKILL.md").read_text()
    assert re.search(r"^name: codex-worker$", definition.split("---", 2)[1], re.M)
    assert "resolve_plugin_skill.py" in definition
    workaround = (harness / "workarounds/plugin-skills-in-exec.md").read_text()
    assert all(field in workaround for field in (
        "Status: active", "Observed Codex version: 0.154.0",
        "https://github.com/openai/codex/issues/37143",
        "https://github.com/openai/codex/issues/41842", "Retirement criteria",
    ))
    subprocess.run(["python3", str(harness / "checks/check.py")], check=True)
    links = check_links(METHOD_ROOT / "harnesses/claude")
    print(f"Validated Codex harness package and resolver behavior; Claude harness {links} links")


def main():
    check_skills()
    check_policy()
    check_routing()
    check_retirement()
    check_record_cleanup()
    check_codex_harness()


if __name__ == "__main__":
    main()
