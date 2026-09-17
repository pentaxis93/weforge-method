---
name: documentation
description: Use when documentation is the object of an assessment, writing, improvement or maintenance assignment, independently or within a larger workflow, including READMEs, guides, reference, specifications, contributor or agent guidance, docstrings and comments.
---

# Documentation

Help readers understand what matters and accomplish what they came to do. Judge
explanation, organization and prose together, using technical evidence to support
that judgment. Accurate statements alone do not make a useful document. For
incidental edits during other work, apply the guidance and checks their
consequences warrant.

## Invoke and establish the assignment

| Codex | Claude Code | Behavior |
|---|---|---|
| `$documentation [target or request]` | `/documentation [target or request]` | Improve documentation |
| `$documentation improve [target or request]` | `/documentation improve [target or request]` | Explicit improvement |
| `$documentation assess [target or request]` | `/documentation assess [target or request]` | Return findings without editing assessed material |

The brackets indicate optional text, not literal syntax. With no target, use the
material already selected in context; otherwise select authored documentation in
the current repository. The remaining request can describe audience, scope,
constraints and desired outcome in ordinary language. No assignment form or
executable parser is required. For example, `$documentation README.md for people
deciding whether this project solves their problem` requests improvement;
`/documentation assess` assesses the contextual selection or repository default.

Improvement is the default. Explicit read-only instructions take precedence,
including callers that request “assessment mode” in prose. Assessment leaves the
assessed material unchanged: return findings in the response or outside the
assessed tree, and run artifact-producing checks in a disposable copy or external
workspace. Improvement assesses, edits within scope, verifies and retains a
reviewable diff. New documentation is improvement; maintenance is repeated use.
Invocation authorizes documentation changes within scope, not executable behavior
changes, normative amendments, commits or publication by itself. A composing
workflow's scope, authority and return condition remain binding.

Infer the selected material, reader or maintainer needs and likely prior knowledge,
allowed changes, technical sources, and what to deliver and when to stop from the
request and repository. Reuse supplied decisions and make routine editorial
choices autonomously. Ask only about unresolved meaning, authority or scope;
complete independent work while returning the specific dependent decision.

Identify the revision or snapshot and existing changes; preserve unrelated work.
Read applicable instructions and document relationships. Content and authority
constraints govern additions as well as revisions; return conflicting remedies to
the document owner. Route generated or vendored edits to their owning source.
Before proposing any edit, inspect version declarations, digest manifests, profiles,
snapshot tests and release rules for pinned or frozen bytes, including explanatory
text. Apply the release handling below regardless of purpose; investigate test
expectations rather than blindly updating snapshots.
Survey the selection: record what was read closely, surveyed, omitted or unavailable.
Keep coverage within the assignment; location inside source never excludes it.

## Establish the reader's need

Identify what the reader needs to understand, decide or accomplish, and what they
can reasonably be expected to know already. For introductory material, first ask
whether the reader can judge relevance: what problem exists, what this project
provides, whom it serves and why it might matter to them. Do not assume they have
already chosen to adopt it or begin an implementation journey.

Follow the relevant entry points, links and prerequisites. Examine the explanation,
information order, terminology, examples, navigation and prose as a whole. Where
does the reader have to infer a connection, remember an unexplained term, search
for context or work through detail before knowing why it matters? Support each
finding with a passage or omission and a concrete reader consequence: unnecessary
effort, a mistaken understanding, inability to judge relevance or a blocked task.
Distinguish these defects from optional stylistic preferences.

Use the purpose-specific questions below where they help, including multiple
purposes within one document. They are prompts for judgment, not a compulsory
scorecard or prescribed page tree.

