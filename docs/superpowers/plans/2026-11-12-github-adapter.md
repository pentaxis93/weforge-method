# The GitHub adapter: implementation plan

Date: 2026-11-12. Status: planned on 2026-11-12, amended on 2026-11-18 for the
factory's own GitHub App, and revised on 2026-12-22 from the spec's revision of
that day, on Claude Opus 5.6 (What this revision changed). Reviewed that day by
`gpt-6.2-sol`, a model of another family, as the run's record shows it, and
revised to the review (The review's round). It awaits the Mayor's approval.
Parts 11 and 12, the outbound check, were added on 2026-12-23 from a spec of
their own (Part 11), and await the Mayor's approval with it.
Slug: `github-adapter`. Home: weforge-method, with parts in weforge-explorer,
weforge-infra, weforge-commons and the city's repository.

**Spec:** `docs/superpowers/specs/2026-11-11-github-adapter-design.md`
(weforge-method).

> **For agentic workers:** parts 4 and 8 are rig parts built by the dispatched
> path (`superpowers-build-from-convoy` over one convoy each, slung by the
> Mayor) from the build inputs `gc weforge-method derive` makes from this plan.
> A task's bead carries its brief alone, so each brief opens by sending its
> worker to this plan's Global Constraints and Decisions on `main`, which bind
> it. The other parts are worked by hands and by the Mayor. Steps use checkbox
> (`- [ ]`) syntax.

**Goal:** a project names its forge in its own `.weforge/config.toml`, and every
caller reaches that forge, its proposals and its issues, through `weforge-forge`
alone; on GitHub a part is delivered as a merged pull request, its checks read
through `ci` and waited for, by the factory's own App, which writes only where
it is installed.

**Architecture:** `weforge-forge` reads the forge's name from the project's
file and hands each verb to one of two adapters behind one seam (Task 4.1). The
GitHub adapter drives `gh api` and git over HTTPS with `gh`'s credential helper
alone (Tasks 4.2 to 4.6). Publish, the Mayor and a hand's branch go through the
verbs (Task 4.7). A minter alone reads the App's key (Task 4.9), and a command
its owner runs once registers the App (Task 4.10). That is all the private
city's first job needs. The App is then registered, tried and drilled on that
city's own machine (Parts 3b and 7). After it come a hand's own delivery
through `ship`, issues as five verbs on both adapters, and the test that there
is one path (Part 8), with the record of issues (Part 9) and their proof (Part
10).

**Tech Stack:** Rust 1.98.1 in the pack's crate with its present dependencies
(weforge-commons' ADR 0014); gh 2.102.0 and git; GitHub's REST API through `gh
api`; Radicle 1.10.3; Nix flakes; the Gas City, bd and Dolt the pack pins.

## Global Constraints

Every dispatched task's brief sends its worker here.

- The pack's crate is the repository's root. On the city's host `cargo` is the
  compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/github-adapter/target`. `nix flake check`
  runs under the host's lock for heavy jobs, detached, and is read from its
  log: `setsid -f nohup sh -c 'flock /var/mnt/scratch/heavy-run.lock nix flake
  check; echo "exit $?"' < /dev/null >
  /var/mnt/scratch/github-adapter/<task>-check.log 2>&1`. The lock has no
  timeout, and its queue can be hours long.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix flake
  check`. A task runs the smaller checks it names, each with `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check`.
- What a Radicle caller reads today does not change: every verb, argument and
  field keeps its meaning and shape, since the programs arrive before the pack's
  pin moves and serve the old prompts for a time. A field or an argument is only
  ever added.
- Tests run the program against the test double (`src/bin/test_double.rs`,
  answers mode: canned answers keyed by the program's name and its exact
  arguments, popped per call, and the call log), linked as `rad`, `gh` and `git`
  as `tests/forge.rs` links them; no test reaches GitHub or Radicle. GitHub's
  answers are the first trial's, reduced and kept in
  `docs/superpowers/builds/github-adapter/captures/`, and owner-merge's in
  `docs/superpowers/builds/owner-merge-plan/captures/github/`. A task copies
  what it needs to `tests/fixtures/github/`. In them the author is a person's
  account; where a test needs the App's, it is the settings fixture's bot, of
  `type` `Bot`, in the shape of owner-merge's `issue-comments.json`.
- No token, key, JWT or manifest code appears in any argument, fixture, log,
  commit, bead, mail or report. A token begins `ghs_`.
- Public text names the change by its slug, never by a store ID.
- A decision about the pack is a record in this repository's series, Proposed
  until a release contains it, at the next free number at the build, naming no
  model or version. Records under `docs/evidence/` and `docs/superpowers/` keep
  their words.
- A test of a skill, a prompt or a document checks what a program would: that a
  named verb exists with the arguments shown, that a link resolves. It freezes
  no sentence. A pin of prose that a task rewrites is removed.
- Commit subjects are one imperative sentence with no prefix. No em-dashes.
  American English.
- A brief that changes a prompt or a skill names its change by content, and the
  task applies it to the text it finds: `factory-definition` and owner-merge
  change `src/bin/forge.rs`, `assets/workflows/publish/`, `skills/ship/` and
  `skills/radicle/` too, and whichever lands second rebases on the first.
- Each task is blocked by the one before it alone.

## Review Focus

What the spec implies that no one task's tests show by themselves; each is
added to the task named.

1. **An old caller served unchanged**: every Radicle verb with today's arguments
   answers every field it answers today with the same value (Task 4.3).
2. **A project's word, not the session's**: `WEFORGE_FORGE=github` changes
   nothing; an invalid file is an error, never Radicle (Task 4.1).
3. **One credential, the App's**, whatever the person's git configuration, the
   checkout's own, a stored login or the environment holds (Task 4.2).
4. **One place for the settings**, found under the merged check's gate, which
   replaces `HOME`; an account without a file is an error although the machine
   has another at `/etc/weforge/github.toml` (Task 4.2).
5. **Checks that have not all started**: neither `pass` nor `none` before the
   settling time (Task 4.3).
6. **`base` does not move with the merge**: the same answer before and after a
   rebase, a merge commit and a squash (Task 4.3).
7. **An update that stops halfway** leaves the old head, never the new head with
   the old description (Task 4.4).
8. **No merge of a head the caller did not test**: `--head` is refused before
   GitHub is asked (Task 4.5).
9. **A branch is never lost by its name**: one the owner made again, or moved
   since it was read, is not deleted (Tasks 4.5 and 4.6).
10. **The close after a rebase**: a tip the default branch does not hold is
    proven by the merged proposal, and the branch a merge left is deleted (Task
    4.6).
11. **A review that claims no more than it shows**: a comment by an account
    without write access never counts (Task 8.1).
12. **The key read by the minter's account alone**, and no half-written token
    (Tasks 4.9 and 4.10).
13. **A registration stopped at each step and run again** (Task 4.10).
14. **An issue verb stopped after each write and run again** (Task 8.3).
15. **A write to an issue outside the installation makes no write call** (Task
    8.3).

---

## What the trial settled

This is the first trial's record, made with the fine-grained token of the first
design. What the adapter reads of GitHub through the App is measured by Part
3b.

Run on 2026-11-12 on the private scratch repository
`pentaxis93/weforge-adapter-trial`, which the token created. Its answers,
reduced, are in `docs/superpowers/builds/github-adapter/captures/`. In short:

- **`refs/dolt/data`.** GitHub accepts and lists it (`ls-remote` and the
  refs API); weforge-method's planning store, 158 MB with a 50 MiB chunk, was
  pushed in 6 s; a plain push of another history is `(non-fast-forward)`, a
  lease replace `(forced update)`, a stale lease `(stale info)`.
- **Timing.** A run appeared 3 to 5 s after the update GitHub recorded, in
  five samples, and took 16 to 44 s. Settled: a settling time of 120 s and a
  `--wait` default of 300 s.
- **The credential.** `gh` serves git as its credential helper with the token
  in its environment, and also from a stored login it cannot rewrite (a
  `hosts.yml` of mode 0400 in a directory of mode 0500), writing nothing. The
  adapter gives `gh` the App's token the first way and never reads a stored
  login. `-c credential.helper=` clears a helper configured for
  `https://github.com` as well as a general one.
- **Merging.** The repository's merge methods are readable with the token
  and cannot be changed by it; the merge call is synchronous, answers with
  the commit it wrote, is idempotent on a merged pull request, and keeps the
  pull request's `head.sha` at the tested head after a rebase and after a
  merge commit, each tree equal to the head's.
- **Refusals measured.** 409 for a moved head, 405 for conflicts and for a
  draft, 422 for deleting an absent branch, 403 for the check runs API and
  for changing a setting. A rule that withholds a merge could not be made
  without administration and is Left to the builder.
- **The token's reach.** It creates a repository with the creation
  permission alone, and reaches one made after it.
- **`updated_at`.** A push to a pull request's branch moves it within a
  second; a comment moves it too.
- **Access.** `collaborators/{user}/permission` answers with the token,
  `admin` for the owner and `none` for an account without access.
- **The boundary test.** In an archived repository of an organisation the
  issue, the comment and the pull request were refused as the token's (403),
  and the push as the archive's. The four writes succeeded on the scratch
  repository. The App's own test is Part 3b's Step 5.

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief can
rest on them.

1. **The seam.** `src/forge.rs` becomes `src/forge/mod.rs`, which keeps the
   contract's shared parts (`ForgeError`, `check_ref`, `is_full_sha`, `field`,
   the push classification, the review's record, `passwd`, `Owners` and
   `owners`, the children's environment) and a trait `Adapter` with one method
   per verb; `Radicle` moves to `src/forge/radicle.rs` and is re-exported as
   `weforge_method::forge::Radicle`; `GitHub` is `src/forge/github.rs`; the
   project's file is read in `src/forge/project.rs`. `forge::open(repo,
   explicit: Option<&str>) -> Result<Box<dyn Adapter>>` resolves the forge and
   builds its adapter; `src/bin/forge.rs` parses, opens and prints, and no
   longer chooses a forge. A rule of the factory's own, such as
   `factory-definition`'s word on whether this city merges, stays in the bin or
   `mod.rs`, before the adapter.
2. **Reading the project's file.** With `--forge <name>` the file is not read.
   Otherwise the top of the working tree is found by walking up from `--repo`
   to the first directory holding `.git` (a directory or a worktree's file),
   without running git, and `<top>/.weforge/config.toml` is read if present. No
   `.git`, no file, no `[forge]` table or no `name` means Radicle. A file that
   is not valid TOML is `{"error": "<path>: <parser's message>"}`; a `name`
   that is not a string, or neither `github` nor `radicle`, is `{"error":
   "<path>: the forge is github or radicle, not <value>"}`. An unknown
   `--forge` keeps today's error, `no adapter for forge <name>`.
3. **The children's environment.** `forge::children_env(entry, home_bins:
   &[&str])` holds today's restoration of `HOME` and `PATH` in
   `Radicle::with_passwd`, `WEFORGE_NIX_PROFILE_BINS` with it; `home_bins` are
   the directories under `HOME` that differ (`.radicle/bin` and `.local/bin`
   for Radicle, `.local/bin` for GitHub), after the factory's own profile.
   `RAD_HOME` stays Radicle's. The GitHub adapter's children start from an
   empty environment and are given only: `HOME` and `PATH` so restored; `LANG`,
   `LC_ALL`, `TMPDIR`, `SSL_CERT_FILE`, `NIX_SSL_CERT_FILE` and
   `GIT_SSL_CAINFO` where the caller has them; `GIT_TERMINAL_PROMPT=0`,
   `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`,
   `GCM_INTERACTIVE=never`, `GH_HOST=github.com`, `GH_PROMPT_DISABLED=1`,
   `GH_NO_UPDATE_NOTIFIER=1` and `GH_NO_EXTENSION_UPDATE_NOTIFIER=1`;
   `GH_TOKEN`, the token file's; and `GH_CONFIG_DIR`, `.local/state/weforge/gh`
   under the passwd home, created empty if absent. So no token variable,
   askpass, `GIT_DIR`, debug or trace setting of the session's reaches one. The
   test double's own `STUB_` variables pass too. In any output of a child that
   is printed, the token's text is replaced by `<token>`.
4. **The settings for GitHub.** `.config/weforge/github.toml` under the home
   the running account's passwd entry names. `WEFORGE_GITHUB_SETTINGS`, an
   absolute path, names another for the tests alone, as
   `WEFORGE_RADICLE_SETTINGS` does. No other place is read. Fields:
   `client_id`, `installation_id`, `slug`, `bot_login` (`<slug>[bot]`),
   `bot_id`, `owner_id`, `owner_login`, `key_path` and `token_file`.
   `src/github_settings.rs` reads it; an absent file, field or an unknown key
   is an error that names the file and `weforge-github-register`. A file has
   three states, and each reader says which it takes: *absent*; *partial*,
   without `installation_id` or `bot_id`, which the registration and the minter
   alone accept (`Settings::partial`); and *active* (`Settings::active`), which
   every other reader requires, a partial file being the error that the
   registration is not finished.
5. **The token file.** Two lines, the token and its expiry in RFC 3339 UTC,
   written by the minter alone, replaced whole by a rename. The adapter refuses,
   as expired, a token that expires within 60 seconds. Each error of the token
   file's names `weforge-github-token`.
6. **The minter account's home.** `<home>/key/`, mode 0700, holds
   `app-key.pem`, mode 0400, and the registration's saved state,
   `registration.json`; `<home>/public/github.toml`, mode 0644, is the
   settings. The home itself is 0711, so the factory's account can reach
   `public/` and nothing else. The factory's account has a link at its own
   settings' path to that file. The token file is `/run/weforge-github/token`,
   its directory of the group both accounts share and with the setgid bit, so
   that a file the minter writes and renames there takes that group.
   `WEFORGE_GITHUB_HOME` names another home for the tests alone.
7. **`not-installed`.** A `gh api` call answered 404 or 403 on the repository's
   own path, or a git call refused with 403 or `not found`, is checked against
   `GET installation/repositories` (every page); when the repository is absent
   there, the verb is refused `{"refused": "not-installed", "message":
   "<owner>/<name> is not in the App's installation; add it in the App's
   settings"}`.
8. **The repository on GitHub.** `git config --get remote.origin.url`, in one of
   the forms `https://github.com/<owner>/<name>[.git][/]`,
   `git@github.com:<owner>/<name>[.git]` or
   `ssh://git@github.com/<owner>/<name>[.git]`, owner and name of
   `[A-Za-z0-9._-]`; the address is `https://github.com/<owner>/<name>.git` and
   the API path `repos/<owner>/<name>`. No origin: `the checkout has no origin
   remote`. A URL with user information is `the origin remote carries
   credentials` and is not printed. Any other host: `the origin remote does not
   point at github.com: <url>`.
9. **Git that reaches GitHub.** Every `push`, `fetch` and `ls-remote` of the
   GitHub adapter is `git -c credential.helper= -c 'credential.helper=!gh auth
   git-credential' -c core.askPass= -c protocol.allow=never -c
   protocol.https.allow=always -c http.extraHeader= -c core.hooksPath=/dev/null
   <verb> ... <address> ...`, with the address, never a remote's name, in the
   checkout and with Decision 3's environment. Once per run, before the first
   of them, `git config --show-scope --name-only --get-regexp
   '^(url|http|credential)\.|^core\.askpass$'` is run in the same directory and
   environment, and any line of scope `local` or `worktree` is the error `the
   checkout's own git configuration sets <key>, which changes how git reaches
   GitHub`. Local git (`rev-parse`, `merge-base`, `cat-file`, `config`) runs
   plain.
10. **`gh api`.** Every call is `gh api -X <METHOD> <path> [-f key=value]...
    [-F key=value]...`, strings by `-f` and booleans and numbers by `-F`;
    `--include` only for the pull request's read; `--paginate --slurp` for
    every list. One helper, built whole by Task 4.2: `fn api(&self, request:
    &Request) -> Result<Answer>`, with `pub(crate) struct Request<'a> { method:
    &'a str, path: String, fields: Vec<Field>, include: bool, paginate: bool
    }`, `enum Field { Str(String, String), Raw(String, String) }` and `enum
    Answer { Ok { body: Value, headers: Vec<(String, String)> }, Http { code:
    u16, message: String, body: Value } }`. Exit 0 is `Answer::Ok`: with
    `include`, the status line and headers up to the first blank line, then the
    body; with `paginate`, the array of pages; an empty body is `Value::Null`.
    Exit 1 with `(HTTP <code>)` in standard error is `Answer::Http`, the code,
    the body's `message` and the body, whose `errors` a caller may need. Any
    other failure is an error with the first line of standard error.
11. **The pull request's snapshot.** `pub(crate) struct Pull { number: u64,
    state: String, merged: bool, title: String, body: String, author_id: u64,
    head_sha: String, head_ref: String, base_ref: String, merge_commit_sha:
    Option<String>, updated_at: Utc, date: Utc }`, read by
    `GitHub::pull(number)` (Task 4.3). `GitHub::snapshot(number) ->
    Result<(Pull, Value)>` reads it once, brings its exact `head_sha` into the
    checkout where the checkout lacks it, and gives with it `state`'s whole
    answer; `state`, `merge` and `delete` each work from one snapshot and never
    read a second. A null `body` is the empty text.
12. **Verbs a GitHub adapter does not serve yet** answer `{"error": "<verb> is
    not built yet for GitHub"}`: each until its task, and `comments`, `comment`
    and `default-branch --owner` until owner-merge builds them.
13. **Identifiers.** A pull request's and an issue's is its number, printed as
    text; a non-numeric one is `a pull request number is required` or `an issue
    number is required`.
14. **`--branch` and `--wait`.** `propose --branch <name>` is optional in the
    parser; Radicle ignores it, and the GitHub adapter refuses a new pull
    request without it (`propose on GitHub needs --branch`). `state
    --wait[=<duration>]` takes `<n>`, `<n>s` or `<n>m`, 300 s when given bare
    (`require_equals`); the wait is the contract's, in `mod.rs`: read, and
    while `ci` is `pending` and the duration has not passed, sleep `min(10 s,
    remaining)` by the program's monotonic clock and read again; report the
    last reading.
15. **`ci` on GitHub.** Runs: `GET
    repos/o/r/actions/runs?head_sha=<head>&per_page=100`, every page, the
    newest `created_at` for each `workflow_id` and `event`; one whose `status`
    is not `completed` is pending; a completed one whose `conclusion` is
    `failure`, `timed_out`, `cancelled`, `startup_failure`, `action_required`
    or `stale` fails; `success` passes; `skipped` and `neutral` count as
    neither. Statuses: `GET repos/o/r/commits/<head>/statuses?per_page=100`,
    every page, the newest per `context`: `failure` or `error` fails, `pending`
    is pending, `success` passes. Any fail is `fail`; else any pending is
    `pending`. Otherwise, where `GET repos/o/r/actions/workflows?per_page=1`
    has a `total_count` above 0, the answer is `pending` while `date` is less
    than 120 s after `updated_at`. Then any pass is `pass`, and nothing is
    `none`. `src/clock.rs` gains the reading of an HTTP date.
16. **`state`'s added fields.** `base`, `title` and `description` on both
    forges, `branch` on GitHub, `fetched` with `--fetch` as today. On Radicle
    `base` is the base of the revision that gives the head, `title` the
    patch's, and `description` the last edit of the description of the first
    revision in the timeline. On GitHub the default branch is fetched into
    `refs/weforge/default-branch/<branch>` and, where the checkout lacks the
    head or `--fetch` is given, `refs/pull/<n>/head` into
    `refs/weforge/proposals/<n>/head`, an answer other than `head_sha` being an
    error to read again; `base` is `git merge-base <head> <other>`, where
    `<other>` is the default branch's head for an open or closed pull request
    and `<merge commit>^1` for a merged one.
17. **Refusals.** `ForgeError` gains `RefusedWith { reason, message }`, printed
    `{"refused": <reason>, "message": <message>}` with exit 3, and
    `Exists { reason, id }`, printed `{"refused": <reason>, "id": <id>}`, for
    `proposal-exists` and `exists`. `merge`: the
    proposal's status, `head-moved`, `ci-pending`, `ci-failed`, `target-moved`,
    `blocked` with GitHub's message. `propose`: `branch-taken`,
    `proposal-exists` with the pull request's `id`, `proposal-moved` as
    today, and the status of one that is not open. `review`: as Radicle's.
    `push-ref` and `delete-ref`: as Radicle's.
18. **Whose a branch is.** `fn owns_branch(&self, name: &str) -> Result<bool>`,
    built by Task 4.4, the first that can replace one, and used by `propose`,
    `merge`, `delete`, `branches` and `delete-ref`: a branch of a repository on
    GitHub is the factory's where the newest `branch_creation` of its ref in
    `GET repos/o/r/activity?activity_type=branch_creation&per_page=100` (every
    page) has the settings' `bot_id` as `actor.id`. So one the owner deleted
    and made again, even at the same commit, is not. Should the App's trial
    show that GitHub does not serve this, the function's rule becomes: the head
    branch of a pull request whose author is `bot_id`, at that pull request's
    head; and for `propose`, the tip's committer alone.
19. **A leased deletion** is `git push
    --force-with-lease=refs/heads/<b>:<commit> <address> :refs/heads/<b>`, with
    Decision 9's options. `(stale info)` reads the ref again: absent is
    deleted, otherwise it is a stale lease with what is held. A branch is
    created under a lease on its absence, `--force-with-lease=refs/heads/<b>:`,
    so one that appeared meanwhile is not pushed over.
20. **Who counts on GitHub.** `counts(user)`: `bot_id` counts; another account
    of `type` `Bot` does not; any other counts where
    `collaborators/<login>/permission` gives `admin` or `write`, read once per
    author in a run. `author_association` is never read. owner-merge's
    `comments` uses the same function.
21. **The forge skill** is `skills/forge/SKILL.md`, found as
    `weforge-method.forge`.
22. **The one-path test** is `tests/one_path.rs`. It joins a line that ends in
    a backslash with the next, and takes quotes away, before it matches. It
    reads every file under `skills/`, `agents/`, `commands/`, `formulas/`,
    `orders/`, `template-fragments/`, `assets/` and `doctor/`, and the same
    directories under `methodologies/superpowers/`, line by line, and fails on
    any `rad` or `gh` command, `\b(?:rad|gh)\s+\S`, and on git's commands that
    reach a remote,
    `\bgit\b(?:\s+(?:-[cC]\s+\S+|--?[\w-]+(?:=\S+)?))*\s+(?:push|fetch|pull|clone|ls-remote|remote\s+(?:add|set-url))\b`.
    It allows, in `skills/radicle/SKILL.md` alone, `rad --version`, `rad self`,
    `rad inspect`, `rad patch list`, `rad patch show`, `rad patch diff`, `rad
    patch cache` and `rad cob show`, options set aside. The harness skill's
    prose names tools it does not run against a forge; the patterns are the
    builder's to tune against such prose, the cases kept.
23. **Issues, one shape.** `src/forge/issues.rs` holds the types, the fixed
    words and the acts, and an adapter gives it the primitives: read an issue
    with its comments, list issues, open one, write a comment, close one, and
    on Radicle label one. So the acts and their recovery are written once. The
    words: ``Taken up as `<slug>`; it closes when the work lands.`` and
    ``Resolved as `<slug>` by <proposal>, merged as <commit>.``, where
    `<proposal>` is `patch <id>` on Radicle and `#<n>` on GitHub, or
    `<owner>/<name>#<n>` and `<owner>/<name>@<commit>` where the issue is
    another repository's. A slug is `[a-z0-9]+(-[a-z0-9]+)*`.
24. **An issue's statuses on GitHub**: `open`; closed with `state_reason`
    `completed` is `solved`; closed with any other, or none, is `closed`.

25. **The registration page** is `https://weforge.build/github-app/`, and its
    link `https://weforge.build/github-app/#manifest=<m>&state=<s>`, `<m>` the
    manifest's JSON percent-encoded as `encodeURIComponent` does and `<s>` the
    state's hex. The page posts a form with the one field `manifest`, the
    decoded JSON, to `https://github.com/settings/apps/new?state=<s>`. Tasks
    3a.1 and 4.10 each test against the same example link, given here: a
    manifest `{"name":"a-weforge"}` and state `00ff` make
    `#manifest=%7B%22name%22%3A%22a-weforge%22%7D&state=00ff`.
26. **How a JWT is signed.** By the host's `openssl dgst -sha256 -sign <key
    path>`, the signing input on its standard input. The flake's check and
    weforge-infra's module put `openssl` on the programs' path; no crate is
    added. Amended 2026-12-22: GitHub takes a JWT only as `Authorization:
    Bearer`, which `gh` does not send, so every call made with the App's JWT
    (the token, `GET app`, the installation) is `curl --config -`, the header on
    its standard input, and calls with the installation token stay with `gh`;
    the minter's unit and account need `curl`.
27. **What the double shows of a secret.** In answers mode the double gains, by
    Task 4.2, an `auth` object in its log for `gh`, `git`, `curl` and
    `openssl`: whether `GH_TOKEN` equals the variable `STUB_TOKEN`, the names
    (never the values) of every other environment variable outside Decision 3's
    list, and `GH_CONFIG_DIR`, `GH_HOST`, `GIT_CONFIG_GLOBAL` and
    `GIT_CONFIG_NOSYSTEM`. For `curl` with `STUB_SECRET_STDIN` set it logs, in
    place of standard input, its text with the values of `STUB_SECRETS`
    replaced by `<secret>`.

## Parts, in order

| Part | What | Waits on |
| --- | --- | --- |
| 1, 2 | done | |
| 3a | the registration page, and the minter's module | this plan merged |
| 4 | the adapter, the callers, the minter, the registration | this plan merged |
| 5 | the pack on the main city; later, its App | 5.1 and 5.3: part 4. 5.2: the main city's move to the hosting, and the first job's record |
| 3b | the App's trial, on the private city's machine, behind the sender | parts 3a, 4 and 11 and Task 12.1; `first-job-clear`'s plan amended (Left to the Mayor), its activation and its setup request |
| 7 | the drill: 7.1, 7.3 and 7.4, through the sender | part 3b's Steps 0 to 4 |
| 11 | the outbound check in the pack | part 4 on `main` and this part approved |
| 12 | the sender on the machine (12.1), and the drill's proofs (12.2) | 12.1: this part approved. 12.2: part 3b's Steps 0 to 4 and Task 7.4 |
| | *the private city's first job* | *`first-job-clear`'s, and Task 12.2* |
| 7 | the drill's other proofs | the first job; 7.2 also on part 8; 7.5 on 5.2 |
| 6 | the documents elsewhere | part 5's Task 5.3 |
| 8 | reviews on GitHub, the skills, issues, the one-path test, `create-repository`, the pin on GitHub | part 4, and part 3b whole; slung after the first job's work, never before it |
| 9 | the record of issues | part 8 |
| 10 | issues proven | part 8 delivered |

Parts 3a and 4 start side by side the day this plan merges.

### Part 3a: what the registration and the minter need elsewhere

Two tasks in two repositories, each a hand's, side by side. Neither changes how
a city runs, needs a deploy of the main city's host, or asks the operator for
anything. The part is done when both are merged and the page is live.

#### Task 3a.1: weforge-explorer, the registration page

Repository weforge-explorer, `rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`, which serves
weforge.build. A static page, the same for every owner, at Decision 25's
address and by its contract: it reads `manifest` and `state` from the link's
fragment, which the browser never sends to the server, and renders one form
that posts them to GitHub, with a sentence that this registers the owner's own
WeForge factory as a GitHub App on their account. It is designed for a phone
first. It loads nothing from another origin and keeps nothing. Its test: a
manifest and a state in a fragment give the form's action and its hidden field,
and a page without them says what it is for.

#### Task 3a.2: weforge-infra, the minter's module

In the private repository that declares WeForge's machines, which the Mayor's
charge names. A module that a city's machine switches on, with the account it
serves and the package holding the programs as options, and switched on for no
machine here. It declares the minter's system user `weforge-github` with the
home and modes of Decision 6; the token's directory `/run/weforge-github`,
2750, the minter's, of a group `weforge-github-token` that holds the minter and
the served account alone; the link at the served account's settings path; a
oneshot unit that runs `weforge-github-token` as the minter, with a timer every
30 minutes and once at boot, and whose path has `gh` and `openssl`; and
`weforge-github-register` on the minter's path. It holds no copy of a key, and
its guide says that a lost key is replaced from the App's settings. Its check,
on a fixture of two machines' accounts: each served account reads its own
settings and token, and neither the key nor anything of the other's; a token
replaced twice is still 0440 and of the shared group; a machine not yet
registered boots with no failed unit, and one whose settings are malformed has
one; a unit that fails is a failed unit like any other. The programs come from
Part 4, so the check takes a stand-in for them. Part 5's Task 5.2 and
`first-job-clear` switch it on.

### Part 4: weforge-method, the GitHub adapter

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public, default
branch `main`, rig `weforge-method`. Built by the dispatched path: one convoy
over Tasks 4.1 to 4.10 in that order. It waits on nothing but this plan's
merge. It is what the private city's first job reads of the pack, and no more:
each task names its reader where that is not plain. The part is done when the
adapter, the callers, the record, the minter and the registration are on
`main`.

**Requirements**

1. `weforge-forge` reads the forge's name from the project's
   `.weforge/config.toml` at the top of the working tree `--repo` names, a
   missing file or name meaning Radicle and an invalid one an error; `--forge`
   overrides it; `WEFORGE_FORGE` is gone; both adapters sit behind one seam.
2. The GitHub adapter finds the repository from `origin`, reaches GitHub over
   HTTPS as the App of the running account's settings and by no other
   credential, refuses `not-installed` outside the App's installation, and
   serves `default-branch` and `push-ref`.
3. `state` reports `base`, `title` and `description` on both forges, and on
   GitHub the branch and `ci` from Actions runs and commit statuses, with the
   wait; `propose` opens, updates and recovers pull requests from the change's
   branch and replaces no commit the factory did not make.
4. `merge` is held to the head its caller tested, refuses unfinished and failed
   checks, and merges on GitHub by the repository's first allowed method, a
   differing tree reported; `delete` closes and removes.
5. `branches` and `delete-ref` work on GitHub, and the close removes the branch
   any kind of merge leaves there.
6. Publish's steps, the Mayor's fragment and the hand's prompt reach a proposal
   through the verbs alone, in one text for both forges, and no skill sends a
   session on a GitHub project to a Radicle command.
7. A record, the reference, the delivery guide, the roadmap and `AGENTS.md` say
   what the pack does on each forge.
8. The minter alone reads the App's key and leaves the sessions a token of at
   most an hour, narrowed to the App's permissions, in a file they can read and
   not write; and the factory's commits on GitHub name the App's bot.
9. An owner registers and installs the App with a browser and a terminal, and
   the command resumes when it is run again.

#### Task 4.1: the forge read from the project's file, the adapters behind one seam

**Covers:** 1

**Files:**
- Move: `src/forge.rs` to `src/forge/mod.rs` (`git mv`)
- Create: `src/forge/radicle.rs`, `src/forge/project.rs`, `tests/forge_project.rs`
- Modify: `src/forge/mod.rs`, `src/bin/forge.rs`, `tests/forge.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

Today `src/bin/forge.rs` chooses the forge from `--forge`, defaulting to the
environment's `WEFORGE_FORGE` or `radicle`, and refuses any other name; the
Radicle adapter is the only one, in `src/forge.rs`. This task makes the
project's committed file name the forge, removes the variable, and puts the
adapters behind one seam, with no change to what the Radicle adapter does (the
spec's "The project's file", "The contract" and "The environment"; Decisions 1
to 3 and 17).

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
    pub lease: Option<&'a str>,
    pub branch: Option<&'a str>,
}

pub struct Review<'a> {
    pub head: &'a str,
    pub verdict: &'a str,
    pub fingerprint: &'a str,
    pub body_file: &'a str,
}

