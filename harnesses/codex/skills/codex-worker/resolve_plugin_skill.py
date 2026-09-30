#!/usr/bin/env python3
"""Resolve one installed Codex plugin skill to a contained absolute SKILL.md."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys


COMPONENT = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?\Z")
SKILL = re.compile(r"[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\Z")


def fail(message: str) -> "NoReturn":
    raise ValueError(message)


def contained(path: Path, root: Path, description: str) -> Path:
    try:
        resolved = path.resolve(strict=True)
        resolved.relative_to(root)
    except (OSError, ValueError) as exc:
        fail(f"{description} is missing or escapes the Codex plugin cache: {exc}")
    return resolved


def resolve(plugin_id: str, skill: str) -> Path:
    if plugin_id.count("@") != 1:
        fail("plugin ID must have the form NAME@MARKETPLACE")
    name, marketplace = plugin_id.split("@")
    if not COMPONENT.fullmatch(name) or not COMPONENT.fullmatch(marketplace):
        fail("plugin ID contains an unsafe name or marketplace")
    if not SKILL.fullmatch(skill):
        fail("skill name is unsafe")

    result = subprocess.run(
        ["codex", "plugin", "list", "--json"], text=True, capture_output=True
    )
    if result.returncode:
        fail(f"codex plugin list failed: {result.stderr.strip() or result.returncode}")
    try:
        payload = json.loads(result.stdout)
        installed = payload["installed"]
    except (json.JSONDecodeError, KeyError, TypeError) as exc:
        fail(f"codex plugin list returned malformed JSON: {exc}")
    if not isinstance(installed, list):
        fail("codex plugin list has no installed plugin list")
    matches = [item for item in installed if isinstance(item, dict) and item.get("pluginId") == plugin_id]
    if len(matches) != 1:
        fail(f"plugin {plugin_id} is missing or duplicated")
    record = matches[0]
    if record.get("installed") is not True or record.get("enabled") is not True:
        fail(f"plugin {plugin_id} must be installed and enabled")
    version = record.get("version")
    if not isinstance(version, str) or not COMPONENT.fullmatch(version):
        fail(f"plugin {plugin_id} has an unsafe or missing version")
    if record.get("name") != name or record.get("marketplaceName") != marketplace:
        fail(f"plugin {plugin_id} has inconsistent list metadata")

    configured_home = os.environ.get("CODEX_HOME")
    home = Path(configured_home) if configured_home else Path.home() / ".codex"
    try:
        cache = (home / "plugins/cache").resolve(strict=True)
    except OSError as exc:
        fail(f"Codex plugin cache is missing: {exc}")
    plugin_path = cache / marketplace / name / version
    if plugin_path.is_symlink():
        fail("plugin version directory must not be a symlink")
    plugin = contained(plugin_path, cache, "plugin version directory")
    manifest_candidate = plugin / ".codex-plugin/plugin.json"
    if manifest_candidate.is_symlink():
        fail("plugin manifest must not be a symlink")
    manifest_path = contained(manifest_candidate, plugin, "plugin manifest")
    if not manifest_path.is_file():
        fail("plugin manifest must be a regular file")
    try:
        manifest = json.loads(manifest_path.read_text())
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        fail(f"plugin manifest is invalid: {exc}")
    if not isinstance(manifest, dict):
        fail("plugin manifest must be an object")
    if manifest.get("name") != name or ("version" in manifest and manifest["version"] != version):
        fail("plugin manifest does not match the installed plugin record")
    skills_value = manifest.get("skills")
    skills_values = [skills_value] if isinstance(skills_value, str) else skills_value
    if not isinstance(skills_values, list) or not skills_values:
        fail("plugin manifest has no skills root")
    definitions = []
    for skills_value in skills_values:
        if not isinstance(skills_value, str):
            fail("plugin manifest has no skills root")
        skills_relative = Path(skills_value)
        if skills_relative.is_absolute() or ".." in skills_relative.parts:
            fail("plugin manifest skills root is unsafe")
        skills_candidate = plugin / skills_relative
        if skills_candidate.is_symlink():
            fail("plugin skills root must not be a symlink")
        skills_root = contained(skills_candidate, plugin, "plugin skills root")
        if not skills_root.is_dir():
            fail("plugin skills root is not a directory")
        definition_candidate = skills_root / skill / "SKILL.md"
        if definition_candidate.is_symlink():
            fail("plugin skill definition must not be a symlink")
        if isinstance(manifest["skills"], list) and not definition_candidate.exists() \
                and not definition_candidate.parent.is_symlink():
            continue
        definition = contained(definition_candidate, skills_root, "plugin skill definition")
        if not definition.is_file():
            fail("plugin skill definition must be a regular file")
        definitions.append(definition)
    if len(definitions) != 1:
        fail("plugin skill must be under exactly one listed skills root")
    return definitions[0]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--plugin-id", required=True)
    parser.add_argument("--skill", required=True)
    args = parser.parse_args()
    try:
        print(resolve(args.plugin_id, args.skill))
    except (OSError, ValueError) as exc:
        print(f"resolve_plugin_skill.py: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
