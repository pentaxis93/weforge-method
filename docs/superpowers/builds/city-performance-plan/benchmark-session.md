# city-performance: the benchmark's session, the scratch proof

Task 4.3 of city-performance's plan. It repeats [step 0's proof of the
session](../../../evidence/2026-11-city-performance-step0.md#5-the-benchmarks-session)
on the program's own command, in a fresh scratch city, and reads what step 0's
proof could not: the bead as `weforge-benchmark session create` makes it, and
the hook pair as `weforge-benchmark counts --hook` runs it. No store ID
appears here; `<id>` stands for the bead's.

Taken on Babbie on 2026-11-21, 11:55 to 12:10Z, on Gas City 1.5.1+7497 with the
supervisor's own `bd` 1.3.2, Dolt 2.6.2 and tmux 3.6a. The program was built
from this task's tree, which is Task 4.2's head and this task's change. The
scratch city is gone; the times and counts below are its own.

## In short

- **The bead the program makes is the bead step 0 proved.** `session create`
  made it through the real `bd` once, and it stayed byte-identical, `updated_at`
  included, over 20 ticks, a supervisor restart and 10 more ticks, and again
  after the hooks and the counts ran under it. No tmux session or pane started
  for it, and the city's events name it once, at its creation.
- **Both hooks resolve it.** Each hook's child, run directly under `session
  env`, printed no "no mail identity resolved"; with no identity the mail check
  returned in 0.2 s and did nothing.
- **A Gas City bump repeats this proof beside the counts**, since the identity
  rests on the reconciler skipping a state it does not know, which is upstream's
  behaviour and no patch of ours. [`docs/delivery.md`](../../../delivery.md)'s
  bump step says how.

## How it ran

**The city.** `gc init --file` made a city from a config of a workspace, a tmux
socket of its own (`s43`) and a 3 s patrol; `gc init --template ... --default-provider claude`
failed first, since the scratch `PATH` held no `claude`. The city holds Gas City's two
core agents, `dog` and `control-dispatcher`, each suspended by a patch, and no
other. Its `[orders] skip` names `dolt-remotes-patrol`, `mol-dog-backup` and
`mol-dog-stale-db`: no order that could reach a remote or another store. It
holds no copy of any store, so the checks about copies (1, 3, 4) did not apply.

**The safety checks,** each run before the supervisor started unless noted:

| Check | Reading |
| --- | --- |
| 2. its environment is its own | `env \| grep -E '^(BEADS\|GC\|BD)_'` printed only `GC_HOME=<scratch>/gchome`, from the starting shell and through `bash -c`; `HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` were inside the scratch directory; `__NIXOS_SET_ENVIRONMENT_DONE=1` |
| 5. its own supervisor | `gc supervisor status` under its `GC_HOME` named the scratch supervisor alone, and `grep -l <scratch> $HOME/.gc/*.toml` printed nothing before and after; the live supervisor was running throughout and was never called but for its status |
| 6. its own ports | the supervisor's port, 18441, was free before it started. The Dolt port, 43197, was not: `gc init` starts the city's own Dolt (`bd` owns it), so the listener was the scratch city's own, and `ss -ltnp` named no other |
| 7. its socket, no agent can start | the socket is `s43`; both agents are suspended; the `tmux` first on its `PATH` refuses `new-session` and every other call that makes a session or pane (`rc=1`); `tmux -L s43 list-sessions` found no server at any point |
| 8. quiet | the supervisor ran under `nice -n 19`; 24.8 GiB available before it started |
| 9. no copied bead, no session can be made | `bd list --all --json` was `[]` before the bead was made; the tmux refusal above; `bd metrics status` read OFF in the scratch home |

`gc supervisor start` refuses a changed `HOME` ("platform supervisor requires
the real HOME"), so the supervisor ran as `gc supervisor run` in the
background, its `GC_HOME` naming the scratch city alone in its registry.

## The readings

**The bead.** `session create --city <scratch city>` exited 0 and printed
`session <id>`; the file in the pack's state directory holds the ID.
`bd show <id> --json` read:

| Field | Value |
| --- | --- |
| `status` | `open` |
| `issue_type` | `session` (`-t session` was accepted as a custom type) |
| `priority` | `1` |
| `labels` | `["gc:session"]` |
| `metadata.alias`, `metadata.session_name` | `benchmark` |
| `metadata.state`, `metadata.unknown_state_value` | `benchmark-fixture` |
| `metadata.unknown_state_first_seen`, `metadata.unknown_state_escalated_at` | the same instant, `2026-11-21T11:58:40Z`, kept as written (RFC 3339, `Z`) |
| `created_at`, `updated_at` | `2026-11-21T11:58:41Z`, both |

A second `session create` made nothing and printed `session <id>`. `session
env` printed `GC_SESSION_ID=<id>`, `GC_ALIAS=benchmark` and
`GC_SESSION_NAME=benchmark`.

**Twenty ticks.** A tick is a batch in the reconciler's trace (`head.json`
counts them, one each 3 s patrol): batches 92 to 112, 11:59:13 to 12:00:01Z. The
bead read again was identical in every field, `updated_at` still
`2026-11-21T11:58:41Z`.

**The restart.** The supervisor stopped at 12:00:09Z. There was no tmux server
to kill: with no agent able to start and the refusal in the `tmux` on its
`PATH`, no server ever ran on `s43`, and `tmux -L s43 kill-server` answered "error
connecting", as it did before. The supervisor started again and ran 10 more
ticks, to 12:01:21Z. The bead read again was identical, `updated_at` included,
and open.

**No session started.** `tmux -L s43 list-sessions` found no server before,
between and after; neither supervisor log holds a session start; the city's
events name the bead once, `bead.created`, by the cache's reconcile at its
creation. The reconciler's trace holds no line naming it.

**The hooks, each child run directly under `session env`,** with standard input
closed (a hook reads the provider's standard input, and `gc nudge drain
--inject` waited on an open one until it was killed). The machine's load average
was 11 to 12, so the times are those of a busy machine:

| Command | Exit | Wall | Standard output | "no mail identity resolved" |
| --- | --- | --- | --- | --- |
| `gc mail check --inject` | 0 | 14.0 s | none | no |
| `gc nudge drain --inject` | 0 | 9.5 s | 84 bytes | no |
| `gc mail check --inject`, no identity (control) | 0 | 0.2 s | none | no |

Step 0 read the same: with no identity the pair returns at once and makes no bd
call; under the bead both read their real mailbox and step queries.

**The counts.** `weforge-benchmark counts --city <scratch city> --bead <id>
--hook --ticks 3`, on this build, with the supervisor running:

    bd-show unknown
    mail-check unknown
    nudge-drain unknown
    events unknown
    hook-mail-check-bd 11
    hook-nudge-drain-bd 12
    supervisor-bd 42
    supervisor-bd-per-tick 14.0

The four load counts are `unknown`, as they must be: this `gc` is Gas City
1.5.1+7497 without the pack's load patch, so it prints no load line, and the
program says `unknown` where it would otherwise say a number it did not read.
The hook counts and the supervisor's are bd processes counted by the ledger's
ancestry, each a lower bound (a bd that lived under 100 ms is missed). They are
this run's readings on an unpatched `gc`, not kept counts; the counts the bump
compares with are the ones kept from the build the series produces. The bead,
read after the hooks and the counts, was identical to the first reading.

## What this rests on, and what a bump does

The identity rests on the reconciler skipping a bead whose `state` it does not
know once its three unknown-state stamps are set, and on the mailbox resolvers
never reading `state`. Both are upstream's behaviour, not a patch of the pack's.
A Gas City bump can change either, and a bead that is then closed, started or
rewritten fails the benchmark's readings silently. So a bump repeats this proof
in a scratch city on the new build, beside the counts, as
[`docs/delivery.md`](../../../delivery.md) says, and a reading checks before it
runs that the bead is open and still in `benchmark-fixture`, and refuses
otherwise.

## What it did not cover

- **A host reboot,** which step 0 did not cover either: the reap before a host's
  boot takes only beads that are active, asleep or awake (step 0's record,
  section 5).
- **A standalone `gc start`,** which reconciles without the supervisor and
  would close the bead; a reading that finds it closed refuses.
- **A live city's configuration.** The refusal for an alias the city configures
  reads `gc config show`, the configuration with the packs' and rigs' agents
  merged in. Run in the weforge city it printed 115 agents and 2 named
  sessions, none called `benchmark`. The program's parse read a recording of
  that output (1,366 lines) and found no alias, with a stand-in `bd` and a
  temporary directory in the city's place; `session create` was not run in the
  weforge city itself, which would make the bead there, and the Mayor makes it
  once the part is delivered.
- **A hook pair under part 2's holds.** Part 2 had not landed in the build this
  ran on, so the hook counts above are the unpatched pair's.
