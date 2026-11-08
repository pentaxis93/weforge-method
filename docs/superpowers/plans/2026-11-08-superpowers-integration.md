# The Superpowers integration: implementation plan

Date: 2026-11-08. Status: planned by the Mayor's session on 2026-11-08,
awaiting the Mayor's approval. Slug: `superpowers-integration`. Home:
weforge-method, the WeForge pack. The fourth change of the city upgrade
(`gascity-adoption`), planned from the approved spec
`docs/superpowers/specs/2026-11-08-superpowers-integration-design.md` in this
repository and the arc's record in the weforge repository,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, as revised on
2026-11-08.

> **For agentic workers:** parts 1 and 2 are one rig part, built by the
> dispatched path (`build-from-convoy` over one convoy, slung by the Mayor).
> Part 3 is the Mayor's own hand, and part 4, the drill, is a second rig part
> the Mayor slings through the continuation this change builds. A task's brief
> is what its bead carries; an implementer reads its bead, this plan's Global
> Constraints and the Decisions it names, and nothing else of the plan is
> needed. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the WeForge pack imports and names no methodology; the city imports
Superpowers itself; a second pack in this repository, the Superpowers
integration, runs Superpowers' implement, review and repair from the Mayor's
convoy; and one real part runs that path to its merge with no hand, measured
per task.

**Architecture:** the root pack loses its `[imports.superpowers]` and pins its
one gascity copy, `do-work`, by digest in `upstream.toml`. The material under
`methodologies/superpowers/` is replaced by a Gas City pack bound as
`weforge-superpowers`, which sorts above `superpowers` in every rig's formula
layers: it carries `superpowers-build-from-convoy` (extending
`build-from-convoy-base` with Superpowers' selector defaults, drains, review
expansion and finisher route), copies of four Superpowers formulas whose only
change is the check path, its own `upstream.toml`, and a doctor check. The
Mayor's fragment takes the continuation's name from one line of the city's
prompt. The city imports `superpowers` and `weforge-superpowers` at city scope
and in every rig, drops the seven dead agent patches, and moves its pin in one
commit; the drill then runs a three-task part on the baselines' models.

**Tech Stack:** Gas City 1.5.1, bd 1.3.2, Dolt 2.6.2 (pinned in
pentaxis93-nix-config); gascity-packs at `0b0d962` for the gascity, roles and
Superpowers packs; Rust 1.98 in the pack's crate with its existing
dependencies and no new one (the digest tests run coreutils' `sha256sum`, the
same tool the pin step uses); POSIX `sh` for the doctor check, as the root
pack's; Nix flakes; Radicle.

**Spec:** `docs/superpowers/specs/2026-11-08-superpowers-integration-design.md`
(weforge-method). The arc's record: weforge
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

## Global Constraints

Every task's brief includes these.

- Gas City 1.5.1, bd 1.3.2 and Dolt 2.6.2 are pinned in pentaxis93-nix-config;
  gascity-packs is pinned at `0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`, read
  only, in the pack cache
  `/var/home/pentaxis93/.gc/cache/repos/5034dcabf6b099048268c251753d206a16b0234c413a949454eae6c0ef0d4da2/`.
  Nothing in this change edits upstream or files anything upstream.
- The two principles bind every task: a distribution supplies the minimum
  glue, and users adapt to the system. Add no piece that re-describes what
  upstream already does, and change no upstream default before it has run. A
  copy of an upstream file differs from it by exactly the one substitution its
  record names.
- The city's scope is bridged to the public weforge repository, and each rig's
  scope to its repository: every bead, mail, patch, commit message and report
  of this change is public text, names the change by its slug,
  `superpowers-integration`, never by a store ID, and keeps store IDs to store
  commands and `tasks.md`. Nothing carries a credential, a key, a ping URL or
  the output of a credentialed command.
- A decision about the pack is a record in weforge-method's series (the next is
  0022), Proposed until a release contains it and revised in place until then
  (ADR 0001), naming no model or version. A record overtaken by another gains
  the line `Amended <date> by [ADR NNNN](<file>): <what>.` under its Status, as
  ADR 0019's amendments do.
- Commit subjects in weforge-method and weforge are one imperative sentence
  with no prefix, as their histories show.
- weforge-method's `Checks:` line, which publish's preflight runs on the
  assembled tree, is `nix flake check`. A task's own verification runs the
  smaller checks it names.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/superpowers-integration/target`. Tests
  that need `bd` and Dolt are `#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on
  PATH"]` and run under `nix flake check`, which passes `--include-ignored`.
- A tool call ends after ten minutes, so `nix flake check` is started detached
  with its output in a log under `/var/mnt/scratch/superpowers-integration/`
  and read from the log's end. Run one Nix command at a time; check `free -m`
  first and stop below 1 GiB available.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep their
  words; only the current documents a task names are rewritten.
- A task's blockers form one chain: each task is blocked by the one before it
  alone (the pack's `prepare-worktree` fails closed on two independent
  blockers).

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test or check is added to the task that owns it.

1. **A patch for an agent that no longer exists breaks the city's config.**
   The spike saw `gc config show` exit 1 with `applying patches:
   patches.agent[N]: agent "*/weforge-method.implementer" not found in merged
   config` while `gc lint .` printed `ok`. The seven `weforge-method.<role>`
   patches therefore leave in the same commit as the pin, and `gc config show`
   exiting 0 is one of part 3's checks (Task 3.1).
2. **A binding that sorts below `superpowers` silently loses the shadow.**
   Bound as `sp-weforge`, the integration pack sat below gascity and
   Superpowers in the rig's layers and `superpowers-development`'s check path
   stayed `.gc/scripts/checks/…`. The doctor check of Task 2.3 is what notices
   it in a running city; the binding is `weforge-superpowers` everywhere.
3. **Description prose names the check path too.** The compiled
   `superpowers-development` and `superpowers-code-review` carry
   `.gc/scripts/checks/` in their prompts' prose, and the code-review
   expansion's terminal prompt tells the operator lane to run
   `.gc/scripts/checks/build-artifact-valid.sh` by hand. The doctor check
   matches the key form `"gc.check_path":".gc/scripts/checks/`, never the bare
   path (Task 2.3); the prose stays upstream's (Left to the Mayor).
4. **The `tree/main` source form is GitHub's.** For a `file://` source it is
   refused (`git clone` of a path that is not a repository); the subdirectory
   form is `file://<checkout>//methodologies/superpowers` (Task 3.1).
5. **A stripped header must leave upstream's bytes.** A copy's header is its
   leading run of `#` lines and exactly one empty line; everything after is
   upstream's file with one substitution. The digest test fails on any other
   difference, and a negative test proves it does (Tasks 1.1, 2.1).

---

## What the spike settled

Run on 2026-11-08 under `/var/mnt/scratch/superpowers-integration/spike/`,
whose captures (`out/`) and helper scripts stay there. The scratch city was
made as the earlier spikes made theirs: `GC_HOME` inside the spike and every
command under `env -i` with only `HOME`, `USER`, `LANG`, `PATH` and `GC_HOME`,
so that no `GC_*`, `BEADS_*`, `TMUX` or supervisor variable reached it; `gc
init --template minimal --default-provider claude --name scratch --no-start
--skip-provider-readiness`, its own embedded store, the Mayor `on_demand`, a
scratch rig added suspended. It imported gascity-packs at `0b0d962` from
GitHub, as the city does, and a scratch clone of this repository at its head
with the root's import removed and a stub integration pack: the four shadow
copies, a stub continuation and a stub doctor check. No agent session was
started and nothing was slung. At the end the city, its `GC_HOME`, the rig
and the clone were removed; `gc cities` listed only `weforge` and
`gascity.service` was untouched. Against the running city only reads were
run (`gc formula show`, `gc agent list`, `gc config show`, `gc rig list`, `gc
doctor --check`, `gc bd … list`), and the city's logs were read for their
shape.

