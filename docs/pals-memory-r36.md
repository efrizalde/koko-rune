# Pals memory/settings UI (r36 lane 4/12)

Judge: koko v1 `6b5042c` (0.5.0). Sources read:
`apps/gpuix/src/pals/SavedMemories.tsx`,
`pals/memory.ts`, `settings/Memory.tsx`,
`settings/SettingsScreen.tsx` (tab),
`pals/PalSettings.tsx` (Memory page),
`packages/koko-client/src/pals.ts` (grouping,
preview, scope key) + `types.ts` (shapes, limits).

## Landed (disjoint module `src/pals_memory.rs`)

- Wire: `memory.scopes/list/search/read/update/
  delete` exactly as v1 sends them (search
  `limit: 50`, `expected_updated_at`, `force` only
  when true), carried on one new
  `settings::Call::Memory(MemCall)` variant.
- Saved memories list: grouped About you /
  Preferences / Projects / References, newest first
  per group, unknown types dropped; row = title
  13/500 + preview (description, else first body
  line) 12 secondary, pad 6/8, radius 8, hover;
  search field shown once entries exist or a query
  is typed, 250ms debounce, `**` snippet marks
  stripped, failed search = "No memories match";
  loading / empty ("Nothing saved yet") /
  unsupported ("Saved memories need a newer Koko
  on this machine.") / error-with-Try-again states.
- Entry editor in place: back "All memories", save
  label (Saving…/Saved/Not saved), Delete, Title
  field + Memory textarea, v1 validation ("Add a
  title", "Title is N of 100 characters", "Too
  long to save. Keep a memory under 8 KB."),
  800ms autosave carrying `expected_updated_at`,
  conflict card ("A conversation changed this
  memory" + Keep my changes / Use latest), delete
  confirm with v1 copy per scope, "Changes apply
  to new conversations…" note.
- Settings > Memory tab (Personal group, after
  Keyboard, `ai-brain-01` glyph, v1 description +
  keywords): "Whose memories" card (scope title,
  "N memories. Shared by every Pal." / "Only this
  Pal reads them." + "Memory is off for it."),
  scope select, "Saved memories" list. Tab insert
  shifts later indices: `AGENTS/ACCOUNTS/TOOLS/
  DEVICES/MACHINES/STORAGE_TAB` constants updated
  and scene/onboarding literals replaced by them.
- Pal drawer Memory page body:
  `pals_memory::pal_memory_section(state, tokens,
  pal_name, memory_on)` — memory-off card with
  Capabilities button, "What {name} remembers"
  list, "About you, shared by every Pal" list.
  Drawer lane mounts it and calls
  `memory.open_pal(pal_id)` (queues both lists).
- Seeded scenes `settings-memory{,-dark}` (About
  you + one Pal scope, entries in all four
  groups). No v1 refs captured yet, so no parity
  % claimed.
- Tests: grouping order, preview, scope sort/key,
  validation limits, RPC shapes, autosave debounce
  + conflict settle, search debounce/clear +
  snippet strip, unsupported + delete settle.

## Owed / honest gaps

- `memory.changed` notification re-reads (v1
  `onMemoryChanged`): not subscribed; our own
  update/delete re-read list + scopes instead.
  Another session's change surfaces on next open
  or as a save conflict.
- Conflict / method-not-found detection matches on
  the error message text: the settings call path
  carries only the message string, not v1's RPC
  codes (-32004 / -32601). Carry the code through
  `daemon::call_rpc` to make this exact.
- Scope select cycles on press (existing settings
  select first slice); v1 picker menu popover owed
  with the other selects.
- Delete confirm is an inline card, not v1's
  AlertDialog; toast paint is an inline notice
  line ("Deleted {title}").
- Learning & routines rows on the Pal Memory page
  are the learning lane's, not here.
- Drawer mount + `request_poll` while the drawer
  is open (autosave/search timers tick via
  `settings.tick`, which poll only drives with a
  client; the frame clock may stall otherwise).
- Receipt-opened entry (`openMemoryEntry`) and
  Settings search entries (`memory-scope`,
  `memory-entries` in v1 `sections.ts`) not wired.
- No parity snap vs v1 refs yet; seeded scene is
  the capture target for the refs lane.

Not release-ready: unsigned, no device test.
