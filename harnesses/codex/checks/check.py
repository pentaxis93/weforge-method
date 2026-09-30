#!/usr/bin/env python3
"""Run the Codex harness package and resolver checks."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def check_resolver():
    helper = ROOT / "skills/codex-worker/resolve_plugin_skill.py"
    assert helper.stat().st_mode & 0o111, helper

    def run(record=None, *, manifest=None, skill="brainstorming", version="6.3.0",
            plugin_list=None, create_skill=True, escape_skills=False):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            home = base / "codex-home"
            plugin = home / "plugins/cache/market/superpowers" / version
            plugin.mkdir(parents=True)
            if manifest is not None:
                (plugin / ".codex-plugin").mkdir()
                (plugin / ".codex-plugin/plugin.json").write_text(json.dumps(manifest))
                if create_skill:
                    (plugin / "skills" / skill).mkdir(parents=True, exist_ok=True)
                    (plugin / "skills" / skill / "SKILL.md").write_text("---\nname: brainstorming\n---\n")
            if escape_skills:
                shutil.rmtree(plugin / "skills", ignore_errors=True)
                outside = base / "outside"
                (outside / skill).mkdir(parents=True)
                (outside / skill / "SKILL.md").write_text("outside\n")
                (plugin / "skills").symlink_to(outside, target_is_directory=True)
            binary = base / "codex"
            binary.write_text("#!/bin/sh\nprintf '%s\\n' \"$PLUGIN_LIST\"\n")
            binary.chmod(0o755)
            environment = os.environ | {
                "CODEX_HOME": str(home),
                "PATH": f"{binary.parent}:{os.environ['PATH']}",
                "PLUGIN_LIST": plugin_list if plugin_list is not None else json.dumps({"installed": [record]}),
            }
            return subprocess.run(
                [str(helper), "--plugin-id", "superpowers@market", "--skill", skill],
                text=True, capture_output=True, env=environment,
            )

    record = {
        "pluginId": "superpowers@market", "name": "superpowers",
        "marketplaceName": "market", "version": "6.3.0",
        "installed": True, "enabled": True,
    }
    manifest = {"name": "superpowers", "version": "6.3.0", "skills": "./skills/"}
    result = run(record, manifest=manifest)
    assert result.returncode == 0, result.stderr
    assert Path(result.stdout.strip()).is_absolute()
    assert result.stdout.strip().endswith("/skills/brainstorming/SKILL.md")

    cases = {
        "disabled": run(record | {"enabled": False}, manifest=manifest),
        "not installed": run(record | {"installed": False}, manifest=manifest),
        "unsafe version": run(record | {"version": "../escape"}, manifest=manifest),
        "mismatched manifest": run(record, manifest=manifest | {"name": "wrong"}),
        "missing skill": run(record, manifest=manifest, create_skill=False),
        "malformed plugin list": run(plugin_list="not json"),
        "missing plugin": run(plugin_list=json.dumps({"installed": []})),
        "unsafe skill": run(record, skill="../escape", manifest=manifest),
        "absolute skills root": run(record, manifest=manifest | {"skills": "/tmp"}),
        "traversing skills root": run(record, manifest=manifest | {"skills": "../skills"}),
        "symlink cache escape": run(record, manifest=manifest, escape_skills=True),
    }
    for label, result in cases.items():
        assert result.returncode != 0, label
        assert result.stderr.strip(), label


def main():
    names = sorted(p.name for p in (ROOT / "skills").iterdir() if p.is_dir())
    assert names == ["codex-worker"], "expected only the codex-worker skill"
    definition = (ROOT / "skills/codex-worker/SKILL.md").read_text()
    frontmatter = definition.split("---", 2)[1]
    assert re.search(r"^name: codex-worker$", frontmatter, re.M)
    assert re.search(r"^description: Use when .+$", frontmatter, re.M)
    assert "absolute helper path" in definition

    links = 0
    for path in ROOT.rglob("*.md"):
        for target in re.findall(r"\[[^]\n]+\]\(([^)]+)\)", path.read_text()):
            if "://" in target or target.startswith("#"):
                continue
            target = target.split("#", 1)[0]
            assert (path.parent / target).exists(), f"{path}: missing {target}"
            links += 1
    assert links

    check_resolver()
    print(f"Validated 1 Codex harness skill, {links} local links, and resolver behavior")


if __name__ == "__main__":
    main()
