"""Real-process checks for runner ownership (Task 1b): permanent locks, registry
serialization, platform preflight, process identities, identity-checked
signalling, durable ownership barriers, native worker handles and the stop flag.

Run: python3 -m unittest discover -s runtime/checks -p 'test_*.py'
"""
import dataclasses
import hashlib
import json
import os
from pathlib import Path
import resource
import signal
import subprocess
import sys
import textwrap
import time
import unittest
from unittest import mock
import uuid

sys.dont_write_bytecode = True
from test_runtime import ROOT, StateCase, run_cli  # noqa: E402
from runtime import ownership, protocol, state  # noqa: E402

PY = sys.executable
DEADLINE = 15.0

TRY_LOCK = textwrap.dedent("""\
    import fcntl, os, sys
    fd = os.open(sys.argv[1], os.O_RDWR | os.O_CREAT, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        print("blocked")
    else:
        print("acquired")
""")

# Another participant holding a lock (it may be the first to create the permanent inode).
HOLD_LOCK = textwrap.dedent("""\
    import fcntl, os, sys
    fd = os.open(sys.argv[1], os.O_RDWR | os.O_CREAT, 0o600)
    fcntl.flock(fd, fcntl.LOCK_EX)
    print("held", flush=True)
    sys.stdin.read()
""")

# A process group: the leader starts one member, optionally ignoring SIGTERM, and
# either exits once the member is running or keeps running itself.
GROUP = textwrap.dedent("""\
    import os, subprocess, sys, time
    pidfile, ignore, leader_exits = sys.argv[1], sys.argv[2] == "1", sys.argv[3] == "1"
    member = ("import os, signal, sys, time\\n"
              + ("signal.signal(signal.SIGTERM, signal.SIG_IGN)\\n" if ignore else "")
              + "open(sys.argv[1] + '.tmp', 'w').write(str(os.getpid()))\\n"
              + "os.rename(sys.argv[1] + '.tmp', sys.argv[1])\\n"
              + "time.sleep(60)\\n")
    subprocess.Popen([sys.executable, "-I", "-S", "-c", member, pidfile])
    deadline = time.monotonic() + 15
    while not os.path.exists(pidfile) and time.monotonic() < deadline:
        time.sleep(0.005)
    if not leader_exits:
        time.sleep(60)
""")

# Start a GROUP leader in a new session from a launcher that reports the leader's pid
# and start time while it is still the leader's parent, then exits: the group is
# orphaned (reparented away from the test), as after a supervisor's death.
ORPHAN = textwrap.dedent("""\
    import subprocess, sys
    leader = subprocess.Popen([sys.executable, "-I", "-S", "-c", *sys.argv[1:]],
                              start_new_session=True, stdin=subprocess.DEVNULL,
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    fields = open(f"/proc/{leader.pid}/stat").read().rsplit(")", 1)[1].split()
    print(leader.pid, fields[19], flush=True)
""")

REGISTER = textwrap.dedent("""\
    import json, os, sys
    sys.dont_write_bytecode = True
    sys.path.insert(0, sys.argv[1])
    from runtime import ownership, protocol, state
    checkout = state.discover_checkout(sys.argv[2])
    request = protocol.resolve_request(protocol.validate_request(json.loads(sys.argv[3])), checkout)
    os.read(int(sys.argv[4]), 1)
    try:
        ownership.register(request)
    except state.AliasRejected:
        print("alias")
    else:
        print("ok")
""")

MOUNTINFO = textwrap.dedent("""\
    22 1 8:1 / / rw,relatime shared:1 - xfs /dev/sda1 rw
    30 22 0:40 / /mnt/net\\040share rw,relatime shared:9 - nfs4 server:/export rw,vers=4.2
    31 30 0:41 / /mnt/net\\040share/local rw - ext4 /dev/sdb1 rw
    32 22 0:42 / /srv/fuse rw - fuse.sshfs host: rw
    33 22 0:43 / /srv/cifs rw - cifs //h/s rw
    34 22 0:44 / /srv/mem rw - tmpfs tmpfs rw
    35 22 0:45 / /srv/overlay rw - overlay overlay rw
""")


def wait_until(predicate, timeout=DEADLINE, what="condition"):
    end = time.monotonic() + timeout
    while True:
        value = predicate()
        if value:
            return value
        if time.monotonic() > end:
            raise AssertionError(f"timed out waiting for {what}")
        time.sleep(0.01)


