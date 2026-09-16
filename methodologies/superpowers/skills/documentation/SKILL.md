---
name: documentation
description: Use when assessing, writing, improving or maintaining repository documentation, including READMEs, guides, reference, specifications, contributor or agent instructions, docstrings and comments, or when readers cannot understand, find or follow it.
---

# Documentation

Make documentation support the reader's or maintainer's task. Judge meaning
against technical evidence and usefulness in context.

## Establish the assignment

Infer from the request and repository: **mode, selected material, reader or
maintainer tasks, allowed changes, available technical sources, and return
condition**. These are information needs, not a required input schema. Reuse
supplied decisions. Ask only about unresolved choices affecting meaning,
authority or scope; make routine editorial choices autonomously.

| Mode | Work and boundary |
|---|---|
| Assessment | Inspect and return findings. Leave assessed material unchanged; return the report or write it outside the assessed tree. Run checks that create artifacts in a disposable copy or external workspace. |
| Improvement | Assess, change within the allowed scope, verify, and retain a reviewable diff. Return consequential findings whose remedies belong outside the assignment. |

New documentation is improvement: assess the task and sources before drafting.
Maintenance is repeated use on later changes.
Neither mode independently authorizes product changes, commits or publication.

Identify the revision or snapshot and existing changes; preserve unrelated work.
Read applicable instructions, source ownership, release constraints and document
relationships. Identify generated or vendored material and its owning source.
Survey the selection, recording close reading, survey, omissions and unavailable
material. Keep coverage bounded by the assignment; location inside source is
never a categorical exclusion.

## Judge by purpose

Follow the task through entry points, links and prerequisites. Find missing
knowledge, confusing terminology and dead ends; explain unfamiliar terms before
use. Apply relevant prompts below, including multiple purposes within one document.
They are not a compulsory scorecard or prescribed page tree.

| Purpose | Questions that matter |
|---|---|
| Orientation / README | Can the reader explain the problem, what the project provides, who it serves, its relationship to other projects and where to go next? |
| Tutorial / guide | Can the reader reach an observable result from stated prerequisites? Tutorials need a learnable sequence; task guides need applicable steps, choices and recovery. Supply working directory, environment, commands, expected output and meaningful waiting times. |
| Reference | Can readers locate precise inputs, defaults, outputs, errors, constraints and version applicability across the supported surface? |
| Explanation / rationale | Can maintainers understand the model, reasons, tradeoffs and constraints well enough to change it? Distinguish facts, decisions and historical evidence. |
| Normative specification | Can independent implementers determine the same behavior, including boundary cases? Apply **Protect normative meaning and release identity** below. |
| Contributor / agent guidance | Can newcomers or fresh agents determine scope, prerequisites, executable steps, authority, checks, handoffs and stopping conditions? Verify commands and paths; distinguish rules from examples and observations. Find conflicts, obsolete process and duplicated authority; preserve owner constraints and their maintained sources. |
| Docstrings / comments | Read implementation and callers. Explain needed behavior, inputs, returns, exceptions, side effects and preconditions. Check promises and examples against behavior. Comments should explain non-obvious reasons, invariants, ordering or workarounds; explain mechanics where code alone is insufficient. Follow the language's conventions. |

Before moving, splitting or deleting material, find its rationale in documents,
consumers and relevant history. Preserve deliberate reading sequences, useful
explanations, normative standing, stable anchors and owner-controlled entry points.
Mixed purposes or duplicated context alone are not defects. Structural change
needs a demonstrated task obstacle; preserve context at the point of use.

## Verify claims and relevance

Trace consequential claims to authoritative specifications, implementation and
callers, tests or command results at the relevant version. Agreement among prose
pages is not technical verification. Distinguish required from observed behavior;
an implementation discrepancy does not authorize rewriting its contract.

Execute applicable examples and commands in the documented setup, including
relevant success and failure paths. Record commands, environment, exit status and
output; distinguish measured runtime from a portable promise. Run relevant existing
link, build, doctest or other checks. Missing dependencies or sources limit the
affected claim: name what remains unverified and continue independent work.
Never invent a successful run or technical correctness.

Sweep selected prose **and source documentation** for process IDs such as
“task 7,” unexplained conversational references, dated change narration, promises
of later work, “currently … later,” reactive negation and answers to unasked
questions. Does the passage help this reader understand, act, verify or maintain?
Preserve meaningful boundaries, limitations, migration guidance and history needed
for decisions or recovery. Replace residue that only makes sense to the authors;
a word match alone is not a finding. Prefer concrete explanation and useful
transitions; do not cut useful reasoning to meet a word quota.

## Protect normative meaning and release identity

Before proposing edits to normative material, inspect version declarations,
digest manifests, profiles and release rules. Identify all pinned bytes affected,
including nominally explanatory text inside a pinned file. A semantic clarification
can still require a new release identity.

Check outcomes for false as well as true predicate branches, missing inputs and
boundary cases. Trace precedence between general and specific rules. Resolve a
term's distinct senses or expose the ambiguity. Compare requirements, rationale,
fixtures and implementation without assuming any one example exhausts the rule.
Different traceability granularity is not itself a contradiction. Read modal verbs
in context: possibility and obligation differ. Apply RFC 2119/BCP 14 keyword
semantics only where the text declares that convention; do not impose it or
capitalize ordinary language as a stylistic repair.

