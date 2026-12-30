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

In the city, start shell runs with `gc weforge-method models run`. The table
gives the model and effort, and the command reads the account before starting.
It checks the harness's record before returning the answer. Standard error
names the model and session.

```sh
gc weforge-method models run review --not-by codex -- "Read the proposed change."
```

- Name the author's family with `--not-by` for review or critique. Use
  `claude`, `codex` or `antigravity` for Claude, GPT or Gemini. The command
  takes the kind's account if it can, then checks the other eligible accounts
  for room. If the task excludes two makers, select the third with `--on`
  and explain the choice with `--reason`. Where no eligible account has
  room, wait for the reset or ask the Mayor.
- Give the harness's other options before the single quoted prompt after
  `--`. Leave out the print flag or subcommand, model, effort and resume
  options. A run defaults to read-only in Codex and plan mode in Claude and
  Antigravity. Use the harness file for additional options.
- Give a run its stdin from `/dev/null`. Use the installed help for option
  details and check anything the run depends on when its version has changed.
- For a direct run outside the city's model workflow, name the model and
  effort using the harness's own options and check the run's record afterward.
  Defaults belong to the operator. A run that asks for no model uses those
  defaults, and some options can be accepted without taking effect.
- Set one-run options on the command line. If an experiment requires the
  interactive menu and the Mayor or operator authorizes changing a saved
  setting, record the change on the bead first. Back up the settings file.
  On cleanup, restore the backup if your change was the only one. If another
  session changed the file meanwhile, remove your change alone and report it.
- Wait on the process ID or the command tool's running session. A `pgrep -f`
  loop can match its own command line and never end.

## Keeping what is learned

What a session learns about a harness that the next session to run it needs, a
flag that misleads, a default, a form refused or silently replaced, goes into
that harness's file by a change to WeForge Method, with how it was established
and on which version. A fact is kept once the live CLI has shown it, by a run,
its record or the installed help; a fact only reported is marked as reported,
with its source and date, until a session that can check it does. A harness
with nothing learned has no file; the first fact makes one and adds it to the
list above.
