# Settings popovers r58 — compaction + quiet hours

Lane `feat/setpop-r58`, base `merge/r56` `891b5a6`
(r56 settings `058ecaf` + r57 setpop `04f2659`
merged; pin/judge koko `a29d4c6` v0.5.2).
Judge read as text: `settings/Compaction.tsx`,
`settings/Notifications.tsx`, `settings/controls.tsx`,
`kit/Select.tsx` at `a29d4c6`.

## Audit

r55 Projects, r56 OMP profile/project, r57 dynamic +
memory type-ahead landed; none redone. Remaining
cycle-on-press selects named in behaviors §3:
Storage worktrees project filter, schedules, pairing,
compaction, quiet hours; max agents is a v1
`NumberField`, not a Select (r56 audit), so no
popover there. This lane takes the coherent subset
that shares one seam widening: the Compaction
section whole (idle, per-agent threshold, background
start) plus quiet-hours from/until — all kit Selects
whose triggers are compact (v1 `compact`, min 96) or
centred in a column, the exact blocker r56 named
("needs trigger width/right-offset in the dynamic
seam"). Every press previously cycled the value,
silently patching `settings.compaction` or saving
quiet hours, with no menu and no way to back out.

## v1 record (a29d4c6)

- `Compaction.tsx`: idle Select (non-compact) over
  `IDLE_COMPACTION_OPTIONS`; per-agent threshold
  compact Select over `AUTO_COMPACT_CHOICES`
  (Default = no entry) centred in the 140
  "Auto-compact at" column beside the 116 background
  column; start compact Select over
  `BACKGROUND_START_CHOICES` 50..95, shown only
  while background compaction is on for some agent.
- `Notifications.tsx`: quiet from/until compact
  Selects over `HOUR_OPTIONS` 00:00..23:00, shown
  only while quiet hours are enabled; a pick saves
  the whole quiet window (`setQuietHours`).
- Kit Select surface as recorded r48/r55/r57:
  item-aligned, open highlights selected, re-press
  closes, arrows clamp, Enter/Space pick,
  Escape/Tab close, change-only `onValueChange`,
  type-ahead, outside-press closes without picking,
  hover takes the highlight, focus returns to the
  trigger. (Settings `controls.tsx` Select is a
  `PickerMenu` below/end-aligned with a search field
  past 10 options; the house seam paints the kit
  item-aligned surface instead, as every prior
  settings popover lane did — deviation carried, not
  new. The 24-option quiet popover therefore paints
  all rows; v1 caps at 9 visible + search.)

## Ported

- Seam widened: `select_width` / `select_right`
  (extra right inset beyond the row's 19 pad) /
  `select_trigger` snapshot on `Settings`;
  `toggle_dynamic_select_menu_sized` beside the r55
  toggle (190/0 delegate, existing callers
  unchanged). Re-press closes only on the same
  trigger, so the per-agent threshold rows sharing
  one variant reopen on the pressed row.
  Projects/OMP triggers now snapshot their keys too.
- `SelectMenu::{CompactionIdle, CompactionThreshold,
  CompactionStart, QuietFrom, QuietUntil}` on the
  dynamic seam; anchors are pane-computed centres
  (`compaction_select_centers`, `quiet_select_centers`:
  idle row grows with the three-line cache-expiry
  description, footer/details/start row presence,
  quiet event rows + save-error row), popover floats
  after the Compaction / Pull requests section.
  Threshold trigger is 96 centred in its 140 column
  (right inset 137); idle 190; start/quiet 96
  right-aligned. Closed paint otherwise unchanged
  (trigger widths now the v1 compact/non-compact
  shapes instead of hugging the label).
- Picks are change-only and write what the cycle
  wrote: `compaction.idle`,
  `compaction.auto_compact_tokens` (Default clears
  the kind), `compaction.background_start_percent`
  through the held document + outbox; quiet hours
  save notify prefs and clear the pull-follow due
  set (`pick_select_in`, shared by row press and
  keyboard pick).
- r48 tail, now for every settings popover:
  outside-press scrim (memory-scope pattern) +
  hover highlight in `select_menu_view`; type-ahead
  over `Settings::select_labels` (static tables and
  dynamic snapshots alike, owner includes the
  trigger); focus return to the trigger key on
  Escape/Tab/Enter/Space (`tx.focus`, triggers
  focusable). Fade/scale and closed-trigger
  type-ahead commit stay owed.
- Seeded scene `settings-compaction-select` (idle
  popover open on Behavior) + CI snap; no v1 ref
  frame for the open state, no parity number
  claimed.

## Left (named, not hidden)

- Remaining cycle-on-press selects: Storage
  worktrees project filter (section-header accessory,
  variable width), schedules (model/effort/account/
  machine/thread), pairing expiry; max agents is a
  v1 NumberField (min 1, max 16) still cycling here.
  Account idle-compaction select (Accounts pane)
  still cycles.
- Popover fade/scale, closed-trigger type-ahead
  commit + trigger Enter/Space/arrow open, PickerMenu
  search/cap for >10 options (quiet hours, project
  pickers), live provider options/marks.
- Not release-ready: unsigned, no device test.

## Gate

- Tests: `compaction_and_quiet_select_popovers_pick_and_patch`
  (change-only, re-press close, threshold target +
  Default clear + cross-row reopen, start/quiet
  picks, static labels seam),
  `compaction_and_quiet_select_popovers_align_and_dismiss`
  (frame: trigger press opens, selected row over
  each trigger incl. centred threshold, outside
  press closes unpicked, row pick through scrim),
  `select_popover_typeahead_matches_v1` extended to
  a static General popover.
- `cargo fmt` clean. Local targeted test/clippy
  skipped in lane: `cargo check --tests`
  (CARGO_BUILD_JOBS=1, nice 10) still compiling
  dependencies in a fresh target after ~38 min
  under the 12-lane swarm (187 MiB free at last
  check); killed rather than starve the round.
  CI is the full gate (fmt + clippy `-D warnings`
  + test + no-JS/Python + snaps) — frame centres
  are derived from the row pitches above and
  frame-tested there, not yet locally verified.
