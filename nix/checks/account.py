"""Hold an account given the factory to what the account contract says.

Run by `account.nix` inside its virtual machine, as the account, in a login
shell, with the store paths of a second build of the factory and of the tests'
stand-in fixture as its arguments. No settings file, no integration and no
harness login exist.
"""

import json
import os
import pathlib
import re
import shlex
import subprocess
import sys
import time
import tomllib

SECOND = pathlib.Path(sys.argv[1])
# tests/fixtures/stand-in.sh, which runs the script beside the link it is run by.
STAND_IN = pathlib.Path(sys.argv[2])
HOME = pathlib.Path.home()
PROFILE = HOME / ".local/state/nix/profiles/weforge-factory"
CITIES = HOME / "cities"
UNIT = "weforge-factory.service"
CHARTER = "Answer the account's owner first."
FACTS = "These are the facts of the account's city."
CHECKS = [
    "weforge-method:factory-remainder",
    "weforge-method:template-names",
    "weforge-method:feature-type",
    "weforge-method:settings-valid",
    "weforge-method:upgrade-waits",
]


def fail(message):
    raise SystemExit(f"account check: {message}")


def expect(actual, wanted, what):
    if actual != wanted:
        fail(f"{what}: got {actual!r}, wanted {wanted!r}")


def run(*args, ok=True, env=None, text=None, timeout=600):
    # Its input ends, and is never the machine's console: what asks on a
    # terminal would wait there unseen, as `gc register` does of a second city.
    done = subprocess.run(
        [str(arg) for arg in args],
        capture_output=True,
        text=True,
        timeout=timeout,
        env=env,
        input=text or "",
    )
    if ok and done.returncode != 0:
        fail(f"{' '.join(map(str, args))} exited {done.returncode}:\n"
             f"{done.stdout}{done.stderr}")
    return done


def gc(city, *args, **kwargs):
    return run("gc", "--city", city, *args, **kwargs)


def wait(what, ready, seconds=300, every=2):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if ready():
            return
        time.sleep(every)
    print(run("journalctl", "--user", "-u", UNIT, "-n", "200", ok=False).stdout)
    fail(f"{what} did not happen in {seconds} s")


def supervisor_answers():
    active = run("systemctl", "--user", "is-active", UNIT, ok=False).stdout.strip()
    status = run("gc", "supervisor", "status", ok=False)
    return active == "active" and "is running" in status.stdout


def check_units():
    """The account's units are the two links, and `gc` wrote none."""
    units = HOME / ".config/systemd/user"
    found = sorted(str(p.relative_to(units)) for p in units.rglob("*"))
    expect(
        found,
        ["default.target.wants", f"default.target.wants/{UNIT}", UNIT],
        "the account's units",
    )
    for name in (UNIT, f"default.target.wants/{UNIT}"):
        if not (units / name).is_symlink():
            fail(f"{name} is not a link: a unit was written over it")


def check_supervisor():
    """The running supervisor has the factory's programs first."""
    pid = run("systemctl", "--user", "show", "-p", "MainPID", "--value", UNIT).stdout
    environ = pathlib.Path(f"/proc/{pid.strip()}/environ").read_bytes().split(b"\0")
    [path] = [row for row in environ if row.startswith(b"PATH=")]
    if not path.startswith(f"PATH={PROFILE}/bin:".encode()):
        fail(f"the supervisor's PATH does not begin with the factory's bin: {path}")


def check_account():
    """The profile, the unit and the person's PATH."""
    if not PROFILE.is_symlink():
        fail("no profile")
    generations = sorted(p.name for p in PROFILE.parent.glob("weforge-factory-*-link"))
    expect(generations, ["weforge-factory-1-link"], "the profile's generations")
    wait("the supervisor's start", supervisor_answers)
    start = run("systemctl", "--user", "show", "-p", "ExecStart", UNIT).stdout
    if "libexec/weforge-supervisor" not in start:
        fail(f"the unit does not run the starter: {start}")
    check_units()
    check_supervisor()
    expect(
        run("sh", "-c", "command -v gc").stdout.strip(),
        str(PROFILE / "bin/gc"),
        "the person's gc",
    )


