# Settings r74 — typed Delegation NumberFields

Lane `feat/r74-settings`, base `origin/main` `1f92ca2`
(judge koko `4dcaca7` v0.5.8 = pin). Owed item from
`docs/settings-r73.md`: "The Delegation NumberFields
still lack typed entry". The other r73 item, the
`Tools the Coordinator may use` MCP section, still
needs the `providers.list` catalog decode in
`src/daemon.rs` (plus its fold in `src/main.rs`),
outside this settings-only lane; not painted rather
than painted dead, as r73 left it.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/primary.tsx` at
  `4dcaca7` (read as text via gh api): Behavior >
  Delegation is three `NumberField`s (per-thread
  1..16 agents, per-Coordinator 1..16 agents, depth
  1..4 levels) around the rotation-budget select.
- v1 `apps/gpuix/src/kit/NumberField.tsx` at
  `4dcaca7`: 88 wide, value left, unit trailing in
  tertiary 12; draft state with an `adopted` value
  (a changed saved value reseeds the draft); commit
  on blur, Enter, or arrow keys (Shift ×10), Escape
  reverts. Commit: empty keeps the saved value
  (min > 0), a non-number reverts, otherwise round
  and clamp to the range; only a changed value
  writes. Arrow step commits
  `(Number(draft) || 0) + delta`, so an empty or
  non-number draft steps from 0.
- The port listed each range in a popover select
  (`SelectMenu::MaxAgents` / `LeadMaxAgents` /
  `MaxDepth`, r60/r72 seam); no typed entry.

## Ported

- State `delegation_edits: [TextEdit; 3]` +
  `delegation_adopted: [usize; 3]` in
  `src/settings.rs`, seeded from the built-ins
  (4 / 6 / 2), reseeded in `apply_doc` when a
  document value differs from the adopted one (an
  echo of our own commit does not clobber typing).
- `commit_delegation` / `step_delegation` /
  `revert_delegation` carry the v1 commit rules
  above; a changed value patches the same nested
  `orchestration.*` keys as the popover did, so
  `apply_patch_to_doc` is untouched.
- The three rows paint the typed field (88×28,
  unit trailing) wired to edit/submit/blur-commit
  and Escape/arrow key preview; the rotation row
  keeps its popover select and centre. The three
  popover `SelectMenu` variants and their pick arm
  are deleted.
- Test `delegation_number_fields_commit_step_revert`
  pins draft seeding, typed commit + same-value
  no-patch, clamp, round, empty-keeps,
  non-number-reverts, arrow steps (including
  step-from-0), depth clamp, Escape revert, and
  adopted reseed vs echo. The r72
  `delegation_rows_read_pick_and_patch` now commits
  its lead/depth values through the typed seam.

## Left (named, not hidden)

- The `Tools the Coordinator may use` MCP section,
  as above: needs the daemon-lane catalog decode
  first.
- JS `Number()` spellings Rust `f64` parsing does
  not share (hex `0x10`) revert here instead of
  committing; decimal, fraction, exponent, and
  signed forms match.
- Field focus/hover edge paint (v1 FieldShell
  accent edge on focus) is not drawn; the box is
  the house field fill. Tabular digits are not
  forced.
- Arrow-key row focus, landed-row anchor, accent
  folding, cycle-on-press selects (schedule editor,
  pairing expiry) — as r73 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` clean (only `src/settings.rs`
  changed). Local targeted test
  (`cargo test -- delegation`, jobs=2) was killed
  at ~30m still cold-building dependencies under
  12-lane load (load ~30 on 1.5 shared CPUs; an
  earlier attempt was lost to a runtime restart);
  the new test is unrun locally. CI run
  53066573901 was still queued at doc time; CI is
  the full gate (fmt + clippy `-D warnings` +
  test + snaps).
