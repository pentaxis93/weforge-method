#!/usr/bin/env python3
"""Check an environment's installation of WeForge Method.

Run it from the checkout the environment installed from, after every install
and update. It confirms that Claude Code has the weforge plugin at the
checkout's revision and Codex has one whose skills match the checkout's, that
each registers the checkout's instructions loader in its managed configuration,
once, and that no skill in the user skill directories shares a name with the
plugin's.
It makes no model call, prints one line for each thing it checked and exits
non-zero when any of them fails.
"""
import argparse
import functools
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading

CHECKOUT = Path(__file__).resolve().parents[1]
LOADER = CHECKOUT / "loader/load-instructions"
PLUGIN = "weforge@weforge-method"
MARKETPLACE = "weforge-method"
SUPERPOWERS_MAJOR = "6"
TIMEOUT = 30


class Problem(Exception):
    """What is wrong with one checked thing, worded to follow its name."""


def read_json(path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Problem(f"{path} cannot be read ({error})") from None


def run_json(command, environment):
    """Run a harness command and return the JSON it prints."""
    try:
        result = subprocess.run(command, capture_output=True, text=True, timeout=TIMEOUT,
                                env=os.environ | environment)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise Problem(f"{' '.join(command)} did not run ({error})") from None
    if result.returncode:
        problem = f"{' '.join(command)} exited {result.returncode} {result.stderr.strip()}"
        raise Problem(problem.strip())
    try:
        return json.loads(result.stdout)
    except ValueError:
        raise Problem(f"{' '.join(command)} did not print JSON") from None


def loader_commands(settings):
    """The command of each SessionStart hook that runs a load-instructions, with its group."""
    groups = settings.get("hooks", {}).get("SessionStart", [])
    return [(hook.get("command", ""), group) for group in groups
            for hook in group.get("hooks", []) if "load-instructions" in hook.get("command", "")]


def is_loader(command):
    """Whether a registered command names the checkout's loader by an absolute path."""
    path = Path(command)
    return path.is_absolute() and path.resolve() == LOADER


def not_absolute(commands):
    """The reason to add when the one registered command only lacks an absolute path."""
    relative = len(commands) == 1 and not Path(commands[0]).is_absolute()
    return "; the registered command must be an absolute path" if relative else ""


def plugin_skills(harness):
    """Each skill the plugin supplies, by name, with its directory in the checkout."""
    manifest = read_json(CHECKOUT / f".{harness}-plugin/plugin.json")
    return {definition.parent.name: definition.parent.relative_to(CHECKOUT)
            for directory in manifest["skills"]
            for definition in sorted((CHECKOUT / directory).glob("*/SKILL.md"))}


def shared_names(harness, directories):
    names = plugin_skills(harness)
    shared = sorted(str(entry) for directory in directories if directory.is_dir()
                    for entry in directory.iterdir() if entry.name in names)
    if shared:
        raise Problem(f"the plugin's skill names are also used by {', '.join(shared)}")


def major(version):
    return str(version).split(".")[0]


def files(directory):
    return {path.relative_to(directory): path.read_bytes() for path in sorted(directory.rglob("*"))
            if path.is_file() and "__pycache__" not in path.parts}


def loads(methodology):
    """The loader, run as a harness runs it, prints the header and then the instructions."""
    directory = CHECKOUT / "methodologies" / methodology
    instructions = (directory / "instructions.md").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as temporary:
        project = Path(temporary).resolve()
        selection = project / ".weforge/method.toml"
        selection.parent.mkdir()
        selection.write_text(f'methodology = "{methodology}"\n')
        stdin = json.dumps({"hook_event_name": "SessionStart", "cwd": str(project)})
        try:
            # Both harnesses hand the registered command to a shell.
            result = subprocess.run(str(LOADER), shell=True, input=stdin, capture_output=True,
                                    text=True, timeout=TIMEOUT, cwd=project)
            context = json.loads(result.stdout)["hookSpecificOutput"]["additionalContext"]
        except (OSError, subprocess.TimeoutExpired, ValueError, KeyError, TypeError) as error:
            raise Problem(f"{LOADER} did not print hook output ({error!r})") from None
    header, _, body = context.partition("\n\n")
    # The environment's Workspace section, or a notice about it, may follow the instructions.
    loaded = body == instructions or body.startswith(instructions.rstrip() + "\n\n")
    if str(selection) not in header or f"in {directory}." not in header or not loaded:
        raise Problem(f"{LOADER} printed something other than the header naming {directory} "
                      "and the instructions")


def merge(base, over, whole=False):
    """Combine two managed settings values as Claude Code combines a later file with an earlier."""
    if isinstance(base, dict) and isinstance(over, dict):
        if whole:
            return base | over
        # A later marketplace entry replaces an earlier one of its name whole.
        return base | {key: merge(base[key], value, key == "extraKnownMarketplaces")
                       if key in base else value for key, value in over.items()}
    if isinstance(base, list) and isinstance(over, list):
        return base + [item for item in over if item not in base]
    return over


def claude_managed(arguments):
    """Claude Code's managed settings: managed-settings.json, then each drop-in in name order."""
    drop_ins = (arguments.claude_managed / "managed-settings.d").glob("*.json")
    sources = [arguments.claude_managed / "managed-settings.json"]
    sources += sorted(path for path in drop_ins if not path.name.startswith("."))
    settings = {}
    for source in sources:
        if source.is_file():
            settings = merge(settings, read_json(source))
    return settings


def claude_registers(arguments):
    commands = loader_commands(claude_managed(arguments))
    if not commands:
        raise Problem(f"the managed settings in {arguments.claude_managed} run no loader")
    if not (len(commands) == 1 and is_loader(commands[0][0])):
        raise Problem(f"the managed settings in {arguments.claude_managed} run "
                      f"{', '.join(command for command, _ in commands)}, not {LOADER} alone"
                      f"{not_absolute([command for command, _ in commands])}")
    if commands[0][1].get("matcher"):
        raise Problem("the loader's SessionStart group has a matcher")


def claude_declares(arguments):
    declared = claude_managed(arguments).get("extraKnownMarketplaces", {}).get(MARKETPLACE, {})
    expected = {"source": "directory", "path": str(CHECKOUT)}
    source = declared.get("source")
    if isinstance(source, dict) and isinstance(source.get("path"), str):
        source = source | {"path": str(Path(source["path"]).resolve())}
    if source != expected:
        raise Problem(f"the managed settings in {arguments.claude_managed} declare "
                      f"{declared.get('source')}, not the directory {CHECKOUT}")


def claude_enables(arguments):
    if claude_managed(arguments).get("enabledPlugins", {}).get(PLUGIN) is not True:
        raise Problem(f"the managed settings in {arguments.claude_managed} do not enable {PLUGIN}")


@functools.cache
def claude_plugins(claude, home):
    records = run_json([claude, "plugin", "list", "--json"], {"CLAUDE_CONFIG_DIR": str(home)})
    if not isinstance(records, list):
        raise Problem("claude plugin list --json did not print a list")
    # A record with a projectPath belongs to one project's own installation.
    return [record for record in records
            if isinstance(record, dict) and "projectPath" not in record]


def claude_has_plugin(arguments):
    try:
        commit = subprocess.run(["git", "-C", str(CHECKOUT), "rev-parse", "HEAD"], check=True,
                                capture_output=True, text=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        raise Problem(f"{CHECKOUT} is not a Git checkout") from None
    records = [record for record in claude_plugins(arguments.claude, arguments.claude_home)
               if record.get("id") == PLUGIN]
    if not records:
        raise Problem(f"{PLUGIN} is not installed")
    if not any(record.get("enabled") is True for record in records):
        raise Problem(f"{PLUGIN} is not enabled")
    versions = sorted({str(record.get("version")) for record in records})
    if versions != [commit[:12]]:
        raise Problem(f"{PLUGIN} is installed at {', '.join(versions)}, and the checkout is at "
                      f"{commit[:12]}")


def claude_has_superpowers(arguments):
    versions = sorted(str(record.get("version"))
                      for record in claude_plugins(arguments.claude, arguments.claude_home)
                      if str(record.get("id", "")).startswith("superpowers@")
                      and record.get("scope") == "user")
    if not versions:
        raise Problem("superpowers is not installed at user scope")
    if any(major(version) != SUPERPOWERS_MAJOR for version in versions):
        raise Problem(f"superpowers is installed at {', '.join(versions)}, not major version "
                      f"{SUPERPOWERS_MAJOR}")


def claude_user_settings(arguments):
    settings = arguments.claude_home / "settings.json"
    if settings.exists():
        commands = [command for command, _ in loader_commands(read_json(settings))]
        if commands:
            raise Problem(f"{settings} also runs {', '.join(commands)}")


def claude_skill_names(arguments):
    shared_names("claude", [arguments.claude_home / "skills"])


@functools.cache
def codex_hooks(codex, home):
    """Every hook Codex reports for a temporary project, from hooks/list of codex app-server."""
    with tempfile.TemporaryDirectory() as project:
        messages = [
            {"id": 1, "method": "initialize",
             "params": {"clientInfo": {"name": "weforge-installation-check",
                                       "title": "WeForge Method installation check",
                                       "version": "1"}}},
            {"method": "initialized"},
            {"id": 2, "method": "hooks/list", "params": {"cwds": [project]}},
        ]
        command = [codex, "app-server"]
        try:
            server = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                      stderr=subprocess.DEVNULL, text=True,
                                      env=os.environ | {"CODEX_HOME": str(home)})
        except OSError as error:
            raise Problem(f"{' '.join(command)} did not run ({error})") from None
        timer = threading.Timer(TIMEOUT, server.kill)
        timer.start()
        reply = None
        try:
            # The server stops at the end of its input, so the input stays open until it answers.
            server.stdin.write("".join(json.dumps(message) + "\n" for message in messages))
            server.stdin.flush()
            for line in server.stdout:
                try:
                    message = json.loads(line)
                except ValueError:
                    continue
                if isinstance(message, dict) and message.get("id") == 2:
                    reply = message
                    break
        except OSError:
            pass
        finally:
            timer.cancel()
            server.kill()
            for stream in (server.stdin, server.stdout):
                try:
                    stream.close()
                except OSError:
                    pass
            server.wait()
    if reply is None:
        raise Problem(f"{' '.join(command)} ended without answering hooks/list")
    try:
        errors = [error for entry in reply["result"]["data"] for error in entry.get("errors", [])]
        if errors:
            raise Problem(f"hooks/list reported errors: {errors}")
        return [hook for entry in reply["result"]["data"] for hook in entry["hooks"]]
    except (KeyError, TypeError):
        raise Problem(f"{' '.join(command)} answered hooks/list with {reply}") from None


def codex_runs_loader(arguments):
    loaders = [hook for hook in codex_hooks(arguments.codex, arguments.codex_home)
               if "load-instructions" in str(hook.get("command"))]
    if not loaders:
        raise Problem("Codex reports no hook that runs a loader")
    if not (len(loaders) == 1 and is_loader(loaders[0].get("command", ""))):
        commands = [str(hook.get("command")) for hook in loaders]
        raise Problem(f"Codex runs {', '.join(commands)}, not {LOADER} alone{not_absolute(commands)}")
    hook = loaders[0]
    if hook.get("enabled") is not True:
        raise Problem("the loader's hook is not enabled")
    if hook.get("eventName") != "sessionStart" or hook.get("matcher"):
        raise Problem(f"the loader's hook is {hook.get('eventName')} with matcher "
                      f"{hook.get('matcher')}, not sessionStart without one")
    if hook.get("trustStatus") != "managed":
        raise Problem(f"the loader's hook has trustStatus {hook.get('trustStatus')}, not managed")


def codex_trusts(arguments):
    untrusted = [str(hook.get("key")) for hook in codex_hooks(arguments.codex, arguments.codex_home)
                 if hook.get("trustStatus") == "untrusted"]
    if untrusted:
        raise Problem(f"Codex reports untrusted hooks: {', '.join(untrusted)}")


@functools.cache
def codex_plugins(codex, home):
    payload = run_json([codex, "plugin", "list", "--json"], {"CODEX_HOME": str(home)})
    installed = payload.get("installed") if isinstance(payload, dict) else None
    if not isinstance(installed, list):
        raise Problem("codex plugin list --json did not print its installed plugins")
    return [record for record in installed
            if isinstance(record, dict) and record.get("installed") is True]


def codex_plugin(arguments):
    records = [record for record in codex_plugins(arguments.codex, arguments.codex_home)
               if record.get("pluginId") == PLUGIN]
    if not records:
        raise Problem(f"{PLUGIN} is not installed")
    if records[0].get("enabled") is not True:
        raise Problem(f"{PLUGIN} is not enabled")
    return records[0]


def codex_has_plugin(arguments):
    codex_plugin(arguments)


def codex_has_superpowers(arguments):
    records = [record for record in codex_plugins(arguments.codex, arguments.codex_home)
               if record.get("name") == "superpowers"]
    if not records:
        raise Problem("superpowers is not installed")
    for record in records:
        installed = (arguments.codex_home / "plugins/cache" / str(record.get("marketplaceName"))
                     / "superpowers" / str(record.get("version")))
        manifest = read_json(installed / ".codex-plugin/plugin.json")
        if major(manifest.get("version")) != SUPERPOWERS_MAJOR:
            raise Problem(f"the installed superpowers manifest gives version "
                          f"{manifest.get('version')}, not major version {SUPERPOWERS_MAJOR}")


def codex_cache_is_current(arguments):
    cache = (arguments.codex_home / "plugins/cache" / MARKETPLACE / "weforge"
             / str(codex_plugin(arguments).get("version")))
    manifest = read_json(CHECKOUT / ".codex-plugin/plugin.json")
    stale = set()
    for directory in manifest["skills"]:
        checkout_skills = {definition.parent.relative_to(CHECKOUT)
                           for definition in (CHECKOUT / directory).glob("*/SKILL.md")}
        cached_skills = {definition.parent.relative_to(cache)
                         for definition in (cache / directory).glob("*/SKILL.md")}
        stale.update(str(skill) for skill in checkout_skills ^ cached_skills)
        stale.update(str(skill) for skill in checkout_skills & cached_skills
                     if files(cache / skill) != files(CHECKOUT / skill))
    if stale:
        raise Problem(f"{cache} differs from the checkout in {', '.join(sorted(stale))}")


def codex_skill_names(arguments):
    shared_names("codex", [arguments.codex_home / "skills", arguments.agents_home / "skills"])


def options():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--claude-managed", type=Path, default=Path("/etc/claude-code"),
                        help="directory of Claude Code's managed settings (default: %(default)s)")
    claude_home = os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude"
    codex_home = os.environ.get("CODEX_HOME") or Path.home() / ".codex"
    parser.add_argument("--claude-home", type=Path, default=Path(claude_home),
                        help="Claude Code's configuration directory (default: %(default)s)")
    parser.add_argument("--codex-home", type=Path, default=Path(codex_home),
                        help="Codex's home (default: %(default)s)")
    parser.add_argument("--agents-home", type=Path, default=Path.home() / ".agents",
                        help="directory whose skills/ Codex also reads (default: %(default)s)")
    parser.add_argument("--claude", default="claude", help="the claude executable")
    parser.add_argument("--codex", default="codex", help="the codex executable")
    return parser.parse_args()


