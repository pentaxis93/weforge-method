"""Hold the built factory to its layout, and start every check it ships as Gas
City starts a step's check.

Run by `checks.x86_64-linux.factory`. The arguments are the factory, the
programs' package, the definition's version and revision, the unit's source, the
starter's source, a requirements document the artifact gate accepts, sh by store path, and a
directory to work in.
"""

import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib

FACTORY, PROGRAMS = (pathlib.Path(arg) for arg in sys.argv[1:3])
VERSION, REVISION = sys.argv[3:5]
UNIT_SOURCE, STARTER_SOURCE, REQUIREMENTS = (pathlib.Path(arg) for arg in sys.argv[5:8])
SHELL = sys.argv[8]
ROOT = pathlib.Path(sys.argv[9])

PACKS = ["bd", "core", "gascity", "superpowers", "weforge-method", "weforge-superpowers"]


def fail(message):
    raise SystemExit(f"factory check: {message}")


def expect(actual, wanted, what):
    if actual != wanted:
        fail(f"{what}: got {actual!r}, wanted {wanted!r}")


def names(directory):
    return sorted(entry.name for entry in directory.iterdir())


def layout():
    expect(
        names(FACTORY),
        ["bin", "defaults", "libexec", "packs", "share", "template", "weforge.example.toml"],
        "the factory's top level",
    )
    expect(names(FACTORY / "packs"), PACKS, "packs/")
    for pack in PACKS:
        if not (FACTORY / "packs" / pack / "pack.toml").is_file():
            fail(f"packs/{pack} holds no pack.toml")
    if not (FACTORY / "packs/gascity/roles/pack.toml").is_file():
        fail("packs/gascity holds no roles pack")
    expect(names(FACTORY / "template"), ["claude", "codex"], "template/")
    expect(names(FACTORY / "defaults"), ["city.toml", "claude.toml", "codex.toml"], "defaults/")
    expect(
        names(FACTORY / "share/weforge-factory"),
        ["manifest.toml", "release.toml"],
        "share/weforge-factory/",
    )
    expect(names(FACTORY / "share/systemd/user"), ["weforge-factory.service"], "the units")
    expect(
        names(FACTORY / "libexec"),
        ["weforge-factory-stop", "weforge-supervisor"],
        "libexec/",
    )
    tomllib.loads((FACTORY / "weforge.example.toml").read_text())
    tomllib.loads((FACTORY / "share/weforge-factory/manifest.toml").read_text())

    starter = FACTORY / "libexec/weforge-supervisor"
    if not os.access(starter, os.X_OK):
        fail("the starter is not executable")
    text = starter.read_text()
    expect(text.splitlines()[0], f"#!{SHELL}", "the starter's first line")
    left = re.findall(r"@[a-z_]+@", text)
    if left:
        fail(f"the starter keeps {left}")


def stop():
    """The program that stops a city's account is built whole and sound."""
    path = FACTORY / "libexec/weforge-factory-stop"
    if not os.access(path, os.X_OK):
        fail("the stop program is not executable")
    text = path.read_text()
    expect(text.splitlines()[0], f"#!{SHELL}", "the stop program's first line")
    left = re.findall(r"@[a-z_]+@", text)
    if left:
        fail(f"the stop program keeps {left}")
    for name in ["systemctl", "gc", "tmux", "python"]:
        [named] = re.findall(rf"^{name}='(.*)'$", text, re.MULTILINE)
        if not (named.startswith("/nix/store/") and os.access(named, os.X_OK)):
            fail(f"the stop program's {name} is {named!r}")
    result = subprocess.run(["shellcheck", path], capture_output=True, text=True)
    if result.returncode != 0:
        fail(f"shellcheck of the stop program:\n{result.stdout}{result.stderr}")


def tools():
    present = set(names(FACTORY / "bin"))
    wanted = """gc bd dolt claude codex agy gh rad radicle-node git-remote-rad git jq
        tmux bash sh env cat cp find xargs diff grep sed awk curl flock setsid
        mktemp ps pgrep lsof""".split()
    programs = set(names(PROGRAMS / "bin"))
    if "weforge-pin" not in programs:
        fail("the programs' package lacks weforge-pin")
    wanted += sorted(programs - {"weforge-pin"})
    missing = [name for name in wanted if name not in present]
    if missing:
        fail(f"bin/ lacks {missing}")
    runtimes = sorted(
        name
        for name in present
        if re.fullmatch(r"(python|node|cargo|rustc|go)([0-9.-].*)?", name)
    )
    if runtimes:
        fail(f"bin/ holds a language runtime: {runtimes}")
    if "weforge-pin" in present:
        fail("bin/ holds weforge-pin")
    wrapped = present & set(
        "chfn chsh login mount newgrp passwd sg su sudo umount wall write".split()
    )
    if wrapped:
        fail(f"bin/ holds what NixOS wraps setuid: {sorted(wrapped)}")
    for name in present:
        if not (FACTORY / "bin" / name).exists():
            fail(f"bin/{name} is a dangling link")


