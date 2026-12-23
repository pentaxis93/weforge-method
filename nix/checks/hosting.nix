# The hosting check: a virtual machine whose city, `alpha`, the machine module
# declares, beside one ordinary account. It holds the city to its own account
# and its declared port, to no administrator's right, to a home closed both
# ways, to a stop that is the city's alone, to a start at boot, and to a rebuild
# that leaves what the account changed. It is a package and not one of `checks`,
# since it takes a virtual machine and many minutes: `nix build .#hosting-check`.
{
  testers,
  callPackage,
  writeShellScript,
  module,
  factory,
}:
let
  second = callPackage ./second-build.nix { inherit factory; };
  port = 18372;

  # Run as the city's account: a city made as the definition makes one, with a
  # stand-in agent, and registered. No `dolt config` is run by hand. No harness
  # is ever logged in.
  makeCity = writeShellScript "hosting-make-city" ''
    set -eu
    city=$HOME/cities/alpha
    mkdir -p "$city"
    ln -s "$HOME/.local/state/nix/profiles/weforge-factory" "$city/factory"
    gc init --from "$city/factory/template/claude" \
      --skip-provider-readiness --no-start "$city" </dev/null
    mkdir -p "$city/agents/standin"
    printf 'scope = "city"\nprovider = "standin"\n' > "$city/agents/standin/agent.toml"
    echo 'Stand by.' > "$city/agents/standin/prompt.template.md"
    # Kept running by the supervisor, so that its process shows, after a stop
    # or a boot, that the city was taken up again.
    cat >> "$city/overrides.toml" <<'TOML'

    [providers.standin]
    command = "sh"
    args = ["-c", "exec sleep 31001"]
    prompt_mode = "none"
    process_names = ["sh", "sleep"]

    [[named_session]]
    name = "standin"
    template = "standin"
    mode = "always"
    TOML
    gc register "$city" </dev/null
  '';
