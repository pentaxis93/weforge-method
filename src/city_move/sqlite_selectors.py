"""Inspect address selectors in a private SQLite snapshot.

Only affected/collision booleans cross the subprocess boundary; database rows,
errors and conversation payloads remain private.
"""

import json, os, pathlib, shutil, sqlite3, sys, tempfile
from urllib.parse import unquote
path, kind, mappings = sys.argv[1:]
mappings = json.loads(mappings)
try:
    # SQLite's ordinary read-only mode can update the original shared-memory
    # sidecar; immutable mode misses committed WAL frames. Query a private
    # temporary snapshot of main/WAL/journal instead, leaving every original
    # file untouched. Reject a snapshot if any source changed during copying.
    def stamp():
        result = []
        for suffix in ('', '-wal', '-journal'):
            try:
                st = os.stat(path + suffix)
                result.append((st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns))
            except FileNotFoundError:
                result.append(None)
        return result
    snapshot = tempfile.TemporaryDirectory(prefix='weforge-city-move-index-')
    target = pathlib.Path(snapshot.name) / 'index.db'
    for attempt in range(3):
        before = stamp()
        for suffix, state in zip(('', '-wal', '-journal'), before):
            dest = str(target) + suffix
            if state is not None:
                with open(path + suffix, 'rb') as source, open(dest, 'wb', opener=lambda p, flags: os.open(p, flags, 0o600)) as output:
                    shutil.copyfileobj(source, output)
            elif os.path.exists(dest):
                os.unlink(dest)
        if before == stamp():
            break
    else:
        raise ValueError('directory index changed during observation')
    db = sqlite3.connect(str(target))
    keys = set()
    if kind == 'codex':
        keys.update(row[0] for row in db.execute('SELECT DISTINCT cwd FROM threads') if row[0])
    else:
        found = False
        for (table,) in db.execute("SELECT name FROM sqlite_master WHERE type='table'"):
            quoted = '"' + table.replace('"','""') + '"'
            if 'workspace_uris' not in {row[1] for row in db.execute('PRAGMA table_info(' + quoted + ')')}:
                continue
            found = True
            for (value,) in db.execute('SELECT workspace_uris FROM ' + quoted):
                if not value:
                    continue
                if value.startswith('['):
                    keys.update(json.loads(value))
                else:
                    keys.add(value)
        if not found:
            raise ValueError('missing workspace associations')
    db.close()
    snapshot.cleanup()
    keys = {unquote(k[7:] if k.startswith('file://') else k) for k in keys}
    affected, collision = False, False
    for key in keys:
        for old, new in mappings:
            if key == old or key.startswith(old + '/'):
                affected = True
                collision |= new + key[len(old):] in keys
    print(json.dumps([affected, collision]))
except Exception:
    sys.exit(2)
