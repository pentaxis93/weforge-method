# A person's own pack: a charter read at start, and a strategy tool served at the strategy hooks

Date: 2026-11-14. Status: approved by the operator on 2026-11-14, after an
outside review and one round of changes; revised the same day from the
plan's spike, on what a load does when an import's directory is absent;
amended on 2026-11-16 for the word "feature", which weforge-commons ADR 0029
gives the unit of work, and with it three of this spec's public names; and
on 2026-12-22 in its completion, since Babbie's city is no longer cut over to
the installed factory in place.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `personal-pack`. Work beneath the capability of the same name, beside
the route to the factory release, which the operator moved into the release
on 2026-11-14.

**Amended 2026-12-25.** Babbie is WeForge's hosting, and no second city is
stood up (weforge-commons ADR 0057). On which city the charter is proved
through the pack's own line is open and is decided under `merged-is-running`. "The cutover" names the moment the operator's city would
run from the installed factory.

## Intent

A person who runs a factory brings two things of their own to it. One is who
they want their Mayor to be. The other is where they keep what they make of
the work: their intent before it becomes a feature, the decisions they have
taken, how the features relate, what they have learned. Neither belongs in the
factory, and both have to meet it.

WeForge's own city shows both, and shows what it costs when the factory has
no place for them. Read on Babbie on 2026-11-14:

- **The Mayor's charter works, and stands on a line the city wrote for
  itself.** The operator's words to the Mayor are kept in a private pack the
  city imports, and the first line of the city's own copy of the Mayor's
  prompt renders them. The feature `factory-definition` moves that prompt into
  the WeForge pack and removes the city's copy, and its plan carries neither
  the line nor the city's import of the private pack. As planned, the charter
  is lost at the cutover.
- **The operator's own record is kept level with the city by hand.** A feature
  begins there and reaches the city as a brief the Mayor writes; what the
  city then decides and delivers is written back by whoever remembers to. On
  the night this feature was opened, the Mayor wrote the operator's words onto
  the store by hand and then wrote the feature's brief into the operator's own
  record by hand. The more the city delivers, the more of this there is.
- **The procedure for it is written in the city's public files,** which
  describe one person's tool and its form. A city made from the template has
  no such procedure, and should not have that one.

The operator, on 2026-11-14: "this wasn't planned for the mvp of factory, but
it turns out this is so important to me that I'd like to include it - as a
first-class feature". On its generality: "we could explicitly allow that the
strategy plugin can be of different shapes and may follow its own rules and
instructions. We should design it to be self-documenting." And on its size:
"the change at those specific points could be very surgical and small. It
could simply say, use the given strategy tool according to its instructions
for this use case."

This feature gives the factory a place for a person's own pack. The factory
names where such a pack is used and what happened in the city each time, and
the pack says in its own words what is done with it. The factory interprets
nothing of the pack.

## Terms

**A person's own pack** is any Gas City pack that a city's owner imports
beside the factory's packs. The factory offers it two things, and a pack may
take either or both.

**The charter** is the owner's words to the Mayor, read first at every start.

**The strategy tool** is where the owner keeps what they make of the work. It
may be of any form and follows its own rules. The pack describes it in an
**entry**: what the tool is, how it is reached and where its instructions
are.

**A strategy hook** is one of the named times at which the factory turns to
the strategy tool. The operator named them. The name is always written in
full: Gas City has a `gc hook` command, and both harnesses have hooks of
their own.

**Served** means that the tool's own instructions for a strategy hook have
been carried out and the result read back. **Owed** means that the city's
record holds a strategy hook that has not yet been served.

## Principles this feature applies

**A distribution supplies the minimum glue** (the city upgrade's
conventions). A pack reaches a prompt by a pack import and a named template,
both Gas City's own, and the charter already arrives that way.

**The factory names the moment and the pack owns the manner.** The factory
says when it turns to a pack and what happened in the city. Everything about
how the pack is used is the pack's, in its own words, and the factory reads
none of it.

