# Terminal header close/collapse r52

Lane `feat/tt-r52` off origin/main `30853b7`
(r51 merged, 96.4069/96.0898 vs koko `7d6028d`,
terminal 95.7500 / find 95.5400). Koko main
re-verified `7d6028d` v0.5.1 = pin/refs/bundled
kokod, no chase owed. v1 judge read as text at
that pin: `dock/Dock.tsx` (strip, `dock-collapse`),
`dock/store.ts` (`closeTab`), `tabs/open.ts`
(`closeTerminal`), `terminal/Terminal.tsx`,
`terminal/vt.ts`, `terminal/keys.ts`,
`machines/TerminalOnMenu.tsx`.

## Audit first (dispatch owed list)

- Scrollback cap: v1 VT keeps 24,000 history rows /
  6M cells, batch-trimmed (`remember`), covering the
  daemon's 5,000-line/8MiB replay. Ours caps history
  at 1,000 rows. Raising the constant alone is not
  honest: `paint_rows`/`sync_lines` rebuild every row
  and the pane mounts one element per row, no
  windowing — 24k rows would tax every frame and
  every output chunk. Needs a paint-window slice
  first; left named.
- Header close: real bug, taken below.
- Ctrl+2 / Ctrl+Shift+-: v1 encodes via `keyChar`
  (`@` → NUL, `_` → US). Rune `Key::Command(char)`
  is the lowercased base char with shift in mods;
  whether shifted punctuation arrives as base or
  composed is not verified on device, so mapping
  `Command('2')`/`Command('-')+shift` would be a
  guess per layout. Left named.
- SGR-pixels: already landed (DECSET 1016, pixel
  point, 1006 drops back to cells, unit test
  `sgr_pixels_and_synchronized_hold`); the owed
  line is stale.
- Agent-menu submenu: v1 "New terminal on…" is a
  dock add-menu submenu (`TerminalOnMenu`, other
  machines only, `openTerminalOn` remote create +
  `receiveTerminal`). Ours has remote terminal
  routing in the daemon layer but no remote-create
  pane flow; that is a machines/dock slice, not
  this lane's header.
- Find paging/position/folded code: third-down
  placement landed r50, local dates r51; older-
  history paging and folded-code expansion remain
  the larger find slices, unchanged here.
- Palette: sessions chips/marks/machine scope and
  split-past-two remain (r50 audit), unchanged.

## Gap taken: header ✕ vs collapse

Our header mimics v1's dock strip: "Terminal" + ✕,
trailing + and panel glyph. Both ✕ and the panel
button called `close_active` — clicking collapse
killed the shell, and ✕ left the pane open on the
next session (or on "No terminal yet"). v1:

- Strip tab ✕ = `closeTab`: a terminal document's
  shell closes with its tab (`closeTerminal` →
  `terminals.close`), tab removed.
- Panel glyph = `dock-collapse`:
  `setDock({ open: false })`, label "Collapse
  panel"; the shell keeps running.

## Change

- `close_terminal_pane` (✕): `close_active` +
  pane hides + menus close + remembered for Reopen
  tab (as `close_pane` does). Other sessions stay
  listed; no fresh shell (that is the per-tab ✕,
  `close_tab`, v1 pane semantics).
- `collapse_terminal_pane` (panel glyph, key
  `terminal-collapse-pane`, label "Collapse
  panel"): pane hides, menus close, session and
  outbox untouched, no closed tab remembered.
- `Terminals::close_active` now forgets the
  session's unseen/episode/exit-close markers and
  falls back to the last remaining tab (r50
  close-selected rule), not the next neighbour.
- Seeded paint unchanged (a11y label only); no Δ8
  movement claimed, terminal 95.7500 stands.

## Tests / gate

- Unit `terminal_header_collapse_keeps_shell_close_kills_it`:
  collapse keeps both sessions, empty outbox, no
  closed pane; ✕ queues exactly one
  `Out::Close{term-1}`, fallback `term-2`, pane
  hidden, reopen remembered, no create queued.
- ohmyrust audit --changed: 0 errors
  (pre-existing warnings only). `cargo fmt --check`
  clean on both touched files.
- Local cargo test sat in the shared-target queue
  behind the other r52 lanes and timed out; CI is
  the gate of record (recorded in port-map).

## Left (named, not hidden)

- Scrollback cap 1k vs v1 24k/6M cells (needs
  paint windowing first), Ctrl+2/Ctrl+Shift+-
  keyChar, "New terminal on…" machine submenu,
  find older-history paging + folded code +
  already-in-view no-scroll, palette sessions
  chips/split-past-two.
- Not release-ready: unsigned, no device test.
