"""Hold a city made from the template to what a person's own pack changes.

Run by `checks.x86_64-linux.own-pack` with the factory's gc, bd, dolt and
WeForge programs on PATH. The arguments are the built packs, template and
defaults, the faulty packs of the doctor check's tests, and a directory to work
in.

The words of the prompt, the section and the example are their own, so this
compares what is rendered with the files it is rendered from.
"""

import os
import pathlib
import re
import subprocess
import sys
import time

PACKS, TEMPLATE, DEFAULTS, FAULTY, README, ROOT = (pathlib.Path(arg) for arg in sys.argv[1:])
FACTORY = ROOT / "factory"
CITY = ROOT / "city"
SECTION = "### The operator's strategy tool"


def fail(message):
    raise SystemExit(f"own-pack check: {message}")


def run(*args, ok=True, cwd=None):
    done = subprocess.run(args, capture_output=True, text=True, timeout=600, cwd=cwd)
    if ok and done.returncode != 0:
        fail(f"{' '.join(map(str, args))} exited {done.returncode}:\n{done.stdout}{done.stderr}")
    return done


def prompt(agent="mayor"):
    """An agent's prompt as a start would render it, with nothing amiss."""
    done = run("gc", "--city", str(CITY), "prime", "--strict", agent)
    # Gas City exits 0 past a template that fails, and says so in these lines.
    diagnostics = [
        line
        for line in done.stderr.splitlines()
        if line.startswith(
            ("gc: shared template ", "gc: prompt template ", "gc: inject_fragment ")
        )
    ]
    if diagnostics:
        fail(f"{agent}: a template failed:\n" + "\n".join(diagnostics))
    return done.stdout.splitlines()


def doctor():
    done = run("weforge-own-pack", "check", "--city", str(CITY), ok=False)
    return done.returncode, done.stdout


def defined(file, name):
    """The one definition of `name` in a template file, as it renders."""
    text = file.read_text()
    found = re.search(
        r'\{\{-?\s*define "%s"\s*-?\}\}(.*?)\{\{-?\s*end\s*-?\}\}' % re.escape(name),
        text,
        re.S,
    )
    if not found:
        fail(f"{file} does not define {name}")
    return found[1].strip()


def section(lines):
    if lines.count(SECTION) != 1:
        fail(f"the section's heading appears {lines.count(SECTION)} times")
    after = lines[lines.index(SECTION) + 1 :]
    end = next((at for at, line in enumerate(after) if re.match(r"#{1,3} ", line)), len(after))
    return "\n".join(after[:end])


