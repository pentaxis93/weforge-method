# 15. A change's slug names it in every tool

Date: 2026-10-29

## Status

Proposed

Amended 2026-10-31 by [ADR 0017](0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md): the slug labels the issue a change answers; the home issue and the sub-issue retired.

## Context

[ADR 0014](0014-a-sub-issue-is-worked-from-its-home.md) adopted the WeForge
ecosystem's rule for sub-issues, so that anyone filing or taking issues in a
WeForge project meets it in WeForge Method's instructions and skills.

The ecosystem has since given every change one name. weforge-commons ADR 0008,
"A change's slug names it in every tool" (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md`), decides that every
change has a slug: two or three words in kebab case, chosen when the change is
first named and at the latest in its brainstorm, that is the change's branch
and worktree name, the stem of its spec's and plan's filenames after the date,
a `Slug:` line in the spec's header, and a label and a `Slug:` body line on its
home issue and every sub-issue. Once in Git the slug does not change.

An earlier form of the rule, stated only in weforge-commons'
`CONTRIBUTING.md`, went unused: a session in a member reads the member's
`AGENTS.md` and this repository's files, not weforge-commons, so it met the
rule nowhere it acted.

ADR 0014 rejected a Routing answer in the integration, because an integration
answer binds every project that selects the integration while where a WeForge
change is designed is the WeForge ecosystem's own affair. A slug is different
in kind: naming each change once, in every tool, is a practice any selecting
project can follow, and the answers that touch issues apply only where the
change has them. weforge-commons ADR 0008 weighed a contributor's convention
alone against the convention carried by the Method's instructions, and chose
the second.

## Decision

WeForge Method carries the slug at the moments it applies. The Superpowers
integration's brainstorming answers have the brainstorm choose the slug when
none was chosen before, put it in the spec's header and filename stem, commit
the spec on the branch named for it, and, when the change has a home issue,
label that issue with it and make `Slug: <slug>` its first body line. The
brainstorming answer states the slug's form and that it does not change, so a
session chooses one well without reading weforge-commons. Its planning answers
take the plan's filename stem from the spec's `Slug:` line, and its Worktrees
answer names the worktree for the slug, read from the spec or from the issue
the work starts from, and gives a change with no slug yet one when it is first
named. The
`weforge:radicle` skill opens a sub-issue with the slug as a second label and
as the line after the "Part of" line. The `sub-issue` label and the "Part of"
line keep the meaning ADR 0014 gives them.

## Consequences

A session in any project that selects the Superpowers integration names its
branch, worktree, spec and plan with one slug without reading weforge-commons,
and a session that starts on a sub-issue finds the slug on the issue. The
integration's check asserts the new answers, so a later edit that drops one
fails the check.

The slug's form and where it appears are a convention that repositories and
their sessions depend on, so a change to them is a change to the shared
decision, made in weforge-commons first and then here, as with ADR 0014.
