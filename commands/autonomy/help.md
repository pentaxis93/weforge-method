# Show what the factory does without its owner

Print the city's three autonomy settings and the file they are read from.

```sh
gc weforge-method autonomy [--city <path>]
```

The settings are lines under `[autonomy]` in `weforge.toml` at the city's root.
Each is off without its line, and the program that performs the act reads the
line itself. Only the file sets them: no environment variable, argument or
order override does. The file is the owner's to write, and no session of the
city edits this table. The factory's example is
`factory/weforge.example.toml`.

- `merge = "factory"`: the factory merges its own reviewed proposal. Without
  it, `weforge-forge merge` refuses and the operator merges each proposal.
- `proposal_deadline = "<duration>"`, 24h or more: a proposal that does not
  wait passes if the operator does not answer within it. Without it, every
  proposal waits.
- `publish_stores = ["<scope>"]`: the bridge publishes these scopes' stores to
  their forge. Turning it on publishes the whole of each named scope, every
  bead and every comment in it, to the forge's seeds, where others can copy it.
  Name no scope that holds anything private, such as a private rig's. Without
  it, no store is published.

## Output

One line for each setting, then the file:

```text
merge: on | off (the operator merges each proposal)
proposal_deadline: <duration> | off (every proposal waits for the operator)
publish_stores: <scope>, ... | off (no store is published)
file: <path> | none
```

Under an invalid file every setting is `off`, and the last line is
`error: <the error>`.

## Exit status

`0` the file is valid or absent; `1` it is invalid; `2` no city.
