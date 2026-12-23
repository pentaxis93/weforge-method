"""Hold the account that runs this to its factory's manifest: its home holds
what the manifest lists, and `cities`, and nothing else."""

import pathlib
import re
import sys
import tomllib

HOME = pathlib.Path.home()
PROFILE = HOME / ".local/state/nix/profiles/weforge-factory"

manifest = tomllib.loads((PROFILE / "share/weforge-factory/manifest.toml").read_text())
listed = [
    HOME / entry["path"].removeprefix("~/")
    for entry in manifest["entry"]
    if entry["path"].startswith("~/")
] + [HOME / "cities"]
generation = re.compile(re.escape(str(PROFILE)) + r"-\d+-link")
unlisted = []


def walk(directory):
    for path in sorted(directory.iterdir()):
        if path in listed or generation.fullmatch(str(path)):
            continue
        holds = any(path in entry.parents for entry in listed)
        if holds and path.is_dir() and not path.is_symlink():
            walk(path)
        else:
            unlisted.append(path)


walk(HOME)
if unlisted:
    sys.exit("outside the manifest:\n" + "\n".join(map(str, unlisted)))