def proc_stat(pid):
    text = Path(f"/proc/{pid}/stat").read_text()
    return text.rsplit(")", 1)[1].split()


def start_time(pid):
    return int(proc_stat(pid)[19])


def gone(pid):
    """True once pid is absent or a zombie (no longer able to act)."""
    try:
        return proc_stat(pid)[0] == "Z"
    except FileNotFoundError:
        return True


def sha256(data):
    return hashlib.sha256(data).hexdigest()


class ProcessCase(StateCase):
    """StateCase plus test-owned processes cleaned up by identity."""

    def track(self, pid, start=None):
        start = start_time(pid) if start is None else start

        def cleanup():
            try:
                if start_time(pid) == start:
                    os.kill(pid, signal.SIGKILL)
            except (OSError, IndexError, ValueError):
                pass
        self.addCleanup(cleanup)
        return pid

    def spawn(self, argv, **options):
        options.setdefault("stdin", subprocess.DEVNULL)
        proc = subprocess.Popen(argv, **options)

        def reap():
            if proc.poll() is None:
                proc.kill()
            proc.wait(timeout=DEADLINE)
            for stream in (proc.stdin, proc.stdout, proc.stderr):
                if stream is not None:
                    stream.close()
        self.addCleanup(reap)
        return proc

    def sleeper(self, code="import time; time.sleep(60)"):
        return self.spawn([PY, "-I", "-S", "-c", code], start_new_session=True)

    def group(self, *, ignore_term, leader_exits):
        pidfile = self.tmp / f"member-{uuid.uuid4().hex}.pid"
        leader = self.spawn([PY, "-I", "-S", "-c", GROUP, str(pidfile), "1" if ignore_term else "0",
                             "1" if leader_exits else "0"], start_new_session=True)
        identity = ownership.identify(leader.pid)
        member = int(wait_until(lambda: pidfile.exists() and pidfile.read_text(), what="member"))
        self.track(member)
        return leader, identity, member

    def orphan_group(self, *, ignore_term, leader_exits=False):
        """An orphaned GROUP: identity of its leader and the member's pid."""
        pidfile = self.tmp / f"member-{uuid.uuid4().hex}.pid"
        launcher = subprocess.run([PY, "-I", "-S", "-c", ORPHAN, GROUP, str(pidfile),
                                   "1" if ignore_term else "0", "1" if leader_exits else "0"],
                                  capture_output=True, text=True, timeout=DEADLINE,
                                  stdin=subprocess.DEVNULL)
        pid, start = map(int, launcher.stdout.split())
        self.track(pid, start)
        identity = ownership.Identity(ownership.boot_id(), pid, start, pid, pid)
        member = int(wait_until(lambda: pidfile.exists() and pidfile.read_text(), what="member"))
        self.track(member)
        return identity, member

    def hold(self, path):
        holder = self.spawn([PY, "-I", "-S", "-c", HOLD_LOCK, str(path)], stdin=subprocess.PIPE,
                            stdout=subprocess.PIPE, text=True)
        self.assertEqual(holder.stdout.readline().strip(), "held")
        return holder

    def try_lock(self, path):
        completed = subprocess.run([PY, "-I", "-S", "-c", TRY_LOCK, str(path)], capture_output=True,
                                   text=True, timeout=DEADLINE)
        return completed.stdout.strip()


