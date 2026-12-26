# Dock r36 — file preview kinds + artifact open/share

Lane `feat/dock-r36` off `origin/main` `176bad9` (r35 merge).
Judge: v1 `dock/previewFiles.ts` + `dock/FilePreview.tsx` +
`dock/Artifacts.tsx` (read at `8e4c057e` audit checkout;
behaviors-left §4 items: table/SVG/HTML/RTF preview kinds,
artifact Open in Claude / Share painting the URL as a notice).

## Landed

- `src/file_preview.rs`: port of v1 `previewFiles.ts` parsers
  with the same bounds and error copy —
  - `preview_kind` (markdown/table/svg/html/rtf);
  - `parse_table` (CSV/TSV quoted fields, BOM, ragged pad,
    32-column / 50k-row caps), `sort_table_rows` (numeric,
    natural, stable, empties last), `selected_cells_tsv`
    (flatten + formula guard);
  - `parse_html_preview` (inert blocks: title→h1, headings,
    lists with markers/depth, quote, pre, table+caption,
    rule, img alt; script/style/iframe/svg/form subtrees and
    every attribute dropped; entities decode once; 2000-block
    / 500-row caps);
  - `parse_rtf_preview` (styled runs bold/italic/underline/
    strike/small, skip destinations, `\*` ignorable groups,
    hidden text dropped, `\u` + fallback skip, `\'xx` hex,
    `\bin`, 2000-paragraph / 500k-char / depth caps).
  - Unit tests mirror v1 `previewFiles.test.ts` cases.
- Dock editor: every preview kind opens in Preview with a
  Preview/Source toggle (Raw for tables, v1 labels); table
  grid paints header sort (↑/↓ toggle, page reset), 100-row
  pages with Previous/Next, click + Shift+click rectangle
  selection with footer count/notes, Copy button writing TSV
  through the existing clipboard chain with an inline failure
  line. HTML/RTF paint v1 block geometry + read-only footers.
- Artifacts: Open in Claude and Share and versions now call
  the real external opener (`open_url_pending` drained in the
  frame tick via `tx.open_url_then`, same seam as the account
  sheet) instead of painting the URL as a notice; failure
  paints "Could not open the artifact page." in the pane.

## Named deviations / still owed

- SVG preview paint: v1 draws through the transcript SVG
  whitelist rasterizer, which Rune does not have. `.svg`
  opens in Preview and names "Couldn't preview this SVG …
  Switch to Source" (v1's undrawable arm copy) instead of
  painting raw markup. Rasterizer is the owed piece.
- Table copy chord: v1 Ctrl/Cmd+C + arrow-key selection has
  no dock key seam yet; selection + Copy button cover the
  behavior, keyboard nav owed. Drag-extend selection owed.
- RTF codepages other than windows-1252/UTF-8 decode as
  latin-1 (v1 TextDecoder covers shift_jis/gbk/etc.).
- Per-file Preview/Source pref persistence and wrap-lines
  pref (behaviors-left §4) untouched; PR/issue detail and
  artifact webview ticket untouched (disjoint lanes).
- Seeded scenes unchanged by construction (preview kinds and
  artifact open are live-only paths; seeded editor/artifacts
  paint the same), so no Δ8 claimed — no v1 ref frame for
  these surfaces.
