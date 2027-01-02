# r93 transcript — list markers

Gap vs koko v1 pin `4dcaca7` (v0.5.8): `list_item`
knew only `- `/`* ` bullets and `N. `/`N) ` ordered
items with exactly one space. So a `+ ` bullet list
painted as joined prose, a tab after any marker did
the same, an empty item (`-`, `1.`) stayed prose,
and a marker change mid-list (`- a` then `+ b`, or
`1. a` then `2) b`) merged into one list instead of
starting a new one with its own start number.

v1 evidence: `apps/gpuix/src/transcript/markdown.tsx`
at `4dcaca7` — `STRUCTURAL_LINE` admits
`[-+*](?:[ \t]|$)` and `\d{1,9}[.)](?:[ \t]|$)` as
list structure left to the native GFM renderer, and
the reference-definition strip uses the same
`[-+*]` marker set. The port's own preview scanner
(`src/markdown_preview.rs` `is_list_item`, from v1
`LIST_ITEM`) already knew `+`; only the transcript
block parser lagged. Marker-change splitting is
CommonMark, which the native renderer follows.

Port (`src/transcript.rs` only): `list_item` accepts
all three bullet markers, a space/tab or end of line
after bullet and ordered markers, and returns the
marker byte; `parse_blocks` continues a list only on
the same marker, so a changed bullet/delimiter (or
bullet after numbers) opens a new `Block::List`.
Paint is untouched — bullets already share the
marker column, ordered starts already renumber.
Preview surfaces share `parse_blocks`, so they lift
the same lists.

Test: `bullet_markers_lift_like_v1` covers `+`
bullets, tab separators, empty bullet/ordered items,
bullet- and delimiter-change splitting (second list
keeping its start), and no-separator lines staying
prose.

Residual transcript gaps: fences inside quote/list
prefixes, nested lists, indented code blocks, link
reference definitions painting as prose.