Classify each proposed remedy:

- **Clarification:** existing authoritative meaning is established and the edit
  expresses it more clearly. State the evidence that meaning is preserved.
- **Amendment:** the edit chooses unresolved behavior, changes precedence,
  obligation or normative standing, or cannot be shown to preserve meaning.
  Stop that edit and return the specific decision to the specification or protocol
  owner. Continue independent authorized editorial work.
- **Release effect:** any changed pinned bytes need the owning release procedure,
  even for a clarification. Without an assignment covering that procedure, leave
  those bytes untouched and return the remedy to the release owner. Do not silently
  regenerate pins or move the text elsewhere to bypass the constraint.

For example, a guide promises exit 4 but a command returns 2. Trace the contract:
qualifying an unpinned guide may be in scope; changing behavior belongs to code,
changing requirements to specification, and touching pinned wording also to
release. A guide edit may mitigate the discrepancy without resolving it.

## Improve and verify the result

In improvement mode, retain findings before editing and prioritize consequences
for the named tasks. Make supported changes within scope, preserving technical
meaning, useful structure and attribution. Review the actual diff for unsupported
claims, lost rationale, changed normative force and accidental executable changes.
For source documentation, check whether docstrings or examples also have runtime
or test effects. Recheck changed links, commands and affected behavior. Keep the
before/after artifacts available for review, including newly created files.

### Fresh-reader test

For consequential changes to understanding, navigation or a runnable journey,
use a fresh reader when the assignment and available participants allow it:

1. Give a reader unfamiliar with the authoring context a concrete task, the entry
   point, expected prior knowledge and the resources an actual reader would have.
   Withhold authoring notes, findings, proposed answers and coaching. State whether
   the reader is a person or an agent in a fresh context.
2. Observe the reading path, explanations, choices, commands, results and points
   of confusion or intervention. Retain the task, material revision and observations;
   a reader's claim of success is insufficient.
3. Independently compare the explanation and produced artifacts with technical
   sources and the intended task outcome. Distinguish completion through the docs
   from success obtained through outside knowledge or assistance. Repair in-scope
   obstacles and repeat affected tasks when needed.

This supplies bounded evidence for that reader, task, revision and environment.
An agent may fill gaps from prior knowledge; its success does not establish human
usability, all-reader comprehension or excellence across untested purposes. If a
fresh test is unavailable or outside the assignment, report that limit. An author's
own walkthrough may help but is not a fresh-reader test. Passing tools likewise
establish only the properties they check.

## Return findings and disposition

Return a proportionate report, in the caller's existing format where suitable:

- **Basis and coverage:** inspected revision and pre-existing changes; candidate
  diff or before/after artifacts for improvement; named tasks; material inspected,
  depth, omissions and unavailable sources.
- **Findings:** source location (file and line or stable section), affected task,
  supporting evidence, consequence, remedy and remedy owner: documentation, code,
  specification or protocol, or release. Name the concrete owning artifact or
  role when known; expose unresolved ownership. Separate demonstrated defects
  from uncertainties and optional preferences.
- **Dispositions and changes:** account for every consequential finding as fixed
  with evidence, retained with rationale, deferred with reason, or returned to an
  owner with the needed decision/action. State changes made, or none in assessment.
  Returning a finding does not mean its owner accepted or resolved it.
- **Verification and limits:** commands/results, source comparisons, reader-test
  evidence and checks not run or unavailable. State whether the return condition
  is met and how unresolved findings affect it; avoid a blanket “documentation
  complete” when consequential gaps remain.

Calibrate priority by task consequence: blocked or incorrect action warrants more
urgency than recoverable confusion; a stylistic preference is not a critical defect.
State the actual consequence instead of assigning severity from a rule category.
When composed in a larger workflow, return to its assignment; the owning workflow
retains responsibility for resolving or disclosing findings and overall completion.

## Source basis and attribution

The guidance uses independently worded judgments informed by
[Diataxis](https://diataxis.fr/start-here/) (Daniele Procida; purpose distinctions),
[Google's audience guidance](https://developers.google.com/tech-writing/one/audience)
and [comment review](https://google.github.io/eng-practices/review/reviewer/looking-for.html#comments),
[PEP 257](https://peps.python.org/pep-0257/),
[RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.html) and
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html),
[rustdoc testing](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html),
and [Write the Docs on reader testing](https://www.writethedocs.org/blog/newsletter-december-2016/).
These are background sources, not required dependencies. No text is copied from
Diataxis (CC BY-SA) or Write the Docs (CC BY-NC-SA).

Checks for process/temporal residue, command output and runtime, and definitions
before use are paraphrased adaptations from Matthew Blode's
[docs-writing](https://github.com/mblode/agent-skills/tree/e64f58dd4a611c151f0e2f7b584e46ef8ceb408c/skills/docs-writing),
revision `e64f58dd4a611c151f0e2f7b584e46ef8ceb408c`. Its MIT notice is retained
below for those adaptations; it does not relicense the cited background sources.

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
