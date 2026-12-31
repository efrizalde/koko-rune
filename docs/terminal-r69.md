# Terminal r69 (title stack gate, cap, empty push)

Lane `feat/r69-terminal` off main `17815aa` (judge koko
`4dcaca7` v0.5.8 = pin). Picks up the title-stack item
left named in `docs/terminal-r68.md`. Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`windowOps`, title init `''`, OSC 0/2).

## Gap fixed (`src/terminal.rs` only)

CSI `22 t` / `23 t` diverged from v1 `windowOps` three
ways, plus one consequence:

1. **Second-param gate.** Rune pushed/popped for any
   second param; v1 acts only when it is 0 or 2
   (missing counts as 0), so the icon form `22;1t` /
   `23;1t` and other seconds are inert.
2. **Empty-title push.** Rune pushed only when an OSC
   title was set; v1 title starts as `''` and pushes
   it, so a later pop restores empty over a title set
   in between. Rune pushes `title_override` or `""`
   (the tab label already filters empty back to the
   daemon title).
3. **Cap 10.** The stack grew unbounded; v1 drops the
   oldest entry past 10 (`shift`).
4. **Empty-stack pop.** Rune assigned the `None` pop
   result, clearing the current title; v1 guards on
   stack length and leaves the title alone.

Test: `title_stack_gate_cap_and_empty_push` (empty
push/pop, icon/other-second inertness both ways,
empty-stack pop, cap dropping the oldest).

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows — outside this lane's file, left for a
  dock/rest lane (carried from r68).
- RIS (`ESC c`): v1 `fullReset` leaves title and
  title stack standing; Rune clears both
  (`title_override = None`, fresh grid). Not in the
  r68 owed wording; named here for a later lane.
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.
