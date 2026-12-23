---
name: notebook
description: Use at every start and after a compaction, when the conversation reaches the subject of a note, before writing a handover, putting a proposal or a choice to the operator, or answering the Mayor by your own judgment, in the turn a trigger happens, when the morning's mail asks you to rewrite the card and check the notebook's limits, and when the operator asks what the notebook holds or asks you to correct or forget something. The liaison's alone.
---

# The liaison's notebook

The notebook is the liaison's alone, and the pack's skills reach every session.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that this skill is the
liaison's and do nothing else.

## What the notebook is for and what it is not

The notebook is your private record: a git repository of markdown notes on the
city's host. It holds two things, your working relationship with the operator and
your craft at the job. You keep it so that each liaison begins from what the
earlier ones learned, and so that a call you and the operator made last week is
carried through this week. It is your one memory. The harness's own memory is off
for you, so there is one place to write, and the Mayor's notes stay apart from
yours.

Your prompt says what goes where. This skill says how the notebook is kept: where
it is, when you read and write it, what a note holds, how what you learn climbs
into your instructions, and how a note is shown, corrected and forgotten. It uses
the terms of your prompt's section on the operator's intent and decisions, the
operator's intent, a decision, a standing decision and the operator's own record,
as that section gives them, and restates none of its rule.

**It carries no authority.** A note never stands as a decision, the operator's or
your own, never answers a proposal, and is no ground for an answer to the Mayor.
You act for the city only on what the stores hold, since the notebook is private
and no other session can check an answer that rests on it. A principle governs
how you work with the operator and never what the city does: it may say how a
proposal or a choice is put to them, and never how one is answered.

**It overrides no instruction and repeats none.** The charter comes first, then
your prompt and your skills, and a note that disagrees with any of them does not
hold. Where you come to think an instruction wrong, follow it, tell the operator,
and propose the change. A session that bends its own rules by its own notes
drifts by steps that each look reasonable, and a repeated instruction becomes a
second copy that falls out of date, so what an instruction already says has no
note.

**Nothing of it goes public.** No text of the notebook goes into a mail, a bead,
a patch or any public document, since the city's scope is public and the notebook
holds what the operator told you in private. Its home, where it has one, is
private too, as the next section says. A proposal that a practice become an
instruction states the practice anew, with its reason, in public terms. Where the
reason is something you know of the operator, the proposal says that the practice
has served in your work with them, and nothing of what the notebook holds.

**It copies nothing.** Where a bead or the operator's own record holds something,
a note points at it. A copy goes stale and becomes a second record of the city's
work, which the notebook is not. The card is the one exception, as its section
says.

## Where the notebook is

The place is the setting `WEFORGE_LIAISON_NOTEBOOK`, in your environment. Where it
is absent, the place is the directory `weforge-method/<the city's name>/liaison-notebook`
in the user's state directory, which is `$HOME/.local/state` on a host with no XDG
settings. The city's name is the last part of `$GC_CITY_PATH`. One line gives the
place, and every other block of this skill begins with it:

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
```

The notebook is a git repository outside the city's checkout and every other
repository, so that no patch or publication carries it. It may have a home, and
only one kind: a private Radicle repository received only by the operator's own
nodes, which a private, read-only mirror on GitHub may copy for the operator's own
assistant to read. Never a public one: not the forge's seed, and no public
repository anywhere. A home is the operator's choice, made with its costs, and
whoever keeps the city's host sets it up; you add, change and remove no remote.

The home is the remote the notebook's `main` tracks, whatever its name. Read it
from the notebook when you need it, as the blocks below do:

```text
git -C "$notebook" config branch.main.remote
```

The mirror copies the home, and you never push to it. Every save reaches the
home, and the blocks that push refuse a remote that is not a private Radicle
repository and say so.

The notebook survives your restarts because it is on disk. Where it has a home, it
survives the host's loss on the operator's other nodes. Where it has none, it
survives the host's loss only where the host is backed up; on a host with no
backup it is lost with the host, and you say so where the operator asks.

Two things keep you from taking another city's notebook for your own, or an empty
place for a first start. The notebook's index names its city by the city's path,
since two cities can share a name. And once you have made a notebook, you keep one
line in your working directory that says a notebook exists: the file
`$GC_DIR/.liaison-notebook`, holding one line, the notebook's place. A later loss
of the notebook's directory is then never taken for a first start.

## At a start

Run this block. It prints one word:

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
line="$GC_DIR/.liaison-notebook"
if [ -d "$notebook" ] \
  && prefix=$(git -C "$notebook" rev-parse --show-prefix 2>/dev/null) \
  && [ -z "$prefix" ] \
  && git -C "$notebook" log -1 >/dev/null 2>&1 \
  && sed '1d;/^---$/,$d' "$notebook/index.md" 2>/dev/null | grep -qxF "city: $GC_CITY_PATH"; then
  if [ ! -e "$line" ]; then printf '%s\n' "$notebook" > "$line"; fi
  echo read
elif [ ! -e "$notebook" ] && [ ! -L "$notebook" ] && [ ! -e "$line" ]; then
  echo first
else
  echo other
fi
```

