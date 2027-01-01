# r84 delegation problem-detail copy check (judge koko 4dcaca7 v0.5.8)

Base `03dc0db`. v1 read via `gh api` at `4dcaca7`:
`apps/gpuix/src/kit/Problem.tsx` (`useDetails`:
`copied` state, 1500ms reset timer, copy press sets
it after the clipboard write resolves; the button is
`IconButton size="sm"` with icon `check`/`copy` and
label `Copied`/`Copy details`) and
`apps/gpuix/src/kit/IconButton.tsx` (sm = 24px
square, 14px glyph, rest glyph `iconSecondary` in
both states — no green, unlike `CopyAction`). Closes
r83's owed copy-flip item (owed since r81): the
detail copy button painted the copy glyph forever
because it never recorded the press, even though the
timed repaint (`copied_at` poll) landed in
transcript r82 for the other copy buttons.

## Fixed

- **Hold per button** (`src/transcript.rs`):
  `CopiedAt` values are now `(press_ms, hold_ms)`;
  `copied_fresh` takes the hold. The three
  `CopyAction` buttons (code header, turn footer,
  tool result) keep their 1.4s green check; the
  problem detail copy holds 1.5s, as v1's two timers
  differ. `copied_tick`/`copied_pending` unchanged in
  shape, so the existing poll repaints the revert.
- **Paint/press**: the detail copy button keys its
  flash by content (`turn-problem-copy` over the
  failure error + detail, like the open-state key),
  paints `CHECK` labelled `Copied` while fresh, and
  records the press beside `tx.copy`. Glyph 13→14px
  to v1 IconButton sm; colour stays `dim(0.66)`
  (`iconSecondary`) in both states.
- Test: `copied_flash_holds_1400ms` extended — the
  1.5s problem hold is still fresh at 2499ms where
  `CopyAction` has reverted, and reverts at 2500ms.

## Verification

- Pending at first push; filled before final push.

## Owed

- Try again resend (exact parts not stored), Check
  again / Update agent (no agent update sheet),
  offline Try again (same resend gap). Each paints
  no button rather than a wrong one, per v1
  `problemProps`.
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
