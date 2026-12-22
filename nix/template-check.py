"""Make a city from each copy of the template and hold it to what it promises.

Run by `checks.x86_64-linux.template` with the factory's gc, bd, dolt and
WeForge programs on PATH. The arguments are the built packs, template and
defaults, and a directory to work in.
"""

import json
import math
import os
import pathlib
import subprocess
import sys
import time
import tomllib

PACKS, TEMPLATE, DEFAULTS, ROOT = (pathlib.Path(arg) for arg in sys.argv[1:])
FACTORY = ROOT / "factory"
CITIES = []
# The longest a burst of every clock-driven order at once may take to clear.
BURST_SECONDS = 300


def fail(message):
    raise SystemExit(f"template check: {message}")


def expect(actual, wanted, what):
    if actual != wanted:
        fail(f"{what}: got {actual!r}, wanted {wanted!r}")


def run(*args, ok=True):
    done = subprocess.run(args, capture_output=True, text=True, timeout=600)
    if ok and done.returncode != 0:
        fail(f"{' '.join(map(str, args))} exited {done.returncode}:\n{done.stdout}{done.stderr}")
    return done


def gc(city, *args, ok=True):
    return run("gc", "--city", str(city), *args, ok=ok)


def shown(city, *args):
    return json.loads(gc(city, *args, "--json").stdout)


def config(city):
    return shown(city, "config", "show")["config"]


def seconds(duration):
    units = {"s": 1, "m": 60, "h": 3600}
    return int(duration[:-1]) * units[duration[-1]]


def cron_runs(field, span):
    """How many of a cron field's `span` values it takes."""
    if field == "*":
        return span
    if field.startswith("*/"):
        return math.ceil(span / int(field[2:]))
    return len(field.split(","))


def check_capacity(city, orders_table, patrol):
    """The orders a clock starts fit the dispatch budget, bursts included."""
    ticks = 3600 / patrol
    budget = orders_table["MaxDispatchesPerTick"]
    demand, clocked = 0.0, 0
    for order in shown(city, "order", "list")["orders"]:
        if not order.get("enabled"):
            continue
        trigger = order["trigger"]
        if trigger == "event":
            continue
        clocked += 1
        if trigger == "cooldown":
            demand += 3600 / max(seconds(order["interval"]), patrol)
        elif trigger == "condition":
            demand += ticks
        elif trigger == "cron":
            minute, hour, day, month, week = order["schedule"].split()
            expect((day, month, week), ("*", "*", "*"), f"{order['name']}'s schedule")
            demand += cron_runs(minute, 60) * cron_runs(hour, 24) / 24
        else:
            fail(f"{order['name']}: a trigger this check cannot count: {trigger}")
    burst = math.ceil(clocked / budget) * patrol
    print(f"orders: {demand:.0f} an hour of {budget * ticks:.0f}; "
          f"{clocked} at once clear in {burst} s")
    if demand > budget * ticks:
        fail("the clock-driven orders outrun the dispatch budget")
    if burst > BURST_SECONDS:
        fail(f"a burst of {clocked} orders takes {burst} s to clear")


def check_tables(city, max_dispatches, patrol, poll):
    """The effective [orders], [daemon], [session] and sweep settings."""
    loaded = config(city)
    defaults = tomllib.loads((DEFAULTS / "city.toml").read_text())
    orders = loaded["Orders"]
    expect(orders["Skip"], defaults["orders"]["skip"], "orders skip")
    expect(orders["MaxDispatchesPerTick"], max_dispatches, "dispatches a tick")
    effective = {
        row["Name"]: (row["Env"], row["Interval"], row["Timeout"])
        for row in orders["Overrides"]
    }
    written = {
        row["name"]: (row.get("env"), row.get("interval"), row.get("timeout"))
        for row in defaults["orders"]["overrides"]
    }
    expect(effective, written, "order overrides")
    daemon = loaded["Daemon"]
    expect(daemon["PatrolInterval"], patrol, "patrol interval")
    expect(daemon["NudgeDispatcher"], "supervisor", "nudge dispatcher")
    expect(daemon["WispGCInterval"], "1h", "wisp GC interval")
    expect(daemon["WispTTL"], "24h", "wisp TTL")
    expect(loaded["Session"]["NudgePollInterval"], poll, "nudge poll interval")
    expect(
        loaded["Beads"]["Policies"]["order_tracking"]["DeleteAfterClose"],
        "6h",
        "order tracking's life",
    )
    return loaded


