#!/usr/bin/env python3
"""Run the installation check against disposable installations with stand-in harnesses.

The stand-in claude and codex executables answer with canned replies in the shapes
Claude Code 2.1.299 gave on 2026-10-14 and Codex CLI 0.159.2 on 2026-09-30.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CLAUDE = '''#!/usr/bin/env python3
import sys
from pathlib import Path
if sys.argv[1:] != ["plugin", "list", "--json"]:
    sys.exit(f"stand-in claude: unexpected arguments {sys.argv[1:]}")
sys.stdout.write(Path(__file__).with_name("claude-plugins.json").read_text())
'''
CODEX = '''#!/usr/bin/env python3
import sys
from pathlib import Path
if sys.argv[1:] != ["plugin", "list", "--json"]:
    sys.exit(f"stand-in codex: unexpected arguments {sys.argv[1:]}")
sys.stdout.write((Path(__file__).parent / "codex-plugins.json").read_text())
'''
CLAUDE_DECLARES = "Claude Code's managed settings declare the marketplace"
CLAUDE_ENABLES = "Claude Code's managed settings enable the plugin"
CLAUDE_PLUGIN = "Claude Code has the plugin at the checkout's commit"
CLAUDE_SUPERPOWERS = "Claude Code has Superpowers"
CLAUDE_NAMES = "Claude Code's own skills leave the plugin's names free"
CLAUDE_ROUTES = "The checkout routes the superpowers integration as Claude Code runs it"
CODEX_PLUGIN = "Codex has the plugin"
CODEX_SUPERPOWERS = "Codex has Superpowers"
CODEX_COPY = "Codex's copy of the plugin equals the checkout's"
CODEX_NAMES = "Codex's own skills leave the plugin's names free"
CODEX_ROUTES = "Codex's copy of the plugin routes the superpowers integration"
THINGS = [CLAUDE_DECLARES, CLAUDE_ENABLES, CLAUDE_PLUGIN, CLAUDE_SUPERPOWERS, CLAUDE_NAMES,
          CLAUDE_ROUTES, CODEX_PLUGIN, CODEX_SUPERPOWERS, CODEX_COPY, CODEX_NAMES, CODEX_ROUTES]
MANAGED = Path("etc/claude-code/managed-settings.d/weforge-method.json")
ROUTED = "printed something other than the header naming"
UNMET = "does not meet the superpowers integration's contract"


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def rewrite(path, change):
    value = json.loads(path.read_text())
    change(value)
    write_json(path, value)


def make_checkout(directory):
    """Copy the repository's files into a Git checkout of its own and return its commit."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--deduplicate"],
        cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    for name in filter(None, listed.split("\0")):
        if (ROOT / name).is_file():
            (directory / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / name, directory / name)
    git = ["git", "-C", str(directory), "-c", "user.name=check", "-c", "user.email=check@example.invalid"]
    for arguments in (["init", "--quiet"], ["add", "--all"], ["commit", "--quiet", "--message", "Fixture"]):
        subprocess.run(git + arguments, check=True)
    return subprocess.run(git + ["rev-parse", "HEAD"], check=True, stdout=subprocess.PIPE,
                          text=True).stdout.strip()


def codex_copy(base):
    return base / "home/.codex/plugins/cache/weforge-method/weforge/local"


def claude_superpowers(base):
    return base / "home/.claude/plugins/cache/superpowers-marketplace/superpowers/7.0.0"


def codex_superpowers(base):
    return base / "home/.codex/plugins/cache/superpowers-dev/superpowers/7.0.0"


def superpowers(copy, checkout):
    """Lay out a copy of Superpowers holding what the checkout's contract lists."""
    contract = tomllib.loads((checkout / "methodologies/superpowers/contract.toml").read_text())
    for name, entry in contract["skills"].items():
        (copy / "skills" / name).mkdir(parents=True)
        (copy / "skills" / name / "SKILL.md").write_text(
            "".join(f"{phrase}\n" for phrase in entry["phrases"]))


def lose_phrase(copy):
    (copy / "skills/finishing-a-development-branch/SKILL.md").write_text(
        "2. Open a merge request\n")


