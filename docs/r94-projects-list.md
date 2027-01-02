# Round94 projects-list: thread row pill inset

Lane `feat/r94-projects-list` off `8decc2a`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`parity/r5/reference-4dcaca7/projects-{light,dark}-1280x820.png`
(93.66 both themes) plus `apps/gpuix/src/sidebar/rows.tsx`
(`INSET`, `ThreadRow`, `TRAILING`) and `marks.tsx`
(`rowIndent`, `markSlot`) read as text via gh api.
Worktrees surface untouched (other lane).

## Gap fixed (v1 evidence at 4dcaca7)

Eye + pixel check of the CI snap at `8decc2a` vs the
refs: layout, cards, menu and rows land on the
reference; the largest structural divergence in the
projects list is the selected/hover thread-row pill.
v1 wraps each row in `INSET` 6 inside the card
interior (x60..300), so the pill spans x66..294.
Rune's `thread_row` was `w_full` + `mx(6)`: the
margin only shifted the full-width row right, so
the pill spanned x64..308 — 2px left and 14px past
the card's right edge, both themes. The fill delta
is exactly Δ8, so the 93.66 score never showed it;
side by side the pill visibly touches the card
border where v1 leaves a 6px inset.

- `src/main.rs` `thread_row` (main, rename and tag
  arms): drop `w_full`, `mx(8)` — the card block box
  starts 2px wider than the card interior on each
  side, so this lands the pill on x66..294 — and
  `pl` drops the same 2px so mark/title x hold.
- Resting status glyph takes v1's box: absolute
  right 6 in a 15px slot (ink ends x287 in the
  refs, unchanged); hovered, the reveal cluster
  sits at v1 `TRAILING` right 2 instead of
  overflowing the card. Title truncation reserve
  on glyph rows tightens toward v1 `trailingPad`
  28 (Beta's failed row kept one char too many).
- Tree stem shift drops to 0: stem x16 in the row
  box is again the mark centre (pl 8 + 8).

Named deviations: `child_row`/`activity_row` in
`src/projects.rs` still paint `w_full` pills with
no inset (same class, not in this frame); rename/
tag rows keep Rune's check/cancel buttons where
v1 commits on Enter/Escape only.

## Remaining

- Badge hover card, truncated project-name
  tooltip, Create-coordinator header
  press/label/tooltip, New-thread header
  label/tooltip wording, project favicon plate
  (r92/r93 lists).
- Context-menu Settle row, Projects/Recents
  root-row mark dim, live run anchor, omitted
  counts, monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `thread_row_pill_insets_like_v1` (seeded
projects scene, selected row centre x180 = pill
x66..294). fmt, targeted test/clippy and CI snap
Δ8 results are recorded in the lane return; no
parity % claimed here beyond that evidence.
