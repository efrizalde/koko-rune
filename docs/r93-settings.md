# r93 settings: schedule Agent picker menu

Gap (verified vs v1 pin `4dcaca7`,
`apps/gpuix/src/schedules/ScheduleEditor.tsx` runs-with
card + `composer/ModelPicker.tsx` rail; the Agent-row
item `docs/r92-settings.md` left owed): v1's Agent row
opens the ModelPicker (side bottom) whose rail lists
the available agents — `selectableProviders(providers)`
filtered to `available` and not `acp` — and picking a
different agent patches provider/model/effort together
(`onProviderChange`: a different agent clears the model,
effort follows). The port cycled to the next of a static
eight-kind list on every press, offering unavailable and
hidden agents and never showing the list.

Port (`src/settings.rs`, one keyboard-list line in
`src/rest.rs`): new dynamic `SelectMenu::ScheduleAgent`
snapshotting options at the press from the live catalog
(`listed_providers` filtered to available, display
names; the seeded rail stands in until the catalog
answers, as the composer rail does), so type-ahead,
arrows and picks read the list the menu paints;
`schedule_agent_picker` paints the menu below the
trigger (224 wide, 4 padding, 2 gap, 30px mark/name
rows, check on the draft's agent) with the
outside-press scrim closing without picking and
returning focus; a pick writes the draft directly —
different agent resets instance to `default` and clears
model/effort, picking the draft's own agent changes
nothing so its account/model/effort survive, locked
shared schedules refuse, no daemon patch. No available
agent means the press does nothing, never a fake list.
The pane anchor (`select_menu_view`) stands down for
it, as for the other schedule menus, and the global
select keys in rest.rs serve it while the editor is
open. One test:
`schedule_agent_picker_picks_instead_of_cycling`.

Still owed on this card (not this lane): the full
ModelPicker popover — model pane with search, effort
slider, account tabs — so the Model/Account/Effort
rows still cycle on press. PickerMenu
highlight/wrap/motion nuances as r87 left them; a long
agent list paints full height (no scroll cap yet), as
the Project picker.