def install(base, checkout, commit):
    """Lay out a complete installation of the checkout under base."""
    write_json(base / MANAGED, {
        "extraKnownMarketplaces": {
            "weforge-method": {"source": {"source": "directory", "path": str(checkout)}}},
        "enabledPlugins": {"weforge@weforge-method": True}})
    # Settings and skills of other tools stand beside the installation. The drop-in's
    # marketplace entry replaces the earlier one whole.
    write_json(base / "etc/claude-code/managed-settings.json", {
        "hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "/opt/other/managed"}]}]},
        "extraKnownMarketplaces": {
            "weforge-method": {"source": {"source": "github", "repo": "example/other"}}},
        "enabledPlugins": {"other@example": True}})
    write_json(base / "home/.claude/settings.json", {
        "hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "/opt/other/hook"}]}]},
        "enabledPlugins": {"superpowers@superpowers-marketplace": True}})
    for skills in (".claude/skills", ".codex/skills", ".agents/skills"):
        (base / "home" / skills / "other-skill").mkdir(parents=True)
    shutil.copytree(checkout, codex_copy(base),
                    ignore=shutil.ignore_patterns(".git"))
    # A session start creates the managed record with no installPath directory.
    claude_install_path = (base / "home/.claude/plugins/cache/weforge-method"
                           / "weforge" / commit[:12])
    assert not claude_install_path.exists()
    for copy in (claude_superpowers(base), codex_superpowers(base)):
        superpowers(copy, checkout)
    write_json(base / "home/.claude/plugins/installed_plugins.json", {"version": 2, "plugins": {
        "superpowers@superpowers-marketplace": [
            {"scope": "user", "installPath": str(claude_superpowers(base))}],
        "superpowers@claude-plugins-official": [
            {"scope": "project", "projectPath": "/elsewhere",
             "installPath": "/cache/superpowers/5.0.0"}]}})
    write_json(base / "bin/claude-plugins.json", [
        # Another project's own installations are not this environment's.
        {"id": "superpowers@claude-plugins-official", "version": "5.0.0", "scope": "project",
         "enabled": True, "installPath": "/cache/superpowers/5.0.0", "projectPath": "/elsewhere"},
        {"id": "weforge@weforge-method", "version": "0123456789ab", "scope": "project",
         "enabled": True, "installPath": "/cache/weforge/0123456789ab", "projectPath": "/elsewhere"},
        {"id": "superpowers@superpowers-marketplace", "version": "7.0.0", "scope": "user",
         "enabled": True, "installPath": str(claude_superpowers(base))},
        {"id": "weforge@weforge-method", "version": commit[:12], "scope": "managed",
         "enabled": True, "installPath": str(claude_install_path)}])
    write_json(base / "bin/codex-plugins.json", {"installed": [
        {"pluginId": "superpowers@superpowers-dev", "name": "superpowers",
         "marketplaceName": "superpowers-dev", "version": "7.0.0", "installed": True,
         "enabled": True},
        {"pluginId": "weforge@weforge-method", "name": "weforge",
         "marketplaceName": "weforge-method", "version": "local", "installed": True,
         "enabled": True, "source": {"source": "local", "path": str(checkout)}}],
        "available": []})
    for name, script in (("claude", CLAUDE), ("codex", CODEX)):
        (base / "bin" / name).write_text(script)
        (base / "bin" / name).chmod(0o755)


def run(base, checkout):
    result = subprocess.run(
        [sys.executable, str(checkout / "checks/installation.py"),
         "--claude-managed", str(base / "etc/claude-code"),
         "--claude-home", str(base / "home/.claude"), "--codex-home", str(base / "home/.codex"),
         "--agents-home", str(base / "home/.agents"),
         "--claude", str(base / "bin/claude"), "--codex", str(base / "bin/codex")],
        capture_output=True, text=True, cwd=checkout, env=os.environ | {"HOME": str(base / "home")})
    assert not result.stderr, result.stderr
    lines = result.stdout.splitlines()
    assert [line.split(": ", 2)[1] for line in lines] == THINGS, result.stdout
    failures = {line.split(": ", 2)[1]: line.split(": ", 2)[2] for line in lines
                if line.startswith("FAIL: ")}
    assert all(line.startswith(("ok: ", "FAIL: ")) for line in lines), result.stdout
    assert result.returncode == (1 if failures else 0), result
    return failures


def drop_line(path, prefix):
    path.write_text("".join(line for line in path.read_text().splitlines(keepends=True)
                            if not line.startswith(prefix)))


