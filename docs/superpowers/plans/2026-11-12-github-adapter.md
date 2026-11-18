# The GitHub adapter: implementation plan

Date: 2026-11-12. Status: planned by the Mayor's session on 2026-11-12,
awaiting the Mayor's approval. Amended on 2026-11-18 by the revision
`factory-identity`, for the factory's own GitHub App; what it amended is
listed under The amendment of 2026-11-18. Slug: `github-adapter`. Home: weforge-method,
the WeForge pack. Change 9 of the city upgrade (`gascity-adoption`), whose
build is the arc's proof run, planned from the approved spec
`docs/superpowers/specs/2026-11-11-github-adapter-design.md` in this
repository, as revised on 2026-11-12 from this plan's trial, and the arc's
record in the weforge repository,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

> **For agentic workers:** Part 4 is a rig part built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor). A
> task's brief is what its bead carries: the brief with this plan's Global
> Constraints and Decisions, and nothing else of the plan is needed. Parts 5,
> 6 and 7 are worked by hands and by the Mayor. Parts 1 to 3 are done. Steps
> use checkbox (`- [ ]`) syntax.

**Goal:** a project names its forge in its own `.weforge/config.toml`, and
every caller reaches that forge through `weforge-forge` alone; on GitHub a
part is delivered as a merged pull request, its Actions read through `ci` and
waited for; reviews are recorded and read back through the contract and say
what they are; and the factory acts on GitHub as its own App, writing only
to the repositories the App is installed on, with tokens from a minter that
alone reads the App's key.

**Architecture:** the program `weforge-forge` reads the forge's name from the
project's file and hands each verb to one of two adapters behind one seam
(Task 4.1). The GitHub adapter drives `gh api` and git over HTTPS with `gh`'s
credential helper alone (Tasks 4.2 to 4.5); both adapters gain `review` and
`reviews` (Task 4.6); publish, `ship`, a new forge skill, the `radicle`
skill, the Mayor's fragment and the hand's prompt go through the verbs
(Task 4.7); the documents, the pack's record and a test that there is one
path finish the part (Task 4.8); the factory's settings for GitHub and the
minter (Task 4.9) and the App's registration (Task 4.10) end it. Part 4 is
built on Radicle through the loop, the arc's proof run. Before it, in the
plan phase, the App's trial measures GitHub through Babbie's App (Part 3b).
Part 5 delivers the pack to Babbie, with the minter in place of the
fine-grained token, and moves the city's pin after the programs; part 6
brings the city and weforge-commons' documents level; part 7 drills the
GitHub lifecycle on the trial's scratch repository and tears it down.

**Tech Stack:** Gas City 1.5.1+7497, bd 1.3.2, Dolt 2.6.2, pinned in
pentaxis93-nix-config; Rust 1.98.1 in the pack's crate with its existing
dependencies, `toml` 0.8 moved from the test dependencies to the crate's
(already in `Cargo.lock`, no new crate; weforge-commons' ADR 0014); gh
2.102.0 and git 2.54.0 on Babbie; GitHub's REST API through `gh api`; Nix
flakes; sops-nix and Bitwarden in weforge-infra; Radicle 1.10.

**Spec:** `docs/superpowers/specs/2026-11-11-github-adapter-design.md`
(weforge-method).

## Global Constraints

Every dispatched task's brief includes these.

- The pack's crate is the repository's root. On Babbie `cargo` is the
  compute-pool client; set `CARGO_TARGET_DIR=/var/mnt/scratch/github-adapter/target`.
  A tool call ends after ten minutes, so `nix flake check` is started
  detached (`setsid -f nohup nix flake check < /dev/null >
  /var/mnt/scratch/github-adapter/<task>-check.log 2>&1`) and read from the
  log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names,
  each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt
  --check`.
- The forge contract's existing answers do not change for a Radicle caller:
  every verb, argument and field a caller uses today keeps its meaning and
  shape, since the programs reach Babbie before the pack's pin moves and
  serve the old prompts for a time. A field is only ever added.
- Tests run the program against the test double (`src/bin/test_double.rs`,
  answers mode: canned answers keyed by the program's name and its exact
  arguments, popped per call, and the call log), linked as `rad`, `gh` and
  `git` as `tests/forge.rs` links them; no test reaches GitHub or Radicle.
  GitHub's answers are reduced from the trial's captures in
  `/var/mnt/scratch/github-adapter/plan/trial/out/` (named per task below) to
  the fields the adapter reads, kept as JSON under `tests/fixtures/github/`,
  with the owner `pentaxis93` and the repository `weforge-adapter-trial` as
  captured. Prompt, skill and fragment tests squash the text and assert
  phrases, in `tests/publish.rs`'s and `tests/fragment.rs`'s style.
- No token, credential, key or manifest code appears in any argument,
  fixture, log, commit, bead, mail or report (a token begins `ghs_`, and the
  first design's began `github_pat_`; neither may appear). The adapter gives
  its children the App's token as `GH_TOKEN`, read from the minter's token
  file, and never on a command line. The city's and rigs' scopes are public: every bead, mail, patch,
  commit message, report and fixture names the change by its slug,
  `github-adapter`, never by a store ID.
- A decision about the pack is a record in weforge-method's series, Proposed
  until a release contains it (ADR 0001), naming no model or version; its
  number is the next free one in `docs/adr/` at the build. A record another
  one changes gains `Amended <date> by [ADR NNNN](<file>): <what>.` under its
  Status. Historical records under `docs/evidence/` and `docs/superpowers/`
  keep their words; only the documents a task names are rewritten.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- The build runs on `main` as it stands at the sling, after the arc's sixth,
  seventh and eighth changes have re-poured publish's prompts and the
  Mayor's fragment; a brief that changes those files names its change by
  content, and the task applies it to the text it finds.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **An old caller served unchanged.** The new program must answer today's
   prompts as today's does: `propose` without `--branch`, `state` without
   `--wait`, every field read today present with its meaning. A test runs
   every Radicle verb with today's arguments and compares the answer's
   fields with today's (Task 4.3).
2. **A project's word, not the session's.** `WEFORGE_FORGE=github` in the
   environment changes nothing; `--forge` overrides the file; an invalid
   file or name is an error, never Radicle (Task 4.1).
3. **One credential, the App's.** Every git call that reaches GitHub carries
   `-c credential.helper= -c credential.helper=!gh auth git-credential -c
   core.askPass=` and the HTTPS address, whatever the remote's form; a remote
   with credentials in it is refused without being printed; no call's
   arguments carry a token; every child has `GH_TOKEN` from the token file
   and the factory's `GH_CONFIG_DIR`, so a stored login of the owner's is
   never read; a missing, unreadable or expired token is an error naming the
   minter, never a fall back (Task 4.2).
4. **Checks that have not started.** A pull request with workflows and no
   run reads `pending` until 120 seconds after its `updated_at` by GitHub's
   own `Date`, and `none` after, so it never reads as one with no checks
   before they could start; the combined status is never read (Task 4.3).
5. **No merge over a red or unfinished check.** `merge` refuses `ci-pending`
   and `ci-failed` before it asks GitHub (Task 4.5).
6. **The tree of the commit GitHub returned.** The merge's tree comparison
   reads the returned commit, not the default branch's tip, so a later merge
   by someone else is no error (Task 4.5).
7. **The bridge's refusal.** A plain `push-ref` that GitHub rejects as not a
   fast-forward is refused `target-moved`, which the bridge's mirroring of a
   pruned hub reads (Task 4.2).
8. **A review that claims no more than it shows.** `reviews` counts no
   comment by an account without write access, whatever GitHub's
   association beside it says (Task 4.6).
9. **The installation's boundary.** A refusal on a repository outside the
   App's installation is `not-installed`, naming the repository, and never a
   generic error (Task 4.2).
10. **The key read by the minter's account alone.** No program but the
    minter and the registration, both run as the minter's account, opens
    the key's path; the token file is replaced whole, so a reader never sees
    half a token (Tasks 4.9 and 4.10).
11. **No credential of the person's.** A global `url.<base>.insteadOf` rule
    that rewrites `https://github.com/` to SSH, an `http.extraHeader` and a
    `GIT_ASKPASS` in the environment each leave every remote git call on
    HTTPS through `gh`'s helper with the App's token, or make it fail; none
    succeeds as the person (Task 4.2).
12. **The settings under the gate.** With `HOME` replaced and the
    environment whitelisted, as the merged check runs, the adapter still
    finds the factory's settings for GitHub (Task 4.2).

---

## What the trial settled

This is the first trial's record, made with the fine-grained token of the
first design. What the adapter reads of GitHub through the App is measured
again by the App's trial (Part 3b), whose answers replace these where they
differ.

Run on 2026-11-12, 00:30Z to 00:43Z, from Babbie as `pentaxis93`, on the
private scratch repository `pentaxis93/weforge-adapter-trial`, which the
token created; the log, item by item with each command and GitHub's answer,
is `/var/mnt/scratch/github-adapter/plan/results.md`, and every answer is
kept under `trial/out/` beside it. The token reached `gh` only in one
command's environment and every output was checked for it before it was
read. The spec states each answer where its design uses it; in short:

- **`refs/dolt/data`.** GitHub accepts and lists it (`ls-remote` and the
  refs API); weforge-method's planning store, 158 MB with a 50 MiB chunk, was
  pushed in 6 s; a plain push of another history is `(non-fast-forward)`, a
  lease replace `(forced update)`, a stale lease `(stale info)`.
- **Timing.** A run appeared 3 to 5 s after the update GitHub recorded, in
  five samples, and took 16 to 44 s. Settled: a settling time of 120 s and a
  `--wait` default of 300 s.
- **The credential.** `gh` serves git as its credential helper with the
  token in its environment, and also from a stored login it cannot rewrite
  (a `hosts.yml` of mode 0400 in a directory of mode 0500), writing nothing.
  Settled then: the stored login, rendered as `gh`'s `hosts.yml`. The
  amendment of 2026-11-18 replaces it: the adapter gives `gh` the App's
  token from the minter (Task 5.2) and never reads a stored login. `-c
  credential.helper=` clears a helper configured for `https://github.com`
  as well as a general one.
- **Merging.** The repository's merge methods are readable with the token
  and cannot be changed by it; the merge call is synchronous, answers with
  the commit it wrote, is idempotent on a merged pull request, and keeps the
  pull request's `head.sha` at the tested head after a rebase and after a
  merge commit, each tree equal to the head's.
- **Refusals measured.** 409 for a moved head, 405 for conflicts and for a
  draft, 422 for deleting an absent branch, 403 for the check runs API and
  for changing a setting. A rule that withholds a merge could not be made
  without administration and stays Left to the builder.
- **The token's reach.** It creates a repository with the creation
  permission alone, and reaches one made after it.
- **`updated_at`.** A push to a pull request's branch moves it within a
  second; a comment moves it too.
- **Access.** `collaborators/{user}/permission` answers with the token,
  `admin` for the owner and `none` for an account without access.
- **The boundary test.** In `tesserine/commons` the issue, the comment and
  the pull request were refused by the token (403, `Resource not accessible
  by personal access token`); the push was refused by the repository's
  archive (403, `This repository was archived so it is read-only`), which
  refuses everyone. Every `tesserine` repository the trial could reach is
  archived, and the organisation refuses this token every read for its
  lifetime of over 366 days. The four writes succeeded on the scratch
  repository. No write outside the account succeeded; the push's refusal by
  the token waits on a repository that is not archived (the App's trial,
  Part 3b, Step 3, since the amendment of 2026-11-18).

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **The seam.** `src/forge.rs` becomes `src/forge/mod.rs`, which keeps the
  contract's shared parts (`ForgeError`, `check_ref`, `is_full_sha`,
  `field`, the push classification, the review record's form, the children's
  environment) and a trait `Adapter` with one method per verb; `Radicle`
  moves to `src/forge/radicle.rs` and is re-exported as
  `weforge_method::forge::Radicle`; `GitHub` is `src/forge/github.rs`; the
  project's file is read in `src/forge/project.rs`. `forge::open(repo,
  explicit: Option<&str>) -> Result<Box<dyn Adapter>>` resolves the forge and
  builds its adapter; `src/bin/forge.rs` parses, opens and prints, and no
  longer chooses a forge itself.
- **Reading the project's file.** With `--forge <name>` the file is not read.
  Otherwise the top of the working tree is found by walking up from `--repo`
  to the first directory holding `.git` (a directory or a worktree's file),
  without running git, and `<top>/.weforge/config.toml` is read if present.
  No `.git` found, no file, no `[forge]` table or no `name` means Radicle.
  A file that is not valid TOML is `{"error": "<path>: <parser's message>"}`;
  a `name` that is not a string, or neither `github` nor `radicle`, is
  `{"error": "<path>: the forge is github or radicle, not <value>"}`. An
  unknown `--forge` keeps today's error, `no adapter for forge <name>`.
- **The children's environment, shared.** `forge::children_env(entry,
  home_bins: &[&str])` holds today's restoration of `HOME` and `PATH` from
  the passwd entry and `WEFORGE_NIX_PROFILE_BINS`, with `home_bins` the
  directories under `HOME` searched first (Radicle passes `.radicle/bin` and
  `.local/bin`, GitHub `.local/bin`); `RAD_HOME` stays the Radicle
  adapter's. The GitHub adapter adds `GIT_TERMINAL_PROMPT=0`,
  `GCM_INTERACTIVE=never`, `GH_PROMPT_DISABLED=1`, `GH_NO_UPDATE_NOTIFIER=1`
  and `GH_NO_EXTENSION_UPDATE_NOTIFIER=1`; sets `GH_TOKEN` to the token read
  from the token file and `GH_CONFIG_DIR` to the factory's own directory for
  `gh` (the settings' `gh_config_dir`, created empty if absent); and removes
  `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN` and `GITHUB_ENTERPRISE_TOKEN`, so no
  token of the session's own reaches a child.
- **The factory's settings for GitHub.** One file of the install's, not a
  city's, found where every program of the pack finds it whatever
  environment it is given: `/etc/weforge/github.toml` when it exists, which a
  box and Babbie declare; otherwise `.config/weforge/github.toml` under the
  home that the running account's passwd entry names, never `HOME` or
  `XDG_CONFIG_HOME`, which the gate replaces. Its fields: `client_id`,
  `installation_id`, `slug`, `bot_login` (`<slug>[bot]`), `bot_id`,
  `owner_id`, `owner_login`, `key_path`, `token_file` and `gh_config_dir`, none of them
  secret. `src/github_settings.rs` reads it; a missing file or field is an
  error naming the registration command. owner-merge's lists of the owner's
  identities join it in that feature's build.
- **The token file.** Two lines, the token and its expiry in RFC 3339 UTC,
  written by the minter alone, replaced whole by a rename. The adapter
  refuses a token that expires within 60 seconds, as expired.
- **`not-installed`.** A `gh api` call answered 404 or 403 on the
  repository's own path, or a git push or fetch refused with 403 or `not
  found`, is checked against `GET installation/repositories` (every page);
  when the repository is absent there, the verb is refused
  `{"refused": "not-installed", "message": "<owner>/<name> is not in the
  App's installation; add it in the App's settings"}`.
- **The repository on GitHub.** `git config --get remote.origin.url`, read
  locally, in one of the forms `https://github.com/<owner>/<name>[.git][/]`,
  `git@github.com:<owner>/<name>[.git]` or
  `ssh://git@github.com/<owner>/<name>[.git]`, owner and name of
  `[A-Za-z0-9._-]`; the adapter's address is
  `https://github.com/<owner>/<name>.git` and its API path
  `repos/<owner>/<name>`. No origin: `the checkout has no origin remote`. A
  URL with user information is refused as `the origin remote carries
  credentials` and is not printed. Any other host: `the origin remote does
  not point at github.com: <url>`.
- **Git that reaches GitHub.** Every `push`, `fetch` and `ls-remote` of the
  GitHub adapter is `git -c credential.helper= -c 'credential.helper=!gh auth
  git-credential' -c core.askPass= -c protocol.allow=never -c
  protocol.https.allow=always -c http.extraHeader= <verb> ... <https
  address> ...`, with the address, never a remote's name, run with
  `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1` and without
  `GIT_ASKPASS`, `SSH_ASKPASS`, `GIT_CONFIG_PARAMETERS` and
  `GIT_CONFIG_COUNT`, so that no `insteadOf` rule, header or askpass program
  of the person's reaches it. Local git (`rev-parse`, `merge-base`,
  `cat-file`, `config`) runs plain.
