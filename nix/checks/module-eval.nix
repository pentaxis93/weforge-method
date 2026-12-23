# The machine module's declaration of a city, evaluated without a machine, and
# the acts it runs as the city's account, run in a scratch home. What needs the
# account itself, its boundary and the start at boot, is a virtual machine's to
# show.
{
  lib,
  runCommand,
  coreutils,
  git,
  python3,
  nixosSystem,
  system,
  module,
}:
let
  identities = {
    git = {
      name = "Alpha City";
      email = "alpha@example.invalid";
    };
    dolt = {
      name = "Alpha's stores";
      email = "stores@example.invalid";
    };
  };
  base = {
    boot.isContainer = true;
    system.stateVersion = "26.05";
  };
  machine =
    settings:
    nixosSystem {
      inherit system;
      modules = [
        module
        base
        settings
      ];
    };
  declare = city: { weforge.factory.city = identities // { name = "alpha"; } // city; };

  declared = machine (declare { });
  named = machine (declare {
    port = 18372;
  });
  given = machine {
    users.users.adopter.isNormalUser = true;
    weforge.factory.accounts = [ "adopter" ];
  };
  both = machine {
    imports = [ (declare { }) ];
    users.users.adopter.isNormalUser = true;
    weforge.factory.accounts = [ "adopter" ];
  };
  lateUsers = machine {
    imports = [ (declare { }) ];
    services.userborn.enable = true;
  };

  declaredWith =
    settings:
    machine {
      imports = [
        (declare { })
        settings
      ];
    };
  grouped = declaredWith { users.users.alpha.extraGroups = [ "wheel" ]; };
  listed = declaredWith { users.groups.wheel.members = [ "alpha" ]; };
  regrouped = declaredWith { users.users.alpha.group = lib.mkForce "wheel"; };

  # A service that puts the account it serves in its readers' group, as the
  # GitHub App's minter does.
  served = {
    users.groups.readers.members = [ "alpha" ];
  };
  admitted = machine {
    imports = [
      (declare { allowedGroups = [ "readers" ]; })
      served
    ];
  };
  # A name in the list is refused where its group carries a right, whether or
  # not the city is in it.
  admits = group: settings: says (declaredWith {
    imports = [ settings ];
    weforge.factory.city.allowedGroups = [ group ];
  }) [ "allowedGroups" group "administrator" ];

  # A group the system calls by another name than its key.
  renamed =
    allowed:
    declaredWith {
      users.groups.readers = {
        name = "operators";
        members = [ "alpha" ];
      };
      weforge.factory.city.allowedGroups = [ allowed ];
    };

  config = declared.config;
  account = config.users.users.alpha;
  refusals = m: map (a: a.message) (lib.filter (a: !a.assertion) m.config.assertions);
  says = m: words: lib.any (message: lib.all (word: lib.hasInfix word message) words) (refusals m);
  acts = m: m.config.system.build.weforgeCitySettings;
  steps = [
    "weforge-city-port"
    "weforge-city-git"
    "weforge-city-dolt"
  ];

  # The city's unit runs the accounts' script, within what it does on failure.
  install = given.config.systemd.services."weforge-factory-install-adopter".serviceConfig.ExecStart;
  cityInstall = config.systemd.services."weforge-factory-install-alpha".serviceConfig.ExecStart;
  # The module's own of a set, so that an act added later is held here too.
  ours = set: lib.filter (lib.hasPrefix "weforge") (lib.attrNames set);

  holds = what: condition: lib.assertMsg condition "module-eval check: ${what}";
in
assert holds "a machine that declares no city is changed by the module" (
  (machine { }).config.system.build.toplevel.drvPath == (nixosSystem {
    inherit system;
    modules = [ base ];
  }).config.system.build.toplevel.drvPath
);
assert holds "the city is refused: ${toString (refusals declared)}" (refusals declared == [ ]);
assert holds "the city's account is no system account" (
  account.isSystemUser && !account.isNormalUser && account.uid == null
);
assert holds "the city's group" (account.group == "alpha" && config.users.groups ? alpha);
assert holds "the city's home" (
  account.home == "/var/lib/weforge-factory/alpha" && account.createHome
);
assert holds "the home's mode" (account.homeMode == "0700");
assert holds "the city's shell" (account.shell == "${declared.pkgs.bashInteractive}/bin/bash");
assert holds "the city's password is not locked" (account.hashedPassword == "!");
assert holds "the city is in other groups" (account.extraGroups == [ ]);
assert holds "the city does not linger" account.linger;
assert holds "the city is given no factory" (
  config.systemd.services."weforge-factory-install-alpha".serviceConfig.User == "alpha"
  && lib.hasInfix "alpha)" config.environment.extraInit
);
assert holds "a settings step depends on more than the users" (
  lib.all (step: config.system.activationScripts.${step}.deps == [ "users" ]) steps
);
assert holds "the city has an activation step this check does not hold" (
  ours config.system.activationScripts == lib.sort lib.lessThan steps
);
assert holds "the city has a service this check does not hold" (
  ours config.systemd.services == [ "weforge-factory-install-alpha" ]
);
assert holds "an account given the factory gains a city's settings" (
  !(lib.any (step: given.config.system.activationScripts ? ${step}) steps)
  && given.config.users.users.adopter.linger
);
assert holds "a city beside an account is not refused" (says both [
  "one city"
  "ADR 0045"
]);
assert holds "a city named for one of NixOS's groups is not refused" (
  says (machine (declare { name = "wheel"; })) [ "wheel" "another name" ]
);
assert holds "a city whose name would leave the factory's directory is not refused" (
  says (machine (declare { name = ".."; })) [ "weforge.factory.city.name" ]
);
assert holds "a city put in another group is not refused" (
  lib.all (m: says m [ "wheel" "allowedGroups does not name" ]) [
    grouped
    listed
    regrouped
  ]
  && says (declaredWith served) [ "readers" "allowedGroups does not name" ]
);
assert holds "a city in a group its declaration names is refused: ${toString (refusals admitted)}" (
  refusals admitted == [ ]
  && lib.elem "alpha" admitted.config.users.groups.readers.members
  && admitted.config.users.users.alpha.extraGroups == [ ]
);
assert holds "a group named beside the one the city is in lets that one in" (
  says (machine {
    imports = [
      (declare { allowedGroups = [ "reader" ]; })
      served
    ];
  }) [ "readers" "allowedGroups does not name" ]
);
assert holds "a group is let in by its key, which is not its name" (
  says (renamed "readers") [ "operators" "allowedGroups does not name" ]
);
assert holds "a group named by its name is refused: ${toString (refusals (renamed "operators"))}" (
  refusals (renamed "operators") == [ ]
);
assert holds "an administrator's group can be named by a name of its own" (
  admits "admins" { users.groups.wheel.name = "admins"; }
);
assert holds "a right given to the city's account or its group is not refused" (
  lib.all (settings: says (declaredWith settings) [ "alpha" "take it out of the rule" ]) [
    {
      security.sudo.extraRules = [
        {
          users = [ "alpha" ];
          commands = [ "ALL" ];
        }
      ];
    }
    {
      security.sudo.extraRules = [
        {
          groups = [ "alpha" ];
          commands = [ "ALL" ];
        }
      ];
    }
    {
      security.sudo.enable = false;
      security.sudo-rs.enable = true;
      security.sudo-rs.extraRules = [
        {
          users = [ "alpha" ];
          commands = [ "ALL" ];
        }
      ];
    }
    {
      security.doas.enable = true;
      security.doas.extraRules = [ { groups = [ "alpha" ]; } ];
    }
    { nix.settings.trusted-users = [ "alpha" ]; }
    { nix.settings.trusted-users = [ "@alpha" ]; }
    { nix.settings.trusted-users = [ "*" ]; }
    { nix.settings.trusted-users = [ "root alpha" ]; }
    { nix.settings.extra-trusted-users = [ "alpha" ]; }
    { nix.settings.extra-trusted-users = "root @alpha"; }
  ]
);
assert holds "a rule of a program that is not enabled refuses the city" (
  refusals (declaredWith {
    security.doas.extraRules = [ { users = [ "alpha" ]; } ];
  }) == [ ]
);
assert holds "a rule for a group refuses the one its key names by another name" (
  refusals (declaredWith {
    users.groups.operators = {
      name = "readers";
      members = [ "alpha" ];
    };
    security.sudo.extraRules = [
      {
        groups = [ "operators" ];
        commands = [ "ALL" ];
      }
    ];
    weforge.factory.city.allowedGroups = [ "readers" ];
  }) == [ ]
);
assert holds "a city named for the name of another module's group is not refused" (
  says (declaredWith { users.groups.keepers.name = "alpha"; }) [ "alpha" "another name" ]
);
assert holds "an administrator's group can be named" (
  lib.all (group: admits group { }) [
    "wheel"
    "root"
    "disk"
    "docker"
    "podman"
    "incus-admin"
  ]
  && admits "operators" {
    users.groups.operators = { };
    security.sudo.extraRules = [
      {
        groups = [ "operators" ];
        commands = [ "ALL" ];
      }
    ];
  }
  && admits "builders" {
    users.groups.builders = { };
    nix.settings.trusted-users = [ "@builders" ];
  }
);
assert holds "a city named for a group another module declares is not refused" (
  says (machine {
    imports = [
      (declare { name = "keepers"; })
      { users.groups.keepers = { }; }
    ];
  }) [ "keepers" "another name" ]
);
assert holds "a port the city cannot listen on is not refused" (
  says (machine (declare { port = 0; })) [ "weforge.factory.city.port" ]
  && says (machine (declare { port = 80; })) [ "weforge.factory.city.port" ]
);
assert holds "a city whose account is made after activation is not refused" (
  says lateUsers [ "userborn" ]
);
runCommand "weforge-module-eval"
  {
    nativeBuildInputs = [
      git
      python3
    ];
  }
  ''
    fail() { echo "module-eval check: $*" >&2; exit 1; }
    # As the module runs an act: with no environment but the account's home.
    act() { env -i HOME="$home" "$1"; }
    port_of() {
      python3 -c 'import sys, tomllib; print(tomllib.load(open(sys.argv[1], "rb"))["supervisor"]["port"])' \
        "$home/.gc/supervisor.toml"
    }
    fresh() { home=$TMPDIR/$1; mkdir "$home"; }

    fresh defaulted
    act ${(acts declared).port}
    [ "$(port_of)" = 8372 ] || fail "the default port written: $(port_of)"

    fresh named
    act ${(acts named).port}
    [ "$(port_of)" = 18372 ] || fail "the named port written: $(port_of)"

    act ${(acts named).git}
    act ${(acts named).dolt}
    [ "$(git config --file "$home/.gitconfig" user.name)" = 'Alpha City' ] || fail "git's name"
    [ "$(git config --file "$home/.gitconfig" user.email)" = alpha@example.invalid ] || fail "git's address"
    python3 - "$home/.dolt/config_global.json" <<'PY' || fail "Dolt's identity"
    import json, sys
    found = json.load(open(sys.argv[1]))
    assert found["user.name"] == "Alpha's stores", found
    assert found["user.email"] == "stores@example.invalid", found
    PY

    # Each act has one write of each kind, and its question stands before it.
    # An act runs at every rebuild: asking first is what leaves the account's own.
    asks() {
      [ "$(grep -c -F -- "$3" "$1")" = 1 ] || fail "$1 does not write by '$3' exactly once"
      question=$(grep -n -F -m 1 -- "$2" "$1" | cut -d: -f1)
      write=$(grep -n -F -m 1 -- "$3" "$1" | cut -d: -f1)
      [ -n "$question" ] && [ "$question" -lt "$write" ] || fail "$1 writes by '$3' without asking '$2' first"
    }
    asks ${install} '[ ! -e "$profile" ]' 'nix-env --profile'
    asks ${install} '[ ! -e "$2" ]' 'ln -s'
    grep -q -F -- city-port.py ${(acts declared).port} || fail "the port's act is another program"
    asks ${../city-port.py} 'if any(key.lower() == "port"' 'os.replace('
    asks ${(acts declared).git} 'config --get "$1"' 'config --file "$HOME/.gitconfig" --add'
    asks ${(acts declared).dolt} 'config --global --get "$1"' 'config --global --add'

    every_act() {
      act ${(acts declared).port}
      act ${(acts declared).git}
      act ${(acts declared).dolt}
    }
    held() { (cd "$home" && find . \( -type f -o -type l \) ! -path './.dolt/eventsData/*' | sort |
      while read -r file; do printf '%s %s\n' "$file" "$(readlink "$file" || sha256sum < "$file")"; done); }

    # What the account set for itself, its git address in another of its files.
    fresh changed
    mkdir -p "$home/.gc" "$home/.dolt" "$home/.config/git" "$home/.local/state/nix/profiles" \
      "$home/.config/systemd/user/default.target.wants"
    printf '[supervisor]\nport = 9100 # its own\n' > "$home/.gc/supervisor.toml"
    printf '[user]\n\tname = Its Own\n' > "$home/.gitconfig"
    printf '[user]\n\temail = own@example.invalid\n' > "$home/.config/git/config"
    printf '{"user.name":"Its Own","user.email":"own@example.invalid"}' > "$home/.dolt/config_global.json"
    ln -s /the/build/an/upgrade/set "$home/.local/state/nix/profiles/weforge-factory"
    echo 'its own unit' > "$home/.config/systemd/user/weforge-factory.service"
    ln -s ../weforge-factory.service "$home/.config/systemd/user/default.target.wants/weforge-factory.service"
    before=$(held)
    for rebuild in first second; do
      every_act
      env -i HOME="$home" PATH=${coreutils}/bin ${cityInstall}
      [ "$(held)" = "$before" ] || fail "the $rebuild rebuild changed what the account set: $(held)"
    done

    # What a file already holds stays beside what is added.
    fresh partial
    mkdir -p "$home/.gc" "$home/.dolt"
    printf '# kept\n[supervisor]\nbind = "127.0.0.1"\n\n[api]\nport = 1\n' > "$home/.gc/supervisor.toml"
    printf '{"metrics.disabled":"true","user.name":"Its Own"}' > "$home/.dolt/config_global.json"
    printf '[alias]\n\tst = status\n' > "$home/.gitconfig"
    every_act
    python3 - "$home" <<'PY' || fail "what a file held"
    import json, pathlib, sys, tomllib
    home = pathlib.Path(sys.argv[1])
    text = (home / ".gc/supervisor.toml").read_text()
    assert "# kept\n" in text, text
    assert tomllib.loads(text) == {
        "supervisor": {"bind": "127.0.0.1", "port": 8372},
        "api": {"port": 1},
    }, text
    found = json.loads((home / ".dolt/config_global.json").read_text())
    assert found == {
        "metrics.disabled": "true",
        "user.name": "Its Own",
        "user.email": "stores@example.invalid",
    }, found
    PY
    [ "$(git config --file "$home/.gitconfig" alias.st)" = status ] || fail "git's other settings"

    # A file that cannot be read is left as it is, and the act says so.
    fresh broken
    mkdir -p "$home/.gc" "$home/.dolt"
    echo '[broken' > "$home/.gc/supervisor.toml"
    echo '[broken' > "$home/.gitconfig"
    echo '{broken' > "$home/.dolt/config_global.json"
    before=$(held)
    for broken in ${(acts declared).port} ${(acts declared).git} ${(acts declared).dolt}; do
      if said=$(act "$broken" 2>&1); then fail "$broken took a file it cannot read"; fi
      case $said in
      *weforge-factory:*rebuild*) ;;
      *) fail "$broken does not say what to do: $said" ;;
      esac
    done
    [ "$(held)" = "$before" ] || fail "a file that cannot be read was changed: $(held)"

    # TOML lets a table's name be quoted.
    fresh quoted
    mkdir -p "$home/.gc"
    printf '["supervisor"]\nbind = "127.0.0.1"\n' > "$home/.gc/supervisor.toml"
    act ${(acts declared).port}
    [ "$(port_of)" = 8372 ] || fail "the port under a quoted header"

    # What no settings file grows to is not read into memory.
    fresh large
    mkdir -p "$home/.gc"
    truncate -s 2M "$home/.gc/supervisor.toml"
    if said=$(act ${(acts declared).port} 2>&1); then fail "a file of two megabytes was read"; fi
    case $said in *'too large'*) ;; *) fail "a large file: $said" ;; esac

    # An identity given only where the city works is not overridden.
    fresh conditional
    printf '[includeIf "gitdir:~/cities/"]\n\tpath = mine\n' > "$home/.gitconfig"
    printf '[user]\n\tname = Where It Works\n' > "$home/mine"
    before=$(held)
    said=$(act ${(acts declared).git} 2>&1) || fail "a conditional include: $said"
    [ "$(held)" = "$before" ] || fail "a conditional identity was overridden: $(held)"
    case $said in *weforge-factory:*user.name*) ;; *) fail "a name not written is not told: $said" ;; esac

    # Gas City reads a table's name in either case, so a second would contest it.
    fresh cased
    mkdir -p "$home/.gc"
    printf '[Supervisor]\nPort = 19999\n' > "$home/.gc/supervisor.toml"
    before=$(held)
    act ${(acts declared).port}
    [ "$(held)" = "$before" ] || fail "a port written in another case: $(cat "$home/.gc/supervisor.toml")"

    # What a city leaves where the factory's files go costs a line, and its
    # machine's switch still succeeds.
    fresh obstructed
    mkdir -p "$home/.config/systemd/user" "$home/.local/state/nix/profiles"
    ln -s /a/build "$home/.local/state/nix/profiles/weforge-factory"
    echo in the way > "$home/.config/systemd/user/default.target.wants"
    said=$(env -i HOME="$home" PATH=${coreutils}/bin ${cityInstall} 2>&1) ||
      fail "the city's install failed its unit: $said"
    case $said in *weforge-factory:*) ;; *) fail "the city's install said nothing: $said" ;; esac

    # A step whose act cannot be run at all, here for want of the account,
    # leaves activation, which traps every failure, to succeed.
    ${lib.concatMapStrings (step: ''
      cat > step <<'STEP'
      ${config.system.activationScripts.${step}.text}
      STEP
      said=$(bash -c 'trap "exit 9" ERR; . ./step' 2>&1) || fail "${step} fails the activation: $said"
      case $said in *"was not written"*) ;; *) fail "${step} says nothing when it fails: $said" ;; esac
    '') steps}

    touch "$out"
  ''
