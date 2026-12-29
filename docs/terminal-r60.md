# Terminal r60 (replay query guard, DECRQM/DECXCPR)

Lane `feat/r60-terminal` off main `b0cec00` (pin
`52d4680`, terminal 95.8600 whole-frame). V1 judge
`terminal/{Terminal.tsx,vt.ts}` read as text at koko
`52d4680`.

## Paint diff (seeded vs reference-52d4680)

CI snaps (run 52402485736) vs
`parity/r5/reference-52d4680/terminal-{light,dark}`:
whole frame 96.07 / 95.65 (mean 95.8600, as reported).
Terminal pane region (726,46)-(1272,812): 99.11 light /
98.80 dark. Below the text only 27 / 25 bad px — fills,
geometry, cell metrics exact: ink rows and extents match
row for row in light (first line y113-123, pitch 21,
x759-1134); dark ink is heavier (extra fringe rows),
the shared glyph-weight AA residual, not a terminal
token. Header band 454 / 500 bad px is tab/icon AA
(dock header paint, 1px icon fringe at y61 vs ref y62),
outside terminal modules. No non-AA terminal paint
diff to fix; no parity gain claimed.

## Basics audit

Scrollback scroll (wheel declines to pane scroll on
normal screen, alt-screen arrows, shift bypass),
selection/copy/find, resize reflow (row identity
through reflow), menu keyboard nav (r42,
`term_menu_key`): all present with tests
(`selection_copy_find_and_mouse_wiring`,
`wrapped_command_marks_first_row_through_reflow`,
`pane_fit_and_resize_propagation`,
`scrollback_cap_and_paint_window`). The broken basic
was the new-pin one below.

## Landed

- Replay query guard (v1 52d4680 "[desktop]
  fix(terminal): never answer queries in replayed
  scrollback"): `terminal.output`'s `replay` flag now
  threads daemon parse -> `In::Output.replay` ->
  session `replaying` (embedded login terminal via
  `Session::feed(bytes, replay)` too). Query answers
  (DA, DSR, DECRQM, OSC 4/10/11/12 colour) go through
  `answer()`, muted in replay; the focus report is
  not an answer and still replies, as v1. Before this,
  a DA/DSR query retained in scrollback was answered
  on every attach, landing as stray input at the
  current shell.
- DECRQM to v1 `requestMode`: ANSI `CSI Ps $p` was
  unanswered and flag states were 1/0; now both forms
  answer with v1's table (1 set / 2 reset / 3 perm-set
  / 4 perm-reset / 0 unknown, incl. mouse-tracking,
  reverse-wrap, keypad, 1005/1015/1048 constants).
- DECXCPR `CSI ?6n` answered (`CSI ?row;colR`, raw
  grid coordinates, v1 `?n`); was dropped.

## Measured

Behaviour slice; seeded paint unchanged by
construction (seeded scenes carry no queries), no
parity gain claimed. Terminal 95.8600 vs `52d4680`
stands. New test `replayed_scrollback_answers_no_queries`
(replay silence across DA/DSR/DECXCPR/DECRQM/colour,
replay focus report, live answers incl. exact DECRQM
bytes); daemon fixture now sends `replay: true` and
expects it parsed. Local build skipped (RAM shared
with 11 lanes); CI is the gate.

## Left (named, not hidden)

- Header icon 1px fringe (dock paint lane), dark
  glyph-weight AA (shared text).
- §6 rest: account-menu keyboard nav, blink/overline
  paint, cursor inactive outline, Ctrl+2 /
  Ctrl+Shift+- keyChar, composed Ctrl+@ / Ctrl+_,
  SGR-pixels deviation, machine submenu/dock rows,
  menu anchor on resize; collapsed toast stack;
  real-kokod create/list/input still fake-daemon only.
- Not release-ready: unsigned, no device test.