- **(a) The import of a pack in a subdirectory.** `source =
  "file://<checkout>/tree/main/methodologies/superpowers"` was refused: `gc
  import install` ran `git clone` on that path, which is not a repository. The
  form upstream's README uses, `file://<checkout>//methodologies/superpowers`
  with `version = "sha:<commit>"`, installed. `packs.lock` records it as an
  entry of its own, keyed by that source, with the same `version` and
  `commit`; one cache checkout per repository and commit serves both packs
  (both imports resolved inside one `$GC_HOME/cache/repos/<hash>/`). In a rig
  the formula layers, lowest first, were: gascity (the `gc` roles import's),
  gascity (Superpowers' own `../gascity`), Superpowers, the WeForge pack, the
  integration pack; at city scope bd, core, gascity twice, Superpowers, the
  WeForge pack, the integration pack and the city's `formulas/`. Rebinding the
  integration pack as `sp-weforge` put it below gascity and Superpowers and
  its copies lost; as `weforge-superpowers` they won. **Settled:** the binding
  is `weforge-superpowers`, sorting `gc` < `superpowers` < `weforge-method` <
  `weforge-superpowers`; the source is
  `file:///var/home/pentaxis93/src/weforge-method//methodologies/superpowers`
  at the same commit as `weforge-method`.
- **(b) The continuation compiles.** `gc formula --rig <rig> show
  superpowers-build-from-convoy --json` resolved 23 steps: `prepare-convoy`
  and `prepare-review` with the base's prompts; `implement` a separate drain
  of `superpowers-development` (`gc.drain_on_item_failure` `continue`, the
  separate drain's own default, as in `superpowers-build`); the shared drain
  dropped by its condition under the default `drain_policy=separate`;
  `review` expanded into `superpowers-code-review` (`request-code-review` to
  `superpowers.code-reviewer`, `gap-analysis-review` to
  `superpowers.code-quality-reviewer`, `process-code-review` to
  `superpowers.implementer`, the loop's check gascity's
  `implementation-review-approved.sh`, the terminal step gascity's
  `build-artifact-valid.sh`); `repair-review` the base's, to
  `gc.run-operator`; `finalize` the base's prompt and check, routed to
  `superpowers.finisher`; `publish` the WeForge pack's pointer
  (`assets/workflows/build-from-review-base/publish.md`). The step prompts
  named by `../assets/workflows/superpowers-build/…` and
  `../assets/workflows/build-from-review-base/…` resolved from Superpowers'
  and gascity's layers. In `superpowers-development`, `prepare-worktree`
  resolved to the WeForge pack's
  `assets/workflows/do-work/prepare-stacked-worktree.md`. `gc formula
  catalog` listed the continuation. **Settled:** the continuation needs no
  prompt copy; no upstream prompt it uses names its formula in a way that
  matters (`superpowers-build/finalize.md` names `superpowers-build`, and the
  continuation keeps the base's finalize prompt, as the spec says), and the
  review step's own prompt is not used (c).
- **(c) The review seam.** From upstream's text: on its target the expansion
  sets `code_review.verdict=done` (or `reported` in report mode) and
  `code_review.report_path`; on the root it sets the context, report, gap and
  fix-summary paths, `gc.build.code_review_status` (`ready`, `draft`,
  `approved`, `failed` or `reported`) and `gc.build.code_review_approved_at`,
  and it publishes the implementation review report at
  `gc.build.review_report_path`, a `gc.build.review.v1` artifact whose
  `status` is `approved` on the approving attempt. The base's `repair-review`
  reads "the review report, review verdict, unresolved findings…" from the
  root's metadata and artifacts and records `gc.build.repair_status=not_needed`
  on an approved review; its `finalize` requires a review that is approved and
  a repair status of `not_needed` or `approved`. The base names no root key
  for the verdict: its carrier is the report at `gc.build.review_report_path`
  and its `status`, which `build-basic-review` also writes and nothing more.
  The compiled formula showed what the spec could not know: an `expand` step's
  own `description_file` and route are replaced by the expansion's terminal
  template, so `superpowers-build-from-convoy.review` runs
  `superpowers-code-review/{target}.md` as `gc.run-operator`, exactly as
  `superpowers-build.review` does. **Settled:** no lane can be added in the
  continuation's review prompt, and none is needed: upstream's own text puts
  the base's carrier on the root. The drill proves the seam, by
  `repair-review` closing with `gc.build.repair_status=not_needed` and
  `finalize` passing (Left to the Mayor).
- **(d) The shadow and the record.** The formulas the continuation reaches
  that carry `.gc/scripts/checks/<script>` are `superpowers-development`
  (`implement`, `build-artifact-valid.sh`), `superpowers-development-item`
  (`implement-item`, the same), `superpowers-code-review` (the loop,
  `implementation-review-approved.sh`; the terminal step,
  `build-artifact-valid.sh`) and `superpowers-task-review` (the loop,
  `implementation-review-approved.sh`); `superpowers-review` names no check.
  The one substitution per copy is `.gc/scripts/checks/` →
  `../assets/scripts/checks/`; none of the four holds the second string, so
  the inverse is unambiguous. Compiled, a shadow's check path is the absolute
  path of gascity's script in the pack cache, and upstream's stays the literal
  relative `.gc/scripts/checks/…` (as the live `weforge-explorer` shows
  today). The SHA-256 of each pristine file at `0b0d962`, from the cache:
  `superpowers-development` `2db0f2bb2fa5aa015da8bf161596d5bc89fa0931e979a7a0cd3536b3685f1c83`,
  `superpowers-development-item` `245d4e140be30bb6136937220b5c7fae81dee014fad7ffa4bfe4b900dc1fbb3a`,
  `superpowers-code-review` `4c7652b72d1bb9e99d11371eb3598ccf812d46d3f294349ef7130513df61f953`,
  `superpowers-task-review` `0600103b9e1722247abd300f45b1350a5c436bfbac354130d02e105111780ed4`,
  and gascity's `do-work` `2e6a6689dd080793996c5c6a1f49d52e1c39c3bd7c0cea827c3d72a3fda93e1c`.
  Stripping each stub copy's header and undoing its substitution reproduced
  every digest, the root's `do-work` copy included (its substitution is the
  `prepare-worktree` prompt's path). A doctor directory in the subdirectory
  pack registered as `weforge-superpowers:formulas-win`, with `GC_PACK_DIR`
  the pack's directory in the cache; the root's `weforge-method:formulas-win`
  still passed. `gc lint methodologies/superpowers` printed `ok`, and `gc lint
  .` at the repository's root linted both packs. **Settled:** `upstream.toml`'s
  form (Decisions), the digest tests by `sha256sum`, and a doctor check that
  reads the compiled key `gc.check_path` of the four formulas in every rig.
- **(e) The city's roles.** With `superpowers` imported beside `gc` and the
  WeForge pack importing nothing, the scratch rig listed `gc.*`, the nine
  `superpowers.*` roles (brainstorming, code-quality-reviewer, code-reviewer,
  finisher, implementer, plan-reviewer, review-fixer, spec-reviewer,
  writing-plans) and `weforge-method.hand`, and no other `weforge-method.*`;
  the city listed `weforge-method.hand` and no `superpowers.*`, whose agents
  are rig-scoped. Patches in the city's form (`rig = "*"`, `name =
  "superpowers.implementer"`, `provider`, `option_defaults`) applied, as `gc
  config show` showed. A patch naming `weforge-method.implementer` failed the
  config (Review Focus 1).
- **(f) The measurement.** gc's usage log holds one row per model call
  (`session_id`, `model`, `provider`, `input_tokens`, `output_tokens`,
  `cache_read_tokens`, `cache_creation_tokens`, `at` in epoch milliseconds)
  and no bead or step. The events log's `execution.step_started` and
  `step_completed` carry `run_id`, `session_id` and `step_id`, but completions
  arrive batched and late, and bead creations are logged only in part. The
  rig's store keeps every step bead: `gc.root_bead_id`, `gc.step_id`,
  `gc.step_ref`, `gc.kind`, and on the beads a session claimed
  `gc.session_id`, `gc.claimed_at`, `gc.attempt`, beside `created_at` and
  `closed_at`; the drain bead's `gc.drain_manifest.v1` lists each member's
  item root; an item root carries `gc.drain_member_id` and `gc.formula_source`;
  the build root carries `weforge.publish.helper_root`. A script reading only
  these, `/var/mnt/scratch/superpowers-integration/measure.py`, was run on the
  Mayor's channel's part 1c (a `do-work` build) and gave per item seven beads,
  three or four session hops and the tokens of each lane. The queries are in
  Task 4.4. **Where they fall short:** tokens are attributed to a step by
  session and time window, not recorded per step; Codex calls are not in the
  usage log at all (five rows ever, though Sol has run every review since
  18:39Z today), so a run on Codex could not be measured this way; a review's
  findings are typed only by the prose of its report, so required and
  advisory are read by hand.

## Decisions this plan makes

Within the spec's "Left to the builder", settled here so that every brief can
carry them.

- **One part, eight tasks, one convoy.** The spec's parts 1 and 2 are one
  patch, so they are one rig part, an epic labelled `superpowers-integration`
  and `member:weforge-method`, with eight tasks in one chain: 1.1 to 1.4 (the
  root) then 2.1 to 2.4 (the integration pack). Artifact root
  `docs/superpowers/builds/superpowers-integration/`.
- **The order, and why it is safe.** The city runs the pack only at its pin,
  which moves once, in Task 3.1, to the merged head, in the same commit that
  gives the city its own `superpowers` and `weforge-superpowers` imports; no
  intermediate commit of this patch is ever installed, and publish merges the
  patch whole, so `main`'s head never holds the neutral root without the
  integration pack. While the pin is unmoved every rig keeps exactly the roles
  it has: the city's runtime reads the cache at `6d5eabc`, not the patch, and
  the builds of this part run that cache. The roles a rig needs are `gc.*`
  (the roles import), `superpowers.*` in weforge-commons (its own import) and
  the hand; the `weforge-method.<role>` agents the import removal takes away
  are the nine no formula targets. Within the patch, so that no commit of this
  repository drops the Superpowers import before the integration pack exists,
  as the spec requires, the import leaves `pack.toml` in Task 2.1, the commit
  that founds the integration pack; Task 1.1 first gives the `do-work` copy its
  record, which then replaces the import as the copy's pin. Every other task
  keeps the spec's order.
- **The prepared contributions come last.** The spec lists `docs/upstream/`
  and delivery.md's pointer in part 1; the two documents describe part 2's
  files as their patches ("the integration pack's copy is the patch"), so the
  directory is written by Task 2.4, after them. The patch, which is what the
  spec's part boundary protects, is the same.
- **The fragment's edit is Task 1.2,** a root-pack file, beside the root's
  record.
- **The integration pack's files keep upstream's names,**
  `formulas/<name>.formula.toml`, since each is staged as the upstream file it
  would be. The root's `formulas/do-work.toml` keeps its name.
- **The integration pack ships no `assets/` and no `docs/`.** The spec's list
  names both; the spike found no prompt needing a copy, and the pack's README
  is its document. Its directory holds `pack.toml`, `upstream.toml`,
  `README.md`, `formulas/` and `doctor/`.
- **`upstream.toml`'s form,** one per pack, at the pack's root:

  ```toml
  # The gascity-packs files this pack copies. Each copy differs from its
  # upstream file by the one substitution named here; the tests undo it and
  # compare the digest. A pin bump rewrites both packs' records at once
  # (docs/delivery.md).
  [upstream]
  name = "gascity-packs"
  source = "https://github.com/gastownhall/gascity-packs"
  commit = "0b0d96250f661a1e4f22bd9c89227dcbe58e4adc"

  [[copies]]
  path = "<the copy, relative to the pack's root>"
  upstream_path = "<the file, relative to gascity-packs' root>"
  sha256 = "<64 hex: upstream's pristine file at the commit>"
  upstream_text = "<what upstream's file says>"
  copy_text = "<what the copy says instead>"
  ```

  A copy's header is its leading run of lines starting with `#`, which names
  the commit and the upstream path, followed by exactly one empty line;
  undoing the substitution means replacing every `copy_text` in what follows
  with `upstream_text`. Upstream's own provenance record
  (`superpowers/vendor/superpowers/upstream.toml`) is the model for
  `[upstream]`.
- **The digest is computed by `sha256sum`,** spawned by the test on the
  reconstructed bytes, rather than by a hash crate: the crate adds no
  dependency, coreutils is in the Nix build's environment and on Babbie, and
  the pin step computes the record's digests with the same tool.
- **The doctor check is `weforge-superpowers:formulas-win`,** a shell script
  in the root check's form, reading in every rig the compiled
  `gc.check_path` keys of the four shadowed formulas and that
  `superpowers-build-from-convoy` resolves. The root's check stays on the
  root's formulas.
- **The records this change amends.** ADR 0022 amends ADRs 0004, 0018 and
  0019, as the spec says, and ADR 0019's wording is revised in place. Retiring
  the material also overtakes the records whose subject it was: ADR 0005 (the
  integration's directory, now a Gas City pack), ADR 0007 (the capability
  catalog, `agent-types.toml`, retired; roles are bound to models by the
  city's agent patches) and ADRs 0009, 0010, 0016 and 0017 (the answers they
  record, retired with their files). ADR 0001 requires a change that departs
  from an unreleased record to say so in it, so each of these six gains an
  amendment line naming ADR 0022 and ADR 0022's consequences name them; their
  text otherwise stays (Left to the Mayor, since the spec names three).
- **The drill's part** is "weforge-method: rust-shop's deferred review
  findings", the city's ready task for that repository, planned here as three
  chained tasks with its own artifact root,
  `docs/superpowers/builds/superpowers-integration-drill/` (Part 4).
- **The drill's pins** set `gc.run-operator` and `gc.publisher` to Sonnet 5.5
  beside the `superpowers.*` roles the spec names: both are on the
  continuation's path, and both ran Sonnet 5.5 in the baselines (Task 4.1).

## Parts, in order

In the spec's order: parts 1 and 2 as one patch; part 3 after its merge; part
4 after part 3. Each part's branch in its repository is
`superpowers-integration`. The dispatched path cuts each task's worktree from
the forge's default branch, or from its blocker's commit, and publish
assembles the tasks' commits in convoy order onto a delivery branch, so this
branch is where the plan and the build inputs land before the sling, and the
build's commits reach `main` through publish's proposal.

### Parts 1 and 2: weforge-method, the neutral root and the integration pack

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`, checkout
`/var/home/pentaxis93/src/weforge-method`, worktrees under
`/var/mnt/worktrees/weforge-method`). Branch `superpowers-integration`, which
holds the spec's approval, this plan and both build roots. Built by the
dispatched path the city runs today, with the fragment as it stands: one
convoy over Tasks 1.1 to 2.4 in that order, `build-from-convoy`, `nix flake
check` at publish's preflight, publish merging through the forge as Babbie,
the Mayor slinging and touching nothing until the merge. Artifact root
`docs/superpowers/builds/superpowers-integration/`. The findings this part
takes: the material contradicting the pack (Task 2.1), the unrecorded upstream
proposals (Task 2.4), and, with part 3, the nine dead roles (Task 2.1).

No program changes in this part, so delivery is the city's pin alone (Task
3.1); pentaxis93-nix-config and weforge-infra are not touched.

#### Part 1: the pack's root made neutral

##### Task 1.1: the root pins its do-work copy by digest

Blocks Task 1.2.

**Files:**
- Modify: `formulas/do-work.toml` (header only), `tests/do_work.rs`
- Create: `upstream.toml`, `tests/upstream.rs`

**Brief (the bead's description):**

Pin the one gascity file the WeForge pack's root copies by digest, in a record
of its own, so that the copy no longer depends on the pack's import of
Superpowers for its pin (the spec's "The check-path shadow", its paragraph on
`upstream.toml`; the plan's Decisions, "`upstream.toml`'s form", "The digest
is computed by `sha256sum`" and "The order, and why it is safe"). The import
itself stays in `pack.toml` until Task 2.1, which founds the integration pack
and removes it in the same commit; do not touch `pack.toml` or
`tests/pack.rs` here.

`upstream.toml`, new, at the repository's root, in the Decisions' form, with
one copy:

```toml
[[copies]]
path = "formulas/do-work.toml"
upstream_path = "gascity/formulas/do-work.formula.toml"
sha256 = "2e6a6689dd080793996c5c6a1f49d52e1c39c3bd7c0cea827c3d72a3fda93e1c"
upstream_text = "../assets/workflows/do-work/prepare-worktree.md"
copy_text = "../assets/workflows/do-work/prepare-stacked-worktree.md"
```

`formulas/do-work.toml`: in its header only, the last sentence says that the
copy is brought into step with upstream's at each pin update and that
`upstream.toml` pins it by digest; nothing after the header changes.

`tests/upstream.rs`, new: a list of records, `["upstream.toml"]` (Task 2.1
adds the integration pack's). For each record: `[upstream]` holds exactly
`name`, `source` and `commit`, the commit 40 lowercase hexadecimal digits;
for each `[[copies]]` entry, relative to the record's directory, the copy
exists; its header is its leading run of `#` lines followed by exactly one
empty line, and names the commit and `upstream_path`; what follows the header
(the body) contains `copy_text` at least once and `upstream_text` nowhere;
replacing every `copy_text` in the body with `upstream_text` gives bytes whose
SHA-256, computed by spawning `sha256sum` with the bytes on standard input,
equals `sha256`. Every file under the pack's `formulas/` whose header names
gascity-packs is a recorded copy. A negative test writes a copy with one byte
changed in its body into a temporary directory and shows the digest check
refusing it.

`tests/do_work.rs`: `the_copy_names_the_pin_in_pack_toml` becomes
`the_copy_names_the_commit_its_record_pins`, reading the commit from
`upstream.toml` instead of `pack.toml`; its other tests stand.

Verify: `cargo test --test upstream --test do_work`, `cargo clippy
--all-targets -- -D warnings`, `cargo fmt --check` (with `CARGO_TARGET_DIR` as
the Global Constraints say).

Commit: subject `Pin the pack's do-work copy by digest in a record of its own`.

- [ ] **Step 1: write `tests/upstream.rs` and change the pin test**; run
      them; expected: fail (no record).
- [ ] **Step 2: write `upstream.toml`, edit the header.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1.2: the Mayor's fragment takes the continuation from the city

Blocked on Task 1.1. Blocks Task 1.3.

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `tests/fragment.rs`

**Brief:**

Make the Mayor's fragment name no methodology: its sling takes the
continuation formula's name from the city's prompt (the spec's "The Mayor's
fragment"). Change exactly two things in the fragment and nothing else:

- In the sling's command block, `--on build-from-convoy \` becomes
  `--on <continuation> \`.
- Directly after that block, before "Use the approved artifact paths if their
  filenames differ from these examples.", a paragraph of one sentence:
  ``Here `<continuation>` is the methodology's continuation formula, which the
  city's prompt names in its section on this city, in the line "Its
  methodology's continuation formula is `<name>`".``

`tests/fragment.rs`: the sling's words `sling[3..8]` end in `--on`,
`<continuation>`; `the_fragment_names_the_mayors_duties` replaces
`build-from-convoy` with `continuation formula`; a new test,
`the_continuation_is_the_citys_to_name`, asserts the squashed fragment holds
that sentence and none of `build-from-convoy`, `superpowers-build` and
`superpowers.`. The other tests pass unchanged.

The city runs the fragment at its pin until part 3, which adds the prompt's
line in the same commit as the pin; this task changes nothing in the city.

Verify: `cargo test --test fragment`, clippy, fmt.

Commit: subject `Take the continuation formula's name from the city's prompt in the Mayor's fragment`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: edit the fragment.**
- [ ] **Step 3: run the test, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1.3: ADR 0022 and the records it changes

Blocked on Task 1.2. Blocks Task 1.4.

**Files:**
- Create: `docs/adr/0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md`
- Modify: `docs/adr/0004-upstream-methodologies-are-dependencies.md`,
  `docs/adr/0005-each-methodology-is-a-self-contained-integration.md`,
  `docs/adr/0007-capability-tiers-separate-work-from-models.md`,
  `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md`,
  `docs/adr/0010-the-superpowers-integration-consults-a-library-skill-when-one-is-installed.md`,
  `docs/adr/0016-the-superpowers-integration-plans-in-a-beads-store-when-the-environment-provides-one.md`,
  `docs/adr/0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md`,
  `docs/adr/0018-the-weforge-pack-is-founded-at-the-repository-s-root.md`,
  `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`

**Brief:**

Write the pack's record of this change and mark the records it overtakes (the
spec's "The pack's root", "The principles this change rests on" and
"Approaches"; the plan's Decisions, "The records this change amends").

ADR 0022 in the series' form (`docs/adr/0021-…` is the model: Nygard's title,
`Date:` the UTC day you write it, `## Status` `Proposed`, then Context,
Decision, Consequences), titled `# 22. The WeForge pack names no
methodology, and a methodology's integration is a pack beside it`. Under
Status: `Amends ADRs [4](…), [18](…) and [19](…).` with the links.

- Context: the finding of 2026-11-08 (the dispatched path drained with Gas
  City's contract defaults in all three methodology slots, which upstream
  marks as placeholders; Superpowers reached only the hand sessions; nothing
  loaded the pack's own Superpowers material); the operator's charge, a
  complete integration as upstream's contract intends and a distribution
  clean of half implementation; the two principles in full, as the spec
  states them; the options weighed for where the methodology lives (the city
  imports it, or the pack re-exports its roles under its own binding and
  shadows the routes) and for the integration's home (a pack beside this one
  in this repository, a repository of its own, the city's own formulas).
- Decision: the WeForge pack imports nothing and names no methodology in its
  neutral parts; a city imports its methodology beside it, at city scope and
  in every rig, as upstream's quick starts do. A methodology's integration is
  a Gas City pack beside the WeForge pack; the Superpowers integration is the
  pack at `methodologies/superpowers/`, bound as `weforge-superpowers` so that
  it sorts above `superpowers` in a rig's layers. It carries the glue upstream
  lacks, each piece written as the contribution it is staged to be under
  `docs/upstream/`: the continuation from a convoy and the check-path shadow.
  Each pack's copies of gascity-packs files are pinned by digest in its
  `upstream.toml`, and both name one commit. The glue sorted by the
  principle: ours to keep (the forge adapter and merge check, the bridge, the
  hand, the channel, the watchdog, the skills); necessary and staged for
  upstream (the stacked worktree, the pointer on the unlisted publish stage,
  the `formulas-win` checks, and the integration's two pieces); for the
  changes that own it (the Mayor's fragment and the city's prompt, the
  bridge's reclaiming of claims, the `publish` prompts' size, `move-parts`).
  The material under `methodologies/superpowers/` is retired.
- Consequences: ADR 0004 is amended (an upstream methodology is a dependency
  of its integration pack and of the city, not of the WeForge pack, and the
  contract it is held to is upstream's build-methodology contract, which the
  integration's tests check against the pinned copies); ADR 0018 (the pack's
  import surface is none, and its `do-work` copy is pinned by its record; the
  unlisted pointer and the proposals stand, now under `docs/upstream/`); ADR
  0019 (the Method in the city is two packs, and the material it kept is
  gone). The records whose subject the material was are overtaken: ADR 0005's
  integration directory is a pack, ADR 0007's capability catalog retires with
  the material and the city's agent patches bind roles to models, and the
  answers ADRs 0009, 0010, 0016 and 0017 record retire with their files, their
  living substance being the hand's skills, weforge-commons' CONTRIBUTING and
  the Mayor's fragment. A second methodology is a pack beside the WeForge
  pack and changes nothing in it. A pin bump of the gascity packs moves both
  records together. Name no model, version or commit.

Each of ADRs 0004, 0005, 0007, 0009, 0010, 0016, 0017, 0018 and 0019 gains,
under its Status and after any amendment line already there, `Amended <the
date> by [ADR 0022](0022-…md): <what, in one clause>.` ADR 0019 is also
revised in place, since it is Proposed: its paragraph "The Superpowers
integration under `methodologies/superpowers/` stays as material…" says
instead that the integration is the pack beside the WeForge pack and the
material is retired (ADR 0022); nothing else in it changes. No other record
changes.

Verify: `cargo test --test links`; `head -8` of ADR 0022 shows the title, the
`Date:` line and `## Status` with `Proposed`; `grep -c "ADR 0022" docs/adr/00{04,05,07,09,10,16,17,18,19}-*.md`
counts one in each.

Commit: subject `Record that the WeForge pack names no methodology, and that a methodology's integration is a pack beside it`.

- [ ] **Step 1: write ADR 0022.**
- [ ] **Step 2: add the amendment lines and revise ADR 0019's paragraph.**
- [ ] **Step 3: run the test and the checks**; expected: pass.
- [ ] **Step 4: commit.**

##### Task 1.4: the root's documents describe a neutral pack

Blocked on Task 1.3. Blocks Task 2.1.

**Files:**
- Modify: `README.md`, `docs/roadmap.md`, `skills/README.md`, `AGENTS.md`,
  `docs/delivery.md`

**Brief:**

Bring the pack's current documents to the principle: the pack names no
methodology in its neutral parts, a city imports its methodology beside it,
and the Superpowers integration is the pack beside it in this repository (the
spec's "The pack's root", "The city" and "The Mayor's fragment"; ADR 0022).
Links to `methodologies/superpowers/README.md` stay valid throughout: the
file is replaced, not removed, by Task 2.1. Link to nothing that does not
exist yet; name the integration pack's other files in code spans.

- `README.md`: the opening says that a city imports its methodology beside
  the pack, and that the Superpowers integration, the pack
  `weforge-superpowers` at `methodologies/superpowers/`, is the one this
  repository supplies. "Working with Superpowers" becomes a section on working
  with a methodology: the city imports `superpowers` at city scope and in
  every rig, so sessions have Superpowers' skills as `superpowers.<skill>` and
  this pack's as `weforge-method.<skill>`; the loop is one path: brainstorm
  and plan as hand sessions on Superpowers' skills, each ending at a
  checkpoint, then the Mayor's convoy through the methodology's continuation
  formula, which the city's prompt names (for Superpowers,
  `superpowers-build-from-convoy`), to the pack's publish; and
  `weforge-method.ship` carries a patch a hand opens. Remove the
  "integration guide … material for adoption" paragraph. "The WeForge pack":
  `pack.toml` imports nothing; the `do-work` paragraph adds that
  `upstream.toml` records the gascity-packs commit and the digest of the file
  the copy is taken from; the rig import example shows the four imports a
  Superpowers city gives each rig (`gc`, `superpowers`, `weforge-method`,
  `weforge-superpowers`, the last two from one checkout at one commit, the
  integration's source `file://<checkout>//methodologies/superpowers`), and
  names both doctor checks. The Packages table's integration row describes
  the integration pack (the continuation and the check-path shadow, each
  staged for upstream); remove the capability-catalog paragraph.
- `docs/roadmap.md`: the opening names Superpowers as the methodology the
  city imports beside the pack. Open direction: remove "Adoption of the
  Superpowers integration"; "Further methodologies" says a methodology joins
  as a pack beside the WeForge pack. Current capabilities: the pack's bullet
  says it imports nothing; the "kept as material" bullet becomes the
  integration pack (`superpowers-build-from-convoy`, the shadow of the four
  formulas' check paths, its doctor check); the closing sentence's
  "integration guide" becomes the integration's README.
- `skills/README.md`: the sentence pointing at the integration's `ship.md`
  says instead that in a city importing Superpowers the review practice a
  project's instructions name is Superpowers' `requesting-code-review` and
  `receiving-code-review`.
- `AGENTS.md`: the Checks paragraph's second sentence says that the
  Superpowers integration is a second pack in this repository whose tests
  `nix flake check` runs; the sentence on the retired route goes.
- `docs/delivery.md`: step 3 names the `weforge-superpowers` entries
  (`[imports.weforge-superpowers]` in `pack.toml`, every
  `[rigs.imports.weforge-superpowers]` and
  `[defaults.rig.imports.weforge-superpowers]` in `city.toml`) beside
  `weforge-method`'s, moved to the same commit. A new paragraph after the
  procedure, on the gascity packs' pin: when the city's `gc`, `superpowers`
  and roles imports move to a new gascity-packs commit, re-read each copy
  both packs' `upstream.toml` list against upstream at that commit, carry
  upstream's changes into the copy, and rewrite both records' `commit` and
  `sha256` values from the pack cache with `sha256sum`, so that both name the
  new commit; the tests then pass only on a faithful copy. "Where the pack's
  formulas win" adds the integration pack's layer above the WeForge pack's
  and its check, `weforge-superpowers:formulas-win`. Leave the paragraph on
  the two proposals to Task 2.4.

None of these documents presents `superpowers-build` as a path of the
WeForge loop; where one names it, it is upstream's factory, installed as
upstream ships it (the spec's "The city", its second paragraph).

Verify: `cargo test --test links --test skills --test pack`; `grep -n
"material for adoption\|integration guide\|agent-types\|retired route"
README.md docs/roadmap.md skills/README.md AGENTS.md` prints nothing.

Commit: subject `Describe the WeForge pack as naming no methodology`.

- [ ] **Step 1: edit the five documents.**
- [ ] **Step 2: run the tests and the grep**; expected: pass, no match.
- [ ] **Step 3: commit.**

#### Part 2: the Superpowers integration pack

##### Task 2.1: the integration pack, with its check-path shadow

Blocked on Task 1.4. Blocks Task 2.2.

**Files:**
- Delete: `methodologies/superpowers/README.md`, `contract.toml`,
  `agent-types.toml`, `routes.toml`, `brainstorming.md`, `planning.md`,
  `executing.md`, `working.md`, `finishing.md`, `ship.md` (all under
  `methodologies/superpowers/`)
- Create: `methodologies/superpowers/pack.toml`,
  `methodologies/superpowers/upstream.toml`,
  `methodologies/superpowers/README.md`,
  `methodologies/superpowers/formulas/superpowers-development.formula.toml`,
  `methodologies/superpowers/formulas/superpowers-development-item.formula.toml`,
  `methodologies/superpowers/formulas/superpowers-code-review.formula.toml`,
  `methodologies/superpowers/formulas/superpowers-task-review.formula.toml`,
  `tests/superpowers_pack.rs`
- Modify: `pack.toml` (the root's), `tests/pack.rs`, `tests/upstream.rs`

**Brief:**

Replace the unloaded Superpowers material with the Superpowers integration
pack, give it the check-path shadow, and in the same commit remove the root
pack's import of Superpowers, so that no commit of the repository drops that
import before the integration pack exists (the spec's "The pack's root", "The
Superpowers integration pack": the pack, "The check-path shadow" and "The
Method's answers", and "Parts, in order"; the plan's "What the spike
settled", (a), (d), and Decisions, "The order, and why it is safe").

The root's `pack.toml` becomes exactly:

```toml
[pack]
name = "weforge-method"
schema = 2
```

and in `tests/pack.rs`, `the_pack_imports_superpowers_pinned` becomes
`the_pack_imports_nothing`, asserting that the root's `pack.toml` holds the
`[pack]` table alone. The `do-work` copy's pin is already its record's (Task
1.1).

Remove the material with `git rm` (all ten files; the material's `README.md`
is replaced below by the pack's own). The integration pack's `pack.toml` is
exactly:

```toml
[pack]
name = "weforge-superpowers"
schema = 2
```

The four copies, each made from upstream's pristine file in the pack cache
(`/var/home/pentaxis93/.gc/cache/repos/5034dcabf6b099048268c251753d206a16b0234c413a949454eae6c0ef0d4da2/superpowers/formulas/<name>.formula.toml`)
by writing a header, one empty line, and the file with every
`.gc/scripts/checks/` replaced by `../assets/scripts/checks/` (`sed
's#\.gc/scripts/checks/#../assets/scripts/checks/#'`). The header, in the
form of the root's `formulas/do-work.toml`: the Superpowers integration's
copy of the Superpowers pack's `<name>`, from gascity-packs at
`0b0d96250f661a1e4f22bd9c89227dcbe58e4adc` (`superpowers/formulas/<name>.formula.toml`);
only its check paths differ, since upstream's `.gc/scripts/checks/` names a
directory nothing creates in a rig and `../assets/scripts/checks/` resolves
to the gascity pack's scripts; brought into step with upstream's at each pin
update, and pinned by digest in `upstream.toml`. The copies are for
`superpowers-development`, `superpowers-development-item`,
`superpowers-code-review` and `superpowers-task-review`.

`upstream.toml` in the Decisions' form, `[upstream]` as the root's, four
copies, each `path = "formulas/<name>.formula.toml"`, `upstream_path =
"superpowers/formulas/<name>.formula.toml"`, `upstream_text =
".gc/scripts/checks/"`, `copy_text = "../assets/scripts/checks/"`, and the
digests: `superpowers-development`
`2db0f2bb2fa5aa015da8bf161596d5bc89fa0931e979a7a0cd3536b3685f1c83`,
`superpowers-development-item`
`245d4e140be30bb6136937220b5c7fae81dee014fad7ffa4bfe4b900dc1fbb3a`,
`superpowers-code-review`
`4c7652b72d1bb9e99d11371eb3598ccf812d46d3f294349ef7130513df61f953`,
`superpowers-task-review`
`0600103b9e1722247abd300f45b1350a5c436bfbac354130d02e105111780ed4`. Compute
each yourself from the cache with `sha256sum` and stop if one differs.

`README.md`, the pack's document, replacing the material's: what the pack is
(the Superpowers integration, bound as `weforge-superpowers` beside the
WeForge pack, `weforge-method`); what it expects beside it (the city's
`gc` and `superpowers` imports and the WeForge pack, at city scope and in
every rig, with the binding sorting above `superpowers`); what it carries
(`superpowers-build-from-convoy`, the continuation from a convoy, which the
city's prompt names; the shadow of the four formulas' check paths; its
doctor check `weforge-superpowers:formulas-win`); that each piece is staged
as an upstream contribution and retires at the pin bump that takes upstream's
fix; and how its copies are kept in step (`upstream.toml`, the pin step in
`docs/delivery.md`). Name files in code spans and link only to files that
exist (`../../docs/delivery.md`, the ADRs).

`tests/upstream.rs`: the records' list gains
`methodologies/superpowers/upstream.toml`, and a test asserts both records'
`[upstream]` tables are equal (one source, one commit). `tests/superpowers_pack.rs`,
new: `pack.toml` holds the `[pack]` table alone with that name and schema;
the pack's top-level entries are among `pack.toml`, `upstream.toml`,
`README.md`, `formulas` and `doctor`; none of the material's nine other files
(`contract.toml`, `agent-types.toml`, `routes.toml` and the six answer files)
remains, and the README carries none of the material's headings
("Qualification scenarios", "Delegation", "Contract"); in every formula of the
pack, read as TOML so that the copies' header comments do not count, no
`check.check.path` (in `[[steps]]` or `[[template]]`) begins with
`.gc/scripts/checks/`; and each copy's check paths are, in order: `superpowers-development`'s `implement`,
`superpowers-development-item`'s `implement-item` and
`superpowers-code-review`'s `{target}` template,
`../assets/scripts/checks/build-artifact-valid.sh`; the
`superpowers-code-review-loop` and `superpowers-task-review-loop` templates,
`../assets/scripts/checks/implementation-review-approved.sh`.

Verify: `cargo test --test superpowers_pack --test upstream --test pack
--test links`, clippy, fmt; `gc lint methodologies/superpowers` prints `…: ok`
(gc is on Babbie's `PATH`).

Commit: subject `Found the Superpowers integration pack in place of the material, and drop the root's Superpowers import`.

- [ ] **Step 1: write `tests/superpowers_pack.rs`, extend
      `tests/upstream.rs` and change `tests/pack.rs`**; expected: fail.
- [ ] **Step 2: remove the material and the root's import; write the
      pack's `pack.toml`, the copies, `upstream.toml` and `README.md`.**
- [ ] **Step 3: run the tests, clippy, fmt and `gc lint`**; expected: pass.
- [ ] **Step 4: commit.**

##### Task 2.2: the continuation formula

Blocked on Task 2.1. Blocks Task 2.3.

**Files:**
- Create: `methodologies/superpowers/formulas/superpowers-build-from-convoy.formula.toml`
- Modify: `tests/superpowers_pack.rs`

**Brief:**

Add `superpowers-build-from-convoy`, the cataloged continuation that runs
Superpowers' implement, review and finalize from a convoy the Mayor made, as
the Superpowers pack would write it (the spec's "The continuation formula";
the plan's "What the spike settled", (b) and (c)). It extends
`build-from-convoy-base` and overrides four steps; every other step
(`prepare-convoy`, `prepare-review`, `repair-review`, `publish`) is
inherited, so the WeForge pack's publish pointer serves it.

The file: a `description` (two short paragraphs: Superpowers' build
continuation from an implementation convoy, extending
`build-from-convoy-base` with Superpowers' development drains, its
code-review expansion and its finisher), then exactly:

```toml
formula = "superpowers-build-from-convoy"
version = 1
contract = "graph.v2"
extends = ["build-from-convoy-base"]
target_required = false

[catalog]
name = "superpowers-build-from-convoy"
description = "Continue a Superpowers build from an implementation convoy through TDD implementation, code review, finalization, and optional publish."

[metadata.gc.methodology]
allowed_drain_policies = ["separate", "same-session"]
implementation_strategy = "drain"
interaction_modes = ["interactive", "autonomous", "headless"]
review_modes = ["report", "agent", "interactive"]

[vars]
[vars.implementation_target]
description = "Superpowers task implementation role."
default = "superpowers.implementer"

[vars.implementation_formula]
description = "Superpowers implementation entry formula."
default = "superpowers-implementation"

[vars.implementation_item_formula]
description = "Superpowers single-item implementation formula."
default = "superpowers-development-item"

[vars.code_review_formula]
description = "Superpowers code-review methodology formula."
default = "superpowers-review"

[vars.review_fix_formula]
description = "Superpowers review-fix methodology formula."
default = "superpowers-fix-loop"

[[steps]]
id = "implement"
title = "Drain Superpowers development"
needs = ["prepare-convoy"]
condition = "{{drain_policy}} == separate"
metadata = { "gc.run_target" = "{{implementation_target}}" }
description_file = "../assets/workflows/superpowers-build/implement.md"

[steps.drain]
context = "separate"
formula = "superpowers-development"
member_access = "exclusive"

[[steps]]
id = "implement-same-session"
title = "Drain Superpowers development in one shared session"
needs = ["prepare-convoy"]
condition = "{{drain_policy}} == same-session"
metadata = { "gc.run_target" = "{{implementation_target}}" }
description_file = "../assets/workflows/superpowers-build/implement-same-session.md"

[steps.drain]
context = "shared"
formula = "superpowers-development-item"
on_item_failure = "skip_remaining"
member_access = "exclusive"

[steps.drain.item]
single_lane = true

[[steps]]
id = "review"
title = "Superpowers request code review"
needs = ["prepare-review"]
metadata = { "gc.run_target" = "superpowers.code-reviewer", "gc.build.artifact_schema" = "gc.build.review.v1", "gc.build.artifact_path_keys" = "gc.build.review_report_path" }
expand = "superpowers-code-review"
expand_vars = { implementation_target = "{{implementation_target}}", review_mode = "{{review_mode}}", artifact_path_keys = "gc.build.review_report_path" }
description_file = "../assets/workflows/superpowers-build/review.md"

[[steps]]
id = "finalize"
title = "Finalize continuation result"
needs = ["repair-review"]
metadata = { "gc.run_target" = "superpowers.finisher", "gc.build.artifact_schema" = "gc.build.final-report.v1", "gc.build.artifact_path_keys" = "gc.build.final_report_path" }
description_file = "../assets/workflows/build-from-review-base/finalize.md"

[steps.check]
max_attempts = 3

[steps.check.check]
mode = "exec"
path = "../assets/scripts/checks/build-artifact-valid.sh"
timeout = "5m"
```

The drains, the review block and the selector defaults are
`superpowers-build`'s at `0b0d962` re-homed on the base's anchors (the review
`needs` the base's `prepare-review` where `superpowers-build`'s needs its own
`summarize-implementation`); the separate drain keeps upstream's default on a
failed item, and only the shared drain sets `skip_remaining`, as both upstream
formulas do. `finalize` is `build-from-review-base`'s step with only its route
changed, since a step override replaces the base's step whole. The review step
carries no `[steps.check]`: an `expand` step does not, and its expansion's
terminal step holds the check. The pack ships no prompt of its own: every
`description_file` resolves to Superpowers' or gascity's.

`tests/superpowers_pack.rs` gains: the formula's scalar fields, `[catalog]`
name, the methodology table, the five vars with their defaults and nothing
else, and the four steps in order with each field above (needs, condition,
metadata, drain tables, `expand`, `expand_vars`, `description_file`, the
finalize check); no step named `prepare-convoy`, `prepare-review`,
`repair-review` or `publish`; and no `assets` directory in the pack.

Verify: `cargo test --test superpowers_pack`, clippy, fmt; `gc lint
methodologies/superpowers` prints `ok`. That it resolves in a city is part 3's
check.

Commit: subject `Add superpowers-build-from-convoy, the Superpowers continuation from a convoy`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the formula.**
- [ ] **Step 3: run the tests, clippy, fmt and `gc lint`**; expected: pass.
- [ ] **Step 4: commit.**

##### Task 2.3: the integration pack's doctor check

Blocked on Task 2.2. Blocks Task 2.4.

**Files:**
- Create: `methodologies/superpowers/doctor/formulas-win/doctor.toml`,
  `methodologies/superpowers/doctor/formulas-win/help.md`,
  `methodologies/superpowers/doctor/formulas-win/run.sh` (mode 0755),
  `tests/superpowers_doctor.rs`

**Brief:**

Add the integration pack's doctor check, registered by a city as
`weforge-superpowers:formulas-win`, which verifies in every rig that the
compiled Superpowers formulas carry the shadow's check paths and that the
continuation resolves (the spec's "Left to the builder", the doctor check;
the plan's "What the spike settled", (d)). It is the root's
`doctor/formulas-win/run.sh` in form, and self-contained: the integration
pack refers to nothing of the root pack's.

`run.sh`, `#!/bin/sh`, `set -u`: the city is `GC_CITY_PATH`; `gc --city
"$city" rig list --json` read and refused exactly as the root's check does
(exit 2 on a failed call or an output that is not one line of JSON with
`"ok":true` and a `"rigs"` array; HQ entries skipped; a rigs array whose
objects are not rig-shaped refused). For each rig: `gc --city "$city" formula
--rig "$name" show <formula> --json` for `superpowers-development`,
`superpowers-development-item`, `superpowers-code-review` and
`superpowers-task-review` must succeed, must not contain
`"gc.check_path":".gc/scripts/checks/`, and must contain
`"gc.check_path":"` followed by a path that contains `/assets/scripts/checks/`;
and `show superpowers-build-from-convoy --json` must succeed. Match the key
form only: the formulas' prose names `.gc/scripts/checks/` too. Any rig that
fails is named with the formula and why on the second line; the first line
says which rigs resolve upstream's check paths or lack the continuation, and
a line says to import `weforge-superpowers` beside `gc`, `superpowers` and
`weforge-method` in each rig and in `[defaults.rig.imports]`, binding name
sorting above `superpowers`, then `gc import install`, pointing at
`docs/delivery.md`; exit 2. Otherwise the one line `the Superpowers
integration's formulas win in every rig (<n> rigs)`, exit 0. `doctor.toml`:
`description = "The Superpowers integration's formulas win in every rig"`.
`help.md`, in the form of the root's: why a rig needs the import and what the
check reads.

`tests/superpowers_doctor.rs`, in the form of `tests/doctor.rs` (the
`support::Harness` with the test double linked as `gc` in answers mode, the
real `rig list` shape gc 1.5.1 prints, an HQ entry the check never asks
about): every rig compiling the shadow and the continuation is `ok` with the
count; a rig whose `superpowers-code-review` holds the `.gc` key fails, naming
the rig and the formula and not the passing rig; a description that names
`.gc/scripts/checks/` only in prose passes; a rig where `show
superpowers-build-from-convoy` exits 1 fails naming it; unrecognized and
failed `rig list` outputs exit 2; an HQ-only city is `ok` with 0 rigs;
`doctor.toml` has a description.

Verify: `cargo test --test superpowers_doctor --test doctor`, clippy, fmt;
`gc lint methodologies/superpowers` prints `ok`.

Commit: subject `Check in every rig that the Superpowers integration's formulas win`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the check, its help and its declaration.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

##### Task 2.4: the prepared contributions

Blocked on Task 2.3 (the convoy's last).

**Files:**
- Create: `docs/upstream/README.md`,
  `docs/upstream/superpowers-build-from-convoy.md`,
  `docs/upstream/superpowers-check-paths.md`
- Modify: `docs/delivery.md`, `methodologies/superpowers/README.md`

**Brief:**

Write the directory of prepared upstream contributions, with the documents of
the two this change stages and the entries of the two older proposals (the
spec's "Prepared contributions"; the arc's convention "Upstream is prepared,
never filed"). Nothing is filed; the operator files by hand. The cold review
each document needs is not this task's: a session that wrote none of it reads
it after the merge (Task 3.3), and the entry's state then says so.

`docs/upstream/README.md`: what the directory holds (one document per
contribution, in the arc's form: the failure reproduced on upstream's own
test scaffolding, the smallest fix as a patch in upstream's style, and the
issue's or pull request's text, reviewed by a cold session; where the pack
carries a copy, the copy is the patch, and the pin bump that takes upstream's
fix retires it); the filing rule (by the operator's hand, patches before
issues, one open contribution per upstream project at a time, the next
waiting on the first's response); and the entries in the proposed filing
order, each with its upstream project and state:

1. Superpowers: a continuation from a convoy, `superpowers-build-from-convoy`
   (gascity-packs; document written, awaiting its cold review).
2. Superpowers: check paths that resolve to the gascity pack's scripts
   (gascity-packs; document written, awaiting its cold review).
3. gascity: list `build-from-review-base`'s publish step as a stable override
   point (gascity-packs; awaiting its document).
4. Document the order of a rig's formula layers and what a rig's roles import
   carries (gascity-packs and Gas City; awaiting its document).

`superpowers-build-from-convoy.md`: the gap (upstream's README tells
methodology packs to extend the matching `build-from-*-base`, and no pack at
`0b0d962` or at `2a3b142` does, so a Superpowers city that continues from a
convoy drains `do-work` and reviews with `review`); the reproduction on
upstream's scaffolding (the compiled `build-from-convoy` in a city importing
`superpowers`, and a test in the form of
`gascity/tests/test_derived_pack_compatibility.py` asserting that the
Superpowers pack ships a cataloged `build-from-convoy-base` child whose drains
name its own item formulas and whose review expands its own code review,
which fails on upstream today and passes with the patch; the other three
methodology packs lack the same entry and are named as follow-ups, not
tested here); the patch (the
integration pack's `formulas/superpowers-build-from-convoy.formula.toml`
added to `superpowers/formulas/`, with the README's stage map and the
ledger's rows that name it); and the pull request's text. Note the review
seam the spike found and that the base's carrier is already written by the
expansion.

`superpowers-check-paths.md`: the failure (the Superpowers formulas gate on
`.gc/scripts/checks/<script>`, relative to the step's work directory, which
nothing creates in a rig, while gascity's formulas use
`../assets/scripts/checks/<script>`; upstream's inference gate copies the
scripts into `<rig>/.gc/scripts/` before it runs, which is why its CI passes);
the reproduction (a derived-pack test that requires the pack-relative path,
failing on every `.gc/scripts/checks/` in `superpowers/formulas/`); the patch
(the substitution in every Superpowers formula and in the prose of the
prompts that name the path, of which the integration pack's four copies are
the part the continuation reaches); and the pull request's text.

`docs/delivery.md`: the paragraph "Two things are to be proposed to
gascity-packs: …" becomes a pointer to `docs/upstream/` and its entries.
`methodologies/superpowers/README.md`: the sentence on staging links to
`../../docs/upstream/README.md`.

Verify: `cargo test --test links`; `grep -n "to be proposed"
docs/delivery.md` prints nothing.

Commit: subject `Prepare the Superpowers integration's two upstream contributions, and list the older proposals`.

- [ ] **Step 1: write the three documents.**
- [ ] **Step 2: edit the two pointers.**
- [ ] **Step 3: run the test and the grep**; expected: pass, no match.
- [ ] **Step 4: commit.**

### Part 3: weforge, the city

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, public, default branch
`main`, the city's own repository, not a rig. Checkout
`/var/home/pentaxis93/cities/weforge`, which stays on `main` since the
supervisor runs the city from it; worktrees under
`/var/mnt/worktrees/cities/weforge`. Branch `superpowers-integration`. Waits on
parts 1 and 2's merge. Worked by the Mayor's own hand, under the arc's
convention that the pin follows the pack. The Mayor creates the part's bead in
the city's scope, a child of the change's epic, labelled `member:weforge`,
with Tasks 3.1 to 3.3 beneath it, all labelled `by-hand`, 3.2 blocked on 3.1.

#### Task 3.1: the imports, the pin, the patches and the prompt's line, in one commit

The pin and the imports land in one commit, so that no state of the city's
`main` has the neutral pack without the city's own Superpowers import; the
seven patches go in the same commit, since a patch for an agent that is gone
fails the city's config (Review Focus 1); and the prompt's line goes with the
pin that brings the fragment reading it.

- [ ] **Step 1: record before.** In the running checkout, note on this task
      the output's last lines of `gc --city /var/home/pentaxis93/cities/weforge
      doctor` (the counts of passed, warned and failed checks), and save `gc
      agent list` to `/var/mnt/scratch/superpowers-integration/agents-before.txt`.
- [ ] **Step 2: the pack's imports.** In `pack.toml`, after `[imports.gc]`:

      ```toml
      [imports.superpowers]
      source = "https://github.com/gastownhall/gascity-packs/tree/main/superpowers"
      version = "sha:0b0d96250f661a1e4f22bd9c89227dcbe58e4adc"
      ```

      and `[imports.weforge-method]`'s version to `sha:<parts 1 and 2's
      merged commit, 40 hex>`, followed by:

      ```toml
      [imports.weforge-superpowers]
      source = "file:///var/home/pentaxis93/src/weforge-method//methodologies/superpowers"
      version = "sha:<the same merged commit>"
      ```
- [ ] **Step 3: the rigs' imports.** In `city.toml`, under
      `[defaults.rig.imports]` and in each of the four `[[rigs]]`
      (weforge-commons, weforge-method, weforge-infra, weforge-explorer), the
      four entries in this order, `gc` unchanged:

      ```toml
      [rigs.imports.superpowers]
      source = "https://github.com/gastownhall/gascity-packs/tree/main/superpowers"
      version = "sha:0b0d96250f661a1e4f22bd9c89227dcbe58e4adc"
      [rigs.imports.weforge-method]
      source = "file:///var/home/pentaxis93/src/weforge-method"
      version = "sha:<merged commit>"
      [rigs.imports.weforge-superpowers]
      source = "file:///var/home/pentaxis93/src/weforge-method//methodologies/superpowers"
      version = "sha:<merged commit>"
      ```

      (under `[defaults.rig.imports]` the tables are
      `[defaults.rig.imports.<binding>]`). weforge-commons' existing
      `superpowers` entry stays and its two comment lines on
      `weforge-method.<role>` go. `grep -c "weforge-superpowers" city.toml`
      counts five tables.
- [ ] **Step 4: the seven patches.** Remove from `city.toml` the
      `[[patches.agent]]` blocks naming `weforge-method.implementer`,
      `weforge-method.finisher`, `weforge-method.review-fixer`,
      `weforge-method.code-reviewer`, `weforge-method.code-quality-reviewer`,
      `weforge-method.plan-reviewer` and `weforge-method.spec-reviewer`; the
      `superpowers.*` and `gc.*` patches stay as they are. `grep -n
      'name = "weforge-method\.' city.toml` prints nothing.
- [ ] **Step 5: the prompt's line.** In `agents/mayor/prompt.template.md`,
      section "This city", after the sentence "Its scope is the `wf`
      database, prefix `wf`.", the sentence: "Its methodology's continuation
      formula is `superpowers-build-from-convoy`."
- [ ] **Step 6: install and check.** `gc import install`; then, each passing
      before the next: `gc config show >/dev/null` exits 0; `gc lint .`
      prints `ok`; `gc doctor --check weforge-method:formulas-win` and `gc
      doctor --check weforge-superpowers:formulas-win` pass for four rigs; for
      each rig, `gc agent list` shows the nine `superpowers.*` roles under
      `<rig>/` and no `<rig>/weforge-method.` but `hand`; and for each rig `gc
      formula --rig <rig> show superpowers-build-from-convoy --json` holds the
      step `superpowers-build-from-convoy.implement` with
      `gc.drain_formula` `superpowers-development`, the step
      `superpowers-build-from-convoy.review.superpowers-code-review-loop` with
      a `gc.check_path` under `gascity/assets/scripts/checks/`, the step
      `superpowers-build-from-convoy.finalize` routed to `superpowers.finisher`,
      and `gc formula --rig <rig> show superpowers-development --json`'s
      `prepare-worktree` naming a resolved prompt file ending
      `assets/workflows/do-work/prepare-stacked-worktree.md` in the WeForge
      pack's cache. The `jq` forms: `jq -r '.steps[] | select(.id ==
      "superpowers-build-from-convoy.implement") | .metadata["gc.drain_formula"]'`,
      `jq -r '.steps[] | select(.id | endswith("superpowers-code-review-loop"))
      | .metadata["gc.check_path"]'`, `jq -r '.steps[] | select(.id ==
      "superpowers-build-from-convoy.finalize") | .metadata["gc.run_target"]'`
      and `jq -r '.steps[] | select(.id | endswith("prepare-worktree")) |
      .description' | grep 'Resolved prompt file'`. Save the four rigs'
      outputs under `/var/mnt/scratch/superpowers-integration/city/`. If any
      check fails: `git checkout pack.toml city.toml packs.lock
      agents/mayor/prompt.template.md`, `gc import install`, and brief what
      failed.
- [ ] **Step 7: commit and merge.** `git -C /var/home/pentaxis93/cities/weforge
      worktree add --no-track -b superpowers-integration
      /var/mnt/worktrees/cities/weforge/superpowers-integration main`; copy
      `pack.toml`, `city.toml`, `packs.lock` and
      `agents/mayor/prompt.template.md` into it; commit there, subject `Import
      Superpowers and its integration in every scope, and move the WeForge
      pack's pin to <short commit>`; `git branch -vv` shows the branch
      tracking nothing; `git push -o no-sync rad
      superpowers-integration:refs/heads/superpowers-integration`; open the
      patch and merge it as Babbie with `weforge-method.radicle`'s merge form.
      In the running checkout restore the four tracked files (`git checkout`
      them), `git pull --ff-only`, and `git status --short` shows nothing.
      Remove the worktree.
- [ ] **Step 8: reload and read.** `gc reload` (the supervisor may already
      have reloaded; `gc reload` saying no changes is not a failure); the
      Mayor hands off (`gc handoff "HANDOFF: superpowers-integration part 3,
      pin moved" "<where the change stands>"`), and the next session's
      briefing reads the stores, its prompt now carrying the continuation's
      line and its fragment the `--on <continuation>` sling. Then `gc doctor`
      again: no check fails (warnings may stand), and none fails that passed in
      Step 1 (Left to the Mayor, `gc doctor` passing). Record the commit, the time
      and these results in this task's close.

#### Task 3.2: the hand copies in weforge-commons removed

Blocked on Task 3.1; `by-hand`.

- [ ] **Step 1: the shadow wins there.** `gc doctor --check
      weforge-superpowers:formulas-win` passed in Task 3.1, weforge-commons
      among the rigs.
- [ ] **Step 2: remove.** `rm -r /var/home/pentaxis93/src/weforge-commons/.gc/scripts`
      (the four check scripts, the validator link and its `__pycache__`, all
      untracked under the ignored `.gc/`); `git -C
      /var/home/pentaxis93/src/weforge-commons status --short` prints what it
      printed before.
- [ ] **Step 3: check again.** Both `formulas-win` checks pass; close the task
      with the time and the two results.

#### Task 3.3: the cold review of the two prepared contributions

Blocked on parts 1 and 2's merge; `by-hand`; may run beside Tasks 3.1 and
3.2. The arc's convention has each prepared contribution reviewed by a cold
session before the operator reads it.

- [ ] **Step 1: the review.** A fresh read-only session that has read none of
      this change, as this plan's own review ran: `codex exec -m gpt-6.1-sol
      -c model_reasoning_effort=medium -s read-only -C
      /var/home/pentaxis93/src/weforge-method -o
      /var/mnt/scratch/superpowers-integration/upstream-review.md "<the
      question>" < /dev/null` (standard input closed, or it waits on it),
      given the paths of `docs/upstream/README.md`, its two documents, the
      integration pack's four copies and its continuation, and gascity-packs
      at `0b0d962` in the pack cache, and asked whether each document
      reproduces its failure on upstream's own scaffolding, whether its patch
      is the smallest in upstream's style and matches the pack's copy, and
      whether its pull request's text is fit to file.
- [ ] **Step 2: the round.** If it asks for changes, a hand the Mayor starts
      in weforge-method (`gc weforge-method hand weforge-method
      superpowers-integration-upstream --no-attach`, charged by mail) applies
      what is right, sets each entry's state in `docs/upstream/README.md` to
      reviewed, and carries the patch to its merge with `weforge-method.ship`;
      if it approves, the same hand sets the two states alone. Record the
      verdict, the patch and its merge in this task's close.

### Part 4: the drill

After part 3, the Mayor slings one real part through the new continuation:
the drill's part in weforge-method, three chained tasks, merged through the
pack's publish with no hand between the sling and the part's close, on the
baselines' models, and measured per task.

#### The drill's part

**The candidates.** No rig holds a ready part of two or more tasks; the
store's ready work for repositories that are rigs, other than
weforge-commons, is single beads. Of them:

- **"weforge-method: rust-shop's deferred review findings"** (city scope,
  `member:weforge-method`, P2): concrete Rust and documentation fixes the
  rust-shop reviews deferred, which divide into three chained tasks. Picked:
  it is real code work in the rig, language and check (`nix flake check`) of
  the `do-work` baseline, the Mayor's channel's part 1a, so the comparison
  holds as much as two parts can; it needs no design decision; and its build
  inputs derive from the bead's text and the code it names, so they are
  written with this plan (`docs/superpowers/builds/superpowers-integration-drill/`).
  Its programs' changes reach Babbie by the delivery procedure after the
  merge; the drill ends at the part's close.
- "weforge-infra: rust-shop's deferred review findings" (city scope, P2):
  small fixes in the private repository, two tasks; its build inputs need a
  planning hand in weforge-infra's worktree, since this session reads nothing
  of that repository. The fallback for the re-run rule (Left to the Mayor).
- "The watchdog takes a store timeout in gc mail inbox for an unhealthy
  city…" (weforge-method, P2): real and valuable, but its bead asks for a
  decision on what the probe means, which a plan cannot derive.
- "weforge-method hand: the worktree path it prints goes through the rig's
  worktrees symlink…" (P3): one task, which the spec leaves for the Mayor to
  sling as maintenance.

**The part.** Repository weforge-method, rig `weforge-method`, branch
`superpowers-integration` (this plan's). An epic in weforge-method's scope,
"weforge-method: rust-shop's deferred review findings (superpowers-integration
drill)", labelled `superpowers-integration` and `member:weforge-method`, with
three tasks in one chain. Artifact root
`docs/superpowers/builds/superpowers-integration-drill/`. Its merge closes the
city's task of that title, which the Mayor closes with the merge in the
reason. Its tasks are built by the continuation, so each brief states the
behavior and its test; the Superpowers lane writes the failing test first.

##### Task D.1: the forge reads Radicle's output strictly

Blocks Task D.2.

**Files:**
- Modify: `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`

**Brief:**

Two of rust-shop's deferred review findings in the forge, `weforge-forge`.
First, `src/forge.rs`'s patch state reads Radicle's `timeline` and skips an
entry that is not a string (`continue`), where the Python it replaced raised:
a malformed `rad` output fails open. Make a timeline entry that is not a
string fail the read with an error naming the patch's `timeline` and the
entry's position, as the other malformed fields already fail ("'timeline' is
not a list"); an entry that is a string naming no revision is still skipped,
as Radicle's own `latest()` does. Second, the forge's JSON printer
(`PythonStyle` in `src/bin/forge.rs`) writes DEL (U+007F) raw, while
Python's `json.dumps` with `ensure_ascii` writes `\u007f`; write it as
`\u007f`. Tests in `tests/forge.rs`, in its style: a timeline holding a
number or an object fails the state read with that error; a timeline whose
string entries name no revision by the author still reports that; a string
holding DEL prints `\u007f`, and other ASCII prints as before.

Verify: `cargo test --test forge`, `cargo clippy --all-targets -- -D
warnings`, `cargo fmt --check`, with
`CARGO_TARGET_DIR=/var/mnt/scratch/superpowers-integration/target`.

Commit: subject `Fail the forge's patch read on a timeline entry that is not a string, and escape DEL as Python did`.

##### Task D.2: the bridge keeps a child's output when it is cut short

Blocked on Task D.1. Blocks Task D.3.

**Files:**
- Modify: `src/bridge.rs`, `src/process.rs`, `tests/bridge.rs`

**Brief:**

Two of rust-shop's deferred review findings in the bridge, `weforge-bridge`.
First, the bridge runs a scope's sync through `process::run`, which buffers
the child's output and prints it only when the child exits, so when the
order's timeout kills the bridge the output is lost. Pass the child's
standard output and standard error through to the bridge's own as they
arrive, while still collecting them for the bridge's records and its error
fingerprint, so that a run cut short has printed what the child had printed;
add the function to `src/process.rs` beside `run` and `run_bounded`, std only,
with an explicit environment as every child of the pack is started. Second,
the comment in `src/bridge.rs` on a null `hq` ("as `not None` was for the
Python") says why in terms of the retired Python; say what the code does
instead. Tests in `tests/bridge.rs`, in its style, against the test double:
with a scope whose sync prints a line and then sleeps, the test kills the
bridge while the child sleeps, and the line is in what the bridge had already
printed; the existing scenarios keep their meaning and their records.

Verify: `cargo test --test bridge --test bridge_dolt --test order`, clippy,
fmt.

Commit: subject `Stream the bridge's child output, so that a run cut short keeps it`.

##### Task D.3: the package, its check and its documents

Blocked on Task D.2 (the convoy's last).

**Files:**
- Modify: `flake.nix`, `README.md`, `skills/README.md`, `docs/delivery.md`,
  `skills/*/SKILL.md` (wrapping only), `tests/pack.rs` or a new test of the
  flake's text if one is needed

**Brief:**

The rest of rust-shop's deferred review findings for weforge-method. In
`flake.nix`, the package `weforge-method` runs the whole test suite, store
tests included, every time Babbie rebuilds it: build the package without its
tests and let `checks.programs` be the same package with its tests on, so
that `nix flake check` runs them exactly as now; and give the package
`meta.mainProgram = "weforge-forge"`, the program every forge operation goes
through. In the documents: `README.md` says where the programs are installed
as standing truth, without dating it by a deploy; `skills/README.md`'s
"Install" sentence is rewritten as plain sentences; `docs/delivery.md`'s step
3 says once where `gc import install` runs; and the skills' `SKILL.md` files
wrap their long prose lines, changing no word. A test pins what can be
pinned: the flake's package has its tests off and its check on, and names
`meta.mainProgram`.

Verify: `cargo test --test pack --test links --test skills`, clippy, fmt;
then `nix flake check`, detached with its log under
`/var/mnt/scratch/superpowers-integration/`, ending in success.

Commit: subject `Build the package without its tests, run them in the check, and tidy the documents the rust-shop review noted`.

#### Task 4.1: the roles on the baselines' models

`by-hand`, a commit to the city's `main` by the Mayor, as Task 3.1's Step 7
commits (worktree, patch, merge as Babbie, pull). Both baselines are Claude
runs: in the city's config of 2026-11-07, `gc.run-operator`, `gc.publisher`
and the implementation roles ran `claude-sonnet-5-5` at effort high, and the
reviewers, unpatched, ran the city's default, `claude-opus-5-5` at effort
high. In `city.toml`, each of these `[[patches.agent]]` blocks (`rig = "*"`)
becomes `provider = "claude"` with these `option_defaults`:

| Role | `option_defaults` for the drill |
| --- | --- |
| `superpowers.implementer`, `superpowers.finisher`, `superpowers.review-fixer` | `{ model = "claude-sonnet-5-5", effort = "high" }` |
| `superpowers.code-reviewer`, `superpowers.code-quality-reviewer`, `superpowers.spec-reviewer`, `superpowers.plan-reviewer` | `{ model = "claude-opus-5-5", effort = "high" }` |
| `gc.run-operator`, `gc.publisher` | `{ model = "claude-sonnet-5-5", effort = "high" }` |

The spec names the `superpowers.*` patches; `gc.run-operator` (the
continuation's control, setup, repair and finalize lanes' operator, and the
publish helper's preflight) and `gc.publisher` (publish) are on the path too
and ran Sonnet 5.5 in both baselines, so the operator's rule of one model
across a comparison sets them the same way. `superpowers.review-fixer` and
`superpowers.plan-reviewer` are not on the path and are set as the spec says.
`superpowers.brainstorming` and `superpowers.writing-plans` have no patch and
run the city's default. Commit subject `Run the Superpowers roles and the
operator and publisher on the baselines' Claude models for the
superpowers-integration drill`. After the merge, `gc config show` exits 0 and
shows those providers and models for `weforge-method/superpowers.implementer`
and `weforge-method/superpowers.code-reviewer`; no build is running, so the
sessions that drain on the config's change carry no work.

#### Task 4.2: the sling

Blocked on Task 4.1, and on the drill's build inputs on weforge-method's
`main` (this plan's branch merged). The convoy holds Tasks D.1, D.2 and D.3
in order, in weforge-method's scope, with the fragment's forms:

```sh
gc --city <city> convoy --rig weforge-method create --json superpowers-integration <D.1>
gc --city <city> convoy --rig weforge-method add <convoy> <D.2>
gc --city <city> convoy --rig weforge-method add <convoy> <D.3>
gc --city <city> sling weforge-method/gc.run-operator <convoy> --on superpowers-build-from-convoy \
  --var artifact_root=docs/superpowers/builds/superpowers-integration-drill/ \
  --var requirements_path=docs/superpowers/builds/superpowers-integration-drill/requirements.md \
  --var plan_path=docs/superpowers/builds/superpowers-integration-drill/implementation-plan.md \
  --var decomposition_path=docs/superpowers/builds/superpowers-integration-drill/tasks.md \
  --var interaction_mode=autonomous \
  --var push=true \
  --var open_pr=true
```

`<city>` is `/var/home/pentaxis93/cities/weforge`; the inherited
`drain_policy=separate` and `review_mode=agent` stand, as upstream ships them.
Record the sling's time (UTC, to the second) on the drill's part.

#### Task 4.3: what the Mayor watches, and where

The Mayor touches nothing of the run between the sling and the part's close:
no nudge, no edit, no close, no restart. It reads, at each briefing and when
mail arrives:

- the workflow root and its steps: `gc bd --city <city> --rig weforge-method
  list --label superpowers-integration` and the root's `gc.build.*` metadata
  (`gc bd … show <root> --json`): `gc.build.code_review_status`,
  `gc.build.review_report_path`, `gc.build.repair_status`,
  `gc.build.final_report_path`, `gc.build.publish_status`;
- the drain's manifest on its drain bead (`gc.drain_manifest.v1`), each item
  root's state, and in each item its TDD lane and task-review loop;
- `gc session list` for the rig's `superpowers.*`, `gc.run-operator` and
  `gc.publisher` sessions, and the Mayor's mail;
- the artifact root in the rig's checkout, where the review reports land.

Two findings already filed under parking and recovery can meet the run: the
dispatcher routing an item's workflow root to an implementation worker (on
the `do-work` path it failed a drain twice although the item had passed; the
pilot saw the same root held harmlessly by `superpowers.implementer`), and the
reconciler losing a session created after a supervisor restart. A failure is
recorded where it shows (the step, the bead's reason, the time), not repaired.

The seam the spike left to the drill: `repair-review` closes with
`gc.build.repair_status=not_needed` after the expansion's approval, and
`finalize` closes `pass`. If `repair-review` cannot read the verdict, that is
a finding of this change, and the change stays open (Completion).

#### Task 4.4: the measurement

When the part closes, from the rig's store and gc's usage log, read only:

```sh
gc bd --city <city> --rig weforge-method list --all --json -n 0 > /var/mnt/scratch/superpowers-integration/drill/beads.json
cp /var/home/pentaxis93/cities/weforge/.gc/usage.jsonl /var/mnt/scratch/superpowers-integration/drill/usage.jsonl
```

The queries, which `/var/mnt/scratch/superpowers-integration/measure.py`
implements and the spike checked on a past build:

- **The run's beads.** The build root is the `gc.kind=workflow` bead with
  `gc.step_id=superpowers-build-from-convoy` created at the sling; its steps
  are the beads with `gc.root_bead_id` equal to it. The drain bead
  (`gc.kind=drain`) lists each task's item root in `gc.drain_manifest.v1`;
  an item's beads are those with `gc.root_bead_id` equal to the item root.
  The publish helper's beads are those of the root named by the build root's
  `weforge.publish.helper_root`.
- **The claims.** A claim is a session's work on a bead: each bead's
  `gc.session_id` and `gc.claimed_at` with its `closed_at`, and, since a
  retried bead keeps only its last claim, every `execution.step_started`
  event of the run's beads in gc's events log (`subject` the bead, its
  `session_id` and `ts`), up to the next start on that bead or its close.
  Every attempt counts: a review loop's iteration beads and their children are
  beads of their own, each with its claims.
- **Tokens, each row once.** Each usage row (keyed by its
  `idempotency_key`) of a session that holds a claim of the run is given to
  the one claim whose window holds its `at` and began last; rows of those
  sessions between the sling and the merge that fall in no window are the
  run's unattributed tokens. The attributed and unattributed sums equal the
  sessions' total over that interval, which is checked and recorded.
- **Per task, split.** Strip the item formula's name (`gc.formula_name` on
  the item root) from each `gc.step_id`. The TDD lane is `prepare-worktree`
  through `verify-test-passes`; the task review with its fix hops is
  `task-review` and every step under it, through `close-source-anchor`
  (including `record-item-result`). For each: beads created (the count),
  wall-clock (the earliest claim to the latest `closed_at`), session hops (the
  sequence of sessions over its claims in time, counting changes, and the
  number of distinct sessions), and output and cache-read tokens (the rows
  given to its claims). A task's wall-clock from worktree to close is
  `prepare-worktree`'s first claim to `close-source-anchor`'s close.
- **Per run.** Strip `superpowers-build-from-convoy.` from the build root's
  step ids. The convoy review is `review` and every step whose id begins
  `review.` (the setup, each loop iteration and its lanes, the terminal step),
  then `repair-review`, `finalize`, and the publish helper's root and steps,
  each apart from the drain; and sling to merge, from the sling's time to the
  close of the helper's merge step (`weforge.forge.merge.merged_commit`).
- **Findings per review lane.** For each task: the spec-compliance and
  code-quality lanes' verdicts (`code_review.spec_verdict`,
  `code_review.quality_verdict`) per attempt and their reports'
  `## Findings`, sorted by hand into required and advisory; for the convoy:
  `code_review.review_verdict` and `code_review.gap_verdict` per attempt and
  the implementation review and gap-analysis reports under the artifact root.

Where they fall short (spike (f)): tokens per step are attributed by session
and window, not logged, and a session working two beads at once splits its
rows by the latest claim; a finding's weight is the report's prose. Record
these, and the unattributed share, beside the figures. The script was checked
on a `do-work` build only; run it first on the drill's beads with `--check`,
which prints every claim and step id it classed, and correct the classes
before trusting a figure.

#### Task 4.5: the Codex pins restored

After the part's close and the measurement's capture, a commit to the city's
`main` in Task 4.1's form restoring each of the nine blocks to what it was
before Task 4.1 (`provider = "codex"`, `gpt-6.1-sol`, effort `high` for the
implementation roles, `gc.run-operator` and `gc.publisher`; `medium` for the
reviewers), subject `Return the Superpowers roles and the operator and
publisher to Codex Sol after the superpowers-integration drill`. A drill that
parks leaves the Claude pins in place until it resolves.

#### Task 4.6: the record and the close

- **The re-run rule.** A drill that fails on one of the two findings named in
  Task 4.3, and not on this change's work, is re-run once on another part
  (the fallback candidate above, its build inputs planned first). If it fails
  the same way twice, the change closes on the measurement it has, with the
  failure recorded as the arc's evidence, and parking and recovery takes that
  finding first. The condition that no hand touches the run holds for the run
  that counts.
- **The record.** In a worktree of the weforge repository on branch
  `superpowers-integration` (from `main`, `--no-track`), evidence section 4,
  `## 4. The Superpowers integration`, in the form of sections 1 to 3: closed
  date, home, spec, plan and record (ADR 0022); what was decided; what ran (the
  parts, path, merge, sling to merge); the drill with its per-task table (TDD
  lane and task review apart: tokens, wall-clock, beads, hops, findings) and
  the run's (review, finalize, publish), against the pilot's second run (74 to
  111 minutes and about 25 beads a task, 4.6M output tokens for six tasks) and
  the `do-work` part 1a of the Mayor's channel (five tasks, 147 minutes from
  sling to merge); where the measurement falls short; what was left in the rigs
  and removed; friction; what was settled. Commit `Record the Superpowers
  integration in the city upgrade's evidence`, push with the full refspec,
  merge as Babbie, pull `main` in the checkout.
- **The close.** Remove the item worktrees, merged branches and reports the
  builds left, archiving reports under
  `/var/mnt/scratch/archive/superpowers-integration/`; close the three
  findings this change takes with their merges; close the city's task of the
  drill part's title with its merge; close the build bead when every part
  labelled `superpowers-integration` is closed in every scope; check the
  completion condition below against the evidence and close the epic with the
  evidence's path in the reason, recommending the Mayor change as the next.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1 and 2, weforge-method | this plan's branch merged: the spec's approval, this plan, `docs/superpowers/builds/superpowers-integration/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/superpowers-integration/` |
| 4, the drill, weforge-method | parts 1 and 2 merged and Task 3.1 closed (the continuation resolves in the rig); `docs/superpowers/builds/superpowers-integration-drill/{requirements,implementation-plan,tasks}.md` (merged with this plan); Task 4.1 merged | `docs/superpowers/builds/superpowers-integration-drill/` |

Parts 1 and 2 are slung with the fragment as it is today, `--on
build-from-convoy`, the seven `--var`s and the inherited
`drain_policy=separate`; the convoy holds Tasks 1.1 to 2.4 in plan order. The
drill is slung with the fragment as this change leaves it, `--on
superpowers-build-from-convoy` (Task 4.2).

## The beads, before the merge

The planning session creates both rig parts and their tasks before the Mayor
merges this branch, so that each root's `tasks.md` names its beads on `main`
when the Mayor slings, as the Mayor's channel's plan did: in weforge-method's
scope, with the fragment's command forms, each part an epic labelled
`superpowers-integration` and `member:weforge-method` at P1 with no parent,
each task a child with `--no-inherit-labels -l superpowers-integration -p 1`
and its brief from this plan as its description, and `bd dep add <later>
<earlier>` in plan order. The two parts share the rig and the slug but not a
root, and no edge joins them: the Mayor holds the drill until part 3 closes.
The city's scope is the Mayor's: part 3 and its tasks are created by the
Mayor, as its section says. The change's build bead already exists.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 and 2 | this plan approved and its branch merged |
| 3 | parts 1 and 2 merged; Task 3.2 on Task 3.1; Task 3.3 on the merge alone |
| 4 | Task 3.1 closed; Task 4.1 merged; Tasks 4.2 to 4.6 in order |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| `gc agent list` shows `superpowers.*` roles and no `weforge-method.<role>` in every rig; `gc lint .`, `gc doctor` and `formulas-win` pass | Task 3.1's Steps 6 and 8, in its close: the per-rig agent lists, `gc config show`, `gc lint .`, both `formulas-win` checks, `gc doctor` against Step 1 |
| the continuation resolves in every rig with Superpowers' drain, review and finalize and the pack's stacked `prepare-worktree` | Task 3.1's Step 6: the four rigs' compiled outputs and their four assertions |
| the drill's part merged through the pack's publish with no hand between the sling and the part's close, and its per-task measurement is in the arc's evidence beside the pilot's run and the `do-work` part | the drill part's close with its merge; Task 4.4's figures; evidence section 4 (Task 4.6) |
| the two staged contributions and the two older proposals are documented under `docs/upstream/`, and delivery.md points at them | Task 2.4, in the part's merge; Task 3.3's cold review and its states |
| the material under `methodologies/superpowers/` is gone and the integration pack stands in its place | Task 2.1, in the part's merge; `tests/superpowers_pack.rs` |
| ADR 0022 is in the series, and the arc record's revision is on weforge's `main` | Task 1.3, in the part's merge; the revision is already on weforge's `main`, merged with the spec's approval on 2026-11-08 |
| a run that needed a hand, or whose roles did not resolve in the rig, is a finding and the change stays open, within the re-run rule | Task 4.6's re-run rule; the drill's close |

## Left to the builder

Within the spec and the decisions above:

- The tests' internals and helper names (Tasks 1.1, 2.1 to 2.3), within the
  repository's Rust test conventions; the doctor script's internals within
  Task 2.3's contract.
- The continuation's `description` wording (Task 2.2) and the copies' header
  prose (Task 2.1), within the duties given.
- The documents' and ADR 0022's prose, given their titles, decisions and
  consequences (Tasks 1.3, 1.4, 2.4), and the integration README's (Task 2.1).
- The upstream documents' exact text and their tests' code, within the arc's
  form (Task 2.4).
- In the drill's part, the forge's error text, the streaming function's
  shape and the flake's expression of "tests off, check on" (Tasks D.1 to
  D.3).

## Left to the Mayor

Points the spec cannot be planned around as written, planned around here:

- **The review seam cannot be closed where the spec puts it, and needs no
  closing.** An `expand` step's prompt and route are replaced by its
  expansion's terminal template (spike (b), (c)), so the continuation's review
  step prompt cannot carry a lane. Upstream's expansion already records the
  base's carrier on the root, the review report at
  `gc.build.review_report_path` with its `status`, and the base names no
  other. The plan adds no lane; the drill proves the seam (Task 4.3). If it
  fails, the smallest repair is a minimal copy of the expansion's terminal
  prompt under the integration pack, which shadows it for `superpowers-build`
  too; that is a decision for then, on evidence.
- **One convoy of eight tasks.** That is longer than the city's longest
  convoy so far (five). The spec's one-patch rule cannot be kept across two
  builds with the pack's publish as it stands, since each build proposes and
  merges its own tasks' commits, so the plan does not split it. If the Mayor
  judges it too long, the split that keeps one patch would need publish to
  leave the first build's commits unmerged for the second to carry, which is
  parking and recovery's ground; the plan recommends one convoy. The tasks
  are mostly documents and small files.
- **`gc doctor` passing.** The spec's condition is that `gc doctor` passes,
  which the plan reads as no check failing; warnings do not fail it. Task 3.1
  records the result before its commit (Step 1) and after it (Step 8). If a
  check already failed before Step 1 for a reason this change does not own
  (the store holds such findings, for the beads role and the formula
  requirements), the condition is not met by this change alone: the Mayor
  names the failing check and its finding in the close and decides whether
  the change closes on it or waits for its fix. A check that fails after
  Step 8 and passed before is this change's, and Task 3.1 restores.
- **The drill's pins beyond the spec's.** `gc.run-operator` and
  `gc.publisher` are set to the baselines' Sonnet 5.5 for the drill beside
  the `superpowers.*` roles the spec names (Decisions; Task 4.1), by the
  operator's rule that a comparison runs on one model. If the Mayor prefers
  the spec's patches alone, Task 4.1 leaves those two on Codex, and the
  measurement then says that the operator and publisher lanes ran another
  provider, whose calls the usage log does not hold.
- **The records amended beyond the three the spec names** (Decisions): ADRs
  0005, 0007, 0009, 0010, 0016 and 0017 describe the retired material and its
  catalog; each gains an amendment line, so that no record contradicts the
  repository. If the Mayor prefers the spec's three alone, Task 1.3 drops the
  six lines and ADR 0022's sentence naming them.
- **No `assets/` and no `docs/` in the integration pack**, which the spec
  lists; nothing needed them (Decisions).
- **The prepared contributions come last in the patch,** not in part 1
  (Decisions).
- **Upstream prose that runs `.gc/scripts/checks/` by hand.** The code-review
  expansion's terminal prompt tells the operator lane to run
  `.gc/scripts/checks/build-artifact-valid.sh` from the rig's root, and the
  Superpowers prompts' artifact notes name the path. After Task 3.2 no rig has
  that file; the formula's check, which the shadow fixes, still runs. The plan
  shadows formulas only, as the spec says, and leaves the prose upstream's;
  if a lane stumbles on it in the drill, it is a finding, and the check-path
  contribution already covers the prose.
- **The drill's fallback.** The re-run rule needs a second part; the fallback,
  "weforge-infra: rust-shop's deferred review findings", has no build inputs,
  and needs a planning hand in weforge-infra's worktree that derives them
  from its bead, before a re-run.
- **The drill runs in the change's home rig.** weforge-method is not
  weforge-commons, as the spec requires, and its `do-work` part 1a is the
  baseline; the city's roles are proven in every rig by Task 3.1's checks,
  the drill proving them in use in one.
- **Codex calls are not in gc's usage log.** The drill's measurement is
  possible only because it runs on Claude; a later comparison on Codex needs
  another source.

## The review's round

A fresh Codex session (`gpt-6.1-sol`, medium reasoning, read only), given only
the spec, the arc's record, the Mayor's fragment, the Mayor's channel's plan,
this plan and its six build inputs, reviewed them on 2026-11-08 and answered
"approve with changes". It found the architecture to follow the spec, the
review seam's removal and the absent `assets/` and `docs/` justified by
minimum glue, no upstream default changed before it has run, and all six
inputs valid against the pinned validator with their hashes, coverage and
convoys consistent. The first run of the review hung on standard input and
was rerun with it closed, which Task 3.3's command now does.

Taken, and applied above:

- **Task 2.1's tests could not pass as written:** they required the
  material's `README.md` gone while the task writes a new one, and forbade
  `.gc/scripts/checks/` in formula files whose headers must name it. The test
  now checks the nine other files gone and the README free of the material's
  headings, and reads the formulas' check paths as TOML, so header comments
  do not count.
- **The import left the root before the integration pack existed,** against
  the spec's "no commit of this repository drops the Superpowers import
  before the integration pack exists". Task 1.1 now gives the `do-work` copy
  its record alone, and the root's import goes in Task 2.1, the commit that
  founds the integration pack (Decisions, "The order"; R1 and R5).
- **The measurement double counted and missed the review's children.** The
  queries and `measure.py` now give each usage row to one claim, count every
  claim of a retried bead from the events log, strip the build formula's
  prefix so the convoy review takes every `review.` step, and reconcile the
  attributed and unattributed tokens against the run's sessions over the run
  (Task 4.4). Rerun on the Mayor's channel's part 1c: per task output fell by
  about half against the first script, which had counted rows twice, and 96
  per cent of the run's output was attributed.
- **The contributions' cold review had no owner.** Task 3.3 now has a fresh
  read-only session review both documents after the merge, and a hand apply
  its round and set their states; Task 2.4 marks them awaiting it.
- **The continuation's reproduction test would stay red after its fix,**
  since it asked every methodology pack for a continuation. It now asks the
  Superpowers pack alone and names the other three as follow-ups.
- **"`gc doctor` passes" had been read as "no new failure".** It now means no
  failing check; a failure this change does not own is named at the close for
  the Mayor's decision (Left to the Mayor).
- **The two departures from the spec's letter are to be accepted
  explicitly:** the six further amended records and the drill's pins for
  `gc.run-operator` and `gc.publisher`; both are under Left to the Mayor with
  the alternative.

Declined: none of the review's points. Kept as they stood, with the review's
agreement: no lane in the review prompt, the separate drain's upstream
default, and the upstream prose naming `.gc/scripts/checks/` left as shipped.
