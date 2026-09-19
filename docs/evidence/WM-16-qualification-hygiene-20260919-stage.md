# WM-16 qualification hygiene and interruption evidence — 2026-09-19

This note preserves stage-owned qualification limits and cleanup facts; it does
not alter candidate source or operator configuration.

- The first Codex attempt targeted the existing bare fixture with a named Run,
  but that fixture had no registered run. It began an unintended implementation
  start (`241c2474-5869-44a4-bae2-5981de9fbc72`) before the controller interrupted
  it. The exact run was then stopped by its recorded body/run identity. Its
  receipt reports no checkpoint, no commit, and Codex exit `-15`; the fixture
  source stayed at `288c106` and no process remained. Raw evidence is retained
  under `/var/lib/orca/.cache/weforge/wm16/qualification-20260919-stage-8b54142d/codex/`
  and the bare fixture's `.git/weforge/runs/` directory.
- The corrected fresh Codex inspection used the already fulfilled
  `claude-775b628` fixture. It exited 0, reported receipt 6 fulfilled, launched
  no stage, and left only the pre-existing `AGENTS.md` modification. Its test
  read-back generated `tests/__pycache__/`; that exact generated directory was
  moved to
  `/var/lib/orca/.cache/weforge/wm16/qualification-20260919-stage-8b54142d/hygiene/codex-tests-pycache-removed`
  after the session settled. The fixture is clean apart from `AGENTS.md`.
- Although that Codex process received the 775b628 `CODEX_HOME`,
  `CLAUDE_CONFIG_DIR`, routing configuration, model and permission settings, the
  fixture's stale setup instructions caused its raw discovery command to use the
  absolute `candidate-acdd0bf/bin/weforge-run` runtime. The raw stream also shows
  candidate-775b628 skill loading. This is retained as a qualification limit,
  not silently treated as 775b628 runtime proof.
- The Codex launch metadata file's prompt field was affected by shell variable
  interpolation (`-run REPORT-1`); the actual stdin was the literal
  `$weforge-run REPORT-1`, and the raw session/result evidence records the
  intended fulfilled named inspection. This metadata defect is retained rather
  than corrected in place.

The fresh Claude session is recorded separately in the persistent qualification
directory and completed with exit 0, the exact `/weforge-run REPORT-1` prompt,
the requested model/profile, no new stage, and a read-only fulfilled receipt.