class LockTests(ProcessCase):
    def test_permanent_inode_and_existence_is_not_a_held_lock(self):
        lock = ownership.body_lock(self.body)
        lock.acquire()
        first = os.stat(lock.path)
        lock.release()
        self.assertTrue(lock.path.exists())
        self.assertEqual(self.try_lock(lock.path), "acquired")
        again = ownership.body_lock(self.body)
        again.acquire()
        try:
            info = os.stat(again.path)
            self.assertEqual((info.st_dev, info.st_ino), (first.st_dev, first.st_ino))
            self.assertEqual(info.st_mode & 0o777, 0o600)
        finally:
            again.release()
        self.assertTrue(lock.path.exists())

    def test_second_participant_is_refused_while_held(self):
        lock = ownership.body_lock(self.body)
        lock.acquire()
        self.addCleanup(lock.release)
        with self.assertRaises(ownership.LockBusy):
            ownership.body_lock(self.body).acquire()
        self.assertEqual(self.try_lock(lock.path), "blocked")

    def test_detaching_a_copy_keeps_the_lock_held_by_the_other_copy(self):
        lock = ownership.body_lock(self.body)
        lock.acquire()
        supervisor_copy = os.dup(lock.fileno())
        lock.detach()
        self.assertEqual(self.try_lock(lock.path), "blocked")
        os.close(supervisor_copy)
        self.assertEqual(self.try_lock(lock.path), "acquired")

    def test_lock_path_must_be_a_regular_file(self):
        path = ownership.body_lock(self.body).path
        path.symlink_to(self.tmp / "elsewhere")
        with self.assertRaises(state.StateError):
            ownership.body_lock(self.body).acquire()
        self.assertFalse((self.tmp / "elsewhere").exists())

    def test_bounded_wait_then_busy(self):
        holder = self.hold(ownership.body_lock(self.body).path)
        started = time.monotonic()
        with self.assertRaises(ownership.LockBusy):
            ownership.body_lock(self.body).acquire(wait=0.2)
        self.assertLess(time.monotonic() - started, DEADLINE)
        holder.stdin.close()
        holder.wait(timeout=DEADLINE)
        lock = ownership.body_lock(self.body)
        lock.acquire(wait=DEADLINE)
        lock.release()


class RegistryLockTests(ProcessCase):
    def race(self, identities):
        read, write = os.pipe()
        procs = []
        try:
            for body, record in identities:
                doc = self.request_doc(body=body, record=record)
                procs.append(self.spawn([PY, "-I", "-S", "-c", REGISTER, str(ROOT), str(self.ws),
                                         json.dumps(doc), str(read)], pass_fds=(read,),
                                        stdout=subprocess.PIPE, text=True))
        finally:
            os.close(read)
        os.write(write, b"x" * len(procs))
        os.close(write)
        return [proc.communicate(timeout=DEADLINE)[0].strip() for proc in procs]

    def test_concurrent_registration_loses_no_body(self):
        identities = []
        for index in range(8):
            record = f"public/docs/unit{index}.md"
            (self.ws / record).write_text(f"unit {index}\n")
            identities.append((f"B{index}", record))
        self.assertEqual(self.race(identities), ["ok"] * 8)
        registered = {entry["body"] for entry in state.read_registry(self.checkout)}
        self.assertEqual(registered, {"HELP", *(body for body, _ in identities)})

    def test_concurrent_aliases_for_one_record_admit_exactly_one_body(self):
        record = "public/docs/shared.md"
        (self.ws / record).write_text("shared\n")
        results = self.race([(f"A{index}", record) for index in range(6)])
        self.assertEqual(sorted(results), ["alias"] * 5 + ["ok"])
        self.assertEqual(len([entry for entry in state.read_registry(self.checkout)
                              if entry["record"] == record]), 1)

    def test_register_waits_for_the_registry_lock_with_a_bound(self):
        (self.ws / "public/docs/z.md").write_text("z\n")
        holder = self.hold(state.registry_lock_path(self.checkout))
        with self.assertRaises(ownership.LockBusy):
            ownership.register(self.request(body="Z1", record="public/docs/z.md"), wait=0.2)
        self.assertIsNone(state.lookup_body(self.checkout, "Z1"))
        holder.stdin.close()
        holder.wait(timeout=DEADLINE)
        self.assertEqual(ownership.register(self.request(body="Z1", record="public/docs/z.md")).body,
                         "Z1")