def make_city(copy):
    city = CITIES / copy
    city.mkdir(parents=True)
    (city / "factory").symlink_to(PROFILE)
    run(
        "gc", "init", "--from", city / "factory/template" / copy,
        "--skip-provider-readiness", "--no-start", city,
    )
    rig = CITIES / f"rig-{copy}"
    run("git", "init", "-q", "-b", "main", rig)
    gc(city, "rig", "add", rig)
    facts = city / "template-fragments/city-facts.template.md"
    facts.write_text(f'{{{{ define "city-facts" }}}}{FACTS}{{{{ end }}}}\n')
    if copy == "claude":
        # A stand-in for an owner's own pack, which carries the Mayor's charter.
        charter = city / "charter"
        (charter / "template-fragments").mkdir(parents=True)
        (charter / "pack.toml").write_text('[pack]\nname = "charter"\nschema = 2\n')
        (charter / "template-fragments/charter.template.md").write_text(
            f'{{{{ define "mayor-charter" }}}}{CHARTER}{{{{ end }}}}\n'
        )
        with (city / "pack.toml").open("a") as pack:
            pack.write('\n[imports.charter]\nsource = "./charter"\n')
    # A stand-in provider whose session says where it finds gc and which
    # process it is, and runs what the check left for it.
    standin = city / "agents/standin"
    standin.mkdir(parents=True)
    (standin / "agent.toml").write_text('scope = "city"\nprovider = "standin"\n')
    (standin / "prompt.template.md").write_text("Stand by.\n")
    with (city / "overrides.toml").open("a") as overrides:
        overrides.write(
            "\n[providers.standin]\n"
            'command = "sh"\n'
            f'args = ["-c", "command -v gc > /tmp/standin-{copy}; '
            f'echo $$ >> /tmp/pids-{copy}; '
            f'if [ -f /tmp/do-{copy} ]; then . /tmp/do-{copy}; fi; '
            f'exec sleep 3600"]\n'
            'prompt_mode = "none"\n'
            'process_names = ["sh", "sleep"]\n'
        )
    return city


def check_made(city):
    gc(city, "lint", city)
    args = [arg for name in CHECKS for arg in ("--check", name)]
    done = gc(city, "doctor", *args, "--json", ok=False)
    results = {row["name"]: row for row in json.loads(done.stdout).get("results", [])}
    for name in CHECKS:
        if results.get(name, {}).get("status") != "ok":
            fail(f"doctor {name}: {results.get(name) or done.stdout}")
    shown = gc(city, "weforge-method", "autonomy").stdout.splitlines()
    for setting in ("merge", "proposal_deadline", "publish_stores"):
        if not any(line.startswith(f"{setting}: off") for line in shown):
            fail(f"{setting} is not off: {shown}")
    if (PROFILE / "bin/weforge-pin").exists():
        fail("the factory holds weforge-pin")
    orders = json.loads(gc(city, "order", "list", "--json").stdout)["orders"]
    if any(order["name"] == "pin" for order in orders):
        fail("the city has a pin order")
    unknown = gc(city, "doctor", "--check", "no-such-check", "--json", ok=False)
    registered = json.loads(unknown.stdout)["registered_checks"]
    if any(name.endswith("pin-level") for name in registered):
        fail("the doctor checks the pin's level")


def check_prompt(city, copy):
    prompt = gc(city, "prime", "weforge-method.mayor", "--strict").stdout
    lines = prompt.splitlines()
    if copy == "claude":
        expect(lines[:3], [CHARTER, "", "# Mayor"], "the head of the Mayor's prompt")
    else:
        expect(lines[0], "# Mayor", "the head of the Mayor's prompt")
    for wanted in (str(city), "gc rig list", "marked HQ", FACTS):
        if wanted not in prompt:
            fail(f"the Mayor's prompt does not hold {wanted!r}")
    rows = json.loads(gc(city, "rig", "list", "--json").stdout)["rigs"]
    if not any(row.get("hq") and row.get("prefix") for row in rows):
        fail(f"gc rig list names no prefix for the city: {rows}")


