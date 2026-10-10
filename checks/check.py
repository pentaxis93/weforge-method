#!/usr/bin/env python3
"""Check the repository: documentation links, the plugin, each package and the installation check."""
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
FENCE = re.compile(r"^(`{3}|~{3}).*?^\1", re.M | re.S)
CODE = re.compile(r"`[^`\n]*`")
# Specs and plans exist only on a work's branch: their own links go unchecked,
# and no other file may link to them.
SKIPPED = ("docs/superpowers/specs", "docs/superpowers/plans")
PLUGIN = "weforge"
MARKETPLACE = "weforge-method"
CHECKS = (
    "loader/checks/check.py",
    "methodologies/superpowers/checks/check.py",
    "weforge/checks/check.py",
    "harnesses/codex/checks/check.py",
    "harnesses/claude/checks/check.py",
    "checks/check_installation.py",
)
POINTER = ("## WeForge Method\n\nThis project works under WeForge Method. Before acting on a "
           "request, use the `weforge:method` skill (`/weforge:method` in Claude Code, "
           "`$weforge:method` in Codex) and follow what it gives you.")
# Method's own sessions follow the pointer that the documents give every project.
POINTER_DOCUMENTS = ("AGENTS.md", "loader/README.md", "methodologies/superpowers/README.md")


def documents():
    """Markdown files git tracks or would track, skipping what it ignores."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
         "--deduplicate", "--", "*.md"],
        cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    return sorted(Path(name) for name in listed.split("\0") if name)


def check_links():
    def links(text):
        return LINK.findall(CODE.sub("code", FENCE.sub("", text)))

    assert "../superpowers/specs/example.md" in links(
        "[`design`](../superpowers/specs/example.md)")
    count = 0
    for relative in documents():
        path = ROOT / relative
        if not path.exists() or \
                any(relative.is_relative_to(s) for s in SKIPPED):
            continue
        for target in links(path.read_text()):
            if "://" in target or target.startswith(("#", "mailto:")):
                continue
            resolved = (path.parent / target.split("#", 1)[0]).resolve()
            assert not any(resolved.is_relative_to(ROOT / s) for s in SKIPPED), \
                f"{relative}: links to {target}, which never reaches the default branch"
            assert resolved.exists(), f"{relative}: missing {target}"
            count += 1
    print(f"Validated {count} documentation links")


def check_plugin():
    """Both harnesses' manifests offer one plugin holding every skill in the repository."""
    manifests = {directory: json.loads((ROOT / directory / "plugin.json").read_text())
                 for directory in (".claude-plugin", ".codex-plugin")}
    listed = manifests[".claude-plugin"].get("skills")
    assert isinstance(listed, list) and listed and all(isinstance(d, str) for d in listed), \
        ".claude-plugin/plugin.json must list its skill directories"
    for directory, manifest in manifests.items():
        assert manifest.get("name") == PLUGIN, f"{directory}/plugin.json must name the plugin {PLUGIN}"
        assert manifest.get("skills") == listed, \
            "both plugin manifests must list the same skill directories"
    assert len(set(listed)) == len(listed), "a skill directory is listed twice"
    for directory in listed:
        assert directory.startswith("./") and (ROOT / directory).is_dir(), \
            f"plugin skill directory {directory} does not exist"
    roots = {Path(directory) for directory in listed}
    names = {}
    for definition in documents():
        if definition.name != "SKILL.md" or not (ROOT / definition).exists():
            continue
        skill = definition.parent
        assert skill.parent in roots, f"{definition} is outside the plugin's skill directories"
        assert skill.name not in names, f"{definition} and {names[skill.name]} share a skill name"
        names[skill.name] = definition
    assert names, "the plugin holds no skills"

    claude = json.loads((ROOT / ".claude-plugin/marketplace.json").read_text())
    codex = json.loads((ROOT / ".agents/plugins/marketplace.json").read_text())
    for path, marketplace, source in ((".claude-plugin/marketplace.json", claude, "./"),
                                      (".agents/plugins/marketplace.json", codex,
                                       {"source": "local", "path": "./"})):
        assert marketplace.get("name") == MARKETPLACE, f"{path} must name the marketplace {MARKETPLACE}"
        offered = [(plugin.get("name"), plugin.get("source")) for plugin in marketplace.get("plugins", [])]
        assert offered == [(PLUGIN, source)], f"{path} must offer only {PLUGIN} from the repository root"
    print(f"Validated the plugin and marketplace manifests and {len(names)} plugin skills")


def check_pointer():
    wanted = " ".join(POINTER.split())
    for relative in POINTER_DOCUMENTS:
        assert wanted in " ".join((ROOT / relative).read_text().split()), \
            f"{relative} must carry the WeForge Method pointer"
    print(f"Validated the WeForge Method pointer in {len(POINTER_DOCUMENTS)} documents")


def main():
    check_links()
    check_plugin()
    check_pointer()
    for relative in CHECKS:
        subprocess.run([sys.executable, str(ROOT / relative)], check=True)


if __name__ == "__main__":
    main()
