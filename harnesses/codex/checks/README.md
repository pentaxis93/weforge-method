# Codex harness checks

Run from the repository root:

```sh
python3 harnesses/codex/checks/check.py
```

The check validates the harness manifest and skill definition, confirms that the
resolver is executable, and runs the resolver against disposable Codex homes,
covering successful resolution and each rejected case.