def check_channel(city):
    """The Mayor's server, and a proposal where nothing is configured."""
    servers = gc(city, "mcp", "list", "--agent", "weforge-method.mayor").stdout
    for wanted in (f"{city}/.gc/agents/mayor", "weforge-channel"):
        if wanted not in servers:
            fail(f"the Mayor's MCP servers do not name {wanted}:\n{servers}")
    mcp = city / ".mcp.json"
    if mcp.exists() and json.loads(mcp.read_text()).get("mcpServers"):
        fail("the city's root holds an MCP server")
    proposal = {
        "slug": "account-check",
        "position": "nothing is configured",
        "proposal": "Record this and wait",
        "options": [
            {"label": "wait", "tradeoff": "nothing happens until the owner reads it"},
            {"label": "stop", "tradeoff": "nothing happens at all"},
        ],
        "reason": "the check asks only for a record",
    }
    requests = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
        {"jsonrpc": "2.0", "id": 3, "method": "tools/call",
         "params": {"name": "escalate", "arguments": proposal}},
    ]
    env = os.environ | {
        "GC_ALIAS": "mayor",
        "GC_TEMPLATE": "weforge-method.mayor",
        "GC_CITY": str(city),
    }
    done = run(
        "weforge-channel", "serve", env=env,
        text="".join(json.dumps(request) + "\n" for request in requests),
    )
    answers = {row["id"]: row for row in map(json.loads, done.stdout.splitlines())}
    tools = [tool["name"] for tool in answers[2]["result"]["tools"]]
    if "escalate" not in tools:
        fail(f"no escalate tool: {tools}")
    called = answers[3]["result"]
    if called["isError"] or called["structuredContent"]["delivery"] != "recorded":
        fail(f"the proposal was not recorded: {called}")


def check_refusals(city):
    """With no settings file the merge is refused and no store is published."""
    done = run("weforge-forge", "merge", "account-check", "--city", city, ok=False)
    expect(done.returncode, 3, "the merge's status")
    expect(json.loads(done.stdout)["refused"], "operator-merge", "the merge")
    check_bridge(city)


def check_bridge(city):
    """With no settings file the bridge publishes nothing. The same run with
    the scope named does ask the forge, so the silence is the line's."""
    rig = f"rig-{city.name}"
    calls = pathlib.Path(f"/tmp/forge-calls-{city.name}")
    stand_in = pathlib.Path(f"/tmp/forge-stand-in-{city.name}")
    stand_in.symlink_to(STAND_IN)
    pathlib.Path(f"{stand_in}.script").write_text(f'printf "%s\\n" "$*" >> {calls}\n')

    def pushes():
        # A run that did nothing shows nothing either way, so it is run again:
        # the bridge orders of the account's cities take one lock, and a run
        # before the city is ready is skipped. The tries outlast the order's
        # five minutes.
        idle = ("another run holds the lock", "the city is not yet ready")
        for _ in range(150):
            done = gc(
                city, "order", "run", "bridge",
                env=os.environ | {"WEFORGE_FORGE_CMD": str(stand_in)},
            )
            printed = done.stdout + done.stderr
            print(printed)
            if not any(reason in printed for reason in idle):
                break
            time.sleep(2)
        else:
            fail("every run of the bridge found its lock held or the city not ready")
        said = calls.read_text() if calls.exists() else ""
        return [line for line in said.splitlines() if "push-ref" in line]

    expect(pushes(), [], "the pushes with no settings file")
    hub = HOME / f".local/share/weforge/beads/hubs/{rig}.git"
    run("git", "-C", hub, "show-ref", "--verify", "refs/dolt/data")
    settings = city / "weforge.toml"
    settings.write_text(f'[autonomy]\npublish_stores = ["{rig}"]\n')
    if not pushes():
        fail("the bridge asked the forge for nothing with the scope named")
    settings.unlink()


