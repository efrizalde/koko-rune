# Round93 sidebar: section trailing keyboard stops

Lane `feat/r93-sidebar` off origin/main `7a05503`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text
(`apps/gpuix/src/sidebar/rows.tsx` `SectionLabel`,
`nav/overlay.tsx` `Menu`, `kit/IconButton.tsx`).
Closes the r92 remainder "filter/add-project/
activity-new-thread keyboard stops". No parity
number vs `4dcaca7` claimed; seeded paint is
unchanged (focus ring only under keyboard focus).

## Gap

- Mark-all got its kit stop in r92; its three
  trailing siblings had none: Tab never reached
  them, Enter/Space could not activate them, and
  no focus ring showed.
- v1: filter and add-project are `Menu` triggers —
  the overlay wrapper is `tabIndex={0}` and
  Enter/Space (or Down) opens the menu, while the
  inner `SidebarIconButton` has no `onClick`, so
  kit `IconButton` gives it `tabIndex -1` (one
  stop per button, on the trigger). Activity's
  New thread is a direct kit `IconButton` with
  `onClick`: `tabIndex 0`, Enter/Space activate,
  `focusVisible` ring.

## Port

- `sidebar` section trailing cluster (src/main.rs):
  filter, add-project, and activity-new-thread
  each get `kit_keyboard_stop(button, t, true,
  false)` — focusable, always in Tab order,
  Return presses as Space does, kit focus ring —
  the same helper mark-all (r92) and the dock/rest
  find buttons already use. Labels, tooltips
  (including menu-open suppression), active fills,
  and press handlers are unchanged; the Rune press
  handler is the menu trigger, so the stop lands
  on the button itself rather than a wrapper.

## Remaining

- Menu keyboard model beyond the trigger stop:
  v1 Down also opens, opening moves focus into
  the panel, and Enter on an open trigger does
  not toggle it shut; here the press handler
  toggles, as pointer press does.
- Summary pop animation (v1 `usePopOnChange` +
  `popAnimation` on the summary label),
  create-coordinator draft-purpose plumbing,
  remote-machine paging, focus retention across
  the mark-all disable (r92), and the r67
  remainder list (hover prefetch, Reveal fade,
  `threads.unread.set`, worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `section_trailing_buttons_are_keyboard_stops_like_v1`
(src/main.rs: pointer press focuses each button,
its effect reset by hand, Return reopens the
filter menu and re-enters a new chat, Space
reopens the add menu).
Verification recorded in the lane report; full
compile/test/clippy on CI.