| Purpose | Questions that matter |
|---|---|
| Orientation / README | Can a newcomer judge whether the project is relevant, explain the problem and what it currently provides, understand whom it serves and its relationship to other projects, and choose where to go next? |
| Tutorial / guide | Can the reader reach an observable result from stated prerequisites? Is a tutorial's sequence learnable, a task guide's path actionable? Does the reader have needed choices, recovery, working directory, environment, commands, expected output and waiting times? |
| Reference | Can readers locate precise inputs, defaults, outputs, errors, constraints and version applicability across the supported surface? |
| Explanation / rationale | Can maintainers understand the model, reasons, tradeoffs and constraints well enough to change it? Distinguish facts, decisions and historical evidence. |
| Normative specification | Can independent implementers determine the same behavior, including boundary cases? Apply **Protect normative meaning and release identity** below. |
| Contributor / agent guidance | Can newcomers or fresh agents determine scope, prerequisites, executable steps, authority, checks, handoffs and stopping conditions? Verify commands and paths; distinguish rules from examples and observations. Find conflicts, obsolete process and duplicated authority; preserve owner constraints and their maintained sources. |
| Docstrings / comments | Against implementation and callers, does a caller learn needed behavior, inputs, returns, exceptions, side effects and preconditions? Are promises and examples accurate? Do comments supply non-obvious reasons, invariants, ordering or workarounds, or mechanics the code alone cannot explain? Are language conventions followed? |

## Write a coherent explanation

Favor concrete explanations that connect ideas: show what something is, why it
matters and how it works at the depth this reader needs. Introduce terms before
relying on them. Use informative headings that help readers locate answers and
examples that make a mechanism, choice or consequence intelligible. Explain what
an example demonstrates and any limits on applying it. Distinguish existing
capabilities from intended or possible future work.

Put details where readers need them. Establish purpose and the relevant model
before asking a newcomer to absorb machinery; keep prerequisites and consequences
beside the action or decision they inform. Develop connected reasoning rather
than a sequence of unsupported assertions. Preserve worthwhile complexity,
rationale and qualifications. Choose depth and structure for the material: no
universal page template, length quota or vocabulary blacklist establishes quality.

Before moving, splitting or deleting material, find its rationale in documents,
consumers and relevant history. Preserve deliberate reading sequences, useful
explanations, normative standing, stable anchors and owner-controlled entry points.
Mixed purposes or duplicated context alone are not defects. Structural change
needs a demonstrated reader obstacle; preserve context at the point of use.

## Verify claims and relevance

Select checks for consequential claims and changes in this assignment. Use them
to test the explanation and proposed remedies; a large check inventory cannot
substitute for editorial judgment. Trace consequential claims to authoritative
specifications, implementation and callers, tests or command results at the
relevant version. Agreement among prose
pages is not technical verification. Distinguish required from observed behavior;
an implementation discrepancy does not authorize rewriting its contract.

Check command effects before execution, including failure tests. Keep effects local
and reversible, using disposable environments where useful. External, irreversible,
costly or credentialed effects require assignment authorization; otherwise leave
those commands unexecuted and affected claims unverified. Apply this bound to
fresh readers too.
Run the examples, success/failure paths and existing checks needed to support the
affected claims in the documented setup. Record commands, environment, exit status
and output; measured runtime is not a portable promise. Missing dependencies or sources limit the affected claim;
name it and continue independent work. Never invent correctness or a successful run.

Sweep selected prose **and source documentation** for process labels (“phase two”),
conversation references (“as agreed in chat”), stale status, future-work promises,
denials aimed at an earlier discussion and answers to questions readers would not
ask. Does the passage help this reader understand, act, verify or maintain?
Preserve meaningful boundaries, limitations, migration guidance and history needed
for decisions or recovery. Replace residue that only makes sense to the authors;
a word match alone is not a finding. Prefer concrete explanation and useful
transitions; do not cut useful reasoning to meet a word quota.

## Protect normative meaning and release identity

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

For example, a guide promises an export preview leaves the destination untouched,
but it creates files. Trace the contract: qualifying an unpinned guide may be in
scope; changing behavior belongs to code, requirements to specification, and pinned
wording also to release. A guide edit may mitigate the defect without resolving it.

## Improve and verify the result

