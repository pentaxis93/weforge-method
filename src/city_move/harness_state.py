"""Reversible edits of named harness selectors; never print stored payloads."""

import json
import os
import re
import stat
import sys
import tempfile
import tomllib
from urllib.parse import quote, unquote


def address(value, mappings):
    uri = value.startswith('file://')
    path = unquote(value[7:]) if uri else value
    for old, new in mappings:
        if path == old or path.startswith(old + '/'):
            path = new + path[len(old):]
            return 'file://' + quote(path, safe='/') if uri else path
    return value


def rekey(value, mappings):
    if not isinstance(value, dict):
        raise ValueError('selector map must be an object')
    result = {}
    for key, item in value.items():
        key = address(key, mappings)
        if key in result:
            raise ValueError('replacement selector is occupied')
        result[key] = item
    return result


def toml_keys(text, mappings):
    # tomllib validates the input and the result. Token spans let us change only
    # quoted key bytes, leaving comments, values, order and line endings intact.
    token = re.compile(r'''(?s)\# [^\n]* | """ (?: \\. | (?!"""). )* """ | ''' +
                       r"'''(?:(?!''').)*'''" + r''' | " (?: \\. | [^"\\] )* " | ' [^']* ' | [^\s\#\[\]{}=.,"']+ | [\[\]{}=.,]''', re.X)
    tokens = list(token.finditer(text))
    changes = []
    header = False
    key_position = True
    for index, match in enumerate(tokens):
        raw = match.group()
        if raw.startswith('#'):
            continue
        # A table header begins at the start of a logical line. Values (including
        # arrays and multiline strings) remain opaque tokens, never key edits.
        prefix = text[text.rfind('\n', 0, match.start())+1:match.start()]
        if raw == '[' and not prefix.strip():
            header = True
        if raw in (']',) and header:
            header = False
            key_position = True
            continue
        if raw == '=':
            key_position = False
            continue
        if raw in ('{', ','):
            key_position = True
        if not prefix.strip() and not header and raw not in (']', '}'):
            key_position = True
        if raw.startswith(('"', "'")) and not raw.startswith(('"""', "'''")) and (header or key_position):
            following = tokens[index+1].group() if index+1 < len(tokens) else ''
            if header or following in ('.', '='):
                value = tomllib.loads('v = ' + raw)['v']
                updated = address(value, mappings)
                if updated != value:
                    encoded = "'" + updated + "'" if raw[0] == "'" and "'" not in updated else json.dumps(updated, ensure_ascii=False)
                    changes.append((match.start(), match.end(), encoded))
    before = tomllib.loads(text)
    for start, end, value in reversed(changes):
        text = text[:start] + value + text[end:]
    def expected(value):
        if isinstance(value, dict):
            mapped = rekey(value, mappings)
            return {key: expected(item) for key, item in mapped.items()}
        if isinstance(value, list):
            return [expected(item) for item in value]
        return value
    if tomllib.loads(text) != expected(before):
        raise ValueError('unsupported TOML path key representation')
    return text


def json_edit(text, key_maps=(), string_fields=(), mappings=()):
    # Record scalar token spans while parsing. No unrelated formatting or text
    # is rewritten, even in JSONL conversation records and opaque JSON values.
    decoder = json.JSONDecoder()
    changes = []
    def space(i):
        while i < len(text) and text[i].isspace():
            i += 1
        return i
    def visit(i, path):
        i = space(i)
        if text[i] == '{':
            i = space(i+1)
            seen = set()
            while text[i] != '}':
                start = i
                key, i = decoder.raw_decode(text, i)
                new = address(key, mappings) if path in key_maps else key
                if new in seen:
                    raise ValueError('replacement selector is occupied')
                seen.add(new)
                if new != key:
                    changes.append((start, i, json.dumps(new, ensure_ascii=False)))
                i = space(i)
                if text[i] != ':':
                    raise ValueError('invalid JSON object')
                i = space(visit(i+1, path+(key,)))
                if text[i] == ',':
                    i = space(i+1)
                elif text[i] != '}':
                    raise ValueError('invalid JSON separator')
            return i+1
        if text[i] == '[':
            i = space(i+1)
            while text[i] != ']':
                i = space(visit(i, path+('*',)))
                if text[i] == ',':
                    i = space(i+1)
                elif text[i] != ']':
                    raise ValueError('invalid JSON array')
            return i+1
        start = i
        value, i = decoder.raw_decode(text, i)
        if isinstance(value, str) and path in string_fields:
            new = address(value, mappings)
            if new != value:
                changes.append((start, i, json.dumps(new, ensure_ascii=False)))
        return i
    json.loads(text)
    visit(0, ())
    for start, end, new in sorted(changes, reverse=True):
        text = text[:start] + new + text[end:]
    return text


