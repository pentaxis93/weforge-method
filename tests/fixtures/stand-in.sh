#!/bin/sh
# A test's stand-in program. The test links this file under the program's name
# and writes the program's script beside the link, as <name>.script, so that no
# test writes an executable. The script runs in this shell, with its arguments,
# its $0 and its process.
. "$0.script"
