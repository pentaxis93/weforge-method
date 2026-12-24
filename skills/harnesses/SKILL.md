---
name: harnesses
description: Use when about to run a coding harness's own CLI, agy (the Antigravity CLI, the city's Gemini harness), codex or claude, or a call to the paid Gemini API through weforge-gemini, from a session or a script, such as a print-mode review by a model of another family or a run that writes code; when choosing such a run's model or effort; when a run of one did not do what was expected; and when a session learns something about one of them that the next session to run it needs.
---

# Harnesses

A harness is the CLI that runs a model as a coding agent: Claude Code
(`claude`), Codex (`codex`) and the Antigravity CLI (`agy`), which serves the
operator's Google subscription and is the city's Gemini harness. A session runs
another harness's CLI to put work to a model of another family, most often a
review in print mode, unattended and read-only, and sometimes a run that writes
code. Each harness has its own ways, and some of them fail quietly: a run takes
another model than the one named, refuses a flag and prints nothing a script
would notice, or waits for input that never comes. This skill keeps what the
city has learned about running them, one file to a harness, and one for the
paid Gemini API's gate, which is not a harness Gas City starts but is reached
by a command a session runs:

- [agy](agy.md), the Antigravity CLI.
- [codex](codex.md), the Codex CLI.
- [claude](claude.md), the Claude Code CLI.
- [gemini-api](gemini-api.md), the paid Gemini API behind its gate.

Before a run, read the file of the harness it uses, whole, and before a call
through the paid Gemini API, `gemini-api.md`.

## Every run

- For a review, first ask which provider takes it, naming the family that wrote
  the work (`claude`, `codex` or `gemini`):

  ```sh
  gc weforge-method policy room review --author claude
  ```

  It answers with the provider and model of another family whose account has the
  most left, and until when; `antigravity` runs through agy. Where it says that
  none has room, wait for the reset it names or ask the Mayor.
- See whether the city's policy routes the run. In a city whose
  `capacity.toml` holds `[policy]`, the pack's shell hook refuses a command
  that starts `claude` or `codex` directly. It passes a help or version query
  only when the flag comes first, as `codex --help`, and refuses
  `codex exec --help`. Such a run goes through the pack, which sets the model
  and effort from the work's kind and refuses them on the command line; the
  rest of a harness file's form follows `--`:

  ```sh
  gc weforge-method policy run review --provider codex -- \
    exec -s read-only "$PROMPT" </dev/null
  gc weforge-method policy run review --provider claude -- \
    -p --permission-mode plan "$PROMPT" </dev/null
  ```

  These two follow `gc weforge-method policy --help`, which has the rest; they
  were not run here, since the city they were checked in had no `[policy]` on
  2026-12-21.
  Where the table holds none the hook is silent, and a session launches the
  harness directly, in the forms its file gives. agy is launched directly in
  either case.
- The installed help is authoritative: `agy --help`, `codex exec --help`,
  `claude --help`. Each file names the version its facts were checked on;
  where the installed version differs, check again a fact the run depends on.
  Where the policy's hook refuses `codex exec --help`, the policy's help
  implies the subcommand's help can be read through its route, as
  `gc weforge-method policy run research --provider codex -- exec --help`; that
  form has not been run.
- Give the run its stdin from `/dev/null`. A harness that reads stdin waits
  without end on a pipe left open, as a session's or a script's often is.
- In a direct run, name the model and the effort the run is to use, in the
  form the harness's file gives, and read afterwards what the run used, where
  its file says. The saved defaults are the operator's and move with their own
  work, so a run that names nothing takes whatever they are that day, and some
  forms are taken without complaint and give another model.
- Put the run's settings on its command line, where they hold for that run
  alone. The saved settings of a harness on the city's host are the operator's,
  and a run changes none of them. An experiment that only the harness's
  interactive menu can make is the one exception, and it runs only on the word
  of the Mayor or the operator, since the harness keeps its sign-in beside its
  settings and a separate configuration would need a copy of that credential.
  Before it starts it writes on its bead what it will change, so that an
  interruption leaves a record of what to take out. It copies the settings file
  first and, when it has read what it needed, compares the file with the copy:
  where nothing but its own change differs, it restores the copy and checks the
  file is the copy again, byte for byte; where anything else differs, someone
  else has changed the file meanwhile, so it takes out its own change alone and
  says so to whoever gave the word.
- Run a review in the harness's read-only mode, from the checkout under review.
  A review is by a model of another family than its author's, and counts as
  that family's only where the run's own record shows the model that ran, not
  the model requested. The review's report names the model its record shows.
- Wait on a run by its process id, or start it in the shell tool's background
  mode and let its end notify you. Never wait with
  `while pgrep -f "<the run's command>"`: the waiting shell's own command line
  holds the pattern, so `pgrep` matches it and the wait never ends.

## Keeping what is learned

What a session learns about a harness that the next session to run it needs, a
flag that misleads, a default, a form refused or silently replaced, goes into
that harness's file by a change to WeForge Method, with how it was established
and on which version. A fact is kept once the live CLI has shown it, by a run,
its record or the installed help; a fact only reported is marked as reported,
with its source and date, until a session that can check it does. A harness
with nothing learned has no file; the first fact makes one and adds it to the
list above.
