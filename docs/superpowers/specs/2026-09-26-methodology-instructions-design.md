# Methodology instructions load from an installed file

## Outcome

A project that develops with Superpowers carries the integration's answers to
Superpowers' choices as a block of text copied into its `AGENTS.md`. The copies
drift: when the Sessions and Finishing answers changed on 2026-09-26, Babbie's
and Gazette's copies kept the old text, so both projects still run the old flow
while the skills installed beside them expect the new one. A copy also puts
WeForge Method's text into a file the project uses for everything else.

After this change the integration's instructions are a file installed with
WeForge Method, beside its capability catalog. A project selects its methodology
in a small file of its own, `.weforge/method.toml`. At the start of every
session, in both harnesses, a loader installed with WeForge Method reads the
selection and adds the selected methodology's instructions to the session. An
installation updates every selecting project at once, a project's `AGENTS.md`
holds only what the project owns, and a project that selects nothing gets
nothing.

## Why a session-start hook

Probes on 2026-09-26 (Claude Code 2.1.283, Codex CLI 0.157.1) compared the ways a
session can come to hold a file's text:

| Mechanism | Claude Code | Codex |
|---|---|---|
| `@` import of a file inside the project | loaded | no import syntax |
| `@` import of a file outside the project | dropped in print mode | no import syntax |
| "Read this file first" in `AGENTS.md` | ignored by Haiku | followed by `gpt-6-sol`, ignored by `gpt-6-luna` |
| SessionStart hook adding context | loaded | loaded once trusted |

Only text in `AGENTS.md` and a hook load independently of the model. Superpowers
itself reaches Claude Code sessions through a SessionStart hook. Both harnesses
run SessionStart on startup, resume, clear and compaction, in interactive and
print or `exec` sessions, so the instructions return after compaction.

## Selection file

`.weforge/method.toml`, committed at the repository root, holds exactly one key:

```toml
methodology = "superpowers"
```

The value names a directory under `~/.config/weforge/`, and matches
`[a-z][a-z0-9-]*`. The file is the project's; nothing else is written to it, and
WeForge Method writes nothing to the project's `AGENTS.md` or `CLAUDE.md`.
Instructions the project writes in `AGENTS.md` take precedence over the loaded
instructions, so a project can depart from any of them.

## Instructions file

`methodologies/superpowers/instructions.md` holds the text that is now the
standing-answers block in the integration guide, under the heading
`# Developing with Superpowers`. Its answers keep their substance: Partner,
Approvals, Execution method, Delegation, Worktrees, Base branch, Sessions,
Finishing, Review in ship and routine operations. The name "standing answers"
leaves the product; documentation calls the file the integration's
instructions.

It installs at `~/.config/weforge/superpowers/instructions.md`, beside
`agent-types.toml`, with the same modes as the catalog.

## Loader

`methodologies/load-instructions` is an executable Python 3.11 script with no
dependencies outside the standard library. It serves every methodology and
installs at `~/.local/share/weforge/load-instructions`.

It reads the hook's JSON input from stdin and takes the session's directory from
its `cwd` field, or from its own working directory when the input carries none.
From there it looks for `.weforge/method.toml` in that directory and each parent,
and uses the nearest. It always exits 0.

| Situation | Output |
|---|---|
| No selection file | nothing |
| Valid selection, instructions readable | the instructions, under a header |
| Selection unreadable or invalid, or its instructions file missing or unreadable | a notice naming the selection file and the problem |

The header says that the text is the project's instructions, loaded because
`<root>/.weforge/method.toml` selects WeForge Method's `<methodology>`
integration, and that instructions in the project's `AGENTS.md` take precedence.
The notice tells the agent to report the problem to its caller before doing any
work, since the project's methodology instructions are missing.

Output is one JSON object that both harnesses accept:

```json
{"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": "…"}}
```

The plan confirms that the instructions with their header fit within Codex's
default `additionalContextLimit` and Claude Code's limit on hook context, and
registers a larger limit where one does not.

## Registration

Each harness runs the loader as a SessionStart hook with no matcher, so it
matches every source, and a timeout of 10 seconds. Registration adds one matcher
group to the harness's user-level hook settings and leaves every other entry as
it is. It is idempotent, and it replaces an earlier WeForge loader entry,
recognised by its command path, rather than adding a second.

