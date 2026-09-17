"""Local control socket of a live run segment.

One request per connection: the client sends one JSON object and shuts down its
write side; the server answers with one JSON object and closes. The socket lives
in the run's private operational directory (0700) as `control.sock` and is bound
and reached through `/proc/self/fd/<directory-fd>/control.sock`, so long checkout
paths stay within the Unix socket path limit. Peers must share the supervisor's
user ID. Messages are association data, not authentication.

Requests carry `schema_version` 1 and `op`; responses carry `schema_version`,
`ok`, `op`, `reason` and, when `ok` is false, `error` (`invalid`, `association`,
`inactive`, `rejected` or `internal`).
"""
from __future__ import annotations

import errno
import os
from pathlib import Path
import socket
import stat
import struct
import threading
from typing import Callable

from . import protocol

MAX_MESSAGE = 16 * 1024 * 1024
ACCEPT_POLL = 0.2
CONNECTION_TIMEOUT = 30.0
UNREACHABLE = (errno.ENOENT, errno.ECONNREFUSED, errno.ENOTSOCK, errno.ENOTDIR)


class ControlError(Exception):
    """The control exchange failed."""


class Unreachable(ControlError):
    """No live supervisor listens on the control socket."""


def _read_all(conn: socket.socket) -> bytes:
    chunks, size = [], 0
    while True:
        chunk = conn.recv(65536)
        if not chunk:
            return b"".join(chunks)
        size += len(chunk)
        if size > MAX_MESSAGE:
            raise ControlError(f"control message exceeds {MAX_MESSAGE} bytes")
        chunks.append(chunk)


def _open_dir(path: Path) -> int:
    return os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)


def request(path: str | Path, message: dict, timeout: float | None = CONNECTION_TIMEOUT) -> dict:
    """Send one control request; Unreachable when no supervisor listens."""
    path = Path(path)
    try:
        directory = _open_dir(path)
    except OSError as exc:
        if exc.errno in UNREACHABLE:
            raise Unreachable(f"control socket directory {path.parent} is absent") from None
        raise ControlError(f"control socket directory {path.parent} is inaccessible: {exc}") from None
    conn = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM | socket.SOCK_CLOEXEC)
    conn.settimeout(CONNECTION_TIMEOUT if timeout is None else timeout)
    try:
        try:
            conn.connect(f"/proc/self/fd/{directory}/{path.name}")
        except OSError as exc:
            if exc.errno in UNREACHABLE:
                raise Unreachable(f"no supervisor listens on {path}") from None
            raise ControlError(f"cannot connect to {path}: {exc}") from None
        finally:
            os.close(directory)
        conn.sendall(protocol.dumps(message))
        conn.shutdown(socket.SHUT_WR)
        if timeout is None:
            conn.settimeout(None)
        data = _read_all(conn)
    except TimeoutError:
        raise ControlError(f"no control response from {path} within {timeout} seconds") from None
    except OSError as exc:
        raise ControlError(f"control exchange with {path} failed: {exc}") from None
    finally:
        conn.close()
    try:
        response = protocol.loads(data, "control response")
    except protocol.ProtocolError as exc:
        raise ControlError(str(exc)) from None
    if not isinstance(response, dict):
        raise ControlError("control response is not an object")
    return response


def error(op, kind: str, reason: str) -> dict:
    return {"schema_version": 1, "ok": False, "op": op, "error": kind, "reason": reason}


class Server:
    """Serve control requests on a thread per connection until closed."""

    def __init__(self, path: str | Path, handler: Callable[[dict], dict]):
        self.path = Path(path)
        self.handler = handler
        self._sock: socket.socket | None = None
        self._closed = threading.Event()
        self._thread: threading.Thread | None = None
        self._bound = False

    def start(self) -> None:
        """Bind and listen; on failure nothing this call opened or bound is left behind."""
        directory = _open_dir(self.path)
        sock = None
        try:
            try:
                info = os.lstat(self.path)
            except FileNotFoundError:
                info = None
            if info is not None:
                if not stat.S_ISSOCK(info.st_mode):
                    raise ControlError(f"{self.path} exists and is not a socket")
                os.unlink(self.path)  # left by an ended supervisor; the body lock is held
            sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM | socket.SOCK_CLOEXEC)
            sock.bind(f"/proc/self/fd/{directory}/{self.path.name}")
            self._bound = True
            os.chmod(self.path, 0o600)
            sock.listen(16)
            sock.settimeout(ACCEPT_POLL)
        except BaseException:
            if sock is not None:
                sock.close()
            self._unlink()
            raise
        finally:
            os.close(directory)
        self._sock = sock
        self._thread = threading.Thread(target=self._serve, name="weforge-control", daemon=True)
        self._thread.start()

    def _serve(self) -> None:
        while not self._closed.is_set():
            try:
                conn, _ = self._sock.accept()
            except TimeoutError:
                continue
            except OSError:
                if self._closed.is_set():
                    return
                continue
            threading.Thread(target=self._handle, args=(conn,), daemon=True).start()

    def _handle(self, conn: socket.socket) -> None:
        with conn:
            op = None
            try:
                conn.settimeout(CONNECTION_TIMEOUT)
                creds = conn.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, struct.calcsize("3i"))
                if struct.unpack("3i", creds)[1] != os.getuid():
                    response = error(None, "rejected", "control peers must share the supervisor's user")
                else:
                    message = protocol.loads(_read_all(conn), "control request")
                    op = message.get("op") if isinstance(message, dict) else None
                    response = self.handler(message)
            except protocol.ProtocolError as exc:
                response = error(op, "invalid", str(exc))
            except (ControlError, OSError):
                return
            except Exception as exc:  # the supervisor keeps serving and supervising
                response = error(op, "internal", f"{type(exc).__name__}: {exc}")
            try:
                conn.sendall(protocol.dumps(response))
            except OSError:
                pass

    def close(self) -> None:
        self._closed.set()
        if self._sock is not None:
            self._sock.close()
        if self._thread is not None:
            self._thread.join(timeout=2 * ACCEPT_POLL + 1)
        self._unlink()

    def _unlink(self) -> None:
        """Remove only a socket this server bound; never a path it refused to replace."""
        if not self._bound:
            return
        self._bound = False
        try:
            os.unlink(self.path)
        except FileNotFoundError:
            pass
