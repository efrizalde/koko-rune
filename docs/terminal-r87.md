# Terminal r87 (screen-reader mirror and announcer)

Lane `feat/r87-terminal` off `d63e6eb` (judge
koko `4dcaca7` v0.5.8 = pin). r86 left the
suggested-command bar, which still needs the
transcript insert path threaded through; this
picks the next real divergence: the terminal
grid had no screen-reader exposure at all.
Evidence: v1 `apps/gpuix/src/terminal/
screenReader.ts`, `screenReader.test.ts`, and
`Terminal.tsx` (the `terminal-output` mirror,
`terminal-announcer` live region, caret
aria-description, Up/Down recall) read as text
at `4dcaca7`. The mirror and announcer are
zero-size and out of flow, so no parity snap;
terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs`, `src/rest.rs`)

Rune painted styled runs a reader cannot
navigate: no readable lines, no announcement
of new output, no caret line, and concealed
(SGR 8) cells had no readable form to blank.
V1 mirrors the visible lines as plain text and
announces newly completed lines politely:

- `readable_lines` ports `visibleTerminalLines`
  over the mounted paint window: trailing blank
  rows dropped, a finished command's row names
  its exit code (`$ false (exit code 1)`), and
  concealed or unwritten cells read as spaces,
  never their characters.
- The pane mounts the zero-size `terminal-output`
  log (one `text` child per mounted line, blank
  as a space) and the shared polite
  `terminal-announcer`, exactly where v1 puts
  them; pane geometry unchanged.
- Completed lines announce through the live
  region, watermarked by line id from the blank
  screen at session creation and reset on tab
  select (v1 mount), so scrolling, resizing or
  switching tabs never re-announces old output.
  The prompt row never announces; batches
  coalesce 600 ms and speak the last three
  lines capped at 600 UTF-16 units (v1
  `announcementText`; a cut through a surrogate
  pair drops the split character where JS keeps
  a lone surrogate).
- `caret_line` ports `caretLine`: wrapped rows
  joined, offset in characters, concealed cells
  blank. The screen carries it as its accessible
  description (`Current line: …, caret offset
  N`, v1 aria-description), attached before any
  child mounts so it lands on the screen, not
  the line field inside it.
- Plain Up/Down at a shell prompt remembers the
  caret line; when the shell redraws a changed
  line it announces once after 120 ms, and a
  recall never answered expires after 1.5 s.
  Alternate-screen and mouse-tracking programs
  keep their current behaviour, as v1.

Test: `screen_reader_matches_v1` (v1's mirror,
announcer, bulk-cap, caret, concealed,
exit-code and recall cases through a live
session).

## Verification

- `rustfmt --edition 2024` on the touched files,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push (results recorded
  in the lane report; CI is the heavy gate).

## Left (named, not hidden)

- The suggested-command bar (v1 `suggestion.ts`
  + `terminal-suggestion`) is still absent: no
  marker registry, no bar, no key-ends clearing.
  It needs the transcript insert path threaded
  through, so it is its own slice.
- Notice naming has no machine name to append
  (r85). Dark glyph-weight AA (shared text);
  header icon fringe (dock paint). SGR
  blink/overline unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
