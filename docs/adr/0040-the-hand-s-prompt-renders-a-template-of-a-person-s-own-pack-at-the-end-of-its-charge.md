# 40. The hand's prompt renders a template of a person's own pack at the end of its charge

Date: 2026-12-03

## Status

Proposed

Amends ADR [28](0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md).

## Context

A person's own pack reaches the Mayor's prompt and the liaison's by named
templates
([ADR 0028](0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md)
and
[ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md)),
and it reaches no hand. Brainstorms and plans run in hands, so what a person's
pack has to say about designing never reaches the session that designs.

A person may keep something of their own that a design should consult, such as
a collection of references the factory knows nothing of. Without a template,
they could tell a hand of it in two ways. Each charge's text could name it,
which works only while whoever writes the charge remembers to. A skill's
description could name it, which works only when the session chooses that
skill. Both were weighed and declined, because each leaves the consultation to
someone's recall at the moment it matters.

A general slot, for anything a pack wants every hand to read, was declined
too. The hand's prompt is held lean by its test, and every hand reads it, the
build's and the fix's among them. A name that says what the slot is for keeps
its meaning, and keeps a pack from filling every hand's prompt with text most
hands do not need.

## Decision

The hand's prompt renders the template `hand-design-research` at the end of
its charge, in the city and in every rig, when a pack the city imports defines
it. It renders the template as a paragraph of its own. Where no pack defines
it, the prompt renders nothing there and is byte for byte what it was before.

The factory names the place and interprets none of the text. What a hand
consults when it designs, when it does so, and what it records of it are the
pack's to say, in its own words.

The template's name, its place and that it renders nothing when undefined are
public interface under [ADR 0002](0002-release-with-semantic-versioning.md),
by ADR 0028's rules for its names: once released, the name keeps its meaning.
Adding it is a minor version.

## Consequences

A pack that defines the template is read by every hand, whatever its charge.
So the template says in its first words which charges it speaks to, and stays
short.

As ADR 0028 says of the Mayor's templates, one that does not parse is passed
over by Gas City: the hand's prompt renders without it, and nothing says so.
One that fails when rendered leaves the hand its prompt's unrendered template
text. The doctor check `mayor-prompt` renders the Mayor's prompt alone, so it
reports the first failure and not the second. So after changing the
template, the pack's owner renders a hand's prompt with
`gc prime --strict <rig>/weforge-method.hand` and reads its stderr. Where the
city pins the pack, they do so before the pin moves; a pack imported by a
local path reaches the next hand that starts.

The prompt's bound in `tests/hand.rs` allows the slot's four lines, and the
test holds the slot's exact text and its place.
