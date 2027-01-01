# Transcript (r85)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Copy flash in preview surfaces: r84's remaining list
named "copy flash in preview surfaces" (owed with
the other code leftovers). In v1 the same code fence
renders in preview surfaces (dock file/PR markdown,
Pal consult) as in the transcript, so its
`CopyAction` check flashes there too: press copies,
the glyph swaps to a green check labelled Copied
for 1.4s, then back. The port's `markdown_el`
carried no copy state, so preview paint always read
no stamp — pressing copy in a dock markdown file, a
PR description/timeline/report, or a Pal consult
copied the text but never showed the check, even
though the press already stamped the shared
`State.copied_at` and the poll already expired it
(`copied_tick`/`copied_pending` in `main.rs`).

Ported by threading the shared reader state
(`State.copied_at`) through every preview surface,
beside the details state r84 threaded:

- `transcript::markdown_el` takes `&CopiedAt` and
  passes `Some(copied)` to `block_el`, so code,
  suggestion, and diff fences in preview paint the
  flash on the same content key as the transcript:
  a fence copied in one surface reads copied in the
  other for the hold, as v1's shared row state does.
- Dock chain: `view` → `diff_pane`/`editor_pane`/
  `links_pane` → markdown diff body, markdown
  preview (+ task rows), PR markdown (description,
  timeline, inline comments, reports). `main.rs`
  passes `&s.copied_at`; Pal consult passes its own
  state's map. The PR head-commit local in
  `link_detail_pane` renamed `head_copied` so it no
  longer shadows the threaded state.
- Code wrap/expand still carry no preview state;
  only the copy flash moved.

No paint changes at rest: with no fresh stamp a
preview fence paints the copy glyph exactly as
before, so seeded parity frames are untouched.

Test: `preview_copy_flash_shares_reader_state`
(fresh stamp flashes on the fence's content key,
other keys and expired stamps do not; preview entry
point builds flashed and at rest). The r84 preview
details test now passes the copy state too.

## Verification, honestly

- Targeted check/test results are in the lane
  return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  run-in-terminal action, chunked paint in preview
  surfaces, diff full-patch dialog, persisted
  `expandCode` expansion.
- Everything else from r84's remaining list
  stands: TableBlock copy menu, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
