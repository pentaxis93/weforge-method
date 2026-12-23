`gc weforge-method close sweep` removes what merged work already left in the
city and its rigs, and what a closed feature keeps under the environment's
scratch directory. This check runs `weforge-close sweep --dry-run` and reads
what it prints, changing nothing. It is an error when the sweep would remove,
close, record or move something, or when a session's files (`.gc`, `.claude`,
`.agents` or `.codex`) show as untracked in a checkout. It is a warning for
what the sweep only lists: a worktree or branch holding work the default
branch does not hold, a worktree an open session or task names, an untracked
file in a rig's checkout that no build names, and a checkout behind its forge.
Each is named in the lines after the first, which counts them. The dry run
leaves out Gas City's own check of the convoys, which has no mode that only
reads, so this check does not see a finished convoy that no build owns.

The dry run is given 50 seconds, inside `gc doctor`'s default budget of a
minute. A dry run that does not finish in that time is an error that names
what the sweep was reading when the time ran out; its outcome is unknown, not
clean. Give it longer with `WEFORGE_LEFT_BEHIND_WITHIN=<seconds>` in the
doctor's environment, beside a longer `--check-timeout`.

Run `gc weforge-method close sweep` to clear an error. A warning is the
operator's to read; the sweep never removes it. The Mayor reads this check
before closing a feature's epic. `docs/superpowers/specs/2026-11-12-clean-close-design.md`,
"The check", gives the rule.
