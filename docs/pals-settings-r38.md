# Pal settings + memory drawer (r38 lane PALS SETTINGS/MEMORY)

Base: `origin/main` 28ce2f9 (r37 pals wiring merged).
v1 judge: koko `6b5042c` v0.5.0. Sources read:
`pals/PalSettings.tsx`, `pals/PalModelControl.tsx`,
`pals/Field.tsx`, `pals/DeletePal.tsx`,
`packages/koko-client/src/pals.ts` (form logic).
Memory list/search/edit/delete already landed r36
(`src/pals_memory.rs`); this lane mounts it.

## Landed

- `src/pals_settings.rs`: the two-pane drawer — 880
  inset sheet, header avatar/name/save state, status
  pills (state/model/memory/chat apps) jumping to
  pages, 196 rail (Profile, Personality, About you,
  Memory, Model, Capabilities, Chat apps, Advanced,
  Lifecycle), one focused page, v1 copy throughout.
- Autosave exactly as v1: 700ms debounce, only changed
  fields in `pals.update` with `expected_version`,
  image avatar / cleared hue never travel, over-limit
  or empty-name fields block the save with v1 problem
  copy + counters, settle rebases onto the daemon
  answer, version conflict re-reads `pals.get`, keeps
  the user's edits on the newer copy, notices
  "Changed on another device. Your edits are kept.",
  then saves again; other errors paint + Retry.
- Persona editing: name, self-introduction, avatar
  hue swatches + emoji avatar, Personality (soul),
  About you (user context), Advanced system prompt +
  folder row, Capabilities switches (memory/tasks/
  automations/own skills) — all through the autosave.
- Model page: explicit agent + model + effort from
  the live `providers.list` catalog (seeded rail
  until it answers), agent press picks its default
  model (v1 `modelAfterAgentPick` head), "No model" /
  "Choose a model" until explicit — never a default
  fallback. Pill shows model · effort.
- Memory page mounts `pal_memory_section`: memory-off
  card with Capabilities jump, "What {name} remembers"
  + "About you, shared by every Pal" lists —
  `memory.list/search/read/update/delete` with search,
  in-place edit autosave, conflict and delete confirm
  (r36), re-read on `memory.changed` (r37).
- Lifecycle: pause/resume/restart (`pals.lifecycle`,
  restart notice), Delete… with v1 confirm copy +
  "Keep conversations as chats" (`pals.delete`
  `keep_threads`); delete closes the drawer and
  re-reads lists.
- Wiring: full Pal details retained from `pals.list`
  (card fold unchanged); secondary-press a card opens
  the drawer (v1 card-menu Settings item); drawer
  calls settle in the drawer (no double notice),
  list answers adopt into an open drawer, offline
  saves settle named ("Not connected to kokod —
  change not sent.") with Retry. Seeded scenes
  `pal-settings{,-dark,-memory,-model}`.

## Still owed (exact)

- Card context menu (open/settings/pin/hide/duplicate/
  delete/export/move) + corner overflow + Shift+F10;
  secondary-press is the only settings entry until it
  lands. Pal chat chip entry likewise.
- AvatarPicker proper: preset portraits (assets not
  bundled), image upload/crop (`pals.avatar.set/get`);
  emoji + hue only here. Folder Copy paints the path
  as a notice (no clipboard write wired here); reveal
  in file manager owed.
- Model picker popover + account-instance picking +
  catalog reload; inline rows here. Model display
  names in the pill (id shown).
- Chat apps page and Learning & routines rows are
  named not-built lines (channels/learning lanes).
- Conflict detection matches error text (RPC code
  lost on the call path, house pattern).
- Parity % vs 6b5042c refs: no Pal settings reference
  frame captured yet; seeded scenes are the capture
  target, no number claimed. Not release-ready:
  unsigned, no device test.