def checks():
    run(
        "gc", "init", "--from", str(CITY / "factory/template/claude"),
        "--skip-provider-readiness", "--no-start", str(CITY),
    )
    weforge = CITY / "factory/packs/weforge-method"
    example = weforge / "assets/own-pack"
    fragments = example / "template-fragments"
    charter = defined(fragments / "mayor-charter.template.md", "mayor-charter")
    entry = defined(fragments / "strategy-tool.template.md", "strategy-tool")
    fragment = (weforge / "template-fragments/weforge-method-mayor.template.md").read_text()
    table = fragment.split(SECTION, 1)[1].split("\n### ", 1)[0]
    hooks = re.findall(r"^\| `([a-z-]+)` \|", table, re.M)
    if not hooks:
        fail("the fragment's table names no strategy hook")
    source = (weforge / "agents/mayor/prompt.template.md").read_text()
    # The prompt's own comments run over several lines.
    source = re.sub(r"\{\{-?\s*/\*.*?\*/\s*-?\}\}", "", source, flags=re.S)
    upstream = next(line for line in source.splitlines() if line and not line.startswith("{{"))

    # No pack of an owner's: upstream's template opens the prompt and nothing
    # of the feature is in it.
    bare = prompt()
    if bare[0] != upstream:
        fail(f"with no pack the prompt opens with {bare[0]!r}, not {upstream!r}")
    whole = "\n".join(bare)
    for word in ("charter", "strategy", SECTION, charter):
        if word in whole:
            fail(f"with no pack the prompt holds {word!r}")
    code, printed = doctor()
    if code != 0:
        fail(f"with no pack the doctor check exits {code}: {printed}")

    pack = CITY / "pack.toml"
    made = pack.read_text()

    def imported(source):
        pack.write_text(f'{made}\n[imports.my-pack]\nsource = "{source}"\n')

    # An owner's copy, made by the README's own commands from the city's
    # directory, outside the city, where the doctor check reads it as the
    # owner's.
    readme = README.read_text().split("\n## A person's own pack\n", 1)[1].split("\n## ", 1)[0]
    commands = re.search(r"```sh\n(.*?)```", readme, re.S)[1]
    printed = run("sh", "-euc", commands, cwd=CITY).stdout.strip()
    copy = pathlib.Path(printed)
    if not copy.is_absolute() or not os.access(copy / "strategy.md", os.W_OK):
        fail(f"the README's commands made no copy the account can write: {printed!r}")
    imported(copy)
    lines = prompt()
    if lines[:3] != [charter, "", upstream]:
        fail(f"with the example the prompt opens with {lines[:3]!r}")
    rendered = section(lines)
    if entry not in rendered:
        fail("the section does not hold the example's entry")
    for hook in hooks:
        if f"`{hook}`" not in rendered:
            fail(f"the section does not name {hook}")
    code, printed = doctor()
    if code != 0:
        fail(f"with the example the doctor check exits {code}: {printed}")
    if entry not in "\n".join(prompt("liaison")):
        fail("the liaison's prompt does not hold the entry")
    # Each command the README gives to render a prompt finds its agent and
    # renders it: the city's own, since this city has no rig.
    named = re.findall(r"`gc prime --strict ([\w.-]+)`", readme)
    if len(named) != 3:
        fail(f"the README names {named} to render")
    for agent in named:
        if not prompt(agent):
            fail(f"{agent}: no prompt")

    # Each faulty pack, in the example's place: the check's first line names the
    # failure.
    for name, wanted, named in (
        ("noparse", 2, "template does not parse: charter.template.md (my-pack)"),
        ("norender", 2, "prompt render failed: "),
        ("collide", 1, "my-pack defines weforge-method-mayor, which weforge-method defines"),
    ):
        imported(FAULTY / name)
        code, printed = doctor()
        first = (printed.splitlines() or [""])[0]
        if code != wanted or not first.startswith(named):
            fail(f"{name}: the doctor check exits {code}, wanted {wanted}: {printed}")
    pack.write_text(made)
    # A fragment the city appends to every prompt and no pack defines.
    overrides = CITY / "overrides.toml"
    kept = overrides.read_text()
    overrides.write_text(kept + '\n[agent_defaults]\nappend_fragments = ["absent-rules"]\n')
    code, printed = doctor()
    if code != 2 or not printed.startswith("appended fragment not found: absent-rules"):
        fail(f"with an absent fragment the doctor check exits {code}: {printed}")
    overrides.write_text(kept)

    # A suspended city renders nothing, which is no pass.
    imported(FAULTY / "norender")
    run("gc", "--city", str(CITY), "suspend")
    code, printed = doctor()
    if code != 2 or "incomplete" not in printed:
        fail(f"with the city suspended the doctor check exits {code}: {printed}")
    run("gc", "--city", str(CITY), "resume")
    pack.write_text(made)

    # An import whose directory is absent stops the city's load, before the
    # doctor check can render anything.
    imported(CITY / "absent")
    done = run("gc", "--city", str(CITY), "prime", "--strict", "mayor", ok=False)
    if done.returncode == 0:
        fail("gc prime loads a city whose import's directory is absent")
    code, printed = doctor()
    if code != 2:
        fail(f"with an absent import the doctor check exits {code}: {printed}")
    pack.write_text(made)
    print("own-pack: ok")


def running():
    """The processes, this one aside, whose command line names the work root."""
    found = []
    for entry in pathlib.Path("/proc").iterdir():
        if not entry.name.isdigit() or int(entry.name) in (os.getpid(), os.getppid()):
            continue
        try:
            line = (entry / "cmdline").read_bytes()
        except OSError:
            continue
        if str(ROOT).encode() + b"/" in line and b"own-pack.py" not in line:
            found.append((int(entry.name), line.replace(b"\0", b" ").decode()))
    return found


def stop_stores():
    pack = CITY / "pack.toml"
    if pack.exists():
        # Gas City cannot stop a city that an absent import keeps from loading.
        text = pack.read_text().split("\n[imports.my-pack]\n")[0]
        pack.write_text(text)
    if (CITY / "city.toml").exists():
        run("gc", "--city", str(CITY), "stop", ok=False)
    deadline = time.monotonic() + 30
    while running() and time.monotonic() < deadline:
        time.sleep(1)


FACTORY.mkdir()
(FACTORY / "packs").symlink_to(PACKS)
(FACTORY / "template").symlink_to(TEMPLATE)
(FACTORY / "defaults").symlink_to(DEFAULTS)
CITY.mkdir()
(CITY / "factory").symlink_to(FACTORY)
run("dolt", "config", "--global", "--add", "user.name", "factory")
run("dolt", "config", "--global", "--add", "user.email", "factory@example.invalid")
try:
    checks()
finally:
    stop_stores()
    left = running()
if left:
    fail(f"processes left running: {left}")
