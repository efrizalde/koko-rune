# r95 dock — commit history graph lanes, paging, keys, spoken count

Judge: koko v1 `2f5f43a` (v0.5.9). Dock 94.1829 across
14 frames vs `reference-2f5f43a`, history 93.96 light /
93.60 dark (`docs/parity-2f5f43a.md`). That doc eye-checked
the worst dock frames and found no geometry defect — the
seeded residual is glyph AA — and the history drop from
the old pin (94.19/93.84 vs `reference-4dcaca7`) is ref
capture noise: the two history refs are visually identical.
So this lane fixes the biggest *live* history deltas the
seeded frame cannot show, read against v1 at the pin
(`apps/gpuix/src/dock/CommitHistory.tsx` +
`commitHistory.ts` via `gh api`):

- The daemon lays out graph lanes over the unfiltered
  walk (`lane`, `lane_count`, `through`, `incoming`,
  `outgoing` on `GitLogEntry`); the port dropped them in
  `parse_history` and painted every row as a single
  straight lane. Branch/merge rows — the normal case in
  the All scope — showed no branches at all, and a root
  commit kept a dangling line below its node.
- Paging was a "Load older commits" button; v1 appends
  pages as the reader scrolls (`onVisibleRange` within
  five rows of the end) over a quiet "Scroll for older
  commits" / Working footer.
- Rows were mouse-only; v1 rows take focus and Down/Up
  moves the selection, Enter/Space selects.
- No spoken count; v1's `history-announcer` speaks the
  loaded count for a query or the All scope, and
  "Searching history." while the walk is pending, never
  the previous walk's count. Row labels also lacked
  author/short-hash/HEAD.
- The loading wait painted "Loading history…" text; v1
  is `Working` (sparkles beside "Loading history"), and
  the empty line sits at textSecondary 0.7 opacity.

Port (`src/dock.rs`, `src/dock_rpc.rs`): `CommitRow`
carries the five lane fields (defaults lane 0 /
lane_count 1 / empty, as v1's `??` fallbacks);
`graph_width` mirrors v1 (widest `lane_count` × 14, past
12 lanes the column drops and subjects shift left);
`graph_paths` mirrors `graphSvg` exactly (through lanes
full height, incoming cubic into the node, outgoing
cubic toward the parents) and paints on a Rune `canvas`
`Shape` at the shared width, HEAD node filled r4, other
nodes ring r3.2 stroke 1.6. A plain single-lane row
keeps the ref-tuned seeded paint byte-for-byte, except
the segments now follow incoming/outgoing, so the root
loses its dangling line. Rows are focusable, Down/Up
selects and focuses the neighbour, the label is v1's
"subject, author, short hash[, HEAD]", and the row key
is the full hash (v1 testId). The list loads the next
page within five rows of the scroll end; the footer is
v1's label/Working row. `history_spoken` mirrors v1 and
feeds a zero-size `history-announcer`; the pending flag
is the scope/thread half of v1's settled-walk check
(the query half is the raw-vs-debounced comparison, as
in v1). The empty wait paints the three Working
sparkles (8/11/8, accent) beside "Loading history".

Named deviations: sparkles rest lit (no stagger/shimmer
loop), the footer Working mark is the spinner glyph,
and scroll position is not restored across a search
clear or a tip-move refresh (v1 anchor restore + 5s
probe remain owed, as does virtualised row windowing).

Tests: `history_graph_and_spoken_match_v1` (width cap,
merge/fork/root path data, spoken matrix) and the
`parse_history` lane assertions in `dock_rpc`. Seeded
history paint is unchanged by construction, so no new
parity number vs `reference-2f5f43a` is claimed from
this lane. Not release-ready: unsigned, no device test.
