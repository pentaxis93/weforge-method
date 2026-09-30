#!/usr/bin/env python3
"""Run the installation check against disposable installations with stand-in harnesses.

The stand-in claude and codex executables answer with canned replies in the shapes
the real ones gave on 2026-09-30 (Claude Code 2.1.285, Codex CLI 0.159.2).
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CLAUDE = '''#!/usr/bin/env python3
import sys
from pathlib import Path
if sys.argv[1:] != ["plugin", "list", "--json"]:
    sys.exit(f"stand-in claude: unexpected arguments {sys.argv[1:]}")
sys.stdout.write(Path(__file__).with_name("claude-plugins.json").read_text())
'''
CODEX = '''#!/usr/bin/env python3
import json
import sys
from pathlib import Path
here = Path(__file__).parent
if sys.argv[1:] == ["plugin", "list", "--json"]:
    sys.stdout.write((here / "codex-plugins.json").read_text())
elif sys.argv[1:] == ["app-server"]:
    for line in sys.stdin:
        message = json.loads(line)
        if message.get("method") == "initialize":
            print(json.dumps({"id": message["id"], "result": {"userAgent": "stand-in"}}), flush=True)
            print(json.dumps({"method": "remoteControl/status/changed", "params": {}}), flush=True)
        elif message.get("method") == "hooks/list":
            hooks = json.loads((here / "codex-hooks.json").read_text())
            errors = json.loads((here / "codex-hook-errors.json").read_text())
            data = [{"cwd": cwd, "hooks": hooks, "warnings": [], "errors": errors}
                    for cwd in message["params"]["cwds"]]
            print(json.dumps({"id": message["id"], "result": {"data": data}}), flush=True)
else:
    sys.exit(f"stand-in codex: unexpected arguments {sys.argv[1:]}")
'''
LOADS = "the loader loads the superpowers instructions from the checkout"
CLAUDE_REGISTERS = "Claude Code's managed settings run the checkout's loader"
CLAUDE_DECLARES = "Claude Code's managed settings declare the marketplace"
CLAUDE_ENABLES = "Claude Code's managed settings enable the plugin"
CLAUDE_PLUGIN = "Claude Code has the plugin at the checkout's commit"
CLAUDE_SUPERPOWERS = "Claude Code has Superpowers 6"
CLAUDE_USER = "Claude Code's user settings run no loader"
CLAUDE_NAMES = "Claude Code's own skills leave the plugin's names free"
CODEX_LOADER = "Codex runs the checkout's loader as a managed hook"
CODEX_TRUST = "Codex has no untrusted hook"
CODEX_PLUGIN = "Codex has the plugin"
CODEX_SUPERPOWERS = "Codex has Superpowers 6"
CODEX_COPY = "Codex's copy of the plugin's skills equals the checkout's"
CODEX_NAMES = "Codex's own skills leave the plugin's names free"
THINGS = [LOADS, CLAUDE_REGISTERS, CLAUDE_DECLARES, CLAUDE_ENABLES, CLAUDE_PLUGIN,
          CLAUDE_SUPERPOWERS, CLAUDE_USER, CLAUDE_NAMES, CODEX_LOADER, CODEX_TRUST, CODEX_PLUGIN,
          CODEX_SUPERPOWERS, CODEX_COPY, CODEX_NAMES]


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def rewrite(path, change):
    value = json.loads(path.read_text())
    change(value)
    write_json(path, value)


def hook(command, **fields):
    """A hook as Codex's hooks/list reports it; the default is the managed loader hook."""
    return {"key": "/etc/codex/requirements.toml:session_start:0:0", "eventName": "sessionStart",
            "handlerType": "command", "command": command, "async": False, "matcher": None,
            "timeoutSec": 10, "statusMessage": None, "additionalContextLimit": None,
            "sourcePath": "/etc/codex/requirements.toml", "source": "system", "pluginId": None,
            "displayOrder": 0, "enabled": True, "isManaged": True,
            "currentHash": "sha256:0", "trustStatus": "managed"} | fields


def user_hook(command, event="sessionStart", trust="trusted"):
    return hook(command, key=f"/home/.codex/hooks.json:{event}:0:0", eventName=event,
                sourcePath="/home/.codex/hooks.json", source="user", isManaged=False,
                trustStatus=trust)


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


