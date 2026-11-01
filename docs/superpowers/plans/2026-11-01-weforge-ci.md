# WeForge CI: Method reads the enabled switch — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

Slug: weforge-ci

**Goal:** The route reads `enabled` in `.weforge/method.toml`, so a project
turns WeForge Method on with `enabled = true` and off with `enabled = false`,
and every member's declaration carries the line before a missing key comes to
mean off.

**Architecture:** An expand and contract change. This repository's first
patch expands the selection's format: the route accepts `enabled`, routes on
`true`, says the Method is off on `false`, and still routes a selection without
the key. Each member then adds `enabled = true` through its own process. A
second patch here contracts the format so that a missing key means off, once
every declaration that sessions read carries the line.

**Tech Stack:** Python 3.11 (`tomllib`), the route and its fixture check
`loader/checks/check.py`, Markdown documents, Radicle patches, the Beads
planning store.

**Spec:** weforge-infra (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`)
`docs/superpowers/specs/2026-10-30-weforge-ci-design.md`, branch
`weforge-ci`, section "The `.weforge` amendment"; the record it settles,
weforge-commons ADR 0010 (`docs/adr/0010-a-service-file-carries-an-enabled-switch.md`).

## Global Constraints

- `enabled` is a boolean at the top level of `.weforge/method.toml`.
- `enabled = true` selects and routes the declared methodology;
  `enabled = false` turns it off.
- Until every member carries the line, a selection without `enabled` is on.
  After the contract patch, a missing key means off, as ADR 0010 requires.
- An absent `.weforge/method.toml` keeps its existing notice.
- Every member's migration keeps its methodology selection unchanged.
- The route always exits 0, and every path and name it prints stays on one line.
- Checks: `python3 checks/check.py`.

## Review Focus

- `enabled = false` with a broken or directory-naming workspace configuration:
  the route prints the off statement only, with no Workspace section and no
  workspace notice, since the project receives nothing from the Method.
- `enabled = false` with a `methodology` naming an integration the plugin does
  not have: the off statement, since the route consults no integration while
  the Method is off; a malformed `methodology` still gives its notice, since
  the file keeps its settings while off.
- `enabled = "true"`, `enabled = 1` or an `[enabled]` table: the notice
  "must set enabled = true or enabled = false", never a silent on or off.
- A nested project whose own selection says `enabled = false` beneath a
  parent whose selection says `true`: the nearest selection decides, so it is
  off.
- The installation check run against an installed copy of the plugin older
  than this change: it writes `enabled = true`, so the older route's notice
  fails the check, which is what a stale copy should do.

## Library

*Building Microservices*, 2nd edition, Sam Newman
(`buildingmicroservices2ndedition.epub`, SHA-256 `b5de62e56196…`):

- `OEBPS/ch05.html#idm45699529186432`, "Avoiding Breaking Changes", through
  "Expansion Changes", read in full: add to the interface without removing
  from it while consumers are tolerant of the addition.
- `OEBPS/ch05.html#idm45699529022592`, "Emulate the Old Interface", read in
  full: expand to support old and new together, and contract, removing the old
  way, once the consumers do things in the new way.
- `OEBPS/ch05.html#idm45699529009904`, "The Social Contract", and
  `OEBPS/ch05.html#idm45699529000784`, "Tracking Usage", read in full: agree
  who updates the consumers and know whether they actually have before
  removing the old interface.

From these, my own judgment: the route patch must reach the controller before
any member adds the line, since today's route refuses any key but
`methodology`; and the contract waits on evidence read from each declaration's
canonical `main`, covering every consumer sessions read, not only the listed
members. Babbie Ops (`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`) is not a member but
commits a `method.toml` its sessions route through, so it is asked for the
line too. weforge-explorer carries no `method.toml` on `main` and has nothing
to migrate.

## Parts

| Part | Repository | Patch | Waits for |
| --- | --- | --- | --- |
| Read the switch (Tasks 1–2) | weforge-method | The route accepts `enabled`; documents, ADR 0005, installation check | — |
| Turn WeForge Method on explicitly (one per member) | weforge, weforge-infra, docket, gazette-works, weforge-internal, pentaxis93-nix-config, weforge-commons | `enabled = true` added to `.weforge/method.toml`, `methodology` unchanged | The first part merged and delivered |
| A missing key means off (Tasks 3–4) | weforge-method | Babbie asked for its line; this repository's own line, then the grace allowance removed | Every member part merged; Babbie's line on its `main` |

---

### Task 1: The route reads `enabled`

**Files:**
- Modify: `loader/skills/method/route` (`methodology`, `route`, the module docstring)
- Test: `loader/checks/check.py` (`check_route`, `check_workspace`)

**Interfaces:**
- Produces: `methodology(selection: Path) -> tuple[str, bool]`, the selected
  name and whether the selection turns the Method on; raises `Problem` as now.
- Produces: the off statement, exact copy, one line:
  `WeForge Method is off in this project, since {selection} does not set enabled = true, and gives it no methodology instructions.`

- [ ] **Step 1: Write the failing tests**

In `check.py`, add `OFF = ("WeForge Method is off in this project, since {selection} does not set enabled = true, and gives it no methodology instructions.\n")`.

In `check_route`:
- `methodology = "superpowers"\nenabled = true\n` routes exactly as the
  plain selection does (`HEADER` + `reading(superpowers)`).
- The existing plain selections stay as they are and keep routing: they are
  the grace case.
- `methodology = "superpowers"\nenabled = false\n` gives exactly
  `OFF.format(selection=…)`.
- `methodology = "missing"\nenabled = false\n` gives exactly the off
  statement.
- A selection with `enabled = false` nested beneath the `project` fixture's
  routing selection gives the off statement from its own directory.
- Replace the `invalid` entries for `""` and `extra = 1` with the problem
  `"must hold methodology and enabled, and nothing else"`, and add with that
  problem: `enabled = true\n`, `methodology = "superpowers"\nenabled = true\nextra = 1\n`.
- Add with the problem `"must set enabled = true or enabled = false"`:
  `enabled = "true"`, `enabled = 1`, and `[enabled]\non = true\n`, each after
  `methodology = "superpowers"\n`.
- Add `'methodology = "Superpowers"\nenabled = false\n'` with `INVALID_NAME`.
- Update the closing count so it counts the new situations.

In `check_workspace`, beside the broken-selection case: with
`worktrees = "/srv/worktrees"` configured, and again with the configuration
replaced by a directory, a selection with `enabled = false` gives exactly the
off statement, with no `# Workspace` and no workspace notice.

- [ ] **Step 2: Run the check to verify it fails**

Run: `python3 loader/checks/check.py`
Expected: FAIL on the first `enabled = true` selection, with the current
notice "must hold exactly one key, methodology".

- [ ] **Step 3: Implement**

In `methodology`: refuse a file without `methodology` or with any key besides
`methodology` and `enabled` ("must hold methodology and enabled, and nothing
else"); read `enabled` with a default of `True`, under a one-line comment
saying a selection without the key is on until every member carries it;
refuse anything that is not `bool` by `type(...) is bool` ("must set enabled =
true or enabled = false"); then validate the name as now, and return both. In
`route`, return the off statement as soon as `enabled` is false, before the
routing, the Workspace section and the contract are read. Update the module
docstring to say the selection turns the Method on or off.

- [ ] **Step 4: Run the check to verify it passes**

Run: `python3 loader/checks/check.py`
Expected: every `Validated …` line, exit 0.

- [ ] **Step 5: Commit**

```bash
git add loader/skills/method/route loader/checks/check.py
git commit -m "Read the enabled switch in a project's method.toml"
```

### Task 2: The documents and the record

**Files:**
- Modify: `loader/README.md` ("Connecting a project", "The skill and the
  route", "Notices")
- Modify: `methodologies/superpowers/README.md` ("Select the integration",
  the qualification fixture list)
- Modify: `README.md` ("Working with Superpowers")
- Modify: `docs/adr/0005-each-methodology-is-a-self-contained-integration.md`
  (Proposed, revised in place under ADR 0001)
- Modify: `checks/installation.py` (the fixture selection it writes)

**Interfaces:**
- Consumes: Task 1's off statement and notices, quoted as the route prints them.

- [ ] **Step 1: Update the documents**

- `loader/README.md`: the example selection is
  `methodology = "superpowers"` then `enabled = true`; the file holds those
  two keys; `enabled = true` turns the Method on and `enabled = false` turns
  it off, keeping the selection; a selection without `enabled` is on until
  every WeForge member carries the key, and then a missing key means off, as
  weforge-commons ADR 0010 records. "The skill and the route" gives the off
  statement as printed and says nothing else is printed with it. "Notices"
  replaces "holds a key other than `methodology`" with the new key rule and
  adds the `enabled` type notice.
- `methodologies/superpowers/README.md`: the selection block gains
  `enabled = true`; beside "A project without the pointer receives nothing",
  a project whose selection sets `enabled = false` receives only the route's
  off statement; the qualification fixture selects `superpowers` with
  `enabled = true`.
- `README.md`: a project selects the integration and turns it on by
  committing `.weforge/method.toml`.
- ADR 0005: the project's selection in `.weforge/method.toml` names the
  integration and turns the Method on with `enabled = true`, following
  weforge-commons ADR 0010
  (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`); the consequences say a selection
  without the key stays on until the members carry it.
- `checks/installation.py`: the fixture selection it writes holds
  `methodology = "{methodology}"` and `enabled = true`.

This repository's own `.weforge/method.toml` keeps its single line here: the
sessions that work this patch run the installed route, which refuses the key
until this patch is delivered. The line lands in Task 4.

- [ ] **Step 2: Run the checks**

Run: `python3 checks/check.py`
Expected: every `Validated …` line, exit 0.

- [ ] **Step 3: Run the installed route and the branch's route here**

Run: `python3 <installed weforge:method skill>/route` and
`python3 loader/skills/method/route` from the worktree root.
Expected: each prints the header and routing, with no notice.

- [ ] **Step 4: Commit**

```bash
git add loader/README.md methodologies/superpowers/README.md README.md \
  docs/adr/0005-each-methodology-is-a-self-contained-integration.md \
  checks/installation.py
git commit -m "Turn WeForge Method on with enabled = true"
```

The first part then finishes as Superpowers and ship direct: the patch, its
merge and its delivery under `docs/delivery.md`.

### Task 3: Ask Babbie Ops for its line

Waits for the first part's delivery.

- [ ] **Step 1:** Open a Radicle issue in Babbie Ops
  (`rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`) under weforge:radicle, labelled
  `weforge-ci`: add `enabled = true` to its `.weforge/method.toml`, keeping
  `methodology = "superpowers"`, because WeForge Method's route will soon read
  a selection without the key as off. Record the issue as this task's
  external reference.
- [ ] **Step 2:** The task closes when Babbie's canonical `main` carries the
  line: `git --git-dir ~/.radicle/storage/z3JziWtUUNHnQpkWwN7dzXu8aeofd show refs/heads/main:.weforge/method.toml`.

### Task 4: A missing key means off

Waits for every member part and Task 3.

**Files:**
- Modify: `.weforge/method.toml`, `loader/skills/method/route`,
  `loader/checks/check.py`, `loader/README.md`,
  `methodologies/superpowers/README.md`, ADR 0005

- [ ] **Step 1: Confirm every declaration carries the line**

For each member in weforge-commons' `README.md` "Members" table at its
current `main`, and for Babbie Ops, read
`refs/heads/main:.weforge/method.toml` from node storage. Expected: each file
present holds its `methodology` unchanged and `enabled = true`. Record each
repository's `main` commit for the patch description. A member added to the
table since this plan gets its part first. Then add `enabled = true` after
this repository's own `methodology` line.

- [ ] **Step 2: Write the failing tests**

Turn the grace case into the off case: every plain `methodology = "…"`
selection that should route gains `enabled = true`, and
`methodology = "superpowers"\n` alone gives exactly the off statement.

- [ ] **Step 3: Run `python3 loader/checks/check.py`**; expected: FAIL on the
  plain selection, which still routes.

- [ ] **Step 4: Implement**: `enabled` is required to be on; a missing key is
  read as `False`, its comment removed. Documents and ADR 0005 drop the grace
  sentence: a selection without `enabled` is off.

- [ ] **Step 5: Run `python3 checks/check.py`**; expected: exit 0.

- [ ] **Step 6: Commit**

```bash
git commit -am "Read a method.toml without enabled as off"
```

The patch description lists the member commits from Step 1 and states that
the grace period ends with its merge; the part's close records them in the
store.
