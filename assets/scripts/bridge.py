#!/usr/bin/env python3
"""Publish each scope to its own hub, and push only the named scopes to their forge.

Every scope must be proxied, and is published through bd sql with Dolt's own
procedures, since proxied mode refuses bd sync and bd dolt push. Scopes run one
after another, so one scope's failure is reported and the next still runs.
The city already has its hub; rigs acquire theirs before their first push.
WEFORGE_BRIDGE_PUSH is a comma-separated allowlist; empty means no forge pushes.
WEFORGE_FORGE_CMD overrides the adjacent forge executable with one executable path.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

RECLAIM_GRACE = "16h"
DOLT_REF = "refs/dolt/data"
OK = 0
COMMIT_MESSAGE = "Commit gc's configuration"
ORIGIN_QUERY = "SELECT url FROM dolt_remotes WHERE name = 'origin'"
PUSH = "CALL DOLT_PUSH('origin', 'main')"


def run(root, *command, check=True, **kwargs):
    print("+", " ".join(command), flush=True)
    kwargs.setdefault("env", {**os.environ, "BEADS_DIR": str(root / ".beads")})
    return subprocess.run(command, cwd=root, check=check, **kwargs)


def scopes(city: Path) -> list[tuple[str, Path]]:
    listed = run(city, "gc", "--city", str(city), "rig", "list", "--json",
                 stdout=subprocess.PIPE, text=True)
    return [(city.name, city), *[(rig["name"], Path(rig["path"]).resolve())
                                for rig in json.loads(listed.stdout)["rigs"] if not rig["hq"]]]


def sql_string(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def sql(root: Path, query: str, **kwargs):
    return run(root, "bd", "sql", query, **kwargs)


def origin(root: Path) -> str:
    listed = run(root, "bd", "sql", "--json", ORIGIN_QUERY, stdout=subprocess.PIPE, text=True)
    rows = json.loads(listed.stdout)
    return rows[0]["url"] if rows else ""


def require_proxied(root: Path):
    mode = json.loads((root / ".beads/metadata.json").read_text()).get("dolt_mode")
    if mode != "proxied-server":
        raise ValueError(f"dolt_mode is {mode!r}, not 'proxied-server'")


def sync_remote(root: Path) -> str:
    return run(root, "bd", "config", "get", "sync.remote",
               stdout=subprocess.PIPE, text=True).stdout.strip()


def commit_configuration(root: Path):
    committed = run(root, "bd", "dolt", "commit", "-m", COMMIT_MESSAGE,
                    check=False, capture_output=True, text=True)
    if committed.returncode and "nothing to commit" not in (committed.stdout + committed.stderr).lower():
        raise subprocess.CalledProcessError(committed.returncode, committed.args,
                                            committed.stdout, committed.stderr)
    if committed.stdout:
        print(committed.stdout, end="", flush=True)


def ensure_hub(name: str, root: Path, hubs: Path):
    hub = hubs / f"{name}.git"
    remote = "git+" + hub.as_uri()
    current = origin(root)
    if sync_remote(root) == remote and current == remote:
        return
    if not hub.exists():
        hubs.mkdir(parents=True, exist_ok=True)
        run(root, "git", "init", "--bare", "-b", "main", str(hub))
    # An interrupted seed push leaves a bare directory without its required main.
    seeded = run(root, "git", "-C", str(hub), "show-ref", "--verify", "--quiet",
                 "refs/heads/main", check=False)
    if seeded.returncode not in (0, 1):
        raise subprocess.CalledProcessError(seeded.returncode, seeded.args)
    if seeded.returncode == 1:
        with tempfile.TemporaryDirectory(prefix="weforge-hub-") as directory:
            seed = Path(directory)
            run(seed, "git", "init", "-q", "-b", "main")
            run(seed, "git", "-c", "user.name=WeForge beads bridge", "-c",
                "user.email=git@pentaxis93.dev", "commit", "-q", "--allow-empty",
                "-m", "Start the planning hub")
            run(seed, "git", "push", "-q", str(hub), "main")
    if current:
        sql(root, "CALL DOLT_REMOTE('remove', 'origin')")
    sql(root, f"CALL DOLT_REMOTE('add', 'origin', {sql_string(remote)})")
    commit_configuration(root)
    sql(root, PUSH)
    run(root, "bd", "config", "set", "sync.remote", remote)


def sync_scope(name: str, root: Path, push: bool) -> int:
    commit_configuration(root)
    remote, current = sync_remote(root), origin(root)
    if not remote:
        raise ValueError("sync.remote is unset")
    if current != remote:
        raise ValueError(f"origin {current!r} is not sync.remote {remote!r}")
    if not remote.startswith("git+file://"):
        raise ValueError(f"sync.remote {remote!r} is not a git+file:// hub")
    pushed = sql(root, PUSH, check=False, capture_output=True, text=True)
    if pushed.returncode != OK:
        print(pushed.stderr, file=sys.stderr, end="", flush=True)
        print(f"{name}: DOLT_PUSH failed ({pushed.returncode})", file=sys.stderr, flush=True)
        return pushed.returncode
    if pushed.stdout:
        print(pushed.stdout, end="", flush=True)
    run(root, "bd", "reclaim", "--older-than", RECLAIM_GRACE)
    hub = remote.removeprefix("git+")
    run(root, "git", "-C", str(root), "fetch", hub, f"+{DOLT_REF}:{DOLT_REF}")
    if push:
        forge = os.environ.get("WEFORGE_FORGE_CMD") or str(Path(__file__).resolve().with_name("forge"))
        run(root, forge, "--repo", str(root), "push-ref", DOLT_REF)
    return OK


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--city", type=Path, default=os.environ.get("GC_CITY"))
    parser.add_argument("--hubs", type=Path, default=Path("~/.local/share/weforge/beads/hubs"))
    parser.add_argument("--push", nargs="*", default=None, metavar="SCOPE")
    args = parser.parse_args(argv)
    if not args.city:
        parser.error("--city or GC_CITY is required")
    city = args.city.expanduser().resolve()
    hubs = args.hubs.expanduser().resolve()
    push = set(args.push if args.push is not None else
               (name.strip() for name in os.environ.get("WEFORGE_BRIDGE_PUSH", "").split(",") if name.strip()))
    try:
        discovered = scopes(city)
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as exc:
        print(f"bridge: cannot list scopes: {exc}", file=sys.stderr, flush=True)
        return 1
    first_failure = OK
    for index, (name, root) in enumerate(discovered):
        try:
            require_proxied(root)
            if index:
                ensure_hub(name, root, hubs)
            status = sync_scope(name, root, name in push)
        except (OSError, ValueError, KeyError, IndexError, TypeError, AttributeError,
                subprocess.CalledProcessError) as exc:
            print(f"{name}: {exc}", file=sys.stderr, flush=True)
            if isinstance(exc, subprocess.CalledProcessError) and exc.stderr:
                print(exc.stderr, file=sys.stderr, end="", flush=True)
            status = 1
        if status and not first_failure:
            first_failure = status
    return first_failure


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
