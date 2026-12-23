# Sign the factory's commits on GitHub as its App's bot

```
gc weforge-method identity --repo <path>
```

Where the project at `<path>` names GitHub in its `.weforge/config.toml`, write
`user.name` and `user.email` of the App's bot into the repository's own git
configuration, from the running account's settings for GitHub. A repository's
worktrees share that configuration, so every worktree's commits take them. A
project on Radicle is left as it is. Settings that are absent or whose
registration is not finished are an error, and nothing is written.

`gc weforge-method hand` does the same to the repository it is given, before it
makes the feature's worktree.
