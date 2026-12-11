---
name: harnesses
description: Use when about to run a coding harness's own CLI, agy (the Antigravity CLI, the city's Gemini harness) or codex, from a session or a script, such as a print-mode review by a model of another family; when choosing such a run's model or effort; when a run of one did not do what was expected; and when a session learns something about one of them that the next session to run it needs.
---

# Harnesses

A harness is the CLI that runs a model as a coding agent: Claude Code
(`claude`), Codex (`codex`) and the Antigravity CLI (`agy`), which serves the
operator's Google subscription and is the city's Gemini harness. A session runs
another harness's CLI to put work to a model of another family, most often a
review in print mode, unattended and read-only. Each harness has its own ways,
and some of them fail quietly: a run takes another model than the one named, or
waits for input that never comes. This skill keeps what the city has learned
about running them, one file to a harness:

- [agy](agy.md), the Antigravity CLI.
- [codex](codex.md), the Codex CLI.

Before a run, read the file of the harness it uses, whole.

## Every run

- The installed help is authoritative: `agy --help`, `codex exec --help`. Each
  file names the version its facts were checked on; where the installed version
  differs, check again a fact the run depends on.
- Give the run its stdin from `/dev/null`. A harness that reads stdin waits
  without end on a pipe left open, as a session's or a script's often is.
- Name the model and the effort the run is to use, in the form the harness's
  file gives, and read afterwards what the run used, where its file says. Some
  forms are taken without complaint and give another model.
- Put the run's settings on its command line, where they hold for that run
  alone. The saved settings of a harness on the city's host are the operator's,
  and a run changes none of them. An experiment that only the harness's
  interactive menu can make is the one exception, and it runs only on the word
  of the Mayor or the operator, since the harness keeps its sign-in beside its
  settings and a separate configuration would need a copy of that credential.
  Before it starts it writes on its bead what it will change, so that an
  interruption leaves a record of what to take out. It copies the settings file
  first and, when it has read what it needed,
  compares the file with the copy: where nothing but its own change differs, it
  restores the copy and checks the file is the copy again, byte for byte; where
  anything else differs, someone else has changed the file meanwhile, so it
  takes out its own change alone and says so to whoever gave the word.
- Run a review in the harness's read-only mode, from the checkout under review.
  A review is by a model of another family than its author's, and counts as
  that family's only where the run's own record shows the model that ran, not
  the model requested, as weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`)
  records in ADR 0040. The review's report names the model its record shows.

## Keeping what is learned

What a session learns about a harness that the next session to run it needs, a
flag that misleads, a default, a form refused or silently replaced, goes into
that harness's file by a change to WeForge Method, with how it was established
and on which version. A fact is kept once the live CLI has shown it, by a run,
its record or the installed help; a fact only reported is marked as reported,
with its source. A harness with nothing learned has no file; the first fact
makes one and adds it to the list above.