class PreflightTests(ProcessCase):
    def test_filesystem_type_uses_the_longest_mount_prefix(self):
        cases = {"/": "xfs", "/home/x/.git": "xfs", "/mnt/net share/repo/.git": "nfs4",
                 "/mnt/net share/local/.git": "ext4", "/mnt/net sharex/.git": "xfs",
                 "/srv/fuse/r": "fuse.sshfs"}
        for path, fstype in cases.items():
            with self.subTest(path=path):
                self.assertEqual(ownership.filesystem_type(path, MOUNTINFO), fstype)

    def test_nonlocal_and_unknown_filesystems_are_unsupported(self):
        for path in ("/mnt/net share/repo/.git", "/srv/fuse/r/.git", "/srv/cifs/.git"):
            with self.subTest(path=path), self.assertRaises(ownership.Unsupported):
                ownership.check_local_filesystem(path, MOUNTINFO)
        for path in ("/home/x/.git", "/srv/mem/.git", "/mnt/net share/local/.git", "/srv/overlay/g"):
            with self.subTest(path=path):
                ownership.check_local_filesystem(path, MOUNTINFO)

    def test_real_checkout_passes_preflight_and_the_two_process_probe(self):
        ownership.preflight(self.checkout.git_dir)
        lock = ownership.body_lock(self.body)
        lock.acquire()
        self.addCleanup(lock.release)
        ownership.contention_probe(lock)

    def test_contention_probe_rejects_a_lock_another_process_can_take(self):
        lock = ownership.body_lock(self.body)
        lock.acquire()
        lock.release()
        with self.assertRaisesRegex(ownership.Unsupported, "acquired"):
            ownership.contention_probe(lock)

    def test_platform_without_proc_or_boot_identity_is_unsupported(self):
        with mock.patch("runtime.ownership.boot_id", side_effect=OSError("no proc")):
            with self.assertRaises(ownership.Unsupported):
                ownership.preflight(self.checkout.git_dir)
        with mock.patch("runtime.ownership.sys.platform", "darwin"):
            with self.assertRaisesRegex(ownership.Unsupported, "Linux"):
                ownership.preflight(self.checkout.git_dir)


class IdentityTests(ProcessCase):
    def test_identity_records_boot_pid_start_group_and_session(self):
        proc = self.sleeper()
        identity = ownership.identify(proc.pid)
        self.assertEqual(identity.boot_id,
                         Path("/proc/sys/kernel/random/boot_id").read_text().strip())
        self.assertEqual((identity.pid, identity.pgid, identity.sid), (proc.pid,) * 3)
        self.assertEqual(identity.start_time, start_time(proc.pid))
        self.assertEqual(ownership.Identity.from_json(identity.to_json()), identity)
        self.assertEqual(ownership.observe_group(identity).state, "alive")
        proc.kill()
        proc.wait(timeout=DEADLINE)
        self.assertEqual(ownership.observe_group(identity).state, "exited")

    def test_command_names_with_spaces_and_parentheses(self):
        proc = self.sleeper("open('/proc/self/comm', 'w').write('a) b (c')\n"
                            "import time; time.sleep(60)")
        wait_until(lambda: Path(f"/proc/{proc.pid}/comm").read_text().strip() == "a) b (c")
        identity = ownership.identify(proc.pid)
        self.assertEqual((identity.pgid, identity.start_time), (proc.pid, start_time(proc.pid)))

    def test_observation_errors_are_unknown_not_exited(self):
        proc = self.sleeper()
        identity = ownership.identify(proc.pid)
        with mock.patch("runtime.ownership._read_stat", side_effect=PermissionError("injected")):
            observation = ownership.observe_group(identity)
            self.assertEqual(observation.state, "unknown")
            self.assertIn("injected", observation.detail)
            with self.assertRaises(ownership.ObservationError):
                ownership.identify(proc.pid)
            self.assertFalse(ownership.signal_group(identity, signal.SIGKILL))
        self.assertIsNone(proc.poll())
        proc.kill()
        proc.wait(timeout=DEADLINE)
        with mock.patch("runtime.ownership._proc_pids", side_effect=OSError("scan failed")):
            self.assertEqual(ownership.observe_group(identity).state, "unknown")

    def test_pid_identity_mismatch_is_never_signalled(self):
        proc = self.sleeper()
        real = ownership.identify(proc.pid)
        for wrong in (dataclasses.replace(real, start_time=real.start_time + 1),
                      dataclasses.replace(real, boot_id=str(uuid.uuid4()))):
            with self.subTest(wrong=wrong):
                self.assertFalse(ownership.signal_group(wrong, signal.SIGKILL))
                observation = ownership.terminate_group(wrong, grace=0.2)
                self.assertEqual(observation.state, "exited")
                self.assertEqual(observation.signals, [])
                self.assertIsNone(proc.poll())

    def test_leader_gone_with_surviving_member_is_unknown_and_not_signalled(self):
        leader, identity, member = self.group(ignore_term=False, leader_exits=True)
        self.assertEqual(leader.wait(timeout=DEADLINE), 0)
        observation = ownership.observe_group(identity)
        self.assertEqual(observation.state, "unknown")
        self.assertEqual(observation.members, [member])
        self.assertFalse(ownership.signal_group(identity, signal.SIGKILL))
        self.assertFalse(gone(member))

    def test_terminate_group_kills_a_term_ignoring_member_within_grace(self):
        leader, identity, member = self.group(ignore_term=True, leader_exits=False)
        observation = ownership.terminate_group(identity, grace=0.3)
        self.assertEqual(observation.state, "exited")
        self.assertEqual(observation.signals, ["SIGTERM", "SIGKILL"])
        self.assertEqual(leader.wait(timeout=DEADLINE), -signal.SIGTERM)
        wait_until(lambda: gone(member), what="member exit")
        self.assertEqual(ownership.terminate_group(identity, grace=0.3).signals, [])


