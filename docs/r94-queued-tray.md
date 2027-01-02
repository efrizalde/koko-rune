# Queued tray r94: seed clusters match the ref

Judge: koko `4dcaca7` (v0.5.8),
`parity/v052/reference-4dcaca7/queued-tray-{light,dark}`
(85.32 light / 91.03 dark at r93 measure), eye-checked
against the ref frames.

## Diagnosis

Two drags. First the tray card fill: Rune painted
the composer editor fill (white / `#2A2A2A`), but the
ref card interior samples `#F2F1EC` light / `#2E2E2E`
dark — the popover surface (v1 `StackedPanel`), while
the composer below it samples white / `#2A2A2A`. In
light the whole card sat past Δ8 (tray+composer region
38.80 at Δ8 before the fix), which is why light
trailed dark by ~6 points. Rows otherwise paint as
the ref (three 28px rows, clock glyphs, Paused inline
in amber, unlabelled card, footer toggle `3`).

Second, the seeded sidebar:
`seed_worktree_groups` stamped Alpha threads `[1..]`
with the retry worktree, but Alpha's full-profile
order is Investigate, Add, Fix, Approval, Streaming,
Transcript — so Approval, Streaming and the selected
Transcript fixture were pulled into the
`koko/retry-backoff` cluster. The ref (byte-identical
to projects-worktrees) paints those three on the main
checkout above a cluster holding only Add + Fix, with
Beta's offline cluster holding Turn + Offline below
Crash. `seed_projects_worktrees` already seeded
`[1..3]`; the two seeds of the same screen had drifted.

The queued-edit hold is not the gap: wiring landed
(`hold_queued_edit` on edit open and restored-edit
re-acquire, release on save/cancel/row-changed/
archive, tick renew/retry, quit flush + grace in
`src/features.rs` / `src/main.rs`). Only
`QueuedEditHolds::has` is test-only; its dead-code
reason still said "surface wiring owed" and now says
so plainly.

## Port

- Tray card fills `t.popover`, not `t.composer`.
- `seed_worktree_groups` stamps Alpha `[1..3]` only.
- `seed_projects_worktrees` calls the same helper
  instead of its own copy, so the byte-identical
  frames cannot drift again. This also fixes the
  skill-insert seed, which builds on the queued tray.
- Test: both seeds cluster exactly Add + Fix and
  Turn + Offline, and agree row for row.

## Verification

Recorded in the lane report; no parity number claimed
in this lane (re-measure owed).

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers): unchanged.
- Reveal exit fade in place: unchanged (see
  `queued_row`).