def main():
    arguments = options()
    methodologies = sorted(path.parent.name
                           for path in (CHECKOUT / "methodologies").glob("*/instructions.md"))
    things = [(f"the loader loads the {name} instructions from the checkout",
               functools.partial(loads, name)) for name in methodologies]
    things += [(thing, functools.partial(check, arguments)) for thing, check in (
        ("Claude Code's managed settings run the checkout's loader", claude_registers),
        ("Claude Code's managed settings declare the marketplace", claude_declares),
        ("Claude Code's managed settings enable the plugin", claude_enables),
        ("Claude Code has the plugin at the checkout's commit", claude_has_plugin),
        (f"Claude Code has Superpowers {SUPERPOWERS_MAJOR}", claude_has_superpowers),
        ("Claude Code's user settings run no loader", claude_user_settings),
        ("Claude Code's own skills leave the plugin's names free", claude_skill_names),
        ("Codex runs the checkout's loader as a managed hook", codex_runs_loader),
        ("Codex has no untrusted hook", codex_trusts),
        ("Codex has the plugin", codex_has_plugin),
        (f"Codex has Superpowers {SUPERPOWERS_MAJOR}", codex_has_superpowers),
        ("Codex's copy of the plugin's skills equals the checkout's", codex_cache_is_current),
        ("Codex's own skills leave the plugin's names free", codex_skill_names),
    )]
    failed = False
    for thing, check in things:
        try:
            check()
        except Exception as error:
            failed = True
            problem = error if isinstance(error, Problem) else f"{type(error).__name__}: {error}"
            print(f"FAIL: {thing}: {problem}")
        else:
            print(f"ok: {thing}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
