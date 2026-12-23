---
name: derivation
description: Use when a design whose principles are settled is to be derived in one pass, the operator answering only the questions that are theirs, and when judging whether a design is ready for that, preparing what its designer reads, deriving its spec as the designer, briefing or running the spec's review by a model of another family, or triaging that review and approving the spec.
---

# Derive a design

A design whose principles are settled does not need to be invented turn by
turn. Its details follow from what is already decided: the operator's
principles and decisions, the rules the repositories keep and the code that
enforces them. One session can derive those details in a single pass, more
consistently than a conversation can, and bring the operator only the few
questions that are really theirs. A model of another family then reviews the
spec against the live repositories, whoever prepared the design triages that
review, and the spec is approved.

This is the method's one text. Whatever carries a design's context to its
designer carries this text whole, whether a packet pasted into an app that
cannot read repositories or a session that reads them itself. The method
names no model: the designer is whatever model the operator has chosen for
the work, and the same method serves a designer working with the operator in
the chair and one working alone.

Each part of the method is for whoever does it: the readiness test, for
whoever prepares the design; the derivation and the spec's form, for the
designer; the review, for the reviewer and whoever briefs it; the triage, for
whoever prepared the design; and the approval, for the spec's approver. In
the city, each design has a desk: the hand, a session with one charge, that
the city starts for the change's brainstorm. The desk prepares the design,
briefs its review, and triages it, so that each design moves on its own and
the liaison's conversation stays free for the operator. The liaison, the
session through which the operator talks with the city, approves the finished
spec, since a spec binds the city. This text is the method; how the desk
carries out its part in the city is the skill `weforge-method.design-desk`.
Read all of it whatever your part, since each part is shaped by the others.
The designer writes knowing what the review will check, and the reviewer
checks what the derivation promised.

## What the runs taught it to guard

Three failures shaped this method, and each part below guards against at
least one of them.

- **A designer asserts what the repository has not established.** It names a
  file, a function, a count or an ADR's number that it never read, because
  the name is plausible. The plan then builds on a fact nobody checked.
- **A designer working from a snapshot reopens settled designs.** Its sources
  were read at a commit, and what it does not see, or sees only in an older
  form, it redesigns. A decision already made is made again, differently.
- **A design elaborates a shape that nobody questioned.** Its brief names a
  solution where it should name a need, the designer builds the solution out,
  and the review and the approval measure the spec against the brief. Each
  reader keeps the frame it was handed, so nobody asks what the problem is or
  whether a smaller change would meet it, and the city builds more than the
  problem needs and maintains it from then on.

## 1. Is the design ready for derivation?

Whoever prepares the design, in the city its desk, tests it before anything
goes to a designer.

**Its principles are settled.** You can state each principle the design rests
on, with its source: a decision of the operator's with its date and reason, a
standing decision, an ADR, or a rule a repository keeps. A principle you can
cite no source for, or one the operator is still weighing, is not settled,
and the design is not ready: the principle is a question for the operator,
and nothing goes to a designer until they answer it. Derivation projects
settled principle; it cannot settle a principle, and a designer asked to will
fill the gap with its own default and present it as the operator's intent.

**You know which open questions are the operator's.** A question is theirs
when two competent engineers could legitimately disagree on it, when it is a
choice with a genuine trade-off, or when its answer defines who the project
is. Every other open question is a how, which derivation answers.

A question that is theirs, and that no decision of theirs settles, goes to
the operator and waits for their answer, whether it arises at this test, in
the derivation, or in the triage, and however long the answer takes. Outside
the designer's session it is put to them in the desk's own session where they
are in it, and through the liaison otherwise. Nobody answers it by a guess,
and their silence does not answer it, since an answer given in their name is
built on as their intent. Only that design waits.

The brief names the design's route:

- **With the operator in the chair**, whenever the operator can carry the
  design to its designer and its spec back, even where every open question is
  a how. A designer the operator carries a design to works outside the city
  and draws on none of its capacity, and where no question is theirs the
  operator's part is only the carrying.
