# Palette r79 (vs koko `4dcaca7` v0.5.8)

Base `ffd21ee`, branch `feat/r79-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` +
`nav/paletteTabs.ts` + `packages/koko-client/src/types.ts`
at `4dcaca7` (via `gh api`). This closes r78's first
owed item, the one not blocked on a missing model.

## Landed

- **Unlisted daemon message hits wear v1's thread
  icon.** v1 `activePaletteThreads` lists an unlisted
  hit's own thread, so `threadItems` paints it
  `WorkingGlyph` when `status === 'running'`, else
  `palAvatar(thread.id, 15) ?? <ProviderMark
  kind={thread.provider.kind} size={15} />`.
  koko-rune dropped `provider`/`status` in the
  `threads.search` parse, so such a row painted the
  Claude asterisk (`MARK`) whatever its provider.
  `HistoryRow` now carries `provider_kind`
  (`thread.provider.kind`, empty when unreported —
  `provider_mark`'s bot fallback covers it, as v1)
  and `running` (`status == "running"`), and the
  appended hit row carries the same
  `PaletteThreadIcon` as a local row (Working beats
  the Pal avatar, Pal avatar beats the mark, both
  at the existing paint arm). Archived rows parse
  the fields too but still paint the archive glyph,
  as v1. Seeded palette scene unchanged: no daemon
  history in the snap.

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model); space caps ignore macOS/rebound chords.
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
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).

## Verification

`cargo fmt` on the touched files; targeted tests
`parse_thread_history_merges_like_v1` (provider kind
+ running parse) and
`palette_message_hits_upgrade_and_append` (idle
unlisted hit → Provider, running → Working).
Results in the lane return; full gates left to CI
per lane rules (1.5 shared CPUs, 12 lanes).
