#!/bin/sh
WEFORGE_PACK_DIR="${WEFORGE_PACK_DIR:-$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)}"
export WEFORGE_PACK_DIR
exec weforge-packet "$@"