def check_running(city):
    """No declaration and no order of a started city fails for want of a setting."""
    listed = run("gc", "cities").stdout
    if str(city) not in listed:
        fail(f"{city} is not registered:\n{listed}")
    # A supervisor that stops cancels the orders it is running, so an upgrade
    # or a rollback made while one runs leaves its cancelled run behind.
    events = gc(city, "events", "--type", "order.failed").stdout.splitlines()
    failed = [
        line for line in events
        if line.strip()
        and not json.loads(line)["message"].endswith(": context canceled")
    ]
    if failed:
        fail("an order failed:\n" + "\n".join(failed))
    if not gc(city, "events", "--type", "order.completed").stdout.strip():
        fail("no order has run")
    log = run("journalctl", "--user", "-u", UNIT, "-o", "cat").stdout
    if city.name not in log:
        fail(f"the supervisor's journal says nothing of {city.name}:\n{log[-4000:]}")
    wanting = re.compile(
        r"not set|unset|undefined variable|weforge\.toml|init_failed|failed to start city",
        re.IGNORECASE,
    )
    found = [line for line in log.splitlines() if wanting.search(line)]
    if found:
        fail("the supervisor's log:\n" + "\n".join(found[:40]))


def tmux(city, *args, **kwargs):
    return run(PROFILE / "bin/tmux", "-L", city.name, *args, **kwargs)


def end_tmux_server(city):
    """Kill the city's tmux server, where one answers, and see its process gone.

    `kill-server` returns before the server has exited, and until it has, the
    server still listens and closes every new client, which says `server
    exited unexpectedly`.
    """
    asked = tmux(city, "display-message", "-p", "#{pid}", ok=False)
    tmux(city, "kill-server", ok=False)
    if asked.returncode == 0:
        server = pathlib.Path("/proc", asked.stdout.strip())
        # Looked for often: the supervisor, which still runs, may start a
        # server of its own once this one has gone.
        wait("the killed tmux server's exit", lambda: not server.exists(), every=0.01)


def wait_for_start(name):
    """Wait until the supervisor's journal says the session's start succeeded."""
    # Every other outcome ends a start; these say it is still to be made.
    ended = re.compile(
        rf"session lifecycle: op=start .*session={re.escape(name)} .*"
        r"outcome=(?!start_enqueued|deferred|blocked|session_initializing)(\S+).*"
    )

    def succeeded():
        log = run("journalctl", "--user", "-u", UNIT, "-o", "cat").stdout
        found = ended.search(log)
        if found and found[1] != "success":
            fail(f"the session's start did not succeed: {found[0]}")
        return found

    wait(f"the end of {name}'s start", succeeded)


def check_session_after_restart(city):
    """A session started after a restart, with the tmux server kept, finds the
    factory's gc."""
    end_tmux_server(city)
    kept = {
        name: os.environ[name]
        for name in ("HOME", "USER", "TMUX_TMPDIR", "XDG_RUNTIME_DIR", "TERM")
        if name in os.environ
    }
    bare = kept | {"PATH": "/run/current-system/sw/bin", "SHELL": "/bin/sh"}
    tmux(city, "new-session", "-d", "-s", "kept", "sleep 3600", env=bare)
    tmux(city, "set-option", "-g", "exit-empty", "off")
    server = tmux(city, "display-message", "-p", "#{pid}").stdout.strip()
    own = tmux(city, "show-environment", "-g", "PATH").stdout.strip().split("=", 1)[1]
    if str(PROFILE) in own:
        fail(f"the tmux server already had the factory's bin: {own}")
    run("systemctl", "--user", "restart", UNIT)
    wait("the supervisor's restart", supervisor_answers)
    tmux(city, "set-environment", "-g", "PATH", f"{PROFILE}/bin:{own}")
    said = pathlib.Path(f"/tmp/standin-{city.name}")
    said.unlink(missing_ok=True)
    new = gc(city, "session", "new", "standin", "--no-attach", "--json")
    # The session's line alone is not enough: the supervisor is still inside the
    # start call when it is written, and a restart, which the next city's check
    # makes, cancels a start under way and so ends the session.
    wait_for_start(json.loads(new.stdout)["session_name"])
    wait("the stand-in session's line", lambda: said.exists() and said.read_text())
    expect(said.read_text().strip(), str(PROFILE / "bin/gc"), "the session's gc")
    now = tmux(city, "display-message", "-p", "#{pid}").stdout.strip()
    expect(now, server, "the tmux server")


def stand_ins(city):
    """The stand-in sessions' processes that still run."""
    listed = pathlib.Path(f"/tmp/pids-{city.name}").read_text().split()
    alive = set()
    for pid in listed:
        try:
            if b"sleep" in pathlib.Path(f"/proc/{pid}/cmdline").read_bytes():
                alive.add(pid)
        except OSError:
            pass
    return alive


