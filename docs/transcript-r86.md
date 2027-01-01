# Transcript (r86)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Code wrap/expand in preview surfaces: r85's
remaining list named "chunked paint in preview
surfaces" among the code leftovers, and r85 itself
noted "Code wrap/expand still carry no preview
state". In v1 the same code fence renders in
preview surfaces (dock file/PR markdown, Pal
consult) as in the transcript, so its wrap toggle,
chunk expand (header Show more/less, footer
`CodeMore`), and diff collapse all press there on
the shared `useRowState` content key. The port's
`markdown_el` passed no wrap/expanded/collapsed
state, so preview fences always painted whole and
unwrapped (diffs whole, wrapped, open) with inert
toggles and no Tab stop — a long fence in a dock
markdown file or PR body could never chunk, wrap,
or fold, and a fence wrapped/expanded in the
transcript read untouched in preview.

Ported by threading the shared reader state whole,
beside the details state r84 threaded and the copy
flash r85 threaded:

- `transcript::ReaderState` bundles the five shared
  maps (details, wrap, expanded, diff-collapsed,
  copied) so preview surfaces thread them in one
  argument instead of map by map; `markdown_el`
  passes all five to `block_el`, so code and diff
  fences in preview chunk, wrap, expand, and
  collapse on the same content key as the
  transcript: a fence toggled in one surface reads
  toggled in the other, as v1's shared row state
  does.
- Dock chain: `view` → `diff_pane`/`editor_pane`/
  `links_pane` → markdown diff body, markdown
  preview (+ task rows), PR markdown (description,
  timeline, inline comments, reports), now taking
  `&ReaderState` where they took details + copied.
  `main.rs` passes the state's five maps; Pal
  consult passes its own state's.
- `stored_toggle` extracted for the stored-toggle
  lookup code and diff fences share (surface
  default when unpressed), replacing five inline
  copies; stale "preview surfaces carry no row
  state" comments updated.

Paint at rest changes only where v1 chunks: a
preview fence longer than one `lineChunks` piece
now paints its first piece with Show more /
`CodeMore` instead of the whole fence, exactly as
the transcript (and v1) does. Short fences paint
as before.

Test: `preview_code_wrap_expand_shares_reader_state`
(long fence chunks; stored wrap/expanded/collapsed
win over the surface defaults on the fence's
content key, other keys and no-state read the
default; preview entry point builds chunked at
rest, wrapped + expanded once stored, and with a
collapsed diff). The r84/r85 preview tests now pass
the bundled state too.

## Verification, honestly

- Targeted check/test results are in the lane
  return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  run-in-terminal action, diff full-patch dialog,
  persisted `expandCode` expansion.
- Everything else from r85's remaining list
  stands: TableBlock copy menu, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
