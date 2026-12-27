# R53 tasks/spaces/schedules: space switch semantics + attention dots

Lane `feat/tss-r53` off `origin/main` `4ac3d56` (r52
merged). v1 judge koko `7d6028d` re-verified latest at
lane start (`efrizalde/koko` main = pin/refs/bundled
kokod, no chase owed), read as text via gh api:
`spaces/{current,RailSpaces,SpaceLogo,SpaceEditor,store}.ts(x)`,
`schedules/{SchedulesPage,store}.ts(x)`,
`tasks/{TaskList,store}.ts(x)`, `theme.ts` (`taskReview`).
Audit base `docs/tss-r52.md` owed list.

## Audit of the owed list at 4ac3d56

- Tasks: drag reorder + CarryGhost, BatchChips popovers,
  tray pickers still need drag/popover substrate.
  Cmd/shift mouse pick is landable (`Tx::mods` reaches
  press handlers) but small; board hover checkbox is
  already always painted here, unlike v1's dimmed rest
  state.
- Spaces: reorder landed r51 (+ rail menu). Logo/icon
  editor is the biggest remaining surface but needs the
  31-glyph identity set, which this repo does not carry
  (each icon is a hand-copied SVG) plus image upload;
  painting initials for a stored icon would fake it.
  Attention dots, per-space remembered chat, switch
  feedback and follow were whole-owed and landable:
  switching only flipped `active_space`, leaving the
  other space's chat open behind the page, and pressing
  the active tile did nothing (v1 goes Home).
- Schedules: duplicate, fixed-machine and account
  picking, TimePicker columns landed r46-r52. Share is
  one RPC (`schedules.share {id}` + toast, menu item
  when not repo-shared) but small; once-zone conversion,
  move offer/always-on, delete session choice, picker
  popovers still owed.

Biggest complete slice: space switch semantics
(remembered chat + follow + activate-Home) with the
rail attention dots and active pill from the same
`RailSpaces`/`current.ts` recording.

## Landed

- `SpaceView` (thread id | draft + optional project)
  held per space in `Rest::space_views`, persisted in
  `space-prefs.json` beside the active id (`space-views`,
  tolerant read: malformed entries drop). Seeded/test
  state still writes nothing; seeded thread rows have
  no daemon id, so a seeded chat remembers as a free
  draft (named, local-only path).
- `switch_space` (v1 `switchSpace`): remembers the
  leaving chat when it belongs to the previous space,
  closes Settings/palette, keeps the page, swaps in the
  target space's remembered chat — else its first
  project's draft, else a free chat (`chatOf`). A stale
  or remote-machine remembered thread falls back the
  same way. Quiet select (`select_thread_quiet`) swaps
  the chat without back-stack entry or page change.
  Wired to rail tile, digit shortcut, palette Switch
  space.
- `activate_space` (v1 `activateSpace`): another space
  switches; the active tile/shortcut goes Home.
- `follow_space` (v1 `reconcile` follow): opening a
  thread, a project-scoped draft, or a history entry
  that lives in another space makes that space active;
  otherwise the active space remembers the open chat.
- Fold settles: create (live + seeded, after the
  create-then-move) switches to the new space; delete
  keeps a chat whose project moved to the active space;
  first `spaces.list` lets the open chat's own space win
  over the fallback. Remembered views prune on
  list/delete.
- Rail tiles (v1 `RailSpaces`): active pill 3x20 on the
  leading edge in text ink (wash fill dropped),
  attention dot 7px top-right on inactive tiles only —
  strongest claim among the space's project threads
  (dismissals applied, recents claim no space), done in
  text ink, blocked/failed in `taskReview`
  (oklch(0.8 0.13 78) dark / oklch(0.68 0.15 68) light
  = #ebb353/#d48300), 2px frame ring. Label reads
  "{name} space" / "{name} space, current" (v1 aria).

Seeded scenes unchanged by construction: no spaces are
held there, so no tiles/dots paint and no switch runs;
no parity % claimed, none re-measured.

## Owed, named

Tasks drag reorder + CarryGhost, BatchChips popovers,
tray pickers, cmd/shift-click mouse pick, board
checkbox rest dimming; spaces logo/icon editor + image
upload (needs the identity glyph set), switch spinner
+ failure rollback (local switch has no load to fail;
remote-thread fallback named above), project-drop
rings/scroller on the rail, composer/notes/tasks/
sessions scoping beyond projects; schedules share,
ModelPicker/MachinePicker/TimePicker popovers,
once-zone conversion, move offer/always-on, delete
session choice, title-bar actions. Not release-ready:
unsigned, no device test.

Gate: see lane report (fmt/clippy/test + CI).