**A program reports the facts and the Mayor makes the decisions** (city
capacity's principle). A command says which strategy hooks are owed. Whether
a decision is consequential, and how a hook is served, is the Mayor's.

**Record first** (weforge-commons ADR 0018, and this repository's ADR 0025).
The stores are the record of what happened. A strategy tool is served from
that record and is never the record itself.

## Goals

- A city's owner enables their own pack with one line of their own, and an
  upgrade of the factory never rewrites it.
- The Mayor of a city whose pack defines a charter opens every start with
  it, and the charter survives the Mayor's prompt moving into the WeForge
  pack.
- What the city decides and delivers reaches the owner's strategy tool
  without the owner asking, by the tool's own instructions.
- A feature that begins in the strategy tool is opened from it, and the tool
  is told the feature was taken.
- Nothing the city recorded is lost to a tool that could not be reached: it
  stays owed and is served later.
- A city with no pack of its owner's is whole, and its Mayor's prompt holds
  no trace of the feature.
- A person who installs the factory can read how to make a pack of their own
  and has an example to copy.

## Non-goals

- **A strategy tool of the factory's own.** The factory ships an example and
  no tool.
- **A charter or an entry for hands and workers.** The two templates are
  rendered in the Mayor's prompt alone. A hand the Mayor charges with a
  serving reads the entry from the Mayor's rendered prompt.
- **Serving without the Mayor.** No order, event or program of a pack serves
  a strategy hook. A pack ships no program for this feature.
- **A strategy tool that drives the city.** Priorities, the route and the
  queue reach the city as the operator's word to the Mayor, as now. The one
  thing read from the tool is the source of a feature as it is opened.
- **A check that a pack's instructions are complete or good.** The factory
  does not read them.
- **Changes to the hand's prompt, the formulas or the skills.**
- **Moving the operator's private pack** out of weforge-internal into a
  repository of the operator's own. The operator expects one eventually; it
  is not this feature.

## Anti-goals

- A tool's name, form or address in the factory's text, the template or a
  city's public scope.
- A sentence of the charter or of a private pack's entry in any public
  repository, bead, mail or patch.
- The city waiting on a strategy tool: a feature not opened, a build not
  slung or a briefing not given because a tool could not be reached.
- A strategy hook lost because the Mayor forgot to note it.
- A person's pack that edits the factory's own prompts or skills, which an
  upgrade would write over or drift past.
- A Mayor that starts on a broken prompt because a pack's template failed.
- A claim that a pack may be of any form, made from one form.

## Constraints

- **Gas City at v1.5.1, read in its source.** The plan's spike runs the
  points marked *read*.
  - *A prompt's templates.* A prompt loads the `template-fragments/` of
    every pack the city imports, then the city's own, into one set of named
    templates. A name defined twice is taken from whichever file was read
    last. The names are flat: an import's binding does not qualify them.
  - *`templateFirst`* renders the first of the names it is given that is
    defined, and returns the empty string when none is. Its result can be
    held in a variable and tested, so a passage can be rendered only when a
    name is defined (*read*).
  - *A template that does not parse* is passed over with a line on standard
    error, and its names stay undefined. *A template that parses and then
    fails when rendered* fails the render of the whole prompt, and Gas City
    then gives the session the unrendered text of the prompt's file
    (*read*).
  - *An import* is declared in a pack's `pack.toml`. A configuration
    fragment cannot carry one. An import from a plain path is read at every
    load and takes no lock entry. A relative path is read from the city's
    directory, and `~` is not expanded. When the path's directory is absent
    the whole city's configuration fails to load: a supervisor does not
    start the city, a reload keeps the configuration it had, and `gc prime`
    gives Gas City's default worker prompt (*run* by the plan's spike).
  - *A pack's skills* reach a session under the import's binding, as
    `<binding>.<skill>`.
- **The definition** (weforge-commons ADR 0025; the feature
  `factory-definition`). A city is made from the template and holds only its
  owner's choices. Its `pack.toml` is the template's, and the check
  `factory-remainder` compares the factory's own import lines and never
  reads a line an owner added. The Mayor's agent and prompt arrive from the
  WeForge pack. The pack's text reaches a city only by an install, and an
  open session keeps the prompt it started with.
- **The Mayor reads three layers** (ADR 0025). Duties shared by WeForge
  cities are the pack's fragment. The fragment says "the operator" for
  whoever holds the key and names no person, device or tool.
- **A seam** is a moment when nothing is in the Mayor's own hands for any
  feature (the fragment, The handoff).
- **The city's scope is public,** published to the forge and replicated
  beyond it, mail included.
- **Nothing public points at the operator's private tools.** The operator
  required it on 2026-10-29 (weforge-commons ADR 0007 records the
  requirement, and ADR 0013 gives the public name, "the operator's own
  record"). The operator settled its reading on 2026-11-14, in this
  brainstorm: the tool's name, its content, its identifiers and its address
  are private, and public text may say that the operator keeps a private
  record, of what general form, and how the city meets it. The specs
  approved since 2026-11-12 that speak of it so stand as they are. This spec
  names no tool.
- **The charter is private** and is the operator's alone to change (the
  feature `mayor-craft`, whose spec is in weforge-internal).
- **The operator's strategy tool is reached through a connector that only
  one provider's sessions have,** and a session whose connector failed at
  its start lacks it for its life.
- **City capacity's card** reads every line's stage from the stores, and
  prints it as data with `--json`.
- **Public text names a feature by its slug.** Bead IDs stay in the store.

## Approaches

Each was laid out in the brainstorm and chosen by the operator.

**Who serves, and when.** *The session at the moment:* each prompt and
formula carries a sentence and whoever is there uses the pack. A worker with
no access cannot, a burst of closes becomes many small edits by many
writers, and an owed record is needed anyway. *One server, at seams, from
the record:* chosen. Sessions do nothing new. The Mayor serves what the
stores recorded since the tool was last served. *Events, an order and a
program the pack ships:* every pack would need a program, and an order's
command cannot reach a tool that a harness's connector reaches.

**What a pack provides.** *Two named templates, and the strategy hooks as a
vocabulary:* chosen. It is one mechanism, Gas City's own, and the one the
charter already uses. *A template for each strategy hook:* a pack could
serve a subset visibly, at the price of a name and a place for each and
every instruction in the Mayor's context from its first token. *The city's
settings file names an entry:* a prompt cannot read that file, and the
charter would stay a second mechanism.

**How what is owed is known.** *A command reports it from the record, and
the Mayor serves:* chosen. *Instructions alone:* no code, and a dozen store
reads at every seam that differ a little each time, which city capacity
declined for its card. *The Mayor writes an owed record as each thing
happens:* a record the Mayor forgets is a strategy hook lost.

**What the release owes a stranger.** *Documentation and an example pack
that is also the checks' fixture:* chosen. *Documentation alone,* or *the
named points and nothing more:* the claim that a pack may be of any form
would rest on the operator's one.

**What the times are called.** "Use case", the brief's word, describes a
product's features. The operator chose a functional name, the strategy hook.

## Design

### What the factory offers a pack

Two template names, both rendered in the Mayor's prompt and nowhere else.

| Template | Rendered | Holds |
| --- | --- | --- |
| `mayor-charter` | As the first line of the Mayor's prompt, above everything else | The owner's words to the Mayor |
| `strategy-tool` | Inside one section of the Mayor's fragment | The entry: what the tool is, how it is reached, where its instructions are |

They join two names the definition already offers a city by the same
mechanism, `city-facts` and `weforge-methodology`. The four are the Mayor's
prompt's slots, and each renders nothing when no pack defines it.

A pack defines either name in a file of its `template-fragments/`, as any
Gas City template is defined. What the definitions say is the pack's own.
The entry is fixed in the Mayor's prompt at its start, as the charter is. What
the entry points at, a skill of the pack, a document, a service, is read when
it is used.

### The strategy hooks

Each strategy hook is something the stores already record.

| Strategy hook | What happened in the city | Read from |
| --- | --- | --- |
| `feature-opened` | The Mayor made a feature's epic and its phase beads | The epic's creation |
| `spec-approved` | A brainstorm ended at its approved spec | The brainstorm bead's close, and the spec at the commit it names |
| `plan-approved` | A plan was approved and its parts' beads made | The plan bead's close, and the plan's parts and their order |
| `decision` | A call was made that binds later work | A proposal's bead closed, a comment on a feature's epic, which is where the Mayor's calls and the operator's words are written, and a mail to the Mayor from a hand's session |
| `course-changed` | Something the plans did not foresee stopped, reordered, deferred or dropped a feature | A feature's epic deferred, reprioritised or closed unfinished, a dependency between features added or removed, an escalation opened |
| `feature-closed` | A feature was closed against its completion condition | The epic's close, with the evidence its reason names |
| `position` | A line moved from one stage of the pipeline to another | The pipeline as the card's program reads it, against the pipeline last served |

`feature-opened` runs both ways, and it is served in one of two states. A
feature that began in the tool is served as the Mayor opens it: the Mayor
reads the feature's source in the tool, by the tool's instructions, and
carries it into the epic's brief, then has the tool note that the feature was
taken. A feature that began in the Mayor's session from the operator's words,
or one opened while the tool was out of reach, already has its epic when the
strategy hook is served: the Mayor gives the tool the feature as the epic has
it, and carries into the brief whatever the tool already held of it. Either
way the brief on the epic stands on its own, as CONTRIBUTING requires, so a
session that cannot reach the tool starts from the brief. The two sides are
joined by the feature's slug, which the epic carries as a label and the tool
keeps in whatever way it keeps names. No identifier of the tool's goes into
the city's scope, and no bead ID into the tool.

A session's outcome is not a strategy hook of its own. A brainstorm's
outcome is `spec-approved` and a planning session's is `plan-approved`. What
remains of a session's closing mail is the decisions in it, so a hand's mail
to the Mayor is one of the records `decision` is read from.

`decision` and `course-changed` are read from records of which most are
routine. The command lists a record of those kinds as a candidate, and tells
apart only what the store tells apart: a comment on a feature's epic, not on
an arc's or on a standing bead, and a mail from a hand's session, not from
an order, a wake or a build. Which candidates are consequential is the
Mayor's judgement, and the rest are passed over together, in one call.
Nothing is asked of the session that wrote a record: a marker it had to
remember would be a strategy hook lost when it forgot.

These are not passed to a strategy tool: a task claimed or closed, a park
and its resume, a retry, a wake, the merge of one part among several, a
finding before its triage, and a hold made for pace. They are frequent, and
none changes what the owner makes of the work.

### The Mayor's prompt

The pack's Mayor prompt opens with one line, above Gas City's template:

```
{{- with templateFirst . "mayor-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}
```

A comment beside it says what it is and that it stays above the copy of
upstream's template, which is made again at every bump of Gas City's pin.
With no pack that defines the name the prompt begins at upstream's first
line, with nothing above it; with one, the charter is followed by one blank
line. The call names the one template: `templateFirst` returns the empty
string when no name it is given is defined, so the empty template the city's
own line named as a fallback is not needed.

### The fragment's section

The Mayor's fragment gains one section, after The handoff, which defines the
seam the section relies on. The whole section is wrapped so that it renders
only when a pack defines `strategy-tool`:

```
{{- $tool := templateFirst . "strategy-tool" }}
{{- if $tool }}
### The operator's strategy tool
...
{{- end }}
```

Its text, which the builder may tighten and may not extend in meaning:

> ### The operator's strategy tool
>
> The operator keeps what they make of the work in a tool of their own, and
> says of it:
>
> *(the pack's entry, rendered here)*
>
> The stores stay the record of what happened. The tool holds what the
> operator makes of it. You serve the tool at the strategy hooks below, each
> by the tool's own instructions for it, which the words above say how to
> find. You interpret nothing of the tool for yourself. Where its
> instructions say nothing of a strategy hook, there is nothing to do.
>
> *(the table of strategy hooks: each name, and what happened in the city)*
>
> At every seam, run `gc weforge-method strategy owed`. Where it says the
> record is not begun, begin it with `gc weforge-method strategy start`.
> Serve each strategy hook it lists and read the result back, then record
> what you served with `gc weforge-method strategy served`. Which decisions
> and course changes are consequential is yours to judge, and the same call
> passes over the rest of what was listed.
>
> A feature that began in the tool is served `feature-opened` as you open it:
> read its source in the tool and carry it into the epic's brief, then have
> the tool note that the feature was taken. A feature that began here from
> the operator's words, or one you opened while the tool was out of reach,
> has its epic already: give the tool the feature as the epic has it, and
> carry into the brief whatever the tool held of it. Either way the brief
> must stand on its own.
>
> How you serve is yours to choose. A subagent of your own spares your
> context, and reaches only what your session reaches. A hand is a session
> of its own, for when yours cannot reach the tool: record its charge on
> the standing bead, and have it read this section with `gc prime`, since
> a hand's prompt does not hold it. The charge, the hand's notes and its
> closing mail name features by slug and strategy hooks by name, and hold
> nothing of the tool: no word of its content and no identifier of its own.
>
> The city never waits for the tool. If it cannot be reached, open the
> feature from what the operator said, record nothing as served, say once in
> the briefing that the tool is out of reach and what is owed, and go on.
> The command lists the same strategy hooks at the next seam.
>
> Nothing the tool holds is copied into the city's scope, which is public.

The section speaks of "the operator", the fragment's word for whoever holds
the key. The rest of this spec says "owner" where it speaks of a city's
files.

### The command

`gc weforge-method strategy`, run by a program of the pack's crate, has
three forms.

- `strategy start` makes the standing bead and sets the time the record
  begins, the moment it is run or, with `--since <time>`, an earlier one.
  Where a bead exists it refuses, unless it is told to begin again with a
  reason, which moves that time and is recorded on the bead.
- `strategy owed` prints each owed strategy hook: the feature's slug, the
  hook's name, and where its record is. It writes nothing. With no standing
  bead it says that the record is not begun and lists nothing, so that a bead
  lost by accident is noticed and never quietly begun again from the present.
  With `--feature <slug>` it prints every strategy hook that feature's whole
  record holds, whatever was served before and whether or not a bead exists,
  which is how a feature already in flight is brought level when a tool is
  first enabled.
- `strategy served` records the strategy hooks the Mayor names as served,
  and with them, in the same call, passes over every other candidate the
  last listing held up to a time the Mayor gives.

**The state** is on one standing bead in the city's scope, labelled
`strategy`, as capacity's is on a bead labelled `capacity`. A strategy hook
is one record's, and is known by three things: its target, which is the
feature's slug, or the city for `position`; the hook's name; and the identity
of its record in the store, a bead's, a comment's or a mail's. For `position`
the identity is a digest of the pipeline, each line's slug with its stage.
The bead holds each strategy hook served or passed over after the record's
start, by those three and the time it was served, and the pipeline last
served, each line's slug with its stage. It holds nothing of any tool's
content.

The bead also holds one time before which everything is done. It moves
forward only as far as the oldest record not yet served or passed over, so a
strategy hook left owed while later ones are served, as `feature-opened` can
be, stays listed. What lies before that time is dropped from the bead.

Enabling a tool does not replay the city's history: the record begins when
`strategy start` is run. A tool enabled again after a long absence is begun
again the same way, so that what the city did meanwhile is not replayed.

The command reads the stores and, where it serves, Gas City's event log. It
calls no tool and knows of none. `position` is owed when the pipeline that
`weforge-capacity card --json` prints differs, in any line's stage, from the
pipeline last served, and once when none is recorded yet.

### Enabling a pack

A city's owner adds one import of their pack to the city's own `pack.toml`.
The README recommends an absolute path, a plain path as the factory's own
packs are imported: it is read at every load, takes no lock entry, and a
change to the pack reaches the Mayor at its next start. A path relative to
the city would not resolve in a scratch copy of the city made elsewhere. The
line is the owner's. The `factory-remainder` check does not read it and no
upgrade rewrites it, so the feature needs no change to weforge-commons ADR
0025. Removing the line turns the feature off.

The template's `pack.toml` gains a comment that says a person's own pack is
imported there and names the README's section.

The factory supports the two templates and the strategy hooks. Whatever else
a person's pack carries, as any Gas City pack may carry agents, formulas,
orders and patches, is that person's own to keep working across upgrades.

### What a faulty pack can do

| Fault | What happens | The guard |
| --- | --- | --- |
| The strategy tool cannot be reached | Its strategy hooks stay owed, and the city works on | The command, and the briefing |
| A template does not parse | Gas City passes it over with a line on standard error, the slot renders nothing, and the charter or the tool is dropped with no other sign | A doctor check |
| A template parses and fails when rendered | The Mayor's whole prompt fails to render, and the Mayor starts on the prompt file's unrendered text | The same check |
| A pack defines a template name the factory's packs define | It can replace the factory's text, by the order of loading | The same check, as a warning |
| The import's directory is absent | The city's configuration does not load: at the supervisor's next start the city does not start, and `gc prime` gives Gas City's default prompt | Gas City's own doctor check of the configuration, and the README |

The third and fifth faults are the ways a person's pack can harm a city, and
the second loses an owner's words without a sign. The fifth stops the city's
load before any of the WeForge pack's checks can run, so its guard is Gas
City's own, and the README tells an owner to remove the import before moving
or removing their pack. The pack gains a doctor check that renders the
Mayor's prompt as a start would. It fails when a template of any pack the
city imports does not parse, and when the render fails. It warns when a pack
other than the factory's defines a template name the factory's packs define,
the four slots excepted. A path import is read live and never passes through
the pin's scratch check, so the README tells an owner to run `gc doctor`
after changing their pack.

### The surface and its versions

The public surface is the two template names, the place each is rendered,
and the strategy hooks' names with their meanings. The Mayor's fragment
holds the list, and the README states it. A record in this repository's
series decides its rules:

- A name, once released, keeps its meaning.
- A new strategy hook is a minor version of the factory. A tool whose
  instructions say nothing of it has nothing to do, so a pack written for an
  older factory works on a newer one untouched.
- Renaming or removing a name is a major version, and the release's notes
  name it.
- The list the Mayor reads is rendered from the installed factory, so it is
  always the list of the version that is running.
- Where a pack needs a skill or a prompt of the factory's to behave
  differently, the factory grows a named slot or a strategy hook. A pack
  never edits the factory's text.

### The example pack

The repository carries an example of a person's own pack, of a form unlike
the operator's. It holds a placeholder charter of one line and a strategy
tool that is one Markdown file, whose first section says how the file is
kept for each strategy hook. It ships in the installed factory and is
reached from a city through the `factory` link, as the example settings file
is; an owner copies it to a directory of their own and imports that. It is
also the checks' fixture.

### The operator's pack

WeForge's city already imports the private pack that holds the charter. That
pack gains one file beside the charter, the entry, which defines
`strategy-tool`. The operator's strategy tool keeps its own instructions,
which gain a short passage that says, for each strategy hook, which of the
tool's existing rules apply when the city's Mayor serves it. Both texts are
drafted for the operator in their own record, which is private, and neither
is in this repository. The operator adopts or changes them there.

A subagent shares its session's connectors. When the Mayor's session has
the connector, a subagent is how it serves without filling its own context;
when it lacks it, its strategy hooks stay owed until a session that has it
serves them: a hand the Mayor charges, or the Mayor's own next start.

### The checks

All in `nix flake check`.

- A scratch city made from the template with no pack of an owner's: the
  Mayor's prompt holds no charter, no section and no word of the feature.
- The same city with the example pack imported: the prompt opens with the
  charter, and the section renders with the entry and every strategy hook.
- The command, against a store with known records: each strategy hook is
  listed once; one served or passed over is not listed again; a
  strategy hook left owed while later ones are served stays listed;
  `--feature` lists a feature's whole record; with no standing bead `owed`
  lists nothing and writes nothing; `start` makes no second bead; one call
  of `served` passes over the rest of a listing; `position` is owed when a
  stage differs from the pipeline last served; and a task transition, a
  park, one part's merge and a hold for pace are never listed.
- The doctor check fails on a template that does not parse and on one that
  fails to render, and warns on a name that collides.
- The test of what the template is free of, which the definition adds,
  passes over the section, the example and the README's text.

No check shows that a Mayor serves a tool well. That is the proof on Babbie.

## Findings this feature takes

| Finding | Disposition |
| --- | --- |
| `factory-definition`'s plan writes the pack's Mayor prompt with no line for the charter (its Task 2.3) | That plan is amended: the prompt opens with the charter's slot, and a test holds it there (Left to the Mayor) |
| The same plan writes the city's `pack.toml` as the template's, with no import of the city's private pack, and removes the city's copy of the prompt (its Task 5.1) | That plan is amended: the city keeps the import of its owner's pack, as a path (Left to the Mayor) |
| `mayor-craft`'s spec holds as a non-goal "a place for a charter in the public factory" | Superseded by the operator's decision of 2026-11-14: the place is the factory's and public, and the words stay private. A line on that spec says so, in weforge-internal's part |
| `mayor-craft` rendered the charter with two names, `mayor-charter` and an empty `mayor-charter-none` the city's prompt defined | Replaced by the one-name line of The Mayor's prompt, which also leaves no blank line above upstream's template. The city's copy of the prompt, and the empty template with it, go at `factory-definition`'s cutover |
| This feature's epic, and the record of the operator's words of 2026-11-14 on the factory release's epic, give the name of the operator's tool in the city's public scope | Cleared of the name in the city's part, in the manner of weforge-commons ADR 0013, which writes "the operator's own record" in its place. The store's history keeps the earlier text |
| weforge-internal's reference of search terms lists the general words for the form of the operator's record beside the tool's name | Cut, in weforge-internal's part, to the name and the pattern of the tool's identifiers, by the operator's reading of 2026-11-14 |
| The city's `AGENTS.md` describes how a session's brief is written in terms of one person's tool | Rewritten in the city's part, to the strategy hook `feature-opened` and the tool's own instructions |

## Parts, in order

1. *weforge-method.* The fragment's section; the `strategy` command, its
   program and its help; the doctor check; the example pack and its place in
   the installed factory; the comment in the template's `pack.toml`; the
   checks; the README's section on a person's own pack; `docs/roadmap.md`
   and `docs/delivery.md`; and the record, which is proposed beside this
   spec. Dispatched, after `factory-definition`'s part 2, since it needs the
   Mayor's prompt in the pack and the template for its checks.
2. *weforge-internal.* The entry beside the charter, copied whole from the
   text the operator adopted; the README's line; the line on `mayor-craft`'s
   spec; and the reference of search terms cut to the tool's name and its
   identifiers. A hand, since the repository is not a rig.
3. *The operator's own record.* The operator adopts the passage on the
   strategy hooks in their tool's instructions. It is the operator's, and it
   has a line on the feature's epic and no bead.
4. *weforge, the city.* `AGENTS.md`'s sentences on the charter and on how a
   session's brief is written; this feature's epic and the factory release's
   epic cleared of the name of the operator's tool;
   then `strategy start` and the first serving; then the proofs. The Mayor,
   with a hand for the files.

Parts 2 and 3 wait on nothing. Part 4 follows parts 1 to 3 and the delivery
of part 1's program to Babbie.

## Completion

The feature is complete when:

- the checks pass, and the record is in this repository's series;
- on a city that runs from the installed factory, the Mayor's prompt opens with the charter through the pack's own line; and on the
  operator's city the section renders with the operator's entry;
- a search of this repository, the city's repository and the city's scope
  finds no sentence of the charter or of the entry; and the search terms
  that weforge-internal keeps for references to the operator's own record
  find nothing in what this feature added to this repository, in the city's
  `AGENTS.md`, or on this feature's epic and the factory release's;
- the Mayor has served `city-capacity`'s whole record into the operator's
  strategy tool, by `strategy owed --feature`, and the operator reads that
  feature's item there as true to the store, with its original brief kept
  and no task made twice;
- one feature opened after this one is live has had `feature-opened` and
  its next two strategy hooks served with no word from the operator.

The follow-up check, dated in the operator's own record when the feature
completes: when that feature closes, the operator reads its item in the tool
and says whether any reconciliation fell to them. The measure is the night
of 2026-11-14, when the Mayor made both halves of one feature's opening by
hand.

## Left to the Mayor

- **The two amendments to `factory-definition`'s plan,** made before its
  part 2 is slung, so that the charter survives the cutover whatever order
  the two features build in.
- **The order against `factory-definition`,** and whether part 1's program
  reaches Babbie by the delivery procedure of the day or with the cutover.
- **The route audit** that part 1's merge opens, since it adds a doctor
  check and changes the fragment.
- **The hand** for weforge-internal's part, charged once the operator has
  adopted the entry's text.
- **The capability's wording in the operator's own record,** which still
  speaks of a separate pack moved out of weforge-internal.
- **Any other public text that gives the name of the operator's tool.**
  This feature clears the two epics its city's part names. A search by the
  name, over the members' repositories and the city's scope, finds whatever
  else there is, and what it finds is a finding the Mayor files.

## Left to the builder

The plan's spike, in a scratch city on the city's pins, runs what this spec
states as read: that a passage renders only when a name is defined, and that
the charter's line leaves nothing above upstream's template when it is not;
what a start receives when a pack's template fails to parse or to render,
and how a check can tell each; that `gc prime`, run from a hand's session,
prints the Mayor's prompt with the section; and what a load does when a path
import's directory is absent.

The builder also decides: the program's name and the form of the command's
arguments and output, the names `start`, `owed` and `served` among them;
the form of the state on the standing bead; which reads come from the event
log and which from the stores; the exact records that make a `decision` and
a `course-changed` candidate; the doctor check's
name; the example's directory and its name in the installed factory; and
the record's number.

## Inputs

- The handover brief, in the operator's own record beneath the capability's
  item, with what it names there, and the brainstorm's exchange of
  2026-11-14 with the operator, whose decisions this spec states.
- weforge-commons: `CONTRIBUTING.md`; ADRs 0007, 0013, 0017, 0018, 0024 and
  0025.
- This repository: the Mayor's fragment and the hand's prompt; the README; the
  specs of `loop-in-city` and `city-capacity`, at commit `34ecf013f2b1` in this
  repository's history, and of `factory-definition`, and the last one's plan,
  its spike, its decisions and its parts 2 and 5.
- weforge-internal: `mayor-craft`'s spec, the private pack and the
  reference of search terms.
- The city: its copy of the Mayor's prompt, `pack.toml` and `AGENTS.md`, and
  this feature's epic in its scope.
- The outside review of 2026-11-14 and its eight findings, each taken: the
  standing bead made by a command of its own and never by a read; a strategy
  hook known by its record's identity, with the pipeline last served kept;
  the candidates of `decision` narrowed and the rest passed over in one
  call, where the review also offered a marker, declined because a marker
  forgotten is a strategy hook lost; both states of `feature-opened`; a
  subagent for context and a hand for reach, with what a hand may write in
  the public scope; the doctor check failing on a template that does not
  parse, and the charter's line leaving no blank line; the two epics in the
  city's part; and three changes to the private texts, made in the
  operator's own record.
- The operator's reading of 2026-11-14 of the requirement on their private
  tools, chosen from three positions the session laid out.
- Gas City's source at v1.5.1: the rendering of a prompt and its templates,
  `templateFirst`, the appended fragments, the pack specification on
  imports, patches, naming and layers, and `gc prime`.
