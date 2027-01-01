# Palette r78 (vs koko `4dcaca7` v0.5.8)

Base `86aba80`, branch `feat/r78-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`); r77's owed items are all blocked on
missing models (space logo, thread-switcher MRU,
folders/repositories dialog, notes/pulls pages,
pending-child signal, live backdrop), so this closes
the next real gap found beside them in `threadItems`.

## Landed

- **Thread-row leading icon is v1's.** v1 paints a
  running thread with `WorkingGlyph`, any other with
  `palAvatar(thread.id, 15) ?? <ProviderMark
  kind={thread.provider.kind} size={15} />`; archived
  rows paint `palAvatar ?? archive`. koko-rune painted
  the Claude asterisk (`MARK`, claude ink) on every
  local thread row whatever its provider or status,
  and the Pal avatar at 14. Local thread rows (project
  threads and recents) now carry a `PaletteThreadIcon`:
  `Working` paints the existing `WORKING_RING` at 14 in
  the sidebar's WorkingGlyph ink (`#276ED2` light /
  `#6AA7F4` dark) and beats the Pal avatar, as v1;
  `Provider(kind)` paints the Pal avatar at 15, else
  the existing `settings::provider_mark(kind, 15)`
  (brand mark, bot fallback for unknown kinds, as v1
  `ProviderMark`). Archived rows keep the archive
  glyph with the Pal avatar now at 15. Seeded palette
  scene unchanged: thread rows sit below the fold.

## Still owed (honest)

- Daemon history rows (message-hit appends) carry no
  provider/status in `HistoryRow`, so an unlisted hit
  still paints the asterisk instead of v1's
  Working/ProviderMark; that arm waits on the
  `threads.search` parse carrying `provider.kind` and
  status. The breathing animation on WorkingGlyph is
  not painted (still glyph, as in the sidebar).
- Space tile is the initials arm only (no `logo` model);
  space caps ignore macOS/rebound chords.
- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no dialog yet —
  rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note while
  on the notes page); pending-child arm of
  `canMarkUnread`.
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).

## Verification

`cargo fmt` on the touched file; new test
`palette_thread_rows_carry_v1_leading_icon` (running →
Working despite a provider, idle project/recents rows →
Provider with their kind, Suggested rows carry none,
archived row keeps the archive glyph). Targeted test
result in the lane return; full gates left to CI per
lane rules (1.5 shared CPUs, 12 lanes).
