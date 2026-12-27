# Sidebar thread-menu snooze + copy reference r52 (vs v1 7d6028d)

Lane `feat/proj-r52` off origin/main `30853b7`.
Koko main re-verified `7d6028d` = pin, no chase.
Audit: r50 landed thread/project context menus,
r51 reorder/spaces/filter. Still owed from that
list: snooze submenu, copy-reference, handoff,
migrate, split-open, hover pin/archive, sticky
header, group folder panel. v1 judge read as text
at the pin: `sidebar/rows.tsx`
`ThreadRowContextMenu`, `sidebar/snoozeMenu.tsx`,
`dialogs/Snooze.tsx`, `nav/actions.ts`
`snoozeThread`/`wakeThread`, koko-client
`snooze.ts` + `threadReferences.ts`. Note v1's
snooze is not a submenu: `SnoozeMenuItems` paints
inline in the thread menu after Pin. Snooze here
was palette/dialog-only on the selected thread,
the dialog was preset-only, and rows carried only
a snoozed bool (no wake instant, so no wake label
and no Snoozed ordering — r51 owed).

## Landed

- Thread menu snooze section in v1 order after
  Pin: while snoozed a quiet "Snoozed <wake label>"
  note + Wake row, then a Snooze / Change time
  note, the six presets (Next week names its date,
  v1 `snoozePresetLabel`), Custom…, separator
  before Mark unread. Picks act on the row under
  the pointer; snoozing a non-open row leaves the
  selection alone, snoozing the open row advances
  to the next active one wrapping (v1
  `snoozeAdvanceTarget`). Optimistic flags, live
  `threads.update` snooze/wake patches queued,
  refusal rolls back in the Palette fold; a live
  row with no daemon id refuses by name.
- Rows carry the wake truth now: wire
  `snoozed_until`/`snoozed_indefinitely` (plus
  `cwd`/`model`) parse into `ThreadRow`/`Thread`.
  `wake_label` ports v1 `wakeLabel`
  (indefinitely / until <clock> / tomorrow /
  weekday / date; UTC clock, matching the preset
  deadlines — no local-timezone source in this
  build, as before). Activity Snoozed section
  orders by v1 `compareSnoozed` (soonest wake
  first, indefinite last, then most recent),
  closing the r51 owed item.
- Snooze dialog targets a row (menu Custom…,
  palette, ⌘⇧Z on the open thread): Change snooze
  title/desc with wake label while snoozed, Wake
  now button, and the custom field v1 has —
  `parse_custom_snooze` ports `parseCustomSnooze`
  (durations, tomorrow 9am, next week,
  indefinitely, explicit instant); unreadable text
  errors inline with v1's copy and snoozes
  nothing. v1 also accepts whatever the platform
  date parser reads; that breadth stays owed.
- Copy reference (daemon rows, v1 order before
  Export): clipboard gets v1 `threadCopyReference`
  verbatim — “<title>” (thread <id>), Folder:
  <cwd>, Agent: <harness · model>, and the
  `koko://thread/[<machine>/]<id>` link. Only a
  clipboard refusal is named.
- Seeded scenes unchanged in paint (menus/dialog
  closed) — no Δ8 movement claimed.

## Owed

- Rest of v1's thread menu: Never auto-settle
  (`keep_out_of_older`), Hand off, Migrate,
  fork/continue on another machine, Open to the
  right/below, worktree cleanup/branch, mention
  jump/dismiss; snooze Undo toasts + Custom…
  chord hint; hover pin/archive row buttons,
  sticky header, group folder panel, drag
  reorder, blur-commit rename/tags, pin/archive
  Undo toasts, activity working/monitoring
  signal, platform-date breadth in custom snooze.
- Not release-ready: unsigned, no device test.