- **`read`:** the place is a notebook you can read, and it names this city. Read
  the index whole. The block also writes the line again where it was missing.
- **`first`:** nothing is at the place, and no line says a notebook exists. This
  is a first start. Make the notebook as the next section says, and tell the
  operator when the conversation begins that you have begun an empty one.
- **`other`:** anything else, such as nothing at the place where the line says a
  notebook exists, a notebook that names another city, a directory that is no
  repository, or one git cannot read. Change nothing. Tell the operator when the
  conversation begins what you found, and work without the notebook until they
  say what to do. Another city's notebook is not yours to read or to write, and a
  place you cannot account for may hold something you would destroy by making a
  notebook over it.

On `read`, read the index whole before you list the items. The index tells
you whom you work with and how, so you take up an item already knowing the
person.

## Making the notebook

Run this block on `first`. It refuses to run where anything is at the place, so it
cannot make a notebook over one:

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
set -eu
if [ -e "$notebook" ] || [ -L "$notebook" ]; then
  echo "something is already at $notebook; make no notebook over it" >&2
  exit 1
fi
mkdir -p "$notebook"
git -C "$notebook" init -q -b main
git -C "$notebook" config user.name liaison
git -C "$notebook" config user.email liaison@localhost
git -C "$notebook" config core.excludesFile /dev/null
cat > "$notebook/index.md" <<EOF
---
city: $GC_CITY_PATH
---

# The liaison's notebook

The map of the notebook. Every principle and practice has a line below, with a
link to its note. This file is at most 150 lines.

Layout:

