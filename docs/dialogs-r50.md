# Round 50 dialogs: Escape closes every dialog

Lane `feat/onboard-r50` off `origin/main` `3e9c4c7`;
v1 judge `7d6028d` (v0.5.1, pin = refs = bundled
kokod), read as text via `gh api` (not run).

## Audit (onboarding / theme / dialogs / toasts / usage)

`docs/behaviors-r48.md` §8 + code spot-checks. Landed
since the older owed lists and excluded: onboarding
startup gate + style picks + import engine, theme
studio/catalog/share/backdrops, agent toasts + Undo
notice, usage chart/Limits/forecast/dialogs, test
notification, Get Tailscale URL. Biggest remaining
basic in scope: **dialog dismissal**. Only
`Dialog::AddSecret` answered Escape; Confirm,
RemoveMachine, AddMachine, Snooze, NewSpace,
EditSpace, DeleteSpace and MoveProject could only be
closed by their Cancel button — a keyboard user in a
confirm/snooze/space dialog had no v1 exit.

v1 semantics at `7d6028d`: kit `AlertDialog.tsx` —
"Escape closes it at once, with no exit; a backdrop
click does NOT"; `nav/overlay.tsx` `Dialog` (Snooze,
AddSecret, environments) — "Escape and a click
outside close", busy `onClose` guards decline and the
dialog "stays fully present". Escape stack: innermost
overlay first.

## Landed

- `close_dialog` in `src/rest.rs`: closes the open
  dialog exactly as its Cancel button does, one
  shared path for both. Busy guards mirror each
  Cancel: `join_busy` (AddMachine), `space_busy`
  (New/Edit/DeleteSpace) and the add-secret save
  refuse close; Confirm/Snooze/MoveProject/
  RemoveMachine close freely (their Cancels are
  unguarded in v1 and here). AddSecret still clears
  the value with the form; NewSpace close now also
  drops a pending create-then-move (`new_space_move`
  was left stale by Cancel; `open_new_space` already
  reset it, so this only removes the stale window).
- Root key handler: Escape claims the open dialog
  before sessions/palette/find (innermost overlay),
  after the settings select popover and field edit
  menu, which are innermost when open. The key is
  consumed even when a busy guard refuses, matching
  v1's declining `onClose`.
- All eight Cancel buttons route through
  `close_dialog` (no drift between button and key).
- Test `dialog_escape_close_mirrors_cancel_busy_guards`:
  no-dialog key not claimed, free kinds close +
  clear error, busy join/space/secret refuse then
  close once clear, move dropped, secret value
  cleared.

Seeded scenes unchanged (no dialog open in seeded
snaps; paint untouched), no parity number claimed.

## Still owed (honest)

- Outside-press close for the nav-`Dialog` kinds
  (Snooze/AddSecret/AddMachine): needs a scrim
  background-press that never fires from inside the
  panel; alert kinds must NOT close on backdrop
  (v1). Focus return to opener, exit motion.
- Dialog kinds absent: fork/fork-turn, report/crash,
  move, provision, goal, worktree cleanup, folders,
  repositories, group (behaviors-r48 §8).
- Toasts motion/hover-pause/close; usage plan-value/
  ActiveHours; onboarding agent probes/install
  actions; theme cross-fade/macOS appearance poll.

Not release-ready: unsigned, no Grope device test.