- **`gh api`.** Every call is `gh api -X <METHOD> <path> [-f key=value]...
  [-F key=value]...`, strings by `-f` (a body's text is passed whole as the
  value) and booleans and numbers by `-F`; `--include` only where a header
  is read (the pull request's read); `--paginate --slurp` for every list
  that can exceed one page (Actions runs, commit statuses, comments). One
  helper, built whole by Task 4.2: `fn api(&self, request: &Request) ->
  Result<Answer>`, with `pub(crate) struct Request<'a> { method: &'a str,
  path: String, fields: Vec<Field>, include: bool, paginate: bool }`,
  `enum Field { Str(String, String), Raw(String, String) }` for `-f` and
  `-F`, and `enum Answer { Ok { body: Value, headers: Vec<(String, String)>
  }, Http { code: u16, message: String } }`. Exit 0 is `Answer::Ok`: with
  `include`, the status line and headers up to the first blank line, then
  the body; with `paginate`, the body is the array of pages; an empty body
  (204) is `Value::Null`. Exit 1 with `(HTTP <code>)` in standard error is
  `Answer::Http`, the code and the body's `message`, which each verb maps to
  a result, a refusal or an error. Any other failure is an error with the
  first line of standard error.
- **The pull request's snapshot.** `pub(crate) struct Pull { number: u64,
  state: String, merged: bool, draft: bool, head_sha: String, head_ref:
  String, base_ref: String, merge_commit_sha: Option<String>, updated_at:
  Utc, date: Utc }`, read by `GitHub::pull(number)` (Task 4.3) and used by
  `state`, `propose --id`, `merge`, `delete` and `review`; the contract's
  answers carry only the fields the spec names.
- **Verbs not yet built.** Between Task 4.2 and the task that builds each,
  a GitHub verb answers `{"error": "<verb> is not built yet for GitHub"}`;
  `review` and `reviews` join the trait in Task 4.6 with both adapters'
  implementations.
- **Identifiers.** A pull request's identifier is its number, printed as a
  string (`"id": "5"`); a non-numeric identifier given to the GitHub adapter
  is `a pull request number is required`.
- **`propose --branch` and `state --wait`.** `--branch <name>` is optional in
  the parser; the Radicle adapter ignores it and the GitHub adapter refuses
  to propose a new pull request without it (`propose on GitHub needs
  --branch`). `--wait[=<duration>]` takes `<n>`, `<n>s` or `<n>m`, 300 s when
  given bare (`require_equals`, so `state <id> --wait` is never read as a
  duration); the wait is the contract's, in `mod.rs`, over the adapter's
  `state`: read, and while `ci` is `pending` and the duration has not passed,
  sleep `min(10 s, remaining)` by the program's monotonic clock and read
  again; report the last reading.
- **`ci` on GitHub.** Runs: `GET repos/o/r/actions/runs?head_sha=<head>&per_page=100`,
  every page;
  a run whose `status` is not `completed` is pending; a completed run whose
  `conclusion` is `failure`, `timed_out`, `cancelled`, `startup_failure`,
  `action_required` or `stale` fails (each needs a person, or failed);
  `success` passes; `skipped` and `neutral` count as neither. Statuses:
  `GET repos/o/r/commits/<head>/statuses?per_page=100`, every page, the
  newest per `context` across them: `failure` or `error` fails, `pending` is pending, `success`
  passes. Any fail is `fail`; else any pending is `pending`; else any pass is
  `pass`; else `none`. With no run and no status at all: `GET
  repos/o/r/actions/workflows?per_page=1`, `total_count` 0 is `none`;
  otherwise `pending` while `Date` (the HTTP date header of the pull
  request's read) is less than 120 s after the pull request's `updated_at`,
  and `none` from then. `src/clock.rs` gains the reading of an HTTP date.
- **`state`'s `base` on GitHub.** The default branch is fetched into
  `refs/weforge/default-branch/<branch>` and the head into
  `refs/weforge/proposal/<n>` (from `refs/pull/<n>/head`), and `base` is
  `git merge-base <head> refs/weforge/default-branch/<branch>`. On Radicle
  it is the latest author revision's `base` field.
- **Refusals.** `merge`: `ci-pending`, `ci-failed`, `target-moved` (the base
  is not the default branch's head, or GitHub's 405 `merge conflicts`),
  `head-moved` (409), `blocked` (every other refusal of the merge call,
  printed `{"refused": "blocked", "message": "<GitHub's message>"}`), and
  the proposal's status (`archived`) as on Radicle. A refusal that carries a
  message is `ForgeError::RefusedWith { reason, message }`, added by Task
  4.1 and printed `{"refused": <reason>, "message": <message>}` with exit 3;
  `ForgeError::Refused(reason)` prints as today. `propose`: `branch-taken`, `proposal-exists` (printed with
  `"message"` naming the pull request's number), and the status of a
  proposal given by `--id` that is not open. `review`: `head-moved`.
  `push-ref`: `target-moved`, `rejected`, `stale-lease`.
- **The merge's results.** `{"merged_commit", "announced": true,
  "branch_deleted": <bool>}`; an already merged pull request answers
  `{"merged_commit"}` without a call, as on Radicle.
- **The review's record,** the same text on both forges:

  ```text
  Review: <accept|reject>, at <40-hex head>, fingerprint sha256:<64-hex>.

  This is the factory's own review, made by a separate session of the factory, and not a second person's approval.

  <the body file, as written>
  ```

  `forge::review_record` writes it and `forge::read_review_record` reads
  the first line (`^Review: (accept|reject), at ([0-9a-f]{40}), fingerprint
  sha256:([0-9a-f]{64})\.$`) and requires the second paragraph exactly.
  `--fingerprint` is the 64 hex digits alone. `review` answers
  `{"announced": <bool>}`; `reviews` answers `{"reviews": [{"verdict",
  "head", "fingerprint", "author", "counts"}]}` in the forge's order, the
  author a GitHub login or a Radicle DID. On GitHub a review counts when its
  author is the settings' `bot_login` (an installation token cannot call
  `GET user`) or `collaborators/<author>/permission`'s `permission` is
  `admin` or `write`; on Radicle when its author is `rad self
  --did` or a delegate (`rad inspect --delegates`). A Radicle review without
  the record's first line is reported with Radicle's verdict, its revision's
  head and `"fingerprint": null`.
- **The forge skill** is `skills/forge/SKILL.md`, `name: forge`, found as
  `weforge-method.forge`.
- **The one-path test** is `tests/one_path.rs`. It reads every file under
  `skills/`, `agents/`, `commands/`, `formulas/`, `orders/`,
  `template-fragments/`, `assets/` and `doctor/`, and the same directories
  under `methodologies/superpowers/`, line by line, and fails on any `rad`
  or `gh` command, `\b(?:rad|gh)\s+\S` (options before the subcommand
  included, as in `rad --repo "$RID" patch merge`), and on git's commands
  that reach a remote, `\bgit\b(?:\s+(?:-[cC]\s+\S+|--?[\w-]+(?:=\S+)?))*\s+(?:push|fetch|pull|clone|ls-remote|remote\s+(?:add|set-url))\b`
  (as in `git -C "$DIR" push` and `git --git-dir=x fetch`). It allows, in
  `skills/radicle/SKILL.md` alone, lines whose `rad` command, its options set
  aside, is `rad --version`, `rad self`, `rad inspect`, `rad issue`, `rad
  patch list`, `rad patch show`, `rad patch diff`, `rad patch cache` or `rad
  cob show`, and nothing else; the list is the test's constant, named in the
  skill. The test's own cases include each of those forms, matched and
  allowed or refused as above. The patterns are the builder's to tune
  against prose that names a tool without running it, the cases kept.

## Parts, in order

Parts 1 to 3 are done: the three records are on weforge-commons' `main`
(ADRs 0021 to 0023); the token and `gh` reached Babbie in the deploy of
2026-11-11 22:43Z; the trial ran on 2026-11-12 (above). The revision of
2026-11-18 amends part 2 (the token gives way to the minter, in Task 5.2)
and adds Parts 3a and 3b, which come before part 4's sling. Part 4's work in
weforge-method goes on the branch the dispatched path cuts; this plan's
branch, `github-adapter-plan`, carries only the spec's revision, this plan
and the part's build inputs.

### Part 3a: before the App's trial

Two tasks in other repositories, ordered by the Mayor, each a hand's, and
neither changing how the city runs. The part is done when both are merged
and the second is deployed.

#### Task 3a.1: weforge-explorer, the registration page

Repository weforge-explorer, `rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`, which
serves weforge.build. A static page, the same for every owner, at a path
the hand chooses within the site's conventions and names on the task: it
reads `manifest` and `state` from the link's fragment, which the browser
never sends to the server, and renders one form that posts the manifest to
`https://github.com/settings/apps/new?state=<state>`, with a sentence that
this registers the owner's own WeForge factory as a GitHub App on their
account. It loads nothing from another origin and keeps nothing. Its test:
a manifest and a state in a fragment give the form's action and its hidden
field, and a page without them says what it is for.

