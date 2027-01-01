# Transcript (r80)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Code/details toggles were pointer-only: r79's
remaining list named "Enter/Space + focus ring on
the toggles" (code) and "keyboard on the
disclosure" (details). v1 kit `Button`/`IconButton`
are keyboard stops (`tabIndex` 0 with an onClick,
-1 without, Enter/Space activate, `focusVisible`
ring), and the details disclosure is a native
keyboard stop; the port's transcript controls had
no focusability at all, so Tab skipped every code
header control and the disclosure.

Ported in `src/transcript.rs` only, reusing the
existing `crate::kit_keyboard_stop` (2px accent
0.85 ring, keyboard focus only, Return presses as
Space does):

- `code_ghost_button` (Show more/less, `CodeMore`
  footer): always a stop, it always carries a press.
- Code fence wrap toggle and Copy code, suggestion
  Copy code, diff collapse toggle, diff wrap toggle
  and Copy diff, and the `<details>` toggle: stops
  while they carry a press. Preview surfaces carry
  no row state and no press, so their toggles stay
  out of Tab order, matching kit's
  `tabIndex={-1}` without onClick; copy buttons
  always press, so they are always stops.

No paint changes at rest: the ring paints on
keyboard focus only, as v1 `focusVisible` does, so
seeded parity frames are untouched.

## Verification, honestly

- Targeted check/clippy results are in the lane
  return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Details leftovers: preview toggle.
- Code leftovers: unwrapped horizontal scroll,
  copied-check swap, run-in-terminal action, find
  jumping into a hidden chunk expanding it (v1
  `expandCode`), chunked paint in preview
  surfaces, diff full-patch dialog.
- Everything else from r79's remaining list
  stands: TableBlock copy menu, retry live
  countdown, `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
