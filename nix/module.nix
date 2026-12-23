# The machine module. An account the machine already has is given the factory,
# as the account contract lists it; or the machine's one city is declared, and
# the module makes its account, gives it the factory the same way, and names it
# in the settings the contract lists. `factory` is the definition's package.
{ factory }:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  inherit (config.weforge.factory) accounts city;
  # Every account given the factory, by either option.
  given = accounts ++ lib.optional (city != null) city.name;
  package = factory pkgs.stdenv.hostPlatform.system;

  # Run as the account. It applies what is absent and changes nothing that is
  # there: a profile an upgrade has moved is never set back.
  install = pkgs.writeShellScript "weforge-factory-install" ''
    set -eu
    profile=$HOME/.local/state/nix/profiles/weforge-factory
    units=$HOME/.config/systemd/user
    changed=
    if [ ! -e "$profile" ] && [ ! -L "$profile" ]; then
      mkdir -p "$(dirname "$profile")"
      ${config.nix.package}/bin/nix-env --profile "$profile" --set ${package}
      changed=1
    fi
    mkdir -p "$units/default.target.wants"
    link() {
      if [ ! -e "$2" ] && [ ! -L "$2" ]; then
        ln -s "$1" "$2"
        changed=1
      fi
    }
    link "$profile/share/systemd/user/weforge-factory.service" "$units/weforge-factory.service"
    link "$units/weforge-factory.service" "$units/default.target.wants/weforge-factory.service"
    # On a switch the account's manager may be running already, and not have
    # seen the unit. Else it starts later and reads it then. A switch that
    # put nothing in place leaves a supervisor its owner stopped as it is.
    export XDG_RUNTIME_DIR=/run/user/$(id -u)
    if [ -n "$changed" ] && [ -S "$XDG_RUNTIME_DIR/systemd/private" ]; then
      ${config.systemd.package}/bin/systemctl --user daemon-reload
      ${config.systemd.package}/bin/systemctl --user start --no-block weforge-factory.service
    fi
  '';

  # The structured settings that give an administrator's right by name, a
  # program's rules only where it is enabled. Text of the configuration's own,
  # polkit, and who owns a privileged socket or wrapper are not read.
  rules = lib.concatMap (program: lib.optionals program.enable program.extraRules) [
    config.security.sudo
    config.security.sudo-rs
    config.security.doas
  ];
  # Nix reads both settings, and names in one string as the names apart.
  trusted = lib.concatMap (lib.splitString " ") (
    lib.filter lib.isString (
      config.nix.settings.trusted-users
      ++ lib.toList (config.nix.settings.extra-trusted-users or [ ])
    )
  );
  trustedGroups = map (lib.removePrefix "@") (lib.filter (lib.hasPrefix "@") trusted);
  ruledGroups = lib.concatMap (rule: rule.groups or [ ]) rules ++ trustedGroups;

  # The groups that carry such a right by what they are: NixOS's own and those
  # whose members reach a root service.
  builtIn =
    lib.attrNames config.ids.gids
    ++ [
      "admin"
      "incus-admin"
      "lxd"
      "podman"
      "sudo"
    ];
  # And the groups the settings above name. The system calls a group by its
  # `name`, which need not be its key's: a built-in group may be declared under
  # its key with another, and a setting names a group by what it is called.
  administrators =
    builtIn
    ++ lib.mapAttrsToList (_: group: group.name) (
      lib.filterAttrs (key: _: lib.elem key builtIn) config.users.groups
    )
    ++ ruledGroups;

  # Whether those settings name the city's account or its own group, which bear
  # one name. To Nix, "*" is every account.
  cityRuled =
    lib.elem city.name (ruledGroups ++ lib.concatMap (rule: rule.users or [ ]) rules ++ trusted)
    || lib.elem "*" trusted;

  # What the configuration puts the city's account in, beside its own group.
  otherGroups = lib.remove city.name (
    [ config.users.users.${city.name}.group ]
    ++ map (group: group.name) (
      lib.filter (group: lib.elem city.name group.members) (lib.attrValues config.users.groups)
    )
  );
  unnamed = lib.subtractLists city.allowedGroups otherGroups;
  forbidden = lib.intersectLists administrators city.allowedGroups;

  # The accounts' install, for the city: what the account leaves where the
  # factory's files go costs a line and not the machine's switch.
  cityInstall = pkgs.writeShellScript "weforge-factory-install-city" ''
    ${pkgs.coreutils}/bin/timeout --kill-after=5 600 ${install} ||
      echo "weforge-factory: the factory could not be put in place in the city's account; see the lines above, mend what they name and rebuild." >&2
  '';

  # The city's own settings, each an act run as its account at every activation.
  # Each asks for a value by its key and writes it only where the account has
  # none, so that a rebuild never replaces what the account changed. They run in
  # an empty directory: dolt reads any store below the one it is run in.
  settings = {
    port = pkgs.writeShellScript "weforge-city-port" ''
      exec ${pkgs.python3}/bin/python3 -I ${./city-port.py} ${toString city.port}
    '';
    # git is asked what it would use, through the account's other files and its
    # includes, and not one file, so that what is written overrides nothing.
    git = pkgs.writeShellScript "weforge-city-git-identity" ''
      set -eu
      export GIT_CONFIG_NOSYSTEM=1
      cd ${pkgs.emptyDirectory}
      keep() {
        status=0
        ${package}/bin/git config --get "$1" >/dev/null || status=$?
        case $status in
        0) ;;
        1)
          # A conditional include may give it where the city works, and a value
          # written after it would take its place.
          if ${package}/bin/git config --get-regexp '^includeif\.' >/dev/null; then
            echo "weforge-factory: $1 was not written, since a conditional include of the account's git settings may give it where the city works; set it in $HOME/.gitconfig if not." >&2
          else
            ${package}/bin/git config --file "$HOME/.gitconfig" --add "$1" "$2"
          fi
          ;;
        *)
          echo "weforge-factory: git cannot read the account's settings, so $1 was not set; mend the file it names and rebuild." >&2
          exit 1
          ;;
        esac
      }
      keep user.name ${lib.escapeShellArg city.git.name}
      keep user.email ${lib.escapeShellArg city.git.email}
    '';
    # dolt answers the same for a key that is absent and a file it cannot read,
    # and adds nothing to such a file.
    dolt = pkgs.writeShellScript "weforge-city-dolt-identity" ''
      set -eu
      export DOLT_DISABLE_EVENT_FLUSH=1
      cd ${pkgs.emptyDirectory}
      keep() {
        if ! ${package}/bin/dolt config --global --get "$1" >/dev/null 2>&1; then
          if ! ${package}/bin/dolt config --global --add "$1" "$2" >/dev/null; then
            echo "weforge-factory: dolt could not set $1; mend what it names above and rebuild." >&2
            exit 1
          fi
        fi
      }
      keep user.name ${lib.escapeShellArg city.dolt.name}
      keep user.email ${lib.escapeShellArg city.dolt.email}
    '';
  };

  # An act as the city's account, with nothing of the administrator's: no
  # environment, no terminal to read or type into, and an end after a minute,
  # since the account may have put anything where a file is expected. An act
  # that fails says so and leaves the activation to succeed: what a city does to
  # its own files must not hold back its machine's upgrades.
  asCity =
    act:
    let
      account = lib.escapeShellArg city.name;
    in
    ''
      (
        set -o pipefail
        ${pkgs.util-linux}/bin/setsid --wait ${pkgs.coreutils}/bin/timeout --kill-after=5 60 \
          ${pkgs.util-linux}/bin/setpriv --reuid=${account} --regid=${account} --init-groups --no-new-privs \
          ${pkgs.coreutils}/bin/env -i HOME=${lib.escapeShellArg config.users.users.${city.name}.home} \
          ${act} </dev/null 2>&1 | ${pkgs.coreutils}/bin/cat
      ) || echo "weforge-factory: a setting of the city was not written, so this machine runs without it; see the lines above." >&2
    '';

  identity = whose: {
    name = lib.mkOption {
      type = lib.types.str;
      description = "The name in ${whose} identity.";
    };
    email = lib.mkOption {
      type = lib.types.str;
      description = "The address in ${whose} identity.";
    };
  };
