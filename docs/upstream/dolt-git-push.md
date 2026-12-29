# Dolt: a small push can send a large pack when a Git remote compacts

Small, regular pushes to a Dolt database on a Git remote can send nearly
the whole remote store when Dolt merges its table files. An opt-in to use
Dolt's existing no-conjoin store is the smallest change worth discussing.
That trades smaller uploads for more table files on reads. The choice
belongs with the maintainers, so the contribution is an issue.

Reproduced on Dolt [main at `39526cf`](https://github.com/dolthub/dolt/commit/39526cf074049ec873d94c307fcd28c34ae2c3f0)
and the latest release, [2.9.1](https://github.com/dolthub/dolt/releases/tag/v2.9.1).
Dolt's [contribution guide](https://www.dolthub.com/docs/guides/contributing/)
asks for tests under the relevant component. The reproduction follows the
bare-remote and SQL server setup in
[`sql-remotes-git.bats`](https://github.com/dolthub/dolt/blob/39526cf074049ec873d94c307fcd28c34ae2c3f0/integration-tests/bats/sql-remotes-git.bats).

The open and closed issues and pull requests checked on 2026-12-29 include
[#10537](https://github.com/dolthub/dolt/issues/10537) and [#10597](https://github.com/dolthub/dolt/pull/10597)
for general push latency, [#11739](https://github.com/dolthub/dolt/issues/11739)
for conjoins that fail over SSH, [#12328](https://github.com/dolthub/dolt/issues/12328)
for local table spools, and [#11949](https://github.com/dolthub/dolt/issues/11949)
for repeated downloads. [#11993](https://github.com/dolthub/dolt/pull/11993) added
settings the reproduction uses to disable Git history resets. This report
covers the upload during a successful conjoin.

## Issue text

### A small push can send a large pack when a Git remote compacts

On [Dolt main at `39526cf`](https://github.com/dolthub/dolt/commit/39526cf074049ec873d94c307fcd28c34ae2c3f0),
I pushed 64 KiB of new row data at a time to a bare `git+file://` remote
with 256 active table files. Both environment variables below were set to
disable Git history resets. One push sent 75,738 bytes and left 258 active
files. The next completed background compaction, reduced the count to four,
and sent 9,589,173 bytes. The new merged table file was 9,820,113 bytes.
On a slow link, a small write can therefore take as long to push as
several megabytes of new data.

Git 2.56.1, Linux. The measurements sum the bytes Git's receive-pack read
during each `CALL dolt_push`, including protocol framing. With the same
settings, the standalone script below reproduced the spike on Dolt 2.9.1,
from 75,612 to 9,583,677 bytes.

On the same main revision and settings, capping each large Git transfer at
256 KiB left 260 active files while the small branch updates landed. The
capped push sent 8,467,079 bytes, including 32 truncated attempts to install
the merged file. The next uncapped push sent 9,662,127 bytes and compaction
completed.

### Reproduction

Run this Bash script with Dolt and Git on `PATH`. It uses a fresh directory
and a loopback SQL server on port 19326. It disables Git history resets
so the transfer spike comes from the merged table file.

```bash
set -euo pipefail
cd "$(mktemp -d)"
root=$PWD
export DOLT_ROOT_PATH="$root"
export DOLT_GIT_REMOTE_MAX_HISTORY_COMMITS=0
export DOLT_GIT_REMOTE_RESET_HISTORY_ON_PRUNE=false
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=Test GIT_COMMITTER_EMAIL=test@example.com

git init -q --bare --initial-branch=main remote.git
empty=$(git -C remote.git mktree </dev/null)
git -C remote.git update-ref refs/heads/main "$(git -C remote.git commit-tree "$empty" -m seed)"

mkdir db client trace
(cd db && dolt init --name Test --email test@example.com)
cat > receive <<'RECEIVE'
#!/usr/bin/env bash
set -euo pipefail
capture=$(mktemp -d "$PUSH_TRACE/recv.XXXXXX")
tee "$capture/input.tmp" | git receive-pack "$@"
mv "$capture/input.tmp" "$capture/input"
RECEIVE
chmod +x receive
export PUSH_TRACE="$root/trace"
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=remote.origin.receivepack
export GIT_CONFIG_VALUE_0="$root/receive"

dolt sql-server --data-dir "$root" --host 127.0.0.1 --port 19326 >server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
cd client
sql() {
  dolt --host 127.0.0.1 --port 19326 --user root --password "" --no-tls --use-db db sql -q "$1"
}
for _ in {1..50}; do
  if grep -Fq 'Server ready. Accepting connections.' "$root/server.log"; then break; fi
  sleep 0.1
done
grep -Fq 'Server ready. Accepting connections.' "$root/server.log"
sql "
create table seq (n int primary key);
insert into seq with recursive s(n) as (select 0 union all select n+1 from s where n<63) select n from s;
create table t (id int primary key, payload varbinary(1024));
call dolt_remote('add', 'origin', 'git+file://$root/remote.git');
" > /dev/null

printf 'push\tactive_files\treceive_bytes\n'
previous=0
for i in {1..132}; do
  sql "
  insert into t select 64*$i+n, random_bytes(1024) from seq;
  call dolt_commit('-Am', 'batch $i');
  call dolt_push('origin', 'main');
  " > /dev/null
  files=$(git -C "$root/remote.git" show refs/dolt/data:manifest | awk -F: '{print (NF-5)/2}')
  total=$(stat -c %s "$PUSH_TRACE"/recv.*/input | awk '{ sum += $1 } END { print sum }')
  printf '%s\t%s\t%s\n' "$i" "$files" "$((total - previous))"
  previous=$total
done
```

Look for the drop in active-file count and the spike in received bytes.
The script counts completed transfers between samples, so background
compaction can shift which row shows the spike.

### What to change

[Dolt's Git remote factory](https://github.com/dolthub/dolt/blob/39526cf074049ec873d94c307fcd28c34ae2c3f0/go/libraries/doltcore/dbfactory/git_remote.go#L349)
opens [`NewGitStore`](https://github.com/dolthub/dolt/blob/39526cf074049ec873d94c307fcd28c34ae2c3f0/go/store/nbs/store.go#L758-L774),
which uses the inline conjoiner. The
[persister](https://github.com/dolthub/dolt/blob/39526cf074049ec873d94c307fcd28c34ae2c3f0/go/store/nbs/single_blob_bs_persister.go#L44-L95)
streams existing chunk records and a merged index into a new table file.
The compaction transfer uploads that file, which contains old row data.

Would you accept an opt-in for Git remotes to use
[`NewNoConjoinGitStore`](https://github.com/dolthub/dolt/blob/39526cf074049ec873d94c307fcd28c34ae2c3f0/go/store/nbs/store.go#L776-L791)?
It would let deployments with limited upload bandwidth avoid the spike, at
the expense of more active table files on reads.
