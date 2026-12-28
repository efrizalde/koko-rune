# Terminal r59 (toast hover pause)

Lane `feat/term-r59` off main `2d39651` (pin `74e7be7`,
parity 96.4961/96.2044, terminal 95.8600). V1 judge
`shell/toasts.tsx` read as text at koko `74e7be7`.

## Audit (r58 owed, verified)

- Toast hover pause: the one r58 residual with no
  paint change. V1 keeps a stack-level `hovered`
  bool, set by each card's (and collapsed ghost's)
  mouse enter/leave; `reconcile` computes
  `paused = hovered || hidden`, stops every shown
  toast's timer, and preserves `remaining`, so
  leaving resumes where the hover began, not from
  the full duration. `remove` clears `hovered` when
  the stack empties.
- Collapsed-stack paint (ghost peeks, hover expands)
  is the other half of v1 hover and stays owed: it
  changes seeded-adjacent layout, not taken here.
- Folded code, local dates, machine submenu/dock
  rows: not terminal-toast scope, left named below.

## Landed

- `Toasts::hovered`: pointer over any painted card
  pauses the whole stack. `Toasts::tick` now ages
  the newest `VISIBLE` only while the window is
  visible and the stack is not hovered, mirroring
  r58's hidden pause; remaining is preserved across
  the pause. The done-quote wait still always runs.
- Card wiring: each toast card in `toast_stack`
  reports `on_hover_change` into `toasts.hovered`
  (v1 `hoverStack` per card; the full-window stack
  container itself is not the hover target).
- Empty-stack reset: dismiss, viewed, resolved, and
  tick expiry clear `hovered` when the last toast
  goes (v1 `remove`), so a toast arriving under a
  still pointer is not born paused.

## Measured

Behaviour slice; seeded paint unchanged by
construction (no layout/ink change, seeded scenes
carry no toasts), no parity gain claimed. Terminal
95.8600 vs `74e7be7` stands. Gate evidence in the
lane report / port-map row.

## Left (named, not hidden)

- Collapsed-stack paint + hover expand (ghost
  peeks narrowing 5% per step), hover close button.
- Remote-machine `terminals.activity.set` link
  gate + activity following (federation lane).
- §6 rest: account-menu keyboard nav,
  blink/overline paint, cursor inactive outline,
  Ctrl+2 / Ctrl+Shift+- keyChar, composed
  Ctrl+@ / Ctrl+_, SGR-pixels deviation, machine
  submenu/dock rows, menu anchor on resize;
  folded code blocks, local dates; real-kokod
  create/list/input still fake-daemon only.
- Not release-ready: unsigned, no device test.
