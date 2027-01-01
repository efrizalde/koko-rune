# Transcript (r79)

v1 judge: `4dcaca7` v0.5.8. Evidence:
`parity/transcript/reference-4dcaca7/` rich-bottom
frame, palette/find frames in `parity/r5/`, dock
frames in `parity/dock/`, eye-diffed against the
seeded scenes at 1280x820.

## Gap fixed this lane

The known eye gap: the transcript backdrop sat one
edited-file row high. The seeded Tail/Palette framing
painted the previous turn's edited-files card as rows
1..4 with its top at y60 (dividers 105/150, bottom
195); the 4dcaca7 refs scroll the card header off but
keep all four file rows (dividers 80/125/170, bottom
215, first row top 34 clipped under the titlebar).
Everything below rode ~24px high with it: footer ink
210 vs ref 233, body ink 333 vs 356, last turn's card
378..617 vs ref 402..641. The Dock framing was the
same one row short (rows 2..4, bottom 149 vs ref
rows 1..4, dividers 79/124, bottom 169, tail card
top 402).

Ported in `src/transcript.rs` only:

- `edited_card` takes an explicit `header` flag, so a
  headerless slice can start at row 0; the last turn's
  card keeps its header.
- Tail/Palette paint rows 0..4 headerless at
  `mt(-13)` (first row top 34, clipped by the scroll
  viewport like v1's scrolled card), gap to the 9:15
  footer 4 -> 8. Prev card bottom lands 215, last
  card top 402.
- Dock paints rows 1..4 at `mt(-14)` (first row top
  33), gap 6 -> 10. Prev card bottom lands 169, tail
  card top 402.

This is the shared backdrop behind the transcript,
palette, find, projects and dock/terminal seeded
frames, so those surfaces' backgrounds move onto the
ref geometry together; no live-thread layout changes
(`Slice::Live` untouched).

## Verification, honestly

- Geometry measured off the ref PNGs (divider/bottom
  rows at x700 Tail, x500 Dock) and off the pre-fix
  seeded snap; targeted test/clippy/snap results are
  in the lane return, CI is the final judge.
- No parity number is claimed from this lane; the
  next measure round owns the number.

## Remaining, exactly

- Details leftovers: preview toggle + keyboard on
  the disclosure.
- Code leftovers: unwrapped horizontal scroll,
  Enter/Space + focus ring on the toggles,
  copied-check swap, run-in-terminal action, find
  jumping into a hidden chunk expanding it (v1
  `expandCode`), chunked paint in preview
  surfaces, diff full-patch dialog.
- Everything else from r78's remaining list
  stands: TableBlock copy menu, retry live
  countdown, `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
