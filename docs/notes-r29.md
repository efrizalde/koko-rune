# Notes/palette r29 (vs koko `04b022b`)

Base `e694663`. V1 judge: `apps/gpuix/src/notes/store.ts`,
`notes/Overlays.tsx`, `notes/session.ts`, `dock/Notes.tsx`,
`nav/Palette.tsx` (noteItems), `shared/state/notesModel.ts`
at `04b022b`.

## Became real

- Palette Notes group rows: loaded notes (not deleted,
  in-space), newest first, 50 bounded, `title || Untitled`,
  keywords `title + preview`; row opens the note editor.
  Palette open loads the list (`ensure_notes`) even if the
  Notes tab was never opened; `notes.changed` refreshes a
  loaded list.
- Palette New note: `notes.create{scope, project_id, "",
  ""}` in the context project (or global), editor opens on
  settle (v1 `newNote`). No notice-only intent.
- Palette Capture note / Ctrl+Shift+N / dock `+`:
  quick-capture overlay (576 card, scope menu Global +
  in-space projects, title/body, Esc or Cmd/Ctrl+Enter
  saves, Discard drops, empty draft just closes). Save is
  `notes.create` with typed title or `titleFromText(body)`;
  refusal keeps the draft and names itself; settle closes
  with "Note saved".
- Open Notes selects the dock Notes tab (was: dock opened
  on whatever tab was active).
- Dock note rows press-open the editor (`notes.get{id}`),
  title + body fields, 500ms debounced autosave
  `notes.update{id, expected_revision, title?, body}`
  (title omitted for thread notes, v1 session), typed-
  during-save stays dirty, Back flushes. Dock `+` no longer
  creates an empty note immediately (v1 opens quick).
- Saved thread note loads the compact editor in place
  instead of painting its preview; first-save autosave
  swaps straight into it.

## Still owed (named, not faked)

- No Notes page/gallery (v1 `goPage('notes')` surface):
  Open Notes / "Show all in Notes" land on the dock pane;
  Show-all refreshes and says so in the notice pill.
  Filters, display, search, pin/delete/restore/move,
  recently-deleted, outline, thumbnails all wait on it.
- Editor is plain markdown text fields: rich formatting,
  slash menu, images/assets, checklist toggling, merge/
  conflict session behaviour (v1 `notes/session.ts`
  three-way merge + retry backoff) not ported. Autosave
  conflict surfaces as an inline error and re-arms.
- Quick draft is not persisted across restarts (v1
  `koko.notes.quick`); scope home uses context project
  only (v1 `resolveNewNoteHome` filter/open-note legs need
  the Notes page state). "Note saved" has no Open action
  (notice pill has no actions yet).
- Federation/home-client routing for global notes and
  all-machines list (v1 store) not ported; single daemon.
- Seeded parity scenes unchanged (notes pane seed paints
  as before; editor/quick are live-only).