In improvement mode, retain consequential findings before editing and prioritize
their reader effects. When isolated edits cannot repair the explanation, revise
the organization and reasoning together within the assignment's authority.
Preserve meaning, deliberate structure and attribution; a substantial repair may
require rewriting a section or document, not merely polishing its sentences.

Read the resulting document as a whole, from its intended entry point. Check that
the opening establishes relevance, each part builds on what the reader knows,
examples and detail serve its purpose, and the reader can reach the intended
understanding, choice or result. Review the diff for unsupported claims, lost
rationale, altered normative force and accidental behavior changes, including
docstring or example runtime/test effects. Recheck affected links, commands and
behavior. Retain before/after artifacts, including new files.

### Fresh-reader test

When a reader trial would answer a consequential uncertainty and the assignment
and available participants allow it, test the relevant understanding, choice or
action. A trial of an introduction may ask a reader to explain relevance and
choose a next step; it need not become an implementation exercise.

1. Give a reader unfamiliar with the authoring context a concrete task, a realistic
   entry point, expected prior knowledge, resources and execution bounds. Withhold
   the reading route, expected answer, authoring notes, findings and coaching.
   State whether this is a person or an agent in a fresh context.
2. Observe the reading path, explanations, choices, commands where relevant,
   results and points of confusion or intervention. Retain the task, material
   revision and observations; a reader's claim of success is insufficient.
3. Independently compare the explanation and produced artifacts with technical
   sources and the intended task outcome. Distinguish completion through the docs
   from success obtained through outside knowledge or assistance. Repair in-scope
   obstacles and repeat affected tasks when needed.

Evidence is bounded to that reader, task, revision and environment. Agents may fill
gaps from prior knowledge; success proves neither human usability nor excellence
across readers or purposes. Report unavailable or out-of-scope trials. An author's
walkthrough is not a fresh-reader test. Tools establish only properties they check.

## Return findings and disposition

Lead with the judgment and outcome. In assessment, state how well the material
serves its reader and the consequential findings that explain that judgment. In
improvement, state what changed and how it helps the reader, then identify any
remaining consequential findings. Do not bury this conclusion under an inventory
of files or checks. Use the caller's existing report format where suitable.

Substantiate the conclusion proportionately:

- **Findings:** source location (file and line or stable section), affected task,
  supporting evidence, consequence, remedy and remedy owner: documentation, code,
  specification or protocol, or release. Name the concrete owning artifact or
  role when known; expose unresolved ownership. For normative or pinned material,
  include remedy classification and evidence. Separate defects, uncertainties and
  optional preferences.
  Take locations from each cited file's own numbering, not concatenated output,
  and spot-check them before returning.
- **Dispositions and changes:** account for every consequential finding as fixed
  with evidence, retained with rationale, deferred with reason, or returned to an
  owner with the needed decision/action. State changes made, or none in assessment.
  Returning a finding does not mean its owner accepted or resolved it.
- **Basis and coverage:** inspected revision and pre-existing changes; candidate
  diff or before/after artifacts for improvement; reader needs; material inspected,
  depth, omissions and unavailable sources. Describe the residue sweep, its
  material and results, or state that it was not performed.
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
[Diataxis](https://diataxis.fr/start-here/) (Daniele Procida; purpose distinctions)
and [quality](https://diataxis.fr/quality/),
[Google's audience guidance](https://developers.google.com/tech-writing/one/audience),
[voice and tone](https://developers.google.com/style/tone)
and [comment review](https://google.github.io/eng-practices/review/reviewer/looking-for.html#comments),
[PEP 257](https://peps.python.org/pep-0257/),
[RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.html) and
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html),
[rustdoc testing](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html),
and [Write the Docs on reader testing](https://www.writethedocs.org/blog/newsletter-december-2016/).
These are background sources, not required dependencies. No text is copied from
Diataxis (CC BY-SA) or Write the Docs (CC BY-NC-SA).

Checks for temporal residue, expected command output and definitions before use
are paraphrased adaptations from Matthew Blode's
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
