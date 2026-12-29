# Keep the record of strategy servings

Begin the record in the city's scope, list the strategy hooks its stores hold,
and record what the Mayor served. The command calls no tool and knows of none;
the Mayor serves each hook by the instructions in the operator's own pack.

```sh
gc weforge-method strategy start [--since <time>] [--again --reason <text>]
gc weforge-method strategy owed [--feature <slug>] [--json]
gc weforge-method strategy served [--through <time>] [<key>...] [--pass <key>...]
```

`--city <path>` names the city; otherwise `GC_CITY` must name it. Times are UTC
RFC 3339, to the second, for example `2026-11-19T08:00:00Z`. The program reads
planning stores alone. Nothing of a tool's content belongs in the record.

## Begin the record

`strategy start` makes one standing task, at priority 2, labelled `strategy`,
titled `weforge: the record of what the operator's strategy tool has been
served`. The record begins at invocation time, or the earlier `--since` time.
It takes the feature epics' present fields and leaves the pipeline unrecorded,
so that `position` is owed once. It does not replay earlier history by default.

An open record, or one in progress because a hand charged with a serving has
claimed it, refuses a second start and names when it began. A closed record
refuses a new start and names when it closed. `--again --reason <text>` begins
the existing record again, reopening it when closed, clearing its done entries
and pipeline and taking the epics' fields anew. A comment records
`begun again at <time>: <reason>`. The reason must be nonempty and contain no
store ID or URL, since the store can be published with its whole history.
More than one open standing bead is refused with the count; unreadable state
names its metadata key.

## The standing state and keys

Each metadata value is one string:

- `weforge.strategy.begun`: the time the record began.
- `weforge.strategy.before`: the time before which everything is done. It
  advances to the oldest still-owed timed record, or the given through time
  when none remains, and never moves backwards.
- `weforge.strategy.done`: a JSON array of `key`, `at` and `as`, with `as`
  `served` or `passed`. Entries before `before` are dropped; `position` is
  never kept here.
- `weforge.strategy.pipeline`: a JSON object mapping each line's slug to its
  stage when `position` was last served. It is absent until then.
- `weforge.strategy.changes`: a JSON object mapping each feature slug to its
  `status`, `priority`, sorted `blocks` feature slugs and `at`, the time those
  fields were recorded.

A write beyond 100 KB is refused, naming the count of entries in `done`.
Serving the oldest owed key lets the record drop older entries.

A key is `<target>:<hook>:<record>`. A target is a feature slug, or `city` for
`position`. Its record is a bead, comment or mail ID, or the first twelve hex
digits of the SHA-256 of changed epic fields or a pipeline. Use keys in the
serving record alone. Give the tool slugs and hook names.

## What is owed

`strategy owed` lists each unrecorded hook at or after `before`, oldest first:

- `feature-opened`: a feature epic's creation.
- `spec-approved`: its brainstorm phase's close.
- `plan-approved`: its plan phase's close.
- `decision`, a candidate: an epic comment, a proposal closed or a hand's
  mail to the Mayor.
- `course-changed`, a candidate: a proposal opened, an epic closed unfinished,
  a deferral, a priority change or a blocks dependency added or removed.
- `feature-closed`: the epic closed with every phase closed.
- `position`: a line's stage changed or a line was added or removed from the
  pipeline last served, or no pipeline has been recorded.

Serve a decision that binds later work or a course change the plans did not
foresee. Pass over the other candidates.

A feature epic has no parent, one label without a colon and a phase child,
whatever its status or priority. Parts and arcs are excluded. The listing
never includes task transitions, one part's merge, a rig's beads, workflow or
order beads, routine metadata such as a park, comments on
arcs or standing beads, or mail from an order, wake, build or controller. A
hand's mail is matched to its charged feature across scopes, else its longest
matching slug; mail from a hand charged on the strategy bead is excluded,
and stays excluded after the hand's close removes the charge's metadata,
since the charge's record, a comment that opens `Charge for <alias>`, stays
on the bead. No comment or mail body is printed.

The listing uses one snapshot of the city's and every rig's planning scope,
then reads mail, the feature epics' comments and the standing bead's. Comment and dependency times
come from their own records, since either may be newer than the epic's last
update. If the city scope or a required city record cannot be read, the command exits
1, prints only the error naming its scope, and lists and writes nothing. An
unreadable rig does not change a line's stage and does not fail this command.
The hooks and pipeline use the same snapshot in each invocation.

The first line names `begun` and `before`; the last is `through: <read time>`.
Each line begins `owed:` or `candidate:`, with its key, time and a few words
about the record. Untimed candidates are last, with time `-`. Without a
standing record it says the record is not begun, or names the closed record,
and lists and writes nothing. `--feature <slug>` lists that feature's whole
record, whatever `before` and `done` hold and whether a standing bead exists.
`--json` returns `begun`, `before`, `through` and `owed`; each entry has `key`,
`target`, `hook`, `record`, `at`, `what` and `candidate`.

## Record what was served

`strategy served` reads the stores again and records named keys as served.
`--pass` records named candidates as passed. `--through` also passes over the
other timed candidates strictly before that time. Without `--through` no
unnamed candidate is passed. An untimed candidate is passed only by naming
it. An owed hook that is not a candidate stays listed unless named.

A key no longer in the current listing or its feature's whole record is named
`stale:` and left; other keys continue. Keys before `before` are already done.
A position key is accepted only while its pipeline digest still matches; its
pipeline then becomes the recorded pipeline. Recorded course changes update
the epic fields, as does a feature with no entry yet. The state is written in
one update. Without a standing record, serving is refused.

## Exit status

`0`: done. `1`: the city's scope could not be read, with nothing written
following that failed read, or a requested store write failed. `2`: invalid
arguments or a refusal, including missing or unreadable state and duplicate
standing records.