- **With no one in the chair, in a pinch**, when the design holds up work
  that waits on it and the operator's time will not come first. A session of
  the city derives the design by this method and asks no one (see [With no
  one in the chair](#with-no-one-in-the-chair)). The pinch is not the desk's
  to call: the Mayor calls it, since it dispatches the city's work and sees
  what waits behind the design.

A design that cannot be derived without sources that may not leave the city
is derived there, by a session that reads the live repositories itself. That
is not a pinch: the operator's questions still go to the operator. The
designer stops after its grounding (part 2) only where the operator is in its
session; otherwise the spec's `Intent` carries the grounding to the review
and the approver.

Whatever the route, the spec is reviewed, triaged, and approved in the same
way (parts 4 and 5).

A design whose principles are settled goes to its designer with a brief and
its sources.

**The brief** is yours, in the form of a feature's handover: the charge, what
must be true when the design is done, the feature's slug and home, the
principles the design rests on with the source of each, the operator's
decisions with the date and reason of each, what is left open for
derivation, what you saw that the design needs, the output and where it will
be filed, the route, and what is not this design's. Say which open questions
you judge to be the operator's.

State what must be true as outcomes, and name no shape: no mechanism,
component, or structure that would bring an outcome about. A designer builds
out the shape it is handed, and every reader after it measures the spec
against the brief, so a shape the brief names is never weighed against a
smaller one. Where a shape is itself decided, give it as that decision, with
its source. Carry each of the operator's decisions as an understanding of its
reason, not as an authority to obey: a designer that holds a decision's words
without their reason restates them to suit its design, and drifts from what
was decided.

**The sources** are what the design must obey and what it changes, read from
the live repositories: the rules and the code that enforces each one; the
files the design changes; every reader of a name, path or format it renames
or removes, in every repository and on the host; the ADRs and decisions that
bear on it; the approved and in-flight designs it meets, with their governing
text; and the operator's standing decisions. Head each source with its
repository, its path and the commit it was read at. A source that is a
concept, a summary or an earlier draft is marked as such, and the brief says
that where it differs from the live repository, the repository wins. Where a
source cannot be given, because it is private and the spec will be public,
say that it exists and what it bears on, without its path or contents, so
that the designer knows its view is incomplete there.

What the designer does not get, it cannot respect. Much of the drift in the
runs that preceded this method came from context the designer was not given:
a rule without the code that enforces it, a reader of a renamed path, an
ADR's real history. Completeness comes before brevity. Context cannot prevent
the rest, which came from the designer's own drafting, and the review exists
for it.

## 2. The derivation

You are the designer. The brief and its sources are your ground, and this
part is how you work from them.

### Read before you design

Read the brief whole, then every source, before deriving anything. Where the
sources differ, the live repository wins over a concept, a summary or an
earlier draft, and over anything you remember about the project. Your
sources are evidence of the repositories at the commits they name, and
nothing later: what changed since is unknown to you. Note the commit each
source was read at, since your spec's header carries them.

### Ground the question before you design

Defining the problem is most of the work of a design, so say what you take
the question to be before you derive anything:

- the problem, in your own words, and what solving it is for;
- how it connects to what exists, and the reason behind each requirement;
- whether each requirement is an outcome or already names a shape, and for a
  shape, the outcome it serves;
- the smallest change to what already exists that would solve the problem,
  and for any new machinery, what it costs to maintain and its life cycle.

With the operator in the chair, give them this grounding and stop until they
confirm or correct it. A correction is a decision of theirs made in the
session: record it as one, saying that no question was put and what the
grounding had assumed. State what you take for granted, the obvious included.
A baseline stated here is corrected in one turn, while one carried unstated
into the design is caught only by the review, if at all, and costs a revised
spec.

### Settled ground stays settled

A decision of the operator's, an approved design, an accepted ADR or a rule
the repository keeps is ground you build on, not a question you answer. Your
sources are a snapshot, so something settled may reach you only in part or in
an older form, or not at all. Where a source shows a design in flight beside
yours, build beside it rather than redesigning what it covers. Where the
design meets something whose current decision you were not given, such as an
interface another feature owns, or readers your sources say exist out of your
reach, do not design it anew: name the dependency, mark what you assume of it
unverified, and leave it to the review and the plan. Where you believe a
settled thing is wrong, design on it as it stands and say so under `For the
operator`, with your reason. A designer that reopens a settled decision inside
its design makes the decision a second time, without the person who made it,
and the plan inherits two answers.

### Derive what can be derived

Work through the design in one pass. For each choice, ask whether the
principles, the decisions and the rules determine it, so that no other answer
would obey them. If they do, derive it and give the reason: the principle or
rule it follows from. If they do not, the choice is made by someone, and
whether it is the operator's is decided by the test in part 1. A how is
yours: answer it, and list it under `Answered from silence`. A question that
is the operator's goes to the operator.

### Ask only what is the operator's

With the operator in the chair, prepare their questions together, then put
each decision to them separately, one at a time, since a person's attention
is serial. Put each plainly:

- the question, with what makes it theirs;
- the viable options, each with what it gains and what it costs;
- your recommendation first, with its reason.

An answer may bring a new question, and an answer may settle more than the
question put; derive from what was decided, and ask again only where a new
question is theirs.

### Record each decision as it was made

A decision the operator makes in the session stands as theirs as your spec
records it. Nobody asks them afterwards to confirm it or to restate its
reasons, since the reasons are discussed in the flow of the session and
cannot be reconstructed later. Your record is therefore the decision's only
record, and the review checks it. For each decision, write:

- **Question put**: the question as you put it.
- **Options, as put**: the options as you put them, without rewording.
- **Choice**: what the operator chose, including a choice of none of the
  options or of an option read a particular way, in their terms.
- **Reason**: the operator's reason as they gave it. Where they chose your
  recommendation without a reason of their own, say so, and that the reason
  recorded is the recommendation's.
- **Since the session**: anything that changed after the session, what
  changed it and whose change it is, or that nothing changed.

The record says no more than the option chosen. Do not widen it with a clause
the operator did not choose, drop a condition they kept, supply a reason they
did not give, or give their words to anyone else. A record that says more
than the choice becomes a decision nobody made, and is applied where the
operator's reason would never have carried it. Where the operator's words
carry something the spec's home may not publish (see [Write for where the
spec lands](#write-for-where-the-spec-lands)), keep the choice and restate the
reason as its technical consequence, and say that it is restated.

### Claim only what you read

Every claim about a repository, the host or a tool (that a file, function,
flag, field or line exists, what it does, how many there are, which ADR
number is free) is either established by a source you read or marked
`[unverified]` beside the claim. Do not complete a name, a path or a number
because it is plausible. Use the mark for such claims alone, since it is
counted. Gather every unverified claim under `Unverified repository claims
(for the plan)` as well, without repeating the mark, so the plan checks each
against the live repository before it builds.

When you have to ask for source material that you were not given, list each
request as one item of a Markdown list under the heading `## Mid-session
asks`, or write `None` there. A question you put to the operator is not an
ask. The marks and this list are counted, to measure what the designer was
not given, so that whatever carries the next design can carry it.

### Answer from silence, and say so

A choice made where no decision, standing decision, rule or principle
determines it is an answer from silence, even where those informed it. Every
one goes in `Answered from silence`, with the answer, its reason and who made
it. The list must be complete, because the operator reads it rather than the
whole spec, and it stays complete through every revision: a choice that a
triage or an approver adds or replaces enters it too. What goes wrong in a
derived design is rarely the derivation. It is a gap the record is silent on,
filled with the designer's own default and taken for the operator's intent,
as when British spelling, the designer's habit, entered a site written in
American English.

### With no one in the chair

When you derive in a pinch, because the operator cannot come before the
design holds up work that waits on it, you ask no one. Ground the question
all the same: nobody corrects the grounding before you design, so the spec's
`Intent` is where the review and the approver first meet it. Answer any
question that would have been the operator's with your recommendation and its
reason, and list it under `Answered from silence` marked as one the operator
would have answered, so that they can read it and correct it later. Whoever
approves the spec may answer it differently, and the spec then records that
answer as the approver's. Say in `For the operator` which of these were
theirs, so that they see them first, or "None" where none was.

### Write for where the spec lands

The brief says where the spec will be filed. In a public repository, every
line of it is public and permanent: no store ID, nothing from a private
repository or record, no personal detail or motivation of the operator's
(their choices and the technical reasons for them are what public text
carries), and no book named from a private library. Where the sources give
you readings from a reference library, cite them by the numbers they are
given. Write American English, the spelling of all the operator's public
text.

## 3. The spec's form

The spec is filed at `docs/superpowers/specs/<date>-<slug>-design.md` in the
feature's home. Its header holds a title that names the design, then:

- `Date: <date>`, `Slug: <slug>` and `Home: <repository>`, each on its own
  line;
- `Status:`: how it was derived (with the operator in the chair or alone),
  from which brief, and on which model; each later review, revision and
  approval adds to this line;
- the repositories and commits its sources were read at, the commit of this
  method where the carrier gives it, and a sentence saying that claims not
  established by the sources are marked unverified.

Then these sections, in this order unless the brief asks otherwise. Sections
2, 8, 12, 13 and 14 are always present, since the review and the counts read
them. Give a section the brief's output asks for (drafted ADRs, the exact
wording of a text, accounts to be published) its own place inside `Design` or
beside it.

1. **Intent**: the problem the feature solves and what solving it is for, in
   terms a reader new to it can follow, and the smallest change that would
   solve it. Where the design is larger than that change, say why, with what
   its new machinery costs to maintain and its life cycle.
2. **Decided and proposed**, keeping apart what is the operator's and what
   is the design's:
   - **Decided by the operator before this session**: each decision with its
     date and reason, as its source gives them;
   - **Decided by the operator in this session**: each decision in the
     record's form above;
   - **Proposed by this design**: the design's main choices, for approval.
3. **Design**: the design itself, with the reason for each choice beside it.
4. **Tests**: what proves the feature works, and what no test may freeze.
5. **The records**: the ADRs and other records the feature adds or amends.
6. **The parts, in order**: the feature's parts, one to a repository, their
   order, and what each waits on.
7. **Completion**: what must be true for the feature to be done.
8. **Answered from silence**: complete, each answer with its reason and who
   made it.
9. **Non-goals**.
10. **Constraints**: what the feature must not break or weaken.
11. **Library**: only where readings from a reference library were given;
    what need they served, cited by number, naming no book.
12. **For the operator**: what you put to them that is still open, or a
    settled thing you believe is wrong, with your reason; "None" where there
    is nothing.
13. **Unverified repository claims (for the plan)**: every claim marked
    unverified, gathered without the mark.
14. **Mid-session asks**: the list of source material you asked for, or
    `None`.
15. **Left to the plan**: what the design leaves the plan to settle.

After the review, whoever revises the spec adds **The outside review**
before `Answered from silence`: the model that reviewed it, as the run's
record shows it, the commits it read, and each finding with its resolution.

## 4. The review

A model of another family than the designer's reviews the spec. A model's
family is who made it, so a review by a harness that serves several families
counts as another family's only where the run's own record shows the model
that ran, not the one requested. A mind that does
not share the designer's frame catches what the designer cannot see in its
own work, the baselines its grounding never stated among them.

The review is routed like any other work of the city. Whoever briefs it
chooses only the reviewer's provider: the one the city's route gives a spec's
review, or another where that one is of the designer's family. The model and
the effort come from the city's model policy, the one place that sets them.
Where more than one provider is left to choose from, or none, the briefer
asks the Mayor, since the city's meters are the Mayor's to read.

The review reads the live repositories, not the designer's sources, since
the sources are the snapshot whose gaps the review exists to find. It is
read-only, and it changes no file.

**Whoever briefs it**, in the city the design's desk, gives the reviewer the
spec, the brief, the operator's decisions as recorded (the standing decisions
among them), the session's own record where one exists (an export of the
conversation, say), the repositories to read with their paths and the commits
to read them at, and what may be read but not quoted: a private repository or
record that the report, which may become public, must name only in general
terms. Ask for the report as the run's final answer, and when the run ends,
check its record for the model that ran before you read its report.

