# 73. The pack does not register a GitHub App

Date: 2026-12-27

## Status

Proposed

## Context

A factory that works on GitHub acts as a GitHub App of its owner's. The pack
registered that App: a program took a manifest through a page on weforge.build,
exchanged GitHub's code for the key, waited for the installation and wrote the
settings, going on from wherever a run stopped. An App is registered once. The
owner of this factory, whose App is registered, saw one lasting need, a new key
where the old one is lost or the machine is set up again, and decided on
2026-12-27 that the rest goes.

A program of the pack for that step alone was rejected. Putting a file in one
machine's place and running the minter is that machine's business, and a few
lines in its own repository.

## Decision

The pack registers no App. Its owner makes it at GitHub and writes its settings,
and each machine says how a new key is put in place. The minter proves a key by
minting with it.

## Consequences

Another owner does by hand what the program did; `PERMISSIONS` in
`src/github_token.rs` is the record of what the App must hold. Nothing writes a
partial settings file, so a file is whole or an error.
