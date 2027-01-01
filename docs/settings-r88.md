# Settings r88 — Schedule Permissions picker

Lane `feat/r88-settings`, base `11caac8`
(judge koko `4dcaca7` v0.5.8 = pin). Next owed
from `docs/settings-r87.md`: the schedule
editor's Permissions cycle-on-press select.

## Comparison (v1 judge)

- v1 `schedules/ScheduleEditor.tsx` at
  `4dcaca7`: More options' Permissions row is
  the composer `PermissionPicker`
  (`composer/PermissionPicker.tsx`): pressing
  the chip (mode glyph + chip label, Ask /
  Approve edits / Approve for me / Full access)
  opens its menu above the trigger (side top,
  align start, 416 wide, padding 6, gap 4);
  each mode is a 44px-min row, 18px glyph 12px
  from its label over a description, check on
  the current mode, picking patches
  `permission_mode`. Full access paints orange
  throughout (`fullAccess` #fe8549 dark /
  #e25505 light, `theme.ts`), Approve for me in
  the accent when chosen. It never cycles.
- The port cycled all four modes on every
  press: no option list, no descriptions, and
  reaching an earlier mode took a full lap.

## Ported

- `SCHEDULE_PERMISSION` table (wire, menu
  label, description verbatim from v1 MODES,
  read off `PERMISSION_WIRE`/`PERMISSION_MODES`
  so the two surfaces cannot drift) and static
  `SelectMenu::SchedulePermission` on the
  existing select machinery: open highlights
  the draft's current mode, `select_labels`
  serves type-ahead, `pick_select` writes the
  draft key directly (locked shared schedules
  refuse, as `schedule_patch` did; no daemon
  patch), trigger key `schedule-permission`
  for focus return.
- `schedule_permission_picker` paints the menu
  above the trigger with the outside-press
  scrim closing without picking; the trigger
  carries the mode glyph in its tone. The pane
  anchor (`select_menu_view`) stands down for
  it, as for the other schedule menus.
- Keyboard: the global select keys in rest.rs
  now also serve this menu while the editor is
  open (the schedules page is not
  `settings.open`).
- The r87 test now also pins this menu:
  open-on-current (auto), pick full-access,
  close, no daemon patch.

## Left (named, not hidden)

- The runs-with pickers (Computer / Project /
  Agent / Model / Account / Effort) still cycle
  on press; their v1 popovers (MachinePicker,
  ProjectPickChip, ModelPicker) are owed.
- Picker nuances not reproduced: Cursor's
  two-mode Auto-review wording, Antigravity
  full-access-only lock note, and
  status-supported-mode filtering (the composer
  menu lists all four modes too); PickerMenu
  highlight/wrap/motion nuances as r87 left
  them.
- Not release-ready: unsigned, no device test.

## Gate

- Verification recorded in the lane report; CI
  is the full gate (fmt + clippy `-D warnings` +
  test + snaps). 12-lane load makes local builds
  unreliable.
