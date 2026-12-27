# 54. Every forge operation goes through the forge contract to the forge a project names

Date: 2026-12-22

## Status

Proposed

It amends [ADR 0020](0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md).

## Context

weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) decides that a project
lives on one forge and that the factory reaches it through the pack's forge
contract, the program `weforge-forge`, with an adapter behind it for each forge
(its ADR 0020). It decides what a project's own file says (its ADR 0021), how
the factory signs on each forge (its ADRs 0033 and 0034) and how reviews and
issues are recorded (its ADRs 0022 and 0023).

The contract had one adapter, Radicle's, chosen by an argument or by a variable
of the session's environment. A variable set somewhere in a session would
overrule what the project says of itself, and a caller that chose between
forges itself would be a second path to a forge.

## Decision

Every forge operation of the pack goes through `weforge-forge`, which reads the
forge from the project's `.weforge/config.toml` at the top of the working tree
it is given. A file without a forge name, and a project without the file, is on
Radicle; a file that cannot be understood is an error. `--forge` overrides the
file for a test, and no variable names a forge. There is one adapter for each
forge behind one set of verbs, and a rule that is the factory's and not a
forge's is read before either.

On GitHub the adapter acts as the App of the running account's one settings
file, with the token a minter of its own account leaves, and reads no other
credential: not a person's `gh` login, not their git configuration, and no
token of the session's environment. It reaches GitHub by `gh api` and by git
over HTTPS alone. It writes only where the App is installed.

The skills go by the same path, and [a test](../../tests/one_path.rs) holds
them to it. It fails on a command in the pack that reaches a forge some other
way: a `rad` or `gh` command, or git's `push`, `fetch`, `pull`, `clone`,
`ls-remote`, `remote add` or `remote set-url`. The radicle skill alone keeps
commands that inspect a repository. What only Radicle has is a verb of its
adapter: the newest revision of a patch from outside, the announcement of a
repository again, and the push to the private repository that is home to the
liaison's notebook ([ADR
0051](0051-the-liaison-s-notebook-may-have-a-private-home-that-every-save-reaches-and-holds-the-operator-s-card.md)).

## Consequences

A caller passes a repository's path and works the same way on either forge.
What differs between the forges is inside an adapter, and a new verb is built
in each.

A machine on which a factory works on GitHub needs `gh`, `curl`, the minter with
its timer and the settings, which the host declares. The key is read by the minter's
account alone; where the workers' account can become administrator, it can read
the key.

A skill that needs a forge act the contract lacks needs the verb first.