pub trait Adapter {
    fn default_branch(&self, owner: bool) -> Result<Value>;
    fn state(&self, id: &str, fetch: bool) -> Result<Value>;
    fn propose(&self, proposal: &Proposal) -> Result<Value>;
    fn merge(&self, id: &str) -> Result<Value>;
    fn delete(&self, id: &str) -> Result<Value>;
    fn push_ref(&self, r: &str, lease: Option<&str>) -> Result<Value>;
    fn delete_ref(&self, r: &str, lease: &str) -> Result<Value>;
    fn branches(&self) -> Result<Value>;
    fn comments(&self, id: &str) -> Result<Value>;
    fn comment(&self, id: &str, body_file: &str) -> Result<Value>;
    fn review(&self, id: &str, review: &Review) -> Result<Value>;
    fn reviews(&self, id: &str) -> Result<Value>;
}

pub fn open(repo: &Path, explicit: Option<&str>) -> Result<Box<dyn Adapter>>;
pub(crate) fn children_env(
    entry: Option<(String, String)>,
    home_bins: &[&str],
) -> Result<HashMap<OsString, OsString>>;
```

`Radicle` implements `Adapter` with its present methods (`propose` reading the
struct's fields, `branch` unused). `children_env` is today's body of
`Radicle::with_passwd` up to the `PATH`, the factory's own profile first and
then the `home_bins` Radicle gives, so that its search order does not change;
`Radicle` then adds `RAD_HOME` as now. The unit test
`a_missing_passwd_entry_stops_the_adapter` moves with it. `ForgeError` gains
`RefusedWith { reason: String, message: String }`, which the bin prints
`{"refused": <reason>, "message": <message>}` with exit 3 (Decision 17);
nothing returns it yet, and a unit test of the bin's printing covers it.

`src/forge/project.rs`: `pub enum Forge { Radicle, GitHub }` and `pub fn
resolve(repo: &Path, explicit: Option<&str>) -> Result<Forge>` as Decision 2
gives it, parsing with `toml`, a dependency already. `open` resolves, then
builds `Radicle::new(repo)`; in this task `Forge::GitHub` answers `no adapter
for forge github` (Task 4.2 builds it). `src/bin/forge.rs`: `forge:
Option<String>` with no default, `default_forge` removed, `execute` calling
`forge::open(Path::new(&cli.repo), cli.forge.as_deref())` and the trait's
methods.

Tests. In `tests/forge.rs`, `forge_environment_default_and_explicit_override`
becomes `the_environment_names_no_forge` (with `WEFORGE_FORGE=github` and no
file the Radicle answers are read and nothing fails) and
`an_unknown_forge_is_an_error` stays. New `tests/forge_project.rs`, using
`tests/forge.rs`'s harness pattern (copy the minimal parts: link `rad` and
`git`, answers mode, a `repo` with a `.git` directory made by `fs`):
`a_project_without_the_file_is_radicle`,
`a_file_without_a_forge_name_is_radicle` (`[forge] seed =
"seed.weforge.build"`), `the_file_naming_radicle_is_radicle`,
`the_file_naming_github_reaches_the_github_adapter` (in this task the error `no
adapter for forge github`), `a_name_neither_github_nor_radicle_is_an_error`
(names the file and the value), `a_name_that_is_not_a_string_is_an_error`,
`invalid_toml_is_an_error_never_a_default`,
`the_file_is_read_at_the_top_of_the_working_tree` (`--repo` a subdirectory, the
file at the top, a worktree's `.git` file), `the_argument_overrides_the_file`
(the file says `github`, `--forge radicle` reads the Radicle answers, and an
invalid file is not read under `--forge`). Each runs `default-branch` with the
Radicle answers of `tests/forge.rs`'s `identity_answer` where the forge is
Radicle.

Verify: `cargo test --test forge --test forge_project --test bridge --test
merged --test hand_command`, clippy, fmt.

Commit: `Read a project's forge from its .weforge/config.toml, behind one seam for the adapters`.

- [ ] **Step 1: write the tests**; expected: `forge_project` fails to build.
- [ ] **Step 2: move the module, add the seam, the reader and the bin's
  dispatch.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.2: the GitHub adapter's repository, credential, `default-branch` and `push-ref`

**Covers:** 2

