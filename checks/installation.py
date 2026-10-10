#!/usr/bin/env python3
"""Check an environment's installation of WeForge Method.

Run it from the checkout the environment installed from, after every install
and update. It confirms that Claude Code's managed settings declare the
checkout as the marketplace and enable the weforge plugin, that Claude Code has
the plugin at the checkout's revision and Codex has one whose skills and
integration files match the checkout's, that the route in each harness's copy
prints each integration's routing, and that no skill in the user skill
directories shares a name with the plugin's.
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
import tomllib

CHECKOUT = Path(__file__).resolve().parents[1]
ROUTE = Path("loader/skills/method/route")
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


def routes(methodology, copy):
    """The route in an installed copy of the plugin, run in a fixture project, prints the
    header naming the copy's integration directory and the checkout's routing for it."""
    routing = CHECKOUT / "methodologies" / methodology / "routes.toml"
    directory = copy.resolve() / "methodologies" / methodology
    try:
        data = tomllib.loads(routing.read_text(encoding="utf-8"))
        lines = [f"Read now: {directory / data['now']}"]
        lines += [f"When you use {skill}, first read {directory / file}"
                  for skill, file in data["skills"].items()]
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        raise Problem(f"{routing} cannot be read ({error!r})") from None
    route = copy / ROUTE
    with tempfile.TemporaryDirectory() as temporary:
        project = Path(temporary).resolve()
        selection = project / ".weforge/method.toml"
        selection.parent.mkdir()
        selection.write_text(f'methodology = "{methodology}"\n')
        try:
            # Sessions run the route as the skill says, with python3 and the path as one argument.
            result = subprocess.run(["python3", str(route)], capture_output=True, text=True,
                                    timeout=TIMEOUT, cwd=project)
        except (OSError, subprocess.TimeoutExpired) as error:
            raise Problem(f"{route} did not run ({error})") from None
    if result.returncode:
        raise Problem(f"{route} exited {result.returncode}")
    if result.stderr:
        raise Problem(f"{route} wrote to stderr: {result.stderr.splitlines()[0]}")
    header = (f"This project selects WeForge Method's {methodology} integration in "
              f"{selection}. The integration's files are in {directory}.")
    # The environment's Workspace section may precede the routing, and a notice about it follow.
    _, found, tail = result.stdout.partition("\n\n# Reading\n\n")
    body = "\n".join(lines) + "\n"
    if not (result.stdout.startswith(header) and found
            and (tail == body or tail.startswith(body + "\n"))):
        raise Problem(f"{route} printed something other than the header naming {directory} "
                      f"and the {methodology} routing")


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


def claude_routes(methodology, arguments):
    records = [record for record in claude_plugins(arguments.claude, arguments.claude_home)
               if record.get("id") == PLUGIN]
    if not records:
        raise Problem(f"{PLUGIN} is not installed")
    paths = {record.get("installPath") for record in records}
    if not all(isinstance(path, str) for path in paths):
        raise Problem(f"claude plugin list --json gives {PLUGIN} no installPath")
    for path in sorted(paths):
        routes(methodology, Path(path))


def claude_skill_names(arguments):
    shared_names("claude", [arguments.claude_home / "skills"])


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


def codex_copy(arguments):
    return (arguments.codex_home / "plugins/cache" / MARKETPLACE / "weforge"
            / str(codex_plugin(arguments).get("version")))


def codex_cache_is_current(arguments):
    cache = codex_copy(arguments)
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
    if files(cache / "methodologies") != files(CHECKOUT / "methodologies"):
        stale.add("methodologies")
    if stale:
        raise Problem(f"{cache} differs from the checkout in {', '.join(sorted(stale))}")


def codex_routes(methodology, arguments):
    routes(methodology, codex_copy(arguments))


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
                           for path in (CHECKOUT / "methodologies").glob("*/routes.toml"))
    claude = [
        ("Claude Code's managed settings declare the marketplace", claude_declares),
        ("Claude Code's managed settings enable the plugin", claude_enables),
        ("Claude Code has the plugin at the checkout's commit", claude_has_plugin),
        (f"Claude Code has Superpowers {SUPERPOWERS_MAJOR}", claude_has_superpowers),
        ("Claude Code's own skills leave the plugin's names free", claude_skill_names),
    ] + [(f"Claude Code's copy of the plugin routes the {name} integration",
          functools.partial(claude_routes, name)) for name in methodologies]
    codex = [
        ("Codex has the plugin", codex_has_plugin),
        (f"Codex has Superpowers {SUPERPOWERS_MAJOR}", codex_has_superpowers),
        ("Codex's copy of the plugin equals the checkout's", codex_cache_is_current),
        ("Codex's own skills leave the plugin's names free", codex_skill_names),
    ] + [(f"Codex's copy of the plugin routes the {name} integration",
          functools.partial(codex_routes, name)) for name in methodologies]
    things = [(thing, functools.partial(check, arguments)) for thing, check in claude + codex]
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