def install(base, checkout, commit):
    """Lay out a complete installation of the checkout under base."""
    loader = str(checkout / "loader/load-instructions")
    write_json(base / "etc/claude-code/managed-settings.d/weforge-method.json", {
        "hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": loader, "timeout": 10}]}]},
        "extraKnownMarketplaces": {
            "weforge-method": {"source": {"source": "directory", "path": str(checkout)}}},
        "enabledPlugins": {"weforge@weforge-method": True}})
    # Settings, hooks and skills of other tools stand beside the installation. The drop-in's
    # marketplace entry replaces the earlier one whole, and a hidden drop-in is not read.
    write_json(base / "etc/claude-code/managed-settings.json", {
        "hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "/opt/other/managed"}]}]},
        "extraKnownMarketplaces": {
            "weforge-method": {"source": {"source": "github", "repo": "example/other"}}},
        "enabledPlugins": {"other@example": True}})
    write_json(base / "etc/claude-code/managed-settings.d/.hidden.json", {
        "hooks": {"SessionStart": [{"hooks": [{"type": "command",
                                               "command": "/opt/hidden/load-instructions"}]}]}})
    write_json(base / "home/.claude/settings.json", {
        "hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "/opt/other/hook"}]}]},
        "enabledPlugins": {"superpowers@claude-plugins-official": True}})
    for skills in (".claude/skills", ".codex/skills", ".agents/skills"):
        (base / "home" / skills / "other-skill").mkdir(parents=True)
    cache = base / "home/.codex/plugins/cache"
    shutil.copytree(checkout, cache / "weforge-method/weforge/local",
                    ignore=shutil.ignore_patterns(".git"))
    write_json(cache / "openai-curated-remote/superpowers/6.4.2/.codex-plugin/plugin.json",
               {"name": "superpowers", "version": "6.4.2", "skills": "./skills/"})
    write_json(base / "bin/claude-plugins.json", [
        # Another project's own installations are not this environment's.
        {"id": "superpowers@claude-plugins-official", "version": "5.0.0", "scope": "project",
         "enabled": True, "installPath": "/cache/superpowers/5.0.0", "projectPath": "/elsewhere"},
        {"id": "weforge@weforge-method", "version": "0123456789ab", "scope": "project",
         "enabled": True, "installPath": "/cache/weforge/0123456789ab", "projectPath": "/elsewhere"},
        {"id": "superpowers@claude-plugins-official", "version": "6.4.1", "scope": "user",
         "enabled": True, "installPath": "/cache/superpowers/6.4.1"},
        {"id": "weforge@weforge-method", "version": commit[:12], "scope": "user", "enabled": True,
         "installPath": f"/cache/weforge-method/weforge/{commit[:12]}"}])
    write_json(base / "bin/codex-plugins.json", {"installed": [
        {"pluginId": "superpowers@openai-curated-remote", "name": "superpowers",
         "marketplaceName": "openai-curated-remote", "version": "6.4.2", "installed": True,
         "enabled": True},
        {"pluginId": "weforge@weforge-method", "name": "weforge",
         "marketplaceName": "weforge-method", "version": "local", "installed": True,
         "enabled": True, "source": {"source": "local", "path": str(checkout)}}],
        "available": []})
    write_json(base / "bin/codex-hooks.json",
               [hook(loader), user_hook("/opt/other/hook"), user_hook("/opt/other/stop", "stop")])
    write_json(base / "bin/codex-hook-errors.json", [])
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