in
testers.runNixOSTest {
  name = "weforge-factory-hosting";
  meta.timeout = 3600;

  nodes.machine = {
    imports = [ module ];
    weforge.factory.city = {
      name = "alpha";
      inherit port;
      git = {
        name = "Alpha City";
        email = "alpha@example.invalid";
      };
      dolt = {
        name = "Alpha City";
        email = "alpha@example.invalid";
      };
    };
    users.users.visitor.isNormalUser = true;
    # The rebuild below switches the machine, which the test framework
    # otherwise leaves out.
    system.switch.enable = true;
    virtualisation = {
      additionalPaths = [ second ];
      memorySize = 8192;
      cores = 4;
      diskSize = 8192;
    };
  };

  testScript = ''
    import re
    import shlex
    import tomllib

    HOME = "/var/lib/weforge-factory/alpha"
    CITY = f"{HOME}/cities/alpha"
    PROFILE = f"{HOME}/.local/state/nix/profiles/weforge-factory"
    UNIT = "weforge-factory.service"


    def as_user(user, command):
        script = f"export XDG_RUNTIME_DIR=/run/user/$(id -u); {command}"
        return f"su - {user} -c {shlex.quote(script)}"


    def alpha(command):
        return as_user("alpha", command)


    def visitor(command):
        return as_user("visitor", command)


    def pids(user, pattern):
        return machine.succeed(f"pgrep -u {user} -f {shlex.quote(pattern)}").split()


    def gone(user, pattern):
        # pgrep's status 1 is its word that nothing matched; any other but that
        # is no evidence that nothing runs.
        status, found = machine.execute(f"pgrep -u {user} -f {shlex.quote(pattern)}")
        assert status == 1, (pattern, status, found)


    def sleeper(seconds):
        # The sleep itself, not what names it on its command line.
        return f"^[^ ]*sleep {seconds}$"


    def nobody_logged_in():
        # The account's own manager is listed too, as a session of its class.
        # The columns are the session, uid, user, seat, leader and class.
        rows = machine.succeed("loginctl list-sessions --no-legend").splitlines()
        logins = [
            row
            for row in map(str.split, rows)
            if row[2] == "alpha" and not row[5].startswith("manager")
        ]
        assert not logins, logins


    def started_by_itself():
        machine.wait_for_unit("multi-user.target")
        machine.wait_until_succeeds("pgrep -u alpha -f 'supervisor run'", timeout=600)
        nobody_logged_in()


    def city_answers():
        for command in (
            "gc supervisor status | grep -q 'is running'",
            f"gc cities | grep -qF {CITY}",
            f"gc --city {CITY} bd list --json >/dev/null",
            "tmux -L alpha list-sessions",
        ):
            machine.wait_until_succeeds(alpha(command), timeout=600)
        for pattern in ("dolt sql-server", sleeper(31001)):
            machine.wait_until_succeeds(f"pgrep -u alpha -f '{pattern}'", timeout=600)


    def of_the_city():
        """The account's processes that work in the city or name it."""
        # A line for each: its pid, its working directory and its arguments.
        # The matching is done here, since the driver's shell fails a pipeline
        # whose reader has stopped early. pgrep's status 1 alone says that the
        # account has none, and a process that cannot be read is passed over
        # only once it has gone, or is a zombie.
        listed = machine.succeed(
            "ids=$(pgrep -u alpha) || [ $? = 1 ]; "
            "for p in $ids; do "
            "if cwd=$(readlink /proc/$p/cwd) && args=$(tr '\\0\\n' '\\t ' < /proc/$p/cmdline); "
            "then printf '%s\\t%s\\t%s\\n' $p \"$cwd\" \"$args\"; "
            "elif [ -e /proc/$p ] && ! grep -qs '^State:.Z' /proc/$p/status; "
            "then echo \"process $p could not be read\" >&2; exit 1; fi; done"
        )
        return [
            line
            for line in listed.splitlines()
            if any(
                value == CITY or value.startswith(f"{CITY}/")
                for value in line.split("\t")[1:]
            )
        ]


    with subtest("in its own account, on its port, with nobody logged in"):
        started_by_itself()
        uid = machine.succeed("id -u alpha").strip()
        machine.succeed(f"systemctl is-active user@{uid}.service")
        machine.succeed("test -e /var/lib/systemd/linger/alpha")
        mode = machine.succeed(f"stat -c '%a %U %G' {HOME}").strip()
        assert mode == "700 alpha alpha", mode
        assert int(uid) < 1000, uid
        machine.succeed(alpha(f"systemctl --user is-active {UNIT}"))
        machine.wait_until_succeeds(alpha("gc supervisor status | grep -q 'is running'"), timeout=600)
        listening = machine.succeed("ss -ltnpe").splitlines()
        own = [row for row in listening if ":${toString port} " in row]
        assert own and all(f"uid:{uid} " in row for row in own), listening
        assert not any(":8372 " in row for row in listening), listening

    with subtest("the city answers from its own account"):
        machine.succeed(alpha("${makeCity}"), timeout=900)
        city_answers()

    with subtest("no administrator's right"):
        groups = machine.succeed(alpha("id -G")).split()
        assert groups == [machine.succeed("id -g alpha").strip()], groups
        machine.fail(alpha("sudo -n true"))
        control = machine.succeed("LC_ALL=C sudo -n -l -U root")
        assert "ALL" in control, control
        rules = machine.succeed("LC_ALL=C sudo -n -l -U alpha 2>&1 || true")
        assert "is not allowed to run sudo" in rules, rules

    with subtest("neither reads the other's home"):
        machine.succeed(visitor("echo its own > note"))
        machine.succeed(alpha("echo its own > note"))
        for reader, home in ((alpha, "/home/visitor"), (visitor, HOME)):
            for command in (f"ls {home}", f"cat {home}/note", f"cd {home}"):
                status, said = machine.execute(reader(f"LC_ALL=C; export LC_ALL; {command} 2>&1"))
                assert status != 0 and "Permission denied" in said, (command, status, said)
        machine.succeed(alpha("rm note"))

    with subtest("the stop is the city's"):
        machine.succeed("systemd-run --unit=visitor-sleep --uid=visitor sleep 31004")
        machine.succeed(f"systemd-run --unit=alpha-sleep --uid=alpha --working-directory={HOME} sleep 31002")
        machine.succeed(
            f"systemd-run --unit=alpha-tmux --uid=alpha --working-directory={HOME} "
            f"--property=Type=forking {PROFILE}/bin/tmux -L mine new-session -d "
            "/run/current-system/sw/bin/sleep 31003"
        )
        for pattern in (sleeper(31002), sleeper(31003)):
            machine.wait_until_succeeds(f"pgrep -u alpha -f '{pattern}'")
        others = [
            ("visitor", sleeper(31004)),
            ("alpha", sleeper(31002)),
            ("alpha", sleeper(31003)),
            ("alpha", "tmux -L mine"),
        ]
        before = [pids(user, pattern) for user, pattern in others]
        for pattern in ("supervisor run", "dolt sql-server", sleeper(31001)):
            pids("alpha", pattern)
        machine.succeed(alpha("tmux -L alpha list-sessions"))
        assert of_the_city(), "nothing of the city was seen running before its stop"

        said = machine.succeed(
            alpha(f"{PROFILE}/libexec/weforge-factory-stop 2>&1"), timeout=900
        )
        assert f"Stopped the city at {CITY}." in said, said
        for pattern in ("supervisor run", "dolt sql-server", sleeper(31001)):
            gone("alpha", pattern)
        machine.fail(alpha("tmux -L alpha list-sessions"))
        left = of_the_city()
        assert not left, left
        after = [pids(user, pattern) for user, pattern in others]
        assert after == before, (before, after)

        machine.succeed(alpha(f"systemctl --user start {UNIT}"), timeout=600)
        city_answers()
        restarts = machine.succeed(alpha(f"systemctl --user show -p NRestarts --value {UNIT}")).strip()
        assert restarts == "0", restarts

    with subtest("the home holds the contract's entries and the city, and nothing else"):
        manifest = tomllib.loads(
            machine.succeed(f"cat {PROFILE}/share/weforge-factory/manifest.toml")
        )
        listed = {
            entry["path"].removeprefix("~/")
            for entry in manifest["entry"]
            if entry["path"].startswith("~/")
        } | {"cities"}
        profile = PROFILE.removeprefix(f"{HOME}/")
        generation = re.compile(re.escape(profile) + r"-\d+-link")
        rows = machine.succeed(f"find {HOME} -ignore_readdir_race -mindepth 1 -printf '%y %P\\n'").splitlines()
        kinds = {path: kind for kind, path in (row.split(" ", 1) for row in rows)}


        def unlisted(path):
            parts = path.split("/")
            for at in range(1, len(parts) + 1):
                prefix = "/".join(parts[:at])
                if prefix in listed or generation.fullmatch(prefix):
                    return None
                holds = any(entry.startswith(f"{prefix}/") for entry in listed)
                if not (holds and kinds[prefix] == "d"):
                    return prefix
            return None


        outside = sorted({found for found in map(unlisted, kinds) if found})
        assert not outside, f"outside the manifest: {outside}"
        # What this city's home must hold, each as the contract names it.
        for path, kind in (
            (profile, "l"),
            (f".config/systemd/user/{UNIT}", "l"),
            (f".config/systemd/user/default.target.wants/{UNIT}", "l"),
            (".gc", "d"),
            (".gc/supervisor.toml", "f"),
            (".gitconfig", "f"),
            (".dolt", "d"),
            (f"{profile}-1-link", "l"),
        ):
            assert kinds.get(path) == kind, (path, kind, kinds.get(path))

    with subtest("at boot, by itself"):
        machine.shutdown()
        machine.start()
        started_by_itself()
        city_answers()

    with subtest("a rebuild leaves what the account changed"):
        machine.succeed(
            alpha(
                "git config --global user.name 'Renamed by itself' && "
                "git config --global user.email renamed@example.invalid && "
                "dolt config --global --add user.name 'Renamed by itself' && "
                "dolt config --global --add user.email renamed@example.invalid && "
                "sed -i 's/^port = ${toString port}$/port = 19999/' ~/.gc/supervisor.toml && "
                "grep -qx 'port = 19999' ~/.gc/supervisor.toml && "
                f"nix-env --profile {PROFILE} --set ${second}"
            )
        )


        def held():
            return machine.succeed(
                f"cat {HOME}/.gitconfig {HOME}/.dolt/config_global.json {HOME}/.gc/supervisor.toml; "
                f"readlink -f {PROFILE}"
            )


        changed = held()
        assert changed.strip().endswith("${second}"), changed
        machine.succeed("/run/current-system/bin/switch-to-configuration test >&2", timeout=900)
        assert held() == changed, held()
        # A rebuild with another factory runs this again, as a restart does.
        machine.succeed("systemctl restart weforge-factory-install-alpha.service")
        assert held() == changed, held()

        # A boot activates the configuration too, and the city then starts from
        # what the account set.
        machine.shutdown()
        machine.start()
        started_by_itself()
        assert held() == changed, held()
        city_answers()
        machine.wait_until_succeeds("test -n \"$(ss -ltnH 'sport = :19999')\"", timeout=600)
        # One listing is judged, and an empty one shows nobody's port.
        holders = machine.succeed("ss -ltnHe 'sport = :19999'").splitlines()
        assert holders and all(f"uid:{uid} " in row for row in holders), holders
  '';
}
