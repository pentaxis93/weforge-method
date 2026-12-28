#!@sh@
set -eu

# Defaults respect even an explicitly empty setting from the account.
: "${GC_DISABLE_USAGE_METRICS=1}"
: "${DO_NOT_TRACK=1}"
: "${DOLT_DISABLE_EVENT_FLUSH=1}"
: "${WEFORGE_PYTHON=@python@/bin/python3}"
export GC_DISABLE_USAGE_METRICS DO_NOT_TRACK DOLT_DISABLE_EVENT_FLUSH WEFORGE_PYTHON
PATH="${PATH:+$PATH:}@util_linux@/bin:@procps@/bin:@lsof@/bin"
export PATH

# A city under another GC_HOME must not drive the account's supervisor unit,
# which gc takes from its environment. Aliases resolve, and a new account's
# .gc directory need not exist.
if [ "${GC_HOME+x}" = x ] &&
    [ "$("@realpath@" -m -- "$GC_HOME")" != "$("@realpath@" -m -- "$HOME/.gc")" ]; then
    unset GC_SUPERVISOR_SYSTEMD_UNIT GC_SUPERVISOR_SYSTEMD_SCOPE
fi

# gc itself takes no `--version` flag.
if [ "${1-}" = --version ]; then
    shift
    set -- version "$@"
fi
exec "@binary@" "$@"
