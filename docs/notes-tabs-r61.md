# Notes tabs — r61 lane

Base `032b233` (pin `fcd3d08`). v1 judge:
`notes/tabs.ts` + `notes/store.ts` + `notes/EditorBar.tsx`
(spec in `docs/v1-52d4680-delta.md` slice 3; notes-dark
94.94, worst-3 vs `reference-fcd3d08`).

## Landed

- `src/notes_tabs.rs`: pure strip model — pinned gallery
  (`active == None`) + unique open note ids, close with
  right/left/gallery neighbour handover, close
  others/right/all, closed-tab stack capped 30 with
  reopen-at-index (batch closes reopen leftmost first,
  deleted/already-open skipped), Ctrl+Tab cycle through
  the gallery, mod+1..9 (1 gallery, 9 last), prune on
  list reconcile, `koko.notes.tabs` stored form with
  legacy `koko.notes.lastOpenId` migration.
- Dock: editor follows the active tab (gallery = list,
  Back selects gallery and keeps the tab open), strip
  persisted to `device-prefs.json` on every change and
  read once live, list settle prunes gone tabs and
  syncs the editor, new note opens as a tab.
- Title bar: NotesBar strip replaces the thread pill
  while the Notes pane is in view (seeded scenes paint
  the pinned gallery too) — gallery pill, divider, note
  tabs (project dot / hollow Global ring, save-error
  dot, close x, 180 max width, truncate), trailing `+`
  only while a note tab is active.
- Keys routed only while notes in view (settings /
  palette / dialog / terminal guards): Ctrl+Tab,
  Ctrl+Shift+Tab, mod+1..9, mod+W, rebindable Reopen
  tab chord reopens a closed note tab.
- Right-click tab menu (gallery: others/all; note tab:
  Close tab / other tabs / tabs to the right / all
  tabs, disabled at the ends) via the shared sidebar
  menu overlay.

## Gaps, named

- EditorBar actions row (gallery Search/Display/New
  note, note Pin/Share/More) not in the title bar; the
  dock pane keeps its own header actions.
- Esc blur-editor-and-stay: no blur verb in the rune
  Tx surface used here; Esc still falls to nearer
  claims / stop-turn.
- Conflict dot: editor has no conflict state, only
  save-error paints the dot. Autosave never flickers
  (no dirty dot), per v1.
- No drag reorder, no middle-click close, no tab
  overflow scrolling — strip truncates at 180/tab and
  can overflow the title bar with many tabs.
- Parity not re-measured in this lane (refs/parity are
  the coordinator's); seeded dock-notes now paints the
  gallery strip instead of the thread pill, which is
  the visual change aimed at notes-dark.
