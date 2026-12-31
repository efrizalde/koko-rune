# Terminal r70 (RIS keeps title, stack, theme colours)

Lane `feat/r70-terminal` off main `83b0844` (judge koko
`4dcaca7` v0.5.8 = pin). Picks up the RIS item left named
in `docs/terminal-r69.md`. Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at `4dcaca7`
(`fullReset`, title init `''`, `titleStack`, OSC 0/2,
window ops 22/23).

## Gap fixed (`src/terminal.rs` only)

RIS (`ESC c`) diverged from v1 `fullReset`, which resets
buffers/history/pen/modes/mouse/charsets and clears only
the OSC colour overrides (`paletteOverrides`,
foreground/background/cursor override). It does not touch
`title`, `titleStack`, or the terminal's own `colors`.
Rune instead:

1. **Title cleared.** `apply_escape` set
   `title_override = None` on `ESC c`, so the tab label
   fell back to the daemon title after a reset (and after
   a lag/reconnect replay, which writes `\x1bc` first, as
   v1 does on the same model). The clear is removed.
2. **Title stack dropped.** `Grid::full_reset` rebuilt
   the grid fresh, losing `title_stack`; a `CSI 23 t` pop
   after RIS could no longer restore a pushed title. The
   stack now survives `full_reset`, like the blink option
   and cursor-initialized flag already did.
3. **Theme colours dropped.** The same fresh grid lost
   `theme_ansi`/`theme_fg`/`theme_cursor` (v1 `colors`).
   Main reapplies the theme palette each tick, so this
   was transient — except an OSC 4/10/12 query in the
   same byte chunk after RIS answered with defaults
   instead of the theme. The theme palette now survives;
   OSC overrides still clear, as v1.

`reset_for_replay`'s doc updated to match (RIS clears
grid/modes, title stands).

Test: `ris_keeps_title_stack_and_theme_palette` (title
and stack survive RIS, theme palette survives while the
OSC fg override clears, same-chunk OSC 10 query after
RIS reports the theme fg, surviving stack still pops).

## Verification

- `cargo fmt --check` on the touched file (see lane
  report for outcome).
- Full local clippy/test not run (1.5 shared CPUs, 12
  lanes parallel); targeted test / CI gate as reported
  honestly in the lane return. No parity snap: this is
  VT state behaviour, no paint change.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's fitted
  rows — outside this lane's file, left for a dock/rest
  lane (carried from r68/r69).
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted, as
  v1 paints neither.
- Not release-ready: unsigned, no device test.