class BarrierTests(ProcessCase):
    def barrier(self, kind="coordinator", **fields):
        doc = ownership.new_barrier(kind, run_id=self.run.run_id, invocation_id=str(uuid.uuid4()))
        doc.update(fields)
        ownership.write_barrier(self.body, doc)
        return doc

    def test_barrier_documents_are_validated(self):
        base = ownership.new_barrier("coordinator", run_id=self.run.run_id,
                                     invocation_id=str(uuid.uuid4()))
        self.assertEqual((base["state"], base["id"]), ("pending", base["invocation_id"]))
        worker = ownership.new_barrier("native-worker", run_id=self.run.run_id,
                                       invocation_id=str(uuid.uuid4()))
        self.assertNotEqual(worker["id"], worker["invocation_id"])
        identity = ownership.identify(os.getpid()).to_json()
        bad = [dict(base, state="launched"), dict(base, type="daemon"), dict(base, state="settled"),
               dict(base, state="registered"), dict(base, extra=1), dict(base, identity={"pid": 1}),
               dict(worker, state="registered"), dict(worker, state="launched", identity=identity),
               dict(base, id="../escape")]
        launched = dict(base, state="launched", identity=identity)
        deadline = {"monotonic": time.monotonic() + 900, "grace_seconds": 5}
        bad += [dict(base, deadline=deadline), dict(worker, deadline=deadline),
                dict(launched, deadline={"monotonic": -1, "grace_seconds": 5}),
                dict(launched, deadline={"monotonic": 10}),
                dict(launched, deadline={"monotonic": 10, "grace_seconds": 0}),
                dict(launched, deadline={"monotonic": 10, "grace_seconds": float("inf")}),
                dict(launched, deadline={**deadline, "clock": "realtime"}),
                dict(launched, deadline=900)]
        for doc in bad:
            with self.subTest(doc=doc), self.assertRaises(protocol.ProtocolError):
                ownership.write_barrier(self.body, doc)
        self.assertIsNone(base["deadline"])
        ownership.write_barrier(self.body, dict(launched, deadline=deadline))
        self.assertEqual(ownership.read_barrier(self.body, base["id"])["deadline"], deadline)
        ownership.write_barrier(self.body, launched)
        self.assertEqual(ownership.read_barrier(self.body, base["id"])["state"], "launched")
        path = Path(self.body.dir, "barriers", f"{base['id']}.json")
        self.assertEqual(path.stat().st_mode & 0o777, 0o600)

    def test_pending_process_barriers_have_a_required_observation_and_inspect(self):
        pending = [self.barrier(kind) for kind in ("coordinator", "managed-worker")]
        for doc in pending:
            self.assertIn("never released", ownership.required_observation(self.body, doc))
        code, report = run_cli("inspect", "--workspace", str(self.ws), "--body", "HELP", "--json")
        self.assertEqual(code, 0, report)
        self.assertEqual({item["barrier"]["id"] for item in report["barriers"]},
                         {doc["id"] for doc in pending})
        for item in report["barriers"]:
            self.assertIn("never released", item["required"])

    def test_free_kernel_lock_never_clears_a_barrier(self):
        proc = self.sleeper()
        doc = self.barrier(state="launched", identity=ownership.identify(proc.pid).to_json())
        lock = ownership.body_lock(self.body)
        lock.acquire()
        lock.release()
        resolution = ownership.resolve_barriers(self.body)
        self.assertEqual([item["barrier"]["id"] for item in resolution.blocked], [doc["id"]])
        self.assertIn("alive", resolution.blocked[0]["reason"])
        self.assertEqual(resolution.settled, [])
        self.assertEqual(ownership.read_barrier(self.body, doc["id"])["state"], "launched")
        self.assertEqual([item["id"] for item in ownership.unresolved(self.body)], [doc["id"]])
        self.assertIsNone(proc.poll())

    def test_resolution_settles_only_definite_exits(self):
        never = self.barrier()
        exited = self.sleeper()
        exited_identity = ownership.identify(exited.pid)
        exited.kill()
        exited.wait(timeout=DEADLINE)
        gone_barrier = self.barrier(state="launched", identity=exited_identity.to_json())
        live = self.sleeper()
        live_identity = ownership.identify(live.pid).to_json()
        reused = self.barrier(state="launched",
                              identity=dict(live_identity, start_time=live_identity["start_time"] - 1))
        native = self.barrier("native-worker", state="registered", harness="claude", handle="agent-7")
        reserved = self.barrier("native-worker", harness="claude")
        resolution = ownership.resolve_barriers(self.body)
        settled = {doc["id"]: doc["settlement"]["basis"] for doc in resolution.settled}
        self.assertEqual(settled, {never["id"]: "never-released", gone_barrier["id"]: "observed-exit",
                                   reused["id"]: "observed-exit"})
        blocked = {item["barrier"]["id"]: item for item in resolution.blocked}
        self.assertEqual(set(blocked), {native["id"], reserved["id"]})
        self.assertIn("worker settle", blocked[native["id"]]["required"])
        self.assertIsNone(live.poll())
        self.assertEqual({doc["id"] for doc in ownership.unresolved(self.body)},
                         {native["id"], reserved["id"]})

    def test_unknown_observation_keeps_the_barrier(self):
        live = self.sleeper()
        doc = self.barrier(state="launched", identity=ownership.identify(live.pid).to_json())
        with mock.patch("runtime.ownership._read_stat", side_effect=PermissionError("injected")):
            resolution = ownership.resolve_barriers(self.body)
        self.assertEqual([item["barrier"]["id"] for item in resolution.blocked], [doc["id"]])
        self.assertIn("unknown", resolution.blocked[0]["reason"])
        self.assertEqual(ownership.read_barrier(self.body, doc["id"])["state"], "launched")

    def test_corrupt_barrier_is_never_read_as_free(self):
        directory = Path(self.body.dir, "barriers")
        directory.mkdir(mode=0o700)
        (directory / f"{uuid.uuid4()}.json").write_text("{")
        with self.assertRaises(state.CorruptRecord):
            ownership.unresolved(self.body)
        with self.assertRaises(state.CorruptRecord):
            ownership.resolve_barriers(self.body)
        for path in directory.iterdir():
            path.unlink()
        (directory / f".tmp.{uuid.uuid4()}.json.abc").write_text("{")
        self.assertEqual(ownership.list_barriers(self.body), [])


