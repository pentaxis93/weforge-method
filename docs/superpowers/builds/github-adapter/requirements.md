---
schema: gc.build.requirements.v1
workflow:
  id: github-adapter-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: the GitHub adapter (github-adapter, part 4)

## Problem Statement

A WeForge project lives on one forge, GitHub or Radicle, and the factory delivers its work there (weforge-commons' ADR 0020). The pack's forge contract, the program `weforge-forge`, has one adapter, Radicle, and is not the only path: the `ship` and `radicle` skills drive `rad` and `git push` themselves, and the Mayor merges a hand's branch with commands of its own. The first release of the factory is for people whose work lives on GitHub. The change `github-adapter` adds the GitHub adapter and brings every path through the contract; this part builds it in the WeForge pack, and its build is the arc `gascity-adoption`'s proof run. The spec is `docs/superpowers/specs/2026-11-11-github-adapter-design.md`, revised from the plan's trial; the plan, `docs/superpowers/plans/2026-11-12-github-adapter.md`, Part 4, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: the forge read from the project's `.weforge/config.toml` and the adapters behind one seam; the GitHub adapter's eight verbs over `gh api` and git over HTTPS with `gh`'s helper alone; `review` and `reviews` on both adapters; publish, `ship`, a forge skill, the `radicle` skill, the Mayor's fragment and the hand's prompt through the verbs; the README, `docs/delivery.md`, the roadmap, `AGENTS.md`, a record and its amendment of ADR 0020; a test that there is one path. Why: so that every caller reaches a project's forge by one path, and a project on GitHub has its work delivered as merged pull requests with its checks waited for. Where: the pack's root. When: on `main` as it stands when the arc's eighth change closes, before the programs' delivery to Babbie. How: as the eight briefs say, in one chain, test first, every Radicle caller of today served unchanged.

## User Stories

As a project on GitHub, my work is delivered as a pull request from the change's branch with a true title and description, my Actions waited for and green, one comment recording the factory's review, and a merge by my repository's own method.

As a hand or the Mayor, I propose, read, review, merge, withdraw and push through `weforge-forge` on either forge, and the forge skill teaches me how.

## Technical Stories

As `weforge-forge`, I read the forge's name from the file at the top of the working tree I am handed, never from the environment, and give each verb to that forge's adapter.

As the GitHub adapter, I reach GitHub only through `gh api` and through git over HTTPS with `gh`'s credential helper as the only helper, and pass no token.

## Behavior Requirements

- R1: `weforge-forge` reads the forge's name from the project's `.weforge/config.toml` at the top of the working tree `--repo` names, a missing file or name meaning Radicle and an invalid one an error; `--forge` overrides it; `WEFORGE_FORGE` is gone; each forge's adapter sits behind one seam and shares the restoration of the children's environment.
- R2: the GitHub adapter finds the repository from `origin`, reaches GitHub over HTTPS with `gh`'s credential helper alone and no prompt, and serves `default-branch` and `push-ref`, a plain push rejected as not a fast-forward being `target-moved`.
- R3: `propose` takes `--branch` and the GitHub adapter opens, updates and recovers pull requests from the change's branch; `state` reports `base` on both forges and the GitHub adapter's `ci` from Actions runs and commit statuses with the settling time; `state --wait` waits.
- R4: `merge` refuses `ci-pending` and `ci-failed`, and the GitHub adapter merges by the repository's first allowed method of rebase, merge commit and squash after checking the base, compares the trees and deletes the branch; `delete` closes and removes.
- R5: `review` and `reviews` record and read reviews on both forges, the record naming itself as the factory's own, and count only the running identity and those with authority over the repository.
- R6: publish's steps, `ship`, the forge skill, the `radicle` skill, the Mayor's fragment and the hand's prompt reach the forge through the verbs alone.
- R7: the README, `docs/delivery.md`, the roadmap, `AGENTS.md`'s first paragraph and a record in this repository's series, with an amendment line on its ADR 0020, describe the two adapters and the one path; a test fails on any second path.

## Example Mapping

Given a checkout whose `.weforge/config.toml` says `[forge] name = "github"`, then `weforge-forge default-branch` asks GitHub and fetches over HTTPS through `gh`'s helper. Given `WEFORGE_FORGE=github` and no file, then the Radicle adapter answers. Given a file naming `gitlab`, then an error naming the file and the value. Given a pull request with workflows and no run, 119 seconds after its `updated_at` by GitHub's `Date`, then `ci` is `pending`; at 121 seconds, `none`. Given `ci` `pending`, then `merge` refuses `ci-pending` without asking GitHub. Given a default branch that moved past the proposal's base, then `merge` refuses `target-moved`. Given a comment carrying the review's record by an account whose permission is `none`, then `reviews` reports it with `counts` false. Given today's publish prompts, then every Radicle answer they read is unchanged.

## Acceptance Criteria

R1 to R7 hold; each task's tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the assembled tree at the preflight.

## Out Of Scope

GitHub Enterprise, merge queues, Releases, pull requests from forks and outside contributors' reviews; issues on GitHub; checks posted by apps other than Actions; sending a failed check back into a repair loop; the delivery to Babbie and the token's stored login (part 5); the city's and weforge-commons' documents (part 6); the drill (part 7); the Hub's side of the file's shape; any upstream change or contribution.

## Open Questions

What GitHub answers when a rule withholds a merge, which the plan's trial could not measure; the plan plans around it as `blocked` (the spec's Left to the builder).
