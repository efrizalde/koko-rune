# Terminal r46 (Paste from… submenu vs 7d6028d)

Base `09a1116` (origin/main, r45 merged). Ref pin
`7d6028d` v0.5.1, Δ8/255 whole-frame 1280x820.
Baseline terminal 95.48 light / 95.18 dark
(surface 95.3300, r45 merged measure).

## Eye-compare: parity residual is AA-only

Seeded snaps from the r45 merge CI (`52024287422`,
head `45cafa5`) against
`parity/r5/reference-7d6028d/`, eye-checked light
and dark, region Δ8:

- Pane header (x732-1280, y42-92): 98.39 / 98.22.
- Pane text rows (y92-260): 92.03 / 91.32 — glyph
  rasterisation only; geometry, line extents and
  ink match by eye, ours the heavier fringe the
  r41 lane already measured optimal.
- Empty pane (y260-820): 100.00 / 100.00.
- Rest of frame (x0-732): 93.41 / 93.01 — sidebar
  and centre transcript, other lanes' surfaces.

Identical region numbers to r45 (terminal refs
unchanged in the pin move). No real
ink/geometry/glyph step left in the pane, so this
lane takes the owed terminal behaviour instead.
Verified already landed, not re-done: visibility/
activity votes, terminal notifications, agent-CLI
menu + keyboard nav, pane resize, box/block glyph
rects (r38-r45).

## Change: terminal Paste from… submenu

The one terminal-menu row still missing (term-r45
left list). The machines clipboard model it waited
on landed for the composer in fed-r42
(`clipboard.get` relay, `clipboard_sources`), but
the terminal context menu never grew the row. v1
judge `terminal/Terminal.tsx` + `machines/
clipboard.ts` + `machineUtilities.ts` +
`nav/overlay.tsx` MenuSub at `7d6028d`, read as
text:

- Row paints only when `clipboardSources` is
  non-empty (online other machines, live list;
  seeded scenes unchanged), between Paste and
  Scroll to latest, disabled when the session
  exited — same enablement as Paste.
- Submenu 216 wide beside the row (flips left at
  the window edge), one row per source with a
  machine glyph + name. Hover opens/closes it,
  press or Right/Enter opens, Left/Escape closes
  the submenu before the root, up/down + Enter
  pick a source (keyboard shares the pointer
  pick, r42 menu model).
- Pick queues `clipboard.get {machine}` through
  the existing machines leg; the action now
  carries the destination (`terminal_id: Some`
  for the session the menu opened on, `None` =
  composer draft as before). Settle pastes the
  same bytes as local Paste (`paste_bytes`:
  newlines to CR, bracketed when the program
  asked) into that session via new
  `Terminals::send_raw_to`, so a tab switch while
  the fetch flies cannot paste into the wrong
  shell. Empty/refused keep the shared v1 notices
  ("{name} has nothing to paste…", "Unable to
  paste from {name}: …").
- One unit test: row gating (seeded 7 rows, live
  8, online-others only), submenu open, keyboard
  pick queues the exact action, settle queues the
  exact input bytes and never the composer slot,
  Escape closes submenu before root.

Seeded terminal scenes have no live machines, so
parity is expected unchanged; measured below
from CI snaps, not assumed.

## Measured

CI `52028396222` linux green at `36b000f`
(fmt + clippy `-D warnings` + test + snaps 107;
windows still in progress at report; first run
`52027698418` failed clippy on a `usize as f32`
cast, fixed with a literal). Local ohmyrust
audit 0 errors / 96 warnings, exactly the
`09a1116` baseline; local fmt clean, clippy/test
CI-offloaded (RAM tight). Snaps from that run,
Δ8 vs `reference-7d6028d`: terminal light 95.48
(47403 bad px), dark 95.18 (50549 bad px) —
delta 0.00 on both frames vs the r45 merged
measure, bad-px counts identical, as predicted
for a behaviour-only slice (seeded scene has no
live machines, so no Paste from… row paints).
No parity gain claimed; the claim is the
behaviour, with no regression. Surface mean
stays 95.3300, 4.6700 behind.

## Left (named, not hidden)

- Agent menu still has no "New terminal on…"
  machine submenu or Browser/Changes/PR/Review/
  Recap rows; menu anchor is seeded-window
  geometry on resize.
- Submenu hover has no v1 corridor/open-delay;
  pasteGuard blur/hide invalidation not modelled
  (composer paste shares this).
- Ctrl+2 / Ctrl+Shift+- have no Rune keyChar;
  find-bar scroll-per-keystroke and SGR-pixels
  deviations unchanged.
- Pane text residual stays glyph rasterisation
  (r41 negatives stand); no Δ8 gain claimed here.
- Not release-ready: unsigned, no device test.
