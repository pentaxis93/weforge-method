# Plugin skills in `codex exec`

Status: active

Observed Codex version: 0.154.0

Related upstream reports:

- https://github.com/openai/codex/issues/37143
- https://github.com/openai/codex/issues/41842

## Observed scope

Codex discovers installed plugin skills: exact interactive invocation works, and
so does loading through the session's own subagent tool. A `codex exec` worker,
however, does not reliably load an installed plugin skill that its prompt
invokes.

While this holds, a coordinator launching a `codex exec` worker resolves each
required skill to its installed `SKILL.md` with the `codex-worker` resolver and
tells the worker to read that file completely before acting. The worker reads
the skill where it is installed.

## Reproduction and qualification

After confirming with `codex plugin list --json` that the plugin is installed and
enabled, record the output of these probes:

```sh
codex exec -m MODEL '$superpowers:brainstorming; report the loaded skill name and stop'
codex '$superpowers:brainstorming; report the loaded skill name and stop'
```

With Codex 0.154.0 the noninteractive probe failed to load the skill, while exact
interactive invocation and loading through the session's own subagent tool
worked. The workaround was then verified: resolving the installed path and
prepending a complete-read instruction led the `codex exec` worker to read and
follow the installed skill.

## Lifecycle

On every Codex upgrade, rerun the noninteractive probe above in a fresh context;
its result decides whether the workaround stays active.

### Retirement criteria

When the noninteractive probe loads and follows the plugin skill without a
read instruction:

1. mark this record `Status: retired`, with the version, date, command and result;
2. remove the resolver and the read instruction from `codex-worker`, keeping its
   launch and observation guidance, and update the harness README;
3. keep this record as the evidence for both states; and
4. rerun the repository check and Babbie's placement checks.
