"""Read selectors from a private snapshot; share rules with apply."""

import json, os, pathlib, shutil, sqlite3, tempfile


def selector_rows(db, kind):
    tables = ['threads'] if kind == 'codex-db' else [row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")]
    column = 'cwd' if kind == 'codex-db' else 'workspace_uris'
    result = []
    for table in tables:
        quoted = '"' + table.replace('"', '""') + '"'
        if column in {row[1] for row in db.execute('PRAGMA table_info('+quoted+')')}:
            values = [row[0] for row in db.execute('SELECT DISTINCT '+column+' FROM '+quoted) if row[0]]
            result.append((quoted, column, values))
    if not result:
        raise Refusal('missing-directory-selector-column')
    return result


def selectors(value):
    return json.loads(value) if value.startswith('[') else [value]


def row_keys(rows):
    return {key for _, _, values in rows for value in values for key in selectors(value)}


def inspect_sqlite(path, kind, mappings, return_keys=False):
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
        raise Refusal('directory-index-changing')
    db = sqlite3.connect(str(target))
    try:
        keys = row_keys(selector_rows(db, kind))
        return keys if return_keys else selector_status(keys, mappings)
    finally:
        db.close()
        snapshot.cleanup()