#### Task 3a.2: weforge-infra, the minter's user

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`. On Babbie, a
system user for the minter, `weforge-github`, with a state directory
`/var/lib/weforge-github` of mode 0700 owned by it, holding no key yet; a
check in `os/checks.nix` of the user, the directory and its mode; deployed
by weforge-infra's procedure. The fine-grained token's secret stays until
Task 5.2.

### Part 3b: the App's trial, in the plan phase

A planning hand, after Part 3a, on the existing scratch repository
`pentaxis93/weforge-adapter-trial`, with the operator for steps 1 and 3.
Its log and captures go to `/var/mnt/scratch/github-adapter/app-trial/`.
The part is done when every answer below is recorded and the spec is
revised from any that contradicts it.

- [ ] **Step 1: Babbie's App (the operator's act).** The hand writes the
      manifest as the pack's will be (Task 4.10's form: the name
      `pentaxis93-weforge`, `public: false`, no webhook, the spec's
      permissions, the loopback `redirect_url`), and a state, and gives the
      operator the site's link. The operator creates the App and installs it
      on the scratch repository alone. The exchange is the operator's alone,
      at a terminal on Babbie, never through the hand's session: a session's
      transcript is a store, and the code, pasted there, would be in it. The
      hand gives the operator this recipe, to run as `weforge-github` with
      `umask 077`, in `/var/lib/weforge-github`. `read -rs CODE` takes the
      code without echoing it. One `curl -sS -X POST --config -` reads its
      URL, `https://api.github.com/app-manifests/<code>/conversions`, from
      standard input (`printf` of a `url = "..."` line), so the code is on
      no command line, and saves the answer to `conversion.json`, mode
      0600, since the code is spent by that one exchange. `jq -r .pem`
      writes the key to `app-key.pem`, then `chmod 0400`; `jq` prints only
      `id`, `slug`, `client_id`, `owner.id`, `owner.login`, `permissions`, `events` and
      `redirect_url`; and `conversion.json` is deleted. The client secret
      and the webhook secret are never printed. The operator gives the hand
      the printed fields, which are no secret, and the hand checks them
      against the manifest.
- [ ] **Step 2: the measures.** A checkout at
      `/var/mnt/scratch/github-adapter/app-trial/checkout`, made with `git
      init`, `remote add` and a fetch over HTTPS through `gh`'s helper with
      the App's token and the Decisions' options for git that reaches
      GitHub, since `weforge-forge` is not built yet; Task 5.2's check reads
      it. A token
      minted by the operator as `weforge-github`, by a recipe the hand gives
      that prints nothing, into a scratch token file mode 0440 of group
      `weforge-github-token`; then, with
      `GH_TOKEN` from it and an empty `GH_CONFIG_DIR`, never on a command
      line: `gh api` on the repository; git `ls-remote`, `fetch` and `push`
      through `gh auth git-credential`; a commit pushed under
      `pentaxis93-weforge[bot]` and its noreply address (the bot's ID from
      `GET users/pentaxis93-weforge%5Bbot%5D`), and how GitHub shows it; a
      pull request opened, commented on, given the review's record, and
      merged by each method the repository allows, with the author and
      committer GitHub records for each merge; `GET installation/repositories`;
      a call on a repository outside the installation, and its answer; a
      repository created with `POST user/repos`, private, and that it is in
      the installation's list, as GitHub's page says it will be (if not, the
      finding goes to the operator); and `gh auth status` with the token, for
      the record only.
- [ ] **Step 3: the boundary test.** The operator names a repository of
      their account outside the installation. With the App's token an
      issue, a comment, a push of a new branch `weforge-boundary-test` and
      a pull request are attempted there, and each must be refused; the
      same four on the scratch repository must succeed. A write outside the
      installation that succeeds is undone where the App can undo it,
      recorded exactly, and stops the trial: the operator decides what
      follows.
- [ ] **Step 4: the captures and the spec.** The answers the adapter reads
      are reduced for the doubles under `tests/fixtures/github/` in place of
      the token's (comments' and reviews' authors, the installation's list,
      the refusal outside it); the scratch repository created in step 2 is
      left for the operator to delete; the results are recorded on the
      part; and where an answer contradicts the spec, the spec is revised
      before part 4's sling, through the liaison where it changes what the
      operator approved.

### Part 4: weforge-method, the build, and the arc's proof run

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 4.1 to 4.11 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge as Babbie, the Mayor slinging and touching
nothing until the part's close. `artifact_root=docs/superpowers/builds/github-adapter/`.
Slung by the Mayor when the arc's eighth change closes, on the city's pin as
it stands then, with no hand between the sling and the part's close; its
tokens, wall-clock time, beads and hops are measured per task against 60
minutes, 100k output tokens and 12 hops. The part is done when the adapters,
the callers, the documents, the record, the one-path test, the minter, the registration and `create-repository` are on `main`.

**Requirements**

1. `weforge-forge` reads the forge's name from the project's
   `.weforge/config.toml` at the top of the working tree `--repo` names, a
   missing file or name meaning Radicle and an invalid one an error;
   `--forge` overrides it; `WEFORGE_FORGE` is gone; each forge's adapter sits
   behind one seam and shares the restoration of the children's environment.
2. The GitHub adapter finds the repository from `origin`, reaches GitHub over
   HTTPS with `gh`'s credential helper alone and no prompt, as the App, with
   the token the minter left and never a stored login, refuses
   `not-installed` outside the App's installation, and serves
   `default-branch` and `push-ref`, a plain push rejected as not a
   fast-forward being `target-moved`.
3. `propose` takes `--branch` and the GitHub adapter opens, updates and
   recovers pull requests from the change's branch; `state` reports `base`
   on both forges and the GitHub adapter's `ci` from Actions runs and commit
   statuses with the settling time; `state --wait` waits.
4. `merge` refuses `ci-pending` and `ci-failed`, and the GitHub adapter
   merges by the repository's first allowed method of rebase, merge commit
   and squash after checking the base, compares the trees and deletes the
   branch; `delete` closes and removes.
5. `review` and `reviews` record and read reviews on both forges, the record
   naming itself as the factory's own, and count only the running identity
   and those with authority over the repository.
6. Publish's steps, `ship`, the forge skill, the `radicle` skill, the Mayor's
   fragment and the hand's prompt reach the forge through the verbs alone.
7. The README, `docs/delivery.md`, the roadmap, `AGENTS.md`'s first
   paragraph and a record in this repository's series, with an amendment line
   on its ADR 0020, describe the two adapters and the one path; a test fails
   on any second path.
8. The minter alone reads the App's key and leaves the sessions a token of
   at most an hour, narrowed to the App's permissions, in a file they can
   read and not write.
9. An owner registers and installs the factory's App from the pack's
   manifest with a browser and a terminal, and the factory's settings for
   GitHub are written for them.
10. `create-repository` makes a repository in the owner's account on GitHub
    through the App, its visibility always named.

#### Task 4.1: the forge read from the project's file, the adapters behind one seam

**Covers:** 1

**Files:**
- Move: `src/forge.rs` to `src/forge/mod.rs` (`git mv`)
- Create: `src/forge/radicle.rs`, `src/forge/project.rs`, `tests/forge_project.rs`
- Modify: `src/forge/mod.rs`, `src/bin/forge.rs`, `Cargo.toml`, `tests/forge.rs`

**Brief:**

Today `src/bin/forge.rs` chooses the forge from `--forge`, defaulting to the
environment's `WEFORGE_FORGE` or `radicle`, and refuses any other name; the
Radicle adapter is the only one, in `src/forge.rs`. This task makes the
project's committed file name the forge, removes the variable, and puts the
adapters behind one seam, with no change to what the Radicle adapter does
(the spec's "The project's file", "The contract" and "The environment"; the
plan's Decisions on the seam, reading the project's file and the children's
environment).

`git mv src/forge.rs src/forge/mod.rs`; move `Radicle` and its private
helpers to `src/forge/radicle.rs` and `pub use radicle::Radicle` from
`mod.rs`. In `mod.rs` define:

```rust
pub struct Proposal<'a> {
    pub head: &'a str,
    pub base: &'a str,
    pub title: &'a str,
    pub body_file: &'a str,
    pub id: Option<&'a str>,
    pub branch: Option<&'a str>,
}

pub trait Adapter {
    fn default_branch(&self) -> Result<Value>;
    fn state(&self, id: &str) -> Result<Value>;
    fn propose(&self, proposal: &Proposal) -> Result<Value>;
    fn merge(&self, id: &str) -> Result<Value>;
    fn delete(&self, id: &str) -> Result<Value>;
    fn push_ref(&self, r: &str, lease: Option<&str>) -> Result<Value>;
}

pub fn open(repo: &Path, explicit: Option<&str>) -> Result<Box<dyn Adapter>>;
pub(crate) fn children_env(
    entry: Option<(String, String)>,
    home_bins: &[&str],
) -> Result<HashMap<OsString, OsString>>;
```

