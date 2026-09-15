# WM-1: Canonical home and migration

## Selected outcome

A maintained Superpowers integration with source provenance; Babbie installs its
pinned declared skills in both harnesses and owns only installation mechanics.

## Implementation

- Import `recipes/orca/skills/{orchestrate,reshape,converge}` and their references
  from Babbie revision `8ab5f303a1d0500f8adaf68de2f217141de00b29`.
- Put current usage in `methodologies/superpowers/README.md`, provenance in
  `PROVENANCE.md`, and dated observations in `references/assessment.md`.
  Remove environment-specific requirements from active skills.
- Declare skill names in integration-local `skills.json` (JSON array). Babbie's
  `vendor/weforge-method` submodule pins the source; `host skills` reads the
  manifest and validates all payloads before changing the destination.
- Update `recipes/orca/p93_orca/operations.py`, placement tests, recipe README,
  AGENTS/CLAUDE callers and CHANGELOG. Remove old maintained copies and guide.
  Preserve unrelated skill directories in both harnesses and upstream plugins.
- Keep methodology definition/link checks with the integration; installation
  failure, recursive placement, repeatability and preservation checks in Babbie.

## Acceptance

Run failing installer cases before implementation, then Babbie's `tests/run -q`.
Inspect all moved content for enduring rationale, attribution and valid links.
Review the full cross-repository change before publication; preserve Babbie's
existing history. Install only an accepted pin, then compare both harness trees
and test discovery in fresh sessions. No activation or image rebuild.
