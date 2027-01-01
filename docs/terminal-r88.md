# Terminal r88 (paste guard)

Lane `feat/r88-terminal` off `11caac8` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/pasteGuard.ts`,
`pasteGuard.test.ts`, and `Terminal.tsx` (guard
invalidated on blur, window hide, unmount; both
`paste` and `pasteFrom` run through it) read as
text at `4dcaca7`. No paint changes, so no
parity snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs`, `src/rest.rs`)

Rune's paste was unguarded: the local clipboard
read is async, and its callback sent into
whatever session was active when it settled, so
blurring, hiding the window, or switching tabs
while the read was pending still landed the
text — possibly in a different terminal. Paste
from… likewise settled its text (and its error
notice) no matter what happened meanwhile. V1:
a paste belongs to the moment and surface it
was invoked on (#988).

- `Terminals` carries the guard epoch (v1
  `createPasteGuard`): `paste_ticket` captures
  it, `paste_fresh` is v1 `stale()` inverted,
  `invalidate_pastes` drops every pending paste.
  Blur (`focus_out`) and the transition into
  window-hidden (`set_window_visible`, reported
  per tick so only the edge invalidates) drop
  pending pastes; refocus/show never revives
  one, pasting again reads fresh.
- Local Paste captures ticket + invoking session
  and delivers through `send_raw_to` only while
  fresh, bracketed mode read from that session.
- Paste from… stores its ticket at the pick;
  a stale settle drops text, the empty-clipboard
  notice, and the error notice silently (v1
  `onError` only while fresh). The composer
  paste-from is not guarded, as v1 guards only
  the terminal surface.

Test: `paste_guard_matches_v1` (v1's blur/hide
cases plus steady-state visibility reports).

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
