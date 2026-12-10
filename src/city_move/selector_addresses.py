"""Shared address and collision rules; no stored values cross the boundary."""

import os
import re
from urllib.parse import quote, unquote_to_bytes


class Refusal(ValueError):
    """A fixed, public reason code, never a parser's input-bearing message."""


def raw_boundary(raw, length):
    consumed = end = 0
    if length:
        for token in re.finditer(r'%[0-9a-fA-F]{2}|.', raw, re.S):
            consumed += len(unquote_to_bytes(token.group()))
            end = token.end()
            if consumed >= length:
                break
    return end


def address(value, mappings):
    uri = value.startswith('file://')
    raw = value[7:] if uri else value
    path = unquote_to_bytes(raw) if uri else raw
    for old, new in mappings:
        root = old.encode('utf-8') if uri else old
        separator = b'/' if uri else '/'
        if path == root or path.startswith(root + separator):
            if not uri:
                return new + path[len(old):]
            # Replace only the changed root span. Preserve the unchanged parent
            # and every suffix byte, including escapes and their case, verbatim.
            shared = os.path.commonprefix((old, new))
            start = raw_boundary(raw, len(shared.encode('utf-8')))
            end = raw_boundary(raw, len(root))
            return 'file://' + raw[:start] + quote(new[len(shared):], safe='/') + raw[end:]
    return value


def canonical(value):
    return unquote_to_bytes(value[7:]) if value.startswith('file://') else value.encode('utf-8')


def selector_status(keys, mappings):
    current = {canonical(key) for key in keys}
    affected = collision = False
    for key in keys:
        updated = address(key, mappings)
        if updated != key:
            affected = True
            collision |= canonical(updated) in current
    return affected, collision