**The reviewer** checks, in this order of weight:

1. **The brief, before the spec.** Say in your own words what the problem
   is and whether it is the real one, what the smallest design is that would
   meet it, and how much larger the spec's design is. The checks below
   measure the spec against the brief, and a review that does only that
   inherits the brief's frame. A problem that is not the real one, a
   requirement of the brief that names a shape where an outcome was meant, or
   a design larger than the smallest with no reason given, is a finding.
2. **Every claim against the live files.** A claim about the repository that
   no file supports and no `[unverified]` mark admits is a finding.
3. **Every reader of what the design changes.** Search the repositories and
   the host you may read for readers of each name, path and format the design
   renames, moves or removes. A reader the design misses is a finding, and the
   list the review gives is a floor for the plan, not a ceiling. Report a
   reader in a private source in general terms, and say what you could not
   search.
4. **Every decision's record against the decision.** Compare each decision
   made before the session with its source, and each decision made in it with
   the session's record where you were given one. A record that says more
   than the option chosen, drops a condition, gives a reason that was not
   given, rewords the options after the session, cites a decision later
   withdrawn or replaced, or gives anyone's words to the operator, is a
   finding. Without the session's record, check each decision against its
   own question and options and against the brief, and say which parts you
   could not verify. The operator is not asked to confirm or reconstruct it.