def transform(data, kind, mappings):
    text = data.decode('utf-8')
    if kind == 'codex-config':
        return toml_keys(text, mappings).encode()
    if kind == 'export-config':
        # Only the cities selector under events.export is changed. TOML token
        # editing is validated against the semantic document before publication.
        original = tomllib.loads(text)
        export = original.get('events', {}).get('export', {})
        if not export.get('endpoint', '').strip():
            return data
        changed = dict(export)
        changed['cities'] = [address(v, mappings) for v in export.get('cities', [])]
        if changed == export:
            return data
        header = re.search(r'(?m)^[ \t]*\[events\.export\][^\n]*(?:\n|$)', text)
        if not header:
            raise ValueError('unsupported event export section')
        following = re.search(r'(?m)^[ \t]*\[', text[header.end():])
        end = header.end()+following.start() if following else len(text)
        section = text[header.end():end]
        field = re.search(r'(?m)^[ \t]*cities[ \t]*=', section)
        if not field:
            raise ValueError('missing export city list')
        # Comments and string literals are indivisible tokens. Only strings in
        # the selected array are edited, including arrays spanning several lines.
        tokens = re.compile(r"\#[^\n]*|'[^']*'|\"(?:\\.|[^\"\\])*\"|[^\s]")
        changes = []
        depth = 0
        for token in tokens.finditer(section, field.end()):
            raw = token.group()
            if raw.startswith('#'):
                continue
            if raw == '[':
                depth += 1
            elif raw == ']':
                depth -= 1
                if depth == 0:
                    break
            elif raw.startswith(("'", '\"')) and depth:
                encoded = encode_toml(raw, mappings)
                if raw != encoded:
                    changes.append((header.end()+token.start(), header.end()+token.end(), encoded))
        updated = text
        for start, finish, encoded in reversed(changes):
            updated = updated[:start]+encoded+updated[finish:]
        expected = original.copy()
        expected['events'] = dict(original['events'])
        expected['events']['export'] = changed
        if tomllib.loads(updated) != expected:
            raise ValueError('unsupported event export cities representation')
        return updated.encode()
    if kind == 'claude':
        return json_edit(text, key_maps=(('projects',),), mappings=mappings).encode()
    if kind == 'antigravity-trust':
        return json_edit(text, key_maps=(('trustedWorkspaces',),), string_fields=(('trustedWorkspaces','*'),), mappings=mappings).encode()
    if kind in ('antigravity-cache', 'export-cursor'):
        return json_edit(text, key_maps=((),), mappings=mappings).encode()
    if kind == 'antigravity-history':
        return ''.join(json_edit(line, string_fields=(('workspace',),), mappings=mappings) if line.strip() else line for line in text.splitlines(keepends=True)).encode()
    if kind == 'codex-rollout':
        first, sep, body = text.partition('\n')
        metadata = json.loads(first)
        if metadata.get('type') != 'session_meta':
            raise ValueError('missing Codex session metadata')
        return (json_edit(first, string_fields=(('payload','cwd'),), mappings=mappings)+sep+body).encode()
    raise ValueError('unsupported selector kind')


