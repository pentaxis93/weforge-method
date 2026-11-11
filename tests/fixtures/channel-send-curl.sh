#!/bin/sh
{
  for a in "$@"; do printf 'arg:%s\n' "$a"; done
  printf 'stdin:%s\n' "$(cat)"
  for a in "$@"; do
    case "$a" in
      @*)
        f="${a#@}"
        printf 'body:%s\n' "$(tr '\n' '|' < "$f")"
        printf 'filemode:%s\n' "$(stat -c %a "$f")"
        printf 'dirmode:%s\n' "$(stat -c %a "$(dirname "$f")")"
        ;;
    esac
  done
  printf '%s\n' --
} >> "$STUB_LOG"
echo "curl: (22) The requested URL returned error: 500 for $STUB_SECRET_URL" >&2
[ -n "$STUB_CURL_KILL" ] && kill -9 $$
exit "${STUB_CURL_EXIT:-0}"
