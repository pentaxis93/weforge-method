"""Name the declared port in the account's supervisor.toml where it names none.

The machine module runs this as the city's account at every activation. A port
that is there stays, and every other line stays as it is: the one line, or the
one new table, is added, and the result is read back before it is written.
"""

import os
import re
import stat
import sys
import tempfile
import tomllib

PORT = int(sys.argv[1])
PATH = os.path.join(os.environ["HOME"], ".gc", "supervisor.toml")
HEADER = re.compile(r"""\s*\[\s*(?:supervisor|"supervisor"|'supervisor')\s*\]\s*(#.*)?\r?\n?""")


def refuse(found):
    sys.exit(
        f"weforge-factory: {PATH} {found}, so port {PORT} was not written; "
        "set port under [supervisor] in it and rebuild."
    )


def ended(text):
    return text if not text or text.endswith("\n") else text + "\n"


target = os.path.realpath(PATH)
mode = None
try:
    status = os.stat(target)
    if not stat.S_ISREG(status.st_mode):
        refuse("is not a file")
    if status.st_size > 1 << 20:
        refuse("is too large for a settings file")
    mode = stat.S_IMODE(status.st_mode)
    with open(target, "rb") as file:
        text = file.read().decode()
except FileNotFoundError:
    text = ""
except (OSError, UnicodeDecodeError) as error:
    refuse(f"cannot be read ({error})")

try:
    data = tomllib.loads(text)
except tomllib.TOMLDecodeError as error:
    refuse(f"is not TOML ({error})")
table = data.get("supervisor", {})
if not isinstance(table, dict):
    refuse("has a supervisor that is no table")
if "port" in table:
    sys.exit(0)

line = f"port = {PORT}\n"
lines = text.splitlines(keepends=True)
candidates = [
    ended("".join(lines[: at + 1])) + line + "".join(lines[at + 1 :])
    for at, found in enumerate(lines)
    if HEADER.fullmatch(found)
]
candidates.append(ended(text) + ("\n" if text else "") + "[supervisor]\n" + line)
wanted = data | {"supervisor": table | {"port": PORT}}
for candidate in candidates:
    try:
        if tomllib.loads(candidate) == wanted:
            break
    except tomllib.TOMLDecodeError:
        pass
else:
    refuse("has a supervisor table that no line can be added to")

directory = os.path.dirname(target)
os.makedirs(directory, exist_ok=True)
if mode is None:
    umask = os.umask(0)
    os.umask(umask)
    mode = 0o666 & ~umask
# Put in place whole, so that a machine that stops here leaves the old file.
handle, scratch = tempfile.mkstemp(prefix=".supervisor.toml.", dir=directory)
try:
    with os.fdopen(handle, "wb") as file:
        file.write(candidate.encode())
        file.flush()
        os.fsync(file.fileno())
    os.chmod(scratch, mode)
    os.replace(scratch, target)
finally:
    if os.path.exists(scratch):
        os.unlink(scratch)