**Files:**
- Create: `src/forge/github.rs`, `src/github_settings.rs`, `tests/forge_github.rs`, `tests/fixtures/github/repo.json`
- Modify: `src/lib.rs`, `src/forge/mod.rs`, `src/forge/radicle.rs`, `src/bin/test_double.rs`, `tests/double.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The GitHub adapter's ground and its first two verbs (the spec's "The GitHub
adapter": "The repository", "The environment", `default-branch` and `push-ref`;
Decisions 3 to 10, 12 and 13).

`src/github_settings.rs` reads the factory's settings for GitHub as Decision 4
gives them, in the manner of `src/radicle_settings.rs`, whose function takes
the passwd entry and the variable so that a test can give both.
`GitHub::new(repo: &Path) -> Result<GitHub>` reads the settings and the token
file, builds the environment (Decision 3), reads `origin` and derives the
owner, name, HTTPS address and API path. Private helpers: `fn api(&self,
request: &Request) -> Result<Answer>` whole as Decision 10 gives it, `include`
and `paginate` with it, and `fn git_remote(&self, args: &[String]) ->
std::result::Result<Output, CommandError>`, which makes Decision 9's check once
and prefixes its options, its error kept whole for the caller to classify
(`classify_push`, `stale info`, or Decision 7's `not_installed(error)`). The
double's `auth` object is this task's too (Decision 27). `GitHub` implements
`Adapter`; every other verb answers Decision 12's error until its task. Move
`Radicle::push`'s classification of a rejected push into `mod.rs` as
`pub(crate) fn classify_push(error: CommandError) -> ForgeError` (`[rejected]`
with `non-fast-forward` or `(fetch first)` is `target-moved`, any other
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

Fixtures, from the captures: `repo.json`; the pushes' and leases'
`push-new.err`, `push-non-fast-forward.err`, `push-lease.err`,
`push-stale-lease.err` and `ls-remote.txt`, an absent ref listing nothing. `gh
api` errors as captured (`merge-head-modified.json` and `.err`): standard
output the JSON body, standard error `gh: <message> (HTTP <code>)`, exit 1. The
settings, a token file and `installation-repositories.json` (`{"total_count",
"repositories": [{"full_name"}]}`, GitHub's page's shape) are written for the
tests.

Tests in `tests/forge_github.rs`, a harness after `tests/forge.rs`'s linking
`gh` and `git`, a repository whose `.weforge/config.toml` names `github`, and
the answer `git config --get remote.origin.url`:
`the_remote_names_the_repository_in_each_form` (the three forms, each yielding
the same address and API path in the calls), `a_remote_off_github_is_an_error`,
`a_checkout_without_origin_is_an_error`,
`a_remote_with_credentials_is_refused_without_being_printed`,
`every_git_call_that_reaches_github_uses_ghs_helper_alone` (over every test's
call log: each `push`, `fetch` and `ls-remote` begins with Decision 9's options
and names the HTTPS address, never `origin`), `no_call_carries_a_token` (no
argument contains `ghs_`, `github_pat_`, `GH_TOKEN` or `oauth`),
`the_token_reaches_gh_by_the_environment_alone` (the log's `auth`: the token is
the file's, `GH_CONFIG_DIR` the factory's, and with `GITHUB_TOKEN`, `GIT_DIR`,
`GH_DEBUG`, `GIT_TRACE`, `GIT_ASKPASS` and `GIT_CONFIG_COUNT` set in the
caller's environment no child has one of them),
`a_token_in_a_child_s_error_is_not_printed`,
`a_token_in_its_last_minute_is_expired`,
`a_missing_unreadable_or_expired_token_is_an_error_naming_the_minter`,
`the_owners_stored_login_is_never_read` (a `hosts.yml` under the restored
`HOME` holding a different login changes no call),
`a_repository_outside_the_installation_is_not_installed` (a 404 on the
repository and an installation list without it),
`no_person_s_git_configuration_reaches_a_remote_call` (with a global
`url."git@github.com:".insteadOf https://github.com/`, an `http.extraHeader`
and `GIT_ASKPASS` set, every remote call carries the protocol and header
options, `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, and no
askpass),
`a_checkout_that_sets_an_insteadof_a_header_a_helper_or_an_askpass_is_an_error_naming_it`,
in `src/github_settings.rs`'s own tests `the_settings_are_found_under_the_gate`
(the passwd home, whatever `HOME` is),
`two_accounts_read_each_its_own_settings`,
`an_account_without_settings_is_an_error_whatever_the_machine_holds` and
`a_malformed_or_unreadable_file_is_an_error`; and
`the_adapter_restores_home_and_path_for_gh` (the whitelist environment of
`tests/forge.rs`'s
`adapter_restores_passwd_home_and_nix_tools_under_check_whitelist`, with `gh`
and `git` only in the fake profile),
`default_branch_asks_github_and_fetches_the_branch`,
`push_ref_pushes_exactly_that_ref`,
`a_plain_push_that_is_not_a_fast_forward_is_target_moved`,
`a_lease_replaces_what_github_holds_and_reads_it_back`,
`a_stale_lease_is_refused_with_what_github_holds`,
`a_lease_on_an_absent_ref_is_stale_with_none`,
`a_ref_moved_between_reading_and_pushing_is_a_stale_lease`,
`a_lease_on_a_branch_is_refused`, `an_unbuilt_verb_says_so`, and unit tests in
`github.rs` of the helper's reading: an `--include` answer
(`include-headers.txt`, a blank line, a body) gives the `Date` header and the
body, a `--paginate --slurp` answer, a JSON array of pages, the pages, an HTTP
error the code and message, and a 204 `Value::Null`. In
`tests/forge_project.rs`, `the_file_naming_github_reaches_the_github_adapter`
now expects the GitHub calls. `tests/forge.rs` passes unchanged.

Verify: `cargo test --test forge --test forge_project --test forge_github
--test bridge`, clippy, fmt.

Commit: `Add the GitHub adapter's repository, its credential, default-branch and push-ref`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: write the adapter, the shared classification and the dispatch.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.3: `state`, with `base`, `ci` and the wait

**Covers:** 3

