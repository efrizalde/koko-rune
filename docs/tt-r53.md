# Terminal scrollback cap + paint window r53

Lane `feat/tt-r53` off origin/main `4ac3d56`
(r52 merged, 96.4069/96.0898 vs koko `7d6028d`,
transcript 95.7250 / terminal 95.7500). Koko main
re-verified `7d6028d` v0.5.1 = pin/refs/bundled
kokod, no chase owed. v1 judge read as text at
that pin: `terminal/vt.ts` (`remember`, caps),
`terminal/Terminal.tsx` (virtual-list, follow).

## Audit first (measured Δ8 + visual judge)

Baseline reproduced exact from merged CI
`52111425417` linux snaps vs `reference-7d6028d`
(`xtask compare`, Δ8/255 whole-frame): transcript
95.89/95.56 = 95.7250, terminal 95.96/95.54 =
95.7500. Eye-check side-by-side (terminal-dark
pane, transcript-light column): layout/content
identical, residual is glyph AA — no structural
step to take, as r48–r52 audits found. Chat
scroll untouched: transcript keeps
`items_start` + `stick_bottom`; this lane only
touches the terminal pane's own scroll element.

Gap taken is the r52-named terminal owed item:
scrollback capped at 1,000 rows vs v1 VT 24,000
rows / 6M cells, so the daemon's 5,000-line
replay truncated to its last fifth on attach.
Raising the constant alone was not honest:
`paint_rows`/`sync_lines`/held-frame rebuilt
every row per chunk and the pane mounted one
element per row.

## Change

- Cap = v1: `MAX_HISTORY` 24,000 rows /
  `MAX_HISTORY_CELLS` 6,000,000, batch-trimmed
  past 128-row slack (`Grid::remember`/
  `trim_history`, cells tracked in
  `history_cells`; resize and CSI 3J keep the
  total honest).
- Paint window (v1 virtual-list + overdraw,
  spacer form): past 240 rows the pane mounts
  one window around the scroll offset
  (`paint_window_ranges`/`paint_anchor`, anchor
  in `Rest::term_paint_anchor` keyed by session,
  updated from `on_scroll_offset_state` only
  past one window), head + tail before any
  offset lands, spacers keep scroll height
  exact. Short scrollback — seeded scenes
  included — mounts whole, handler-free,
  byte-identical paint; no Δ8 movement claimed,
  transcript 95.7250 / terminal 95.7500 stand.
- Only window rows materialize
  (`Session::paint_window`); count-only callers
  (wheel, drag, find, latest, account terminal
  tail) use `paint_row_count`.
- Find jump / keystroke reveal / latest anchor
  the window on the target row before
  `scroll_into_view_in`, so the row is mounted
  when the scroll lands.
- Per-chunk taxes cut: `sync_lines` no longer
  rebuilds history strings (legacy view only
  seeds pre-output paint/selection; screen-above-
  cursor + partial still sync), and the
  synchronized-output held frame is captured
  only when a chunk can open the hold
  (`?2026`, split-boundary carry included).

## Tests / gate

- Unit `scrollback_cap_and_paint_window`:
  5,000-line replay kept whole, count = full
  paint length, window ranges (head+tail /
  anchored / short), anchor math, window rows
  in order, row-cap batch trim to 24,000 oldest
  first, cell-cap drain to 6M.
- `cargo fmt --check` clean. CI `52164820651`
  linux green (fmt + clippy `-D warnings` + test
  incl. the new cap/window test + snaps; windows
  in progress at record, no windows claim; local
  cargo sat behind the other r53 lanes, CI is
  the gate of record). First CI rounds fixed
  clippy expects and exposed a pre-existing mark
  bug: 2J kept row identity, so a shell finish
  after the clear stamped the blank row — the
  legacy lines view hid it, paint-row marks
  exposed it; cleared rows now drop the pending
  command.

## Left (named, not hidden)

- Selection/find still scan full scrollback per
  drag/keystroke (v1 does too); follow-on-output
  while scrolled up is still the pane's existing
  behaviour, not v1's `follow` refit; Ctrl+2 /
  Ctrl+Shift+- keyChar, "New terminal on…"
  machine submenu, transcript runtime-task /
  thought summary phrases remain.
- Not release-ready: unsigned, no device test.
