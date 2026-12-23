# The machine module's declaration of a city, evaluated without a machine, and
# the acts it runs as the city's account, run in a scratch home. What needs the
# account itself, its boundary and the start at boot, is a virtual machine's to
# show.
{
  lib,
  runCommand,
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
assert holds "an account given the factory gains a city's settings" (
  !(lib.any (step: given.config.system.activationScripts ? ${step}) steps)
  && given.config.users.users.adopter.linger
);
assert holds "a city beside an account is not refused" (says both [
  "one city"
  "ADR 0045"
]);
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

    touch "$out"
  ''