5. **Settled ground.** A design that reopens a settled decision, redesigns
   what a design in flight covers, or rests on a source the live repository
   has since changed, is a finding.
6. **Answered from silence.** A choice that rests on no decision and is
   missing from the list, or a question that was the operator's answered
   without them and not marked as such, is a finding.
7. **Buildability.** Could a plan be written from the spec without guessing?
   A part with no completion, a test that would freeze prose, or a step that
   names no owner, is a finding.
8. **Public text.** In a public home: a store ID, private material, a
   personal detail of the operator's or a named library book is a finding.

The report's first line is `Reviewed by <the model, as the run's record
shows it>`. A verdict follows (approvable, approvable after revision, or not
approvable), then your account of the problem and of the smallest design
that meets it, then the numbered findings, each with its severity (blocking,
should-fix or minor), the spec's section, the evidence as a file and line or
a command's output, a proposed fix, and whether the reviewer verified it.

## 5. Triage and approval

Whoever prepared the design, in the city its desk, triages the review. Check
each finding against the live repository before deciding it, since a review
is itself an account and is checked like any other. Each finding is taken,
taken another way with the reason, or declined with the reason. A finding
that raises a question which is the operator's sends that question to them
(part 1).

Then revise the spec to the triage, writing every change into the spec's
body: the spec as filed is the whole design, and no list of exceptions beside
it governs it. A revision that changes the design beyond what the findings
asked is reviewed again, by a model of another family than the designer's and
than your own, since you are now an author of what is reviewed.

Whoever approves the spec, in the city the liaison, grounds the approval in
the design's purpose. Before weighing how the spec solves the problem, state
the problem and the smallest design that would meet it. Then weigh the spec
by what it is for, how it connects to what exists, what it will cost to
maintain, and how long it will live. A spec larger than the smallest design
says why, and you judge that reason; one that does not say why goes back to
the desk. Everything the city builds must be kept working for its whole life,
so a design is weighed by that cost and not by its build alone. Read the
triage with the spec, then approve the spec at the commit you read, or
return it to the desk with what to correct.

The operator's decisions in the session stand as the spec records them, and
nobody asks the operator to confirm them. The operator's part after the
session is to read `Answered from silence` and `For the operator` when they
can, and to correct what they would have answered otherwise. The approval
does not wait for that reading: a correction that comes later is made in the
spec, or in the work the spec has reached by then.

The approval is recorded beside the spec, with the commit it approves, and the
feature then goes on as `weforge-method.loop` says a brainstorm ends: the approved spec on the feature's branch in its home, the brief on the
feature's epic rewritten to match it, and the design's phase closed with the
spec's commit.
