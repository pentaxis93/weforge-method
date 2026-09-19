# WM-16 source implementation note

Source-only implementation, 2026-09-19. This record does not claim fresh
installed-session qualification, Babbie integration, publication, or human
usability testing.

The bridge now owns guarded, bridge-local checkpoint generation: a live managed
invocation, expected digest/recheck, atomic replacement and readback are required;
semantic notes are single-line bullets and the preceding complete block is retained
as history. `submit` remains a read-only result exchange. Runtime stage/worker
environment context is explicit, and optional progress emits only safe stderr
observations while final machine output remains stdout JSON.

## Diagnostic basis

The historical [session diagnosis](/var/lib/orca/.superpowers/diagnosing-superpowers/f6ec0636-eb59-4fad-9505-a8af66dea21c/report.md) found contradictory explanations of named Run entry and records that its captured version-1 material was not current behavior. The later [fixture assessment](/var/tmp/wf-trial-n_yjig86/assessment.md) observed successful newer fixture delivery but identified protocol gaps around prepared checkpoints, inherited managed review context, state guidance, and progress. Together they justify this source change; neither proves the current source was installed, nor human usability.

## Verification boundary

## Review repair disposition

The scoped independent source review recorded five P0 findings. All are repaired
in this source worktree; this is a repair disposition, not integration or delivery
acceptance.

1. Checkpoint replacement now finds the same fence-aware complete block that the
   parser validates, and rejects a predecessor missing its runtime identity,
   phase or assignment fields.
2. Replacement applies the existing destination mode to its temporary file and
   rereads the source bytes after candidate fsync, immediately before rename, so
   a cooperating edit is refused rather than overwritten.
3. A role-less `WEFORGE_INVOCATION` is invalid. Bridge checkpoint and submit
   commands require a matching stage context when one is inherited; a stage
   cannot submit another invocation's result.
4. Detached `--progress` waits now observe committed status periodically and
   report route, status, elapsed time and the run log directory to stderr.
   Progress-sink failures are ignored and stdout remains the one final JSON
   document.
5. Both stage adapters and the runtime reference explicitly require bridge
   `prepared`, consequential `in-progress`, and `returned` checkpoints, with
   readback before submission.

Regression coverage directly exercises fenced-marker preservation, incomplete
predecessors, mode preservation, the pre-rename cooperating-edit race, all three
generated phases, role-less and mismatched contexts, worker-context scrubbing,
adapter/reference checkpoint instructions, live detached progress, and a broken
stderr sink. It preserves the existing protocol, request and receipt formats and
the bridge's no-runner-import boundary.

## Checks recorded 2026-09-19

- `python3 -m unittest discover -s runtime/checks -p 'test_method_boundary.py'`
  — 49 passed.
- `python3 -m unittest discover -s runtime/checks -p 'test_supervisor.py'` — 8
  passed.
- `python3 methodologies/superpowers/checks/check.py` — passed: 1 Codex harness
  skill, 8 local links, 10 skill definitions/114 links, 7 policy payload files,
  Codex harness/resolver behavior, and 16 declared runtime distribution files.
- `python3 -m unittest discover -s runtime/checks -p 'test_*.py'` — 346 passed.

Live Babbie, installation, candidate lifecycle, integration, and shipping checks
were deliberately not run.

## Independent review

The first managed established/high source and documentation review found five P0
defects in checkpoint replacement, managed context, progress and stage guidance.
Its repair was independently re-reviewed by a managed specified/medium fresh
reader (`00886fd7-3020-4008-8cd5-5e354fadbe24`) against the repaired source and
the root, runtime and Run guides. It found no remaining concrete blocking or
important source defect. Both reviews retain their route, request, result and
process evidence under the active invocation; neither establishes human usability
or any excluded live/integration/delivery outcome.
