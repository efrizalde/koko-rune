# R51 tasks/spaces/schedules: spaces reorder, schedule fixed machine + TimePicker

Lane `feat/tss-r51` off `origin/main` `82dbaa8` (r50
merged). v1 judge koko `7d6028d` = pin, read as text via
gh api: `spaces/{store,RailSpaces}.ts(x)`,
`schedules/ScheduleEditor.tsx`, `kit/TimePicker.tsx`.
Audit base `docs/behaviors-r49.md` §7 + `docs/tss-r49.md`
+ `docs/tasks-r50.md` (in-place title/body landed r50;
duplicate + countdown landed r46).

## Pick

§7 owed, landable without drag/popover substrate or a
new daemon seam:

- Spaces reorder was whole-owed: v1 is not rail drag
  (that drag is project drop) but tile-menu Move up/down
  → `spaces.reorder {space_ids}`. This build's secondary
  press opens the editor dialog directly, so the menu
  items ride that dialog (house stand-in, named).
- Schedules Computer cycled home↔any only: a fixed
  schedule could be painted but never picked, and
  pressing it silently dropped the fixed machine to
  home. Account picking stays owed: no composer account
  list is held client-side (only account-sheet/limits
  reads), so it needs a fetch seam, not a cycle.
- Schedule time was typed HH:MM only; v1 TimeHero opens
  the kit TimePicker columns.

Tasks drag reorder / BatchChips popovers / cmd-shift
pick stay owed (drag + popover substrate); batch send,
selection bar, status/priority menus already landed.

## Landed

- Spaces: Move up / Move down in the Edit space dialog
  with rail position ("2 of 3 on the rail", First/Last),
  ends inert (v1 disabled menu items). Optimistic swap,
  `spaces.reorder {space_ids}` whole order, settle
  adopts the answered list (v1 `moveSpace`), refusal
  rolls back to the pre-swap order (rows created/removed
  since keep theirs) and names itself inline. Seeded /
  no-client refuses named, order untouched.
- Schedules Computer cycle in v1 `MachinePicker` order:
  This computer → each other member machine as
  `fixed {machine_id, name}` (network order) → Any
  computer that's online → wrap. No other machine keeps
  the home/any toggle; a fixed pick whose machine left
  the network cycles to any. Fixed + offline paints
  v1's "Offline now" beside the chip. The draft wire
  shape is v1's, so save/duplicate carry it unchanged.
- TimePicker: "Pick a time" toggle under the When row
  (daily/weekdays/days/once) opens v1 kit columns —
  hours 00-23, minutes 00-59, 176 tall, 28px options,
  chosen on the accent, hairline between, 168 wide.
  Picking writes zero-padded HH:MM into the timing slot
  (weekly/daily slot, once slot) and re-asks
  `schedules.preview`; `parse_time` is v1 `parseTime`
  clamping. Typed field stays. In-flow, not popover;
  opening does not centre-scroll the columns yet.

Seeded scenes unchanged by construction: spaces dialog
unopened and schedules editor unopened in seeded
scenes; no parity % claimed, none re-measured.

## Owed, named

Tasks drag reorder + CarryGhost, BatchChips popovers,
tray pickers, cmd/shift-click pick, board hover
checkbox; spaces tile context menu proper, logo/icon
editor + upload, attention dots, per-space remembered
chat, composer/notes/tasks/sessions scoping; schedules
account picking (needs held `providers.accounts.list`),
MachinePicker popover rows/details + Add a computer,
TimePicker popover + centre-scroll, share, once-zone
conversion, move offer/always-on, delete session
choice, title-bar actions. Not release-ready: unsigned,
no device test.

Gate: local cargo test OOM-killed twice under 12-lane
contention (shared VM memory, not a code failure);
fmt clean locally. CI 52093832686 linux success
(fmt + clippy --all-targets -D warnings + test +
gates) at 96340f5; windows still building bundled
kokod at report. First CI 52093277153 failed one
clippy needless-borrow, fixed in 96340f5.
