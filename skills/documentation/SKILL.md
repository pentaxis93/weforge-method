---
name: documentation
description: Use when documentation is the object of an assessment, writing, improvement or maintenance assignment, independently or within a larger workflow, including READMEs, guides, reference, specifications, contributor or agent guidance, docstrings and comments, and when deciding where a document goes or whether it should exist.
---

# Documentation

Write so that readers can understand the subject, see why it matters and use it
well. Connect that gain to the project's purpose: what its product is for, whom
it serves and the craft standard its work answers to. Good documentation gives
unfamiliar facts a setting, shows their relationships and helps readers act with
confidence. Judge the explanation by that experience; technical accuracy, clear
prose, thoughtful selection and a useful order support it.

## Take the assignment

`/weforge-method.documentation [target or request]` improves documentation.
A copy installed on its own is invoked as `/documentation`.
`improve` makes that intent explicit; `assess` returns findings without editing
the assessed material. Explicit read-only prose also takes precedence. Without a
target, use the contextual selection or the current repository's authored
documentation. A composing workflow supplies its own scope and return condition.
New documentation and maintenance use the same writing practice.

Infer the audience, purpose and allowed changes from the request and the
project. Make routine editorial choices yourself, and ask when meaning or
intended scope is unresolved. Documentation work changes documentation;
changes to code or to normative meaning, commits and publication belong to the
work around it. In assessment, keep reports and checks that produce files
outside the assessed tree.

## Learn enough to explain it

Find out what the subject actually is before deciding how to present it. Read
the sources that establish its purpose and behavior: contracts,
implementation, callers, examples, tests and relevant decisions. Trace the
parts that bear on the reader's understanding. A file inventory tells you
where things are, not what they mean. Follow unfamiliar concepts until you can
explain the important relationships in your own words. Return to the sources
whenever writing reveals a gap; the work need not begin with an exhaustive
audit.

Form a short account of what exists, the problem it addresses, who can use it,
and the limits or distinctions that shape its use. Ground that account in the
sources rather than borrowing the current introduction. Distinguish a general
contract from a particular implementation, an existing capability from an
ambition, and a project's provenance from a dependency. Keep uncertain claims
visible.

Trace which things depend on which others. Consider what would change about the
subject's behavior or requirements if a named consumer, host or implementation
were replaced. Use that reasoning to establish the subject's own boundary and
the context its reader needs. A relationship can be true without belonging in
the explanation: include it when it helps the reader understand, choose or use
the subject. Repository location, sponsorship and first use do not by themselves
make a surrounding product part of the subject's definition.

Read the existing documentation critically against that understanding. Choose
a title and opening that identify the subject at its own level: a reusable
contract or component should be intelligible apart from the product that first
needed it. Carry that boundary through the terminology, examples and reading
path; adding an independence disclaimer does not repair a presentation
organized around a consumer. When product-specific behavior is the subject,
explain that dependency. Authoritative sources settle facts and requirements;
inherited branding, wording and order need their own justification. Preserve
established meaning while choosing a presentation that serves the reader. When
a particular name or presentation is explicitly owner-controlled, honor that
constraint and surface the conflict; repetition in existing prose is not
evidence of such a decision.

For a repository-wide assignment, survey the authored documentation and its
reader paths before choosing the depth each part needs. Include documentation
in source. Give each part the depth it needs, keep a narrow request narrow,
and report consequential material left unexamined.

## Build the reader's understanding

Start from what the intended reader knows and wants to find out. Technical
experience does not imply familiarity with this project. Every reader needs
explicit context, trustworthy distinctions and a way to find detail.

For an introduction, establish a recognizable need and explain what the
project provides before asking the reader to learn its machinery. Give enough
substance to judge relevance: a concrete use, an example of the result, or a
clear explanation of what becomes possible. Let those facts convey the value.
A slogan or a list of components cannot do that work. A link to a guide should
offer a next step after the introduction has fulfilled its own purpose.

Choose an order in which each part builds on something the reader understands.
Explain a mechanism through the situation that calls for it and the
consequence it produces. Introduce a term when naming an idea helps the reader
think or act; connect it to the idea before relying on it. Keep qualifications
beside the claims they limit. Include reasons, tradeoffs and examples where
they make the subject intelligible, rather than cutting them to make the page
look shorter.

The form follows the task. A tutorial builds confidence through an observable
result; a task guide gives a usable path and the choices along it. Reference
helps readers locate exact behavior. Explanation develops reasons and
relationships. Contributor guidance makes responsibilities and handoffs
usable. A docstring or comment supplies the contract or non-obvious reason a
caller or maintainer needs. These purposes can coexist when the reading path
remains clear; they do not prescribe a universal page tree.

