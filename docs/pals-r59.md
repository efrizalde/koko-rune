# Pals dialog focus into sheet/dialog + return to opener (r59 lane)

Base: main 2d39651. Pin/judge: koko 74e7be7
(parity 96.4961/96.2044 vs a29d4c6-recorded refs,
unchanged claim). Slice: the r58-named owed
dialog focus — Sheet `focus` + `useReturnFocus`
and CreateGroup name `autoFocus`
(docs/pals-r58.md owed).

## Audit

- Group settings sheet and New group dialog took
  no focus on open and returned none on close;
  r58 landed their Escape paths only. Open paths:
  sheet from Group Details "Edit group
  settings…", title-bar actions menu, and the
  sidebar group-row menu (intent-settled); create
  from the groups-header + (intent-settled).
- Rune seams exist and were unused here:
  `Tx::focus` / `Tx::focus_when_shown` (intent
  paths mount a frame after the press) and
  `El::focus_return(trigger)` (return on panel
  removal, so header-close/Cancel/Escape/created
  all return without touching the root key
  preview in main).
- Delete-group confirm replaced the sheet in
  overlay paint, contradicting v1 layering (the
  sheet stays under it, as `ask_delete_group`
  already assumed); with focus_return that
  removal would have yanked focus to the opener
  behind the confirm.

## Landed

- Sheet panel is role dialog "Group settings";
  every opener press focuses its name field
  (v1 Sheet `focus`; a focusable panel subtree
  is retained after unmount and its scrim eats
  presses — coordinator fix) and records its
  return target: detail button (now focusable),
  title-bar actions button (menu row unmounts),
  group row (menu row unmounts). Close by any
  path returns focus to that opener
  (`focus_return`); seeded/direct opens record
  none and return nothing.
- New group: the + press (now focusable) records
  itself as return target and focuses the name
  field once mounted (v1 `autoFocus`); panel is
  role dialog "New group" with `focus_return`,
  so Cancel/close/Escape/created all hand focus
  back to the +.
- Delete-group confirm now paints over the
  still-mounted sheet (v1 layering); cancelling
  it leaves the sheet and its focus state intact,
  deleting closes both and returns focus.
- Offline group-menu Settings refusal drops the
  pending opener with the intent, never leaking
  it into a later open.
- Seeded paint unmoved (focus/role only, no ring
  at rest); no v1 ref frame for these surfaces,
  no parity % claimed.

## Honest deltas / owed

- No focus trap: Tab can still leave the sheet/
  dialog (v1 kit traps); `El::modal` would also
  change Escape/outside-press semantics, so it
  is its own slice, with scrim outside-press
  dismissal, glass paint, exit motion.
- Sheet focus lands on the sheet container (v1
  Sheet `focus` read from r58's audit), not the
  name field; CreateGroup name autoFocus is the
  distinct v1 behavior and is landed as such.
- Same-file keyboard rows still press-only:
  floating cluster toggle, hero member chips,
  message-author settings, composer stop/send,
  mention options, Continue/Stop status buttons,
  other icon buttons.
- Create/settings/onboarding full model-picker
  popover, desk/receipts keys, memory
  delete-confirm AlertDialog shape, Pals v1 ref
  frames.
- Not release-ready: unsigned, no device test.

## Gates

Unit: `dialog_focus_returns_to_the_recorded_opener`
(menu pending opener consumed into the form,
direct opener reseeds, unknown group opens
nothing, offline refusal drops the pending
opener, New group intent keeps its return key).
fmt clean on changed files locally; clippy/test
in CI (memory-bound box, no full local build).