def upgrade_in_a_session(city, *asked):
    """`gc weforge-method upgrade`, run by a session of the city."""
    said = pathlib.Path(f"/tmp/upgraded-{city.name}")
    said.unlink(missing_ok=True)
    words = shlex.join(["gc", "weforge-method", "upgrade", *map(str, asked)])
    do = pathlib.Path(f"/tmp/do-{city.name}")
    do.write_text(f'{words} > {said} 2>&1; echo "exit $?" >> {said}\n')
    gc(city, "session", "new", "standin", "--no-attach")
    wait(
        "the session's upgrade",
        lambda: said.exists() and "\nexit " in said.read_text(),
        900,
    )
    do.unlink()
    print(said.read_text())
    return said.read_text().splitlines()


def check_moved(lines, word, factory):
    if lines[-1] != "exit 0" or not any(
        line.startswith(f"{word}: ") for line in lines
    ):
        fail(f"the run did not say {word}:\n" + "\n".join(lines))
    expect(PROFILE.resolve(), factory, f"the profile once {word}")


def check_upgrade(cities):
    """An upgrade to the second build from a session, and the rollback: the
    sessions that ran before are the same processes after each."""
    first = PROFILE.resolve()
    before = {city: stand_ins(city) for city in cities}
    if not all(before.values()):
        fail(f"no stand-in session runs: {before}")

    def unchanged(after):
        # Long enough for the controller to have looked at each session again.
        time.sleep(90)
        for city, pids in before.items():
            if not pids <= stand_ins(city):
                fail(f"{city.name}'s sessions were replaced {after}")

    check_moved(upgrade_in_a_session(cities[0], SECOND), "switched", SECOND)
    expect(run("weforge-upgrade", "--check").stdout, "", "what waits once switched")
    for city in cities:
        audits = json.loads(
            gc(city, "bd", "list", "--label", "route-audit", "--json").stdout
        )
        if not audits:
            fail(f"{city.name} holds no route audit of the move")
    unchanged("by the upgrade")

    check_moved(upgrade_in_a_session(cities[0], "--rollback"), "rolled-back", first)
    waits = run("weforge-upgrade", "--check", ok=False)
    expect(waits.returncode, 1, "the status of what waits once rolled back")
    if "rolled-back" not in waits.stdout:
        fail(f"no rolled-back task waits: {waits.stdout}")
    unchanged("by the rollback")


def check_home():
    """The account holds what the manifest lists, and the cities."""
    manifest = tomllib.loads(
        (PROFILE / "share/weforge-factory/manifest.toml").read_text()
    )
    listed = [
        HOME / entry["path"].removeprefix("~/")
        for entry in manifest["entry"]
        if entry["path"].startswith("~/")
    ] + [CITIES]
    profile = str(PROFILE.relative_to(HOME))
    generation = re.compile(re.escape(profile) + r"-\d+-link")
    unlisted = []

    def walk(directory):
        for path in sorted(directory.iterdir()):
            if path in listed or generation.fullmatch(str(path.relative_to(HOME))):
                continue
            holds = any(path in entry.parents for entry in listed)
            if holds and path.is_dir() and not path.is_symlink():
                walk(path)
            else:
                unlisted.append(path)

    walk(HOME)
    if unlisted:
        fail("outside the manifest:\n" + "\n".join(map(str, unlisted)))


check_account()
run("dolt", "config", "--global", "--add", "user.name", "adopter")
run("dolt", "config", "--global", "--add", "user.email", "adopter@example.invalid")
for copy in ("claude", "codex"):
    city = make_city(copy)
    check_made(city)
    check_prompt(city, copy)
    check_channel(city)
    print(f"{copy}: made")
for city in (CITIES / "claude", CITIES / "codex"):
    run("gc", "register", city)
# Two patrols, so that every order due at a start has run.
time.sleep(150)
for city in (CITIES / "claude", CITIES / "codex"):
    check_running(city)
    check_refusals(city)
    check_session_after_restart(city)
    print(f"{city.name}: ok")
check_upgrade([CITIES / "claude", CITIES / "codex"])
print("upgrade and rollback: ok")
check_units()
check_home()
print("account check: ok")
