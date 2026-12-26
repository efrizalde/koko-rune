# Terminal r42 (menu keyboard nav vs 6b5042c)

Base `4f67de0` (origin/main, r41 merged). Ref pin
`6b5042c` v0.5.0, Δ8/255 whole-frame 1280x820.
Baseline terminal 95.49 light / 95.19 dark
(r41 merged measure, surface 95.3400).

## Audit: named items already landed

Pane resize (`resize_pane` on layout, PTY refit),
agent-CLI menu (`term_cli_menu` + `create_cli`),
terminal notifications (attention tracker, toast
surface + OS post gated by the setting), and the
`terminals.visibility`/`activity.set` votes are
all already in tree (r38-r41) — the behaviors-left
§6 list is stale on those. The real remaining
terminal gap from that list: context-menu (and
agent-menu) keyboard navigation. v1 judge:
`nav/overlay.tsx` `useMenuLevel` at `6b5042c` —
nothing highlighted until pointer/key moves,
↑/↓ step enabled rows only and wrap (macOS
Ctrl+P/N too, `isEmacsCtrl`), Enter/Space pick,
Escape closes, hover lights the row and leaving
clears it.

## Change

- `term_menu_active` / `term_cli_active` highlight
  state, reset on open/close/pick/Escape/scrim.
- `menu_move` ports v1 `move` exactly (enabled
  only, wrap, from-none down=first, up=last).
- `term_menu_key` in the root key preview: bare
  ↑/↓, macOS Ctrl+P/N, Enter/Space pick; the open
  menu owns these keys, they never reach the shell.
- Pointer and keyboard share `pick_term_menu` /
  `pick_term_cli` by row index; enablement is one
  `term_menu_enabled` table for paint + keys.
- Active row paints the existing menu hover wash;
  hover sets/clears the highlight (v1 hover/leave).
- One unit test: skip-disabled/wrap/from-none,
  Enter-with-no-highlight picks nothing, down/up/
  Enter opens Find, agent-menu Space picks shell.

Seeded scenes paint both menus closed, so parity
is expected unchanged; measured below from CI
snaps, not assumed.

## Measured

CI `51964687289` linux green at `4882e55`
(fmt + clippy `-D warnings` + test + snaps, 105
scenes; windows still in progress at report).
Local ohmyrust audit 0 errors / 94 warnings
(same as r41 merged baseline). Snaps from that
run, Δ8 vs `reference-6b5042c`, eye-checked
terminal light (menus closed, pane on ref
geometry): terminal light 95.49, dark 95.19 —
exactly the r41 merged baseline, delta 0.00 on
both frames, as predicted for a behavior-only
slice. No parity gain claimed; the claim is the
keyboard behavior, with no regression. Surface
mean stays 95.3400, 4.6600 behind.

## Left (named, not hidden)

- Agent menu still has no "New terminal on…"
  machine submenu and no Browser/Changes/PR/
  Review/Recap rows; anchor is seeded-window
  geometry on resize (r38 list, unchanged).
- Paste-from… submenu waits on the machines
  clipboard model; Ctrl+2 / Ctrl+Shift+- have no
  Rune keyChar; find-bar scroll-per-keystroke and
  SGR-pixels deviations unchanged.
- Account-menu keyboard nav is the same v1
  overlay behaviour on a settings surface — not
  this lane.
- Not release-ready: unsigned, no device test.