def defects(checkout):
    """Each defect the check exists to catch: what breaks it, and what the check then reports."""
    loader = str(checkout / "loader/load-instructions")
    elsewhere = "/opt/elsewhere/loader/load-instructions"
    managed = Path("etc/claude-code/managed-settings.d/weforge-method.json")
    codex_hooks = Path("bin/codex-hooks.json")

    def group(settings):
        return settings["hooks"]["SessionStart"][0]

    def record(plugin):
        return lambda records: next(r for r in records if r["id"].startswith(plugin)
                                    and "projectPath" not in r)

    def codex_record(payload, name):
        return next(r for r in payload["installed"] if r["name"] == name)

    return [
        ("no Claude Code registration", lambda base: (base / managed).unlink(),
         {CLAUDE_REGISTERS: "run no loader", CLAUDE_DECLARES: "not the directory",
          CLAUDE_ENABLES: "do not enable weforge@weforge-method"}),
        ("a Claude Code registration pointing elsewhere",
         lambda base: rewrite(base / managed,
                              lambda s: group(s)["hooks"][0].update(command=elsewhere)),
         {CLAUDE_REGISTERS: f"run {elsewhere}, not {loader} alone"}),
        ("a Claude Code registration by a relative path",
         lambda base: rewrite(base / managed,
                              lambda s: group(s)["hooks"][0].update(command="loader/load-instructions")),
         {CLAUDE_REGISTERS: f"run loader/load-instructions, not {loader} alone; "
                            "the registered command must be an absolute path"}),
        ("a Claude Code registration with a matcher",
         lambda base: rewrite(base / managed, lambda s: group(s).update(matcher="startup")),
         {CLAUDE_REGISTERS: "has a matcher"}),
        ("a second Claude Code loader hook in the managed settings",
         lambda base: rewrite(base / "etc/claude-code/managed-settings.json",
                              lambda s: group(s)["hooks"].append({"type": "command", "command": elsewhere})),
         {CLAUDE_REGISTERS: f"run {elsewhere}, {loader}, not {loader} alone"}),
        ("a second Claude Code loader hook in the user settings",
         lambda base: rewrite(base / "home/.claude/settings.json",
                              lambda s: group(s)["hooks"].append(
                                  {"type": "command", "command": "/home/user/load-instructions"})),
         {CLAUDE_USER: "also runs /home/user/load-instructions"}),
        ("Claude Code user settings that are not JSON",
         lambda base: (base / "home/.claude/settings.json").write_text("not json"),
         {CLAUDE_USER: "settings.json cannot be read"}),
        ("a Claude Code marketplace declared elsewhere",
         lambda base: rewrite(base / managed, lambda s: s["extraKnownMarketplaces"][
             "weforge-method"]["source"].update(path="/opt/elsewhere")),
         {CLAUDE_DECLARES: "not the directory"}),
        ("the Claude Code plugin at another commit",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("weforge@")(r).update(version="0123456789ab")),
         {CLAUDE_PLUGIN: "is installed at 0123456789ab, and the checkout is at"}),
        ("the Claude Code plugin missing",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.remove(record("weforge@")(r))),
         {CLAUDE_PLUGIN: "weforge@weforge-method is not installed"}),
        ("the Claude Code plugin disabled",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("weforge@")(r).update(enabled=False)),
         {CLAUDE_PLUGIN: "weforge@weforge-method is not enabled"}),
        ("Superpowers absent from Claude Code's user scope",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: r.remove(record("superpowers@")(r))),
         {CLAUDE_SUPERPOWERS: "superpowers is not installed at user scope"}),
        ("Superpowers at another major version in Claude Code",
         lambda base: rewrite(base / "bin/claude-plugins.json",
                              lambda r: record("superpowers@")(r).update(version="7.0.0")),
         {CLAUDE_SUPERPOWERS: "installed at 7.0.0, not major version 6"}),
        ("a Claude Code skill that shares a plugin skill's name",
         lambda base: (base / "home/.claude/skills/ship").mkdir(),
         {CLAUDE_NAMES: "home/.claude/skills/ship"}),
        ("a claude executable that fails",
         lambda base: (base / "bin/claude").write_text("#!/bin/sh\nexit 3\n"),
         {CLAUDE_PLUGIN: "exited 3", CLAUDE_SUPERPOWERS: "exited 3"}),
        ("no Codex registration",
         lambda base: rewrite(base / codex_hooks, lambda hooks: hooks.pop(0)),
         {CODEX_LOADER: "reports no hook that runs a loader"}),
        ("a Codex registration pointing elsewhere",
         lambda base: rewrite(base / codex_hooks, lambda hooks: hooks[0].update(command=elsewhere)),
         {CODEX_LOADER: f"runs {elsewhere}, not {loader} alone"}),
        ("a Codex registration by a relative path",
         lambda base: rewrite(base / codex_hooks,
                              lambda hooks: hooks[0].update(command="loader/load-instructions")),
         {CODEX_LOADER: f"runs loader/load-instructions, not {loader} alone; "
                        "the registered command must be an absolute path"}),
        ("a disabled managed Codex loader hook",
         lambda base: rewrite(base / codex_hooks, lambda hooks: hooks[0].update(enabled=False)),
         {CODEX_LOADER: "the loader's hook is not enabled"}),
        ("a partial Codex hooks/list reply with a hook-loading error",
         lambda base: write_json(base / "bin/codex-hook-errors.json", ["cannot load user hooks"]),
         {CODEX_LOADER: "hooks/list reported errors: ['cannot load user hooks']",
          CODEX_TRUST: "hooks/list reported errors: ['cannot load user hooks']"}),
        ("an untrusted Codex loader hook",
         lambda base: rewrite(base / codex_hooks, lambda hooks: hooks.__setitem__(
             0, user_hook(loader, trust="untrusted"))),
         {CODEX_LOADER: "has trustStatus untrusted, not managed",
          CODEX_TRUST: "hooks.json:sessionStart:0:0"}),
        ("an untrusted Codex hook of another tool",
         lambda base: rewrite(base / codex_hooks, lambda hooks: hooks[2].update(trustStatus="untrusted")),
         {CODEX_TRUST: "hooks.json:stop:0:0"}),
        ("a second Codex loader hook",
         lambda base: rewrite(base / codex_hooks, lambda hooks: hooks.append(
             user_hook("/home/user/load-instructions"))),
         {CODEX_LOADER: f"runs {loader}, /home/user/load-instructions, not {loader} alone"}),
        ("a codex executable that fails",
         lambda base: (base / "bin/codex").write_text("#!/bin/sh\nexit 3\n"),
         {CODEX_LOADER: "ended without answering hooks/list",
          CODEX_TRUST: "ended without answering hooks/list",
          CODEX_PLUGIN: "exited 3", CODEX_SUPERPOWERS: "exited 3", CODEX_COPY: "exited 3"}),
        ("the Codex plugin's copy at another revision",
         lambda base: (base / "home/.codex/plugins/cache/weforge-method/weforge/local"
                       / "weforge/skills/ship/SKILL.md").write_text("stale\n"),
         {CODEX_COPY: "differs from the checkout in weforge/skills/ship"}),
        ("an extra retired skill in the Codex plugin's copy",
         lambda base: (
             (base / "home/.codex/plugins/cache/weforge-method/weforge/local"
              / "weforge/skills/retired").mkdir(),
             (base / "home/.codex/plugins/cache/weforge-method/weforge/local"
              / "weforge/skills/retired/SKILL.md").write_text("retired\n")),
         {CODEX_COPY: "differs from the checkout in weforge/skills/retired"}),
        ("the Codex plugin missing",
         lambda base: rewrite(base / "bin/codex-plugins.json", lambda payload: payload[
             "installed"].remove(codex_record(payload, "weforge"))),
         {CODEX_PLUGIN: "weforge@weforge-method is not installed",
          CODEX_COPY: "weforge@weforge-method is not installed"}),
        ("Superpowers absent from Codex",
         lambda base: rewrite(base / "bin/codex-plugins.json", lambda payload: payload[
             "installed"].remove(codex_record(payload, "superpowers"))),
         {CODEX_SUPERPOWERS: "superpowers is not installed"}),
        ("Superpowers at another major version in Codex",
         lambda base: rewrite(base / "home/.codex/plugins/cache/openai-curated-remote/superpowers"
                              / "6.4.2/.codex-plugin/plugin.json",
                              lambda manifest: manifest.update(version="7.0.0")),
         {CODEX_SUPERPOWERS: "gives version 7.0.0, not major version 6"}),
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

        # The environment's workspace configuration adds its section after the instructions.
        workspace = root / "complete/home/.config/weforge/workspace.toml"
        workspace.parent.mkdir(parents=True)
        workspace.write_text('format_version = 1\nworktrees = "/srv/worktrees"\n')
        assert run(root / "complete", checkout) == {}, \
            "a complete installation with a workspace configuration must pass"

        linked = root / "linked-checkout"
        linked.symlink_to(checkout, target_is_directory=True)
        install(root / "linked", linked, commit)
        failures = run(root / "linked", checkout)
        assert failures == {}, f"an installation registered through a symlink must pass: {failures}"

        cases = defects(checkout)
        for index, (label, breakage, expected) in enumerate(cases):
            base = root / f"defect-{index}"
            install(base, checkout, commit)
            breakage(base)
            failures = run(base, checkout)
            assert set(failures) == set(expected), f"{label}: {failures}"
            for thing, problem in expected.items():
                assert problem in failures[thing], f"{label}: {failures[thing]}"

        # Both harnesses hand the hook's command to a shell, which splits a path at a space.
        spaced = root / "check out"
        spaced.mkdir()
        install(root / "spaced", spaced, make_checkout(spaced))
        failures = run(root / "spaced", spaced)
        assert set(failures) == {LOADS} and "did not print hook output" in failures[LOADS], failures

        # The loader is run where it stands: instructions it cannot read fail the check.
        (checkout / "methodologies/superpowers/instructions.md").write_bytes(b"\xff")
        install(root / "unreadable", checkout, commit)
        failures = run(root / "unreadable", checkout)
        assert set(failures) == {LOADS}, failures
    print(f"Validated the installation check against a complete installation and "
          f"{len(cases) + 2} defects")


if __name__ == "__main__":
    main()
