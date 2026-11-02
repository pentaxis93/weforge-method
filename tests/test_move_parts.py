"""Move repository parts between independent, embedded bd 1.3.2 stores."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
RUN = ROOT / "commands/move-parts/run.sh"
MEMBER = "weforge-method"


def store_environment(store):
    env = os.environ.copy()
    for key in ("BEADS_DIR", "BEADS_DOLT_SERVER_MODE", "BEADS_DOLT_SERVER_PORT"):
        env.pop(key, None)
    env["BEADS_DIR"] = str(store)
    env["BEADS_ACTOR"] = "move-parts-test"
    return env


class MovePartsTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="move-parts-")
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.source = self.root / "wf/.beads"
        self.target = self.root / "wc/.beads"
        for store, prefix in ((self.source, "wf"), (self.target, "wc")):
            store.parent.mkdir()
            subprocess.run(["git", "init", "-q", str(store.parent)], check=True)
            subprocess.run(["git", "-C", str(store.parent), "config", "beads.role",
                            "maintainer"], check=True)
            self.bd(store, "init", "--prefix", prefix, "--skip-hooks", "--skip-agents")

    def bd(self, store, *args):
        result = subprocess.run(["bd", *args, "--json"], cwd=store.parent,
                                env=store_environment(store), text=True,
                                capture_output=True, timeout=60)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        if args[0] == "init":  # bd 1.3.2 init prints prose even with --json.
            return None
        return json.loads(result.stdout) if result.stdout.strip() else None

    def create(self, title, *args, store=None):
        return self.bd(store or self.source, "create", "--title", title,
                       "--description", title + " details", "--priority", "1",
                       "--no-inherit-labels", *args)["id"]

    def graph(self):
        epic = self.create("Change", "--type", "epic", "--notes", "Existing note")
        part = self.create("Repository part", "--type", "epic", "--parent", epic,
                           "--labels", "member:weforge-method,gascity-pilot",
                           "--external-ref", "weforge-method issue 123")
        first = self.create("First task", "--parent", part, "--labels", "gascity-pilot")
        second = self.create("Second task", "--parent", part, "--priority", "0")
        # Closing in creation order would hit the live blocker: second must close first.
        self.bd(self.source, "dep", "add", first, second, "--type", "blocks")
        return epic, part, first, second

    def rows(self, store):
        return self.bd(store, "list", "--all", "--limit", "0") or []

    def show(self, store, bead):
        return self.bd(store, "show", bead)[0]

    def move(self, *args, stop=None):
        env = store_environment(self.source)
        env.pop("MOVE_PARTS_STOP_AFTER_CREATES", None)
        if stop is not None:
            env["MOVE_PARTS_STOP_AFTER_CREATES"] = str(stop)
        # Exercise the launcher from outside the checkout.
        return subprocess.run(["sh", str(RUN), "--from", str(self.source),
                               "--to", str(self.target), "--member", MEMBER, *args],
                              cwd=self.root, env=env, capture_output=True, text=True,
                              timeout=120)

    def migrated(self):
        found = {}
        for row in self.rows(self.target):
            for line in row.get("description", "").splitlines():
                if line.startswith("migrated-from: "):
                    old = line.removeprefix("migrated-from: ")
                    self.assertNotIn(old, found, "duplicate migration marker")
                    found[old] = row
        return found

    def assert_moved(self, ids):
        migrated = self.migrated()
        self.assertEqual(set(migrated), set(ids))
        for old in ids:
            original = self.show(self.source, old)
            new = migrated[old]
            self.assertEqual(original["status"], "closed")
            self.assertEqual(original["close_reason"], "migrated-to: " + new["id"])
            self.assertEqual(new["status"], "open")
            self.assertFalse(new.get("assignee"))
        return migrated

    def test_moves_an_open_part_with_its_open_tasks_and_their_edges(self):
        # Catches omitted metadata, reversed blocks, missing parents and per-part preflight.
        epic, part, first, second = self.graph()
        other = self.create("Second part", "--type", "epic", "--parent", epic,
                            "--labels", "member:weforge-method", "--status", "in_progress")
        self.bd(self.source, "update", second, "--status", "blocked")
        self.bd(self.source, "dep", "add", second, other, "--type", "blocks")
        before = {r["id"]: r for r in self.rows(self.source)}
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        moved = self.assert_moved((part, first, second, other))
        for old, new in moved.items():
            for key in ("title", "priority", "issue_type", "external_ref"):
                self.assertEqual(new.get(key), before[old].get(key))
            self.assertEqual(new.get("labels", []), before[old].get("labels", []))
            self.assertEqual(new["description"], before[old]["description"] +
                             "\nmigrated-from: " + old)
        self.assertNotIn("parent", moved[part])
        self.assertNotIn("parent", moved[other])
        for task in (first, second):
            self.assertEqual(moved[task]["parent"], moved[part]["id"])
        edges = self.bd(self.target, "dep", "list", *[r["id"] for r in moved.values()])
        self.assertEqual({(e["issue_id"], e["depends_on_id"], e["type"]) for e in edges}, {
            (moved[first]["id"], moved[part]["id"], "parent-child"),
            (moved[second]["id"], moved[part]["id"], "parent-child"),
            (moved[first]["id"], moved[second]["id"], "blocks"),
            (moved[second]["id"], moved[other]["id"], "blocks"),
        })
        notes = self.show(self.source, epic)["notes"].splitlines()
        self.assertEqual(notes, ["Existing note", *[
            f"{MEMBER}: part moved to the rig's scope as {moved[p]['id']}"
            for p in sorted((part, other))]])

    def test_leaves_closed_tasks_in_place_and_drops_edges_to_them(self):
        # Catches migrating closed work or retaining references to it.
        epic, part, first, second = self.graph()
        self.bd(self.source, "close", second, "--reason", "Already done")
        related = self.create("Closed related task", "--parent", part, "--status", "closed")
        self.bd(self.source, "dep", "add", first, related, "--type", "related")
        closed_before = {r["id"]: r for r in self.rows(self.source)
                         if r["id"] in (second, related)}
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        moved = self.assert_moved((part, first))
        self.assertEqual({r["id"]: r for r in self.rows(self.source)
                          if r["id"] in (second, related)}, closed_before)
        self.assertNotIn(second, moved[first]["description"])
        self.assertNotIn(related, moved[first]["description"])
        self.assertEqual([(e["depends_on_id"], e["type"])
                          for e in moved[first].get("dependencies", [])],
                         [(moved[part]["id"], "parent-child")])

    def test_refuses_an_open_edge_leaving_the_part(self):
        # Catches partial writes, missed incoming blockers and stopping at the first refusal.
        _, part, first, second = self.graph()
        outside = self.create("Outside blocker")
        incoming = self.create("Outside dependent", "--status", "deferred")
        self.bd(self.source, "dep", "add", first, outside, "--type", "blocks")
        self.bd(self.source, "dep", "add", incoming, second, "--type", "blocks")
        before = self.rows(self.source)
        result = self.move()
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        for a, b in ((first, outside), (incoming, second)):
            self.assertTrue(any(a in line and b in line and "blocks" in line
                                for line in result.stdout.splitlines()), result.stdout)
        self.assertEqual(self.rows(self.target), [])
        self.assertEqual(self.rows(self.source), before)

    def test_a_rerun_after_an_interruption_creates_nothing_twice(self):
        # Catches duplicate creates, duplicate edges and duplicate epic notes on replay.
        epic, part, first, second = self.graph()
        before = self.rows(self.source)
        result = self.move(stop=2)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(len(self.rows(self.target)), 2)
        self.assertEqual(self.rows(self.source), before)
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        moved = self.assert_moved((part, first, second))
        note = f"{MEMBER}: part moved to the rig's scope as {moved[part]['id']}"
        self.assertEqual(self.show(self.source, epic)["notes"].splitlines().count(note), 1)
        before_source, before_target = self.rows(self.source), self.rows(self.target)
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(self.rows(self.source), before_source)
        self.assertEqual(self.rows(self.target), before_target)

    def test_releases_claims(self):
        # Catches copying an assignee or in_progress status into the rig.
        _, part, first, second = self.graph()
        for bead in (part, first, second):
            self.bd(self.source, "update", bead, "--claim")
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assert_moved((part, first, second))

    def test_dry_run_writes_nothing(self):
        # Catches creates, closes or note appends before the dry-run boundary.
        _, part, first, second = self.graph()
        before = self.rows(self.source)
        result = self.move("--dry-run")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        for bead in (part, first, second):
            self.assertIn(bead, result.stdout)
        self.assertEqual(self.rows(self.source), before)
        self.assertEqual(self.rows(self.target), [])

    def test_nothing_to_move_exits_zero(self):
        # Catches selecting other repositories, closed parts or blocked parts.
        self.create("Other repository", "--type", "epic", "--labels", "member:other")
        self.create("Finished part", "--type", "epic", "--labels", "member:weforge-method",
                    "--status", "closed")
        self.create("Blocked part", "--type", "epic", "--labels", "member:weforge-method",
                    "--status", "blocked")
        before = self.rows(self.source)
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(self.rows(self.source), before)
        self.assertEqual(self.rows(self.target), [])

    def test_records_other_external_edges_in_the_moved_description(self):
        # Catches silently losing either direction of nonblocking external relationships.
        _, part, first, second = self.graph()
        outside = self.create("Related open work")
        self.bd(self.source, "dep", "add", first, outside, "--type", "discovered-from")
        self.bd(self.source, "dep", "add", outside, second, "--type", "tracks")
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        moved = self.assert_moved((part, first, second))
        self.assertIn(f"discovered-from: {outside}", moved[first]["description"].splitlines())
        self.assertIn(f"tracks: {outside}", moved[second]["description"].splitlines())
        self.assertEqual(self.show(self.source, outside)["status"], "open")

    def test_does_not_append_an_epic_note_that_already_exists(self):
        # Catches a substring check mistaking a similar note, or an unconditional append.
        epic, part, first, second = self.graph()
        target_part = self.create("Existing copy", "--type", "epic",
                                  "--description", f"migrated-from: {part}", store=self.target)
        note = f"{MEMBER}: part moved to the rig's scope as {target_part}"
        self.bd(self.source, "update", epic, "--append-notes", note)
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assert_moved((part, first, second))
        self.assertEqual(self.show(self.source, epic)["notes"].splitlines(),
                         ["Existing note", note])

    def test_finishes_the_epic_note_after_the_original_part_was_closed(self):
        # Catches losing the final note if interrupted between closing and appending.
        epic, part, first, second = self.graph()
        result = self.move(stop=3)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        moved = self.migrated()
        for old in (second, first, part):
            self.bd(self.source, "close", old, "--reason", "migrated-to: " + moved[old]["id"])
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(len(self.rows(self.target)), 3)
        note = f"{MEMBER}: part moved to the rig's scope as {moved[part]['id']}"
        self.assertEqual(self.show(self.source, epic)["notes"].splitlines(),
                         ["Existing note", note])

    def test_migration_markers_match_whole_lines(self):
        # Catches reusing a different bead whose marker only shares an ID prefix.
        epic, part, first, second = self.graph()
        decoy = self.create("Unrelated copy", "--description",
                            f"migrated-from: {part}suffix", store=self.target)
        result = self.move()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        moved = self.migrated()
        self.assertEqual(len(self.rows(self.target)), 4)
        self.assertNotEqual(moved[part]["id"], decoy)
        self.assertEqual(moved[first]["parent"], moved[part]["id"])

    def test_refuses_the_same_store_without_writing(self):
        # Catches a mistaken path copying and closing work in its original scope.
        self.graph()
        before = self.rows(self.source)
        alias = self.root / "same-store"
        alias.symlink_to(self.source, target_is_directory=True)
        result = self.move("--to", str(alias))
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertEqual(self.rows(self.source), before)

    def test_refuses_duplicate_migration_markers_before_writing(self):
        # Catches guessing which copy to use and closing originals against the wrong one.
        _, part, _, _ = self.graph()
        for title in ("One possible copy", "Another possible copy"):
            self.create(title, "--type", "epic", "--description",
                        f"migrated-from: {part}", store=self.target)
        before_source, before_target = self.rows(self.source), self.rows(self.target)
        result = self.move()
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn(part, result.stdout)
        self.assertEqual(self.rows(self.source), before_source)
        self.assertEqual(self.rows(self.target), before_target)


if __name__ == "__main__":
    unittest.main()