def agent(loaded, name):
    found = [row for row in loaded["Agents"] if row["Name"] == name]
    if len(found) != 1:
        fail(f"{len(found)} agents named {name}")
    return found[0]


def check_agents(city, provider, loaded):
    """The named sessions, the agents' routes and patches, and their channels."""
    expect(
        [(row["Name"], row["Template"], row["Mode"]) for row in loaded["NamedSessions"]],
        [
            ("mayor", "weforge-method.mayor", "always"),
            ("liaison", "weforge-method.liaison", "always"),
        ],
        "named sessions",
    )
    for written in city.glob("*.toml"):
        if "agent" in tomllib.loads(written.read_text()):
            fail(f"{written.name} declares an agent")
    patches = {
        row["name"]: row
        for row in tomllib.loads((DEFAULTS / f"{provider}.toml").read_text())["patches"]["agent"]
    }
    for name, patch in (
        ("mayor", patches["weforge-method.mayor"]),
        ("liaison", patches["weforge-method.liaison"]),
        ("dog", patches["bd.dog"]),
    ):
        got = agent(loaded, name)
        expect(got["OptionDefaults"], patch["option_defaults"], f"{name}'s route")
        advisory = patch.get("context_advisory")
        if advisory:
            expect(got["ContextAdvisory"]["Enabled"], True, f"{name}'s advisory")
            expect(got["ContextAdvisory"]["WindowTokens"], advisory["window_tokens"], name)
            expect(
                [tier["Threshold"] for tier in got["ContextAdvisory"]["Tiers"]],
                [tier["threshold"] for tier in advisory["tiers"]],
                f"{name}'s advisory tiers",
            )
    expect(agent(loaded, "mayor")["WakeMode"], "fresh", "the Mayor's wake mode")
    check_provider_row(city, provider, loaded)
    for name in ("mayor", "liaison", "dog"):
        servers = shown(city, "mcp", "list", "--agent", name).get("servers") or []
        if name != "dog" and not servers:
            fail(f"{name} has no channel")
        for server in servers:
            for key, value in (server.get("env") or {}).items():
                if not value or "{{" in value or "$" in value:
                    fail(f"{name}'s {server['name']} has env {key}={value!r}")


def check_provider_row(city, provider, loaded):
    routes = tomllib.loads((city / "routes.toml").read_text())
    expect(
        loaded["Providers"][provider]["OptionDefaults"],
        routes["providers"][provider]["option_defaults"],
        f"the {provider} row of routes.toml",
    )


def check_route_tool(city, provider):
    """`policy apply` writes the file city.toml includes, and Gas City loads it
    over the defaults."""
    # Upkeep a class down, so that the dog's row differs from the defaults'.
    table = city / "capacity.toml"
    lowered = table.read_text().replace(
        "[kinds.upkeep]\n", '[kinds.upkeep]\ntier = "lightweight"\n'
    )
    table.write_text(lowered)
    done = run("weforge-policy", "--city", str(city), "apply", ok=False)
    wrote = f"wrote: {city / 'routes.toml'}"
    if wrote not in done.stdout.splitlines():
        fail(f"apply did not write the root file:\n{done.stdout}{done.stderr}")
    if (city / ".gc/weforge-capacity/routes.toml").exists():
        fail("apply wrote a second fragment in the state directory")
    loaded = config(city)
    rows = tomllib.loads((city / "routes.toml").read_text())["patches"]["agent"]
    named = {row["name"].rsplit(".", 1)[-1]: row for row in rows}
    for name in ("mayor", "liaison", "dog"):
        expect(
            agent(loaded, name)["OptionDefaults"],
            named[name]["option_defaults"],
            f"{name}'s row of routes.toml",
        )
    check_provider_row(city, provider, loaded)
    defaults = tomllib.loads((DEFAULTS / f"{provider}.toml").read_text())
    [dog] = [row for row in defaults["patches"]["agent"] if row["name"] == "bd.dog"]
    if named["dog"]["option_defaults"] == dog["option_defaults"]:
        fail("the dog's row is the defaults', so it proves no order between them")


