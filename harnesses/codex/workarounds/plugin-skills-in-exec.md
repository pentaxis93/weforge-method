# Plugin skills in `codex exec`

Status: active

Observed Codex version: 0.154.0

Related upstream reports:

- https://github.com/openai/codex/issues/37143
- https://github.com/openai/codex/issues/41842

## Observed scope

The session's own subagent tool and exact interactive skill invocation work.
The defect is narrower: a noninteractive `codex exec` worker does not reliably receive an
installed plugin skill through prompt-level invocation. This record corrects
the earlier broad claim that Codex could not discover upstream Superpowers.

While active, the coordinator resolves the installed skill with the
`codex-worker` resolver and tells an external worker to read that absolute
`SKILL.md` completely before acting. This is an explicit-load
compatibility path. It does not copy, patch or present the skill as native plugin
injection. Interactive sessions and the session's own subagent tool keep normal
`$skill` invocation.

## Reproduction and qualification

Record the output of these probes after confirming the plugin is installed and
enabled with `codex plugin list --json`:

```sh
codex exec -m MODEL '$superpowers:brainstorming; report the loaded skill name and stop'
codex '$superpowers:brainstorming; report the loaded skill name and stop'
```

The 0.154.0 qualification observed the direct noninteractive injection probe
fail while exact interactive invocation and loading through the session's own
subagent tool worked. The adapter path was then verified by resolving the installed plugin path, prepending
an explicit complete-read instruction, and confirming that the external worker
read and followed the installed skill without copying or modifying it.

## Lifecycle

Activation is evidence-driven, not a predicted version range. On every Codex
upgrade, rerun the direct `codex exec` injection probe above in a fresh context.

### Retirement criteria

When the direct noninteractive probe successfully loads and follows the plugin
skill without an explicit filesystem-read instruction:

1. mark this record `Status: retired` with version, date, command and result;
2. remove the resolver and explicit-read instructions from `codex-worker`,
   retaining its launch and observation guidance, and update the harness README;
3. retain this evidence record for provenance; and
4. rerun the repository and Babbie placement checks.
