# Codex harness checks

Run from the repository root:

```sh
python3 harnesses/codex/checks/check.py
```

The check validates the harness manifest and skill definition, requires the
resolver to remain executable, and exercises successful and rejected plugin
resolution against disposable Codex homes.
