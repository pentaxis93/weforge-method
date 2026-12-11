"""Reversible edits of named harness selectors; never print stored payloads."""

import json
import os
import re
import stat
import sys
import tempfile
try:
    import tomllib
except ImportError:
    print('python-tomllib-unavailable', file=sys.stderr)
    sys.exit(2)
from urllib.parse import quote


def rekey(value, mappings):
    if not isinstance(value, dict):
        raise Refusal('selector-map-not-object')
    result = {}
    for key, item in value.items():
        key = address(key, mappings)
        if key in result:
            raise Refusal('replacement-selector-occupied')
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
                encoded = encode_toml(raw, mappings)
                if encoded != raw:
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
    wanted = expected(before)
    if tomllib.loads(text) != wanted:
        raise Refusal('unsupported-toml-path-key')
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
                    raise Refusal('replacement-selector-occupied')
                seen.add(new)
                if new != key:
                    changes.append((start, i, json.dumps(new, ensure_ascii=False)))
                i = space(i)
                if text[i] != ':':
                    raise Refusal('invalid-json-object')
                i = space(visit(i+1, path+(key,)))
                if text[i] == ',':
                    i = space(i+1)
                elif text[i] != '}':
                    raise Refusal('invalid-json-separator')
            return i+1
        if text[i] == '[':
            i = space(i+1)
            while text[i] != ']':
                i = space(visit(i, path+('*',)))
                if text[i] == ',':
                    i = space(i+1)
                elif text[i] != ']':
                    raise Refusal('invalid-json-array')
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
            raise Refusal('unsupported-export-section')
        following = re.search(r'(?m)^[ \t]*\[', text[header.end():])
        end = header.end()+following.start() if following else len(text)
        section = text[header.end():end]
        field = re.search(r'(?m)^[ \t]*cities[ \t]*=', section)
        if not field:
            raise Refusal('missing-export-city-list')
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
            raise Refusal('unsupported-export-cities')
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
            raise Refusal('missing-codex-session-metadata')
        return (json_edit(first, string_fields=(('payload','cwd'),), mappings=mappings)+sep+body).encode()
    raise Refusal('unsupported-selector-kind')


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
        rows = selector_rows(db, kind)
        if selector_status(row_keys(rows), mappings)[1]:
            raise Refusal('replacement-directory-selector-occupied')
        changed = False
        for table, column, values in rows:
            for value in values:
                after = json_edit(value, string_fields=(('*',),), mappings=mappings) if value.startswith('[') else address(value, mappings)
                if after != value:
                    db.execute('UPDATE '+table+' SET '+column+'=? WHERE '+column+'=?',(after,value))
                    changed = True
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
    raise Refusal('selector-file-changing')


def discovery(path, kind, mappings):
    # Fingerprint only discovery selectors, normalized to the later roots.
    # Unrelated writers and opaque conversation/trust payloads do not affect it.
    import hashlib
    if kind in ('codex-db', 'antigravity-db'):
        keys = list(inspect_sqlite(path, kind, mappings, return_keys=True))
    else:
        with open(path, 'rb') as source:
            data = source.read()
        keys = []
        if kind == 'codex-config':
            def visit(value):
                if isinstance(value, dict):
                    for key, item in value.items():
                        keys.append(key)
                        visit(item)
                elif isinstance(value, list):
                    for item in value:
                        visit(item)
            visit(tomllib.loads(data.decode()))
        elif kind == 'export-config':
            keys = tomllib.loads(data.decode()).get('events', {}).get('export', {}).get('cities', [])
        elif kind == 'antigravity-history':
            keys = [json.loads(line).get('workspace', '') for line in data.splitlines() if line.strip()]
        elif kind == 'codex-rollout':
            keys = [json.loads(data.split(b'\n', 1)[0]).get('payload', {}).get('cwd', '')]
        else:
            value = json.loads(data)
            if kind == 'claude':
                value = value.get('projects', {})
            elif kind == 'antigravity-trust':
                value = value.get('trustedWorkspaces', {})
            keys = list(value)
    reverse = [(new, old) for old, new in mappings]
    selected = [address(key, mappings) for key in keys if isinstance(key, str)
                and (address(key, mappings) != key or address(key, reverse) != key)]
    return {
        'digest': hashlib.sha256(json.dumps(sorted(selected), ensure_ascii=False).encode()).hexdigest(),
        'selectors': sorted({hashlib.sha256(key.encode()).hexdigest() for key in selected}),
    }


def main():
    path, kind, encoded, mode = sys.argv[1:]
    mappings = json.loads(encoded)
    if mode == 'discovery':
        print(json.dumps(discovery(path, kind, mappings)))
        return
    if kind in ('codex-db', 'antigravity-db'):
        if mode in ('inspect', 'preview', 'readback'):
            status = inspect_sqlite(path, kind, mappings)
            if mode == 'inspect':
                print(json.dumps(status))
            elif mode == 'readback':
                print(json.dumps(status[0]))
            elif status[1]:
                raise Refusal('replacement-directory-selector-occupied')
        else:
            print(json.dumps(sqlite_edit(path, kind, mappings)))
    elif mode in ('preview', 'readback'):
        with open(path, 'rb') as source:
            before = source.read()
        after = transform(before, kind, mappings)
        if mode == 'readback':
            print(json.dumps(before != after))
    else:
        changed = publish(path, lambda data: transform(data, kind, mappings))
        print(json.dumps(changed))


if __name__ == '__main__':
    try:
        main()
    except Refusal as error:
        print(str(error), file=sys.stderr)
        sys.exit(2)
    except Exception:
        # Parser/database exceptions may echo private input. Only the dedicated
        # fixed refusal codes above may cross this subprocess boundary.
        sys.exit(2)
