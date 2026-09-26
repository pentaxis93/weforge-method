---
name: library
description: Use when brainstorming or planning a design that published books could inform (an architecture, pattern, technique, trade-off or discipline), to consult the configured reference library and cite what was read.
---

# Library

A reference library is a catalogue of books kept outside the project: a short
card per book, a generated table of contents per book, and the originals. This
skill turns a design question into passages read at the depth the question
needs, and cites them with what was actually read. It knows no collection of
its own; the environment names the catalogue.

## Find the catalogue

Read `~/.config/weforge/superpowers/library.toml`:

```toml
format_version = 1
catalogue = "~/.local/share/library/CATALOGUE.md"
```

`catalogue` names the catalogue's entry point, as an absolute path or a path
beginning `~/`. Replace a leading `~/` with `$HOME/` before using it in a shell,
because a quoted `~` does not expand.

- No file: say "No reference library is configured" and continue without one.
- A file that cannot be read, has a `format_version` other than 1 or keys other
  than exactly these two, or names a catalogue by any other kind of path or one
  that does not exist: report the problem to the caller and continue without
  the library.

## Consult

1. **Open the catalogue and follow its recipe.** Run its commands as it gives
   them, from the directory it names, and heed its notes on tool behavior; they
   decide whether a search can be trusted.
2. **State the need before opening any book:** one sentence naming the
   question, the form of answer it needs and the decision it serves. The form
   sets where to start, how much to read and when to stop:

   | Need | Start from | Read | Stop when |
   | --- | --- | --- | --- |
   | Definition or fact | Card vocabulary, a search of the tables of contents, a search of the originals | The defining passage and its surrounding paragraph | It can be stated in the author's terms, with a citation |
   | Technique | The table of contents, for the section | The whole section, with its preconditions, caveats, examples and linked subsections, plus the chapter's opening | It can be applied, and where it does not apply can be stated |
   | Decision or trade-off | Cards from two or more books | The relevant sections in each, noting where they agree and differ | The options and their conditions are clear, each supported by a passage |
   | Understanding the discipline | The card's scope and perspective | Framing material, then whole chapters, up to the whole book | The model is understood well enough to reason with, not only to quote |

   Depth escalates: when a quick lookup shows the idea is conditional or
   disputed, move up a row. Never answer a technique-level question from a
   definition-level reading.
3. **Read the original passage before relying on it.** A card or table of
   contents says where to read, never what the book says.
4. **Cite each passage and state the depth actually read.** Give the book's
   title, identifier, file and short checksum, the `member#fragment` with its
   heading, and the depth: for example "§Retries read in full", "definition
   only" or "chapters 1–3". Keep the author's advice apart from your own
   judgment.
5. **Report honestly when the library has nothing adequate.** Name the terms,
   synonyms and books searched, and say that nothing covered the question.
   Never stretch a nearby passage to fit.

## Discipline-level reading

Reading at the discipline level may be delegated to a worker at the `standard`
tier of the capability catalog, `~/.config/weforge/superpowers/agent-types.toml`,
launched as the instructions' Delegation answer describes. Its brief carries the
stated need, the catalogue path and the books or chapters to read. It returns a
synthesis in which every claim carries a citation and a depth statement.

## Handoffs

A spec, plan or brief that relies on the library carries the citations with
their depth statements, so a later agent can judge whether the evidence
suffices without repeating the reading.

## Corrections

A missing synonym, or a card line that misled, is a correction to the
catalogue, made where the catalogue says corrections are made. Never keep it as
separate notes. When you cannot make the correction, tell the caller what it is.