`Radicle` implements `Adapter` with its present methods (`propose` reading
the struct's fields, `branch` unused). `children_env` is today's body of
`Radicle::with_passwd` up to the `PATH`, with `.radicle/bin` and `.local/bin`
given by Radicle as `home_bins`; `Radicle` then adds `RAD_HOME` as now. The
unit test `a_missing_passwd_entry_stops_the_adapter` moves with it.
`ForgeError` gains `RefusedWith { reason: String, message: String }`, which
the bin prints `{"refused": <reason>, "message": <message>}` with exit 3
(the Decisions' refusals); nothing returns it yet, and a unit test of the
bin's printing covers it.

`src/forge/project.rs`: `pub enum Forge { Radicle, GitHub }` and `pub fn
resolve(repo: &Path, explicit: Option<&str>) -> Result<Forge>` as the
Decisions give it, parsing with `toml` (moved in `Cargo.toml` from
`[dev-dependencies]` to `[dependencies]`, version unchanged). `open`
resolves, then builds `Radicle::new(repo)`; in this task `Forge::GitHub`
answers `no adapter for forge github` (Task 4.2 builds it).
`src/bin/forge.rs`: `forge: Option<String>` with no default, `default_forge`
removed, `execute` calling `forge::open(Path::new(&cli.repo),
cli.forge.as_deref())` and the trait's methods.

Tests. In `tests/forge.rs`, `forge_environment_default_and_explicit_override`
becomes `the_environment_names_no_forge` (with `WEFORGE_FORGE=github` and no
file the Radicle answers are read and nothing fails) and
`an_unknown_forge_is_an_error` stays. New `tests/forge_project.rs`, using
`tests/forge.rs`'s harness pattern (copy the minimal parts: link `rad` and
`git`, answers mode, a `repo` with a `.git` directory made by `fs`):
`a_project_without_the_file_is_radicle`, `a_file_without_a_forge_name_is_radicle`
(`[forge] seed = "seed.weforge.build"`), `the_file_naming_radicle_is_radicle`,
`the_file_naming_github_reaches_the_github_adapter` (in this task the error
`no adapter for forge github`), `a_name_neither_github_nor_radicle_is_an_error`
(names the file and the value), `a_name_that_is_not_a_string_is_an_error`,
`invalid_toml_is_an_error_never_a_default`, `the_file_is_read_at_the_top_of_the_working_tree`
(`--repo` a subdirectory, the file at the top, a worktree's `.git` file),
`the_argument_overrides_the_file` (the file says `github`, `--forge radicle`
reads the Radicle answers, and an invalid file is not read under
`--forge`). Each runs `default-branch` with the Radicle answers of
`tests/forge.rs`'s `identity_answer` where the forge is Radicle.

Verify: `cargo test --test forge --test forge_project --test bridge --test
merged --test hand_command`, clippy, fmt.

Commit: `Read a project's forge from its .weforge/config.toml, behind one seam for the adapters`.

- [ ] **Step 1: write the tests**; expected: `forge_project` fails to build.
- [ ] **Step 2: move the module, add the seam, the reader and the bin's dispatch.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.2: the GitHub adapter's repository, credential, `default-branch` and `push-ref`

**Covers:** 2

**Files:**
- Create: `src/forge/github.rs`, `src/github_settings.rs`, `tests/forge_github.rs`, `tests/fixtures/github/repo.json`
- Modify: `src/forge/mod.rs`, `src/forge/radicle.rs`

**Brief:**

The GitHub adapter's ground and its first two verbs (the spec's "The GitHub
adapter": "The repository", "The environment", `default-branch` and
`push-ref`; the plan's Decisions on the repository, git that reaches
GitHub, `gh api` and the children's environment).

`src/github_settings.rs` reads the factory's settings for GitHub as the
Decisions give them. `GitHub::new(repo: &Path) -> Result<GitHub>` reads the
settings and the token file, builds the environment
(`children_env(passwd(), &[".local/bin"])`, the five variables, `GH_TOKEN`,
`GH_CONFIG_DIR` and the removals of the Decisions), reads `origin` and derives the owner, name, HTTPS address and API
path. Private helpers: `fn api(&self, request: &Request) -> Result<Answer>`
whole as the Decisions give it, `include` and `paginate` with it, and `fn
git_remote(&self, args: &[String]) -> Result<Output>` prefixing the three
`-c` arguments. `GitHub` implements `Adapter`; its `state`, `propose`,
`merge` and `delete` answer the Decisions' "not yet built" error until their
tasks. Move `Radicle::push`'s
classification of a rejected push into `mod.rs` as `pub(crate) fn
classify_push(error: CommandError) -> ForgeError` (`[rejected]` with
`non-fast-forward` or `(fetch first)` is `target-moved`, any other
`[rejected]` is `rejected`, anything else an error) and use it from both.

`default_branch`: `GET repos/<o>/<r>`'s `default_branch`, checked with
`check_ref("refs/heads/<b>")`, fetched with `git_remote(["fetch",
"--no-tags", <address>, "refs/heads/<b>:refs/weforge/default-branch/<b>"])`,
then `git rev-parse --verify refs/weforge/default-branch/<b>^{commit}`, a
full SHA required; `{"branch", "head"}`.

`push_ref(r, lease)`: `check_ref`. Without a lease, `git_remote(["push",
<address>, "<r>:<r>"])`, classified; `{"announced": true}`. With a lease:
a full SHA required and refused on `refs/heads/` as the Radicle adapter
refuses it; the held commit is read with `git_remote(["ls-remote",
<address>, <r>])` (the line whose ref is exactly `r`; none is absent); held
different from the lease, or absent, is `ForgeError::StaleLease(held)`;
the local commit `git rev-parse --verify <r>^{commit}`; `git_remote(["push",
"--force-with-lease=<r>:<lease>", <address>, "<r>:<r>"])`; a rejection whose
output says `stale info` reads the ref again and is `StaleLease(<now
held>)`; then the ref is read back and must be the local commit, else
`push succeeded but the forge did not confirm the replaced ref`; `{"announced":
true, "replaced": <lease>}`. `open` builds `GitHub::new` for `Forge::GitHub`.

Fixtures: `tests/fixtures/github/repo.json` from `trial/out/repo-get.out`
reduced to `default_branch`, `allow_merge_commit`, `allow_rebase_merge`,
`allow_squash_merge`, `full_name`; push and lease answers from
`trial/out/dolt-push.err`, `dolt-plain.err`, `dolt-lease.err`,
`dolt-stale.err`, `dolt-ls.out` and `dolt-ls-absent.*`, as the tests' string
answers. `gh api` errors as captured: standard output the JSON body,
standard error `gh: <message> (HTTP <code>)`, exit 1.

Tests in `tests/forge_github.rs`, a harness after `tests/forge.rs`'s linking
`gh` and `git`, a repository whose `.weforge/config.toml` names `github`,
and the answer `git config --get remote.origin.url`:
`the_remote_names_the_repository_in_each_form` (the three forms, each
yielding the same address and API path in the calls),
`a_remote_off_github_is_an_error`, `a_checkout_without_origin_is_an_error`,
`a_remote_with_credentials_is_refused_without_being_printed`,
`every_git_call_that_reaches_github_uses_ghs_helper_alone` (over every test's
call log: each `push`, `fetch` and `ls-remote` begins with the three `-c`
arguments and names the HTTPS address, never `origin`),
`no_call_carries_a_token` (no argument contains `ghs_`, `github_pat_`,
`GH_TOKEN` or `oauth`), `the_token_reaches_gh_by_the_environment_alone`
(every `gh` and git child has `GH_TOKEN` equal to the token file's and the
settings' `GH_CONFIG_DIR`, and none has `GITHUB_TOKEN`),
`a_missing_unreadable_or_expired_token_is_an_error_naming_the_minter`,
`the_owners_stored_login_is_never_read` (a `hosts.yml` under the restored
`HOME` holding a different login changes no call),
`a_repository_outside_the_installation_is_not_installed` (a 404 on the
repository and an installation list without it),
`no_person_s_git_configuration_reaches_a_remote_call` (with a global
`url."git@github.com:".insteadOf https://github.com/`, an
`http.extraHeader` and `GIT_ASKPASS` set, every remote call carries the
protocol and header options, `GIT_CONFIG_GLOBAL=/dev/null` and
`GIT_CONFIG_NOSYSTEM=1`, and no askpass),
`the_settings_are_found_under_the_gate` (with `HOME` set to the city and
the environment whitelisted, the settings are read from the passwd home or
`/etc/weforge/github.toml`),
`the_adapter_restores_home_and_path_for_gh` (the whitelist
environment of `tests/forge.rs`'s `adapter_restores_passwd_home_and_nix_tools_under_check_whitelist`,
with `gh` and `git` only in the fake profile),
`default_branch_asks_github_and_fetches_the_branch`,
`push_ref_pushes_exactly_that_ref`,
`a_plain_push_that_is_not_a_fast_forward_is_target_moved`,
`a_lease_replaces_what_github_holds_and_reads_it_back`,
`a_stale_lease_is_refused_with_what_github_holds`,
`a_lease_on_an_absent_ref_is_stale_with_none`,
`a_ref_moved_between_reading_and_pushing_is_a_stale_lease`,
`a_lease_on_a_branch_is_refused`, `an_unbuilt_verb_says_so`, and unit tests
in `github.rs` of the helper's reading: an `--include` answer
(`trial/out/pr1-include.out`'s form) gives the `Date` header and the body, a
`--paginate --slurp` answer (`paginate-slurp.out`) the pages, an HTTP error
the code and message, and a 204 `Value::Null`. In `tests/forge_project.rs`,
`the_file_naming_github_reaches_the_github_adapter` now expects the GitHub
calls. `tests/forge.rs` passes unchanged.

Verify: `cargo test --test forge --test forge_project --test forge_github
--test bridge`, clippy, fmt.

Fixtures added: `settings.toml`, a token file, and
`installation-repositories.json` from the App's trial.

Commit: `Add the GitHub adapter's repository, its credential, default-branch and push-ref`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the adapter, the shared classification and the dispatch.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.3: `state`, with `base`, `ci` and the wait

**Covers:** 3

**Files:**
- Create: `tests/fixtures/github/` (the pull request, runs, statuses and workflows answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `src/clock.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:**

The contract's addition to `state` and the GitHub adapter's reading of a
pull request (the spec's "The contract", `state` and `ci`; the plan's
Decisions on identifiers, `--wait`, `ci` on GitHub, `state`'s `base`, the
pull request's snapshot and `gh api`).

The parser: `state <id>` gains `--wait[=<duration>]` (`num_args = 0..=1`,
`require_equals = true`, `default_missing_value = "300s"`); a duration that
is not `<n>`, `<n>s` or `<n>m` is `{"error": "invalid duration: <text>"}`.
`mod.rs` gains `pub fn state_waiting(adapter: &dyn Adapter, id: &str, wait:
Option<Duration>) -> Result<Value>` as the Decisions give it, and the bin
calls it for `state`.

Radicle: `state` adds `"base"`, the latest author revision's `base` (present
in Radicle 1.10's revision, as `tests/forge.rs`'s `revision()` captures).
Nothing else of the Radicle adapter changes.

GitHub: `fn pull(&self, number: u64) -> Result<Pull>`, the Decisions'
snapshot, read with `Request { include: true, .. }` of `GET
repos/<o>/<r>/pulls/<n>` (the `Date` header from the answer's headers, the
body for the rest), used by `state` here and by `propose`, `merge`,
`delete` and `review` in later tasks. `state(id)`: the number; `pull`; the
mapping of the spec (`open` or draft is `open`, `merged` true is `merged`
with `merge_commit_sha`, closed and not merged is `archived`;
`merged_commit` null unless merged); `base` by the Decisions' fetches and
`merge-base`; `ci` by the Decisions, runs and statuses read with `paginate:
true` and flattened over every page, the newest status per context taken
across all pages. `src/clock.rs` gains `Utc::parse_http_date` for `Thu, 12
Nov 2026 00:52:41 GMT`. Answer: `{"status", "head", "base",
"merged_commit", "ci"}`.

Fixtures from the trial: `pull-open.json` (`trial/out/pr1-get.out`, its
`merge_commit_sha` the test merge), `pull-draft.json` (`prf.out`),
`pull-merged.json` (`pr1-m.out`), `pull-closed.json` (`close3.out`), the
`--include` form from `pr1-include.out` (status line, the `Date` header, a
blank line, the body), `runs-success.json`, `runs-failure.json`
(`runs-pr1.json`, `runs-prf.json`), runs in progress and queued from the
stages `poll-prf.log` records, `runs-empty.json` (`{"total_count": 0,
"workflow_runs": []}`), `statuses-empty.json` (`statuses.out`),
`workflows.json` (`workflows.out`) and a `workflows-none.json` of
`total_count` 0; a `--paginate --slurp` answer is a JSON array of the pages
(`paginate-slurp.out`).

Tests in `tests/forge_github.rs`: `state_maps_open_draft_merged_and_closed`,
`an_open_pull_requests_test_merge_is_never_reported`,
`state_reports_the_merge_base_as_base`,
`ci_is_pending_while_a_run_is_queued_or_running`,
`ci_fails_on_a_failed_timed_out_or_cancelled_run_or_a_failed_status`,
`ci_passes_on_a_success`, `skipped_runs_alone_are_none`,
`ci_is_none_with_no_workflow`,
`ci_is_pending_within_the_settling_time_and_none_after_it` (`Date` 119 s and
121 s after `updated_at`), `the_combined_status_is_never_read` (no call's
path ends in `/status`), `a_failure_on_a_later_page_fails_ci` (runs and
statuses each: the first page passes, the second holds the failure or the
pending entry), `wait_returns_when_ci_settles` (`--wait=30s`, pending then
pass: two readings, `pass`), `wait_reports_pending_when_the_duration_passes`
(`--wait=1s`), `a_bare_wait_is_not_read_as_a_duration` (`state 5 --wait`),
`an_invalid_duration_is_an_error`, `a_pull_request_id_must_be_a_number`. In
`tests/forge.rs`: `state_reports_the_revisions_base`,
`wait_on_radicle_returns_at_once` (one reading), and
`todays_callers_are_served_unchanged` (each verb with today's arguments
answers every field it answered before with the same value; `state` adds
`base` only).

Verify: `cargo test --test forge --test forge_github --test forge_project
--test merged --test bridge`, clippy, fmt.

Commit: `Read a GitHub pull request's state, with its checks in ci and a wait for them`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the parser's addition, the wait, Radicle's base, GitHub's snapshot and state.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.4: `propose`

**Covers:** 3

**Files:**
- Create: `tests/fixtures/github/` (the answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:**

The contract's addition to `propose` and the GitHub adapter's proposals
(the spec's "The contract" and `propose`; the plan's Decisions on
identifiers, `--branch`, the pull request's snapshot and the refusals).

The parser: `propose` gains `--branch <name>`, optional, carried in
`Proposal::branch`. Radicle ignores it; nothing else of the Radicle adapter
changes.

GitHub `propose(p)`: head and base full SHAs, a one-line title, the body
read as written; `default_branch()`; `git merge-base --is-ancestor <base>
refs/weforge/default-branch/<b>` (exit 1 is `the base is not on the default
branch`). Without `id`: `branch` required; `GET
repos/<o>/<r>/pulls?head=<o>:<branch>&state=open`; an open pull request at
the proposed head is returned as the result (`{"id", "revision",
"announced": true}`), at another head is `ForgeError::RefusedWith {
reason: "proposal-exists", message: "pull request <n> is open from
<branch>" }`; the branch's tip by `ls-remote` of `refs/heads/<branch>`:
absent or an ancestor of the head (`git merge-base --is-ancestor <tip>
<head>`) is pushed plainly (`<head>:refs/heads/<branch>`); a tip the local
repository holds (`git cat-file -e <tip>^{commit}`) that is not an ancestor
is replaced with `--force-with-lease=refs/heads/<branch>:<tip>`; a tip it
does not hold, or a lease git finds stale, is `branch-taken`; then `POST
repos/<o>/<r>/pulls -f title=<title> -f head=<branch> -f base=<b> -f
body=<body>`; `{"id": "<number>", "revision": <head>, "announced": true}`.
With `id`: `pull(n)`; not open is refused with its status as on Radicle; a
`branch` that differs from its `head_ref` is an error; push the head to
`head_ref`, plainly when the old head is an ancestor and otherwise under a
lease on the old head; `PATCH repos/<o>/<r>/pulls/<n> -f title=<title> -f
body=<body>`; the same answer.

Fixtures from the trial: `pull-opened.json` (`trial/out/pr1.out`), a list
of open pull requests from a branch (an array of `pull-open.json`'s shape,
and `[]`), and the push answers of `push-t1b.err`, `lease-ok.err` and
`lease-stale.err`.

Tests in `tests/forge_github.rs`: `propose_pushes_the_branch_and_opens_a_pull_request`,
`propose_keeps_the_description_as_written` (a Markdown body with paragraphs
and backticks reaches `-f body=` unchanged), `propose_on_github_needs_a_branch`,
`a_base_off_the_default_branch_is_an_error`,
`an_own_earlier_push_is_replaced_under_a_lease`,
`a_tip_never_seen_is_branch_taken`, `a_stale_lease_on_the_branch_is_branch_taken`,
`an_open_pull_request_at_the_same_head_is_returned`,
`an_open_pull_request_at_another_head_is_proposal_exists` (exit 3, the
`message` naming its number), `propose_with_an_id_updates_that_pull_request`,
`a_rewritten_update_leases_the_previous_head`,
`an_update_of_a_closed_pull_request_is_refused`. In `tests/forge.rs`:
`propose_ignores_a_branch_on_radicle` (the same calls with and without
`--branch`).

Verify: `cargo test --test forge --test forge_github --test forge_project`,
clippy, fmt.

Commit: `Propose GitHub pull requests from the change's branch, and recover one already opened`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the parser's addition and GitHub's propose.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.5: `merge` and `delete`

**Covers:** 4

**Files:**
- Create: `tests/fixtures/github/` (the merge and delete answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:**

The merge on GitHub, and the contract's refusal of a merge over a red or
unfinished check on both forges (the spec's `merge` in "The contract" and in
"Each verb", and `delete`; the plan's Decisions on the refusals and the
merge's results).

`mod.rs`: `pub(crate) fn check_ci(state: &Value) -> Result<()>`, refusing
`ci-pending` and `ci-failed`. The Radicle
adapter's `merge` calls `check_ci` after its status check (its `ci` is
always `none`, so nothing it does changes).

GitHub `merge(id)`: `pull(n)` and `state(id)`; merged answers `{"merged_commit"}` without
a call; not open is refused with its status; `check_ci`; `default_branch()`
and a head other than `state.base` is `target-moved`; `GET
repos/<o>/<r>` and the first allowed of `rebase`, `merge` and `squash`
(none allowed is an error); `PUT repos/<o>/<r>/pulls/<n>/merge -f
merge_method=<m> -f sha=<head>`: 200 gives `sha`; 409 is `head-moved`; 405
whose message contains `merge conflicts` is `target-moved`; any other HTTP
refusal is `RefusedWith { reason: "blocked", message: <GitHub's message> }`. Then `default_branch()` again and `git
rev-parse <head>^{tree}` against `<sha>^{tree}`; a difference is the error
`GitHub merged <n> as <sha> onto a default branch that moved: its tree
differs from the tested tree; the merge stands`. Then `DELETE
repos/<o>/<r>/git/refs/heads/<head_ref>` (204, or 422 `Reference does not
exist`, is deleted; anything else is `"branch_deleted": false`).
`{"merged_commit": <sha>, "announced": true, "branch_deleted": <bool>}`.

GitHub `delete(id)`: `pull(n)`; when open, `PATCH ... -f
state=closed`; `DELETE` its branch, 422 being no failure; `{"announced":
true}`.

Fixtures from the trial: `merge-ok.json` (`m-rebase.out`), `merge-commit.json`
(`m-merge.out`), the 409 (`m-stale.*`), the conflict 405 (`m-conflict.*`),
the draft 405 (`m-draft.*`), the delete answers (`del-t1.*`,
`del-t1-again.*`), and settings variants of `repo.json` with rebase, then
merge commits, disallowed.

Tests in `tests/forge_github.rs`: `merge_rebases_where_the_repository_allows_it`,
`merge_uses_a_merge_commit_when_rebase_is_not_allowed`,
`merge_squashes_only_when_nothing_else_is_allowed`,
`merge_refuses_pending_ci_without_asking_github`,
`merge_refuses_failed_ci_without_asking_github`,
`merge_refuses_target_moved_before_asking`,
`a_moved_head_is_head_moved`, `conflicts_are_target_moved`,
`a_draft_or_a_rule_is_blocked_with_githubs_message` (the draft's 405 and a
403 `Repository rule violations found`),
`the_tree_is_compared_with_the_returned_commit_not_the_tip` (the default
branch's tip after the merge is a later commit; success),
`a_tree_that_differs_is_an_error_that_says_the_merge_stands`,
`an_already_merged_pull_request_is_reported_without_a_call`,
`a_branch_that_cannot_be_deleted_is_reported_not_failed`,
`delete_closes_and_removes_the_branch`,
`delete_of_an_absent_branch_is_no_failure`. In `tests/forge.rs` the
existing merge tests pass unchanged; since the Radicle adapter's `ci` is
always `none`, its check is the unit test
`check_ci_refuses_pending_and_failed_and_passes_pass_and_none` in
`mod.rs`.

Verify: `cargo test --test forge --test forge_github --test merged`, clippy,
fmt.

Commit: `Merge GitHub pull requests by the repository's own method, never over unfinished or failed checks`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the check, the refusal's form, GitHub's merge and delete.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.6: `review` and `reviews` on both adapters

**Covers:** 5

**Files:**
- Create: `tests/fixtures/github/` (comments and permissions), `tests/fixtures/radicle/` (reviews and delegates)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:**

The contract's two review verbs (the spec's `review` and `reviews` and "Where
a review is recorded"; weforge-commons' ADR 0023; the plan's Decision on
the review's record).

Parser: `review <id> --head <commit> --verdict accept|reject --fingerprint
<64 hex> --body-file <file>` and `reviews <id>`; the trait gains `fn
review(&self, review: &Review) -> Result<Value>` (`pub struct Review<'a> {
id, head, verdict: Verdict, fingerprint, body_file }`) and `fn
reviews(&self, id: &str) -> Result<Value>`. `mod.rs`: `review_record` and
`read_review_record` as the Decision gives them, and unit tests of both,
including a body that itself begins with a review line (only the record's
own first line is read).

GitHub `review`: `pull(n)` and `state`; not open is refused with its status; a head other
than `--head` is `head-moved`; `POST repos/<o>/<r>/issues/<n>/comments -f
body=<record>`; `{"announced": true}`. GitHub `reviews`: `gh api
--paginate --slurp -X GET
repos/<o>/<r>/issues/<n>/comments?per_page=100`, flattened; each comment
whose body reads as a record is reported with `user.login` as author; it
counts when that is the settings' `bot_login` (an installation token cannot
call `GET user`) or `GET
repos/<o>/<r>/collaborators/<author>/permission`'s `permission` is `admin`
or `write` (one read per author). `author_association` is never read.

Radicle `review`: the patch object; its latest author revision (as
`state`); a revision `oid` other than `--head` is `head-moved`; `rad patch
review <patch> --revision <revision id> --accept|--reject -m <record>`; `{"announced":
<announce()>}`. Radicle `reviews`: `rad self --did`; `rad inspect
--delegates`; for each revision in the timeline's order, each entry of its
`reviews` map: `author.id`, `verdict` and `summary`; a summary that reads as
a record gives its verdict, head and fingerprint, any other is reported with
Radicle's `verdict`, the revision's `oid` and `"fingerprint": null`; it
counts when the author is the running DID or a delegate. Capture Radicle
1.10's shapes for the fixtures by reading, never writing, in the rig's
checkout (`/var/home/pentaxis93/src/weforge-method`): `rad self --did`, `rad
inspect --delegates`, and `rad cob show` of a merged patch that carries a
review (`rad patch list --merged` names them).

Fixtures: `comments.json` (`trial/out/comments-list.out` as a page, and a
second page), `comment.json` (`pr1-c.out`), `permission-admin.json`
(`perm-self.out`), `permission-none.json` (`perm-other.out`), and the
App's comment as the App's trial captured it, its author
`pentaxis93-weforge[bot]`; Radicle's captured as above.

Tests: in `tests/forge_github.rs`, `review_writes_the_fixed_part_and_the_body`,
`review_refuses_a_moved_head`, `reviews_reads_only_comments_that_carry_the_record`,
`a_review_by_the_factorys_app_counts` (its author the settings'
`bot_login`, with no call to `GET user`),
`a_review_by_an_account_with_write_access_counts`,
`a_review_by_an_account_without_write_access_does_not_count`,
`the_comments_association_is_not_read` (a comment marked `COLLABORATOR`
whose author reads `none` does not count), `reviews_reads_every_page`; in
`tests/forge.rs`, `radicle_review_records_on_the_revision_at_the_head`,
`radicle_review_refuses_a_moved_head`,
`radicle_reviews_report_verdict_head_fingerprint_and_author`,
`a_radicle_review_before_the_record_has_no_fingerprint`,
`a_delegates_review_counts_and_anothers_does_not`.

Verify: `cargo test --test forge --test forge_github`, clippy, fmt.

Commit: `Record and read reviews through the forge contract, each naming itself as the factory's own`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the record's form, the verbs on both adapters, the parser.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.7: the callers

**Covers:** 6

**Files:**
- Create: `skills/forge/SKILL.md`
- Modify: `assets/workflows/publish/propose.md`, `assets/workflows/publish/merge.md`, `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `skills/README.md`, `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md`, `tests/publish.rs`, `tests/skills.rs`, `tests/fragment.rs`, `tests/hand.rs`

**Brief:**

Every caller that reaches the forge goes through the verbs (the spec's "The
callers"; weforge-commons' ADRs 0020, 0022 and 0023). These files are
re-poured by the arc's sixth to eighth changes before this build; apply each
change below to the text as you find it.

- **Publish, `push`** (`propose.md`): every `weforge-forge propose` the step
  runs, new or with `--id`, passes `--branch <slug>`, the slug from
  `weforge.publish.slug`; the step waits for nothing.
- **Publish, `open-pr`** (`merge.md`): wherever the step reads `weforge-forge
  state <id>` before deciding whether to merge, on a first run and on a
  resume, it reads `weforge-forge state <id> --wait`, given at least 360
  seconds to finish as a command; a `ci` still `pending` when it returns, or
  `fail`, uses the step's existing park handler. A `merge` refused
  `ci-pending`, `ci-failed` or `blocked` parks the same way, its reason (and
  the `message` with `blocked`) recorded. The wording stops assuming
  Radicle: a merge "advances the target", nowhere "fast-forwards" it, and
  `announced` says whether the forge took the write, not whether seeds did.
  The confirmation after the merge (`state` reads `merged`, the commit
  agrees, the head is the tested head, `ci` `pass` or `none`) is unchanged.
- **`ship`** (`skills/ship/SKILL.md`): forge-neutral, naming no forge's
  command. It reads the proposal with `weforge-forge state <id>` (its `base`
  and `head` give the fingerprint's range, the command unchanged),
  publishes a rewrite with `propose --id <id> --branch <slug>`, decides
  whether to review from `reviews <id>` (a counting accepting review whose
  head's fingerprint equals the current one, and no counting rejecting one),
  records its review with `review <id> --head <head> --verdict accept
  --fingerprint <hex> --body-file <summary>`, waits with `state <id>
  --wait`, merges with `merge <id>`, and publishes a delivery's tag with
  `push-ref refs/tags/<tag>`. After the merge it tells the tested head from
  the merged commit, which on GitHub differ after a rebase, a merge commit or
  a squash (the trial's rebase wrote `d378a8e` for the tested `8234d18`): it
  runs `weforge-forge default-branch`, which fetches the default branch,
  checks that the merge's `merged_commit` is that branch's head or an
  ancestor of it, brings the main checkout up with `git merge --ff-only
  <merged_commit>` in place of today's `"$HEAD"`, and runs delivery, and
  makes a delivery's tag, from the merged commit checked out in the
  proposal's worktree. On Radicle the two are the same commit and nothing
  it does changes. On `target-moved` it rebases, proposes the
  revision and reviews what changed, as now; on `blocked` it stops and
  reports GitHub's message. The issues a change resolves: on Radicle as the
  `radicle` skill's "Issues" describes; on GitHub the description's closing
  keywords (`Closes #<n>`). The description's "open patch" becomes "open
  proposal" where it means either forge.
- **The forge skill** (`skills/forge/SKILL.md`, new): front matter `name:
  forge`, a description beginning "Use when proposing, updating, reading back,
  reviewing, merging or withdrawing a change on a project's forge, or pushing
  a branch or a tag to it". It teaches the nine verbs with their arguments,
  answers and refusals; that `--repo` is the change's worktree and the forge
  is the project's file's; proposing and updating; reading back; reviewing
  (the record's fixed part and what it claims); merging after `state
  --wait`; withdrawing with `delete`; pushing a branch with `push-ref
  refs/heads/<slug>` before a proposal exists, a rewrite after that being
  published by `propose`, which leases the change's own branch; pushing a
  tag; and recovering after an interruption by `state`, never by repeating a
  write. It states the boundary: on GitHub the factory acts as its owner's
  App and writes only to the repositories the App is installed on; a
  refusal `not-installed` is the owner's to resolve in the App's settings,
  and the session reports it and does not work around it; and in anyone
  else's repository it files no issue, pull request or comment, which the
  operator files by hand.
- **The `radicle` skill:** keeps inspecting a repository beneath the
  contract when something must be diagnosed (`rad self`, `rad inspect`, `rad
  patch list`, `rad patch show`, `rad patch diff`, `rad cob show`, `rad patch
  cache`), "Issues" and "Issues and beads" with the resolving comment and
  `rad issue state --solved` that "Merge a patch" carried, and the notes on
  patches that keep commits retrievable and on a replaced history. "Open a
  patch", "Update a patch", "Merge a patch", the deleting commands of
  "Patches that will not be merged", "Read back" and "Record a review" leave
  it; where it needs a patch opened, merged, read or reviewed it names the
  forge skill. It names the one-path test's allowed commands as the only
  `rad` commands a session runs. Its description says it is Radicle's issues
  and inspection.
- **`skills/README.md`:** a row for `weforge-method.forge`, and the
  `radicle` row's purpose as above.
- **The Mayor's fragment:** in the part where it says every forge operation
  goes through `weforge-forge`, the form for merging a hand's branch, each
  with the hand's worktree as `--repo`: `weforge-forge default-branch` for
  the base; `propose --head <head> --base <base> --title "<slug>: <summary>"
  --body-file <file> --branch <slug>`; `state <id> --wait`; `merge <id>`;
  and that a hand publishes its branch with `weforge-forge push-ref
  refs/heads/<slug>`, which the Mayor's briefs tell it.
- **The hand's prompt:** one sentence: a hand reaches the forge only through
  `weforge-forge`, as the forge skill teaches, and publishes its branch with
  `weforge-forge push-ref refs/heads/<slug>`.

Tests: `tests/publish.rs` asserts `--branch` on every propose,
`--wait` on the merge step's reads, the parks for `ci-pending`, `ci-failed`
and `blocked`, and no "fast-forward" in `merge.md`; `tests/skills.rs`
asserts the forge skill's front matter, the nine verbs, the boundary
sentence and `not-installed`, that `ship` names no `rad`, `gh` or `git push` and names
`reviews`, `review`, `state --wait`, `merge` and `push-ref`, and that it
fast-forwards the main checkout to `merged_commit` and names no `--ff-only
"$HEAD"`; and moves
`radicles_merge_comment_names_the_slug` to the "Issues" section's text;
`tests/fragment.rs`'s `the_fragment_keeps_forge_operations_behind_the_contract`
allows `push-ref refs/heads/<slug>` alone of the `refs/` it forbids and
asserts the four commands of the merge form; `tests/hand.rs` asserts the
hand's sentence.

Verify: `cargo test --test publish --test skills --test fragment --test hand
--test links`, clippy, fmt.

Commit: `Bring publish, ship, the Mayor and the hands through the forge contract, and add the forge skill`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: rewrite the prompts, the skills, the fragment and the hand's prompt.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.8: the documents, the record and the test that there is one path

**Covers:** 7

**Files:**
- Create: `tests/one_path.rs`, `docs/adr/<NNNN>-every-forge-operation-goes-through-the-forge-contract-to-the-forge-a-project-names.md`
- Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md`, `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`

**Brief:**

The pack says what it now is and proves that there is one path (the spec's
"The check that there is one path" and "Findings this change takes"; the
plan's Decision on the one-path test).

`tests/one_path.rs` as the Decision gives it, with a test
`no_prompt_skill_or_fragment_reaches_a_forge_but_through_weforge_forge`, a
test `the_allowed_commands_are_the_radicle_skills_alone` (each allowed
command appears in that skill, and an allowed line elsewhere fails), and a
test that the scan reads at least one file in each directory that exists.
If it finds a command the earlier tasks left, move it to the contract in
this task.

The record, at the next free number at the build, Proposed: every forge
operation of the pack goes through `weforge-forge`, which reads the forge
from the project's `.weforge/config.toml` and has one adapter per forge,
Radicle and GitHub; on GitHub the adapter drives `gh` and git over HTTPS
with `gh`'s helper alone; reviews go through the contract; and the one-path
test holds it. It cites weforge-commons' ADRs 0020 to 0023 and 0033. ADR 0020 of this
repository gains `Amended <date> by [ADR NNNN](<file>): the bridge publishes
to the forge the scope's repository names, through the contract.`

The README: the sentence that every forge operation goes through
`weforge-forge` stays and is true; what each name chooses: the project's
file names the forge, `--forge` overrides it for a test, and
`WEFORGE_FORGE_CMD` names the program the bridge and the merged check run;
the two adapters; on GitHub, the factory's own App, registered and
installed by its owner with `weforge-github-register`, acting with the
minter's tokens and never with a login of the owner's, its commits naming
the App's bot (so they stop counting toward the owner's own activity); that
the App's key is held by the minter's account apart from the workers', in
every form, and that until the release's gate that the workers hold no root
lands, a session that escalates can read it; the boundary, as the forge skill states it; and that a repository rule
requiring an approval is now a wall the owner can raise, since the App
cannot approve its own pull request. `docs/delivery.md`: the GitHub adapter
needs `gh` on the host, the minter's timer and the factory's settings for
GitHub, and a change that alters the contract's verbs moves the
pin only after the programs are installed. `docs/roadmap.md`: the two
forges as current capability. `AGENTS.md`'s first paragraph: a change is
merged on the forge the project names, Radicle for this repository.

Verify: `cargo test --test one_path --test links --test pack --test skills`,
clippy, fmt; then `nix flake check` detached, its log under
`/var/mnt/scratch/github-adapter/`, passing.

Commit: `Record that every forge operation goes through the forge contract to the forge a project names, and test that there is one path`.

- [ ] **Step 1: write the test**; expected: pass or name what remains.
- [ ] **Step 2: the record, the amendment and the documents.**
- [ ] **Step 3: run the tests, clippy, fmt and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.9: the minter

**Covers:** 8

**Files:**
- Create: `src/bin/github_token.rs` (the binary `weforge-github-token`), `src/github_token.rs`, `tests/github_token.rs`
- Modify: `Cargo.toml`, `src/lib.rs`, `flake.nix` (the binary installed with the others)

**Brief:**

The minter (the spec's "The credential and its boundary", the minter; the
plan's Decisions on the settings and the token file). It reads the
factory's settings for GitHub, then the key at `key_path`, and nothing else
reads that path in the pack. It makes a JWT, RS256, with `iat` 60 seconds
in the past, `exp` 540 seconds after now and `iss` the settings'
`client_id`; asks `POST app/installations/<installation_id>/access_tokens`
with the body's `permissions` naming every permission the App holds,
repository creation among it, by the names the App's trial reads in the
installation's answer (naming them narrows nothing today; it keeps a later
widening of the App's permissions from reaching the sessions unasked); and
writes the token and its `expires_at` to a temporary file beside
`token_file`, mode 0440, then renames it over `token_file`. The JWT reaches
GitHub in the request's header, read by the HTTP call from a file or a pipe
of the minter's own and never from an argument; how the call is made (`gh
api` with the JWT as `GH_TOKEN` in its environment, or `curl -H @-`), and
how the JWT is signed (a crate, or the host's `openssl` reading the key
from its path), are the builder's within ADR 0014, with no token, JWT or key
on any command line. It prints, on success, the expiry alone; on failure,
GitHub's message without the request.

Tests in `tests/github_token.rs`, against the test double: the JWT's three
claims and its header (`alg` RS256), read back by verifying it with the
test key's public half; the request's path and its `permissions`; the token
file replaced whole and of mode 0440; no argument of any call holding the
key, the JWT or the token; a missing key, an unreadable one and GitHub's
refusal each an error that prints no secret.

Verify: `cargo test --test github_token`, clippy, fmt.

Commit: `Add the minter, the one reader of the factory's GitHub App key`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the minter.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.10: the App's registration

**Covers:** 9

**Files:**
- Create: `assets/github/manifest.json`, `src/bin/github_register.rs` (the binary `weforge-github-register`), `src/github_register.rs`, `tests/github_register.rs`, `commands/identity/` (the command `gc weforge-method identity`), `tests/identity.rs`
- Modify: `Cargo.toml`, `src/lib.rs`, `flake.nix`, `README.md`, `src/hand.rs`

**Brief:**

The registration (the spec's "Registering and installing the App"). The
manifest: `name` `<owner's login>-weforge` filled in at run time from the
login the owner gives as the command's one argument (only to propose the
name; the settings take the login GitHub returns), `url` WeForge's site,
`description` that it is the owner's WeForge factory, `public: false`, no
`hook_attributes` and no events, `default_permissions` as Task 4.9's with
`administration` absent, and `redirect_url` `http://127.0.0.1:<port>/`.
The command: a random state of 32 bytes in hex; the link to the site's page
(Task 3a.1) with the manifest and the state in its fragment, printed and
opened with `xdg-open` where one exists; a listener on the loopback port
for one request, and at the same time a prompt for the pasted address;
the state checked, the code taken from either, and `POST
app-manifests/<code>/conversions` made at once (no token needed), its URL
given to the HTTP call on standard input and never as an argument; the
answer's `pem` written to the key's path, mode 0400 in a directory of mode
0700, refusing to replace a key already there without `--replace-key`, and
its `client_secret` and `webhook_secret` discarded unwritten and unprinted;
the App the answer describes compared with the manifest (its permissions,
its events, its `redirect_url` and `public`), and on any difference the
command stops, writes nothing more, and tells the owner to delete that App
in their settings; then every field of the settings written, at the path of
the Decisions' rule for the account it runs as, or the path `--settings`
names where the minter's account is not the workers' (on Babbie,
`/etc/weforge/github.toml` is declared by weforge-infra from what the
command prints): `client_id`, `slug`, `owner.id` as `owner_id`, `owner.login` as `owner_login`,
`bot_login`, `bot_id` from `GET users/<slug>[bot]`, `key_path` (by default
`.local/state/weforge/github/app-key.pem` under the passwd home), `token_file`
(by default `$XDG_RUNTIME_DIR/weforge/github/token`, and on Babbie
`/run/weforge-github/token`) and `gh_config_dir`; the installation page
printed; then every 5 seconds for 10 minutes, `GET
users/<owner_login>/installation` with the App's JWT until it answers,
`installation_id` written, the minter run once, and the installation's
repositories printed. The code and the key are never printed or written but
to the key file, and the prompt says that the address pasted must not be
sent anywhere else. The command runs as the minter's account, which alone
can read the key, and it signs the JWT for the installation's wait with the
minter's own code.

The same task adds `gc weforge-method identity --repo <path>`: when the
project's file names GitHub it writes `user.name` `<bot_login>` and
`user.email` `<bot_id>+<bot_login>@users.noreply.github.com` into the
repository's own git configuration, and for a project on Radicle it does
nothing; the hand command runs it on the repository it is given. Its tests:
both forges, and a hand's worktree taking the identity from its
repository.

Tests in `tests/github_register.rs`, against the test double and a loopback
client: the manifest's fields; the link's fragment; a wrong state refused;
the code from the redirect and the code from a pasted address each
exchanged once; the key's file and mode; a key already there kept; the
settings written; the wait for the installation and its time limit.

The README gains the owner's four steps and that a key is replaced from the
App's settings, never restored from a copy.

Verify: `cargo test --test github_register --test links`, clippy, fmt; then
`nix flake check` detached, its log under `/var/mnt/scratch/github-adapter/`,
passing.

Commit: `Register the factory's GitHub App from the pack's manifest`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the manifest and the command.**
- [ ] **Step 3: run the tests, clippy, fmt and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.11: `create-repository`

**Covers:** 10

**Files:**
- Create: `tests/fixtures/github/` (the creation's answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:**

The contract's verb for a new repository (the spec's `create-repository`,
added by the revision of 2026-11-18, since the operator requires that the
agents can create repositories). Parser: `create-repository <name>
--private|--public [--description-file <file>]`, one of the two flags
required, with `--forge github` and no `--repo`; the trait gains `fn
create_repository(&self, request: &NewRepository) -> Result<Value>`. GitHub:
the name checked against `[A-Za-z0-9._-]+`; `POST user/repos -f name=<name>
-F private=<bool> [-f description=<text>]`; 201 answers `{"repository":
"<owner>/<name>", "url": "https://github.com/<owner>/<name>.git"}` from the
answer's `full_name` and `clone_url`; a 422 whose errors say the name
already exists is refused `exists`. The environment and the token are Task
4.2's; with no `--repo`, the adapter builds them without a checkout.
Radicle: `{"error": "create-repository is GitHub's"}`. The forge skill
(Task 4.7) already teaches it; this task adds its test there if Task 4.7
did not.

Fixtures from the App's trial's `POST user/repos` (Part 3b, Step 2): the
201 answer reduced to `full_name`, `clone_url` and `private`, and the 422.

Tests: in `tests/forge_github.rs`,
`create_repository_makes_a_private_repository_in_the_owners_account`,
`create_repository_needs_a_visibility`,
`a_name_that_exists_is_refused_exists`,
`create_repository_needs_no_checkout`; in `tests/forge.rs`,
`radicle_has_no_create_repository`.

Verify: `cargo test --test forge --test forge_github`, clippy, fmt.

Commit: `Create a repository in the owner's account through the forge contract`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the verb on both adapters and the parser.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

### Part 5: delivery

The merged pack reaches Babbie's programs, the minter takes the
fine-grained token's place, and then the city's pin moves (the spec's part 5 and "The programs
and the pack move together"; `docs/delivery.md`). After part 4 merges. The
part is in the city's scope beneath the change's epic; its weforge-infra
task is in that rig's scope. The part is done when Babbie runs the merged
programs, the adapter answers as the App with the minter's token, the
fine-grained token is revoked, and the city is pinned at part 4's merge.

**Requirements**

1. Babbie's interior takes part 4's merged commit.
2. The minter runs as a user of its own with the App's key, leaving a token
   the operator's account can read and not write; the fine-grained token's
   secret is removed and the token revoked.
3. The city's packs are pinned at part 4's merged commit after the
   programs are installed.

#### Task 5.1: pentaxis93-nix-config, the input

**Covers:** 1

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
public, default branch `main`, not a rig; a hand (`gc weforge-method hand
city github-adapter --repo /var/home/pentaxis93/src/pentaxis93-nix-config
--no-attach`), branch `github-adapter`.

- [ ] **Step 1: the input.** `flake.nix`'s `weforge-method` `rev` to part 4's
      merged commit; `nix flake lock --update-input weforge-method` (through
      weforge-infra's `bin/nix` with `WEFORGE_INFRA_EXTRA_CHECKOUT="$PWD"`,
      as the repository's `AGENTS.md` says). `git diff` shows the `rev` and
      `flake.lock` alone.
- [ ] **Step 2: the checks.** `free -m`; `tests/run --quick`, then
      `tests/run`, one at a time, detached, logs under
      `/var/mnt/scratch/github-adapter/part-5/`; every check passes, `babbie`
      among them.
- [ ] **Step 3: commit and hand over.** Commit `Take the WeForge pack with
      the GitHub adapter`; `git branch -vv` shows the branch tracking
      nothing; publish the branch by the form the Mayor's brief gives (the
      fragment in force at the time); note the head on the bead and mail the
      Mayor, who merges it by the fragment's form then in force.

#### Task 5.2: weforge-infra, the minter, the pin and the deploy

**Covers:** 2

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, private,
default branch `main`, rig `weforge-infra` (prefix `wi`); a hand (`gc
weforge-method hand weforge-infra github-adapter --no-attach`), branch
`github-adapter`, after Task 5.1 merges; subjects in the repository's form
(`<area>: <summary>`). The task is in weforge-infra's scope. It amends what
part 2 placed: the fine-grained token's secret gives way to the minter.

- [ ] **Step 1: the minter.** On Babbie, beside Task 3a.2's user
      `weforge-github` and its state directory, which holds the key the App's
      trial wrote: a oneshot unit running `weforge-github-token` as that
      user, with a timer every 30 minutes and once at boot; the token file
      `/run/weforge-github/token`, its directory of mode 0750 owned by
      `weforge-github` with a group of its own, `weforge-github-token`, of
      which the operator's account is the only other member, the file 0440;
      and the factory's settings for GitHub at `/etc/weforge/github.toml`,
      from the App's trial's answers (none of it secret), which every
      account reads by the Decisions' rule. weforge-infra holds no copy of the key; its
      operations guide says where the key is, that it is never copied, and
      that a lost key is replaced from the App's settings and written in as
      `weforge-github`. Checks in `os/checks.nix`: the unit's user, the
      timer, the file's and the directory's modes.
- [ ] **Step 2: the token's retirement.** The secret `github_factory_token`,
      its check in `os/checks.nix`, its fixture, its line in the operations
      guide and its entry in the prerequisites are removed, in the same
      branch, so that the deploy that brings the minter takes the token away.
- [ ] **Step 3: the pin.** The `pentaxis93-nix-config` input to Task 5.1's
      merged commit, locked with weforge-infra's Nix; weforge-infra's
      `guest-babbie` check passes.
- [ ] **Step 4: commit and hand over** as Task 5.1's Step 3.
- [ ] **Step 5: the deploy from a workstation,** by the Mayor, as
      loop-in-city's Task 3.4 ran it: the proposal through door 3 with a
      24-hour deadline, then over `ssh oreb` (or `ssh mani`), detached,
      weforge-infra's deploy of `metal-1`, skipping its checks, under
      `systemd-run --user --unit weforge-deploy-github-adapter`, read until
      `Deployment confirmed.` with no rollback line.
- [ ] **Step 6: the check.** After Babbie is back, as `pentaxis93`: `command
      -v weforge-forge` prints a path and `weforge-forge --help` lists
      `review` and `reviews`; `stat -c '%U %a' /run/weforge-github/token`
      prints `weforge-github 440`; `test -r
      /var/lib/weforge-github/app-key.pem` fails; `weforge-forge --repo
      /var/mnt/scratch/github-adapter/app-trial/checkout default-branch`, the
      App's trial's checkout, answers `main`;
      `systemctl --user is-active gascity.service` prints `active`. The
      token's content is never read for the check.
- [ ] **Step 7: the token revoked and the stored login removed (the
      operator's acts).** The Mayor asks the operator by door 3, with
      `waits`, now that Babbie's App has passed its check, to revoke the
      fine-grained token on GitHub and delete it from where they keep it,
      and to remove the GitHub login stored in their account on Babbie
      (`~/.config/gh/hosts.yml`), because Babbie becomes the factory's
      machine and the factory's path uses no credential of the owner's
      (their decision of 2026-11-18, about 06:32Z). The answer is recorded on the part; neither the token nor
      the login's content is read for it.

#### Task 5.3: the city's pin

**Covers:** 3

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city's own; the
Mayor's, or publish's where the arc's seventh change has built the pin's
move, after Task 5.2's check, never before.

- [ ] **Step 1: the move,** delivery's step 3 to part 4's merged commit, with
      `gc lint .` and `gc doctor --check weforge-method:formulas-win` and
      `--check weforge-superpowers:formulas-win` passing; restore on a
      failure.
- [ ] **Step 2: commit, merge and reload** as the city's procedure directs;
      `gc formula --rig weforge-method show publish --json` names the step
      `publish.push`; record the pin's commit on the part and close it.

### Part 6: the documents elsewhere

After Task 5.3. Hands, one per repository. The part is in the city's scope;
its weforge-commons task is in that rig's scope. The part is done when both
are merged.

**Requirements**

1. The city's `AGENTS.md` says delivery is by the forge a repository names,
   the Mayor's briefs give a hand `weforge-forge push-ref` for its branch,
   and the city's prompt and orders are read for a second path, the result
   recorded on the part.
2. weforge-commons' CONTRIBUTING says delivery is by the forge a repository
   names, and keeps its Radicle forms for the repositories that name
   Radicle.

#### Task 6.1: weforge, the city

**Covers:** 1

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, public, default
branch `main`; a hand, branch `github-adapter`.

- [ ] **Step 1: the `Delivery:` line** of `AGENTS.md`: by the forge the
      repository names, through `weforge-forge`.
- [ ] **Step 2: the briefs.** The Mayor's brief templates and any standing
      brief under the city's `docs/` that tell a hand to `git push` its
      branch say `weforge-forge --repo <worktree> push-ref refs/heads/<slug>`.
- [ ] **Step 3: the reading.** `city.toml`, `pack.toml`, the city's prompt
      and every file under its `orders/`, `formulas/` and
      `template-fragments/` read with the one-path test's three patterns
      (`grep -nP`, which reads them as written); each finding moved to the contract in this branch, or
      recorded on the part as none. Commit `Deliver by the forge each
      repository names, through the forge contract`; hand over as Task 5.1's
      Step 3.

#### Task 6.2: weforge-commons, CONTRIBUTING

**Covers:** 2

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`); a hand, branch
`github-adapter`; the task is in weforge-commons' scope.

- [ ] **Step 1: CONTRIBUTING.** Where it says delivery is by Radicle
      patches: delivery is by the forge the repository names, through the
      WeForge pack's forge contract; its Radicle forms stay, said of the
      repositories that name Radicle, as every WeForge repository does.
      Commit `Say that delivery is by the forge a repository names`; hand
      over as Task 5.1's Step 3.

### Part 7: the drill

The GitHub lifecycle proven on the scratch repository, on the delivered pack
(the spec's part 7 and Completion). The Mayor's, with hands where named,
after Task 5.3. The part is in the city's scope; its tasks in this order.
The part is done when the four proofs and the owner's approval are
recorded and the rig is gone.

**Requirements**

1. A change of at least two chained tasks, slung through the loop in the
   scratch rig, merges as a pull request with Actions' result read through
   `ci` and waited for.
2. A hand delivers work as a pull request through `ship`, its review
   recorded and read back.
3. The Mayor merges a hand's branch by the fragment's form.
4. The bridge publishes the rig's planning store to the repository; a
   replace under a lease is accepted and read back, and one under a stale
   lease is refused.
5. The operator approves one of the App's pull requests on GitHub, and
   every pull request, comment, review and commit of the drill is the
   App's.
6. The rig leaves in the spec's order, and the operator deletes the
   repository.

#### Task 7.1: the rig

- [ ] **Step 1: the checkout,** with no credential but the App's: `git init
      /var/home/pentaxis93/src/weforge-adapter-trial`, then in it `git remote
      add origin https://github.com/pentaxis93/weforge-adapter-trial.git`,
      then `weforge-forge --forge github --repo <it> default-branch`, which
      fetches `main` as the App, and `git checkout -b main
      refs/weforge/default-branch/main`. These are setup steps of the
      Mayor's, held in no skill, prompt, order, fragment or script, the
      files the one-path test and Task 6.1 read. Its `.weforge/config.toml`
      names `github`, `weforge-forge --repo <it> default-branch` answers
      `main`, and `gc weforge-method identity --repo <it>` gives it the
      App's commit identity.
- [ ] **Step 2: the rig,** added as the city's procedure adds one, with the
      four imports, and named in the bridge's allowlist
      (`WEFORGE_BRIDGE_PUSH`); `gc doctor --check
      weforge-method:formulas-win` passes for it. Record the rig's prefix on
      the part.

#### Task 7.2: a hand's work through `ship`

**Covers:** 2

- [ ] Once the Mayor has made Task 7.4's part and its two tasks in the
      scratch rig's scope (Left to the Mayor), a hand in the scratch rig
      (`gc weforge-method hand weforge-adapter-trial github-adapter-drill
      --no-attach`), charged to write that part's build inputs under
      `docs/superpowers/builds/github-adapter-drill/` in the forms of
      weforge-method's `docs/superpowers/builds/`, naming those beads, and
      to deliver them
      with `/weforge-method.ship`: proposed with `--branch`, reviewed, its
      review recorded with `review` and read back with `reviews` (one
      counting accepting review at the head), checks waited for, merged.
      Record the pull request's number, the review's record, the `ci` read
      and the merged commit on the task.

#### Task 7.3: the Mayor merges a hand's branch

**Covers:** 3

- [ ] A hand in the scratch rig makes one commit (`AGENTS.md`'s line naming
      the drill) and publishes its branch with `weforge-forge push-ref
      refs/heads/<slug>`; the Mayor merges it by the fragment's form
      (`default-branch`, `propose --branch`, `state --wait`, `merge`).
      Before the merge, Task 7.6. Record the pull request, the method GitHub
      used, the merged commit, and that the pull request, its comment and
      its commits are the App's.

#### Task 7.4: the dispatched part

**Covers:** 1

- [ ] The part, its two tasks chained in the scratch rig's scope, slung by
      the Mayor through `superpowers-build-from-convoy` with `push=true` and
      `open_pr=true` and `artifact_root=docs/superpowers/builds/github-adapter-drill/`.
      Task one: `src/lib.rs` gains `pub fn sub(a: u64, b: u64) -> Option<u64>`
      (`a.checked_sub(b)`) with a test of both outcomes; commit `Add sub`.
      Task two, blocked by the first: `pub fn mul(a: u64, b: u64) ->
      Option<u64>` (`a.checked_mul(b)`), with a test, and the README's line
      naming the three functions; commit `Add mul and name the functions`.
      Each brief carries `Checks: cargo test` and that the forge is the
      project's file's. Publish proposes one pull request from the slug's
      branch, waits for Actions with `state --wait`, merges it; record the
      pull request, the `ci` it read and when, the merge's method and commit,
      that its commits are the App's, and the rig left clean. Publish
      records no review comment on the dispatched path until owner-merge
      adds one (Left to the Mayor).

#### Task 7.5: the planning store

**Covers:** 4

- [ ] **Step 1: the publish.** A bridge run with the rig in its allowlist
      prints the rig's scope published; its record names the commit of
      `refs/dolt/data` it pushed, `A`, and the commit's parent in the store's
      history, `P`, is read locally (`git rev-parse A^`).
- [ ] **Step 2: the replace.** With the rig out of the bridge's allowlist
      for Steps 2 to 4, so that no run pushes between them: the local
      `refs/dolt/data` set to `P` (`git update-ref refs/dolt/data P A`);
      `weforge-forge --repo <the rig's checkout> push-ref refs/dolt/data
      --lease A` answers exit 0 with `"replaced": A`, the adapter having read
      the ref back as `P`.
- [ ] **Step 3: the stale lease.** The same command again, `--lease A`, now
      that GitHub holds `P`, answers exit 3, `{"refused": "stale-lease",
      "held": P}`.
- [ ] **Step 4: the restore.** The local ref set back to `A` (`git update-ref
      refs/dolt/data A P`); `weforge-forge ... push-ref refs/dolt/data` (a
      fast-forward from `P`) answers exit 0; the rig rejoins the allowlist
      and the next bridge run passes. Record the four answers on the task.

#### Task 7.6: the owner's approval

**Covers:** 5

- [ ] The Mayor asks the operator by door 3, with `waits`, to approve on
      GitHub the pull request of Task 7.3 before the Mayor merges it, which
      shows that the owner, not being its author, can approve the App's
      pull request. Record the review GitHub shows. The boundary test that
      this task held in the first design is the App's trial's (Part 3b,
      Step 3).

#### Task 7.7: the teardown

**Covers:** 6

- [ ] The rig leaves the bridge's allowlist, then the city; one run of the
      bridge and one of `wake-sweep` pass without it; the evidence is
      recorded on the epic; the Mayor tells the operator the repository may
      be deleted (door 3, `waits`), and the operator deletes it.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 4, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/github-adapter/{requirements,implementation-plan,tasks}.md`, rewritten from the amendment of 2026-11-18, status `approved`; the arc's eighth change closed; Part 3b recorded | `docs/superpowers/builds/github-adapter/` |
| 7.4, weforge-adapter-trial | Task 7.2 merged: `docs/superpowers/builds/github-adapter-drill/{requirements,implementation-plan,tasks}.md` | `docs/superpowers/builds/github-adapter-drill/` |

Part 4 is slung with the fragment as it stands at the sling (`--on
<continuation>`, the seven `--var`s, the inherited `drain_policy=separate`),
its convoy holding Tasks 4.1 to 4.11 in order.

## The beads, before the merge

This planning session creates part 4 and its eight tasks in weforge-method's
scope, with the fragment's command forms, before the Mayor merges this
branch, so that `tasks.md` names its beads on `main`: the part an epic
labelled `github-adapter` and `member:weforge-method` at P1 with no parent,
each task a child with `--no-inherit-labels -l github-adapter -p 1` and its
brief from this plan as its description (the brief with the Global
Constraints and the Decisions), and `bd dep add <later> <earlier>` in plan
order. In the city's scope it creates parts 5, 6 and 7 as children of the
change's epic, labelled `github-adapter`, at P1, with their tasks that are
not in a rig's scope (5.1, 5.3, 6.1, 7.1 to 7.7) as their children, chained
in plan order within each part. Tasks 5.2 and 6.2 are their rigs' and the
Mayor's to create (Left to the Mayor).

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 4 | weforge-method | wm-o1l1a |
| Task 4.1 | weforge-method | wm-o1l1a.1 |
| Task 4.2 | weforge-method | wm-o1l1a.2 |
| Task 4.3 | weforge-method | wm-o1l1a.3 |
| Task 4.4 | weforge-method | wm-o1l1a.4 |
| Task 4.5 | weforge-method | wm-o1l1a.5 |
| Task 4.6 | weforge-method | wm-o1l1a.6 |
| Task 4.7 | weforge-method | wm-o1l1a.7 |
| Task 4.8 | weforge-method | wm-o1l1a.8 |
| Part 5 | the city | wf-d7mf.7 |
| Task 5.1 | the city | wf-d7mf.7.1 |
| Task 5.3 | the city | wf-d7mf.7.2 |
| Part 6 | the city | wf-d7mf.8 |
| Task 6.1 | the city | wf-d7mf.8.1 |
| Part 7 | the city | wf-d7mf.9 |
| Tasks 7.1 to 7.7 | the city | wf-d7mf.9.1 to wf-d7mf.9.7 |

## What each part waits on

| Part | Waits on |
| --- | --- |
| 3a | this plan's amendment of 2026-11-18 approved by the operator |
| 3b | Part 3a; the operator's acts of its steps 1 and 3 |
| 4 | this plan merged, the arc's eighth change closed, and Part 3b recorded with the spec revised from it |
| 5 | part 4 merged; 5.2 on 5.1; 5.3 on 5.2's check |
| 6 | Task 5.3 |
| 7 | Task 5.3; 7.1 to 7.7 in order |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| the proof run passed as the arc's Completion defines it, its effort recorded per task | part 4's sling, publish's merge and the part's close with no hand between; the rig's checkout clean after; the per-task measurement in the arc's evidence |
| the drill passed on the delivered pack: a dispatched change of two chained tasks merged as a pull request with `ci` read and waited for; a hand's `ship` with its review recorded and read back; the Mayor's merge by the fragment's form; the bridge's publish, a lease replace accepted and read back, a stale lease refused | Tasks 7.4, 7.2, 7.3 and 7.5, each recorded on its task |
| the boundary test was run with the App's token and every write outside its installation was refused | Part 3b, Step 3, each answer recorded |
| the drill's pull requests were the App's, and the operator approved one | Tasks 7.2 to 7.4 and 7.6, each recorded on its task |
| the fine-grained token is revoked and its secret removed | Task 5.2, Steps 2 and 7 |
| the one-path test passes in the pack, and the reading of the city's prompt and orders found none | Task 4.8's test in part 4's merge; Task 6.1's reading |
| no Radicle delivery changed: the pack's own part merged through the same verbs it rewrote | part 4's merge as a Radicle patch through publish, and Task 4.3's `todays_callers_are_served_unchanged` |
| the three records and ADR 0033 on weforge-commons' `main`, the record in this repository's series, the finding closed on its merge, the Hub's side filed | parts 1 (done), ADR 0033 merged with this amendment, and 4 (Task 4.8); the finding closed on part 4's merge; the Hub's side filed (Left to the Mayor) |

## Left to the builder

Within the spec and the Decisions above:

- What GitHub answers when a rule withholds a merge, which the trial could
  not measure: planned around by `blocked` for every refusal of the merge
  call that is neither a moved head nor a conflict (Task 4.5).
- The adapters' internals, their error text within the Decisions' forms, and
  the fixtures' reduction from the trial's captures.
- The skills', the fragment's, the prompts' and the record's prose, given
  their duties (Tasks 4.7, 4.8).

## Left to the Mayor

Points the spec cannot be planned around as written, planned around here:

- **The App's trial and what comes before it.** Parts 3a and 3b, ordered
  by the Mayor once the operator has approved the amendment of 2026-11-18:
  Task 3a.1 in weforge-explorer's scope and Task 3a.2 in weforge-infra's,
  then the App's trial by a planning hand, with the operator's acts of its
  steps 1 and 3 asked by door 3 with `waits`. The boundary's push of the
  first design, which needed an organisation's repository, is gone: the
  App's trial tests the boundary on a repository of the operator's own
  account outside the installation.
- **Tasks 4.9 to 4.11, and the part's build inputs.** Their beads are
  made in weforge-method's scope by the fragment's forms, chained after Task
  4.8, before part 4's sling, with their briefs from this plan; the briefs
  of Tasks 4.2, 4.6, 4.7 and 4.8 on their beads are replaced from this
  plan's amended text; and the part's build inputs under
  `docs/superpowers/builds/github-adapter/` are rewritten from the amended
  plan, with requirements R2 and R5 as amended and R8 to R10 added, the
  requirements' hash taken again, and the convoy of eleven. Until then those
  inputs describe the first design and are not slung.
- **The findings of the amendment.** Filed in the city's scope: reading
  check runs for `ci`; Babbie's commits on Radicle naming the factory; and,
  for the change that builds the release's install, the light install's own
  Radicle identity and its owner's DIDs as a repository's delegates.
- **The dispatched build's review on GitHub.** The spec's picture of a
  delivered change on GitHub has one comment recording the factory's
  review, and its design gives that comment to `ship`; publish's steps, as
  the spec designs them, record no review, so a part delivered by the
  dispatched path carries its build's review in its description (the final
  report) and no review comment. This plan builds the spec's design of
  publish and adds no review step to it; whether publish should record the
  build's review through `review` is a change to the spec, which the Mayor
  files as a finding under the change's label at the plan's approval.
- **The tasks in other rigs.** Tasks 5.2 (weforge-infra) and 6.2
  (weforge-commons) are made in those rigs' scopes when the Mayor approves
  this plan, as their parts' briefs say.
- **The Hub's side of the file's shape.** The spec files it in the city's
  scope for the Mayor to place: `weforge init` writing `[hub] seed`, the
  seed's services and Docket reading it with the old spelling for a time,
  the registered repositories' files rewritten with `[forge] name =
  "radicle"`, and the site's guide and CONTRIBUTING following. The Mayor
  files it at the plan's approval.
- **The arc's two sentences.** The arc's eighth change says the forge choice
  is a rig's setting, and it is the project's file; its seventh has publish
  move the city's pin at a merge to weforge-method, which waits for the
  programs when a change alters their contract, as this one does (Task
  5.3). The Mayor revises both in the arc's record.
- **The wait inside a step.** `state --wait` holds a step's command for up to
  300 s; publish's prompt gives it 360 s. If the route's client ends a
  command sooner, the step parks with `ci` pending and resumes in place;
  the first run of part 4's own publish (where `ci` is `none` at once) does
  not show it, so the drill's Task 7.4 is its first proof.
- **The drill's part's beads.** Made in the scratch rig's scope by the
  fragment's forms, or by `derive` if loop-in-city's part 5 has delivered
  it, from Task 7.4's text, after Task 7.1 and before Task 7.2, so that the
  inputs Task 7.2 writes can name them.
- **The finding taken.** The README's finding is closed by the Mayor on part
  4's merge, its merge in the reason.
- **Deployed at the time of the drill.** Every merge of a hand's branch
  before Task 5.3 uses the fragment's form then in force (Radicle's); the
  forms of Task 4.7 bind from the pin's move.

## The amendment of 2026-11-18

The operator decided on 2026-11-18 that the factory acts on GitHub as a
GitHub App of its own (weforge-commons' ADR 0033), and the spec was revised
for it the same day. This plan is amended to match, before part 4's sling.

What of the merged part 2 is amended: `gh` stays among Babbie's tools; the
fine-grained token's secret, its check, its fixture and its documents in
weforge-infra give way to the minter, and the operator revokes the token,
both in Task 5.2. Nothing on Babbie changes before Task 3a.2.

What the amendment changed: the header, Goal and Architecture; the Global
Constraints' line on tokens; Review Focus 3, 9 and 10; the first trial
marked as the token's; the Decisions on the children's environment, the
factory's settings for GitHub, the token file, `not-installed`, who counts
in `reviews`, and the review's fixed sentence; Parts 3a and 3b, new; part
4's requirements 2, 8 and 9; Tasks 4.2, 4.6, 4.7 and 4.8; Tasks 4.9 and
4.10 and 4.11, new; part 5's requirements and Task 5.2, rewritten; part 7's
requirement 5, Tasks 7.3 and 7.4, and Task 7.6, replaced by the owner's
approval; and the tables and Left to the Mayor.

The outside review of 2026-11-18 is taken in: Review Focus 11 and 12, the
Decisions on the settings' place and on git that reaches GitHub, Task 4.2's
tests, the minter's `permissions`, Task 4.10's settings, secrets and
comparison and its identity command, Part 3b's exchange and checkout, Task
5.2's group and check, Task 7.1's checkout and Task 7.4's review comment.

The amendment's order: the revision of both specs, this plan and the
records goes to an outside review, then to the operator's approval through
the liaison, and only then does the Mayor merge it with weforge-commons'
branch `factory-identity`.

## The review's round

A fresh Codex session (`gpt-6.1-sol`, medium reasoning, read only), given
only the spec, weforge-commons' ADR 0020, `docs/delivery.md`, this plan and
its three build inputs, with the trial's record and the code to check claims
against, reviewed them on 2026-11-12 and answered "rework". It found the
architecture within the amended ADR 0020, the delivery ordering programs
before the pin, and the build inputs in the accepted build's form with the
requirements hash correct in both. Codex ran as 0.165.0, the client on the
supervisor's `PATH`: the brief's 0.167.0 path is a link whose store path is
gone. The review is kept at `/var/mnt/scratch/github-adapter/plan/review.md`.

Taken, and applied above:

- **The boundary's push** is a task of the drill (Task 7.6) that its
  completion waits on, not a point the Mayor may let stand; only the
  operator can waive it.
- **`ship` after a GitHub merge** fast-forwards the main checkout to the
  merge's `merged_commit` and delivers and tags from it, since on GitHub it
  differs from the tested head (Task 4.7).
- **Interfaces between tasks.** The message-bearing refusal is Task 4.1's;
  the `gh api` helper, with headers and pagination, is defined whole in the
  Decisions and built by Task 4.2; the GitHub verbs not yet built answer an
  error until their task; the pull request's snapshot, with its branch, is
  defined in the Decisions and built by Task 4.3 for the later tasks.
- **Pagination of `ci`.** Actions runs and commit statuses are read over
  every page, with a test whose deciding entry is on the second.
- **Task size.** The old Task 4.3 is two: `state`, with `base`, `ci` and the
  wait (4.3), and `propose` (4.4); the part has eight tasks in one chain.
- **The spec's claims.** The timing is stated as five observations and the
  settling time as the margin chosen over them, and "every read and write"
  names the two the token was refused.
- **The drill.** The scratch rig's beads are made before the hand writes the
  inputs that name them; the lease proof replaces a ref whose local value
  differs from GitHub's, reads it back, then shows the stale lease, and
  restores it.
- **The one-path test** catches commands with options before their
  subcommand and its cases include them; the city's reading uses `grep -nP`;
  the drill's clone is named as the Mayor's setup, outside every file the
  test and the reading cover.

Declined:

- **A review comment from publish.** The spec designs publish's steps
  without a review and gives the review comment to `ship`; adding a review
  step to publish, with its recording and recovery, is a change the spec did
  not design, and the plan builds the spec and nothing beyond it. Left to
  the Mayor files it as a finding.
- **Splitting the callers' task.** Task 4.7's prompts, skills and fragment
  must agree on one wording of the verbs, which their phrase tests pin
  together; it is prose with no code, and splitting it adds a hop for each
  half without making either one smaller to verify.