class OrphanTerminationTests(ProcessCase):
    """Cold-path termination signals verified members individually through pidfds."""

    def test_member_surviving_its_terminated_leader_is_killed_through_its_pidfd(self):
        identity, member = self.orphan_group(ignore_term=True)
        observation = ownership.terminate_orphan(identity, grace=0.3)
        self.assertEqual(observation.state, "exited", observation)
        self.assertEqual(observation.signals, ["SIGTERM", "SIGKILL"])
        self.assertTrue(gone(identity.pid))
        wait_until(lambda: gone(member), what="member exit")

    def test_identity_mismatch_signals_nothing(self):
        identity, member = self.orphan_group(ignore_term=False)
        for wrong in (dataclasses.replace(identity, start_time=identity.start_time + 1),
                      dataclasses.replace(identity, boot_id=str(uuid.uuid4()))):
            with self.subTest(wrong=wrong):
                observation = ownership.terminate_orphan(wrong, grace=0.2)
                self.assertEqual(observation.signals, [])
                self.assertFalse(gone(identity.pid))
                self.assertFalse(gone(member))

    def test_leader_gone_with_surviving_member_is_never_signalled(self):
        leader, identity, member = self.group(ignore_term=False, leader_exits=True)
        self.assertEqual(leader.wait(timeout=DEADLINE), 0)
        observation = ownership.terminate_orphan(identity, grace=0.2)
        self.assertEqual((observation.state, observation.signals), ("unknown", []))
        self.assertFalse(gone(member))

    def test_a_candidate_is_checked_again_after_its_pidfd_is_opened(self):
        identity, member = self.orphan_group(ignore_term=False)
        bystander = self.sleeper()
        real_stat, calls = ownership._stat, []

        def stat(pid):
            info = real_stat(pid)
            if pid == bystander.pid and info is not None and not calls:
                calls.append(pid)  # a group member at scan time, then another process
                return dataclasses.replace(info, pgid=identity.pgid, sid=identity.sid)
            return info
        with mock.patch("runtime.ownership._stat", side_effect=stat):
            observation = ownership.terminate_orphan(identity, grace=0.3)
        self.assertEqual(calls, [bystander.pid])
        self.assertEqual(observation.state, "exited")
        self.assertIsNone(bystander.poll())
        wait_until(lambda: gone(member), what="member exit")

    def test_exit_observation_works_for_pidfds_above_the_select_limit(self):
        """A large verified group holds many pidfds; select(2) rejects fd >= FD_SETSIZE."""
        soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
        wanted = 2048
        if hard != resource.RLIM_INFINITY and hard < wanted:
            self.skipTest(f"the open-file hard limit {hard} is below {wanted}")
        resource.setrlimit(resource.RLIMIT_NOFILE, (wanted, hard))
        self.addCleanup(resource.setrlimit, resource.RLIMIT_NOFILE, (soft, hard))
        proc = self.sleeper()
        low = ownership._open_pidfd(proc.pid)
        self.addCleanup(os.close, low)
        high = os.dup2(low, 1500)
        self.addCleanup(os.close, high)
        self.assertGreaterEqual(high, 1024)
        self.assertFalse(ownership._exited(high))
        proc.kill()
        proc.wait(timeout=DEADLINE)
        wait_until(lambda: ownership._exited(high), what="the pidfd to report the exit")

    def barrier(self, identity, deadline):
        return ownership.write_barrier(self.body, dict(
            ownership.new_barrier("coordinator", run_id=self.run.run_id,
                                  invocation_id=str(uuid.uuid4())),
            state="launched", identity=identity.to_json(), deadline=deadline))

    def test_resolution_terminates_only_groups_past_their_deadline_and_grace(self):
        early, early_member = self.orphan_group(ignore_term=True)
        waiting = self.barrier(early, {"monotonic": time.monotonic() + 60, "grace_seconds": 0.2})
        late, late_member = self.orphan_group(ignore_term=True)
        expired = self.barrier(late, {"monotonic": time.monotonic() - 1, "grace_seconds": 0.2})
        resolution = ownership.resolve_barriers(self.body)
        [blocked] = resolution.blocked
        self.assertEqual(blocked["barrier"]["id"], waiting["id"])
        self.assertIn("deadline", blocked["required"])
        self.assertFalse(gone(early.pid) or gone(early_member))
        [settled] = resolution.settled
        self.assertEqual(settled["id"], expired["id"])
        self.assertEqual(settled["settlement"]["basis"], "deadline-terminated")
        self.assertIn("SIGKILL", settled["settlement"]["detail"])
        wait_until(lambda: gone(late_member), what="member exit")
        self.assertTrue(gone(late.pid))
        passed = ownership.write_barrier(self.body, dict(
            waiting, deadline={"monotonic": time.monotonic() - 1, "grace_seconds": 0.2}))
        self.assertIn("has passed", ownership.required_observation(self.body, passed))


