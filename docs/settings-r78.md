# Settings r78 — Delegation FieldShell click-to-focus

Lane `feat/r78-settings`, base `86aba80`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r77.md`: the MCP section
(needs the daemon-lane `providers.list` catalog
decode), tabular digits / FieldShell
click-to-focus, arrow-key row focus, and friends.
This lane closes FieldShell click-to-focus: the
port's Delegation NumberField shell took no
press, so a click on its padding, gaps, or unit
label did nothing; only a click landing on the
input itself focused it.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/kit/Field.tsx` at `4dcaca7`
  (read as text via gh api): `FieldShell` takes
  `onClick` — "A click anywhere on the box (its
  glyph, padding, gaps); `TextField` focuses its
  input with it" — and `TextField` wires
  `onClick={focusInput}` unconditionally, noting
  a focused input keeps its caret because
  focusing it again is a no-op. The shell is a
  plain div: no button role, no Tab stop.
- v1 `apps/gpuix/src/kit/NumberField.tsx` at
  `4dcaca7`: the unit rides inside the shell as
  the trailing node with `pointerEvents: 'none'`,
  so a click on the unit lands on the shell and
  focuses; digits are `tabular-nums`.
- The port painted the shell states (r75) but
  installed no press on it.

## Ported

- `delegation_number_row` in `src/settings.rs`
  installs `on_background_press` on the shell
  row, focusing the wrapped input via
  `tx.focus(input_key, false)`. Background press
  keeps the shell's role and takes no keyboard
  focus or Tab stop, matching v1's plain div;
  the input child keeps its own press/caret
  handling.
- `delegation_input_key` names each row's input
  key once, shared by the shell press and the
  `text_input`, so the two cannot drift.
- The r74 test
  `delegation_number_fields_commit_step_revert`
  now also pins the three shared keys.

## Left (named, not hidden)

- Tabular digits are not forced: no
  font-feature seam in the port's `font()` /
  `text_input` path was found for
  `fontVariantNumeric: 'tabular-nums'`.
- The `Tools the Coordinator may use` MCP
  section, as r77 left it: needs the daemon-lane
  `providers.list` catalog decode
  (`coordinator_mcp_servers`) first.
- Arrow-key row focus, landed-row anchor,
  cycle-on-press selects (schedule editor,
  pairing expiry) — as r77 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
