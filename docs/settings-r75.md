# Settings r75 — Delegation NumberField shell paint + JS Number spellings

Lane `feat/r75-settings`, base `a86dc7e`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r74.md`: "Field focus/hover
edge paint (v1 FieldShell accent edge on focus)
is not drawn" and "JS `Number()` spellings Rust
`f64` parsing does not share (hex `0x10`) revert
here instead of committing". The MCP section
still needs the daemon-lane catalog decode,
outside this settings-only lane.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/kit/Field.tsx` at `4dcaca7`
  (read as text via gh api): `FieldShell` is 28
  high, radius 9, ink fill with no edge; hover
  adds a 1px ink edge, focus a 1.5px accent edge
  over a faint accent wash. `TextField` tracks
  focus from the input's focus/blur.
- v1 `apps/gpuix/src/kit/controls.ts` at
  `4dcaca7`: `field.bg` ink 0.04 light / 0.06
  dark, `field.hover` ink 0.1, `field.focusWash`
  accent 0.07; the focus edge is the accent.
- v1 `apps/gpuix/src/kit/NumberField.tsx` at
  `4dcaca7`: commit and arrow-step both go
  through JS `Number(draft)`, so unsigned
  `0x`/`0b`/`0o` integers commit (a signed one
  is `NaN`).
- The port painted the house fill only (light
  0.045, no edge in any state) and parsed drafts
  with Rust `f64`, reverting hex/binary/octal.

## Ported

- State `delegation_focused` / `delegation_hovered`
  `[bool; 3]` in `src/settings.rs`, driven by the
  input's `on_focus_change` (blur still commits)
  and the field row's `on_hover_change`.
- `delegation_number_row` paints the FieldShell
  states: idle ink fill (0.04 light / 0.06 dark),
  hover 1px `wash(0.10)` edge, focus accent
  0.07 wash under a 1.5px accent edge; focus
  wins over hover, as v1's shadow choice does.
- `js_number` carries the `Number()` spellings:
  decimal forms as before plus unsigned
  `0x`/`0b`/`0o` (empty or invalid digits are
  `NaN`, signed forms stay `NaN`); commit and
  arrow-step both read through it.
- The r74 test `delegation_number_fields_commit_step_revert`
  now also pins hex/binary commit, signed-hex
  revert, and an octal arrow step.

## Left (named, not hidden)

- The `Tools the Coordinator may use` MCP
  section, as r74 left it: needs the daemon-lane
  `providers.list` catalog decode first.
- Tabular digits are not forced; a click on the
  field's padding/unit does not focus the input
  (v1 FieldShell `onClick`), only the input
  itself takes the press.
- Arrow-key row focus, landed-row anchor, accent
  folding, cycle-on-press selects (schedule
  editor, pairing expiry) — as r74 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
