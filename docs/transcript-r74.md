# Transcript (r74)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r73.md`: code leftovers (incl.
the 24px `IconButton` hit box), details
leftovers, TableBlock copy menu, retry countdown,
structured tool bodies, math/mermaid/svg, footer
glyph wiring, send-failed card.

## Gap fixed this lane

Two things, the first blocking the second:

- **r73 left main not compiling.** Commit
  `7759a3c` dropped the raw-bool `stretch`
  parameter from `code_ghost_button` and updated
  the header call site, but the `CodeMore` footer
  call still passed `true` — a type error on
  `origin/main` (`1f92ca2`), and the footer's
  stretch paint was gone with it. Restored as a
  two-variant `CodeGhostWidth` (`Inline` header /
  `Stretch` footer, `w_full`), keeping the
  no-raw-bool intent. The ghost hover/press
  washes also move to v1's kit values (ink 0.06 /
  0.09, `kit/controls.ts` at `4dcaca7`; was
  0.08 / 0.10).
- **The 24px `IconButton` hit box** for the code
  header wrap/copy actions. Before this lane both
  were bare 14px glyph boxes (radius 4 on wrap,
  none on copy, no hover). Ported from v1 at
  `4dcaca7` (`CodeHeader` in
  `apps/gpuix/src/transcript/markdown.tsx`,
  `CopyAction` in
  `apps/gpuix/src/transcript/bubble.tsx`,
  `kit/IconButton.tsx`, `CONTROL.sm` /
  `HEIGHT.sm` / `RADIUS.sm` in
  `kit/controls.ts`): 24px square, radius 8, glyph
  centred, ghost hover/press washes (0.06 / 0.09)
  at rest; wrap glyph 13 with the `active` accent
  tint (0.16 dark / 0.11 light, kept on hover as
  v1 does) while wrapped; copy glyph 13.5. The
  suggestion fence's copy button gets the same box
  (v1 `SuggestionBlock` uses the same
  `CopyAction`). Header height (38) and gap (6)
  are unchanged; the buttons now occupy the width
  v1 gives them instead of 14px.

Not ported here, named not faked: the copied →
green check swap (1.4s, `CopyAction`), hover
glyph ink lifting to `text`, focus-visible ring,
Enter/Space activation, press scale motion.

## Verification, honestly

- `cargo fmt` on the touched file, then
  `cargo fmt --check` clean.
- `ohmyrust audit --changed`: no new findings in
  the touched slice (pre-existing warnings only,
  e.g. `src/transcript.rs:2303` RAW_BOOL_PARAM
  outside this slice).
- `cargo check --tests` ran twice (540s, then
  ~440s before a runtime restart interrupted it)
  on this 1.5-CPU box with 12 lanes parallel and
  never reached a verdict on this crate; no
  check/test/clippy pass is claimed. CI on the
  branch (run 53065589178, queued at lane end)
  is the final judge.
- Header buttons widen 14px → 24px to match v1,
  so seeded frames with a code fence may shift a
  few pixels toward the reference; no parity
  number is claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  Enter/Space + focus ring on the toggles,
  copied-check swap, diff-fence header with
  wrap-on default and its chunking/collapse,
  run-in-terminal action, find jumping into a
  hidden chunk expanding it (v1 `expandCode`),
  chunked paint in preview surfaces.
- Everything else from r73's remaining list
  stands: details mid-line lifting/streaming
  tag-strip + preview toggle + keyboard,
  TableBlock copy menu, retry live countdown,
  `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
