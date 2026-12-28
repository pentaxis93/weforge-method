# 73. The pack does not register a GitHub App

Date: 2026-12-27

## Status

Proposed

## Context

The pack registered the GitHub App a factory acts as, with a program and a
public page. An App is registered once. The owner of this factory, whose App is
registered, saw one lasting need, a new key where the old one is lost or the
machine is set up again, and decided on 2026-12-27 that the rest goes.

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