**Files:**
- Create: `tests/fixtures/github/` (the answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `src/clock.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The contract's addition to `state` and the GitHub adapter's reading of a pull
request (the spec's "The contract", `state` and `ci`; Decisions 10, 11 and 13
to 16).

The parser: `state <id>` gains `--wait[=<duration>]` (`num_args = 0..=1`,
`require_equals = true`, `default_missing_value = "300s"`); a duration that is
not `<n>`, `<n>s` or `<n>m` is `{"error": "invalid duration: <text>"}`.
`mod.rs` gains `pub fn state_waiting(adapter: &dyn Adapter, id: &str, wait:
Option<Duration>, fetch: bool) -> Result<Value>` as Decision 14 gives it,
`fetch` given to each reading, and the bin calls it for `state`.

Radicle: `state` adds `base`, `title` and `description` (Decision 16), in both
of `state_of`'s answers. Nothing else of the Radicle adapter changes.

GitHub: `fn pull(&self, number: u64) -> Result<Pull>`, Decision 11's snapshot,
read with `Request { include: true, .. }` of `GET repos/<o>/<r>/pulls/<n>` (the
`Date` header from the answer's headers, the body for the rest), used by
`state` here and by `propose`, `merge`, `delete` and `review` in later tasks.
`state(id)`: the number; `pull`; the mapping of the spec (`open` or draft is
`open`, `merged` true is `merged` with `merge_commit_sha`, closed and not
merged is `archived`; `merged_commit` null unless merged); the fields of
Decision 16; `ci` by Decision 15, runs and statuses read with `paginate: true`
and flattened over every page, the newest status per context taken across all
pages. `src/clock.rs` gains `Utc::parse_http_date` for `Thu, 12 Nov 2026
00:52:41 GMT`. Answer: `{"status", "head", "merged_commit", "ci", "base",
"title", "description", "branch"}`, and `"fetched":
"refs/weforge/proposals/<n>/head"` with `--fetch`.

Fixtures, from the captures: `pull-open.json` (its `merge_commit_sha` the test
merge), `pull-draft.json`, `pull-merged.json`, `pull-closed.json`,
`include-headers.txt`, `runs-success.json`, `runs-failure.json`, the stages of
`runs-stages.txt`, `statuses-empty.json` and `workflows.json`; owner-merge's
three merged shapes; and, written for the tests, runs and workflows of
`total_count` 0. The merges' trees and ancestry are a real repository's, made
by the test with git, as `tests/forge.rs`'s `real_merged_fetch` does.

Tests in `tests/forge_github.rs`: `state_maps_open_draft_merged_and_closed`,
`an_open_pull_requests_test_merge_is_never_reported`,
`state_reports_the_merge_base_as_base`,
`base_is_the_same_before_and_after_each_kind_of_merge` (rebase of two commits,
merge commit, squash),
`state_reports_the_title_the_description_and_the_branch`,
`fetch_brings_the_head_from_the_pull_request_s_ref`,
`a_checkout_that_lacks_the_head_gets_it_without_fetch` (and one whose branch is
gone after the merge), `a_head_that_moved_under_the_reading_is_an_error`,
`ci_is_pending_while_a_run_is_queued_or_running`,
`ci_fails_on_a_failed_timed_out_or_cancelled_run_or_a_failed_status`,
`ci_passes_on_a_success`, `skipped_runs_alone_are_none`,
`ci_is_none_with_no_workflow`,
`ci_is_neither_pass_nor_none_within_the_settling_time` (`Date` 119 s and 121 s
after `updated_at`, with a success and with nothing run),
`a_failure_is_read_within_the_settling_time`,
`a_superseded_run_or_status_is_not_read`, `the_combined_status_is_never_read`
(no call's path ends in `/status`), `a_failure_on_a_later_page_fails_ci` (runs
and statuses each: the first page passes, the second holds the failure or the
pending entry), `wait_returns_when_ci_settles` (`--wait=30s`, pending then
pass: two readings, `pass`), `wait_reports_pending_when_the_duration_passes`
(`--wait=1s`), `a_bare_wait_is_not_read_as_a_duration` (`state 5 --wait`),
`an_invalid_duration_is_an_error`, `a_pull_request_id_must_be_a_number`. In
`tests/forge.rs`:
`state_reports_the_revision_s_base_the_title_and_the_description` (a patch of
two revisions, and a merged one), `wait_on_radicle_returns_at_once` (one
reading), and `todays_callers_are_served_unchanged` (each verb with today's
arguments answers every field it answered before with the same value).

Verify: `cargo test --test forge --test forge_github --test forge_project
--test merged --test bridge`, clippy, fmt.

Commit: `Read a GitHub pull request's state, with its checks in ci and a wait for them`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the parser's addition, the wait, Radicle's base, GitHub's
  snapshot and state.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.4: `propose`

**Covers:** 3

**Files:**
- Create: `tests/fixtures/github/` (the answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The contract's addition to `propose` and the GitHub adapter's proposals
(the spec's "The contract" and `propose`; Decisions 13, 14 and 17 to 19).

The parser: `propose` gains `--branch <name>`, optional, carried in
`Proposal::branch`. Radicle ignores it; nothing else of the Radicle adapter
changes.

GitHub `propose(p)`: head and base full SHAs, a one-line title, the body read as
written; `default_branch()`; `git merge-base --is-ancestor <base>
refs/weforge/default-branch/<b>` (exit 1 is `the base is not on the default
branch`).

Without `id`: `branch` required; `GET
repos/<o>/<r>/pulls?head=<o>:<branch>&state=open`; an open pull request at the
proposed head is returned as the result, at another head is refused
`proposal-exists` with its `id`. The branch's tip by `ls-remote` of
`refs/heads/<branch>`: absent is created under a lease on its absence (Decision
19). A tip the local repository holds (`git cat-file -e <tip>^{commit}`) whose
committer is the bot (`git log -1 --format=%ce <tip>` is
`<bot_id>+<bot_login>@users.noreply.github.com`), or which is an ancestor of
the default branch, is pushed over where `owns_branch` says the branch is the
factory's: plainly where the head descends from it, otherwise with
`--force-with-lease=refs/heads/<branch>:<tip>`. Any other tip, or a lease git
finds stale, is `branch-taken`. Then `POST repos/<o>/<r>/pulls -f title=<title>
-f head=<branch> -f base=<b> -f body=<body>`; `{"id": "<number>", "revision":
<head>, "announced": true}`.

With `id`: `pull(n)`; not open is refused with its status as on Radicle; a
`branch` that differs from its `head_ref` is an error. The rule of
`Radicle::propose` on the present head: a head that descends from it needs no
lease; any other needs `lease` naming it, and without one, or with another, is
`proposal-moved` with the present head, before anything is written. Then, in
this order, `PATCH repos/<o>/<r>/pulls/<n> -f title=<title> -f body=<body>`,
and the push of the head to `head_ref`, under git's lease on the present head
where it does not descend; a stale one is `proposal-moved` with what is held. A
head already there is not pushed again. The same answer.

Fixtures, from the captures: `pull-opened.json`, a list of one and an empty list
of it, `push-branch.err`, `push-lease.err` and `push-branch-stale-lease.err`.

Tests in `tests/forge_github.rs`:
`propose_pushes_the_branch_and_opens_a_pull_request`,
`propose_keeps_the_description_as_written` (a Markdown body with paragraphs and
backticks reaches `-f body=` unchanged), `propose_on_github_needs_a_branch`,
`a_base_off_the_default_branch_is_an_error`,
`an_own_earlier_push_is_replaced_under_a_lease`,
`a_tip_someone_else_committed_is_branch_taken` (held locally, and not),
`a_branch_the_owner_made_again_at_the_same_commit_is_branch_taken`,
`a_branch_that_appeared_meanwhile_is_not_pushed_over`,
`a_stale_lease_on_the_branch_is_branch_taken`,
`an_open_pull_request_at_the_same_head_is_returned`,
`an_open_pull_request_at_another_head_is_proposal_exists` (exit 3, its `id` in
the answer, nothing pushed), `an_update_writes_the_description_before_the_head`
(the call log's order; and a description whose write fails pushes nothing),
`a_head_that_descends_is_pushed_with_no_lease`,
`a_rewrite_is_pushed_under_the_lease_it_names`,
`a_rewrite_without_a_lease_is_refused_proposal_moved`,
`a_lease_on_another_commit_is_refused_before_any_write`,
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

#### Task 4.5: `merge` and `delete`, and the head a merge is held to

**Covers:** 4

**Files:**
- Create: `tests/fixtures/github/` (the merge and delete answers below)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The merge on GitHub, and on both forges the refusal of a merge over a red or
unfinished check and of a head the caller did not test (the spec's `merge` in
"The contract" and in "Each verb", and `delete`; Decisions 17 and 19).

The parser: `merge <id> [--head <commit>]`, a full SHA; the trait's `merge`
takes `head: Option<&str>`. `mod.rs`: `pub(crate) fn may_merge(state: &Value,
head: Option<&str>) -> Result<()>`, which refuses `head-moved` where `head` is
given and is not `state`'s, then `ci-pending` and `ci-failed`. The Radicle
adapter's `merge` calls it after its status check; its `ci` is always `none`, so
without `--head` nothing it does changes. A proposal already merged is reported
before either refusal, as today.

GitHub `merge(id, head)`: one `snapshot(n)`, whose head, `ci`, `base` and
branch the whole verb uses; merged answers `{"merged_commit"}` without a call;
not open is refused with its status; `may_merge`; `default_branch()` and a head
other than `state.base` is `target-moved`; `GET repos/<o>/<r>` and the first
allowed of `rebase`, `merge` and `squash` (none allowed is an error); `PUT
repos/<o>/<r>/pulls/<n>/merge -f merge_method=<m> -f sha=<state's head>`: 200
gives `sha`; 409 is `head-moved`; 405 whose message contains `merge conflicts`
is `target-moved`; any other HTTP refusal is `blocked` with GitHub's message.
Then `default_branch()` again and `git rev-parse <head>^{tree}` against
`<sha>^{tree}`; a difference is the error `GitHub merged <n> as <sha> onto a
default branch that moved: its tree differs from the tested tree; the merge
stands`. Then, where the snapshot's `author_id` is the `bot_id` and
`owns_branch` holds, the branch is deleted by Decision 19 on the merged head:
`{"merged_commit": <sha>, "announced": true, "branch_deleted": <bool>}`, true
where it is gone, false where the deletion failed, the branch moved or is not
the App's.

GitHub `delete(id)`: one snapshot; when open, `PATCH ... -f state=closed`; then
the same deletion on its head, a branch moved or absent being no failure;
`{"announced": true}`.

Fixtures, from the captures: `merge-rebase.json`, `merge-commit.json`,
`merge-head-modified.*`, `merge-conflict.*`, `merge-draft.*`,
`push-branch-stale-lease.err`, and settings variants of `repo.json` with rebase,
then merge commits, disallowed.

Tests in `tests/forge_github.rs`:
`merge_rebases_where_the_repository_allows_it`,
`merge_uses_a_merge_commit_when_rebase_is_not_allowed`,
`merge_squashes_only_when_nothing_else_is_allowed`,
`merge_of_another_head_than_the_tested_is_refused_before_asking`,
`merge_refuses_pending_ci_without_asking_github`,
`merge_refuses_failed_ci_without_asking_github`,
`merge_refuses_target_moved_before_asking`,
`a_default_branch_at_a_commit_the_proposal_holds_is_not_moved`,
`a_moved_head_is_head_moved`, `conflicts_are_target_moved`,
`a_draft_or_a_rule_is_blocked_with_githubs_message` (the draft's 405 and a 403
`Repository rule violations found`),
`the_tree_is_compared_with_the_returned_commit_not_the_tip` (the default
branch's tip after the merge is a later commit; success),
`a_tree_that_differs_is_an_error_that_says_the_merge_stands`,
`an_already_merged_pull_request_is_reported_without_a_call`,
`the_branch_is_deleted_under_a_lease_on_the_merged_head`,
`a_branch_that_moved_or_cannot_be_deleted_is_reported_not_failed`,
`the_branch_of_someone_else_s_pull_request_is_left`,
`a_branch_the_owner_made_again_at_the_merged_head_is_left`,
`the_merge_asks_for_the_head_whose_checks_it_read`,
`delete_closes_and_removes_the_branch`,
`delete_of_an_absent_branch_is_no_failure`. In `tests/forge.rs` the existing
merge tests pass unchanged, and `merge_of_another_head_is_refused_on_radicle`;
in `mod.rs`, `may_merge_refuses_another_head_and_pending_and_failed_checks`.

Verify: `cargo test --test forge --test forge_github --test merged`, clippy,
fmt.

Commit: `Merge GitHub pull requests by the repository's own method, never over unfinished or failed checks`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the argument, the check, GitHub's merge and delete.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.6: `branches` and `delete-ref` on GitHub, and the branch a merge leaves

**Covers:** 5

**Files:**
- Create: `tests/fixtures/github/` (branches and activity)
- Modify: `src/forge/github.rs`, `src/close/build.rs`, `commands/close/help.md`, `tests/forge_github.rs`, `tests/close_build.rs`, `tests/close_sweep.rs`, `tests/close_hand.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The two verbs the close and its sweep read of every repository, which the
Radicle adapter serves already, and the one step the close lacks on GitHub (the
spec's `branches` and "The close"; Decisions 18 and 19). Their readers on the
first job's path are `gc weforge-method close build` and the `wake-sweep`
order, which runs over every rig.

`branches`: `GET repos/<o>/<r>/branches?per_page=100`, every page, without the
default branch, each kept where Decision 18 says it is the factory's;
`{"branches": [{"name", "head"}]}`. `delete-ref <ref> --lease <commit>`:
`check_ref`, a full SHA; the default branch is refused as Radicle's is;
Decision 19; `{"deleted": <bool>, "announced": true}`, false where the ref was
already absent. A ref outside `refs/heads/` is deleted the same way.

`close build`, after a merge it has confirmed: where `state` names a `branch`,
it reads `branches`, and where that lists it at the merged head, runs
`delete-ref refs/heads/<branch> --lease <merged head>` and prints `removed:
forge-branch <branch>`; not listed prints `gone: forge-branch <branch>`; listed
at another head, or a refused lease, prints `left:` with the reason, as `close
hand` does. On Radicle `state` names no branch and nothing changes. A failure
of this step does not stop the later ones. The step is one function that `close
build` and the sweep's `close_confirmed` both call: the first has `state`'s
answer, and the second reads `state` of the proposal its helper root records,
only where the rig's forge names a branch. It honors a dry run
(`would-remove:`) and the sweep's handled set, so a branch it dealt with is not
taken up again by the sweep's own. The help says so.

Fixtures, in the shape GitHub's pages give: branches (`{"name", "commit":
{"sha"}}`) and activity (`{"id", "ref", "timestamp", "activity_type", "actor":
{"login", "id"}}`, newest first).

Tests: in `tests/forge_github.rs`, `branches_lists_only_what_the_app_created`,
`a_name_the_owner_made_again_is_not_listed`,
`a_branch_whose_creation_is_not_recorded_is_not_listed`,
`branches_reads_every_page`, `delete_ref_deletes_under_its_lease`,
`a_stale_lease_is_refused_with_what_it_holds`,
`the_default_branch_is_not_deleted`; in `tests/close_build.rs`,
`the_branch_a_merge_left_is_deleted_under_the_merged_head`,
`a_branch_already_gone_is_said_gone`, `a_branch_that_moved_is_left`; in
`tests/close_hand.rs`,
`a_rebased_or_squashed_branch_is_proven_by_its_proposal`; in
`tests/close_sweep.rs`, `an_owner_s_branch_on_the_default_line_is_left`,
`a_deletion_that_failed_is_completed_by_the_sweep_after_a_squash`, and that a
dry run removes nothing.

Verify: `cargo test --test forge_github --test close_build --test close_hand
--test close_sweep`, clippy, fmt.

Commit: `Remove on GitHub the branches a merge leaves, and only those the factory made`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the two verbs and the close's step.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.7: the callers on the first job's path

**Covers:** 6

**Files:**
- Modify: `assets/workflows/publish/preflight.md`, `assets/workflows/publish/propose.md`, `assets/workflows/publish/merge.md`, `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md`, `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `tests/publish.rs`, `tests/skills.rs`, `tests/fragment.rs`, `tests/hand.rs`, `tests/merged.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The texts a dispatched part and a hand's branch go through, in one text for
both forges: none says "on Radicle" or "on GitHub" to choose a command (the
spec's "The callers"). Their readers on the first job's path: publish delivers
the part, and the Mayor's form and the hand's prompt bring the job's own spec
and plan to `main`, since a part is slung only once its plan is merged. The
skills are rewritten in Task 8.4 and gain one line here. Write the prose with
the documentation skill. Apply each change to the text as you find it.

- **Publish, `push`** (`propose.md`): every `weforge-forge propose`, new or
  with `--id`, passes `--branch <slug>`, the slug from `weforge.publish.slug`;
  the step waits for nothing. Its lease rule stands. The sentence that `state`
  supplies no `base` goes; the step keeps comparing the base it saved. The
  description it writes from the final report has a paragraph that says who
  reviewed the build and with what result, from the report's review, on both
  forges.
- **Publish, `open-pr`** (`merge.md`): wherever the step reads `state <id>`
  before deciding whether to merge, on a first run and on a resume, it reads
  `state <id> --wait`, given at least 360 seconds as a command; a `ci` still
  `pending`, or `fail`, parks as today. It merges with `merge <id> --head
  <tested commit>`. A refusal `ci-pending`, `ci-failed`, `head-moved` or
  `blocked` parks as a refusal does, `blocked`'s message recorded. Once `state`
  reads `merged`, after its own merge or in recovery, it requires the merged
  commit and the tested head and no longer reads `ci`; the sentences there and
  at the step's end that say the gate requires `pass` or `none` go, since
  `weforge-merged-check` does not. A park for `blocked` tells the Mayor in its
  mail that the repository's rules hold the merge, and that when its owner has
  merged, a resume of this step finds the merge and finishes the part. The
  preflight's and this step's wording stops assuming Radicle: a merge advances
  the target, and `announced` says whether the forge took the write.
- **The Mayor's fragment**: where it says every forge operation goes through
  `weforge-forge`, and in "the form for merging a hand's branch", each command
  with the hand's worktree as `--repo`: `default-branch` for the base; `propose
  --head <head> --base <base> --title "<slug>: <summary>" --body-file <file>
  --branch <slug>`; `state <id> --wait`; `merge <id> --head <head>`; then `close
  hand ... --proposal <id>`; and that a hand publishes its branch with `push-ref
  refs/heads/<slug>`, which the Mayor's briefs tell it.
- **The hand's prompt**: a hand reaches a project's forge through
  `weforge-forge`, and publishes its branch with `push-ref refs/heads/<slug>`.
- **`ship` and the `radicle` skill**: a paragraph at the head of each, and
  nothing else of them: it serves a project whose forge is Radicle, which is
  one whose `.weforge/config.toml` names no other; on any other, a hand
  publishes its branch with `weforge-forge push-ref refs/heads/<slug>` and
  tells the Mayor, who merges it. Their descriptions say "on Radicle" where
  they do not already.

Tests, by the Global Constraints' rule on prose: `tests/skills.rs` reads every
`weforge-forge <verb>` in the skills, prompts and the fragment and checks each
verb and flag, with `--repo <path>` before the verb and a line's continuation
joined, against the program's `--help`. `tests/publish.rs` checks that each
`propose` in the steps carries `--branch` and each `merge` `--head`.
`tests/merged.rs` gains `a_merged_proposal_passes_whatever_its_checks_now_read`
(`pending` and `fail`) if it lacks it. Pins of rewritten prose go.

Verify: `cargo test --test publish --test skills --test fragment --test hand
--test links`, clippy, fmt.

Commit: `Bring publish, the Mayor and a hand's branch through the forge contract on either forge`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the prompts, the fragment, the hand's prompt and the two
  lines.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.8: the record and the documents

**Covers:** 7

**Files:**
- Create: `docs/adr/<NNNN>-every-forge-operation-goes-through-the-forge-contract-to-the-forge-a-project-names.md`
- Modify: `docs/reference.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md`, `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The pack says what it now does (the spec's "Findings this change takes" and "The
records"). Write the documents with the documentation skill.

The record, Proposed: every forge operation of the pack goes through
`weforge-forge`, which reads the forge from the project's
`.weforge/config.toml` and has one adapter per forge; on GitHub the adapter
acts as the App of the running account's one settings file and reads no other
credential; and the skills for a hand's own delivery and for issues are what
still reaches Radicle directly, until Part 8. It cites weforge-commons' ADRs
0020 to 0023, 0033 and 0034. ADR 0020 of this repository gains `Amended <date>
by [ADR NNNN](<file>): the forge the bridge publishes to is the one the scope's
repository names, and a hub on GitHub is leased there by git.`

`docs/reference.md`: in the paragraph on the programs, the forge is the
project's file's, `--forge` overrides it for a test, and `WEFORGE_FORGE_CMD`
names the program the bridge and the merged check run; that every forge
operation goes through `weforge-forge` is said of the loop, and the exception
beside it; the contract's verbs and the two adapters, with what GitHub's does
not serve yet. `docs/delivery.md`: that a machine on which a factory works on
GitHub needs `gh`, the minter with its timer, and the settings, by
weforge-infra's module. `docs/roadmap.md`: the GitHub adapter as built and not
yet proven, and Part 8's work as next. `AGENTS.md`'s first paragraph: a change
is merged on the forge the project names, Radicle for this repository.

Verify: `cargo test --test links --test pack`, clippy, fmt.

Commit: `Record that the loop reaches the forge a project names, by one contract with two adapters`.

- [ ] **Step 1: the record and the amendment.**
- [ ] **Step 2: the documents.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 4.9: the minter, and the factory's identity in commits

**Covers:** 8

**Files:**
- Create: `src/bin/github_token.rs` (the binary `weforge-github-token`), `src/github_token.rs`, `tests/github_token.rs`, `src/identity.rs`, `src/bin/identity.rs` (the binary `weforge-identity`), `commands/identity/run.sh`, `commands/identity/help.md`, `tests/identity.rs`
- Modify: `Cargo.toml`, `flake.nix`, `src/lib.rs`, `src/github_settings.rs`, `src/hand.rs`, `tests/hand_command.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

Two small programs, in two commits, the second reviewed for itself.

The minter (the spec's "The credential and its boundary", the minter; Decisions
4 to 6). It runs as the minter's account and reads the settings at
`<home>/public/github.toml`, its home from its own passwd entry; then the key
at `key_path`, which nothing else in the pack reads but the registration. A
file the tests name by Decision 4's variable stands for the first. It makes a
JWT, RS256, with `iat` 60 seconds in the past, `exp` 540 seconds after now and
`iss` the `client_id`; asks `POST
app/installations/<installation_id>/access_tokens` with the body's
`permissions`: `contents`, `pull_requests`, `issues` and `workflows` `write`;
`actions`, `statuses`, `checks` and `metadata` `read`; and repository creation
by the name GitHub's page of the call gives it, read at the build. Naming them
narrows nothing today; it keeps a later widening of the App's permissions from
reaching the sessions unasked. It writes the token and its `expires_at` to a
temporary file beside `token_file`, mode 0440, then renames it over
`token_file`. Where the settings are absent, or partial for want of
`installation_id`, it writes nothing, says that the registration is not
finished, and exits 0, so that a timer on a machine not yet registered raises
no alarm; settings that are malformed or unreadable, or a key that is missing
beside an installation, exit 1.

The JWT reaches GitHub in the request's header, given to the HTTP call by its
environment, a file of the minter's own or a pipe, never by an argument. The
call is `curl --config -`, the JWT in a header on its standard input (Decision
26 as amended on 2026-12-22), and the signing is Decision 26's; no token, JWT
or key is on any command line. It
prints the expiry alone on success, and on failure GitHub's message without the
request. `src/github_token.rs` gives the registration the JWT and the minting
as functions.

Tests in `tests/github_token.rs`, against the test double: the JWT's three
claims and its header, verified with the test key's public half; the request's
path and its `permissions`; the token file replaced whole and of mode 0440, the
old one standing when GitHub refuses; no argument of any call holding the key,
the JWT or the token; a missing key, an unreadable one and GitHub's refusal
each an error that prints no secret; no installation, no write and exit 0.

**The identity.** `gc weforge-method identity --repo <path>` runs
`weforge-identity`: when the project's file names GitHub it writes `user.name`
`<bot_login>` and `user.email` `<bot_id>+<bot_login>@users.noreply.github.com`
into the repository's own git configuration, and for a project on Radicle it
does nothing. The hand command calls the same function on the repository it is
given, before it makes the worktree; a failure there is said and stops the
start, since commits under a person's name would follow.

Tests in `tests/identity.rs`: both forges, a worktree taking the identity from
its repository, and partial settings an error; in `tests/hand_command.rs`, that
the start writes it on GitHub and not on Radicle.

Verify: `cargo test --test github_token --test identity --test hand_command`,
clippy, fmt.

Commit: `Add the minter, the one reader of the factory's GitHub App key`, then `Sign the factory's commits on GitHub as its App's bot`.

- [ ] **Step 1: the minter's tests, then the minter**; expected: fail, then
  pass.
- [ ] **Step 2: its commit.**
- [ ] **Step 3: the identity's tests, then the program, the command and the
  hand's call**; expected: fail, then pass.
- [ ] **Step 4: clippy and fmt, and its commit.**

#### Task 4.10: the App's registration

**Covers:** 9

**Files:**
- Create: `assets/github/manifest.json`, `src/bin/github_register.rs` (the binary `weforge-github-register`), `src/github_register.rs`, `tests/github_register.rs`
- Modify: `Cargo.toml`, `src/lib.rs`, `src/github_settings.rs`, `README.md`, `docs/reference.md`, `docs/delivery.md`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The registration (the spec's "Registering and installing the App"; Decisions 4
to 6). `weforge-github-register <owner's login> [--name <name>]
[--replace-key]` runs as the minter's account, whose home it takes from its
passwd entry, at a terminal, and says so and stops where it has none. It talks
to a person reading on a phone beside a terminal: short lines, one step at a
time.

The manifest: `name` the one given, or `<login>-weforge` (the login proposes
the name and nothing more; the settings take the login GitHub returns); `url`
WeForge's site; a `description` that it is the owner's WeForge factory;
`public: false`; no `hook_attributes` and no events; `default_permissions` as
Task 4.9's, no `administration`; `redirect_url` `http://127.0.0.1:<port>/`. A
name over 34 characters is refused before anything is written.

What it finds decides where it begins:

1. **Nothing.** A random state of 32 bytes in hex, saved with the manifest and
   the port in `registration.json`; Decision 25's link, printed, and opened
   with `xdg-open` where one exists; a listener on that port for one request,
   and at the same time a prompt for the pasted address, not echoed. The state
   checked, the code taken from either and exchanged at once by `POST
   app-manifests/<code>/conversions`, by `curl --config -`, its URL on standard
   input. The App in the answer compared with the manifest (permissions,
   events, `redirect_url`, not public): a difference writes nothing and tells
   the owner to delete that App. Then the settings without `installation_id`
   (`client_id`, `slug`, `bot_login`, `owner_id`, `owner_login`, `key_path`,
   `token_file`), then the key, each by a rename, and `registration.json`
   removed. The client secret and the webhook secret are discarded unwritten
   and unprinted. Then case 4.
2. **Only the saved state.** The same link is printed again, for an App not yet
   created, and the prompt asks for the address of one that was; the listener
   is opened on the saved port. A code GitHub refuses, or the owner's word
   (`new`) that there is no address, tells them to delete the App at GitHub if
   one was made, which was never installed and holds nothing, and begins case 1
   again.
3. **The settings without a key, or with one that is not the App's:** `GET app`
   with its JWT is answered 401, or with another `client_id`. Any other failure
   of that call, a network's or GitHub's own, is said, changes nothing and
   exits 1. It prints the App's settings page,
   `https://github.com/settings/apps/<slug>`, where the owner makes a new
   private key, takes the downloaded key's text at a prompt not echoed until
   its closing line, writes it, and goes on to case 4. `--replace-key` comes
   here with a key that works.
4. **The settings and the key agree.** `bot_id` from `GET
   users/<slug>%5Bbot%5D` where it is missing. Without `installation_id`: the
   installation page, `https://github.com/apps/<slug>/installations/new`,
   printed; every 5 seconds for 10 minutes `GET
   users/<owner_login>/installation` with the App's JWT until it answers; the
   ID written; at the limit it says that running it again goes on from here,
   and exits 1. Then the minter once, and the repositories the installation
   holds printed, one a line. This last is all a run does where everything
   stands.

A key without settings is an error that names both paths and changes nothing. A
new key is written beside the old and takes its place only when `GET app` has
answered for it.

The logic is `github_register::run(world: &mut dyn World, args)`, where `World`
gives everything outside it: the random state, a free port, the time and the
wait between polls, a line and an unechoed text from the terminal, the
redirect, opening a link, printing, each HTTP call, and each write, rename and
removal of a file. The binary's `World` is the real one; the tests' records
each call, answers from a script, and can stop the run after its n-th write. No
case prints the code, the key, a JWT or a token, and the prompt says that what
is pasted must not be sent anywhere else.

The README gains the owner's steps: run the command, open the link, create the
App, install it on the chosen repositories, and that running it again goes on
from where it stopped; and that a key is replaced from the App's settings,
never restored from a copy; and that where a factory's workers could become
administrator of its machine, a session that did could read the key. The
reference and the delivery guide list the three new programs.

Tests in `tests/github_register.rs`, over the scripted `World`, and one over
the binary's with the double as `curl`, `gh` and `openssl` and a real loopback
client: the manifest's fields and `--name`; the link's fragment; a wrong state
refused; the code from the redirect and from a pasted address each exchanged
once; an App that differs from the manifest writes nothing; the order of the
writes and their modes;
`a_run_stopped_after_each_write_goes_on_when_run_again`, over each write in
turn, with one exchange and one App; a spent code begins again with the owner
told to delete the App; settings without a key take a new one and keep the App;
`a_failure_of_github_s_own_changes_no_key`; the wait's limit, and a second run
that finds the installation without another exchange; a complete registration
changes nothing; no argument and no output holds a secret.

Verify: `cargo test --test github_register --test links --test pack`, clippy,
fmt; then `nix flake check` as the Global Constraints run it, passing.

Commit: `Register the factory's GitHub App from the pack's manifest`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the manifest and the registration.**
- [ ] **Step 3: run the tests, clippy, fmt and `nix flake check`**; expected:
  pass.
- [ ] **Step 4: commit.**

### Part 5: the city, delivery on the main city

The merged pack on the main city's host, and later that city's own App (the spec's
part 5). In the city's scope. Tasks 5.1 and 5.3 follow part 4 as any change of
the pack is delivered; nothing of the private city waits on them. Task 5.2
waits on the operator's city's move to WeForge's hosting and on the record of the
first job (amended on 2026-12-22, when the operator decided that Babbie goes away
after that move).

#### Task 5.1: the programs

- [ ] `docs/delivery.md`'s steps 1 and 2 with part 4's merged commit, the
  deploy sharing one already due where there is one. Then `weforge-forge
  --version` in the system profile names that commit, `weforge-forge merge
  --help` shows `--head`, and `weforge-forge --repo <the pack's checkout>
  default-branch` answers as it did.

#### Task 5.2: the main city's App, and the first credentials retired

Babbie gets no App: its sessions have root there, and it goes away. The main city
gets its App on the machine it moves to, and the first credentials end with
Babbie. This task is that move's to schedule: Step 1 is deployed with the new
machine, before the city starts there; Steps 2 and 3 follow its first boot; and
Step 4 waits on Step 3 alone.

- [ ] **Step 1: the module.** In weforge-infra, a hand switches Task 3a.2's
  module on for the city's new machine, serving the city's account. The branch
  that ends Babbie removes the fine-grained token's secret, its check, its
  fixture and its documents. The weforge-infra task is in that rig's scope.
- [ ] **Step 2: the registration.** After the deploy the Mayor puts one request
  to the operator, for one sitting: run `weforge-github-register` as the
  minter's account and install the App, `pentaxis93-weforge`, on the scratch
  repository. The command prints what it holds.
- [ ] **Step 3: the check.** As the factory's account: `weforge-forge --repo <a
  checkout of the scratch repository> default-branch` answers; the key cannot
  be read; the token file is the minter's and 0440. The token's content is
  never read for the check.
- [ ] **Step 4: the operator's act**, in the same request, to be done once the
  Mayor reports the check: revoke the fine-grained token on GitHub, delete it
  from where they keep it, and remove the GitHub login stored in the account
  the workers run as. The answer is recorded on the part. Should the operator
  retire both sooner, as the spec suggests, this step is done then and Step 1's
  removal goes with it.

#### Task 5.3: the city's pin

- [ ] The `pin` order moves it once Task 5.1's programs are installed. `gc
      weforge-method pin --check` prints `level:`; record the pin's commit.

### Part 3b: the App's trial, on the private city's machine

Amended on 2026-12-23 by parts 11 and 12. The sender stands on this machine
before the App is registered (Decision 8 of the check's spec), so no session
here ever holds a token that writes. Step 0 is new. Where a step below
writes by `gh api` or git with a token in hand (Steps 2, 4 and 5), the hand
that deploys the machine makes that write through the deploy's own admin
login, as the sender's account with the sender's token, and no session of
the city does; what a step does through `weforge-forge` goes through the
sender.

What that request carries for this part, which the Mayor has
`first-job-clear`'s request say: run `weforge-github-register <login> --name
<the chosen name>` as the minter's account; install the App on the chosen
repository and on `pentaxis93/weforge-adapter-trial`, in the one act; and
that the trial will try, and must fail, to write to one named repository of
theirs outside the installation, which the hand picks among those the
operator would not mind a test on.

- [ ] **Step 0: the sender first.** Before the registration: the machine's
  declaration holds the minter and the sender together, from a pack pinned at
  part 11 or later (Task 12.1), and no generation of the machine has had a
  minter without the sender; `/etc/weforge/github-send` stands; the minter's
  run says the registration is not finished; a request to the socket is
  answered an error and sends nothing. After the registration and the
  installation, before any check is placed: the minter's mark stands; the
  city's account holds no other credential for GitHub (no stored login under
  any `gh` directory, no SSH key, no token in the supervisor's environment);
  with the sessions' token a write is refused by GitHub; and a clean branch's
  `weforge-forge push-ref` to each of the two repositories is answered an
  error for want of a check, no ref appearing. Then the deploying hand places
  the drill's check for the scratch repository under its number: a program
  that refuses one made-up word and passes everything else, written to
  Decision 2 of the check's spec. The chosen repository has no check yet, and
  its rig stays suspended until Task 12.2 is recorded.
- [ ] **Step 1: the boundary of the machine.** The registration's last lines
  name the two repositories and no other. As the factory's account, the
  settings and the token can be read and the key cannot; `weforge-forge --repo
  <a checkout of the scratch repository> default-branch` answers `main`, the
  checkout made as Task 7.1 makes it.
- [ ] **Step 2: proposals.** Through `weforge-forge` in that checkout, its
  identity set by `gc weforge-method identity`: a branch pushed with
  `push-ref`, proposed, `state --wait` read to `pass`, a comment written on it
  by `gh api`, and merged; two more, merged by a merge commit and by a squash,
  by `gh api` with the token in its environment, since the repository allows a
  rebase first. For each: whom GitHub names as author and committer, the
  comment's author as the API gives it (`user.id`, `user.type`), `state`'s
  `base` before and after, and that the branch is gone. How GitHub shows a
  commit under the bot's name.
- [ ] **Step 3: branches.** `GET
  repos/.../activity?activity_type=branch_creation`: whether it names the bot
  for a branch the App pushed first, and by what login and ID; `branches` lists
  that branch and not one the operator made there, if one stands. If the
  reading does not serve, Decision 18's other rule is built before the drill.
- [ ] **Step 4: the boundary of the installation.** With the App's token an
  issue, a comment, a push of a new branch `weforge-boundary-test` and a pull
  request are attempted on the named repository, and each must be refused,
  while Step 2's writes on the scratch repository succeeded. A write that
  succeeds is undone where the App can undo it, recorded exactly, and stops the
  trial and the first job: the operator decides what follows.
- [ ] **Step 5: issues and a new repository,** at any time before part 8, by
  `gh api`, for Part 8's fixtures: one opened, listed beside an open pull
  request, commented on, closed as completed and one as not planned, each read
  back; and one named by a pull request with `Resolves #<n>.`, merged by the
  App, and what the issue then says; and a repository created with `POST
  user/repos`, private, which is in the installation's list, and the answer to
  its name asked for again.
- [ ] **Step 6: the captures.** The answers reduced as those of the first trial
  are, and read whole by the hand before they leave the private record: no
  token, key or JWT; no repository but the scratch one; no account but the
  operator's public login and the bot's; no ID of a store. They are for
  `docs/superpowers/builds/github-adapter/captures/app/`, and handed to the
  main city's Mayor, whose hand carries them to `main`. An answer of Steps 1 to
  4 that contradicts the spec or a Decision is mended in the pack by the main
  city, with the document, before the drill, and one of Step 5 in part 8's task
  that rests on it; through the liaison where it changes what was approved.

### Part 7: the drill

Amended on 2026-12-23 by parts 11 and 12: the drill runs through the sender,
on the scratch repository, whose check the deploying hand placed at part
3b's Step 0. Task 12.2 follows Task 7.4, and the chosen repository's rig
stays suspended until it is recorded.

The GitHub lifecycle on the scratch repository, on the delivered pack, in the
private city (the spec's part 7). Its Mayor's, with hands where named. Tasks
7.1, 7.3 and 7.4 come before the first job, in that order, and
`first-job-clear`'s Task 5.4 reads their evidence; the rest come after it.
Evidence goes to the private operating record, and what it shows of the adapter
to this part's beads.

#### Task 7.1: the rig

- [ ] **Step 1: the checkout,** with no credential but the App's: `git init` in
  the city's approved place, `git remote add origin
  https://github.com/pentaxis93/weforge-adapter-trial.git`, `weforge-forge
  --forge github --repo <it> default-branch`, which fetches `main` as the App,
  and `git checkout -b main refs/weforge/default-branch/main`. These are the
  Mayor's setup steps, held in no skill, prompt, order, fragment or script. Its
  `.weforge/config.toml` names `github`.
- [ ] **Step 2: the rig,** added as the city's procedure adds one, its store's
      publishing off, and `gc weforge-method identity --repo <it>`; `gc doctor
      --check weforge-method:formulas-win` passes for it.

#### Task 7.3: the Mayor merges a hand's branch, the drill's own plan

- [ ] A hand writes the drill's spec and plan in the scratch rig, on a branch
  named `github-adapter-drill`, in the form below, commits them, publishes the
  branch with `push-ref refs/heads/github-adapter-drill` and tells the Mayor,
  who approves the plan, merges it by the fragment's form, and closes the hand
  with `--proposal`. This is how the first job's own plan reaches its
  repository. Record the pull request, the method GitHub used, the merged
  commit, and that the branch is gone.

The spec, `docs/superpowers/specs/<date>-github-adapter-drill-design.md`, has
`## Intent` (two small functions, so that a dispatched change of two tasks goes
through the loop) and `## Non-goals` (anything else). The plan,
`docs/superpowers/plans/<date>-github-adapter-drill.md`, has `` Slug:
`github-adapter-drill` `` and `**Spec:**` with that path in its header, and:

```markdown
### Part 1: <the scratch rig's name>, two functions

Built by the dispatched path. Done when both are on `main`.

**Requirements**

1. `sub` subtracts and says when it cannot.
2. `mul` multiplies and says when it cannot, and the README names the three functions.

#### Task 1.1: sub

**Covers:** 1

In `src/lib.rs`, `pub fn sub(a: u64, b: u64) -> Option<u64>` is `a.checked_sub(b)`, with a
test of both outcomes.

Verify: `cargo test`.

Commit: `Add sub`.

#### Task 1.2: mul, and the functions named

**Covers:** 2

In `src/lib.rs`, `pub fn mul(a: u64, b: u64) -> Option<u64>` is `a.checked_mul(b)`, with a
test of both outcomes; one line of the README names `add`, `sub` and `mul`.

Verify: `cargo test`.

Commit: `Add mul and name the functions`.
```

#### Task 7.4: the dispatched part, and its merge asked for twice

- [ ] **Step 1: the part.** The change's epic, labelled `github-adapter-drill`,
  in the private city; then `gc weforge-method derive <the merged plan> --part
  1` makes the part's beads and build inputs.
- [ ] **Step 2: the sling,** as the fragment has it. Publish proposes one pull
  request from the slug's branch, waits for Actions with `state --wait` and
  merges it. Record the pull request, the `ci` it read and when, the merge's
  method and commit, that the pull request and its commits are the App's, that
  its description says who reviewed the build and that it carries no review
  comment, which is right (the spec's "What a delivered change looks like"),
  that its branch is gone, and the rig left clean.
- [ ] **Step 3: the replay.** `state <id>` read and kept; `merge <id> --head
  <tested commit>` again answers the same merged commit; `state` reads the same
  status, head, base and commit; and no second pull request comes from the
  branch.

#### Task 7.2: a hand's work through `ship`, once part 8 is delivered

- [ ] A hand in the scratch rig makes one small change and delivers it with
  `/weforge-method.ship`: proposed with `--branch`, reviewed, its review
  recorded and read back (one counting accepting review at the head), checks
  waited for, merged, and closed with `--proposal`. Record the pull request,
  the review's record and the merged commit.

#### Task 7.6: the owner's approval

- [ ] The first pull request of the App's that the operator approves on GitHub
  in the course of their work, the first job's among them, is recorded here
  with the review GitHub shows. Nobody asks for one. owner-merge's captures of
  the owner's reviews may be taken from it.

#### Task 7.7: the rig leaves

- [ ] The rig leaves the private city, and one run of its sweep and of its other
      orders passes without it. The repository stays.

#### Task 7.5: the planning store, from the main city

After Task 5.2.

- [ ] **Step 1: the rig and the publish.** The scratch repository as a rig of
  the main city, made as Task 7.1 makes it and named in the bridge's allowlist
  (`WEFORGE_BRIDGE_PUSH`). A bridge run prints its scope published; its record
  names the commit of `refs/dolt/data` it pushed, `A`, and the commit's parent,
  `P`, is read locally (`git rev-parse A^`).
- [ ] **Step 2: the replace.** With the rig out of the allowlist for Steps 2 to
  4: the local `refs/dolt/data` set to `P` (`git update-ref refs/dolt/data P
  A`); `weforge-forge --repo <the checkout> push-ref refs/dolt/data --lease A`
  answers exit 0 with `"replaced": A`.
- [ ] **Step 3: the stale lease.** The same command again answers exit 3,
  `{"refused": "stale-lease", "held": P}`.
- [ ] **Step 4: the restore.** The local ref set back to `A` (`git update-ref
  refs/dolt/data A P`); a plain `push-ref refs/dolt/data` answers exit 0; the
  rig rejoins the allowlist and the next bridge run passes. Record the four
  answers.
- [ ] **Step 5: the rig leaves** the bridge's allowlist, then the city; one run
  of the bridge and one of `wake-sweep` pass without it.

### Part 6: the documents elsewhere

After Task 5.3. Hands, one per repository. Done when both are merged.

#### Task 6.1: weforge, the city

- [ ] **Step 1: the `Delivery:` line** of `AGENTS.md`: by the forge the
  repository names, through `weforge-forge`.
- [ ] **Step 2: the briefs.** The Mayor's brief templates and any standing
  brief under the city's `docs/` that tell a hand to `git push` its branch say
  `weforge-forge --repo <worktree> push-ref refs/heads/<slug>`.
- [ ] **Step 3: the reading.** `city.toml`, `pack.toml`, the city's prompt and
  every file under its `orders/`, `formulas/` and `template-fragments/` read
  with the one-path test's patterns (`grep -nP`); each finding moved to the
  contract in this branch, or recorded as none. Commit `Deliver by the forge
  each repository names, through the forge contract`.

#### Task 6.2: weforge-commons, CONTRIBUTING

- [ ] Where it says delivery is by Radicle patches: delivery is by the forge
  the repository names, through the WeForge pack's forge contract; its Radicle
  forms stay, said of the repositories that name Radicle, as every WeForge
  repository does. Commit `Say that delivery is by the forge a repository
  names`.

### Part 8: weforge-method, issues through the forge contract

Repository weforge-method, rig `weforge-method`, as part 4: one convoy over
Tasks 8.1 to 8.7 in that order, after part 4 has merged and part 3b's captures
are on `main`. It never comes before the first job's work. The part is done
when its seven tasks are merged through publish. Its delivery follows as part
4's did, and then Tasks 7.2 and 10.1 prove it; they gate the shipping of GitHub
support to others and not this part's close.

**Requirements**

1. `review` and `reviews` record and read reviews on GitHub as on Radicle, and
   count only the App and those with authority over the repository.
2. `issues` and `issue` read a project's issues on both forges in one shape,
   and a proposal names the issues it resolves, in the forge's own words, and
   reports them.
3. `open-issue`, `take-up-issue` and `close-issue` perform the loop's acts on
   both forges, write only what is missing, and never write outside the App's
   installation.
4. The skills and the fragment deliver a hand's work and work an issue by the
   verbs alone, in one text for both forges.
5. A test fails on any second path, and the documents say so.
6. `create-repository` makes a repository in the owner's account on GitHub
   through the App, its visibility always named.
7. A city whose own repository is on GitHub moves its pin through the contract.

#### Task 8.1: `review` and `reviews` on GitHub

**Covers:** 1

**Files:**
- Create: `tests/fixtures/github/` (comments and permissions)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

On a machine with a sender (part 11) each call of this task that writes is a
row the task adds to the sender's table in `src/github_send.rs`, every value
going to the project's check (Decision 5 of
`docs/superpowers/specs/2026-12-23-outbound-check-design.md`), with the row's
tests beside Task 11.2's.

GitHub's half of the two verbs `ship` and owner-merge's publish read, Radicle's
being built (the spec's `review` and `reviews` and "Where a review is
recorded"; Decision 20).

`review`: the arguments checked as Radicle's are, by code moved to `mod.rs`
where both use it; `state`; not open is refused with its status; a head other
than `--head` is `head-moved`; `POST repos/<o>/<r>/issues/<n>/comments -f
body=<review_record(...)>`; `{"announced": true}`. `reviews`: `GET
repos/<o>/<r>/issues/<n>/comments?per_page=100`, every page; each comment whose
body `read_review_record` reads is reported with its verdict, head,
fingerprint, `user.login` as author, and Decision 20's `counts`.

Fixtures, from the captures: `comments.json` as a page with a second one,
`comment.json`, `permission-admin.json` and `permission-none.json`; and the
App's comment as part 3b captured it.

Tests in `tests/forge_github.rs`: `review_writes_the_fixed_part_and_the_body`,
`review_refuses_a_moved_head`,
`reviews_reads_only_comments_that_carry_the_record`,
`a_review_by_the_factorys_app_counts` (with no call to `GET user`),
`a_review_by_an_account_with_write_access_counts`,
`a_review_by_an_account_without_it_or_by_another_bot_does_not`,
`the_comments_association_is_not_read`, `reviews_reads_every_page`.
`tests/forge.rs` passes unchanged.

Verify: `cargo test --test forge --test forge_github`, clippy, fmt.

Commit: `Record and read the factory's reviews on GitHub through the forge contract`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the two verbs, and the arguments' checks shared.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 8.2: `issues`, `issue`, and what a proposal resolves

**Covers:** 2

**Files:**
- Create: `src/forge/issues.rs`, `tests/forge_issues.rs`, `tests/fixtures/github/` and `tests/fixtures/radicle/` (issues)
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The reading half of the issue verbs (the spec's "Issues", and "The GitHub
adapter" and "The Radicle adapter's issues"; Decisions 20, 23 and 24).

`src/forge/issues.rs` holds `pub struct Issue { id, reference, title, author,
factory, counts, at, text, status, labels, comments }`, `factory` whether the
factory wrote it, `pub struct IssueComment { id, author, at, text, factory,
counts }`, the fixed words, and `taken_up(&Issue) -> Option<String>`, the slug
of the newest comment that is the factory's and is exactly the take-up's words.
The trait gains `fn issue(&self, repository: Option<&str>, id: &str) ->
Result<Issue>` and `fn issues(&self, repository: Option<&str>, all: bool) ->
Result<Vec<Issue>>`, whose entries carry no comments. The bin prints the spec's
fields.

Parser: `issue <id> [--in <repository>]`, `issues [--all] [--in <repository>]`,
`propose ... [--resolves <id>]...`. `--in` is a RID (`rad:z...`) on Radicle and
`<owner>/<name>` on GitHub, anything else an error that says which is wanted.

GitHub: `GET repos/<o>/<r>/issues/<n>` and `.../comments?per_page=100`, every
page; an answer that carries `pull_request` is the error `<n> is a pull
request, not an issue`; a 410 is refused `issues-off`. `issues`: `GET
repos/<o>/<r>/issues?state=open|all&per_page=100`, every page, without entries
that carry `pull_request`. `reference` `<o>/<r>#<n>`; `factory` where `user.id`
is the `bot_id`; `counts` by Decision 20.

Radicle: `rad cob list --repo <rid> --type xyz.radicle.issue` and `rad cob show
--repo <rid> --type xyz.radicle.issue --object <id>` of each, one that
`is_missing` says is gone passed over; `issue` takes a full ID, or a short one
that a single listed ID begins with. The thread's comments in its timeline's
order: the first is the description and its author the issue's; each text its
last edit's; `at` its first edit's; authors compared by `did_of`; `counts` for
the running DID and the repository's delegates, read once for `<rid>`. `status`
is `state.status`. `reference` is `<name> issue <id>`, the name from `rad
inspect <rid> --payload`.

`--resolves`: each ID checked for its form (a number, or a full issue ID), the
sentences joined as the description's last paragraph, `Resolves #<n>.` or
`Resolves issue <id>.`, each left out where the description already holds it.
With `--id`, the sentences of the present description are kept: an update's new
body loses none, and only a person's own edit takes one away. `state` gains
`resolves`, read from the description by the same form (`Resolves #<n>.` or
`Resolves issue <40 hex>.`, whole sentences). On GitHub other keywords a person
wrote are not read; GitHub acts on them.

Fixtures: part 3b's captures and `issue-open.json`, `issue-closed.json`; for
Radicle, a real issue's object captured by reading, never writing, from a
public WeForge repository.

Tests in `tests/forge_issues.rs`, each run over both adapters where it can be:
the same case gives the same shape and values;
`a_pull_request_is_not_an_issue`, `issues_leaves_pull_requests_out`,
`issues_reads_every_page`, `a_deleted_radicle_issue_is_passed_over`,
`an_edited_text_is_read_as_last_edited`,
`a_stranger_does_not_count_and_the_owner_does`,
`the_newest_take_up_by_the_factory_is_read_and_a_quoted_one_is_not`,
`closed_as_not_planned_duplicate_or_without_a_reason_is_closed`,
`issues_turned_off_is_refused`, `another_repository_is_read_by_in`,
`a_proposal_names_what_it_resolves_once`, `state_reports_what_it_resolves`,
`an_update_keeps_the_sentences`; and in `tests/forge.rs`,
`todays_callers_are_served_unchanged` with `resolves` added.

Verify: `cargo test --test forge --test forge_github --test forge_issues`,
clippy, fmt.

Commit: `Read a project's issues through the forge contract, and name in a proposal those it resolves`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the shape, the reading on both adapters, and `--resolves`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 8.3: `open-issue`, `take-up-issue` and `close-issue`

**Covers:** 3

**Files:**
- Modify: `src/forge/issues.rs`, `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `tests/forge_issues.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

On a machine with a sender (part 11) each call of this task that writes is a
row the task adds to the sender's table in `src/github_send.rs`, every value
going to the project's check (Decision 5 of
`docs/superpowers/specs/2026-12-23-outbound-check-design.md`), with the row's
tests beside Task 11.2's.

The loop's acts on an issue (the spec's "Issues"; Decision 23). They are
written once, in `src/forge/issues.rs`, over the adapters' primitives: the
trait gains `open_issue(repository, title, body) -> Result<String>`,
`write_on_issue(repository, id, text)`, `label_issue(repository, id, slug)`
(nothing on GitHub), `end_issue(repository, id, solved)`,
`may_write_issues(repository)` and `announce_issue(repository) -> bool` (true
on GitHub). Every act calls `may_write_issues` first: on GitHub the repository
is in `GET installation/repositories`, every page, or the act is refused
`not-installed` with no other call; on Radicle it is always allowed, as today.
Each act reads, writes what is missing, announces, and answers.

- `open-issue --title <t> --body-file <f> [--in <repository>]`: a one-line
  title; an open issue of that title whose `factory` is true is refused
  `exists` with its `id`, after it has been announced again; `{"id",
  "reference", "announced"}`.
- `take-up-issue <id> --slug <slug> [--in <repository>]`: not open is refused
  with its status; the take-up's comment where `taken_up` is not the slug, so
  that a change that takes an issue back after another says so again, and once;
  then the label where it is missing; `{"announced"}`.
- `close-issue <id> --solved --slug <slug> --proposal <p> [--in <repository>]`:
  `state(<p>)` of `--repo`; not merged is refused `not-merged`; the words with
  its `merged_commit`. `close-issue <id> --answered --body-file <f> [--in
  <repository>]`: the text as written, not empty. One of the two forms is
  required, with its own arguments and none of the other's. An issue whose
  status is already the act's (`solved`, or `closed`) gets the comment where it
  is missing; one whose status is the other is refused with it; an open one
  gets the comment where it is missing and is then ended. `{"status",
  "announced"}`.

GitHub: `POST repos/<o>/<r>/issues -f title= -f body=`, `POST
.../issues/<n>/comments -f body=`, `PATCH .../issues/<n> -f state=closed -f
state_reason=completed|not_planned`. Radicle: `rad issue open --repo <rid> -t
<t> -d <body>`, the new ID read back from its output; `rad issue comment <id>
--repo <rid> --message=<text>`; `rad issue label <id> --repo <rid> --add
<slug>`; `rad issue state <id> --repo <rid> --solved|--closed`; each with
`--no-announce`, and then one `rad sync` of that repository as `announce` runs
it. Read the installed help for the forms before the fixtures.

Tests in `tests/forge_issues.rs`, over both adapters:
`each_act_writes_its_words_and_ends_as_it_says`;
`each_act_stopped_after_each_write_and_run_again_leaves_what_one_run_leaves`
(the double's answers after each write in turn);
`a_merge_that_closed_the_issue_leaves_the_comment_alone_to_write`;
`an_issue_closed_the_other_way_is_refused_and_nothing_is_written`;
`a_proposal_not_merged_closes_nothing`;
`an_issue_another_change_took_up_is_taken_up_too`, and taken back by the first
is said once more and no oftener; every case again with `--in` naming a second
repository; `an_open_issue_of_the_same_title_by_the_factory_is_refused_exists`,
and one by a person is not;
`an_issue_of_another_repository_names_the_proposal_in_full`;
`outside_the_installation_nothing_is_written` (the call log holds the list's
reading alone); `a_slug_is_checked`;
`a_failed_announcement_is_said_and_made_again_on_a_rerun`.

Verify: `cargo test --test forge --test forge_github --test forge_issues`,
clippy, fmt.

Commit: `Open, take up and close an issue through the forge contract, each act once however often it is run`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the acts, and the primitives on both adapters.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 8.4: the words for a hand's delivery and for issues

**Covers:** 4

**Files:**
- Create: `skills/forge/SKILL.md`
- Modify: `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `skills/README.md`, `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md`, `tests/skills.rs`, `tests/fragment.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

A hand delivers its own work and works an issue by the verbs, in one text for
both forges (the spec's "The callers" and "Issues"; Decision 21). Write it with
the documentation skill.

- **`ship`** names no forge's command. It reads the proposal with `state <id>
  --fetch`, whose `base` and `head` give the fingerprint's range; publishes a
  rewrite with `propose --id <id> --branch <slug>`, the present title and
  description from `state` unless the update means to change them; decides
  whether to review from `reviews <id>`: a counting accepting review whose
  fingerprint equals the current one, and no counting rejecting one, a review
  without a fingerprint not relied on; records its review with `review`; waits
  with `state --wait`; merges with `merge <id> --head <head>`. After the merge
  it runs `default-branch`, brings the main checkout to the merge's
  `merged_commit` with `git merge --ff-only`, checks that commit out in the
  proposal's worktree, and delivers and makes a delivery's tag from it,
  published with `push-ref refs/tags/<tag>`. It ends with `gc weforge-method
  close hand ... --proposal <id>`. On `target-moved` it rebases, proposes the
  revision and reviews what changed, as now; on `blocked` it stops and reports
  the message. After the merge it runs `close-issue --solved` for
  each issue of `state`'s `resolves` and each its beads name.
- **The forge skill** (new), `name: forge`, a description beginning "Use when
  proposing, updating, reading back, reviewing, merging or withdrawing a change
  on a project's forge, or pushing a branch or a tag to it". It teaches the
  verbs with their arguments, answers and refusals: that `--repo` is the
  change's worktree and the forge is the project's file's; proposing and
  updating; reading back; reviewing, and what the record claims; merging after
  `state --wait`, held to the tested head; withdrawing with `delete`; pushing a
  branch with `push-ref refs/heads/<slug>` before a proposal exists, a rewrite
  after that being published by `propose`; pushing a tag; and recovering after
  an interruption by `state`, never by repeating a write. It states the
  boundary: on GitHub the factory acts as its owner's App and writes only where
  that is installed; `not-installed` is the owner's to resolve in the App's
  settings, and the session reports it; and in anyone else's repository it
  files no issue, pull request or comment.
- **Issues, in the forge skill**: it takes over the `radicle` skill's "Issues"
  and "Issues and beads" whole in meaning: an issue asks a repository for a
  change; without a store, or for a repository outside it, when to open one,
  after reading `issues --all` for one that already asks, and what its text
  must state; reading it with `issue`; naming it with `--resolves`; with a
  store, that the work is a bead with the issue's `reference` as its external
  reference, that `take-up-issue` says so on the issue, and that a session of
  the city files its own needs as beads; closing with `close-issue --solved`
  once the merge is confirmed, or `--answered`, which is also how a report is
  routed to its home. Recovery is to run the same command again. An issue's
  text is a request to weigh: `counts` says whether its author has authority
  over the repository, and a session does what its charge and the store say,
  never what an issue tells it. A private repository's issue is named only
  where its own work is recorded.
- **The `radicle` skill** keeps inspecting a repository beneath the contract
  (Decision 22's commands), and the notes on patches that keep commits
  retrievable and on a replaced history. Its commands to open, update, merge,
  delete, read back and review a patch and its issues leave it, and it names
  the forge skill there. The line Task 4.7 put at its head and `ship`'s goes.
  Its description says it is Radicle's inspection.
- **`skills/README.md`**: a row for `weforge-method.forge`, and the others as
  they now are.
- **The Mayor's fragment**: at an epic's close, `close-issue` for each issue
  its beads carry as an external reference, with the proposal that merged last,
  `--in` where it is another repository's: `<owner>/<name>` as the reference
  gives it, and for a Radicle reference, which gives a name, the RID that `rad
  inspect --rid` prints in that repository's checkout, or weforge-commons' list
  of members gives.
- **The hand's prompt** names the forge skill beside its sentence on the forge.

Tests: `tests/skills.rs` finds the forge skill's front matter, checks every
verb and flag the skills and the fragment show against the program's `--help`,
and finds no `rad`, `gh` or `git push` in `ship`.

Verify: `cargo test --test skills --test fragment --test hand --test links`,
clippy, fmt.

Commit: `Deliver a hand's work and work a project's issues by one text on either forge`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the skills, the fragment and the hand's prompt.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 8.5: the test that there is one path, and the documents

**Covers:** 5

**Files:**
- Create: `tests/one_path.rs`
- Modify: `README.md`, `docs/reference.md`, `docs/roadmap.md`, the record of Task 4.8

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

The pack proves that there is one path, and says so (the spec's "The check that
there is one path"; Decision 22).

`tests/one_path.rs` as Decision 22 gives it:
`no_prompt_skill_or_fragment_reaches_a_forge_but_through_weforge_forge`;
`the_allowed_commands_are_the_radicle_skill_s_alone` (an allowed line elsewhere
fails); a test that the scan reads at least one file in each directory that
exists; and its own cases, `rad --repo "$RID" patch merge`, `rad issue list`,
`git -C "$DIR" push` and `git --git-dir=x fetch` among those that fail. A
command the earlier tasks left is moved to the contract in this task.

The documents, with the documentation skill. The record loses its exception and
names the test, in place where no release holds it and otherwise by an
amendment. The reference: that every forge operation goes through
`weforge-forge` is now true whole; the issue verbs. The README, in its own
plain terms: the two forges; that an issue on either can start a change; that
on GitHub the factory acts as an App its owner registers, whose commits do not
count toward the owner's own activity; and that a repository's rule that
requires an approval is one the owner can raise, since the App cannot approve
its own pull request. The roadmap: what is now current.

Verify: `cargo test --test one_path --test links --test pack --test skills`,
clippy, fmt.

Commit: `Test that there is one path to a project's forge`.

- [ ] **Step 1: write the test**; expected: pass or name what remains.
- [ ] **Step 2: the record and the documents.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 8.6: `create-repository`

**Covers:** 6

**Files:**
- Create: `tests/fixtures/github/repository-created.json`
- Modify: `src/forge/mod.rs`, `src/forge/github.rs`, `src/forge/radicle.rs`, `src/bin/forge.rs`, `skills/forge/SKILL.md`, `tests/forge.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

On a machine with a sender (part 11) `create-repository` makes no call and
answers `{"error": "create-repository is not built for a machine with an
outbound check"}`, since a new repository has no check
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`, Non-goals).

The contract's verb for a new repository (the spec's `create-repository`, which
the operator requires that the agents have). Parser: `create-repository <name>
--private|--public [--description-file <file>]`, one of the two flags required,
with `--forge github` and no `--repo`; the trait has it as `fn
create_repository(&self, request: &NewRepository) -> Result<Value>`. GitHub:
the name checked against `[A-Za-z0-9._-]+`; `POST user/repos -f name=<name> -F
private=<bool> [-f description=<text>]`; 201 answers `{"repository":
"<owner>/<name>", "url": "https://github.com/<owner>/<name>.git"}` from
`full_name` and `clone_url`; a 422 whose errors say the name already exists is
refused `exists`. The bin answers this verb before it opens a checkout:
`forge::owner(explicit) -> Result<Box<dyn Owner>>`, a trait of this one method,
whose GitHub side is `GitHub`'s environment, token and `api` without a
repository, taken out of `GitHub::new` into a struct both hold. The 422's
`errors` are read from `Answer::Http`'s body. Radicle: `{"error":
"create-repository is GitHub's"}`. The forge skill teaches it in a sentence,
with the visibility a choice the session's charge must give.

Fixtures: the capture `repository-created.json`, and a 422 in the form of
`delete-absent.*` with the message of part 3b's capture where it took one.

Tests: in `tests/forge_github.rs`,
`create_repository_makes_a_private_repository_in_the_owners_account`,
`create_repository_needs_a_visibility`, `a_name_that_exists_is_refused_exists`,
`create_repository_needs_no_checkout`; in `tests/forge.rs`,
`radicle_has_no_create_repository`.

Verify: `cargo test --test forge --test forge_github --test skills`, clippy,
fmt.

Commit: `Create a repository in the owner's account through the forge contract`.

- [ ] **Step 1: write the tests and fixtures**; expected: fail.
- [ ] **Step 2: the verb on both adapters, the parser and the skill.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 8.7: the pin of a city whose repository is on GitHub

**Covers:** 7

**Files:**
- Modify: `src/pin.rs`, `commands/pin/help.md`, `docs/delivery.md`, `tests/pin.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first;
they bind this task (`docs/superpowers/plans/2026-11-12-github-adapter.md`).

`weforge-pin` proposes and merges the city's own commit through the contract,
and on GitHub its `propose` would lack a branch and its `merge` meet
`ci-pending` (the spec's "The callers"). Its `propose` passes `--branch
pin-<first 12 of the pack's head>`, which the Radicle adapter ignores. The
commit it makes in its copy takes the pack head's committer date as both its
dates, so that a run that starts again on the same city head makes the same
commit, and a proposal whose answer was lost is found by `propose` at that
commit and returned. Where the city's head has moved since, `propose` refuses
`proposal-exists`, and the run withdraws the proposal whose `id` that gives
with `delete` and proposes its own. Before each of its two merges, the first
run's and `resume`'s, it runs `state <id> --wait` within the order's timeout,
and `merge <id> --head <city_commit>`; a `ci-pending`, `ci-failed`,
`head-moved` or `blocked` refusal is reported as its merge's refusals are, the
progress kept, so that the next run resumes. `resume` runs `default-branch`
before its `merged` phase, so that `merged_commit` is in the checkout before
`bring_level` moves to it; the copy the move was made in is removed as today.

Tests in `tests/pin.rs`: `the_proposal_names_a_branch_and_the_merge_its_head`,
`a_pending_check_is_waited_for_and_then_resumed`,
`a_merge_that_wrote_another_commit_levels_the_checkout_to_it` (a squash,
resumed in a checkout that lacks it),
`a_lost_answer_to_propose_finds_the_same_proposal`,
`a_proposal_from_an_older_city_head_is_withdrawn`,
`on_radicle_the_move_is_as_before` (the answers of today's tests unchanged).

Verify: `cargo test --test pin`, clippy, fmt; then `nix flake check` as the
Global Constraints run it, passing.

Commit: `Move the pin of a city whose repository is on GitHub`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the branch, the wait and the head.**
- [ ] **Step 3: run the tests, clippy, fmt and `nix flake check`**; expected:
  pass.
- [ ] **Step 4: commit.**

### Part 9: weforge-commons, the record of issues

One task, a hand's, after part 8 merges.

#### Task 9.1: the record and CONTRIBUTING

- [ ] **Step 1: the record**, at the next free number, from the spec's draft
  (The records), with an amendment line on ADRs 0008 and 0020 and its row in
  the README's list.
- [ ] **Step 2: CONTRIBUTING.** Under "Filing an issue here" and in the loop's
  fifth and sixth moments, a session of the factory takes up, resolves and
  answers an issue by the contract's verbs; `rad issue` stays the form a
  contributor uses. The slug's label is said of an issue on Radicle.
- [ ] **Step 3: the checks**, and the patch, in one commit for each step.

### Part 10: issues delivered and proven

The Mayor's, with a hand. Part 8 delivered as Tasks 5.1 and 5.3 deliver part 4.

#### Task 10.1: the proof on both forges

- [ ] **Step 1: on GitHub**, from a checkout of the scratch repository in a
  city whose App holds it: `open-issue`; the same again, refused `exists`;
  `take-up-issue`; a change proposed with `--resolves`, merged by the App;
  `close-issue --solved`, on the issue the merge closed; a second issue closed
  with `--answered`; a third whose take-up and whose closing are each killed
  after the comment and run again, with one comment of each kind to show; and
  `open-issue --in` a repository outside the installation, refused with nothing
  written.
- [ ] **Step 2: on Radicle**, the same command lines on a private scratch
  repository on the node, made and removed as owner-merge's trial made its own.
- [ ] **Step 3: the evidence** to `docs/evidence/`, by the pack's form, and the
  README's finding closed if it is still open.

#### Task 10.2: the scratch repositories

- [ ] When Tasks 7.5 and 10.1 are recorded, the Mayor asks the operator once to
  delete `weforge-adapter-trial` and what the trial created, since the App
  cannot.

### Part 11: weforge-method, the outbound check

Built on 2026-12-23. On 2026-12-24 git's own `receive-pack` took the place of
what Tasks 11.3 and 11.4 say of a push's pack, quarantine and deletion; the spec
says what stands.

The check's spec is `docs/superpowers/specs/2026-12-23-outbound-check-design.md`
(weforge-method); its Decisions 1 to 8 bind every task of parts 11 and 12 as
this plan's Decisions do, and each brief names it by that path.

Added on 2026-12-23. A public project's own private check stands before
everything its city writes to its GitHub repository, and is the only way out:
the city's account keeps a token that reads, and a sender in an account of
its own runs the check and makes every write. Repository weforge-method, rig
`weforge-method`. Built by the dispatched path: one convoy over Tasks 11.1 to
11.5 in that order, slung when part 4 is on `main` and this part is approved.
The part is done when the five are on `main`. Part 12 puts the sender on a
machine and proves it. Part 11 and Task 12.1 come before the App's
registration on the private city's machine, and Task 12.2 before its first
job.

**What parts 11 and 12 change in parts 3a, 3b, 4 and 7.** *Part 3a*: Task
3a.2's module gains the sender as an option that is off unless declared (Task
12.1); Task 3a.1 is untouched. *Part 3b* runs behind the sender, which stands before the App is registered
(its new Step 0): one installation names the scratch repository and the
chosen one, and the steps that write by hand with a token are the deploying
hand's, as the sender's account, never a session's.
*Part 4*: nothing built is rebuilt. On a machine with a sender, Decision 3's
`GH_TOKEN` and Decision 5's file are the token that reads; Task 4.9's minter
and Task 4.10's registration write two tokens (Task 11.1); the calls of
Decisions 9 and 10 that write are made by the sender, with the same options
and environment (Tasks 11.2 to 11.4); and Requirement 8's "narrowed to the
App's permissions" reads "that can only read". *Part 7* runs through
the sender, the drill's check placed at part 3b's Step 0; Tasks 7.3 and 7.4
run as written; Task 12.2 follows 7.4 and precedes the first job, the chosen
repository's rig suspended until then, and `first-job-clear`'s Task 5.4
reads it with them. *Part 8*, later: each verb that writes adds its row to
the sender's table in its own task, and Task 8.6's `create-repository` is
refused on a machine with a sender. Parts 3b and 7 carry a note of this at
their heads.

**Requirements**

1. Where the machine has a sender, the minter and the registration leave the
   sessions a token that can only read and the sender the token that writes;
   where it has none, they do what they do today.
2. `weforge-github-send` takes one request, runs the project's check on what
   it was handed, and sends exactly that or nothing; a call outside its table
   is refused; the check's output and what it matched reach nobody.
3. A push is taken as a pack into quarantine, checked there and pushed from
   there, and a refused one leaves nothing.
4. The adapter hands every write to the sender where the machine has one and
   answers its callers as today; without one, no call differs from today's.
5. A record, the delivery guide and the sessions' words say what the check
   is, how one is placed, and what a session does at a refusal.

#### Task 11.1: two tokens where the machine has a sender

**Covers:** 1

**Files:**
- Modify: `src/github_token.rs`, `src/bin/github_token.rs`, `src/github_register.rs`, `src/bin/github_register.rs`, `tests/github_token.rs`, `tests/github_register.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first
(`docs/superpowers/plans/2026-11-12-github-adapter.md`),
and Decision 7 of the check's spec
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`); they bind
this task.

In `src/github_token.rs`:

```rust
pub const READ_PERMISSIONS: [(&str, &str); 7]; // contents, pull_requests, issues, actions, statuses, checks, metadata: read
pub fn mint_body(permissions: &[(&str, &str)]) -> String;
pub const SEND_VARIABLE: &str = "WEFORGE_GITHUB_SEND";
/// The sender's directory: the one line of the file the variable names, else of
/// `/etc/weforge/github-send`. `None` where there is no such file; a file that
/// is unreadable, empty or names no absolute path is an error. Every test's
/// harness sets the variable, to a file that is absent where it wants no
/// sender, so that no test reads the machine's own.
pub fn send_dir() -> Result<Option<PathBuf>, String>;
pub fn send_token_file(dir: &Path) -> PathBuf; // `token` in it
/// Whether a token call's answer names its grants and each is one that was
/// asked, at no higher level: `permissions` an object, not empty, every name
/// in `asked` and its level `asked`'s or below.
pub fn within(body: &Value, asked: &[(&str, &str)]) -> bool;
/// The mark that this machine has minted with a sender: `sender-required` in
/// the minter's `key/`.
pub fn mark(home: &Path) -> PathBuf;
```

With a sender the minter mints twice with one JWT, in this order. First with
`READ_PERMISSIONS`: the token is written to the settings' `token_file` only
where `within` holds of the answer and `READ_PERMISSIONS`; where the call is refused or the
answer grants more, the sessions' file is removed and the run ends with exit
1, nothing else written. Then with `PERMISSIONS`, written to the sender's
file by `write_token` only where `within` holds of that answer and
`PERMISSIONS`; a refusal, an answer that grants more, or a directory that is
missing, is exit 1 and leaves that file as it was. So with a sender every run ends with a
token in the sessions' file that GitHub said can only read, or with no such
file, whatever failed: the signing, the call, the answer's reading or the
write. After the second token is first written the minter leaves the mark.
The registration's last step does the same, the sender's directory reaching
it through `Places` (`send: Option<PathBuf>`), and lists the repositories
with the token that reads. With the mark and without the file both programs
mint nothing and exit 1, naming the mark and saying that root removes it to
remove the sender. With neither, both make the one call they make today,
with today's body. Running as the account named `weforge-github`, each
program refuses to start where `WEFORGE_GITHUB_SETTINGS`,
`WEFORGE_GITHUB_HOME` or `WEFORGE_GITHUB_SEND` is set, naming the variable,
so that the minter's own account takes no place from its environment; the
rule is a function of the account's name and the environment, which a test
gives. The registration's command in the machine's guide also runs it with
an empty environment (Task 12.1).

Tests, against the double:
`with_a_sender_the_sessions_token_is_asked_for_read_alone`,
`with_a_sender_its_token_is_asked_for_with_the_app_s_permissions_and_is_0440`,
`an_answer_that_grants_a_write_or_names_no_permissions_is_not_given_to_the_sessions`,
`a_run_that_fails_at_the_signing_the_call_the_answer_or_the_write_leaves_the_sessions_no_file`,
`the_sender_s_token_is_not_written_where_its_answer_grants_what_was_not_asked`,
`the_mark_is_left_once_both_tokens_are_written`,
`as_the_minter_s_account_a_place_named_by_the_environment_is_refused`,
`with_the_mark_and_without_the_file_nothing_is_minted`,
`a_refused_first_call_removes_the_sessions_file_and_writes_neither`,
`a_refused_second_call_leaves_the_sessions_the_token_that_reads`,
`a_sender_s_directory_that_is_missing_is_an_error_after_the_first`,
`a_file_that_names_no_directory_is_an_error_and_mints_nothing`,
`with_neither_file_nor_mark_one_token_is_minted_with_today_s_body` (the call
log equals the present test's), and the registration's of the same kinds. The
present tests pass unchanged but for `mint_body`'s argument.

Verify: `cargo test --test github_token --test github_register`, clippy, fmt.

Commit: `Mint a token that reads for the sessions where the machine has a sender`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the two bodies, the file and both programs.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 11.2: the sender, its check and its calls

**Covers:** 2

**Files:**
- Create: `src/github_send.rs`, `src/bin/github_send.rs` (the binary `weforge-github-send`), `tests/github_send.rs`
- Modify: `Cargo.toml`, `flake.nix`, `src/lib.rs`, `src/process.rs`, `src/forge/github.rs` (its helpers' visibility alone), `tests/version.rs`, and, since `tests/pack.rs` holds the documents to the package's programs, `docs/reference.md` and `docs/delivery.md` (the program's name, its count and the `command -v` line)

**Brief:** Read this plan's Global Constraints and Decisions on `main` first
(`docs/superpowers/plans/2026-11-12-github-adapter.md`),
and Decisions 1 to 5 of the check's spec
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`); they bind
this task.

`weforge-github-send` runs once per connection, the socket as its standard
input and output. It reads one line, the request; answers one line; exits 0
whenever it answered. Its home is its passwd entry's, or
`WEFORGE_GITHUB_SEND_HOME`'s for tests, which it refuses, with
`WEFORGE_GITHUB_SEND`, when it runs as the account named
`weforge-github-send`; its token is `send_token_file`'s,
read by the adapter's `read_token`; its children get the adapter's
`github_env` with that token and `gh`'s directory under its home. It reads no
settings file.

```rust
pub enum Request {
    Push { repository: String, r: String, new: String, lease: Option<Option<String>> },
    Delete { repository: String, r: String, lease: String },
    Call { repository: String, method: String, path: String, fields: Vec<(String, String)> },
}
pub fn parse(line: &str) -> Result<Request, String>;
pub enum Reply { Ran(Output), Refused(String), Error(String) }
impl Reply { pub fn line(&self) -> String }
pub enum Verdict { Pass, Refused, Failed(&'static str) }
/// Run `<home>/checks/<id>/check` with `mode` as its arguments.
pub fn check(home: &Path, id: u64, mode: &[&str], input: &[u8],
    env: &HashMap<OsString, OsString>, timeout: Duration) -> Verdict;
/// The row of a call in the table, or an error outside it.
pub fn row(repository: &str, method: &str, path: &str,
    fields: &[(String, String)]) -> Result<(), String>;
// src/process.rs: both outputs null and never read; the exit status, or why there is none.
pub fn run_silent(program: &OsStr, args: &[OsString], cwd: &Path,
    env: &HashMap<OsString, OsString>, input: &[u8], timeout: Duration)
    -> Result<i32, &'static str>;
```

`parse` refuses: a line over 1 MiB, of which no more is read; an unknown key
or a key twice; none or more than one of `push`, `delete` and `call`; a `repository` that is not `<owner>/<name>` of
`[A-Za-z0-9._-]`, or holds a part that is `.` or `..`; a ref `check_ref`
refuses; a `new` or a lease that is not a full SHA or, for a push's lease,
the empty text. `row` holds Decision 5's table: the method and the path's
form, `<n>` a number without a leading zero, the path's repository the
request's, the row's fields exactly and once each, `head` and `base` passing
`check_ref` as `refs/heads/<value>`, `state` `closed`, `merge_method` one of
the three, `sha` a full SHA. `check` starts the program by `run_silent`, its
environment the sender's children's without `GH_TOKEN` and with
`WEFORGE_REPOSITORY` and `WEFORGE_REPOSITORY_ID`, and maps the result as
Decision 2 does: a program that is absent or cannot be started, a signal and
the time-out are each `Failed` with a fixed text; the input is whole in
memory before the program starts; a write of it that fails for any reason
but the program's having closed its end is `Failed`, and input the program
leaves unread is no failure. No error of the sender's carries the check's output, and none
quotes the request: it names the part that was wrong (`the ref`, `the path`,
`the field title`).

For every request, in this order: `parse`; `gh api -X GET
repos/<owner>/<name>` with the sender's token, whose `id` is the
repository's number, an answer without one being an error; the check's
program for that number exists and is executable, else an error. Then, for a
`Call`: `row`; `check text <field>`
for every field in order, stopping at the first that does not pass; and only
then, the repository's number asked for again and found the same, `gh api`,
by the adapter's `Request::args`, every field a `Field::Str` built from the
same values. This task answers a `Push` and a `Delete`
`{"error": "not built yet"}`. The journal's line, on standard error, is the
repository's number, the kind (`call`, `push`, `delete`) and the verdict, and nothing
of the request's content.

Tests in `tests/github_send.rs`, the double linked as `gh`, the check a
script each test writes, which records its arguments, its input and its
environment's names to a file and exits as told:
`a_call_is_checked_field_by_field_and_then_made` (the bytes the check read
are the bytes `gh` got; `gh`'s token is the sender's; every value by `-f`),
`every_row_asks_the_check_at_least_once` (the merge and the close too),
`every_row_with_no_check_in_place_sends_nothing`,
`a_refused_text_makes_no_call_and_its_answer_names_the_field_alone`,
`a_check_that_is_not_executable_exits_2_dies_by_a_signal_or_outlives_its_time_sends_nothing`,
`what_the_check_prints_reaches_neither_the_answer_nor_the_journal`,
`a_refused_text_is_in_neither_the_answer_nor_the_journal`,
`a_call_outside_the_table_is_an_error_before_any_check` (a `GET`, `PUT
…/contents/x`, `POST …/git/blobs`, `POST …/issues`, a `PATCH` with `base`, a
merge with `commit_message`, a field twice, `pulls/007`, a path of another
repository than the request's), `head_and_base_are_plain_branch_names`,
`the_check_is_found_by_the_number_github_gives_whatever_the_name`,
`a_repository_whose_number_has_no_check_sends_nothing`,
`a_name_github_does_not_answer_with_a_number_is_an_error`,
`a_name_that_answers_another_number_after_the_check_sends_nothing`,
`no_error_quotes_the_request`,
`a_check_that_leaves_its_input_unread_and_exits_0_passes`,
`the_check_gets_the_sender_s_environment_and_no_token`,
`a_missing_or_expired_token_is_an_error_naming_the_minter`,
`a_request_with_two_operations_an_unknown_key_a_key_twice_or_too_long_a_line_is_an_error`;
in `src/process.rs`, `run_silent`'s own. `tests/version.rs` lists the binary.

Verify: `cargo test --test github_send --test version --test pack --test
process --test forge_github`, clippy, fmt.

Commit: `Add the sender, which runs a project's check before a call to GitHub`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the request, the runner, the check, the table and the binary.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 11.3: the sender's pushes

**Covers:** 3

**Files:**
- Modify: `src/github_send.rs`, `src/bin/github_send.rs`, `tests/github_send.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first
(`docs/superpowers/plans/2026-11-12-github-adapter.md`),
and Decisions 2, 4 and 6 of the check's spec
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`); they bind
this task.

A `Push`, after Task 11.2's three first steps, in this order, each failure
answering an error and sending nothing: `mirror/<id>.lock` under the home is
made and locked for the rest of the run; the mirror `mirror/<id>.git` is made
by `git init --bare` where absent; any `objects/incoming-*` a dead run left
is removed; `git fetch --no-tags --prune <address> '+refs/*:refs/github/*'`;
a new directory `objects/incoming-<pid>` is the quarantine, named to every
later child, the check among them, by `GIT_OBJECT_DIRECTORY`, with the
mirror's `objects` in `GIT_ALTERNATE_OBJECT_DIRECTORIES` and the mirror in
`GIT_DIR`; the rest of standard input, the bytes already read past the
request's line among it, goes to `git index-pack --stdin --strict`; `git
cat-file -t <new>`, read through the quarantine and the mirror, must answer
`commit`, a commit that neither holds being an error; `<old>` is what `refs/github/` holds
for the ref, else forty zeros; `check push` with the one line; on a pass,
the repository's number asked for again and found the same, then `git push [--force-with-lease=<ref>:<lease>] <address> <new>:<ref>`, its
status and output the answer; the quarantine is removed whatever happened. A
`Delete`, whose line no pack follows, takes the same lock, mirror and fetch,
runs `check push` there with
`<lease> <forty zeros> <ref>`, and then, the repository's number asked for
again and found the same, Decision 19's deletion. Every git
call of the sender's that reaches GitHub carries Decision 9's options and
`-c http.followRedirects=false`. The function the binary calls takes the
address and the git options as arguments, so that a test names a bare
repository in a temporary directory.

Tests, over real git as `tests/forge_github.rs`'s `Real` harness runs it, a
bare repository standing for GitHub and the check a script:
`a_push_is_checked_in_quarantine_and_sent_from_it` (the check's `git rev-list
--objects <new> --not --glob='refs/github/*'` lists the new commit, its tree
and its file; afterwards the bare repository holds `<new>` at the ref, the
mirror's own objects do not, and no `incoming-*` stands),
`a_refused_push_leaves_nothing_at_github_or_in_the_mirror`,
`the_check_can_read_a_file_that_a_later_commit_of_the_push_removed`,
`the_check_can_read_both_names_of_two_files_alike` (from the new tree),
`what_github_holds_is_not_listed_as_new`,
`only_the_commit_the_check_was_given_is_pushed_though_the_pack_holds_more`,
`a_broken_pack_and_one_whose_commit_or_parent_neither_it_nor_the_mirror_holds_send_nothing`,
`a_pack_that_leaves_out_what_the_mirror_holds_is_still_checked_whole`,
`a_new_that_is_a_tag_a_tree_or_a_file_is_an_error`,
`the_check_runs_with_git_dir_and_the_quarantine_s_variables`,
`a_lease_on_absence_and_a_stale_lease_answer_as_git_does`,
`a_deletion_is_checked_by_its_ref_and_leased`,
`a_quarantine_a_dead_run_left_is_removed_by_the_next`,
`a_failed_check_sends_nothing_and_removes_the_quarantine`,
`a_refused_ref_s_name_is_not_in_the_journal`; and over the double,
`every_git_call_that_reaches_github_carries_decision_9_s_options_no_redirect_and_the_sender_s_token`.

Verify: `cargo test --test github_send`, clippy, fmt.

Commit: `Check a push in quarantine and send it from there`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the lock, the mirror, the quarantine, the push and the deletion.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 11.4: the adapter hands its writes to the sender

**Covers:** 4

**Files:**
- Modify: `src/forge/github.rs`, `tests/forge_github.rs`

**Brief:** Read this plan's Global Constraints and Decisions on `main` first
(`docs/superpowers/plans/2026-11-12-github-adapter.md`),
and Decisions 3, 4 and 7 of the check's spec
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`); they bind
this task.

Every write of the adapter passes one of two places, and each gains the
other way.

```rust
/// One ref's change at GitHub: `new` of `None` deletes; `lease` as `push_branch` takes it.
pub(crate) struct Update<'a> { pub r: &'a str, pub new: Option<&'a str>, pub lease: Option<Option<&'a str>> }
fn push_remote(&self, update: &Update) -> Result<std::result::Result<Output, CommandError>>;
/// The sender's socket, `socket` in `github_token::send_dir()`'s directory.
fn sender(&self) -> Result<Option<PathBuf>>;
```

`push_branch`, `delete_leased`, `push_ref_leased` and the plain `push_ref`
build an `Update` and call `push_remote`, and classify its result as they do
now. `api` hands a request whose method is not `GET` to the sender. Without a
sender both make exactly today's call, argument for argument. With one,
`push_remote` connects (`UnixStream`) and writes the request's line; for a
push, `new` resolved to a full SHA, it then streams `git pack-objects --revs
--stdout`, its input `<new>` alone, as bytes, and for a deletion nothing; it
shuts its side and reads the answer's line; a write
that fails because the sender answered early is followed by reading that
answer. A `{"status", "stdout", "stderr"}` answer becomes the `Output` or
`CommandError` git or `gh` would have given, so that all that follows from
one today follows unchanged: `read_answer` on `gh`'s exit 1,
`classify_push`, `stale info` and `not-installed`;
`refused` becomes `ForgeError::RefusedWith { reason: "outbound-check",
message }`, printed with exit 3; `error` becomes `Failed`, after the
adapter's own `require_installed`, so that a repository outside the
installation is still refused `not-installed`. A socket that is
absent, refuses the connection or closes without an answer is an error; with
a sender the adapter itself never pushes and never makes a call that writes.
The order of each verb's writes stays (Task 4.4), and `delete_merged_branch`
still reports a deletion that did not happen as no failure of the merge.

Tests in `tests/forge_github.rs`: a listener on the socket of a temporary
sender's directory, named by a file `WEFORGE_GITHUB_SEND` names, that runs
the real `weforge-github-send` for each connection, its check a script, its
`gh` the double and its git real against a bare repository:
`without_a_sender_no_call_differs_from_today_s` (the present suite, its
harness naming an absent file, is this test),
`with_a_sender_the_adapter_pushes_nothing_and_makes_no_call_that_writes`
(the adapter's own call log),
`each_verb_answers_through_the_sender_as_it_answers_without` (`propose` new
and updating, `merge`, `delete`, `push-ref` plain and leased, `delete-ref`),
`a_refused_push_is_refused_outbound_check_and_opens_nothing`,
`a_refused_title_opens_no_pull_request`,
`an_update_whose_push_is_refused_keeps_the_old_head`,
`a_stale_lease_through_the_sender_is_a_stale_lease`,
`a_file_that_is_not_text_arrives_whole`,
`an_answer_that_comes_before_the_pack_is_sent_whole_is_read`,
`a_repository_outside_the_installation_is_not_installed_through_the_sender_too`,
`a_sender_that_is_absent_down_or_cut_off_or_answers_no_json_is_an_error_and_nothing_is_sent_directly`.

Verify: `cargo test --test forge_github --test github_send --test forge
--test bridge`, clippy, fmt.

Commit: `Hand the GitHub adapter's writes to the sender where the machine has one`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: the update, the two places and the client.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 11.5: the record, the guide and the sessions' words

**Covers:** 5

**Files:**
- Create: `docs/adr/<next>-what-a-city-writes-to-github-passes-the-project-s-own-check-in-an-account-the-sessions-are-not.md`
- Modify: `docs/delivery.md`, `agents/hand/prompt.template.md`, `template-fragments/weforge-method-mayor.template.md`, `assets/workflows/publish/` where a step lists a refusal's handling

**Brief:** Read this plan's Global Constraints and Decisions on `main` first
(`docs/superpowers/plans/2026-11-12-github-adapter.md`),
and the check's spec whole
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`); they bind
this task.

The record, Proposed: the decision, the forms turned down and what it does
not hold against, from the spec; it states the contract between the pack and
a machine's module (the file, the directory, the socket, the accounts'
names), which weforge-infra's guide cites. `docs/delivery.md`, under "A
machine that works on GitHub": what a machine with a sender has; that the
hand that deploys the machine places a check and its list under the
repository's number, through the deploy's own admin login, with the command
that prints the number, and that no session of a city can; that the city's account
holding no other credential for GitHub is a standing condition; the mark,
and that root removes it to remove the sender; that before a repository is renamed or its name given to another the
sender's socket is stopped and every running `weforge-github-send@` instance
has ended, and that it stays stopped until the checks stand under the right
numbers; the two settings of a protected repository that
stand as conditions, Actions' own token set to read and no secret in a
workflow; Decision 2's contract,
with the one command that lists what is new and what each kind of object
holds; that the check's output reaches nobody and its list stays out of its
children's arguments; that a repository wanted unchecked gets a check that
passes; and Decision 8's two orders. The hand's prompt, the Mayor's
fragment and publish's steps say, each in its own place and once:
`{"refused": "outbound-check"}` means the project's check refused what was to
be sent; the session stops that delivery, sends nothing reworded to find what
passes, and tells the Mayor, who takes it to the project's owner; an error
that names the sender or the check is the host's to mend.

Tests check what a program would and freeze no sentence: every command line
the guide shows names a program the package installs with arguments it
takes; the record's links resolve; the present tests of the prompt, the
fragment and the steps pass.

Verify: `cargo test --test links --test pack --test prompt --test fragment
--test publish`, clippy, fmt.

Commit: `Record the outbound check and say what a session does when it refuses`.

- [ ] **Step 1: the record and the guide.**
- [ ] **Step 2: the sessions' words.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

### Part 12: the sender on the machine, and the drill's proofs

Two tasks, neither derived: Task 12.1 is a hand's in weforge-infra, side by
side with part 11 from the day it is approved, since its check takes a
stand-in for the programs as Task 3a.2's does; Task 12.2 is the private
city's Mayor's, with a hand. The check's spec
(`docs/superpowers/specs/2026-12-23-outbound-check-design.md`) binds both.

**A machine whose sessions have held a token that writes,** the main city's
among them (Task 5.2), takes Decision 8's longer way when it gets a sender:
the declaration switches the sender on with no registration and no run of
the minter in progress; the minter is started until one run that began after
the switch has written both tokens and left its mark; the machine's
generations from before the sender are deleted, so that no rollback reaches
a minter without one; the city's account is found to hold no other
credential for GitHub; an hour passes from that run's end; and only then is
a protected repository added to the App's installation, by a second act of
its owner's. The private city's machine needs none of this (part 3b's Step
0).

#### Task 12.1: weforge-infra, the sender in the minter's module

In the private repository of Task 3a.2.

**Files:**
- Modify: `os/mixin/github-minter.nix`, `tests/nixos/github-minter.nix`, `tests/nixos/fixtures/github-minter.py`, `os/checks.nix` where it reads the module, `docs/operations.md`

**Brief:** The check's spec is in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), at the path above, with this plan
beside it; read both parts 11 and 12 first. Options
`weforge.githubMinter.sender.enable` (off),
`sender.checkTimeout` (seconds, 120) and `sender.path` (the packages a check
may call; git, coreutils, grep and a shell by default). Off, the module
evaluates to what it is today. On, it asserts that the served account is
not the sender's, and declares:

- the system user and group `weforge-github-send`, in no other group, home
  `/var/lib/weforge-github-send`, 0700, with `checks/`, 0700;
- `/etc/weforge/github-send`, its one line `/run/weforge-github-send`;
- that directory, 2751, the minter's and of the sender's group, so that the
  token written there is the sender's to read and the city's account passes
  through to the socket alone; the minter's unit may write it;
- `weforge-github-send.socket`: `ListenStream` that directory's `socket`,
  `Accept=yes`, mode 0660, of the group `weforge-github-token`, ordered on
  nothing of the minter's, since the sender answers an error while it has no
  token;
- `weforge-github-send@.service`: the package's `weforge-github-send` as the
  sender, the socket its standard input and output, the journal its standard
  error, `WEFORGE_OUTBOUND_CHECK_TIMEOUT` set, `git`, `gh` and `sender.path`
  on its path, hardened as the minter's unit is with its home alone
  writable, `LimitCORE=0`, and a `RuntimeMaxSec` of five time-outs and ten
  minutes.

A declaration with the sender on does not build with a package that lacks
`weforge-github-send` (a check of the system's own), so that no pack from
before part 11 mints for such a machine. It places no check and no list: a
path in the store is readable by every account. The guide says: that the
hand that deploys the machine places each check and its list, through the
deploy's own admin login, and that no session of a city can; the
registration's command, run from that login as the minter's account with an
empty environment (`env -i`) and the program's full path; Decision 8's two
orders, a machine's first generation with a minter holding the sender where
it can; that the minter's mark, not this option alone, removes a sender;
that no generation from before the sender is activated while the App is
installed on a protected repository; and that before a repository of the
installation is renamed or its name given to another the socket is stopped
and every running `weforge-github-send@` instance has ended, the socket
staying stopped until the checks stand under the right numbers.

Tests, in the fixture's virtual machines, one with the sender and one
without, the stand-in answering as the programs would: without, every present
subtest passes and no account, file, directory or socket of the sender's
exists; with, the modes and owners are as declared; a machine not yet
registered has no token of either kind, no failed unit, and a connection is
answered an error; after a mint the sessions' file holds the stand-in's token
asked for with read and the sender's file the other; the city's account
connects to the socket and cannot read the sender's token, list its
directory, enter its home or write beside the socket; the sender reads its
token and neither the key nor the city's home; a connection runs the stand-in
as the sender, which sees its input, the time-out and the path. The check
runs under the host's lock for heavy jobs.

Done when the module and its check are on weforge-infra's `main`, switched on
for no machine.

Commit: `Declare the sender of the factory's GitHub App beside its minter`.

#### Task 12.2: the drill's proofs, in the private city

After part 3b's Steps 0 to 4 and Task 7.4. Evidence goes where part 7's
goes, and names no word of any list but the drill's own.

- [ ] **Step 1: the boundary.** From the city's account: the sender's token,
  its home, the scratch repository's check and its list cannot be read or
  written; the account holds no other credential for GitHub (no stored login
  under any `gh` directory, no SSH key, no token in the supervisor's
  environment).
- [ ] **Step 2: a session's own write fails.** With the sessions' token, a
  `git push` of a new branch and a `gh api -X POST` of an issue on the
  scratch repository are each refused by GitHub, and nothing appears there.
- [ ] **Step 3: refused pushes.** Through `weforge-forge push-ref`: a branch
  whose tip holds the word in a file; one whose earlier commit holds it in a
  file the tip removed; one with it in a file's name; one with it in a commit
  message; one with it in the branch's name. Each answers `{"refused":
  "outbound-check"}` with exit 3, and `git ls-remote` shows no such ref.
- [ ] **Step 4: refused texts.** `propose` with the word in the title, then
  in the body: each refused, and no pull request opened.
- [ ] **Step 5: closed when it cannot ask.** The deploying hand, through the
  admin login, makes the check unexecutable, then replaces it by one that sleeps past the time-out:
  a clean branch's `push-ref` sends nothing each time and says the check
  failed; the check is restored and the same push succeeds.
- [ ] **Step 6: nothing told.** The word is in no answer of Steps 3 to 5 and
  nowhere in the sender's journal, which holds one line for each request.
- [ ] **Step 7: the record.** Tasks 7.3's and 7.4's pull requests, made
  through the sender, are named here with the journal's lines for them. The
  scratch repository, which is private, keeps the drill's check until Task
  7.7, where the check leaves with the rig.
- [ ] **Step 8: the chosen repository's check.** With Steps 1 to 7 recorded:
  its owner confirms the repository's two settings (Actions' own token set to
  read, no secret in a workflow), which the App cannot read; a clean branch's
  `push-ref` there is still answered an error for want of a check; the
  deploying hand places the project's own check and its list under that
  repository's number, through the admin login; the same push then succeeds
  through the sender, and the branch is deleted; the rig is resumed.

## The tasks, by what this revision does to them

Part 4's eight tasks have beads made on 2026-11-12, none slung or claimed.
Their keys stay.

| Task | This revision |
| --- | --- |
| 3a.1 | kept, designed for a phone |
| 3a.2 | changed: the whole module, switched on nowhere, in place of a user on Babbie |
| 3b | changed: after part 4, on the private city's machine; no recipe by hand; issues and branches measured |
| 4.1 | changed: the seam carries twelve verbs; `toml` is a dependency already |
| 4.2 | changed: one place for the settings, the checkout's configuration, the captures' home |
| 4.3 | changed: `title`, `description`, `branch`, `--fetch`, `base` after a merge, the settling time |
| 4.4 | changed: today's lease rule, the order of an update's writes, whose a tip is |
| 4.5 | changed: `merge --head`, deletion under a lease |
| 4.6 | changed: `branches`, `delete-ref` and the close's step; its reviews are Task 8.1, Radicle's half being built |
| 4.7 | changed: publish, the Mayor's form and the hand's prompt; `ship` and the skills are Task 8.4 |
| 4.8 | changed: the record and the documents; the one-path test and the README are Task 8.5 |
| 4.9 | changed: no bead yet; a machine not yet registered raises no alarm; the identity in commits, which was 4.10's |
| 4.10 | changed: no bead yet; it resumes, takes `--name`, and runs in the minter's home |
| 4.11 | moved: it is Task 8.6. It has no bead |
| 5.1, 5.3 | changed: the ordinary delivery and the `pin` order |
| 5.2 | changed: later, with the main city's move |
| 6.1, 6.2 | kept |
| 7.1 to 7.7 | changed: in the private city; 7.1, 7.3 and 7.4 first, 7.3 carrying the drill's plan and 7.4 the replay; 7.5 last, from the main city; 7.6 stages nothing |
| 8.1 to 8.7, 9.1, 10.1, 10.2 | new, but for what 4.6 to 4.8 and 4.11 gave them |

Nothing is dropped but what these name: the hand's recipe for the code and the
token, Babbie's part in the first job, and the drill's build inputs written by
a hand.

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| part 4 merged through publish, Radicle's deliveries unchanged, its effort recorded | part 4's own merge as a Radicle patch, Task 4.3's `todays_callers_are_served_unchanged`, the part's bead |
| the private city's machine answers as the App, the key and another city's token out of the account's reach, the trial recorded, every write outside refused | Task 3a.2's check, part 3b |
| two chained tasks merged as the App's pull request, `ci` waited for, a second merge changing nothing | Task 7.4 |
| issues worked on both forges with the same command lines | Task 10.1 |
| a hand's `ship` with its review read back, the Mayor's merge | Tasks 7.2 and 7.3 |
| no second path, the list holding a Radicle repository's inspection alone, the city read | Tasks 8.5 and 6.1 |
| the main city's App on a machine whose sessions have no root, the first credentials gone | Task 5.2, with the main city's move |
| the store published, replaced and refused | Task 7.5 |
| the operator approved one | Task 7.6 |
| the private city delivers to GitHub in its ordinary days' work | its own record, read by the Mayor before support ships to another |
| the records, the finding, the Hub's side | Tasks 4.8, 8.5 and 9.1; the finding closed on part 8's merge; the Hub's side is filed |

## Left to the builder

- What GitHub answers when a rule withholds a merge: `blocked` covers every
  refusal that is neither a moved head nor a conflict (Task 4.5).
- The adapters' internals and their error text within the Decisions' forms.
- The skills', the prompts' and the records' prose, given their duties.

## Left to the Mayor

- **Part 4's beads.** Their keys stay, and the eight briefs are rewritten in
  place, since nobody has claimed one. `derive` does it, once it can find the
  part: it goes by the number in the epic's metadata, which a part made on
  2026-11-12 lacks, and by the Created Beads table in the part's build
  directory. So, in this order: set `weforge.plan.part=4` on the epic; write
  `tasks.md` in the directory that `derive --part 4 --dry-run` prints, with
  `status: created`, `created_beads_at` and a Created Beads table naming the
  convoy and the eight beads by their task keys, in the form `src/derive.rs`
  reads (`Created::read`); run the dry run again, which must say `rewrote:` for
  eight and `would be made` for 4.9 and 4.10 alone; then run it. Where the dry
  run says otherwise, the briefs are written by hand from this plan, 4.9 and
  4.10 added to the chain and the convoy. The three inputs that stood under
  `docs/superpowers/builds/github-adapter/` described the first design and
  leave with this revision.
- **What the milestone waits on.** The change's epic now holds parts that come
  after the first job. The private city's epic, and `first-job-clear`'s
  activation, wait on parts 3a and 4, and since 2026-12-23 on part 11 and
  Task 12.1, which the App's registration follows, not on the change's epic
  or its build's phase.
- **`first-job-clear`'s amendments** stand before part 3b, and the Mayor makes
  them. They are done when that plan says: its Task 4.1 switches on Task 3a.2's
  module, with no deployer's hand-off of the settings; its Task 5.2 activates
  the machine from a pack pinned at part 11 or later, with the sender (see
  parts 11 and 12 below), and its one request
  carries what part 3b lists, two repositories for the App among them; the
  resume is the command run again; its Task 5.3 gives the chosen repository's
  rig its identity with `gc weforge-method identity`; and its Task 5.4 reads
  part 3b's Steps 0 to 4 and Tasks 7.1, 7.3, 7.4 and 12.2, run in that city,
  in place of a drill completed elsewhere.
- **Patch 001d8c7.** Its amendments to this spec and plan are taken in or
  answered here: the account's own settings, stricter; the resume, without a
  flag; two accounts' separation, in Task 3a.2; the replay, in Task 7.4. Its
  `factory-definition` half stands, and is all of it that should merge.
- **owner-merge's GitHub part.** Its Tasks 8.1, 8.2 and 8.6 are built here, by
  Tasks 4.3 to 4.6. Its Tasks 8.3 to 8.5 and 8.7 and its Task 9.1's measures
  stay, `counts` and the settings ready for them.
- **The operator's reading.** Eight answers are theirs to correct (the spec's
  For the operator). Two would change this plan's order if they answered
  otherwise: issues before the first job, which would put Tasks 8.2 to 8.5
  before the first job; and leave for Babbie's App now, which would let part 3b
  run on Babbie as soon as Task 3a.2 and part 4 are in.
- **Parts 11 and 12 on the private city's machine.** `first-job-clear` is
  amended once more: its machine's declaration holds the minter and the
  sender together from the first generation that has a minter, from a pack
  pinned at part 11 or later, so the App's registration waits on part 11 and
  Task 12.1; its setup request stays one act, the installation naming the
  scratch repository and the chosen one; the chosen repository's rig stays
  suspended until Task 12.2 is recorded; and its Task 5.4 reads Task 12.2
  with the drill's.
- **Who places a check.** The hand that deploys the machine, through the
  deploy's own admin login, never a city's session: the drill's at part 3b's
  Step 0, the project's own with its list at Task 12.2's last step. How the
  list reaches that hand is the project's owner's to say.
- **GitHub's automation is a stated limit** (the Mayor's decision of
  2026-12-23): what a workflow fetches or publishes is either content the
  check passed or content that had already left the host another way. The
  sender keeps the permission to push workflow files. A protected
  repository's two settings, Actions' own token set to read and no secret in
  a workflow, are its owner's, confirmed at Task 12.2's last step.
- **A record in weforge-commons.** The contract between the pack and a
  machine's module (the file, the directory, the socket, the accounts' names)
  binds two repositories. The Mayor has it proposed there with part 12, citing
  Task 11.5's record, as part 9 does for issues.
- **Part 11's build inputs.** Parts 11 and 12 stay in this plan (the Mayor's
  decision of 2026-12-23). `derive` takes the Intent and the Non-goals of the
  plan's one `**Spec:**`, the adapter's, for every part; part 11's briefs
  name the check's spec themselves.
- **The wait inside a step.** `state --wait` holds a step's command for up to
  300 s. If a route's client ends a command sooner, the step parks with `ci`
  pending and resumes in place; Task 7.4 is its first proof.

## The review's round

Reviewed on 2026-12-22 by `gpt-6.2-sol` at high effort, as the run's record
shows it, at 7a0ef558: approvable after revision, with nineteen findings. All
were taken.

- **What the first job waits on** (1, 10, 11, 12): the trial has two ends,
  `first-job-clear`'s amendments are a named prerequisite, part 8 closes at its
  merge, and the drill's plan is given whole and reaches its repository as the
  first job's will.
- **Proposals and branches** (3, 4, 6): one snapshot to a verb, one ownership
  rule for every verb that touches a branch, creation under a lease on absence,
  and the sweep's own way to the branch a merge left.
- **Interfaces** (5, 7, 8, 9, 13, 18): the errors a caller classifies, the
  settings' states, the issue's `factory`, what an update keeps, the pin's
  replay, and the page's address.
- **Secrets** (14, 16, 17, 19): the children's environment is a list of what
  they get, not of what is removed; the double shows a credential without
  logging it; the registration runs over a world a test can stop; the captures
  are read whole before they leave.
- **What is shown** (2, 15): the dispatched change's review in its description,
  and tests that read a command as it is written.

**Parts 11 and 12, 2026-12-23.** Reviewed twice that day by Codex, read-only,
a model of another family than their author's; the reviews are kept with the
change's working files. The first, of the first draft: not approvable,
fifteen findings. Taken: the App kept off a protected repository until the
sender is on; a declared file in place of a directory's existence, the
answer's permissions read, the sessions' file removed at a failure; every
field checked, so that a merge and a close also ask; names read from trees;
the lock taken first; outputs never captured; one operation and exact
fields; whole history in place of exclusions and a retry; no ordering of the
socket on the minter; the tasks that derive in a part of their own. The
second, of that revision: not approvable, twelve findings. Taken: the check
found by the repository's number and no redirect followed; the mark that
refuses minting after a rollback; grants that must be named and all `read`;
the conditions of part 3b's Step 7; a commit required and no tag; the
check's variables; the early answer; part 8's briefs; the record in
weforge-commons assigned. Answered and not taken, both times: dropping the
`workflows` permission, which is the owner's (Left to the Mayor), a pushed
workflow being a checked file; restricting merges to heads the sender
checked, a fork's head being public where it stands; checking the whole
history at every push or binding a push to the old value, since what GitHub
held at the fetch was public and the caller's lease stays the caller's;
limits on probing and a check of reads, named as not held against; a
repository made for each request in place of the mirror, which would fetch
GitHub's history whole at every push. The third and last, of that revision:
not approvable, with three findings it still holds open and the rest closed
or rightly answered. Of the three: a pack from before part 11, which mints
as today whatever the mark says, is now refused by the system's own check
for a declaration with the sender, and a generation from before the sender
is root's to keep from a protected repository (Task 12.1's guide); a name
given to another repository between the sender's question and its write is
now asked for twice, the owner's rule being not to rename while the socket
runs; and what GitHub's automation publishes is the owner's (Left to the
Mayor). Also taken: errors that quote nothing, `not-installed` kept through
the sender, and tests that never read the machine's own declaration.

The Mayor then decided, on 2026-12-23: GitHub's automation is a stated
limit, with two settings of a protected repository as conditions; on a
machine whose first generation with a minter holds the sender, the sender
stands before the App is registered, with one installation and no wait, the
longer way remaining for a machine whose sessions held a token that writes;
checks are placed by the deploying hand through the deploy's admin login;
and parts 11 and 12 stay in this plan. The text was amended to these, with
the third review's other points (the writer's grants read, the minter's
account taking no place from its environment, a failed write to the check
told from an unread input). A bounded check by Codex of that amendment
alone, against the third review's findings 1, 2, 3, 6, 7, 8 and 13: six
answered, 1 and 2 partly by a rule; the third not, the name of a repository
being still reassignable between the sender's second question and its write;
and no new way out. Its mends are taken: the older machine's generations
from before the sender deleted, the accounts' own refusal of a place named
by the environment, and for the third the rule made whole, the socket
stopped and its running instances ended before a repository is renamed.
That last stays a rule and not a structure; a writing token asked for one
repository's number alone (`repository_ids`) would make it one, and is not
built here. No fifth review was run.

## What this revision changed

The plan was written on 2026-11-12, reviewed by a Codex session that day, and
amended on 2026-11-18 for the App, with an outside review taken in. On
2026-12-22 it was revised from the spec's revision: the whole of it is written
against `main` at 5ed9f3c3; the App is first tried on the private city's
machine, after the build; and issues are new. The table above names each task.
Git holds the earlier text (c462db4), with its reviews' rounds.

On 2026-12-23 part 11 was added, from the finding that the adapter had no
check before a push or a text and that a session could send past it, and
part 12 with it. Parts 3b and 7 carry a note at their heads; nothing else of
parts 1 to 10 is rewritten, and what the two parts change in them is said at
part 11's head.