def check_doctor(city):
    """The doctor's three checks pass a city as gc made it, and its facts."""
    facts = city / "template-fragments/city-facts.template.md"
    facts.write_text(
        '{{ define "city-facts" }}This city.{{ end }}\n'
        '{{ define "mayor-slash-note-claude" }}x{{ end }}\n'
    )
    for check in ("remainder", "template-names", "feature-type"):
        run("weforge-settings", check, "--city", str(city))
    facts.unlink()


def table_of(text, head, end):
    start = text.index(f"\n{head}\n")
    return text[start : text.index(end, start)]


def check_overrides(city):
    """A table in overrides.toml wins over the defaults; city.toml's does not."""
    city_toml, overrides = city / "city.toml", city / "overrides.toml"
    kept = city_toml.read_text(), overrides.read_text()
    city_toml.write_text(kept[0] + '\n[session]\nnudge_poll_interval = "99s"\n')
    check_tables(city, 8, "60s", "30s")
    # An owner restates each table whole, with one value changed.
    defaults = (DEFAULTS / "city.toml").read_text()
    orders = table_of(defaults, "[orders]", "\n[beads.policies.order_tracking]")
    daemon = table_of(defaults, "[daemon]", "\n# A session's nudge poller")
    orders = orders.replace("max_dispatches_per_tick = 8", "max_dispatches_per_tick = 10")
    daemon = daemon.replace('patrol_interval = "60s"', 'patrol_interval = "45s"')
    overrides.write_text(
        kept[1] + orders + daemon + '\n[session]\nnudge_poll_interval = "45s"\n'
    )
    loaded = check_tables(city, 10, "45s", "45s")
    check_capacity(city, loaded["Orders"], 45)
    city_toml.write_text(kept[0])
    overrides.write_text(kept[1])


def check_copy(provider):
    city = ROOT / provider
    city.mkdir()
    CITIES.append(city)
    (city / "factory").symlink_to(FACTORY)
    run(
        "gc", "init", "--from", str(city / "factory/template" / provider),
        "--skip-provider-readiness", "--no-start", str(city),
    )
    gc(city, "lint", str(city))
    imports = gc(city, "import", "check").stdout
    if "0 remote import(s)" not in imports:
        fail(f"a remote import: {imports}")
    lock = city / "packs.lock"
    if lock.exists():
        expect(sorted(tomllib.loads(lock.read_text())), ["schema"], "packs.lock")
    loaded = check_tables(city, 8, "60s", "30s")
    check_agents(city, provider, loaded)
    check_doctor(city)
    check_capacity(city, loaded["Orders"], 60)
    check_overrides(city)
    check_route_tool(city, provider)

    unlinked = ROOT / f"{provider}-unlinked"
    CITIES.append(unlinked)
    done = run(
        "gc", "init", "--from", str(FACTORY / "template" / provider),
        "--skip-provider-readiness", "--no-start", str(unlinked), ok=False,
    )
    if done.returncode == 0:
        fail("gc init succeeded in a city with no factory link")
    print(f"{provider}: ok")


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
        if str(ROOT).encode() + b"/" in line and b"template-check" not in line:
            found.append((int(entry.name), line.replace(b"\0", b" ").decode()))
    return found


def stop_stores():
    for city in CITIES:
        if (city / "city.toml").exists():
            gc(city, "stop", ok=False)
    deadline = time.monotonic() + 30
    while running() and time.monotonic() < deadline:
        time.sleep(1)


FACTORY.mkdir()
(FACTORY / "packs").symlink_to(PACKS)
(FACTORY / "template").symlink_to(TEMPLATE)
(FACTORY / "defaults").symlink_to(DEFAULTS)
run("dolt", "config", "--global", "--add", "user.name", "factory")
run("dolt", "config", "--global", "--add", "user.email", "factory@example.invalid")
try:
    for copy in ("claude", "codex"):
        check_copy(copy)
finally:
    stop_stores()
    left = running()
if left:
    fail(f"processes left running: {left}")
