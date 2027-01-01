# Round 82 dock: live editor syntax highlighting

Lane `feat/r82-dock`, base `2c0b3ae`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/parity-r81.md`
(dock-editor-dark 93.56, worst 48-set frame; the dock
region itself measures 96.25, the transcript backdrop
drags the whole frame), v1 source at `4dcaca7` read as
text via gh api (`apps/gpuix/src/dock/FileEditor.tsx`:
native syntax document reparsed as the text changes,
painted over the editable field; `Explorer.tsx`
`FileCode` for the read-only twin).

## Gap

The seeded and read-only editor rows paint the
`highlight` classes, but the live editable buffer
painted plain text ink — the stale comment claimed
Rune had no syntax spans in a field. Rune's
`El::spans` paints per-frame styled byte ranges over a
`text_input` without mutating the `TextEdit`, so the
live editor was the one editor surface that did not
look like v1 (editor-dark priority: the densest,
worst-scoring dock frame is exactly this surface,
highlighted in the ref).

## Landed

- `src/dock.rs`: `editor_spans` runs the existing
  per-line `highlight` over the whole buffer and
  offsets each span to buffer bytes; the editable
  field paints them with `.spans(...)`. The
  `TextEdit` stays plain, so typing, undo, dirty
  derivation, and save see no marks. Plain code ink
  now matches `code_line` (dark dim 0.94, light
  alpha 0.985) instead of the raw text token.
- Test: `editor_spans_offset_each_line_into_the_buffer`
  (comment line, second-line offsets, empty buffer).

Seeded scenes are untouched (they paint `code_line`
rows, not the field), so no parity number vs
`4dcaca7` is claimed from this lane; the gain is the
live editor matching the highlighted ref surface.

## Owed still (named, not started)

- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint the seeded/read-only rows
  already use, so live and read-only now agree with
  each other, not yet with v1 on non-Rust files).
- Linux login-shell PATH refresh for editor
  detection; remote-machine guard on the open-in
  chord/menu group.
- PDF Reload row and PDF folder-only breadcrumb (no
  PDF preview in the port); Reveal folder icon with
  a menu-icon pass; Send-to row; remote-file
  download before open/reveal/copy with the remote
  menus.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Archive entry visual hover tooltip, tab menu
  Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode yet), group label in
  the files header (r72-r81 lists, otherwise
  unchanged).

Gate: `cargo fmt` clean on the touched file; targeted
check/test result in the lane report. CI on push is
the full compile/clippy/test gate; no CI-green claim
here. Not release-ready: unsigned, no device test.