def encode_toml(raw, mappings):
    value = tomllib.loads('v = ' + raw)['v']
    new = address(value, mappings)
    if new == value:
        return raw
    return "'"+new+"'" if raw[0] == "'" and "'" not in new else json.dumps(new, ensure_ascii=False)


def sqlite_edit(path, kind, mappings):
    import sqlite3
    # One transaction protects selectors and their search index together. Only
    # named text columns are updated; IDs, raw_summary and other bytes stay put.
    db = sqlite3.connect('file:' + quote(path, safe='/') + '?mode=rw', uri=True)
    try:
        db.execute('BEGIN IMMEDIATE')
        tables = ['threads'] if kind == 'codex-db' else [row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")]
        changed = False
        found = False
        for table in tables:
            quoted = '"' + table.replace('"','""') + '"'
            column = 'cwd' if kind == 'codex-db' else 'workspace_uris'
            if column not in {row[1] for row in db.execute('PRAGMA table_info('+quoted+')')}:
                continue
            found = True
            values = [row[0] for row in db.execute('SELECT DISTINCT '+column+' FROM '+quoted) if row[0]]
            def edit(value):
                return json_edit(value, string_fields=(('*',),), mappings=mappings) if value.startswith('[') else address(value, mappings)
            def selectors(value):
                return json.loads(value) if value.startswith('[') else [value]
            current = {item for value in values for item in selectors(value)}
            for value in values:
                after = edit(value)
                if after != value:
                    if any(address(key,mappings) != key and address(key,mappings) in current for key in selectors(value)):
                        raise ValueError('replacement directory selector is occupied')
                    db.execute('UPDATE '+quoted+' SET '+column+'=? WHERE '+column+'=?',(after,value))
                    changed = True
        if not found:
            raise ValueError('missing directory selector column')
        db.commit()
        return changed
    except BaseException:
        db.rollback()
        raise
    finally:
        db.close()


def publish(path, edit):
    # Reread immediately before publication and after it. A writer that changes
    # either inode or bytes while we prepare the temporary file causes a retry.
    for attempt in range(8):
        with open(path, 'rb') as source:
            before = source.read()
            stamp = os.fstat(source.fileno())
        after = edit(before)
        if before == after:
            return False
        fd, temp = tempfile.mkstemp(prefix='.city-move-', dir=os.path.dirname(path))
        try:
            with os.fdopen(fd, 'wb') as output:
                output.write(after)
                os.fchmod(output.fileno(), stat.S_IMODE(stamp.st_mode))
                output.flush()
                os.fsync(output.fileno())
            with open(path, 'rb') as current:
                now = os.fstat(current.fileno())
                if (now.st_ino, now.st_mtime_ns, now.st_ctime_ns) != (stamp.st_ino, stamp.st_mtime_ns, stamp.st_ctime_ns) or current.read() != before:
                    continue
            os.replace(temp, path)
            parent = os.open(os.path.dirname(path), os.O_RDONLY | os.O_DIRECTORY)
            try:
                os.fsync(parent)
            finally:
                os.close(parent)
            # Compare the selected fields, permitting unrelated concurrent edits.
            with open(path, 'rb') as check:
                current = check.read()
            if edit(current) == current:
                return True
        finally:
            if os.path.exists(temp):
                os.unlink(temp)
    raise ValueError('selector file changed repeatedly during publication')


def main():
    path, kind, encoded, mode = sys.argv[1:]
    mappings = json.loads(encoded)
    if kind in ('codex-db', 'antigravity-db'):
        if mode == 'preview':
            return
        print(json.dumps(sqlite_edit(path, kind, mappings)))
    elif mode == 'preview':
        with open(path, 'rb') as source:
            transform(source.read(), kind, mappings)
    else:
        changed = publish(path, lambda data: transform(data, kind, mappings))
        print(json.dumps(changed))


if __name__ == '__main__':
    try:
        main()
    except Exception:
        # Errors may contain private values. The Rust caller reports only the
        # location and operation; never forward a Python exception or payload.
        sys.exit(2)
