# Transcript (r84)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Details preview toggle: r83's remaining list named
"Details leftovers: preview toggle" (owed since
r71). In v1 the same `DetailsBlock` renders in
preview surfaces (dock file/PR markdown, Pal
consult) as in the transcript, so its disclosure
presses and keyboard-stops there too. The port's
`markdown_el` carried no row state, so a preview
`<details>` painted its `open` default forever and
its toggle had no press — a closed block in a dock
markdown file or PR description could never be
opened.

Ported by threading the shared reader state
(`State.details_open`, keyed by content as before)
through every preview surface:

- `transcript::markdown_el` takes
  `&DetailsOpen` and passes it to `block_el`, so
  the toggle gains its press + keyboard stop and a
  stored toggle wins over the `open` default
  (`details_expanded`, extracted and tested).
- Dock chain: `view` → `diff_pane`/`editor_pane`/
  `links_pane` → markdown diff body, markdown
  preview (+ task rows), PR markdown (description,
  timeline, inline comments, reports). `main.rs`
  passes `&s.details_open`; Pal consult passes its
  own state's map. Same content key as the
  transcript, so a block toggled in one surface
  reads toggled in the other, as v1's shared
  row-state does.
- Code wrap/expand and copy flash still carry no
  preview state; only the details toggle moved.

No paint changes at rest: with no stored toggle a
preview block paints its `open` default exactly as
before, so seeded parity frames are untouched.

Test: `preview_details_toggle_shares_reader_state`
(stored toggle wins both ways over the default;
preview entry point builds closed and reader-open).

## Verification, honestly

- Targeted check/test results are in the lane
  return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  run-in-terminal action, chunked paint in preview
  surfaces, diff full-patch dialog, persisted
  `expandCode` expansion, copy flash in preview
  surfaces.
- Everything else from r83's remaining list
  stands: TableBlock copy menu, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