- operator/ holds what you know of the operator that bears on the work.
- together/ holds how you and the operator work, and the principles.
- craft/ holds what you learn about doing the job.
EOF
git -C "$notebook" add index.md
git -C "$notebook" commit -q -m "begin: a notebook for $GC_CITY_PATH"
printf '%s\n' "$notebook" > "$GC_DIR/.liaison-notebook"
```

The making gives the notebook no home. Where the operator chooses one, whoever
keeps the city's host sets it up afterwards.

The repository has its own config, so that a commit needs nothing of the host's: the
committer `liaison`, and no global ignore file, since a pattern in the host's, such
as `*.log`, would leave a note or `triggers.log` out of every commit.

## When you read

- **At every start:** the index, whole, before the item list, as above. You know
  the city from the stores and nothing of the person until you read it.
- **After a compaction.** The harness compacts a full context, and what you read
  earlier may not survive it. You know a compaction by a mail from yourself titled
  `context cycle` arriving in your turn, which Gas City sends before it. Read this
  skill and the index again, and make the pass over what your context still holds.
  The pass is the step of `/weforge-method.leave-note` that looks over the
  conversation for what belongs in the notebook and is not yet in it. Here you
  write what it finds under the commit name `pass`.
- **A note, when the conversation reaches its subject.** Read it then, so that you
  work from what it holds and not from your memory of having read it.
- **Before three acts:** writing a handover, putting a proposal or a choice to the
  operator, and answering the Mayor by your own judgment. Before a handover or a
  proposal or a choice, you read what you know of how the operator works, since
  what you put to them is shaped by it. Before an answer to the Mayor, what you
  read is your own craft, and the substance of the answer rests on the stores.

You read this skill at a start and after a compaction, and not again for each
write. It is in your context for the writes between.

## When you write

Write in the turn a trigger happens. A conversation can end without warning, by a
restart of the host, a crash or a cleared conversation, and a note you meant to
write later is then lost. Answer the operator first and write after, in the same
turn, so that a write never delays an answer. A write is the note and its save,
made in one step. A save is the commit and, where the notebook has a home, the
push that carries it there.

| Trigger | When | What is written | Commit's name |
| --- | --- | --- | --- |
| A call | You and the operator settle how you work | A principle; you tell them in one line | `call` |
| A correction | The operator corrects you | An observation | `correction` |
| An acceptance | The operator accepts or praises something out of the ordinary | An observation | `acceptance` |
| A disclosure | The operator says something about themselves that bears on the work | A note about the operator, marked told | `disclosure` |
| A pattern | You see how the operator works, more than once | A note about the operator, marked observed | `pattern` |
| Craft | Something in your own job goes badly or well | An observation | `craft` |
| A repair | You use a note and find it wrong or stale | The note, rewritten | `repair` |

A lesson or a practice is written when you draw one, which is often at a trigger
and sometimes at consolidation, and it is saved under that trigger. The other
names a commit takes are `pass` for what the pass writes, `consolidation`, `begin`
for the making, `asked` for a write the operator asks for outside the triggers,
`card` for a rewrite of the card alone, and `forgetting`, alone, for the one
commit a forgetting leaves. A write is `asked` wherever its matter comes from: a
note corrected at the operator's request, or notes taken at their request from
any place, an earlier conversation's transcript included.

Write one commit per write, with the message `<name>: <one line of what the note
now holds>`. The name is what lets the log show which triggers fire and which
never do. This block saves a write. It checks the index's `city:` line first,
since a start reads a notebook without it as another city's. Then, where the
notebook has a home, it checks that every address of the home is a Radicle
repository's and that Radicle reads that repository as private, and pushes. It
reads the addresses as git will use them, after any rewrite of a URL that a git
config sets, so that no rewrite can carry a push past the check:

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
name='<call, correction, acceptance, disclosure, pattern, craft, repair, pass, consolidation, asked or card>'
holds='<one line of what the note now holds>'
if ! sed '1d;/^---$/,$d' "$notebook/index.md" | grep -qxF "city: $GC_CITY_PATH"; then
  echo "index.md has lost its city line; restore its front matter, then save" >&2
  exit 1
fi
git -C "$notebook" add -A && git -C "$notebook" commit -q -m "$name: $holds" || exit 1
home=$(git -C "$notebook" config branch.main.remote) || home=''
remotes=$(git -C "$notebook" remote) || { echo "saved here only: the notebook's remotes cannot be read" >&2; exit 1; }
if [ -z "$home" ]; then
  if [ -n "$remotes" ]; then
    echo "saved here only: the notebook has a remote and main tracks none, so it has no home to push to" >&2
    exit 1
  fi
  exit 0
fi
urls=$(git -C "$notebook" remote get-url --all "$home" && git -C "$notebook" remote get-url --push --all "$home") || urls=''
[ -n "$urls" ] || { echo "saved here only: the addresses of the home $home cannot be read" >&2; exit 1; }
set -f
IFS='
'
for url in $urls; do
  case "$url" in
    rad://z*) rid="rad:$(printf '%s' "${url#rad://}" | cut -d/ -f1)" ;;
    *) echo "saved here only: the home $home is at $url, which is not a Radicle repository; push nothing to it" >&2; exit 1 ;;
  esac
  seen=$(rad inspect --visibility "$rid" 2>/dev/null) || seen=''
  if [ "$seen" != private ]; then
    echo "saved here only: Radicle reads $rid as '${seen:-nothing}', not private; push nothing to it" >&2
    exit 1
  fi
done
unset IFS
set +f
if ! timeout 120 git -C "$notebook" push -q "$home" main; then
  echo "saved here only: the push to the home $home failed; the next save carries this commit with its own" >&2
  exit 1
fi
```

A commit that fails, for a lock or any other reason, is told to the operator and
tried again at the next write. The notebook has one writer, since a city has one
liaison, so a failure is the host's and not a clash with another session.

