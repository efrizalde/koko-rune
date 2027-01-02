# r92 settings: schedule Computer picker menu

Gap (verified vs v1 pin `4dcaca7`,
`apps/gpuix/src/schedules/ScheduleEditor.tsx`
`MachinePicker` over `composer/Menu.tsx` PickerMenu;
the runs-with item `docs/r91-settings.md` left owed):
v1's Computer row opens a PickerMenu (side bottom,
align start, width 320, padding 6, gap 2) listing
This computer, each other member machine, and Any
computer that's online, each a name over a detail
line (`<local> · runs here`, `Online · runs there`,
`Offline now · runs are skipped while it's away`,
`This one first, else another that has <project>`)
with a check on the draft's machine; picking patches
`machine` directly. With no other machine and a home
draft there is no picker at all: "This computer ·"
plus an Add a computer ghost button opening the
Machines tab. The port cycled home -> each other ->
any on every press (and home -> any even with no
other machine, a state v1 never offers there).

Port (`src/settings.rs`, one keyboard-list line in
`src/rest.rs`): new dynamic `SelectMenu::ScheduleMachine`
snapshotting options at the press, each value the
exact draft `machine` object as JSON
(`{kind:home}` / `{kind:fixed,machine_id,name}` /
`{kind:any}`), so type-ahead, arrows and picks read
the list the menu paints; `schedule_machine_picker`
paints the menu below the trigger (320 wide, 6
padding, 2 gap, 40px-min name/detail rows, globe on
Any, check on the current machine) with the
outside-press scrim closing without picking and
returning focus; a pick writes the draft (locked
shared schedules refuse, as `schedule_patch` did)
with no daemon patch. The single-machine home state
paints v1's plain row with Add a computer opening
the Machines tab (`rest::open_machines`). The pane
anchor (`select_menu_view`) stands down for it, as
for the other schedule menus, and the global select
keys in rest.rs serve it while the editor is open.
The cycle helper `next_schedule_machine` is deleted.
One test: `schedule_machine_picker_picks_instead_of_cycling`.

Still owed on this card (not this lane): the Agent
row pickers (Agent / Model / Account / Effort) still
cycle on press; their v1 ModelPicker popover is
owed. v1's machine pick also re-zones a new schedule
to its keeper (`draftZone`/`homeFor` patching
`time_zone` with `machine`); no named-zone substrate
here yet, so `time_zone` is left as the draft holds
it. MachineBadge glyph artwork (laptop glyph stands
in), PickerMenu highlight/wrap/motion nuances as r87
left them, and a long machine list paints full
height (no scroll cap yet), as the Project picker.
