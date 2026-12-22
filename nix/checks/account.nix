# The account check: a virtual machine whose one account, `adopter`, is given
# the factory by the machine module, and no settings file, integration or
# harness login. It makes a city from each copy of the template and holds the
# account to the contract. It is a package and not one of `checks`, since it
# takes a virtual machine and many minutes: `nix build .#account-check`.
{
  testers,
  python3,
  module,
}:
testers.runNixOSTest {
  name = "weforge-factory-account";
  meta.timeout = 3600;

  nodes.machine = {
    imports = [ module ];
    users.users.adopter = {
      isNormalUser = true;
      uid = 1000;
      # To read its own unit's journal.
      extraGroups = [ "systemd-journal" ];
    };
    weforge.factory.accounts = [ "adopter" ];
    # What the check itself is written in. The factory's own bin has none.
    environment.systemPackages = [ python3 ];
    virtualisation = {
      memorySize = 8192;
      cores = 4;
      diskSize = 8192;
    };
  };

  testScript = ''
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("weforge-factory-install-adopter.service")
    machine.wait_for_unit("user@1000.service")
    machine.succeed(
        "su - adopter -c 'XDG_RUNTIME_DIR=/run/user/1000 python3 -u ${./account.py} >&2'",
        timeout=3000,
    )
  '';
}