def defects(checkout, commit):
    """Each defect the check exists to catch: what breaks it, and what the check then reports."""
    def record(plugin):
        return lambda records: next(r for r in records if r["id"].startswith(plugin)
                                    and "projectPath" not in r)

    def codex_record(payload, name):
        return next(r for r in payload["installed"] if r["name"] == name)

    unmanaged = {CLAUDE_DECLARES: "not the directory",
                 CLAUDE_ENABLES: "do not enable weforge@weforge-method"}
    return [
        ("no Claude Code managed file", lambda base: (base / MANAGED).unlink(), unmanaged),
        # Claude Code reads no drop-in whose name begins with a dot.
        ("a hidden Claude Code managed file",
         lambda base: (base / MANAGED).rename(base / MANAGED.with_name(".weforge-method.json")),
         unmanaged),
        ("a Claude Code marketplace declared elsewhere",
         lambda base: rewrite(base / MANAGED, lambda s: s["extraKnownMarketplaces"][
             "weforge-method"]["source"].update(path="/opt/elsewhere")),
         {CLAUDE_DECLARES: "not the directory"}),
        ("the Claude Code plugin at another commit",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("weforge@")(r).update(version="0123456789ab")),
         {CLAUDE_PLUGIN: "is installed at 0123456789ab, and the checkout is at"}),
        ("the Claude Code plugin missing",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.remove(record("weforge@")(r))),
         {CLAUDE_PLUGIN: "weforge@weforge-method is not installed",
          CLAUDE_ROUTES: "weforge@weforge-method is not installed"}),
        ("the Claude Code plugin disabled",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("weforge@")(r).update(enabled=False)),
         {CLAUDE_PLUGIN: "weforge@weforge-method is not enabled"}),
        ("a user-scope Claude Code record beside the managed one",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.append(record("weforge@")(r) | {"scope": "user"})),
         {CLAUDE_PLUGIN: "also installed at user scope"}),
        ("a stale managed Claude Code record beside a current user-scope one",
         lambda base: rewrite(base / "bin/claude-plugins.json", lambda r: r.append(
             record("weforge@")(r) | {"scope": "user"}) or record("weforge@")(r).update(
             version="0123456789ab")),
         {CLAUDE_PLUGIN: f"is installed at 0123456789ab, and the checkout is at {commit[:12]}; "
                         "weforge@weforge-method is also installed at user scope"}),
        ("two managed Claude Code records",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.append(dict(record("weforge@")(r)))),
         {CLAUDE_PLUGIN: "has 2 managed installation records"}),
        ("the Claude Code plugin at user scope only",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("weforge@")(r).update(scope="user")),
         {CLAUDE_PLUGIN: "installed at user scope, not managed"}),
        ("Superpowers absent from Claude Code's user scope",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.remove(record("superpowers@")(r))),
         {CLAUDE_SUPERPOWERS: "superpowers is not installed at user scope"}),
        ("Superpowers in Claude Code missing a contract phrase",
         lambda base: lose_phrase(claude_superpowers(base)),
         {CLAUDE_ROUTES: UNMET}),
        # With CLAUDECODE=1, the route run from the checkout reads Claude Code's
        # plugin registry to find Superpowers, so an absent registry must fail.
        ("Claude Code without a plugin registry",
         lambda base: (base / "home/.claude/plugins/installed_plugins.json").unlink(),
         {CLAUDE_ROUTES: "found no superpowers plugin installed"}),
        ("a Claude Code skill that shares a plugin skill's name",
         lambda base: (base / "home/.claude/skills/ship").mkdir(),
         {CLAUDE_NAMES: "home/.claude/skills/ship"}),
        ("a claude executable that fails",
         lambda base: (base / "bin/claude").write_text("#!/bin/sh\nexit 3\n"),
         {CLAUDE_PLUGIN: "exited 3", CLAUDE_SUPERPOWERS: "exited 3", CLAUDE_ROUTES: "exited 3"}),
        ("a codex executable that fails",
         lambda base: (base / "bin/codex").write_text("#!/bin/sh\nexit 3\n"),
         {CODEX_PLUGIN: "exited 3", CODEX_SUPERPOWERS: "exited 3", CODEX_COPY: "exited 3",
          CODEX_ROUTES: "exited 3"}),
        ("the Codex plugin's copy at another revision",
         lambda base: (codex_copy(base) / "weforge/skills/ship/SKILL.md").write_text("stale\n"),
         {CODEX_COPY: "differs from the checkout in weforge/skills/ship"}),
        ("an extra retired skill in the Codex plugin's copy",
         lambda base: (
             (codex_copy(base) / "weforge/skills/retired").mkdir(),
             (codex_copy(base) / "weforge/skills/retired/SKILL.md").write_text("retired\n")),
         {CODEX_COPY: "differs from the checkout in weforge/skills/retired"}),
        ("a Codex copy with a stale working.md",
         lambda base: (codex_copy(base) / "methodologies/superpowers/working.md").write_text(
             "stale\n"),
         {CODEX_COPY: "differs from the checkout in methodologies"}),
        ("a Codex copy whose routing is stale",
         lambda base: drop_line(codex_copy(base) / "methodologies/superpowers/routes.toml",
                                '"weforge:ship"'),
         {CODEX_COPY: "differs from the checkout in methodologies", CODEX_ROUTES: ROUTED}),
        ("a Codex copy whose route writes to stderr",
         lambda base: (codex_copy(base) / "loader/skills/method/route").write_text(
             (codex_copy(base) / "loader/skills/method/route").read_text()
             + "\nimport sys; sys.stderr.write('warning\\n')\n"),
         {CODEX_COPY: "differs from the checkout in loader", CODEX_ROUTES: "wrote to stderr"}),
        ("the Codex plugin missing",
         lambda base: rewrite(base / "bin/codex-plugins.json", lambda payload: payload[
             "installed"].remove(codex_record(payload, "weforge"))),
         {CODEX_PLUGIN: "weforge@weforge-method is not installed",
          CODEX_COPY: "weforge@weforge-method is not installed",
          CODEX_ROUTES: "weforge@weforge-method is not installed"}),
        ("Superpowers absent from Codex",
         lambda base: rewrite(base / "bin/codex-plugins.json", lambda payload: payload[
             "installed"].remove(codex_record(payload, "superpowers"))),
         {CODEX_SUPERPOWERS: "superpowers is not installed"}),
        ("Superpowers in Codex missing a contract phrase",
         lambda base: lose_phrase(codex_superpowers(base)),
         {CODEX_ROUTES: UNMET}),
        ("a Codex skill that shares a plugin skill's name",
         lambda base: (base / "home/.codex/skills/codex-worker").mkdir(),
         {CODEX_NAMES: "home/.codex/skills/codex-worker"}),
        ("an agents skill that shares a plugin skill's name",
         lambda base: (base / "home/.agents/skills/radicle").mkdir(),
         {CODEX_NAMES: "home/.agents/skills/radicle"}),
    ]


