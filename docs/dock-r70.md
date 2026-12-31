# Round 70 dock: base-picker announcer

Lane `feat/r70-dock`, base `83b0844`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r69.md`
owed list ("Base-picker announcer … next spoken
surface in this pane"), v1 source at `4dcaca7` read
as text via gh api (`dock/Diff.tsx` DiffBaseMenu,
`kit/branchSpoken.ts`). No parity number vs
`4dcaca7` exists yet; none claimed here.

## Gap

The diff base menu painted its search field, paged
branch rows, and no-match row with no live region:
a screen reader heard nothing as the query narrowed
the list. v1 paints `diff-base-announcer` (role
status, aria-live polite, absolute 1x1 invisible)
right after the search field, fed by
`branchSpoken({query, matches, start, shown,
emptyText})`. The pure function was already ported
and tested in `src/spoken.rs` (`branch_spoken`,
r44) but unwired on this surface.

## Landed

- `base_spoken(query, matches, start)` in
  `src/dock.rs`: v1's exact call — shown is
  `min(BASE_PAGE_SIZE, matches - start)`, empty text
  is `No branches match "<trimmed query>"` (same
  words as the painted no-match row, no period).
  Browsing (blank query) stays silent; a query
  speaks "N branch(es) match(es) …" plus
  "Showing X to Y." when the page hides matches.
- Polite zero-size announcer (`diff-base-announcer`,
  v1 testId) in `base_menu`, after the search field
  and before the list, via `spoken::announcer`
  (absolute, out of flow) so menu geometry is
  unchanged. The menu only paints live
  (`!seeded` guard at the call site), so seeded
  scenes are unchanged by construction.
- Tests: browsing/blank silence, single match,
  paged slices (33–64, 65–70 of 70), and the
  no-match line, appended beside the r69 spoken
  cases. `branch_spoken` itself keeps its r44
  v1-case tests in `src/spoken.rs`.

## Owed still (named, not started)

- Archive entry tooltip + empty glyph, tab menu
  Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode), group label in
  the files header (r68/r69 list, unchanged).
- Next spoken surface in this pane: none named;
  audit v1 vs port for the next dock gap.

Gate: `cargo fmt` applied to touched files; no
full local clippy/test run in-lane (1.5 shared
CPUs, 12 lanes) — CI on push is the
compile/clippy/test gate, stated honestly.
Not release-ready: unsigned, no device test.
