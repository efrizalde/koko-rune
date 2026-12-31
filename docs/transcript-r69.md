# Transcript (r69)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r68.md`: TableBlock copy button,
retry countdown, structured tool bodies, suggestion/
details/math/mermaid/svg, footer glyph wiring, code
wrap toggle, send-failed card.

## Gap fixed this lane

Table parsing/alignment, the prerequisite half of the
owed TableBlock work, ported 1:1 from v1
`packages/koko-client/src/tableCopy.ts`
(`splitTableRow`, `delimiterAlignments`, `tableAt`)
at `4dcaca7`, all in `src/transcript.rs`:

- `split_table_row`: rows split on unescaped pipes
  only; `\|` is a literal pipe in its cell (the old
  `trim_matches('|').split('|')` split escaped pipes
  and ate pipes at cell edges). Empty leading/trailing
  ends drop, cells trim, as v1.
- `delimiter_aligns`: a second row of `:?-+:?` cells
  matching the header count sets per-column alignment
  (`:---` left, `:---:` centre, `---:` right) and
  drops out. A body row holding `---` is data and is
  no longer dropped (the old `contains("---")` check
  deleted any such row).
- `table_block`: body rows pad to the header width,
  extra cells drop (v1 `tableAt`); no delimiter keeps
  every row padded to the widest, all left.
- Paint: centre/right cells pad both sides and sit at
  their edge (`items_center`/`items_end`); left keeps
  the seeded pl12 exactly, so seeded left-aligned
  tables are unchanged.

Test: `table_aligns_escaped_pipes_and_padding`
(alignment + escaped pipe + pad/truncate, `---` body
row kept, no-delimiter padding).

## Remaining, exactly

- TableBlock copy menu (v1 `TableBlock.tsx`): hover/
  focus-revealed 26px trigger at top-right, menu of
  Markdown/CSV/HTML/Spreadsheet (`tableCopyPayload`
  serializers incl. `cellText`/`cellHtml`, formula
  guard), copied-check swap, failure problem row.
  Needs hover/menu/copied state in `State`
  (`src/main.rs`), outside this lane's file scope;
  the serializers can now build on the aligned parse.
- Everything else from r68's remaining list stands:
  retry live countdown, `ToolPreviewBody` structured
  bodies + result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, markdown suggestion/
  details, math/mermaid/svg renderers, chat-link
  preview dialog width, footer fork/edit/pin/branch/
  regenerate wiring, code-fence wrap toggle,
  send-failed card.
