# Settings r87 — Schedule More-options MenuChips

Lane `feat/r87-settings`, base `d63e6eb`
(judge koko `4dcaca7` v0.5.8 = pin). Next owed
from `docs/settings-r86.md`: the schedule
editor's cycle-on-press selects.

## Comparison (v1 judge)

- v1 `schedules/ScheduleEditor.tsx` at
  `4dcaca7`: More options' "Each run", "If busy"
  (only when `thread_policy === 'continue'`),
  and "If it can't run" are `MenuChip`s over
  PickerMenu (side bottom, align start, detailed
  width 300, padding 6, gap 2): pressing opens
  the menu, each option paints its label over a
  detail line, check on the current choice,
  picking patches the draft. They never cycle.
- The port cycled all three on every press: no
  option list, no detail lines, and reaching an
  earlier choice took a full lap.

## Ported

- `SCHEDULE_THREAD` / `SCHEDULE_DELIVERY` /
  `SCHEDULE_MISSED` tables (wire, label, detail
  verbatim from v1) and static
  `SelectMenu::ScheduleThread` / `ScheduleDelivery`
  / `ScheduleMissed` on the existing select
  machinery: open highlights the draft's current
  choice, `select_labels` serves type-ahead,
  `pick_select` writes the draft key directly
  (locked shared schedules refuse, as
  `schedule_patch` did; no daemon patch), trigger
  keys `schedule-thread` / `-delivery` /
  `-missed` for focus return.
- `schedule_menu_chip` paints the detailed menu
  under the trigger (300 wide, 6 padding, 2 gap,
  40-min rows, label 13 over detail 12, check
  right) with the outside-press scrim closing
  without picking. The pane anchor
  (`select_menu_view`) stands down for these, as
  it does for the pair dialog.
- Keyboard: the global select keys in rest.rs
  now also serve these menus while the editor is
  open (the schedules page is not
  `settings.open`).
- Test `schedule_menu_chips_pick_instead_of_cycling`
  pins open-on-current, pick, close, and
  re-press close for all three.

## Left (named, not hidden)

- The runs-with pickers (Computer / Project /
  Agent / Model / Account / Effort) and
  Permissions still cycle on press; their v1
  popovers (MachinePicker, ProjectPickChip,
  ModelPicker, PermissionPicker) are owed.
- PickerMenu key nuances not reproduced: v1
  highlights nothing until pointer/key moves and
  wraps arrows; the shared select machinery
  highlights the current choice and clamps, and
  adds Home/End/type-ahead. Menu motion
  (materialize) also not reproduced.
- Not release-ready: unsigned, no device test.

## Gate

- Verification recorded in the lane report; CI
  is the full gate (fmt + clippy `-D warnings` +
  test + snaps). 12-lane load makes local builds
  unreliable.
