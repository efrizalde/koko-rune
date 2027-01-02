# Round92 sidebar: mark-all-read disabled at zero

Lane `feat/r92-sidebar` off origin/main `8d5cb0b`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text
(`apps/gpuix/src/sidebar/rows.tsx` `SectionLabel`,
`kit/IconButton.tsx`). Closes the r90 remainder
"mark-all disabled semantics at zero". No parity
number vs `4dcaca7` claimed; seeded paint is the
same dimmed slot either way.

## Gap

- At zero unread the button only painted dimmed:
  its press still landed (a no-op sweep), the hover
  wash still lit, and it announced as an enabled
  button. v1 passes `disabled={markAllCount === 0}`:
  aria-disabled, tabIndex -1, no click or Enter/
  Space activation, no hover/press fill, default
  cursor; the tooltip still names the scope
  ("No unread threads on this machine") because
  `SidebarIconButton` wraps the button in `Tip`
  outside the disabled element.
- Enabled, it had no keyboard stop at all. v1's
  kit IconButton is tabIndex 0 with Enter/Space
  activation and a focusVisible ring whenever it
  is not disabled.

## Port

- `sidebar` section trailing cluster (src/main.rs):
  mark-all gets `.disabled(mark_all == 0)`, the
  press handler is left off at zero (Rune's
  `El::disabled` contract), hover goes transparent
  there, and `kit_keyboard_stop(button, t,
  mark_all > 0, false)` gives the enabled stop and
  drops focus/tab/ring while disabled — the same
  shape dock/rest find buttons already use.
- Label, scope tooltip, dimmed ink/opacity, and
  slot are unchanged.

## Remaining

- Focus retention across the disable: v1's
  aria-disabled element keeps focus when the sweep
  clears the last unread, Rune's `El::disabled`
  drops it, so Return after a later unread needs
  a fresh focus here.
- Summary pop animation (v1 `usePopOnChange` +
  `popAnimation` on the summary label),
  filter/add-project/activity-new-thread keyboard
  stops (same kit IconButton tabIndex, not yet
  adopted on those three), create-coordinator
  draft-purpose plumbing, remote-machine paging,
  and the r67 remainder list (hover prefetch,
  Reveal fade, `threads.unread.set`, worktrees
  re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `mark_all_read_disabled_at_zero_like_v1`
(src/main.rs: slot held at zero with only a
snoozed unread, disabled press keeps it and takes
no focus, enabled press clears in-scope only,
Return re-activates the focused stop).
Verification recorded in the lane report; full
compile/test/clippy on CI.
