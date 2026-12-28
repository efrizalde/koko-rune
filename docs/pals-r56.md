# Pals parity frames in CI + memory scope popover depth (r56 lane 5/12)

Base: `origin/main` bf2682a (r55 merged). v1 judge:
koko `a29d4c6` (kit/Select.tsx read as text).
Remainder taken from the r55 owed list (model-picker
popover, memory scope popover outside-click/focus
return, group-detail and desk/receipts keys) plus
the standing "no parity reference frames for Pals
surfaces" gap.

## Audit

Seeded Pals scenes existed but eleven were never in
the CI snap capture, so CI never painted them:
`pals-collapsed{,-dark}`, `pals-create{,-dark}`,
`pal-chat{,-dark}`, `pal-chat-empty`,
`pal-chat-needs-model`, `pal-settings-dark`,
`pal-settings-model`, `pal-settings-heartbeat`.
(180 scenes defined, 136 captured; the other 33
uncaptured are non-Pals lanes' surfaces.)

The memory scope popover (Settings > Memory, v1
kit Select) had keyboard (r51) but no outside
dismissal, no hover highlight, no type-ahead —
all three are kit Select behaviour in v1:
`onMouseDownOutside` closes, `onMouseMove` takes
the highlight, typed keys within 500ms extend a
prefix that jumps the highlight (lone key wraps
past the current row, longer prefix matches from
it on, case-insensitive).

## Landed

- CI snap capture 136 -> 147: the eleven Pals
  scenes above. These are capture targets; no v1
  ref frame exists for them yet, so no Δ8 / parity
  % is claimed. Next refs round should capture the
  same surfaces in v1 and add them to the
  denominator explicitly.
- Scope popover outside-press close: transparent
  scrim under the menu (`memory-scope-scrim`),
  any press off the menu closes without picking
  (trigger included — v1 toggles shut there too);
  rows paint above it and still pick. Seeded
  `settings-memory-scope` paint unmoved (scrim is
  transparent).
- Hover highlight: row `on_hover_change` moves
  `scope_active` (v1 `onMouseMove`).
- Type-ahead: `MemoryState::type_scope(ch, now_ms)`
  ported from kit Select `typeahead`; root key arm
  feeds single printable chars (no cmd/ctrl, space
  still picks) while the popover is open.

## Honest deltas / owed

- Focus return to the trigger on close (v1
  `focusTrigger`): rune trigger is not focusable
  yet, still owed with the settings select
  popovers' same gap.
- Create/settings/onboarding full model-picker
  popover, group-detail and desk/receipts keys.
- Pals v1 ref frames still owed (capture harness
  has no Pals scenario); the new CI frames are the
  rune-side targets for that round.
- Not release-ready: unsigned, no device test.

## Gates

Unit: type-ahead jump/wrap/extend/miss/case;
integration: hover highlights, outside press
closes without picking, row press picks through
the scrim. fmt/clippy/test results in lane
report / CI.
