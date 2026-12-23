#!@sh@
set -eu

# Defaults respect even an explicitly empty setting from the account.
: "${GC_DISABLE_USAGE_METRICS=1}"
: "${DO_NOT_TRACK=1}"
: "${DOLT_DISABLE_EVENT_FLUSH=1}"
: "${WEFORGE_PYTHON=@python@/bin/python3}"
export GC_DISABLE_USAGE_METRICS DO_NOT_TRACK DOLT_DISABLE_EVENT_FLUSH WEFORGE_PYTHON
# The last two are where a Nix for every account keeps its tools, which the
# upgrade calls by name from an account whose shell need not know Nix.
PATH="${PATH:+$PATH:}@util_linux@/bin:@procps@/bin:@lsof@/bin:/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin"
export PATH

# Resolve aliases without requiring a new account's .gc directory to exist.
if [ "${GC_HOME+x}" != x ] ||
    [ "$("@realpath@" -m -- "$GC_HOME")" = "$("@realpath@" -m -- "$HOME/.gc")" ]; then
    GC_SUPERVISOR_SYSTEMD_UNIT=weforge-factory.service
    GC_SUPERVISOR_SYSTEMD_SCOPE=user
    export GC_SUPERVISOR_SYSTEMD_UNIT GC_SUPERVISOR_SYSTEMD_SCOPE
else
    unset GC_SUPERVISOR_SYSTEMD_UNIT GC_SUPERVISOR_SYSTEMD_SCOPE
fi

case "${1-}" in
    version|--version)
        shift
        "@binary@" version "$@"
        printf '%s\n' 'weforge-factory @version@ @revision@'
        ;;
    *) exec "@binary@" "$@" ;;
esac