in
{
  # So that two modules of one machine may each import this one.
  key = "weforge-method/nix/module.nix";
  _file = ./module.nix;

  options.weforge.factory.accounts = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [ "city" ];
    description = ''
      Accounts given the WeForge factory: the factory's profile, its
      supervisor's unit linked and enabled, lingering on, and the factory's
      bin on the account's PATH. Each is a user this configuration declares.
      Every supervisor listens on the port its account's ~/.gc/supervisor.toml
      names, 8372 where it names none, so two accounts of one machine each
      need a port of their own there.
    '';
  };

  options.weforge.factory.city = lib.mkOption {
    type = lib.types.nullOr (
      lib.types.submodule {
        options = {
          name = lib.mkOption {
            type = lib.types.str;
            example = "alpha";
            description = "The city's account, which the module declares.";
          };
          port = lib.mkOption {
            type = lib.types.port;
            default = 8372;
            description = "The port of the city's supervisor.";
          };
          allowedGroups = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            default = [ ];
            example = [ "weforge-github-token" ];
            description = ''
              The groups beside its own that the city's account may be in,
              where this configuration puts it in them, each by the group's
              `name`. Naming a group here does not put the account in it.

              A group is refused here as carrying an administrator's right
              where it is one of NixOS's own, one whose members reach a root
              service, or one that Nix's trusted users or a rule of an enabled
              sudo, sudo-rs or doas name. A right given by a polkit rule, by
              sudoers, doas or `nix.extraOptions` text of your own, or by the
              group's owning a privileged socket or wrapper is not seen: do not
              name such a group here.
            '';
          };
          git = identity "the city's git";
          dolt = identity "the city's Dolt";
        };
      }
    );
    default = null;
    description = ''
      The machine's one city. The module declares its account, a system account
      with its home at /var/lib/weforge-factory/<name>, closed to others, no
      password, no group but its own and any `allowedGroups` names, and lingering
      on, and gives it the factory as
      `accounts` does. In the account it names the supervisor's port in
      ~/.gc/supervisor.toml and sets the git and Dolt identities, each only
      where the account has none, so that a rebuild leaves what the account
      changed. A machine runs one city, so `accounts` is then empty.

      The city's account is to have no administrator's right. A configuration
      is refused where Nix's trusted users or a rule of an enabled sudo, sudo-rs
      or doas name the account or its own group, or where Nix trusts "*". A
      right given to either by a polkit rule, by sudoers, doas or
      `nix.extraOptions` text of your own, or by owning a privileged socket or
      wrapper is not seen: give them none. A sudo rule made for every account,
      `ALL`, is not refused either.
    '';
  };

  config = lib.mkMerge [
    (lib.mkIf (given != [ ]) {
      warnings = lib.optional (lib.length accounts > 1) ''
        weforge.factory.accounts names ${toString (lib.length accounts)} accounts. Give each but one a port of
        its own in its ~/.gc/supervisor.toml: a second supervisor on 8372 ends and
        is not restarted.
      '';

      users.users = lib.genAttrs given (_: {
        linger = true;
      });

      # A service and not an activation script: setting a profile asks the Nix
      # daemon, which is not yet up when activation runs at boot. It runs before
      # NixOS turns lingering on, which starts the account's manager.
      systemd.services = lib.listToAttrs (
        map (account: {
          name = "weforge-factory-install-${account}";
          value = {
            description = "Give ${account} the WeForge factory";
            wantedBy = [ "multi-user.target" ];
            requires = [ "nix-daemon.socket" ];
            after = [
              "nix-daemon.socket"
              "remote-fs.target"
            ];
            before = [ "linger-users.service" ];
            path = [ pkgs.coreutils ];
            serviceConfig = {
              Type = "oneshot";
              RemainAfterExit = true;
              User = account;
              ExecStart = if city != null && account == city.name then cityInstall else install;
            };
          };
        }) given
      );

      # Ahead of the machine's, so that the account's `gc` is the factory's: a
      # gc of the system would write a unit of its own. The factory's bin holds
      # nothing that NixOS wraps setuid. The path is the profile's, which an
      # upgrade moves.
      environment.extraInit = ''
        case "''${USER-}" in
        ${lib.concatMapStringsSep " | " lib.escapeShellArg given})
          export PATH="$HOME/.local/state/nix/profiles/weforge-factory/bin:$PATH"
          ;;
        esac
      '';
    })

    (lib.mkIf (city != null) {
      assertions = [
        # The name is a directory under the factory's, which activation hands to
        # the account.
        {
          assertion = builtins.match "[a-z_][a-z0-9_-]{0,30}" city.name != null;
          message = "weforge.factory.city.name is \"${city.name}\": name the city in at most 31 small letters, digits, hyphens and underscores, beginning with a letter or an underscore.";
        }
        # A group that something else declares may carry a right, and the city
        # would take it as its own group.
        {
          assertion =
            !(config.ids.uids ? ${city.name} || config.ids.gids ? ${city.name})
            && lib.all (key: key == city.name || config.users.groups.${key}.name != city.name) (
              lib.attrNames config.users.groups
            )
            && lib.all (
              definition:
              toString definition.file == toString ./module.nix || !(definition.value ? ${city.name})
            ) options.users.groups.definitionsWithLocations;
          message = "weforge.factory.city.name is \"${city.name}\", which this configuration or NixOS already gives to a group or keeps for an account, and it may hold an administrator's right: give the city another name.";
        }
        {
          assertion = unnamed == [ ];
          message = "This configuration puts the city's account ${city.name} in ${lib.concatStringsSep ", " unnamed}, which weforge.factory.city.allowedGroups does not name: name it there if the city is to have it, or take the account out of it.";
        }
        {
          assertion = forbidden == [ ];
          message = "weforge.factory.city.allowedGroups names ${lib.concatStringsSep ", " forbidden}, which carries an administrator's right or is one of NixOS's own: take it out of the list, since a city's account is in no such group.";
        }
        {
          assertion = !cityRuled;
          message = "This configuration gives the city's account ${city.name}, or its own group, an administrator's right in a sudo, sudo-rs or doas rule or in Nix's trusted-users or extra-trusted-users, where \"*\" is every account: take it out of the rule or the list, since a city's account has no such right.";
        }
        {
          assertion = city.port >= 1024;
          message = "weforge.factory.city.port is ${toString city.port}, which the city's account cannot listen on: name a port of 1024 or above.";
        }
        {
          assertion = accounts == [ ];
          message = "weforge.factory.city and weforge.factory.accounts are both set, and a machine runs one city (weforge-commons ADR 0045), as an account given the factory does: leave weforge.factory.accounts empty.";
        }
        {
          assertion = !(config.services.userborn.enable || config.systemd.sysusers.enable);
          message = "weforge.factory.city writes the city's settings during activation, and this machine makes its accounts only afterwards, with userborn or systemd-sysusers: leave both off on a city's machine.";
        }
      ];

      users.groups.${city.name} = { };
      users.users.${city.name} = {
        isSystemUser = true;
        group = city.name;
        home = "/var/lib/weforge-factory/${city.name}";
        createHome = true;
        homeMode = "0700";
        shell = "${pkgs.bashInteractive}/bin/bash";
        hashedPassword = "!";
      };

      # Activation, and on nothing but the accounts: at boot and on a switch,
      # every file is there before the account's manager starts the supervisor,
      # which reads its port from one of them.
      system.activationScripts = lib.mapAttrs' (
        key: act: lib.nameValuePair "weforge-city-${key}" (lib.stringAfter [ "users" ] (asCity act))
      ) settings;
      system.build.weforgeCitySettings = settings;
    })
  ];
}