def main():
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary).resolve()
        checkout = root / "checkout"
        checkout.mkdir()
        commit = make_checkout(checkout)

        install(root / "complete", checkout, commit)
        assert run(root / "complete", checkout) == {}, "a complete installation must pass"

        # The environment's Workspace section sits between the header and the routing, and a
        # notice about a broken configuration follows the routing.
        workspace = root / "complete/home/.config/weforge/workspace.toml"
        workspace.parent.mkdir(parents=True)
        workspace.write_text('format_version = 1\nworktrees = "/srv/worktrees"\n')
        assert run(root / "complete", checkout) == {}, \
            "a complete installation with a workspace configuration must pass"
        workspace.write_text("format_version = 2\n")
        assert run(root / "complete", checkout) == {}, \
            "a complete installation with a broken workspace configuration must pass"

        linked = root / "linked-checkout"
        linked.symlink_to(checkout, target_is_directory=True)
        install(root / "linked", linked, commit)
        failures = run(root / "linked", checkout)
        assert failures == {}, f"an installation registered through a symlink must pass: {failures}"

        cases = defects(checkout, commit)
        for index, (label, breakage, expected) in enumerate(cases):
            base = root / f"defect-{index}"
            install(base, checkout, commit)
            breakage(base)
            failures = run(base, checkout)
            assert set(failures) == set(expected), f"{label}: {failures}"
            for thing, problem in expected.items():
                assert problem in failures[thing], f"{label}: {failures[thing]}"

        # The route runs as an argument list, so a space in the checkout's path, or in the
        # path of an installed copy, is harmless.
        spaced = root / "check out"
        spaced.mkdir()
        install(root / "spaced install", spaced, make_checkout(spaced))
        failures = run(root / "spaced install", spaced)
        assert failures == {}, f"paths that hold a space must pass: {failures}"

        # Routing that the checkout cannot read fails both harnesses' route lines.
        (checkout / "methodologies/superpowers/routes.toml").write_bytes(b"\xff")
        install(root / "unreadable", checkout, commit)
        failures = run(root / "unreadable", checkout)
        assert set(failures) == {CLAUDE_ROUTES, CODEX_ROUTES}, failures
    print(f"Validated the installation check against a complete installation and "
          f"{len(cases) + 2} defects")


if __name__ == "__main__":
    main()