### Example: establish what the reader can use

Suppose Harbor indexes downloaded equipment manuals for offline search. Beacon,
a field-service application, includes it, but other applications can use it too.
The reader is a developer considering offline manual search for an application.

> # Beacon search
>
> Harbor is the search backbone of the Beacon ecosystem, enabling local corpus
> indexing and disconnected retrieval.

The sentence names mechanisms and an ecosystem without establishing their use.
The same facts can give a newcomer a much firmer starting point:

> # Harbor: offline search for manuals
>
> Field technicians often need equipment manuals where there is no network
> connection. Harbor lets an application search manuals stored on the device.
> It builds a local search index from downloaded documents and answers queries
> without contacting a server.

The title names the reusable component and its purpose. The explanation connects
the need, capability and mechanism. Beacon's use of Harbor is true, but this
reader does not need it to understand the capability. A guide to integrating
Harbor with Beacon would need that relationship and its concrete consequences.
The introduction promises only the capability supplied in the example; claims
about speed or supported file formats would need evidence.

## Place each document and keep it current

Readers find a project's documentation by where it sits. By default, put each
document where its reader will look:

- The repository root holds what a visitor meets first. `README.md` says what
  the project is, whom it serves, how to start and where the rest of the
  documentation is. `AGENTS.md` holds guidance for agents. `CONTRIBUTING.md`
  exists when the project takes contributions from outside.
- `docs/` holds documentation a reader would look for: guides, explanation and
  reference, including maintained specifications such as a protocol
  specification, an API contract or a schema. While there are few documents
  they sit directly in `docs/`.
- A project that records architecture decisions keeps them in `docs/adr/`.
- A component's README sits in the component's directory and documents that
  component.
- Source carries docstrings and comments.

Other maintained material sits where its own convention places it, such as a
changelog at the root. A feature's own working files, such as notes, progress
logs and evidence of past runs, serve the work while it is under way and are not
part of the delivered tree. The feature writes what its readers need into the
code, comments and documentation it delivers, each reason beside the step or
code it explains. Evidence a lasting claim rests on, such as a trial record or
an observed result, stays beside the claim.

Keep the smallest set of documents that serves the project's readers; a document
earns its place by a reader who needs it. Change documentation in the same
change as the code or decision it describes. Correct a document that still
serves a reader when part of it stops being true. Delete a document whose
purpose has ended or that another document already covers. A stale document is
worse than none, because a reader, and an agent above all, has no cue to doubt
it. Keep decision records as history: mark a superseded record as superseded
and link the record that replaces it.

A flat `docs/` serves while readers can find what they need from the file
names. When the names no longer guide readers, group documents by the
reader's need, as the [larger layout](references/larger-layout.md) describes.

## Write connected, concrete prose

Use the language you would use to explain the subject to a capable colleague
who lacks your project context. Name the thing that acts and what it does.
Prefer specific verbs and familiar words; retain precise technical terms where
they earn their place. Be direct and approachable without promotion, forced
informality or claims that a task is easy.

