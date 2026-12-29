# Transcript r60 — chat scroll basics audit + scroll-to-bottom

Lane `feat/r60-transcript`, base main `b0cec00`.
Judge: koko `52d4680` (v0.5.3), `apps/gpuix/src/Transcript.tsx`
read as text via `gh api`. Parity stands transcript
95.8450 vs `reference-52d4680` (light 96.0101 / dark
95.6781, recomputed Δ8 from CI 52402485736 snaps);
no new number claimed — seeded slices are handler-free
and paint no button, so seeded paint is unchanged by
construction.

## Scroll audit vs v1

- Wheel/trackpad: Rune substrate owns delta/momentum;
  the viewport is bounded (`grow` + `min_h(0)` chain
  from content card to `transcript-scroll`) and the
  column is `items_start`, the 2026-12-25 unscrollable
  fix. No app-level wheel handler eats deltas; nested
  scrollers (checklist strip, code fences) are bounded.
- Tail-follow vs free scroll: live slice is
  `ScrollSpec::stick_bottom()` — follows growth at the
  tail, detaches on scroll up, re-attaches at the
  bottom, matching v1 `followTail`. Seeded slices keep
  framed offsets for parity.
- Thread switch: the viewport key is constant
  (`transcript-scroll`), so Rune carries offset/detach
  across threads; v1 restores a per-`pane:thread`
  row anchor (`scrollAnchors`, cap 100) and otherwise
  opens at the tail. Porting that needs the key (or a
  restore tx) threaded through find's reveal/restore
  call sites in `rest.rs` — owed, named below, not
  half-done here.
- Scrollbar: Rune paints its overlay bar; v1 is a 6px
  overlay fading in only while scrolling
  (0.22 dark / 0.24 light, transparent idle). No app
  knob used today — substrate/owed.
- Virtualization: v1 is a virtual list (estimated
  160px rows, overdraw 512, earlier pages at the top
  with reading position kept). The port paints every
  loaded turn; long threads pay layout/paint, and
  older-history paging is still owed (substrate).
- Keyboard: v1 scrolls by arrows/Page/Home/End while
  the conversation region holds focus (F6 area). The
  port has no transcript key routing — owed.
- Scroll-to-bottom: v1 shows a 32px round elevated
  pill whenever `!atTail`, centred above the composer
  (overlay + 24). The port had none — a reader who
  scrolled up (Grope's 2026-12-24 report class) had
  no way back except wheeling. **Fixed this lane.**

## Ported

- `on_scroll_tail_gap_if(1.0)` on the live viewport
  (v1 `atTail` ≈ tail gap ≤ 1px, same definition as
  find's saved tail): reports flip
  `Rest::transcript_scrolled_up` per thread and
  rebuild only on the crossing, so free scrolling
  never commits per frame.
- `scroll-to-bottom` pill in `transcript::view`:
  32px, radius 16, popover fill, hairline border,
  v1 shadow alphas (0.12 light / 0.4 dark), 14px
  arrow-down, centred floating above the composer
  row; press glides via `Tx::scroll_to_bottom`,
  re-attaching stick-bottom follow. Live slice only;
  a stale report for another thread never shows it.
- Test asserts in `find_close_restores_reader_unless_scrolled`:
  no report = tail, flip changes once, repeat is
  silent, other thread hidden, return to tail hides.

## Paint diff (seeded vs reference-52d4680)

Eye + Δ8 banding of both frames: layout, fills and
geometry match; no flat-region fill diffs in the
transcript column. Residual is glyph phase/weight AA
(worst band y320–339, the inline-code line: chip
527–744 vs ref 533–735, mono advance wider) and small
icon ink diffs (edited-files header doc, footer pin,
`+87` green offset). Nothing non-AA to fix in this
lane's modules; mono metrics belong to the AA lanes.

## Left (named, not hidden)

- Per-thread scroll restore on switch (above);
  Grope's device retest of basic scrolling still
  pending — this lane does not claim it fixed on
  device, only audited + button added.
- Scrollbar fade/width, Page/Home/End + F6 region,
  virtualization + older-history paging, button
  lift tracking checklist/desk growth (fixed 180px
  lift today), button enter/exit motion (v1
  Presence blur/scale).
- Gate: CI is the compile/test gate (RAM-tight lane,
  `CARGO_BUILD_JOBS=1` targeted check locally).
  Not release-ready: unsigned, no device test.
