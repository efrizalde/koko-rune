# Composer r87: reasoning-effort keys

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
source at the pin (`composer/effortStep.ts` +
its test, `Composer.tsx` `effortKeyPress`,
`nav/keybindings.ts` `EFFORT_COMMANDS`).
Re-verified on current main (`d63e6eb`): no
`lower-reasoning-effort` / `raise-reasoning-effort`
command, chord, or dispatch existed in Rune, so
Ctrl+Shift+comma / period did nothing and
Settings › Keyboard never listed the pair. No
seeded frame carries the press, so parity frames
bound the surface, not this slice.

## Gap (v1 behaviour)

- Control+Shift+comma lowers and
  Control+Shift+period raises reasoning effort
  by one step on every platform; the pair is
  listed and rebindable like every other command,
  and a shipped default yields to a binding the
  person made on the same chord.
- A press steps once through the model picker's
  range (the picked model's efforts, else the
  agent's supported list; a picked model with no
  efforts offers none) from the effort in force
  (the pick, else the model's default) and stops
  at the ends — the key then passes through
  instead of being swallowed. A stale value
  outside the range enters at the near end.
- The draft and focus never move; only the chip
  changes. The pair stands down for a terminal,
  dialog, palette, Settings, menus/pickers and
  other overlays, and while another model change
  applies.

## Port

- `src/effort_step.rs`: v1 `stepEffort` 1:1,
  refused steps stepped over, never onto. Rune's
  catalog holds no picker refusals yet, so the
  caller passes none.
- `src/keybindings.rs`: the pair joins the table
  last, as in v1 (`ctrl+shift+,` / `ctrl+shift+.`,
  Composer context); custom bindings already win
  over shipped defaults in `command_for`, and
  `chord_key_name` already spells Shift+comma
  (`<`) / Shift+period (`>`) as the same keys.
- Wiring: `step_effort_key` (`src/main.rs`) reads
  the picked/default model's efforts from
  `models_for` (which already substitutes the
  agent's supported list), steps from the effort
  in force, and commits through the existing
  `pick_effort` / `threads.target.set` path;
  dispatch rides the composer-chords arm in
  `src/rest.rs` (home surface, no
  dialog/palette/Settings/terminal), consumed
  only when a step lands.

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- Rapid-press accumulation onto a pending target
  while a change applies (v1 `effortPending`):
  Rune's target switch is single-flight, so a
  press during `target_busy` passes through.
- Picker refusals (`offerableEfforts` /
  `modeRefusals`) and variant-narrowed ranges:
  Rune's catalog models neither yet; the step
  rule is ported for when they land.
- Tray sections beyond queued (subagents, tasks,
  helpers), `@pastedN` inline token chip,
  sent-message preview "Edit as draft", and the
  remote-machine relay leg: unchanged from r86.