class NativeWorkerTests(ProcessCase):
    def setUp(self):
        super().setUp()
        self.invocation = str(uuid.uuid4())

    def register(self, doc):
        return ownership.register_native(self.body, self.run.run_id, self.invocation, doc)

    def reserve_and_attach(self, handle="agent-7"):
        pending = self.register({"schema_version": 1, "harness": "claude",
                                 "description": "Review HELP-1"})
        attached = self.register({"schema_version": 1, "worker": pending["id"], "harness": "claude",
                                  "handle": handle})
        return pending, attached

    def evidence(self, worker_id, **changes):
        doc = {"schema_version": 1, "worker": worker_id, "harness": "claude", "handle": "agent-7",
               "terminal_status": "completed", "observed_by": "Claude TaskOutput for agent-7",
               "observation": "status: completed",
               "limits": "Native agent lifecycle observed through the harness only"}
        doc.update(changes)
        return {key: value for key, value in doc.items() if value is not None}

    def test_reserve_then_attach_then_settle_with_terminal_evidence(self):
        pending, attached = self.reserve_and_attach()
        self.assertEqual((pending["state"], pending["handle"]), ("pending", None))
        self.assertEqual((attached["state"], attached["handle"]), ("registered", "agent-7"))
        data = json.dumps(self.evidence(pending["id"])).encode()
        settled = ownership.settle_native(self.body, self.invocation, pending["id"], data,
                                          source="/tmp/evidence file.json")
        settlement = settled["settlement"]
        self.assertEqual((settled["state"], settlement["basis"]), ("settled", "evidence"))
        self.assertEqual(settlement["evidence_sha256"], sha256(data))
        self.assertEqual(settlement["source"], "/tmp/evidence file.json")
        self.assertEqual(settlement["terminal_status"], "completed")
        self.assertEqual(settlement["observed_by"], "Claude TaskOutput for agent-7")
        self.assertIn("harness", settlement["observation_limits"])
        self.assertEqual(ownership.unresolved(self.body), [])

    def test_bare_done_and_mismatched_evidence_do_not_settle(self):
        pending, _ = self.reserve_and_attach()
        wid = pending["id"]
        bad = [b"done", b'"done"', json.dumps({"status": "done"}).encode()]
        bad += [json.dumps(self.evidence(wid, **change)).encode() for change in (
            {"terminal_status": "done"}, {"handle": "agent-8"}, {"harness": "codex"},
            {"worker": str(uuid.uuid4())}, {"observation": ""}, {"observed_by": None},
            {"terminal_status": None}, {"extra": "x"})]
        for data in bad:
            with self.subTest(data=data), self.assertRaises(protocol.ProtocolError):
                ownership.settle_native(self.body, self.invocation, wid, data, source="e.json")
        with self.assertRaises(state.StateError):
            ownership.settle_native(self.body, str(uuid.uuid4()), wid,
                                    json.dumps(self.evidence(wid)).encode(), source="e.json")
        self.assertEqual([doc["id"] for doc in ownership.unresolved(self.body)], [wid])

    def test_registration_order_is_enforced(self):
        with self.assertRaises(protocol.ProtocolError):
            self.register({"schema_version": 1, "harness": "claude", "handle": "agent-1"})
        pending = self.register({"schema_version": 1, "harness": "claude"})
        with self.assertRaises(state.StateError):
            ownership.settle_native(self.body, self.invocation, pending["id"],
                                    json.dumps(self.evidence(pending["id"])).encode(), source="e")
        attach = {"schema_version": 1, "worker": pending["id"], "harness": "claude",
                  "handle": "agent-7"}
        self.register(attach)
        with self.assertRaises(state.StateError):
            self.register(attach)
        with self.assertRaises(state.StateError):
            self.register(dict(attach, worker=str(uuid.uuid4())))
        with self.assertRaises(state.StateError):
            ownership.register_native(self.body, self.run.run_id, str(uuid.uuid4()),
                                      dict(attach, worker=pending["id"]))


class StopFlagTests(ProcessCase):
    def test_stop_is_durable_and_cleared_only_explicitly(self):
        self.assertFalse(ownership.stop_requested(self.run))
        ownership.request_stop(self.run, "operator stop")
        self.assertTrue(ownership.stop_requested(self.run))
        self.assertTrue(ownership.stop_requested(self.run))
        self.assertTrue(ownership.clear_stop(self.run))
        self.assertFalse(ownership.stop_requested(self.run))
        self.assertFalse(ownership.clear_stop(self.run))

    def test_stop_is_written_under_the_control_lock(self):
        holder = self.hold(ownership.control_lock(self.run).path)
        with self.assertRaises(ownership.LockBusy):
            ownership.request_stop(self.run, "operator stop", wait=0.2)
        self.assertFalse(ownership.stop_requested(self.run))
        holder.stdin.close()
        holder.wait(timeout=DEADLINE)
        ownership.request_stop(self.run, "operator stop")
        self.assertTrue(ownership.stop_requested(self.run))


if __name__ == "__main__":
    unittest.main()