- **Claude Code:** `~/.claude/settings.json`, under `hooks.SessionStart`.
- **Codex:** `~/.codex/hooks.json`, under `hooks.SessionStart`. Codex runs a
  non-managed hook only when `~/.codex/config.toml` holds its trust hash under
  `hooks.state."<hooks.json absolute path>:session_start:<group index>:0"`. The
  hash is `sha256:` followed by the hex SHA-256 of the compact, key-sorted JSON of
  `{"event_name": "session_start", "hooks": [{"type": "command", "command":
  <command>, "timeout": <timeout>, "async": false}]}`, with `ensure_ascii` off
  (Codex `rust-v0.157.1`, `hooks/src/engine/discovery.rs` and
  `config/src/fingerprint.rs`; the recipe reproduces all eight hashes stored for
  Orca's hooks). Registration writes the entry for the group's index.

The harness packages document their registration, in `harnesses/claude/README.md`
and `harnesses/codex/README.md`, including the trust recipe and the Codex source
it comes from; keeping it current as Codex changes is harness compatibility
work. WeForge Method ships no registration code: installers such as Babbie's
implement it from that documentation.

## Documentation and decisions

- **Integration guide:** Install lists the instructions file, the loader and its
  registration. Selecting the integration means committing
  `.weforge/method.toml` and naming the delivery procedure in the project's own
  instructions. The standing-answers block and its surrounding text go; the
  guide describes the instructions and links the file. The qualification
  fixture selects through `.weforge/method.toml` with the loader registered in
  the fixture's harness profiles, and a new scenario, **Instructions arrive**,
  starts fresh Claude Code and Codex sessions in a selecting project, a project
  that selects nothing and a project whose selection names a missing methodology.
- **ADR 0005:** a project selects an integration in `.weforge/method.toml`, and
  WeForge Method's loader brings that integration's instructions into each
  session. ADRs 0005 and 0009 are Proposed and are edited in place.
- **ADR 0009:** the integration consists of its instructions, installed with
  WeForge Method and loaded for the projects that select it, their
  documentation and the capability catalog. Its consequences say that changed
  instructions reach every selecting project when WeForge Method is installed.
  The sentences saying each project keeps the answers in its instructions go.
- **ADR 0007, repository README, roadmap, WeForge package README and the
  integration check:** each mention of standing answers names the integration's
  instructions instead. The check validates `instructions.md` in place of the
  README block, with the same Delegation and Sessions assertions.
- **Delivery:** `docs/delivery.md` describes placement as Babbie performs it now,
  from its tracked clone of `main`, and adds the instructions file, the loader
  and both registrations. Its readback compares the instructions file and loader
  with the merged source and confirms each harness's registration and the Codex
  trust entry. Its fresh-session step first confirms in each harness that a
  session in a selecting project holds the instructions header.

## Checks

`methodologies/checks/check.py`, run by the repository check, exercises the
loader in temporary directories: no selection; a valid selection from the root
and from a subdirectory; a nested repository whose own selection wins; `cwd`
from the input and from the working directory; malformed TOML, a missing or
extra key, an invalid name, and a methodology without an instructions file. It
asserts the JSON shape of each output and that every run exits 0. The checks run
the loader with `HOME` set to a temporary directory holding a fixture
installation.

## Rollout

1. This patch merges with Method's own `AGENTS.md` unchanged. Babbie, Gazette and
   Method keep their copies until the loader is installed, and the loader loads
   nothing for them until they select, so no session receives both a copy and
   the loaded text.
2. Before the delivery section names it, the plan opens a Babbie issue through
   the radicle skill: place the instructions file and loader, register the hook
   in both profiles with the Codex trust entry, then replace Babbie's own copy
   with `.weforge/method.toml`. The delivery procedure names the issue as its
   prerequisite, so ship ends this patch's run at the merge and says so.
3. A Gazette issue asks Gazette to replace its copy with `.weforge/method.toml`
   once the Babbie issue is solved.
4. Once delivery is verified, a bounded Method change replaces Method's own copy
   with `.weforge/method.toml`.

## Out of scope

Packaging WeForge Method as a Claude Code and Codex plugin, which would bring the
hook without editing hook settings, is a larger change and waits until a reason
beyond this one calls for it. Methodologies other than Superpowers are not
added; the loader and selection file are general only because the directory
layout already is.
