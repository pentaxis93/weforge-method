# Import provenance

Imported and adapted from `pentaxis93-babbie-ops`, Radicle repository
`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`, revision
`8ab5f303a1d0500f8adaf68de2f217141de00b29` (2026-09-14).

Original paths: `recipes/orca/skills/orchestrate`, `recipes/orca/skills/reshape`,
`recipes/orca/skills/converge`, and `docs/orchestration-superpowers.md`.
Authorship recorded by the source history: pentaxis93 <git@pentaxis93.dev>.
The source repository retains its complete existing history. This is a
straightforward import, not a reconstruction of that history or a new claim
about historical review coverage.

The skills and runner/editing/Radicle references retain their useful procedures.
Host paths and operational requirements now belong to the consumer; current
policy is documented here. Dated evaluation evidence is retained in
[assessment.md](references/assessment.md) with its limits. It describes earlier
versions; it is not verification of the current integration.

Upstream [Superpowers](https://github.com/obra/superpowers) is independently
installed, remains canonical, and is not vendored or modified by this import.
The original assessment used installed Superpowers 6.3.0.

## Documentation skill

The portable [documentation skill](skills/documentation/SKILL.md) is new authoring
for the externally owned WeForge Work objective DOC-1 (2026-09-16). It synthesizes
task-based assessment, scoped improvement and evidence-based editorial judgment;
it is not an unchanged import of a candidate skill. The accepted design and
comparative research are owned by `weforge-work`, respectively
`docs/superpowers/specs/2026-09-16-documentation-capability-design.md` and
`docs/superpowers/evidence/DOC-1/task1/research.md`; the adjudicated comparison is
`docs/superpowers/evidence/DOC-1/task1/comparison.md`. These establish the source
basis and observed gaps, not successful behavioral qualification of this new skill.
They are authoring evidence, not portable installation dependencies.

The existing reshape maintained-explanation guidance and consumer/rationale
tracing informed preservation and scope judgment. Three short checks are
paraphrased adaptations from
[mblode/agent-skills docs-writing](https://github.com/mblode/agent-skills/tree/e64f58dd4a611c151f0e2f7b584e46ef8ceb408c/skills/docs-writing),
revision `e64f58dd4a611c151f0e2f7b584e46ef8ceb408c`: temporal residue,
expected command output, and definitions before use. Copyright
(c) 2026 Matthew Blode; MIT. Copies or substantial portions must retain the
copyright and permission notice. The complete MIT notice is retained in the
skill itself so recursive installation, including standalone installation,
preserves it. Waiting-time guidance and the broader process/conversational residue
sweep synthesize Task 1 findings. No Plone skill text or templates were reused.

Background sources were researched on 2026-09-16. The skill cites them beside its
attribution and uses independently worded guidance:

- Daniele Procida's [Diataxis purpose distinctions](https://diataxis.fr/start-here/)
  and [quality discussion](https://diataxis.fr/quality/), CC BY-SA 4.0: inform
  purpose-sensitive judgment, without copying text, analogies or page templates.
- Google's [audience guidance](https://developers.google.com/tech-writing/one/audience)
  and [voice and tone](https://developers.google.com/style/tone), CC BY 4.0, and
  [engineering comment review](https://google.github.io/eng-practices/review/reviewer/looking-for.html#comments),
  CC BY 3.0: inform reader knowledge and useful rationale in source. The skill
  paraphrases these ideas with attribution and applies contextual judgment rather
  than importing a house style.
- [PEP 257](https://peps.python.org/pep-0257/), public domain: informs docstring
  contract content; language-specific formatting is left to repository conventions.
- [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119.html) and
  [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174.html): referenced for declared
  normative keyword semantics; no RFC text or boilerplate is copied.
- [Rustdoc documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html):
  informs executable-example verification; no text or code is copied. The research
  did not confirm the page's license, so no license grant is inferred.
- [Write the Docs on usability testing](https://www.writethedocs.org/blog/newsletter-december-2016/),
  CC BY-NC-SA 4.0: informs observing reader tasks; no text is copied. The fresh-agent
  procedure and its evidence limits are new synthesis.

The Good Docs Project templates and Vale were researched but supply no copied
material or runtime dependency. Source licenses are not replaced by the MIT notice
for the mblode adaptations. Packaging checks do not establish skill effectiveness;
fresh-context trials and substantive review belong to DOC-1's acceptance evidence.