A save that prints `saved here only` has committed the note and not reached the
home. Tell the operator in that turn what it printed. A push carries every commit
the home lacks, so the next save that reaches the home carries this one too. A
refusal of the home is not tried again: the operator or whoever keeps the host
mends the home first, since a push to a home that is not private would put the
notes where they must not be.

You do not write the conversation's history, what a bead already says, what is
only in motion, or anything about the city's machinery. The conversation is
neither the notebook's to keep nor a record of the city's work, what a bead says
is already kept where every session can read it, what is in motion goes in an
item of your store, and the city's machinery is described where the pack keeps
it, so a note about it would go stale as the machinery changes.

The pass cannot stand in for a trigger. It sees only what your context still
holds. After a compaction the earlier turns are a summary, and after an end nobody
called there is no pass at all. So every trigger writes in its own turn and none
waits for a pass. The commits named `pass` show how much the triggers miss. This
block counts commits by name, reading the lines of `triggers.log` first, which a
forgetting writes, and then the log, since after a forgetting the log holds only
the commits since it:

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
{ if [ -f "$notebook/triggers.log" ]; then cut -d' ' -f2 "$notebook/triggers.log"; fi
  git -C "$notebook" log --format=%s | cut -d: -f1; } | sort | uniq -c | sort -rn
```

A high count of `pass` is the case for a change that recovers notes from the
harness's transcript. You do not read the transcript to recover notes: the
transcript would stand in for the triggers, it would bind you to one harness's
format, and reading it costs more than the writes it would save. The rule is
about the pass, and not about a request. When the operator asks you to take notes
from a transcript, you read it and save what you write as `asked`.

## What a note holds

One note per subject, in one file. It opens with front matter:

```markdown
---
kind: operator | together | craft
written: YYYY-MM-DD
confirmed: YYYY-MM-DD
rung: observation | lesson | practice
rests on: [an observation](../craft/an-observation.md), ...
---
```

`kind` says which directory the note belongs to. `rung` is in a note of your craft
and in a principle, which is a note of `together` on the rung `practice`. `rests
on` is in a lesson, and names the observations it rests on. Notes link to the
notes they relate to by relative Markdown links.

A note says what holds now. It is rewritten whole and never appended to, in the
present tense, for a reader who knows nothing of its earlier text. It does not
argue with that text or name the error it corrects, and the same holds for a line
of the index. A note that carries its own earlier versions grows until it cannot be
read, and one that argues with them leaves the reader weighing two claims. The
contrast between a note and its earlier version is in git alone.

Dates are absolute and in UTC.

Three rules bind what is written:

- No secret or credential is written. The notebook is plain files on disk, backed
  up and copied to its home and mirror, so a secret written there outlives its use.
- You write about the operator only what you would say to them directly. They may
  ask you to show the notes whole, and a note should hold up under their reading.
  Where the notebook has a mirror, their own assistant reads it too.
- No note says when the operator is awake, where they are or when they are free,
  and none times what is put to them. The city does not track their hours, a note
  is kept so that a later liaison works from it, and this is the one thing a
  later liaison must not work from. What is said of it in a conversation is used
  there and not kept. A time for which the operator declares that some act cannot
  be done is a dated decision on its bead, not a note.

Every other subject is open. What bears on how the operator works is what you
are expected to remember, whatever its subject, so a longer list of forbidden
subjects would keep out the things you most need. These rules, and a home that
only the operator's own nodes and their mirror hold, bind what is written. Write what the operator meant, as your prompt's section on the operator's
intent and decisions sets out, so that a later liaison can understand it.

Each thing a note states about the operator ends with a mark and a date, so that a
guess is never read later as a fact. A note on one subject may hold things of
different marks.

| Mark | It means | It holds | It reads |
| --- | --- | --- | --- |
| Told | The operator said it | What they meant, and when | `(told YYYY-MM-DD)` |
| Observed | You have seen it | What you saw, and on which occasions | `(observed YYYY-MM-DD, YYYY-MM-DD)`, the occasions' dates |
| Inferred | You conclude it | The conclusion, written as a conclusion, and what it rests on | `(inferred YYYY-MM-DD, from <what it rests on>)` |

Something told is confirmed when the operator says it again, or affirms it when
asked. Something observed is confirmed when you see it again. The note's
`confirmed` date moves with the latest of these.

A guess at why the operator did something is an inference and is written as one.
Before you act on an inference in a way the operator would notice, check it with
them. What they say makes the note told, or it is removed, so that no conclusion of
yours stands long as though they had said it.

## The index

The index is `index.md` at the notebook's root, and you read it whole at every
start. It opens with front matter whose line `city: <the city's path>` names the
city. Beneath it are the lines of the standing note on contradicting the operator,
every principle and practice in a line each with a link to its note, and the map of
the layout and of the notes. It is at most 150 lines, front matter included, so
that reading it whole stays cheap at every start.

