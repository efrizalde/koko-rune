# r91 settings: schedule Project picker menu

Gap (verified vs v1 pin `4dcaca7`,
`apps/gpuix/src/schedules/ScheduleEditor.tsx` runs-with
card + `apps/gpuix/src/composer/Tray.tsx`
`ProjectPickChip` over `composer/Menu.tsx` PickerMenu;
the runs-with item `docs/settings-r88.md` left owed):
v1's Project row opens a PickerMenu (side top, align
start, sideOffset 8, minWidth 224) headed "Run in",
each project a folder glyph beside its name with a
check on the draft's project, picking patches
`project_id` directly. The port cycled to the next
project on every press, so reaching a project meant
pressing through every one before it and the full
list was never visible.

Port (`src/settings.rs`, one keyboard-list line in
`src/rest.rs`): new dynamic `SelectMenu::ScheduleProject`
snapshotting (id, name) options at the press, so
type-ahead, arrows and picks read the list the menu
paints; `schedule_project_picker` paints the menu
above the trigger (224 wide, 4 padding, 28 label row,
26px project rows, folder glyph at 80%, check on the
current project) with the outside-press scrim closing
without picking and returning focus; a pick writes
the draft (locked shared schedules refuse, as
`schedule_patch` did) with no daemon patch. The pane
anchor (`select_menu_view`) stands down for it, as
for the other schedule menus, and the global select
keys in rest.rs serve it while the editor is open.
One test: `schedule_project_picker_picks_instead_of_cycling`.

Still owed on this card (not this lane): the other
runs-with pickers (Computer / Agent / Model /
Account / Effort) still cycle on press; their v1
popovers (MachinePicker, ModelPicker) are owed.
PickerMenu highlight/wrap/motion nuances as r87
left them; a long project list paints full height
(no scroll cap yet).