def release():
    facts = tomllib.loads((FACTORY / "share/weforge-factory/release.toml").read_text())
    expect(
        sorted(facts),
        [
            "gascity",
            "gascity_packs",
            "gc",
            "python",
            "revision",
            "starter",
            "unit",
            "version",
            "wrapper",
        ],
        "release.toml's fields",
    )
    expect(facts["version"], VERSION, "release.toml's version")
    expect(facts["revision"], REVISION, "release.toml's revision")
    if not re.fullmatch(r"[0-9a-f]{40}", facts["gascity_packs"]):
        fail(f"release.toml's gascity_packs is {facts['gascity_packs']!r}")
    gc = pathlib.Path(facts["gc"]) / "bin/gc"
    if not os.access(gc, os.X_OK):
        fail(f"release.toml's gc holds no bin/gc: {facts['gc']}")
    unit = (FACTORY / "share/systemd/user/weforge-factory.service").read_bytes()
    expect(facts["unit"], hashlib.sha256(unit).hexdigest(), "release.toml's unit")
    python = pathlib.Path(facts["python"]) / "bin/python3"
    if not os.access(python, os.X_OK):
        fail(f"release.toml's python holds no bin/python3: {facts['python']}")
    if not re.fullmatch(r"[0-9a-f]{64}", facts["wrapper"]):
        fail(f"release.toml's wrapper is {facts['wrapper']!r}")
    expect(
        facts["starter"],
        hashlib.sha256(STARTER_SOURCE.read_bytes()).hexdigest(),
        "release.toml's starter",
    )
    reported = subprocess.run(
        [FACTORY / "bin/gc", "version"],
        env={"HOME": str(ROOT), "GC_HOME": str(ROOT / "gc-home"), "PATH": "/nowhere"},
        capture_output=True,
        text=True,
        check=True,
    ).stdout.splitlines()
    expect(
        reported,
        [facts["gascity"], f"weforge-factory {VERSION} {REVISION}"],
        "gc version",
    )


def unit():
    path = FACTORY / "share/systemd/user/weforge-factory.service"
    expect(path.read_text(), UNIT_SOURCE.read_text(), "the shipped unit")
    lines = path.read_text().splitlines()
    for setting in [
        "ExecStart=%h/.local/state/nix/profiles/weforge-factory/libexec/weforge-supervisor",
        "Type=notify",
        "NotifyAccess=main",
        "WatchdogSec=10min",
        "WatchdogSignal=SIGTERM",
        "Restart=always",
        "RestartSec=5s",
        "RestartPreventExitStatus=3",
        "KillMode=process",
        "OOMPolicy=continue",
        "Environment=GC_SUPERVISOR_LOG_TEE=0",
        "Environment=GC_SUPERVISOR_PRESERVE_SESSIONS_ON_SIGNAL=1",
        "Environment=GC_DISABLE_USAGE_METRICS=1",
        "Environment=DO_NOT_TRACK=1",
        "Environment=DOLT_DISABLE_EVENT_FLUSH=1",
        "WantedBy=default.target",
    ]:
        if setting not in lines:
            fail(f"the unit lacks {setting}")
    if path.name.startswith("gascity-supervisor"):
        fail("gc takes a unit of that name for its own")

    # The unit parses, read as the account would have it: the profile is at
    # its path, so that ExecStart names a file.
    home = ROOT / "unit-home"
    profiles = home / ".local/state/nix/profiles"
    runtime = ROOT / "unit-runtime"
    profiles.mkdir(parents=True)
    runtime.mkdir(mode=0o700)
    (profiles / "weforge-factory").symlink_to(FACTORY)
    # nixpkgs installs systemd's own user units, basic.target among them, where
    # no default search path of a sandbox reaches.
    systemd = pathlib.Path(shutil.which("systemd-analyze")).resolve().parent.parent
    result = subprocess.run(
        ["systemd-analyze", "verify", "--user", "--man=no", path],
        env={
            "HOME": str(home),
            "XDG_RUNTIME_DIR": str(runtime),
            "PATH": os.environ["PATH"],
            "SYSTEMD_UNIT_PATH": f"{path.parent}:{systemd}/example/systemd/user:",
            # Else what it has to say can go to a journal the sandbox lacks.
            "SYSTEMD_LOG_TARGET": "console",
        },
        capture_output=True,
        text=True,
    )
    said = result.stdout + result.stderr
    if result.returncode != 0 or "weforge-factory.service" in said:
        fail(f"systemd-analyze verify: exit {result.returncode}\n{said}")


def check_paths():
    """Every check a shipped formula names, as (formula, path)."""

    def walk(value):
        if isinstance(value, dict):
            if value.get("mode") == "exec" and "path" in value:
                yield value["path"]
            for child in value.values():
                yield from walk(child)
        elif isinstance(value, list):
            for child in value:
                yield from walk(child)

    for formula in sorted((FACTORY / "packs").rglob("*.toml")):
        if formula.parent.name != "formulas":
            continue
        for path in walk(tomllib.loads(formula.read_text())):
            yield formula, path