Use American English spelling in public text across the operator's projects,
including WeForge. The shared convention gives readers consistent spelling in
documents, READMEs, sites and program messages. Each project sets its own
register. Correct spelling in existing text that your patch touches. A patch
may also consist entirely of spelling corrections, so readers can get a fix as
soon as someone spots the error. Sequence spelling fixes around active patches
that touch the same text as you would any overlapping changes. See
weforge-commons ADR 0037 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0037-the-operator-s-public-text-is-in-american-english.md`).

Let a paragraph develop an idea. Give its sentences a logical relationship: a
reason, consequence, example, qualification or next step. A sequence of
individually correct assertions may still leave that relationship unstated.
Read for flow and rhythm as well as sentence correctness; repeated starts,
dense noun phrases and abrupt topic changes often signal an explanation that
needs rebuilding.

Use headings that tell readers what they will find. Use lists for steps or
parallel items and tables for comparisons; preserve prose where the connection
between ideas needs development. Choose examples that explain a real mechanism
or decision, introduce what they show, and make their limits clear. Code,
commands and diagrams should contribute to the explanation, not interrupt it
with unexplained machinery.

### Example: put a consequence beside the decision

Suppose an export command replaces an existing destination file. The instruction
below makes the reader discover that consequence after the action:

> Run `ledger export --output report.csv`. The command writes the report.
> Existing files are overwritten, so choose another name if necessary.

Reorder the instruction around the reader's decision:

> Choose an output path. The export replaces any file already at that path,
> so use a new filename to keep an earlier report. For example:
>
> `ledger export --output september-report.csv`
>
> When the export finishes, the CSV file contains the report.

The explanation supplies the consequence before the command and describes the
result. An actual guide would verify that behavior and add the working
directory, prerequisites or recovery information its reader needs.

Regenerate each affected section as a whole for a reader who knows nothing of
its history. State the current design directly and positively, giving each
detail the weight the subject deserves. Apply this to working documents as
well as delivered prose. Preserve useful reasoning, examples and deliberate
structure; carry supported rationale and consequential limits where readers
need them. Choose examples that express the product's culture and craft
standard. Remove authoring residue, obsolete process material and stale
references within scope. Judge continuing use by what helps readers understand
or decide.

## Protect meaning and check the result

Before editing, identify the revision and pre-existing changes, the source that
owns the material, and any governing constraints. Check version declarations,
release rules, manifests and snapshots for pinned or frozen bytes, including
explanatory text. Route generated and vendored changes to their owning source.

For normative material, establish the existing meaning before clarifying it.
Check boundary cases, missing inputs, both outcomes of conditions, distinct
senses of a term and precedence between rules. Read modal language in context;
apply BCP 14 keywords only where that convention is declared. Choosing
unresolved behavior or changing an obligation amends the contract, which is
its owner's decision, and changing pinned bytes goes through the owning
release procedure even when the meaning stays the same. Where the assignment
does not cover such a change, leave the dependent material intact, return the
specific decision or release action, and finish the independent improvements.
These constraints follow the text wherever it moves.

Read the whole document from its intended entry point. Judge what the page
itself explains for its reader and how that serves the project's purpose. Does
the opening establish relevance? Do the parts build a coherent understanding?
Can the reader make the intended choice or reach and interpret the result?
Assess the subject's identity and dependencies as the name, framing and
examples present them. Use the text itself, with only the reader's expected
prior knowledge.

Support that judgment by verifying consequential claims against authoritative
sources and observed behavior. Preserve governing contracts when
implementation differs. Inspect the diff for lost reasons, unsupported
promises, changed normative force and accidental executable effects. Check
relevant examples, links and commands in the documented environment,
investigating snapshot expectations and recording actual results and
unverified claims. Keep checks local and reversible; a check with external,
credentialed, costly or irreversible effects runs only when the assignment
includes it.

When a consequential uncertainty warrants a fresh-reader trial and
participants are available, give an unfamiliar reader the task, entry point,
expected prior knowledge and execution bounds. Withhold the route, expected
answer and authoring notes. Observe their explanation, choices, actions and
confusion, then compare those results with technical sources. Retain the task,
material revision and observations, including where outside knowledge or
assistance filled a gap. Repair demonstrated obstacles. Record who the reader
was, since a trial shows usability for readers like them; the author's own
walkthrough cannot stand in for a fresh reader.

## Return the outcome

Lead with how well the documentation now serves its reader, what changed, and
what consequential problems remain. In assessment, explain the reader effect
of each finding with a passage or omission, a verified location and a useful
remedy. Identify whether documentation, implementation, contract or release
owns it. Distinguish established defects, uncertainties and preferences; state
dispositions rather than implying that returning a finding resolved it.

Keep the report proportionate to the assignment. Support conclusions with the
relevant revision, diff, source comparisons, check results and reader
observations when applicable, drawn from existing tool results and ordinary
review discussion. Name consequential limits, unverified claims and work left
to an owner, and report progress against the whole assignment.

## Source basis and attribution

The guidance uses independently worded judgments informed by
[Diataxis](https://diataxis.fr/start-here/) (Daniele Procida; purpose
distinctions) and [quality](https://diataxis.fr/quality/),
[Google's audience guidance](https://developers.google.com/tech-writing/one/audience),
[documentation best practices](https://google.github.io/styleguide/docguide/best_practices.html),
[voice and tone](https://developers.google.com/style/tone) and
[comment review](https://google.github.io/eng-practices/review/reviewer/looking-for.html#comments),
[PEP 257](https://peps.python.org/pep-0257/),
[RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.html) and
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html),
[rustdoc testing](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html),
and
[Write the Docs on reader testing](https://www.writethedocs.org/blog/newsletter-december-2016/).
No text is copied from Diataxis (CC BY-SA) or Write the Docs (CC BY-NC-SA).

Checks for temporal residue, expected command output and definitions before
use are paraphrased adaptations from Matthew Blode's
[docs-writing](https://github.com/mblode/agent-skills/tree/e64f58dd4a611c151f0e2f7b584e46ef8ceb408c/skills/docs-writing),
revision `e64f58dd4a611c151f0e2f7b584e46ef8ceb408c`. Its MIT notice is
retained below for those adaptations; it does not relicense the cited
background sources.

> Copyright (c) 2026 Matthew Blode
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.
