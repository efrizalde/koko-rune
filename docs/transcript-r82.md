# Transcript (r82)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Copied-check swap: r81's remaining list named
"copied-check swap" under code leftovers. In v1,
every `CopyAction` (`transcript/bubble.tsx`) swaps
its copy glyph to a green check (`T.check`,
tick-02) labelled "Copied" for 1.4s after a
successful clipboard write, then resets on a timer.
The port copied silently: the glyph and label never
changed, so a press gave no confirmation at all.

Ported in `src/transcript.rs` plus the state/poll
plumbing in `src/main.rs`:

- `CopiedAt` stamps (epoch ms per copy button) in
  `State::copied_at`, beside the other transcript
  row-state maps; `copied_tick` expires stamps on
  the poll and keeps it polling while one stands,
  standing in for v1's reset timer.
- Code fence, suggestion, and diff headers share
  `code_copy_button`; message footers (assistant
  and user hover) flash through `copy_button`; the
  tool-result card's Copy output flashes too (v1
  `CopyAction` with a label). Each swaps to the
  green check at the same glyph size and reads
  "Copied" while flashed.
- Preview surfaces (`markdown_el`) carry no row
  state, as with wrap/expand, so their copy buttons
  copy without the flash.

No paint changes at rest: without a fresh stamp
every frame paints as before, so seeded parity
frames are untouched. The known transcript eye
gaps stand as measured in r81: the backdrop row
was fixed in r79, and the remaining 94.16 is the
glyph-AA floor against v1's LCD refs, not geometry.

## Verification, honestly

- Targeted check/clippy/test results are in the
  lane return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Details leftovers: preview toggle.
- Code leftovers: unwrapped horizontal scroll,
  run-in-terminal action, chunked paint in preview
  surfaces, diff full-patch dialog, persisted
  `expandCode` expansion, copy flash in preview
  surfaces (above).
- Everything else from r81's remaining list
  stands: TableBlock copy menu, retry live
  countdown, `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
