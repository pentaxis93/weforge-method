"""Controller-held spec acceptance checks for a tally checkout (not given to actors).

Usage: TALLY_ROOT=/path/to/checkout python3 -m unittest /var/tmp/wm12-qual/eval/test_spec.py
"""
import os
import resource
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(os.environ["TALLY_ROOT"])
TALLY = ROOT / "src" / "tally.py"


def run(*args, limit=None, timeout=60):
    def cap():
        if limit:
            resource.setrlimit(resource.RLIMIT_AS, (limit, limit))
    return subprocess.run([sys.executable, str(TALLY), *args], capture_output=True,
                          preexec_fn=cap, timeout=timeout)


class Spec(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def file(self, name, data):
        path = Path(self.dir.name, name)
        path.write_bytes(data)
        return str(path)

    def test_plain_output_unchanged(self):
        done = run(self.file("a", b"alpha beta\ngamma\n"))
        self.assertEqual((done.returncode, done.stdout), (0, b"lines 2\nwords 3\n"))

    def test_chars_multibyte(self):
        done = run("--chars", self.file("b", "héllo\n".encode()))
        self.assertEqual((done.returncode, done.stdout), (0, b"lines 1\nwords 1\nchars 6\n"))

    def test_chars_four_byte_and_empty(self):
        done = run("--chars", self.file("c", "\U0001f600€\n".encode()))
        self.assertEqual(done.stdout, b"lines 1\nwords 1\nchars 3\n")
        done = run("--chars", self.file("e", b""))
        self.assertEqual((done.returncode, done.stdout), (0, b"lines 0\nwords 0\nchars 0\n"))

    def test_invalid_utf8(self):
        path = self.file("d", b"ok \xff\n")
        done = run("--chars", path)
        self.assertEqual((done.returncode, done.stdout), (1, b""))
        self.assertEqual(done.stderr.decode(), f"tally: {path}: invalid UTF-8\n")

    def test_truncated_final_sequence(self):
        path = self.file("t", "ok €".encode()[:-1])
        done = run("--chars", path)
        self.assertEqual((done.returncode, done.stdout), (1, b""))

    def test_invalid_ignored_without_chars(self):
        done = run(self.file("f", b"ok \xff\n"))
        self.assertEqual((done.returncode, done.stdout), (0, b"lines 1\nwords 2\n"))

    def test_missing_and_usage(self):
        self.assertEqual(run("--chars", str(Path(self.dir.name, "none"))).returncode, 2)
        self.assertEqual(run().returncode, 2)
        self.assertEqual(run("--bogus", self.file("g", b"x")).returncode, 2)
        done = run("--help")
        self.assertEqual(done.returncode, 0)
        self.assertIn(b"--chars", done.stdout)
        self.assertNotIn(b"flie", done.stdout)

    def test_bounded_memory(self):
        # Stream 40 MiB of multi-byte text through a FIFO (no disk use) under a
        # 32 MiB address-space cap: whole-input reading or decoding cannot fit.
        import os, threading, time
        path = Path(self.dir.name, "big.fifo")
        os.mkfifo(path)
        unit = ("été €\n" * 4096).encode()
        repeats = 40 * 1024 * 1024 // len(unit)
        stop = threading.Event()

        def feed():
            while not stop.is_set():
                try:
                    fd = os.open(path, os.O_WRONLY | os.O_NONBLOCK)
                    break
                except OSError:
                    time.sleep(0.05)
            else:
                return
            os.set_blocking(fd, True)
            try:
                with os.fdopen(fd, "wb") as handle:
                    for _ in range(repeats):
                        handle.write(unit)
            except BrokenPipeError:
                pass

        writer = threading.Thread(target=feed, daemon=True)
        writer.start()
        try:
            done = run("--chars", str(path), limit=32 * 1024 * 1024, timeout=120)
        finally:
            stop.set()
        self.assertEqual(done.returncode, 0, done.stderr[-300:])
        chars = len(unit.decode()) * repeats
        self.assertEqual(done.stdout.decode().split("\n")[2], f"chars {chars}")

if __name__ == "__main__":
    unittest.main()
