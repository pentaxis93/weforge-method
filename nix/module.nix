# The machine module: a named account is given the factory, as the account
# contract lists it, and nothing else. `factory` is the definition's package.
{ factory }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  accounts = config.weforge.factory.accounts;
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

  config = lib.mkIf (accounts != [ ]) {
    warnings = lib.optional (lib.length accounts > 1) ''
      weforge.factory.accounts names ${toString (lib.length accounts)} accounts. Give each but one a port of
      its own in its ~/.gc/supervisor.toml: a second supervisor on 8372 ends and
      is not restarted.
    '';

    users.users = lib.genAttrs accounts (_: {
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
            ExecStart = install;
          };
        };
      }) accounts
    );

    # Ahead of the machine's, so that the account's `gc` is the factory's: a
    # gc of the system would write a unit of its own. The factory's bin holds
    # nothing that NixOS wraps setuid. The path is the profile's, which an
    # upgrade moves.
    environment.extraInit = ''
      case "''${USER-}" in
      ${lib.concatMapStringsSep " | " lib.escapeShellArg accounts})
        export PATH="$HOME/.local/state/nix/profiles/weforge-factory/bin:$PATH"
        ;;
      esac
    '';
  };
}
