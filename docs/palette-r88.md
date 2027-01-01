# Palette r88 (vs koko `4dcaca7` v0.5.8)

Base `11caac8`, branch `feat/r88-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` and
`apps/gpuix/src/nav/history.ts` at `4dcaca7`
(via `gh api`); closes the history-validity item
owed since `docs/palette-r74.md`.

## Gap

- v1 lists `go-back`/`go-forward` only when history
  can move to a valid entry
  (`canMoveNavHistory(history, delta, isNavEntryValid)`,
  Palette.tsx:291,297). `isNavEntryValid`
  (history.ts:134) drops a thread entry whose thread
  is gone once the lists have loaded
  (`status === 'open'` and projects/threads
  non-empty), keeps it while unloaded, keeps
  archived threads, and keeps a delegated child
  (`getNav().children[id]`). Moving skips invalid
  entries (`findNavTarget`, history.ts:96).
- koko-rune's `NavEntry` carried only a flat thread
  index, so validity was surface-identity only: the
  rows painted for a deleted thread, and Back landed
  on whatever thread had taken (or clamped into)
  that index.

## Landed

- `NavEntry` gains `thread_id: Option<String>`,
  recorded only on the home thread surface (v1
  entry kinds: pages/drafts name no thread).
  `nav_entry_valid` in `src/rest.rs` ports
  `isNavEntryValid`: unloaded lists
  (`Conn::Connected` with projects/threads) drop
  nothing, a listed thread (archived included) or a
  `toast_children` child stays valid, a deleted
  thread's entry does not.
- Palette Go back/Go forward gating and
  `go_back`/`go_forward` both skip invalid entries,
  so a gone-only stack paints no row and Back walks
  past it to the older valid entry. Landing
  resolves the recorded thread id to its current
  flat index, so list reorders under a standing
  stack no longer land on a neighbour; the clamped
  index remains the unloaded fallback.
- Seeded palette scene unchanged: its back entry
  now names the previous seeded thread, still
  valid, still paints Go back.

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model).
- v1 conditional Suggested rows not yet listed
  here: Switch to recent thread (needs the
  thread-switcher MRU), project
  folders/repositories (no dialog yet — rows would
  be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note
  while on the notes page, and New thread's caps
  dropping on that page).
- Draft entries record no project, so v1's draft
  arm (drop when its project is gone) is not
  checked; a child entry lands on its recorded
  flat index (the parent surface), not the child.
- Titlebar forward arrow still dims by stack
  emptiness only, not movable/valid entries.
- Themes group still omits v1's Live background
  row (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope
  spans machines (federation slice, with the
  machine filter).

## Verification

`rustfmt` on the touched files; extended
`palette_page_gating_matches_v1` (gone-only stack
paints neither row once loaded, Back skips the
gone entry to the older valid one and discards it,
child entry stays valid, unloaded lists drop
nothing). Targeted test result in the lane return;
full gates left to CI per lane rules (1.5 shared
CPUs, 12 lanes).
