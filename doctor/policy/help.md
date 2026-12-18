The city's capacity table sets the model policy in its second shape, marked by
`[policy]`. This check reads the table, the live listing of agents
(`gc agent list --json`), the resolved configuration (`gc config show --json`)
and the routes fragment `policy apply` writes, and reports where they disagree.
It changes no table, fragment or configuration.

The first line counts warnings and failures, `warnings: <n>, failures: <n>`;
each finding follows on a line that begins with its kind, failures first, and
`level` follows the first line where there are none. Exit 0 means level, 1 a
warning, and 2 a failure.

Warnings:

- `no-policy`: the table is in today's shape. This is the only finding then.
- `unlisted`: an agent no kind lists, which starts on its launch route, or at
  the research tier where the table has no `[launch]`. The hand's agent is
  exempt, since a hand's kind is its charge's.
- `role`: a kind lists a role that matches no listed agent.
- `ambiguous`: a role matches two agents of one scope; `policy apply` refuses
  it too.
- `fragment`: `routes.toml` does not exist, or differs from what `policy apply`
  would write now.
- `fragment-old`: `routes.toml` is older than `capacity.toml`.
- `unchecked`: `gc` could not be read, so the agents, the fragment's entries and
  the configuration were not checked.

Failures:

- `fragment-agent`: the fragment has an entry for an agent the listing lacks,
  or `gc` cannot load the city because it does. Run `weforge-policy apply
  --city <path>`, which mends it; while `gc` cannot load the city it cannot
  find the pack's commands, `gc weforge-method policy apply` among them.
- `second-model`: the configuration names a second model (an `advisorModel`,
  `fallbackModel` or `review_model` setting, as a key, as a `key=value`
  argument, or as a flag followed by its model, such as `--fallback-model
  <model>`) above the tier `[policy] second` allows, or one the table does not
  name. Where `second = "none"`, any is a failure.
- `force`: `CLAUDE_CODE_SUBAGENT_MODEL_FORCE` is set somewhere in the
  configuration, which would make the subagent floor outrank the hook's
  choice.
- `floor`: the configuration gives a provider the fragment declares another
  model or effort than the fragment's launch default for it, so an agent the
  fragment does not name starts there.
- `provider-patch`: the city's files patch a provider the fragment would not
  declare, so `policy apply` refuses to write the fragment.
- `mismatch`: an agent of the configuration would start on a model its
  provider cannot run, as when a patch of `city.toml` gives it Codex and the
  fragment a Claude model; `policy apply` refuses to load such a fragment.

The owner of the city runs `weforge-policy apply` to put a warning right, and
removes the setting a failure names from `city.toml`. See
`docs/superpowers/specs/2026-11-19-model-policy-design.md` for the policy.
