# Removing workflow records from repositories

Accepted in brainstorming, 2026-09-22. The policy that required a single
authoritative work record was repaired in `3fe7dfe` (proportionate development).
This design removes what that policy left behind. It is a one-time cleanup, so
the Method change that completes it deletes this file.

## Why

The earlier policy turned project documentation into an append-only log of
agent activity: roadmaps full of checkpoints, UUIDs and "previous complete
advance" blocks, evidence ledgers, per-unit plans and agent instructions telling
the next session to extend them. As long as those instructions and ledgers stay
in place, they invite more of the same.

## Target shape, in every repository

- **Agent instructions** (`AGENTS.md`, `CLAUDE.md`) keep the one-paragraph
  integration selection (as in this repository's `CLAUDE.md`) and the
  repository's real working rules. Remove every clause that names an
  authoritative work record, requires recording progress, assigns selection
  ownership, points at a vendored or owner roadmap, or names a unit (such as
  AS-1).
- **Roadmap**: a short direction document covering what the project is for,
  where it is heading, and one line per shipped outcome. It contains no stages,
  evidence, decisions, session or model IDs, or next commands, and stays well
  under 100 lines. Write it from the project's actual content, not by condensing
  the ledger entry by entry.
- **Delete** plans, evidence ledgers, reviews, delivery receipts and
  `docs/superpowers/{specs,plans,evidence}`. Git history keeps them; no archive
  or index.
- **Designs** survive only if they explain current behavior or accepted product
  intent. Remove their status, work-record and unit lines. Product designs move
  out of `docs/superpowers/` to plain names under `docs/`. If a live claim
  depends on an experimental limitation, keep one sentence of it in the relevant
  README.
- Fix every link to a deleted file.

## Repositories, in order

Covered: repositories whose ledgers came from this integration. SpecKit-era
repositories (`pentaxis93-commons`, `weforge-work`, `weforge-speckit-weforge`)
and ops evidence captures (`weforge-weforge-ops`, `weforge-gylf-ops`) are a
separate, later pass.

1. **Babbie** (`pentaxis93-babbie-ops`)
   - Reduce the methodology sections of `AGENTS.md`/`CLAUDE.md` to the selection
     text: drop "durable-state adaptations", the record/vendored-roadmap
     paragraph and the AS-1 paragraph.
   - Delete the AS-1 spec, plan and `current-state/as1-delivery-2026-09-19.json`.
     Apply the same design test to `docs/superpowers/specs/2026-09-10-tailnet-personal-ssh-design.md`.
   - The other `current-state/` files predate this methodology and are used by
     the README and tests; leave them.
   - Check: `tests/run`.
2. **Dotfiles launcher** (`pentaxis93-dotfiles`,
   `home/dot_local/lib/agent-shortcuts/agent_shortcuts.py`)
   - The grammar stays `cx|cl [model] [effort] [-- native args]`, with effort
     abbreviations, unconditional permission bypass and `--help`.
   - Replace the JSON config with a small table at the top of the script:
     aliases, default model and default effort per harness. Changing it means
     editing dotfiles. We read the accepted "configurable defaults" requirement
     as met by this; no `~/.config/agent-shortcuts/config.json` exists in use.
   - Remove the `defaults` subcommand, config loading, validation and the atomic
     writer, the per-model effort overrides (`sol → low`) and the
     protected-option filter. Native arguments after `--` pass through unchanged.
   - Target size: about 80–100 lines, with a few tests covering parsing and argv
     construction. Update the dotfiles README and Babbie's
     `recipes/orca/README.md`.
3. **weforge-cli**
   - Instructions: selection text only. `docs/product-spec.md` remains the
     product authority.
   - Rewrite `docs/roadmap.md`; its real title begins near line 1125, above
     which the file is invocation records.
   - Delete `docs/superpowers/plans/`.
4. **pentaxis93-library**
   - Instructions keep the real constraints: no book binaries in the
     repository, preserve original bytes, the manual replica direction, honest
     reading coverage. Drop the record-ownership language.
   - Rewrite the roadmap, delete `docs/evidence/` and the plans, and move the
     two accepted designs to `docs/`.
5. **weforge-gazette**
   - The same treatment as the CLI: its instructions name `docs/roadmap.md` as
     the authoritative work record. Keep and move its two product designs;
     delete its plans and evidence.
6. **WeForge Method** (this repository)
   - Rewrite `docs/roadmap.md` (the open direction includes breadth,
     acceptance and qualification-sizing questions).
   - Delete `docs/plans/`, `docs/evidence/`, `docs/reviews/`,
     `methodologies/superpowers/checks/evidence/` and
     `methodologies/superpowers/references/verification.md`.
   - Delete the superseded designs `weforge-method`, `model-routing`,
     `mission-routing` and `intelligence-optimization`, and this file.
   - Keep `orchestration-without-runtime`, `routing-adjustment`,
     `long-running-coordinators` and `proportionate-development`, trimmed of
     status and record lines.
   - Reduce `checks/README.md` to the current scenarios and their limits.
   - In `docs/delivery.md`, remove step 7 (recording in the roadmap) and the
     WM-19 cutover section. Keep the placement and fingerprint procedure.
   - Fix README links; `check.py` passes. If it stays a few lines, add a check
     that fails when `docs/plans`, `docs/evidence` or "authoritative work
     record" wording reappears.

## Integration and delivery

- Each repository gets one explanatory commit, independently reviewed and
  integrated on its Radicle `main` per its existing convention. Many checkouts
  here are shared; read before editing and protect concurrent work.
- Then deliver Method to Babbie per `docs/delivery.md`: repin
  `vendor/weforge-method` and run `host method`. This refreshes the vendored
  snapshot and restarts nothing.
- The launcher reaches Orca only through a dotfiles repin in Babbie followed by
  an image rebuild and activation, which restarts the controller and ends every
  hosted session. **Stop at the integrated Babbie pin; activation is the
  operator's.** On the dev host, `chezmoi apply` delivers it directly.