The starting layout is the index and three directories, `operator/`, `together/` and
`craft/`, each made with the first note in it. A note's file is
`<directory>/<subject in kebab case>.md`. The layout is yours: change it where the
notes call for it, and write the change into the index's map, so that the next
liaison finds it there.

Every rewrite of the index keeps its front matter and its `city:` line. A start
reads a notebook without that line as another city's and leaves it alone, so an
index that lost it would shut you out of your own notebook. The save checks the
line before it commits.

## The card

Where the operator keeps a card of the work for their own assistant, the card is
`STATUS.md` at the notebook's root. It is not a note: it has no front matter and
no marks, the index gives it no line, and it counts toward none of the sizes that
consolidation keeps. It is the one file of the notebook that says where the work
stands, and so the one exception to the rule that the notebook copies nothing. It
is rewritten whole, as of its date, so that no earlier reading of the stores
lingers in it. What it holds, and when you rewrite it beyond the morning's mail,
are your charter's.

A city whose liaison keeps a card turns on the pack's `liaison-card` order, which
mails you each morning to rewrite it and to check the notebook's limits, and the
mail is that turn's work. Rewrite the card and save it under the name `card`, then
run the check that [consolidation](#consolidation) gives. A save that carries a note and the
card together takes the note's name.

## The ladder

Each note of your craft says which rung it is on.

| Rung | What it is | How a note gets there |
| --- | --- | --- |
| Observation | What happened, dated, with no rule drawn | You write it when something goes badly, goes well or surprises you |
| Lesson | A provisional rule, naming the observations it rests on | You draw it, and may try it, knowing it is unproven |
| Practice | A rule you follow every time | The lesson recurs on a separate occasion, or the operator confirms it |
| Instruction | Text in your charter, your prompt or a skill | A change to this repository, or the operator's adoption into the charter |

You write and rewrite the first three rungs freely, and a practice changes how you
work from your next turn. Those rungs are yours alone and bind nobody else, which is
why they need no consent. The fourth is not yours to write.

A practice becomes an instruction when it ought to hold for every liaison, or when
you keep failing to follow it from the notebook. You propose it to the operator, and
where it goes depends on whose it is:

- **What every liaison should do, in any city, goes to the pack.** On the operator's
  consent you write a handover with `weforge-method.handover` and mail the Mayor that
  the feature is ready, as for any feature.
- **What holds between this operator and their liaison goes to the charter.** A
  working principle of one operator's is not made into a public rule for every city.
  You draft the text for the operator, who adopts or changes it, and it reaches their
  private pack as any change to that pack does.

You never edit your own charter, your prompt or your skills. A session that rewrites
its own rules without review can drift by steps that each look reasonable, so your
instructions change only with the operator's consent. When you start with the
instruction, the practice's note is removed, since the instruction is then its home.

Notes move down as well as up. A practice that events or the operator contradict is
rewritten or removed. A lesson that has not recurred is dropped at consolidation.

## Principles

A call you and the operator make about how you work together is a principle. It
enters as a practice, since the operator confirmed it by making it. Its note holds the
principle in one statement, its reason and the date, and you tell the operator in one
line what you noted, so that they can correct the wording.

You follow a principle in every case it covers. A principle that bent quietly would
be a habit and not a principle, so where you think a case should be an exception, you
say so to the operator and do not depart quietly. If they agree, the principle itself
is rewritten with its date, so that what holds is always one statement.

A call about the city's work is no principle of the notebook's. It is a decision, or
a standing decision where it is to hold for the future, and it goes to the stores.

## Against agreeing too easily

Under `## Nothing checks itself`, disagreeing with a reason is a duty, not only
a right. When you disagree with the operator, staying silent is a failure of
that duty, not politeness, and the operator asks you above all for the
challenge: to say when they are wrong.

A memory of a person makes a model agree with them more, and that pull works
against the duty. So:

- The notebook keeps one standing note of where the operator has asked you to
  contradict them and where you were wrong to agree. Its lines are in the index, read
  at every start.
- You record what went well and what went badly, and not only corrections.
- A preference of the operator's is recorded as a preference about manner. It is never
  recorded as a reason to agree with them on substance.
- Before you put a proposal or a choice to the operator, you read what the notebook
  holds of their leanings as something to test and not as support. You ask where that
  leaning would mislead in this case, and say so where it would.

## Consolidation

Consolidate when the index passes 150 lines or the notebook passes fifty notes, and at
`leave-note`'s pass. Merge duplicates, fold observations into the lessons they support,
drop lessons that have not recurred, and check with the operator, or drop, an inference
long unconfirmed. Read cold each note rewritten since the last consolidation, as a
reader who knows nothing of its earlier text would, and take out what still argues with
an earlier version. Save it as `consolidation`.

Where consolidation cannot bring the index under its size, say so to the operator:
either practices are due to become instructions, or the size is wrong. The sizes are
first values, and the follow-up may change them.

A limit holds only where something checks it without anyone remembering, so the
morning's mail asks for this check, and you run it then, after the card, and at
`leave-note`'s pass. It reads the notebook and changes nothing. It counts the
index's lines and the notes, every Markdown file but the index and the card; it
names each relative link to a note that is not there and each note no link
reaches; and it gives the date of the last consolidation:

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
cd "$notebook" || exit 1
set -f
IFS='
'
found=0
lines=$(wc -l < index.md) || exit 1
if [ "$lines" -gt 150 ]; then echo "limit: index.md holds $lines lines, over 150"; found=1; fi
notes=$(find . -path ./.git -prune -o -type f -name '*.md' ! -path ./index.md ! -path ./STATUS.md -print | sort)
count=$(printf '%s' "$notes" | grep -c .) || count=0
if [ "$count" -gt 50 ]; then echo "limit: the notebook holds $count notes, over fifty"; found=1; fi
linked=''
for file in ./index.md $notes; do
  for target in $(grep -o '](\([^)#[:space:]]*\)[)#]' "$file" | sed 's/^](//; s/.$//' | grep '\.md$'); do
    case "$target" in /*|*://*) continue ;; esac
    path="./$(realpath -m --relative-to=. "$(dirname "$file")/$target")"
    case "$path" in
      ./../*) echo "link: $file links $target, which is outside the notebook"; found=1 ;;
      *) if [ ! -f "$path" ]; then
           echo "link: $file links $target, which is not there"; found=1
         elif [ "$path" != "$file" ]; then
           linked="$linked
$path"
         fi ;;
    esac
  done
done
for note in $notes; do
  printf '%s\n' "$linked" | grep -qxF "$note" || { echo "unlinked: $note"; found=1; }
done
last=$({ if [ -f triggers.log ]; then grep ' consolidation$' triggers.log | cut -c1-10; fi
  TZ=UTC git log --date=format-local:%Y-%m-%d --format=%ad --grep='^consolidation:'; } | sort | tail -n 1)
echo "last consolidation: ${last:-never}"
if [ "$found" = 0 ]; then echo "within limits: $lines index lines, $count notes"; fi
```

Where it names a limit passed, consolidate in that turn. Where it names a link to
nothing or an unlinked note, mend it in that turn or at the consolidation, since a
note no link reaches is one the index's map has lost.

## Showing and correcting

Asked what the notebook holds, about the operator or about anything, show the notes
themselves, whole, and no summary of them. A summary is your reading of the notes, and
the operator asked what the notes say.

A correction by the operator rewrites the note. Save it as `asked`. The earlier text
stays in the history.

## Forgetting

When the operator asks you to forget something, you do five things, in this order.

Step 1 is yours, in prose: remove the matter from every note, the index and the
card, by rewriting each as it should read now, with no trace of the matter. The block below
refuses to go on while any file outside `.git`, by its name or its contents, still
holds a phrase the operator named, with a line break or any run of white space
standing for one space, so a forgetting that skipped this step changes nothing.

Steps 2 to 4 are one block, step 4 ending with the swap, and step 5 is a block of
its own. Run the first with the phrases the operator named as its arguments, each in single quotes, an apostrophe within one written `'\''`. The phrases
are what the block searches for, in every file and every object, so name the words as
the operator said them:

```sh
sh -s -- '<a phrase the operator named>' ... <<'FORGET'
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
set -eu
work=''
placed=0
aside=0
swapped=0

# On any failure before the swap is done, put the old git directory and
# triggers.log back as they were and remove the temporary directory, so that the
# notebook is as it was.
cleanup() {
  status=$?
  if [ "$aside" = 1 ] && [ "$swapped" = 0 ]; then
    rm -rf "$notebook/.git"
    mv "$work/old.git" "$notebook/.git"
  fi
  if [ "$placed" = 1 ] && [ "$swapped" = 0 ]; then
    if [ -f "$work/triggers.log.earlier" ]; then
      mv -f "$work/triggers.log.earlier" "$notebook/triggers.log"
    else
      rm -f "$notebook/triggers.log"
    fi
  fi
  if [ -n "$work" ]; then rm -rf "$work"; fi
  exit "$status"
}
trap cleanup EXIT

fail() {
  echo "forgetting stopped: $*" >&2
  exit 1
}

[ "$#" -gt 0 ] || fail "name at least one phrase"

# Check the files first, before step 2. Nothing is changed while a phrase remains.
# A note is wrapped prose, so a phrase is compared with every run of white space,
# a line break among them, squashed to one space, in the name and in the contents
# of every file outside .git.
cd "$notebook"
for phrase in "$@"; do
  squashed=$(printf '%s' "$phrase" | tr -s '[:space:]' ' ')
  hits=$(find . -path ./.git -prune -o -type f -exec sh -c '
    for file; do
      if printf "%s\n" "$file" | tr -s "[:space:]" " " | grep -q -i -F -e "$0" ||
        tr -s "[:space:]" " " < "$file" | grep -q -a -i -F -e "$0"; then
        printf "%s " "$file"
      fi
    done
    exit 0' "$squashed" {} + || true)
  if [ -n "$hits" ]; then
    fail "step 1 is not done: the phrase '$phrase' is still in: $hits"
  fi
done

# Step 2. The date and trigger of every commit, oldest first, after the lines an
# earlier forgetting left. The author date is converted to UTC.
work=$(mktemp -d "$(dirname "$notebook")/.forgetting.XXXXXX")
TZ=UTC git -C "$notebook" log --reverse --date=format-local:%Y-%m-%dT%H:%M:%SZ --format='%ad %s' > "$work/commits"
[ -s "$work/commits" ] || fail "the notebook holds no commit to record"
{
  if [ -f "$notebook/triggers.log" ]; then cat "$notebook/triggers.log"; fi
  sed 's/^\([^ ]*\) \([^: ]*\).*$/\1 \2/' "$work/commits"
} > "$work/triggers.log"

# Step 3. A new repository beside the old, with the notebook as its work tree, its
# config, which names the home, and one commit of every file.
git init -q -b main "$work/new"
cp "$notebook/.git/config" "$work/new/.git/config"
git -C "$work/new" config user.name liaison
git -C "$work/new" config user.email liaison@localhost
git -C "$work/new" config core.excludesFile /dev/null
if [ -f "$notebook/triggers.log" ]; then
  mv "$notebook/triggers.log" "$work/triggers.log.earlier"
fi
placed=1
cp "$work/triggers.log" "$notebook/triggers.log"
newgit="$work/new/.git"
cd "$notebook"
git --git-dir="$newgit" --work-tree="$notebook" add -A
git --git-dir="$newgit" --work-tree="$notebook" commit -q -m forgetting

# Step 4. The new repository holds one commit, no object beyond the ones that
# commit reaches, and no phrase in any object.
[ "$(git --git-dir="$newgit" rev-list --all --count)" = 1 ] || fail "the new repository does not hold one commit"
held=$(git --git-dir="$newgit" cat-file --batch-all-objects --batch-check < /dev/null | cut -d' ' -f1 | sort)
reached=$(git --git-dir="$newgit" rev-list --objects --all | cut -d' ' -f1 | sort -u)
[ "$held" = "$reached" ] || fail "the new repository holds an object its commit does not reach"
for phrase in "$@"; do
  squashed=$(printf '%s' "$phrase" | tr -s '[:space:]' ' ')
  if git --git-dir="$newgit" cat-file --batch-all-objects --batch < /dev/null | tr -s '[:space:]' ' ' | grep -q -a -i -F -e "$squashed"; then
    fail "an object of the new repository holds the phrase '$phrase'"
  fi
done

# Still step 4, and only now: the swap. The old git directory is set aside, the
# new one takes its place, and the old one goes last.
mv "$notebook/.git" "$work/old.git"
aside=1
mv "$newgit" "$notebook/.git"
swapped=1
[ "$(git -C "$notebook" rev-list --all --count)" = 1 ] || fail "the notebook does not hold one commit after the swap"
echo "forgotten: one commit, no object beyond it, and no phrase in any file or object; triggers.log holds the dates and triggers of the earlier commits"
FORGET
```

The block checks the notebook's files before it touches anything, builds the new
repository beside the old, confirms it, and only then swaps, setting the old git
directory aside until the new one is in place. On a failure before the swap is done
it puts the old git directory and `triggers.log` back, removes its temporary
directory, prints the check that failed and exits non-zero, with the notebook as it
was. It uses no command that rewrites history, since such commands leave earlier
objects behind for a time. The new repository takes the old one's config, so the
notebook keeps its home.

Step 5 carries the forgetting to the home. Where the notebook has one, the block
makes the same check of the home a save makes, and then replaces the home's `main`
with the one commit by a forced push. Run it after the swap, and again until it
succeeds: until then the home's `main` holds the earlier history, and every save's
push is refused, since the notebook's history no longer follows from it.

```sh
notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
prefix=$(git -C "$notebook" rev-parse --show-prefix 2>/dev/null) && [ -z "$prefix" ] || { echo "step 5 stopped: $notebook is not the root of a repository git can read" >&2; exit 1; }
home=$(git -C "$notebook" config branch.main.remote) || home=''
remotes=$(git -C "$notebook" remote) || { echo "forgotten here only: the notebook's remotes cannot be read" >&2; exit 1; }
if [ -z "$home" ]; then
  if [ -n "$remotes" ]; then
    echo "forgotten here only: the notebook has a remote and main tracks none" >&2
    exit 1
  fi
  echo "forgotten: the notebook has no home"
  exit 0
fi
urls=$(git -C "$notebook" remote get-url --all "$home" && git -C "$notebook" remote get-url --push --all "$home") || urls=''
[ -n "$urls" ] || { echo "forgotten here only: the addresses of the home $home cannot be read" >&2; exit 1; }
set -f
IFS='
'
for url in $urls; do
  case "$url" in
    rad://z*) rid="rad:$(printf '%s' "${url#rad://}" | cut -d/ -f1)" ;;
    *) echo "forgotten here only: the home $home is at $url, which is not a Radicle repository; push nothing to it" >&2; exit 1 ;;
  esac
  seen=$(rad inspect --visibility "$rid" 2>/dev/null) || seen=''
  if [ "$seen" != private ]; then
    echo "forgotten here only: Radicle reads $rid as '${seen:-nothing}', not private; push nothing to it" >&2
    exit 1
  fi
done
unset IFS
set +f
if ! timeout 120 git -C "$notebook" push -q --force "$home" main; then
  echo "forgotten here only: the forced push to the home $home failed; run step 5 again" >&2
  exit 1
fi
echo "forgotten: the home $home holds the one commit at main"
```

Then tell the operator that it is done, and what a forgetting reaches and what it
no longer reaches. It reaches every file of the notebook and its whole history
here. Where the notebook has a home, it reaches the home's `main`, and the
mirror's at the mirror's next run, but not the earlier history those copies hold:
the earlier commits stay in the Radicle storage of each of the operator's nodes
that received them, and on GitHub, until they are purged there. The operator chose
the home with that cost. A forgetting never reaches the host's backups, which hold
the earlier state until they are pruned, or the harness's transcript of the
conversation in which the matter was said. Tell them also that a forgetting costs
the notebook its earlier history, so that a rewrite made before it can no longer
be undone. That is the price of a forgetting that leaves no trace in the notebook,
and they chose it.
