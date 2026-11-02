#!/usr/bin/env python3
"""Move open repository parts between Beads stores using bd 1.3.2.

Test hook: MOVE_PARTS_STOP_AFTER_CREATES=N exits 1 immediately after the Nth
actual destination create. Existing copies do not count; no originals have
been closed yet. Unset the variable and rerun to finish the migration.
"""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys


class Store:
    def __init__(self, path):
        self.path = path.resolve()
        if not self.path.is_dir():
            raise ValueError(f"Beads directory does not exist: {self.path}")
        self.env = os.environ.copy()
        for key in ("BEADS_DIR", "BEADS_DOLT_SERVER_MODE", "BEADS_DOLT_SERVER_PORT"):
            self.env.pop(key, None)
        self.env["BEADS_DIR"] = str(self.path)

    def bd(self, *args):
        result = subprocess.run(["bd", *args, "--json"], env=self.env,
                                cwd=self.path.parent, text=True, capture_output=True)
        if result.returncode:
            raise RuntimeError(f"{self.path}: bd {' '.join(args[:2])}: "
                               f"{result.stderr.strip() or result.stdout.strip()}")
        return json.loads(result.stdout) if result.stdout.strip() else None

    def all(self):
        # No default row limit or hidden bead classes: incoming edges matter too.
        return self.bd("list", "--all", "--limit", "0", "--include-infra",
                       "--include-ephemeral", "--include-gates", "--include-templates",
                       "--readonly") or []


def edges(rows):
    """bd list's dependencies are raw directed records, unlike bd show's."""
    return {(edge["issue_id"], edge["depends_on_id"], edge["type"])
            for row in rows for edge in row.get("dependencies", [])}


def copies_for(originals, destination):
    copies = {}
    for original in originals:
        marker = f"migrated-from: {original}"
        matches = [row for row in destination
                   if marker in row.get("description", "").splitlines()]
        if len(matches) > 1:
            raise ValueError(f"Multiple destination beads hold {marker}")
        if matches:
            copies[original] = matches[0]["id"]
    return copies


def move(source, target, member, dry_run, stop_after):
    if source.path.samefile(target.path):
        print("Refusing move: source and destination are the same store")
        return 2
    rows = source.all()
    originals = {row["id"]: row for row in rows}
    member_parts = sorted((row for row in rows if row["issue_type"] == "epic"
                           and f"member:{member}" in row.get("labels", [])),
                          key=lambda row: row["id"])
    parts = [row for row in member_parts if row["status"] in ("open", "in_progress")]
    ordered = []
    for part in parts:
        ordered.append(part)
        ordered.extend(sorted((row for row in rows if row.get("parent") == part["id"]
                               and row["status"] != "closed"), key=lambda row: row["id"]))
    moving = {row["id"] for row in ordered}
    part_ids = {row["id"] for row in parts}
    annotations = {bead: set() for bead in moving}
    internal = set()
    refused = []

    # Classify both directions before any write, across every selected part.
    for dependent, dependency, kind in sorted(edges(rows)):
        if dependent not in moving and dependency not in moving:
            continue
        if dependent in moving and dependency in moving:
            # Task parents are installed by create --parent. Keep other internal edges.
            if not (kind == "parent-child" and
                    originals[dependent].get("parent") == dependency):
                internal.add((dependent, dependency, kind))
            continue
        inside = dependent if dependent in moving else dependency
        outside = dependency if dependent in moving else dependent
        if (kind == "parent-child" and dependent in part_ids and
                originals[dependent].get("parent") == dependency):
            continue
        if originals.get(outside, {}).get("status") == "closed":
            continue
        if kind == "blocks":
            refused.append((dependent, dependency, kind))
        else:
            annotations[inside].add(f"{kind}: {outside}")
    if refused:
        for dependent, dependency, kind in refused:
            print(f"Refusing edge: {dependent} --{kind}--> {dependency}")
        return 2

    recovering = [row for row in member_parts if row["status"] == "closed"
                  and row.get("close_reason", "").startswith("migrated-to: ")
                  and row.get("parent")]
    if not ordered and not recovering:
        print("Nothing to move.")
        return 0
    destination = target.all()
    try:
        copies = copies_for(moving | {row["id"] for row in recovering}, destination)
    except ValueError as error:
        print(f"Refusing move: {error}")
        return 2
    # A crash may have closed a part just before appending its epic's note.
    completed = [row for row in recovering if row["id"] in copies
                 and row.get("close_reason") == f"migrated-to: {copies[row['id']]}"]
    if dry_run:
        for row in ordered:
            print(f"Would move {row['id']}: {row['title']}")
        for part in completed:
            print(f"Would check epic note for {part['id']}")
        if not ordered and not completed:
            print("Nothing to move.")
        return 0

    creates = 0
    for row in ordered:
        old = row["id"]
        if old in copies:
            continue
        lines = [f"migrated-from: {old}", *sorted(annotations[old])]
        description = row.get("description", "")
        description += ("\n" if description else "") + "\n".join(lines)
        args = ["create", "--title", row["title"], "--type", row["issue_type"],
                "--description", description, "--priority", str(row["priority"]),
                "--status", "open", "--assignee", "", "--no-inherit-labels"]
        if row.get("labels"):
            args.extend(["--labels", ",".join(row["labels"])])
        if row.get("external_ref"):
            args.extend(["--external-ref", row["external_ref"]])
        if old not in part_ids:
            args.extend(["--parent", copies[row["parent"]]])
        copies[old] = target.bd(*args)["id"]
        creates += 1
        if creates == stop_after:
            raise RuntimeError(f"Test hook: stopped after {creates} creates")

    existing_edges = edges(destination)
    for dependent, dependency, kind in sorted(internal):
        edge = (copies[dependent], copies[dependency], kind)
        if edge not in existing_edges:
            target.bd("dep", "add", edge[0], edge[1], "--type", kind)
            existing_edges.add(edge)

    # All copies and edges exist. Force permits internal blockers (including a
    # part blocking its task) while retaining the required tasks-first order.
    for row in [r for r in ordered if r["id"] not in part_ids] + parts:
        old = row["id"]
        source.bd("close", old, "--force", "--reason", f"migrated-to: {copies[old]}")
        print(f"{old} -> {copies[old]}")
    for part in parts + completed:
        epic_id = part.get("parent")
        if not epic_id:
            continue
        epic = originals[epic_id]
        note = f"{member}: part moved to the rig's scope as {copies[part['id']]}"
        if note not in epic.get("notes", "").splitlines():
            source.bd("update", epic_id, "--append-notes", note)
            epic["notes"] = epic.get("notes", "") + "\n" + note
    if not ordered and not completed:
        print("Nothing to move.")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--from", dest="source", type=Path, required=True, metavar="BEADS_DIR")
    parser.add_argument("--to", dest="target", type=Path, required=True, metavar="BEADS_DIR")
    parser.add_argument("--member", required=True, metavar="REPOSITORY")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    try:
        stop_after = int(os.environ.get("MOVE_PARTS_STOP_AFTER_CREATES", "0"))
        return move(Store(args.source), Store(args.target), args.member, args.dry_run, stop_after)
    except (OSError, ValueError, RuntimeError) as error:
        print(f"move-parts: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