def shipped_checks():
    scripts = sorted(
        path for path in (FACTORY / "packs").rglob("assets/scripts/checks/*") if path.is_file()
    )
    if not scripts:
        fail("the packs ship no check")
    named = list(check_paths())
    if not named:
        fail("no shipped formula names a check")
    for script in scripts:
        # Gas City executes the script itself, whatever its first line names.
        if not os.access(script, os.X_OK):
            fail(f"{script} is not executable")
    by_name = {script.name for script in scripts}
    for formula, path in named:
        # Upstream's `.gc/scripts/checks/` form names a copy of the pack's own
        # script. A `../assets/` form names the script in whichever pack's
        # formula layer ships it, which need not be the formula's own pack.
        if path.startswith(".gc/scripts/checks/"):
            if pathlib.PurePath(path).name not in by_name:
                fail(f"{formula} names a check no pack ships: {path}")
        elif path.startswith("../assets/"):
            asset = path.removeprefix("../")
            if not any((FACTORY / "packs").rglob(asset)):
                fail(f"{formula} names a check no pack ships: {path}")
        elif not (formula.parent / path).is_file():
            fail(f"{formula} names no file: {path}")
    return scripts


def gate_path():
    """Gas City's conditionPATH: the directories where the supervisor finds
    these four, then its safe PATH."""
    directories = []
    for tool in ["bd", "gc", "dolt", "jq"]:
        if not (FACTORY / "bin" / tool).is_file():
            fail(f"bin/ lacks {tool}")
        directory = str(FACTORY / "bin")
        if directory not in directories:
            directories.append(directory)
    return ":".join(directories + ["/usr/local/bin", "/usr/bin", "/bin"])


def command(script):
    """What starting the script runs. Gas City executes it, so its first line
    decides; a sandbox has no /usr/bin/env, which looks the interpreter up on
    the PATH it was given, as this does."""
    first = script.read_text().splitlines()[0]
    match = re.fullmatch(r"#!/usr/bin/env (\S+)", first)
    if match:
        return [str(FACTORY / "bin/env"), match[1], str(script)]
    return [str(script)]


def run_check(script, path, extra, what):
    work = ROOT / "gates"
    work.mkdir(exist_ok=True)
    result = subprocess.run(
        [str(FACTORY / "bin/env"), "-i", f"PATH={path}", *extra, *command(script)],
        cwd=work,
        capture_output=True,
        text=True,
        timeout=120,
    )
    said = result.stdout + result.stderr
    missing = re.search(
        r"command not found|: not found|No such file or directory|bad interpreter"
        r"|is required on PATH",
        said,
    )
    if result.returncode in (126, 127) or result.returncode < 0 or missing:
        fail(f"{what}: {script} exit {result.returncode}\n{said}")
    return result.returncode, said


def gates():
    # A sandbox holds no bash on its own paths; one that did would hide a gate
    # that finds none in the factory.
    for directory in ["/usr/local/bin", "/usr/bin", "/bin"]:
        if os.path.exists(f"{directory}/bash"):
            fail(f"the sandbox has a bash at {directory}")
    path = gate_path()
    scripts = shipped_checks()
    for script in scripts:
        run_check(script, path, [], "with nothing set")

    # Each again with a bead to read, so that it goes on to its tools: jq,
    # Python, the programs and the shell's own.
    stub = ROOT / "stub"
    stub.mkdir()
    step = stub / "step.json"
    step.write_text(
        json.dumps(
            {
                "metadata": {
                    "gc.build.artifact_schema": "gc.build.requirements.v1",
                    "gc.build.artifact_path_keys": "gc.implementation.summary_path",
                    "gc.implementation.summary_path": str(REQUIREMENTS),
                    "gc.root_bead_id": "factory-root",
                    "gc.attempt": "1",
                }
            }
        )
    )
    gc = stub / "gc"
    gc.write_text(
        f"#!{SHELL}\n"
        'case "$*" in\n'
        f"  *'bd show '*) exec {FACTORY}/bin/cat {step} ;;\n"
        "  'ready '*) echo '[]' ;;\n"
        "  *) echo \"stub gc: $*\" >&2; exit 99 ;;\n"
        "esac\n"
    )
    gc.chmod(0o755)
    extra = ["GC_BEAD_ID=factory-step", "GC_ITERATION=1"]
    said = {}
    for script in scripts:
        code, output = run_check(script, f"{stub}:{path}", extra, "with a bead")
        said.setdefault(script.name, []).append((script, code, output))
    # The artifact gate validates a sound document with the definition's Python.
    for script, code, output in said["build-artifact-valid.sh"]:
        if code != 0 or "build artifact valid" not in output:
            fail(f"{script}: exit {code}\n{output}")


ROOT.mkdir(parents=True, exist_ok=True)
layout()
stop()
tools()
release()
unit()
gates()
