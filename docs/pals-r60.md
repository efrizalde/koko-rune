# Pals delete-confirm AlertDialog focus/keyboard (r60 lane 11/12)

Base: origin/main b0cec00. Pin/judge: koko main
52d4680. Slice: behaviors-r49 §2 Pals owed —
drag reorder landed r49 (groups have no v1 drag),
memory feed r37 + scope popover r51/r56 +
settings-search entries r51, delete-confirm shape
r50. The real remainder in that list was the
AlertDialog focus shape r50 named owed ("no focus
return / Cancel autofocus") and r58/r59 repeated.

## Recorded v1 behavior

`kit/AlertDialog.tsx` + `kit/Button.tsx` read as
text (local audit clone; pin object not present
there, kit shape unchanged across the r50 record):
card autoFocus (tabIndex 0), Escape innermost,
backdrop click does not close, `useReturnFocus`
hands focus back to the opener, radius 22
(measured), footer buttons are kit Buttons:
tabIndex 0, Enter/Space runs, disabled tabIndex -1.

## Audit

All three Pals confirms (Pal 448, group 448,
memory 420) were press-only: `dialog_button` had
no focusable/key path, panels had no role/label,
no opener recorded, radius 24. A keyboard user
could Escape but never Cancel or confirm.

## Landed

- `dialog_button` is a v1 kit Button: focusable
  unless busy, Enter/Space acts. Memory
  `ghost_button` same (editor Delete/Back now
  keyboard-reachable).
- Panels are role `alertdialog` labelled with
  their title; scrim card radius 22 (v1 measured;
  `dialog_scrim` serves only these three dialogs).
- Opener recording mirrors r59: `return_to` on
  `DeleteForm`/`GroupDeleteForm`, pending
  `delete_return` for card-menu (opener
  `pal-card-{id}`) and group-menu
  (`pal-group-row-{id}`) Delete picks, consumed
  by the intent settle and dropped if the target
  vanished. Direct asks record theirs: settings
  Lifecycle (`pal-lifecycle-delete`), group
  actions menu (`group-actions-button`), group
  settings sheet (`group-settings-delete`, now
  focusable). Panels `focus_return` the opener;
  memory panel returns to the editor Delete
  button (`memory-delete-{slot}`).
- Cancel autofocus (`focus_when_shown`) on every
  opener press that carries a `Tx`: card menu
  row + Enter, group menu row + Enter, group
  actions menu, sheet delete row. Safe press
  first, per r50.
- Seeded paint unmoved except dialog corner
  radius 24 -> 22; no v1 ref frame for these
  surfaces, no parity % claimed. Delete itself
  unchanged and persisted via the existing
  `pals.delete` / `pals.groups.delete` /
  `memory.delete` calls (busy guard, refusal
  stays on dialog).

## Honest deltas / owed

- No focus trap: Tab can leave the confirm
  (v1 kit traps via modal layer); same delta as
  r59 sheet/dialog.
- Cancel autofocus missing on the two openers
  whose press seam carries no `Tx`: settings
  Lifecycle (`settings::button`) and memory
  editor Delete (`ghost_button`); both record
  return targets and their dialogs are fully
  keyboard-operable once tabbed into. Lifecycle
  button itself is not focusable yet (shared
  settings helper, outside this lane's files).
- v1 focuses the card, not Cancel; Cancel-first
  is the r50-recorded safe-press choice (a
  focusable panel subtree is retained after
  unmount in Rune, r59 finding).
- Glass AlertDialog paint, enter/exit tween,
  create/settings model-picker popover,
  desk/receipts keys, Pals v1 ref frames.
- Not release-ready: unsigned, no device test.

## Gates

New unit test:
`delete_confirm_focus_returns_to_the_recorded_opener`
(card/group menu pending opener consumed, direct
asks record, vanished target drops pending,
unknown group opens nothing). rustfmt clean on
changed files; ohmyrust audit 0 errors (warnings
pre-existing). Local compile memory-bound under
the swarm (~0.7G available), CI is the gate.
