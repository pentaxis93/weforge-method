# 10. The Superpowers integration consults a library skill when one is installed

Date: 2026-09-26

## Status

Proposed

## Context

Design work benefits from published books. Search alone cannot say what a book
is about or find where it treats a question phrased in other words. Consulting a
library belongs to Superpowers' design stages, brainstorming and planning, so
the integration's instructions say when to do it.

How a collection is consulted depends on the collection: its catalogue, its
search recipe and the form of its citations. A consulting skill and a
configuration format kept in this repository were rejected. WeForge Method would
ship and version a reader for a catalogue whose format the library's own
repository defines, and an environment would still write a file to point the one
at the other. The [design](../superpowers/specs/2026-09-30-plugin-install-design.md)
gives the reasoning in full.

## Decision

A reference library is a skill named `library` that an environment installs,
from whoever keeps the library. It takes a design question and returns passages
with citations. The skill belongs to the library it reads; WeForge Method's part
is the name and the point in design work where the skill is consulted.

The instructions' Design research answer applies when a session has a `library`
skill. A session without one continues without a library.

## Consequences

The skill's name is public API
([ADR 0002](0002-release-with-semantic-versioning.md)). Anyone can supply a
library by installing a skill of that name for their own collection, and a
library changes how it is read without a change here.
