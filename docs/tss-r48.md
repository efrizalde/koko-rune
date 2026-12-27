# R48 tasks/spaces/schedules behavior

Lane feat/tss-r48 (base origin/main f28121a; v1 judge
koko latest main re-verified `7d6028d` =
7d6028db3a54f758dffb2b936c56197fc121367b, read as text
via gh api: spaces/MoveToSpace.tsx, spaces/store.ts
`moveProjectToSpace`, spaces/ui.ts `EditorRequest`,
spaces/SpaceEditor.tsx create arm, koko-client
spaces.ts `SPACE_COPY`).

## Audit of the owed list at f28121a

- Tasks: drag reorder, structured `data.problem`,
  in-place title/body editing still owed; quick-add
  scope chip landed r47 (fed).
- Spaces: reorder/rail drag, logo/icon editor +
  upload, attention dots, per-space remembered chat,
  composer/notes/tasks/sessions scoping still owed;
  MoveToSpace "New space…" row + move Undo were owed
  — landed here.
- Schedules: account picking, fixed-machine picking,
  TimePicker popover, share, once-zone conversion,
  delete session choice still owed.

Smallest complete slice: finish MoveToSpace — the
"New space…" row and the moved toast's Undo are one
v1 unit (`moveProjectToSpace` + editor `moveProject`)
with real RPC already underneath (`spaces.create`,
`spaces.place`/`projects.update` fallback).

## Landed

- "New space…" row in the move dialog (v1
  `move-to-new-space`, plus glyph, separator above it
  when 2+ spaces as v1): opens the new-space entry
  carrying the project (`new_space_move`, v1 editor
  `moveProject`). Live commit queues
  `spaces.create {name}` with the move riding the call;
  the settle folds the created space active (existing)
  with no created notice, and main's palette fold then
  queues the real place into it with `offer_undo:
  false` (v1 `moveProjectToSpace(found, created,
  {undo: false})` then `switchSpace(created)`), whose
  settle toasts "Moved {project} to {space}". A refused
  create keeps the entry open with its error and the
  pending move, so a retry still moves. Seeded commit
  creates locally, moves the project in, switches, and
  notices the move. A plain new-space open clears any
  pending move.
- Move Undo (v1 toast action): `PlaceProject` carries
  `offer_undo`; a settled move whose origin space still
  exists offers Undo on the notice pill (v1 offers it
  only when the origin resolves). Pressing it moves the
  project back through the same optimistic
  `spaces.place`/fallback path with no Undo of its own
  (no chain), toasting the move back as v1 does. The
  Undo is bound to its notice text, so a replaced
  notice makes it inert and unpainted; dismissing the
  pill clears it; a refused move offers none and rolls
  back as before.

Seeded scenes unchanged by construction: no spaces
seeded, move dialog and Undo pill never paint, so no
parity % claimed and none re-measured.

Tests: move settle offers Undo, Undo moves back with
`offer_undo: false` and no chain, stale Undo inert,
live create carries the move and settles active with
no created notice, seeded create-then-move lands +
notices, plain open clears the pending move.

## Owed, named

Tasks drag reorder, structured `data.problem`,
in-place title/body editing; spaces reorder/rail
drag, logo/icon editor + upload, attention dots,
per-space remembered chat, composer/notes/tasks/
sessions scoping; schedules account picking,
fixed-machine picking, TimePicker popover, share,
once-zone conversion, delete session choice. Not
release-ready: unsigned, no device test.

Gate: ohmyrust audit 0 errors, fmt clean, clippy
`--all-targets -D warnings` clean, 641 tests pass.
